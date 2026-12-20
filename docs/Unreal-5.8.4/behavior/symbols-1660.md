# Записи 1659001–1660000

[По модулям](README.md) · [Предыдущий том](symbols-1659.md) · [Следующий том](symbols-1661.md)

<a id="sym-1659001"></a>

## boost::gil::image_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 205 · function

```
reference boost::gil::image_view::back() const
```

AST · строки 205–209

```
207 Вызывает BOOST_ASSERT(!empty())
208 Возвращает *rbegin()
```

<a id="sym-1659002"></a>

## boost::gil::image_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 213 · function

```
size_type boost::gil::image_view::size() const
```

AST · строки 213–216

```
215 Возвращает width() * height()
```

<a id="sym-1659003"></a>

## boost::gil::image_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 218 · function

```
iterator boost::gil::image_view::begin() const
```

Возвращает результат iterator с аргументами _pixels, _dimensions.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает iterator(_pixels, _dimensions.x)
```

<a id="sym-1659004"></a>

## boost::gil::image_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 223 · function

```
iterator boost::gil::image_view::end() const
```

AST · строки 223–227

```
226 Возвращает begin() + static_cast<difference_type>(size())
```

<a id="sym-1659005"></a>

## boost::gil::image_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 229 · function

```
reverse_iterator boost::gil::image_view::rbegin() const
```

AST · строки 229–232

```
231 Возвращает reverse_iterator(end())
```

<a id="sym-1659006"></a>

## boost::gil::image_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 234 · function

```
reverse_iterator boost::gil::image_view::rend() const
```

AST · строки 234–237

```
236 Возвращает reverse_iterator(begin())
```

<a id="sym-1659007"></a>

## boost::gil::image_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 239 · function

```
reference boost::gil::image_view::operator [](difference_type i) const
```

AST · строки 239–243

```
241 Вызывает BOOST_ASSERT(i < static_cast<difference_type>(size()))
242 Возвращает begin()[i]
```

<a id="sym-1659008"></a>

## boost::gil::image_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 245 · function

```
iterator boost::gil::image_view::at(difference_type i) const
```

AST · строки 245–250

```
248 Вызывает BOOST_ASSERT(i < static_cast<difference_type>(size()))
249 Возвращает begin() + i
```

<a id="sym-1659009"></a>

## boost::gil::image_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 252 · function

```
iterator boost::gil::image_view::at(point_t const & p) const
```

AST · строки 252–258

```
255 Вызывает BOOST_ASSERT(0 <= p.x && p.x < width())
256 Вызывает BOOST_ASSERT(0 <= p.y && p.y < height())
257 Возвращает begin() + p.y * width() + p.x
```

<a id="sym-1659010"></a>

## boost::gil::image_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 260 · function

```
iterator boost::gil::image_view::at(x_coord_t x,y_coord_t y) const
```

AST · строки 260–266

```
263 Вызывает BOOST_ASSERT(0 <= x && x < width())
264 Вызывает BOOST_ASSERT(0 <= y && y < height())
265 Возвращает begin() + y * width() + x
```

<a id="sym-1659011"></a>

## boost::gil::image_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 271 · function

```
reference boost::gil::image_view::operator ()(point_t const & p) const
```

AST · строки 271–276

```
273 Вызывает BOOST_ASSERT(0 <= p.x && p.x < width())
274 Вызывает BOOST_ASSERT(0 <= p.y && p.y < height())
275 Возвращает _pixels(p.x, p.y)
```

<a id="sym-1659012"></a>

## boost::gil::image_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 278 · function

```
reference boost::gil::image_view::operator ()(x_coord_t x,y_coord_t y) const
```

AST · строки 278–283

```
280 Вызывает BOOST_ASSERT(0 <= x && x < width())
281 Вызывает BOOST_ASSERT(0 <= y && y < height())
282 Возвращает _pixels(x, y)
```

<a id="sym-1659013"></a>

## boost::gil::image_view::axis_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 286 · function

```
axis<D>::iterator boost::gil::image_view::axis_iterator(point_t const & p) const
```

AST · строки 286–292

```
289 Вызывает BOOST_ASSERT(0 <= p.x && p.x <= width())
290 Вызывает BOOST_ASSERT(0 <= p.y && p.y <= height())
291 Возвращает _pixels.template axis_iterator<D>(p)
```

<a id="sym-1659014"></a>

## boost::gil::image_view::xy_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 294 · function

```
xy_locator boost::gil::image_view::xy_at(x_coord_t x,y_coord_t y) const
```

AST · строки 294–300

```
297 Вызывает BOOST_ASSERT(x < width())
298 Вызывает BOOST_ASSERT(y <= height())
299 Возвращает _pixels + point_t(x, y)
```

<a id="sym-1659015"></a>

## boost::gil::image_view::xy_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 302 · function

```
xy_locator boost::gil::image_view::xy_at(point_t const & p) const
```

AST · строки 302–308

```
305 Вызывает BOOST_ASSERT(p.x < width())
306 Вызывает BOOST_ASSERT(p.y < height())
307 Возвращает _pixels + p
```

<a id="sym-1659016"></a>

## boost::gil::image_view::x_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 313 · function

```
x_iterator boost::gil::image_view::x_at(x_coord_t x,y_coord_t y) const
```

AST · строки 313–318

```
315 Вызывает BOOST_ASSERT(0 <= x && x <= width())
316 Вызывает BOOST_ASSERT(0 <= y && y < height())
317 Возвращает _pixels.x_at(x, y)
```

<a id="sym-1659017"></a>

## boost::gil::image_view::x_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 320 · function

```
x_iterator boost::gil::image_view::x_at(point_t const & p) const
```

AST · строки 320–325

```
322 Вызывает BOOST_ASSERT(0 <= p.x && p.x <= width())
323 Вызывает BOOST_ASSERT(0 <= p.y && p.y < height())
324 Возвращает _pixels.x_at(p)
```

<a id="sym-1659018"></a>

## boost::gil::image_view::row_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 327 · function

```
x_iterator boost::gil::image_view::row_begin(y_coord_t y) const
```

AST · строки 327–331

```
329 Вызывает BOOST_ASSERT(0 <= y && y < height())
330 Возвращает x_at(0, y)
```

<a id="sym-1659019"></a>

## boost::gil::image_view::row_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 333 · function

```
x_iterator boost::gil::image_view::row_end(y_coord_t y) const
```

AST · строки 333–337

```
335 Вызывает BOOST_ASSERT(0 <= y && y < height())
336 Возвращает x_at(width(), y)
```

<a id="sym-1659020"></a>

## boost::gil::image_view::y_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 342 · function

```
y_iterator boost::gil::image_view::y_at(x_coord_t x,y_coord_t y) const
```

AST · строки 342–347

```
344 Вызывает BOOST_ASSERT(0 <= x && x < width())
345 Вызывает BOOST_ASSERT(0 <= y && y <= height())
346 Возвращает xy_at(x, y).y()
```

<a id="sym-1659021"></a>

## boost::gil::image_view::y_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 349 · function

```
y_iterator boost::gil::image_view::y_at(point_t const & p) const
```

AST · строки 349–354

```
351 Вызывает BOOST_ASSERT(0 <= p.x && p.x < width())
352 Вызывает BOOST_ASSERT(0 <= p.y && p.y <= height())
353 Возвращает xy_at(p).y()
```

<a id="sym-1659022"></a>

## boost::gil::image_view::col_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 356 · function

```
y_iterator boost::gil::image_view::col_begin(x_coord_t x) const
```

AST · строки 356–360

```
358 Вызывает BOOST_ASSERT(0 <= x && x < width())
359 Возвращает y_at(x, 0)
```

<a id="sym-1659023"></a>

## boost::gil::image_view::col_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 362 · function

```
y_iterator boost::gil::image_view::col_end(x_coord_t x) const
```

AST · строки 362–366

```
364 Вызывает BOOST_ASSERT(0 <= x && x < width())
365 Возвращает y_at(x, height())
```

<a id="sym-1659024"></a>

## boost::gil::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 378 · function

```
void boost::gil::swap(image_view<L2> & x,image_view<L2> & y)
```

AST · строки 378–382

```
379 Объявляет — using std::swap;
380 Вызывает swap(x._dimensions,y._dimensions)
381 Вызывает swap(x._pixels, y._pixels)
```

<a id="sym-1659025"></a>

## boost::gil::interleaved_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 57 · function

```
type_from_x_iterator<Iterator>::view_t boost::gil::interleaved_view(std::size_t width,std::size_t height,Iterator pixels,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 57–64

```
62 Операция — using RView = typename type_from_x_iterator<Iterator>::view_t;
63 Возвращает RView(width, height, typename RView::locator(pixels, rowsize_in_bytes))
```

<a id="sym-1659026"></a>

## boost::gil::interleaved_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 69 · function

```
type_from_x_iterator<Iterator>::view_t boost::gil::interleaved_view(point<std::ptrdiff_t> dim,Iterator pixels,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 69–76

```
74 Операция — using RView = typename type_from_x_iterator<Iterator>::view_t;
75 Возвращает RView(dim, typename RView::locator(pixels, rowsize_in_bytes))
```

<a id="sym-1659027"></a>

## boost::gil::interleaved_view_get_raw_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 106 · function

```
detail::channel_pointer_type<HomogeneousView>::type boost::gil::interleaved_view_get_raw_data(HomogeneousView const & view)
```

AST · строки 106–113

```
109 Операция — static_assert(!is_planar<HomogeneousView>::value && view_is_basic<HomogeneousView>::value, "");
110 Операция — static_assert(std::is_pointer<typename HomogeneousView::x_iterator>::value, "");
112 Возвращает &gil::at_c<0>(view(0,0))
```

<a id="sym-1659028"></a>

## boost::gil::planar_view_get_raw_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 118 · function

```
detail::channel_pointer_type<HomogeneousView>::type boost::gil::planar_view_get_raw_data(HomogeneousView const & view,int plane_index)
```

AST · строки 118–123

```
121 Операция — static_assert(is_planar<HomogeneousView>::value && view_is_basic<HomogeneousView>::value, "");
122 Возвращает dynamic_at_c(view.row_begin(0),plane_index)
```

<a id="sym-1659029"></a>

## boost::gil::color_convert_deref_fn::color_convert_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 139 · function

```
boost::gil::color_convert_deref_fn::color_convert_deref_fn()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1659030"></a>

## boost::gil::color_convert_deref_fn::color_convert_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 140 · function

```
boost::gil::color_convert_deref_fn::color_convert_deref_fn(CC cc_in)
```

AST · строки 140–140

```
140 Инициализирует — : _cc(cc_in)
140 Пустое тело функции.
```

<a id="sym-1659031"></a>

## boost::gil::color_convert_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 142 · function

```
DstP boost::gil::color_convert_deref_fn::operator ()(SrcConstRefP srcP) const
```

AST · строки 142–146

```
143 Объявляет — DstP dstP;
144 Вызывает _cc(srcP,dstP)
145 Возвращает dstP
```

<a id="sym-1659032"></a>

## boost::gil::detail::_color_converted_view_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 158 · function

```
type boost::gil::detail::_color_converted_view_type::make(const SrcView & sv,CC cc)
```

AST · строки 158–158

```
158 Возвращает add_ref_t::make(sv,deref_t(cc))
```

<a id="sym-1659033"></a>

## boost::gil::detail::_color_converted_view_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 165 · function

```
type boost::gil::detail::_color_converted_view_type::make(const SrcView & sv,CC)
```

AST · строки 165–165

```
165 Возвращает sv
```

<a id="sym-1659034"></a>

## boost::gil::color_converted_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 184 · function

```
color_converted_view_type<View,DstP,CC>::type boost::gil::color_converted_view(View const & src,CC cc)
```

AST · строки 184–188

```
187 Возвращает color_converted_view_type<View,DstP,CC>::make(src,cc)
```

<a id="sym-1659035"></a>

## boost::gil::color_converted_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 193 · function

```
color_converted_view_type<View,DstP>::type boost::gil::color_converted_view(View const & src)
```

AST · строки 193–197

```
196 Возвращает color_converted_view<DstP>(src,default_color_converter())
```

<a id="sym-1659036"></a>

## boost::gil::flipped_up_down_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 205 · function

```
dynamic_y_step_type<View>::type boost::gil::flipped_up_down_view(View const & src)
```

AST с фрагментами · строки 205–210

```
208 Операция — using RView = typename dynamic_y_step_type<View>::type;
209 Возвращает RView(src.dimensions(),typename RView::xy_locator(src.xy_at(0,src.height()-1),-1))
```

<a id="sym-1659037"></a>

## boost::gil::flipped_left_right_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 218 · function

```
dynamic_x_step_type<View>::type boost::gil::flipped_left_right_view(View const & src)
```

AST с фрагментами · строки 218–223

```
221 Операция — using RView = typename dynamic_x_step_type<View>::type;
222 Возвращает RView(src.dimensions(),typename RView::xy_locator(src.xy_at(src.width()-1,0),-1,1))
```

<a id="sym-1659038"></a>

## boost::gil::transposed_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 231 · function

```
dynamic_xy_step_transposed_type<View>::type boost::gil::transposed_view(View const & src)
```

AST с фрагментами · строки 231–236

```
234 Операция — using RView = typename dynamic_xy_step_transposed_type<View>::type;
235 Возвращает RView(src.height(),src.width(),typename RView::xy_locator(src.xy_at(0,0),1,1,true))
```

<a id="sym-1659039"></a>

## boost::gil::rotated90cw_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 244 · function

```
dynamic_xy_step_transposed_type<View>::type boost::gil::rotated90cw_view(View const & src)
```

AST с фрагментами · строки 244–249

```
247 Операция — using RView = typename dynamic_xy_step_transposed_type<View>::type;
248 Возвращает RView(src.height(),src.width(),typename RView::xy_locator(src.xy_at(0,src.height()-1),-1,1,true))
```

<a id="sym-1659040"></a>

## boost::gil::rotated90ccw_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 257 · function

```
dynamic_xy_step_transposed_type<View>::type boost::gil::rotated90ccw_view(View const & src)
```

AST с фрагментами · строки 257–262

```
260 Операция — using RView = typename dynamic_xy_step_transposed_type<View>::type;
261 Возвращает RView(src.height(),src.width(),typename RView::xy_locator(src.xy_at(src.width()-1,0),1,-1,true))
```

<a id="sym-1659041"></a>

## boost::gil::rotated180_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 270 · function

```
dynamic_xy_step_type<View>::type boost::gil::rotated180_view(View const & src)
```

AST с фрагментами · строки 270–275

```
273 Операция — using RView = typename dynamic_xy_step_type<View>::type;
274 Возвращает RView(src.dimensions(),typename RView::xy_locator(src.xy_at(src.width()-1,src.height()-1),-1,-1))
```

<a id="sym-1659042"></a>

## boost::gil::subimage_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 283 · function

```
View boost::gil::subimage_view(View const & src,typename View::point_t const & topleft,typename View::point_t const & dimensions)
```

AST · строки 283–289

```
288 Возвращает View(dimensions, src.xy_at(topleft))
```

<a id="sym-1659043"></a>

## boost::gil::subimage_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 293 · function

```
View boost::gil::subimage_view(View const & src,typename View::coord_t x_min,typename View::coord_t y_min,typename View::coord_t width,typename View::coord_t height)
```

AST · строки 293–300

```
299 Возвращает View(width, height, src.xy_at(x_min, y_min))
```

<a id="sym-1659044"></a>

## boost::gil::subsampled_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 309 · function

```
dynamic_xy_step_type<View>::type boost::gil::subsampled_view(View const & src,typename View::coord_t x_step,typename View::coord_t y_step)
```

AST с фрагментами · строки 309–318

```
312 Вызывает BOOST_ASSERT(x_step > 0 && y_step > 0)
313 Операция — using view_t =typename dynamic_xy_step_type<View>::type;
314 Возвращает view_t( (src.width() + (x_step - 1)) / x_step, (src.height() + (y_step - 1)) / y_step, typename view_t::xy_locator(src.xy_at(0,0), x_step, y_step))
```

<a id="sym-1659045"></a>

## boost::gil::subsampled_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 322 · function

```
dynamic_xy_step_type<View>::type boost::gil::subsampled_view(View const & src,typename View::point_t const & step)
```

Возвращает результат subsampled_view с аргументами src, step.x, step.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–326

```
325 Возвращает subsampled_view(src, step.x, step.y)
```

<a id="sym-1659046"></a>

## boost::gil::detail::__nth_channel_view_basic::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 341 · function

```
type boost::gil::detail::__nth_channel_view_basic::make(View const & src,int n)
```

AST · строки 341–347

```
342 Операция — using locator_t = typename type::xy_locator;
343 Операция — using x_iterator_t = typename type::x_iterator;
344 Операция — using x_iterator_base_t = typename iterator_adaptor_get_base<x_iterator_t>::type;
345 Объявляет — x_iterator_t sit(x_iterator_base_t(&(src(0,0)[n])),src.pixels().pixel_size());
346 Возвращает type(src.dimensions(),locator_t(sit, src.pixels().row_size()))
```

<a id="sym-1659047"></a>

## boost::gil::detail::__nth_channel_view_basic::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 354 · function

```
type boost::gil::detail::__nth_channel_view_basic::make(View const & src,int n)
```

AST · строки 354–357

```
355 Операция — using x_iterator_t = typename type::x_iterator;
356 Возвращает interleaved_view(src.width(),src.height(),(x_iterator_t)&(src(0,0)[n]), src.pixels().row_size())
```

<a id="sym-1659048"></a>

## boost::gil::detail::__nth_channel_view::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 378 · function

```
type boost::gil::detail::__nth_channel_view::make(View const & src,int n)
```

AST · строки 378–380

```
379 Возвращает __nth_channel_view_basic<View,adjacent>::make(src,n)
```

<a id="sym-1659049"></a>

## boost::gil::detail::nth_channel_deref_fn::nth_channel_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 406 · function

```
boost::gil::detail::nth_channel_deref_fn::nth_channel_deref_fn(int n=0)
```

AST · строки 406–406

```
406 Инициализирует — : _n(n)
406 Пустое тело функции.
```

<a id="sym-1659050"></a>

## boost::gil::detail::nth_channel_deref_fn::nth_channel_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 408 · function

```
boost::gil::detail::nth_channel_deref_fn::nth_channel_deref_fn(const nth_channel_deref_fn<P> & d)
```

AST · строки 408–408

```
408 Инициализирует — : _n(d._n)
408 Пустое тело функции.
```

<a id="sym-1659051"></a>

## boost::gil::detail::nth_channel_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 412 · function

```
result_type boost::gil::detail::nth_channel_deref_fn::operator ()(argument_type srcP) const
```

Возвращает результат result_type с аргументами srcP[_n]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает result_type(srcP[_n])
```

<a id="sym-1659052"></a>

## boost::gil::detail::__nth_channel_view::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 424 · function

```
type boost::gil::detail::__nth_channel_view::make(View const & src,int n)
```

AST · строки 424–426

```
425 Возвращает AD::make(src, deref_t(n))
```

<a id="sym-1659053"></a>

## boost::gil::nth_channel_view_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 443 · function

```
type boost::gil::nth_channel_view_type::make(View const & src,int n)
```

Возвращает результат VB::make с аргументами src,n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает VB::make(src,n)
```

<a id="sym-1659054"></a>

## boost::gil::nth_channel_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 448 · function

```
nth_channel_view_type<View>::type boost::gil::nth_channel_view(View const & src,int n)
```

AST · строки 448–450

```
449 Возвращает nth_channel_view_type<View>::make(src,n)
```

<a id="sym-1659055"></a>

## boost::gil::detail::__kth_channel_view_basic::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 468 · function

```
type boost::gil::detail::__kth_channel_view_basic::make(View const & src)
```

AST · строки 468–474

```
469 Операция — using locator_t = typename type::xy_locator;
470 Операция — using x_iterator_t = typename type::x_iterator;
471 Операция — using x_iterator_base_t = typename iterator_adaptor_get_base<x_iterator_t>::type;
472 Объявляет — x_iterator_t sit(x_iterator_base_t(&gil::at_c<K>(src(0,0))),src.pixels().pixel_size());
473 Возвращает type(src.dimensions(),locator_t(sit, src.pixels().row_size()))
```

<a id="sym-1659056"></a>

## boost::gil::detail::__kth_channel_view_basic::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 484 · function

```
type boost::gil::detail::__kth_channel_view_basic::make(View const & src)
```

AST · строки 484–487

```
485 Операция — using x_iterator_t = typename type::x_iterator;
486 Возвращает interleaved_view(src.width(),src.height(),(x_iterator_t)&gil::at_c<K>(src(0,0)), src.pixels().row_size())
```

<a id="sym-1659057"></a>

## boost::gil::detail::__kth_channel_view::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 507 · function

```
type boost::gil::detail::__kth_channel_view::make(View const & src)
```

AST · строки 507–509

```
508 Возвращает __kth_channel_view_basic<K,View,adjacent>::make(src)
```

<a id="sym-1659058"></a>

## boost::gil::detail::kth_channel_deref_fn::kth_channel_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 538 · function

```
boost::gil::detail::kth_channel_deref_fn::kth_channel_deref_fn()
```

AST · строки 538–538

```
538 Пустое тело функции.
```

<a id="sym-1659059"></a>

## boost::gil::detail::kth_channel_deref_fn::kth_channel_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 540 · function

```
boost::gil::detail::kth_channel_deref_fn::kth_channel_deref_fn(const kth_channel_deref_fn<K,P> &)
```

AST · строки 540–540

```
540 Пустое тело функции.
```

<a id="sym-1659060"></a>

## boost::gil::detail::kth_channel_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 542 · function

```
result_type boost::gil::detail::kth_channel_deref_fn::operator ()(argument_type srcP) const
```

AST · строки 542–544

```
543 Возвращает result_type(gil::at_c<K>(srcP))
```

<a id="sym-1659061"></a>

## boost::gil::detail::__kth_channel_view::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 553 · function

```
type boost::gil::detail::__kth_channel_view::make(View const & src)
```

AST · строки 553–555

```
554 Возвращает AD::make(src, deref_t())
```

<a id="sym-1659062"></a>

## boost::gil::kth_channel_view_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 572 · function

```
type boost::gil::kth_channel_view_type::make(View const & src)
```

Возвращает результат VB::make с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–572

```
572 Возвращает VB::make(src)
```

<a id="sym-1659063"></a>

## boost::gil::kth_channel_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view_factory.hpp, строка 577 · function

```
kth_channel_view_type<K,View>::type boost::gil::kth_channel_view(View const & src)
```

AST · строки 577–581

```
580 Возвращает kth_channel_view_type<K,View>::make(src)
```

<a id="sym-1659064"></a>

## boost::gil::image_read_settings_base::image_read_settings_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/base.hpp, строка 42 · function

```
boost::gil::image_read_settings_base::image_read_settings_base()
```

AST · строки 42–45

```
43 Инициализирует — : _top_left( 0, 0 ) , _dim ( 0, 0 )
45 Пустое тело функции.
```

<a id="sym-1659065"></a>

## boost::gil::image_read_settings_base::image_read_settings_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/base.hpp, строка 47 · function

```
boost::gil::image_read_settings_base::image_read_settings_base(point_t const & top_left,point_t const & dim)
```

AST · строки 47–52

```
50 Инициализирует — : _top_left( top_left ) , _dim ( dim )
52 Пустое тело функции.
```

<a id="sym-1659066"></a>

## boost::gil::image_read_settings_base::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/base.hpp, строка 57 · function

```
void boost::gil::image_read_settings_base::set(point_t const & top_left,point_t const & dim)
```

AST · строки 57–63

```
61 Записывает в _top_left значение top_left
62 Записывает в _dim значение dim
```

<a id="sym-1659067"></a>

## boost::gil::detail::mirror_bits::mirror_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 23 · function

```
boost::gil::detail::mirror_bits::mirror_bits(bool)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1659068"></a>

## boost::gil::detail::mirror_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 25 · function

```
void boost::gil::detail::mirror_bits::operator ()(Buffer &)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1659069"></a>

## boost::gil::detail::mirror_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 26 · function

```
void boost::gil::detail::mirror_bits::operator ()(byte_t *,std::size_t)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1659070"></a>

## boost::gil::detail::mirror_bits::mirror_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 34 · function

```
boost::gil::detail::mirror_bits::mirror_bits(bool apply_operation=true)
```

AST · строки 34–46

```
35 Инициализирует — : apply_operation_(apply_operation)
37 Если (apply_operation_)
39   Объявляет — byte_t i = 0;
40   Тело цикла — do
42     Записывает в lookup_[i] значение mirror(i)
40   Условие продолжения — (i++ != 255)
```

<a id="sym-1659071"></a>

## boost::gil::detail::mirror_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 48 · function

```
void boost::gil::detail::mirror_bits::operator ()(Buffer & buffer)
```

AST · строки 48–52

```
50 Если (apply_operation_)
51   Вызывает for_each(buffer.begin(), buffer.end(), [this](byte_t& c) { lookup(c); })
```

<a id="sym-1659072"></a>

## boost::gil::detail::mirror_bits::operator ()::__anonff9f96f40102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 51 · function

```
boost::gil::detail::mirror_bits::operator ()::__anonff9f96f40102(byte_t& c)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Вызывает lookup(c)
```

<a id="sym-1659073"></a>

## boost::gil::detail::mirror_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 54 · function

```
void boost::gil::detail::mirror_bits::operator ()(byte_t * dst,std::size_t size)
```

AST · строки 54–61

```
56 Цикл — for (std::size_t i = 0; i < size; ++i)
58   Вызывает lookup(*dst)
59   Операция — ++dst
```

<a id="sym-1659074"></a>

## boost::gil::detail::mirror_bits::lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 65 · function

```
void boost::gil::detail::mirror_bits::lookup(byte_t & c)
```

AST · строки 65–68

```
67 Записывает в c значение lookup_[c]
```

<a id="sym-1659075"></a>

## boost::gil::detail::mirror_bits::mirror

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 70 · function

```
byte_t boost::gil::detail::mirror_bits::mirror(byte_t c)
```

AST · строки 70–81

```
72 Объявляет — byte_t result = 0;
73 Цикл — for (int i = 0; i < 8; ++i)
75   Записывает в result значение result << 1
76   Обновляет result операцией |= с (c & 1)
77   Записывает в c значение c >> 1
80 Возвращает result
```

<a id="sym-1659076"></a>

## boost::gil::detail::negate_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 92 · function

```
void boost::gil::detail::negate_bits::operator ()(Buffer &)
```

Границы Ctags · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1659077"></a>

## boost::gil::detail::negate_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 98 · function

```
void boost::gil::detail::negate_bits::operator ()(Buffer & buffer)
```

AST · строки 98–102

```
100 Вызывает for_each(buffer.begin(), buffer.end(), negate_bits<Buffer, std::true_type>::negate)
```

<a id="sym-1659078"></a>

## boost::gil::detail::negate_bits::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 104 · function

```
void boost::gil::detail::negate_bits::operator ()(byte_t * dst,std::size_t size)
```

AST · строки 104–111

```
106 Цикл — for (std::size_t i = 0; i < size; ++i)
108   Вызывает negate(*dst)
109   Операция — ++dst
```

<a id="sym-1659079"></a>

## boost::gil::detail::negate_bits::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 115 · function

```
void boost::gil::detail::negate_bits::negate(byte_t & b)
```

AST · строки 115–118

```
117 Записывает в b значение ~b
```

<a id="sym-1659080"></a>

## boost::gil::detail::swap_half_bytes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 125 · function

```
void boost::gil::detail::swap_half_bytes::operator ()(Buffer &)
```

Границы Ctags · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1659081"></a>

## boost::gil::detail::swap_half_bytes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 131 · function

```
void boost::gil::detail::swap_half_bytes::operator ()(Buffer & buffer)
```

AST · строки 131–135

```
133 Вызывает for_each(buffer.begin(), buffer.end(), swap_half_bytes<Buffer, std::true_type>::swap)
```

<a id="sym-1659082"></a>

## boost::gil::detail::swap_half_bytes::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 137 · function

```
void boost::gil::detail::swap_half_bytes::operator ()(byte_t * dst,std::size_t size)
```

AST · строки 137–144

```
139 Цикл — for (std::size_t i = 0; i < size; ++i)
141   Вызывает swap(*dst)
142   Операция — ++dst
```

<a id="sym-1659083"></a>

## boost::gil::detail::swap_half_bytes::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 148 · function

```
void boost::gil::detail::swap_half_bytes::swap(byte_t & c)
```

AST · строки 148–151

```
150 Записывает в c значение ((c << 4) & 0xF0) | ((c >> 4) & 0x0F)
```

<a id="sym-1659084"></a>

## boost::gil::detail::do_nothing::do_nothing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 157 · prototype

```
boost::gil::detail::do_nothing::do_nothing()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1659085"></a>

## boost::gil::detail::do_nothing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 159 · function

```
void boost::gil::detail::do_nothing::operator ()(Buffer &)
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1659086"></a>

## boost::gil::detail::trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 164 · function

```
unsigned int boost::gil::detail::trailing_zeros(T x)
```

AST · строки 164–176

```
166 Объявляет — unsigned int n = 0;
168 Записывает в x значение ~x & (x - 1)
169 Цикл с условием — while (x)
171   Записывает в n значение n + 1
172   Записывает в x значение x >> 1
175 Возвращает n
```

<a id="sym-1659087"></a>

## boost::gil::detail::count_ones

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/bit_operations.hpp, строка 181 · function

```
unsigned int boost::gil::detail::count_ones(T x)
```

AST · строки 181–193

```
183 Объявляет — unsigned int n = 0;
185 Цикл с условием — while (x)
188   Обновляет x операцией &= с x - 1
189   Операция — ++n
192 Возвращает n
```

<a id="sym-1659088"></a>

## boost::gil::detail::read_and_no_convert::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/conversion_policies.hpp, строка 27 · function

```
void boost::gil::detail::read_and_no_convert::read(InIterator const &,InIterator const &,OutIterator,typename std::enable_if<mp11::mp_not<pixels_are_compatible<typename std::iterator_traits<InIterator>::value_type,typename std::iterator_traits<OutIterator>::value_type>>::value>::type * =nullptr)
```

Передаёт управление io_error с аргументами "Data cannot be copied because the pixels are incompatible.". Сам вызов записан как отдельная инструкция.

AST · строки 27–42

```
41 Вызывает io_error("Data cannot be copied because the pixels are incompatible.")
```

<a id="sym-1659089"></a>

## boost::gil::detail::read_and_no_convert::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/conversion_policies.hpp, строка 45 · function

```
void boost::gil::detail::read_and_no_convert::read(InIterator const & begin,InIterator const & end,OutIterator out,typename std::enable_if<pixels_are_compatible<typename std::iterator_traits<InIterator>::value_type,typename std::iterator_traits<OutIterator>::value_type>::value>::type * =nullptr)
```

Передаёт управление std::copy с аргументами begin, end, out. Сам вызов записан как отдельная инструкция.

AST · строки 45–56

```
55 Вызывает std::copy(begin, end, out)
```

<a id="sym-1659090"></a>

## boost::gil::detail::read_and_convert::read_and_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/conversion_policies.hpp, строка 66 · function

```
boost::gil::detail::read_and_convert::read_and_convert()
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-1659091"></a>

## boost::gil::detail::read_and_convert::read_and_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/conversion_policies.hpp, строка 69 · function

```
boost::gil::detail::read_and_convert::read_and_convert(const color_converter_type & cc)
```

AST · строки 69–71

```
70 Инициализирует — : _cc( cc )
71 Пустое тело функции.
```

<a id="sym-1659092"></a>

## boost::gil::detail::read_and_convert::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/conversion_policies.hpp, строка 76 · function

```
void boost::gil::detail::read_and_convert::read(const InIterator & begin,const InIterator & end,OutIterator out)
```

AST · строки 76–91

```
81 Операция — using deref_t = color_convert_deref_fn<typename std::iterator_traits<InIterator>::reference , typename std::iterator_traits<OutIterator>::value_type //reference? , CC >;
86 Вызывает std::transform( begin , end , out , deref_t( _cc ) )
```

<a id="sym-1659093"></a>

## boost::gil::detail::construct_matched_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 24 · function

```
bool boost::gil::detail::construct_matched_t::apply(any_image<Images...> & img,Pred pred)
```

AST · строки 24–35

```
26 Если (pred.template apply<mp11::mp_at_c<any_image<Images...>, N-1>>())
28   Операция — using image_t = mp11::mp_at_c<any_image<Images...>, N-1>;
29   Объявляет — image_t x;
30   Записывает в img значение std::move(x)
31   Возвращает true
33 Иначе
34   Возвращает construct_matched_t<N-1>::apply(img, pred)
```

<a id="sym-1659094"></a>

## boost::gil::detail::construct_matched_t::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 41 · function

```
bool boost::gil::detail::construct_matched_t::apply(any_image<Images...> &,Pred)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1659095"></a>

## boost::gil::detail::dynamic_io_fnobj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 54 · function

```
void boost::gil::detail::dynamic_io_fnobj::apply(View const & view,std::true_type)
```

Передаёт управление _op->apply с аргументами view. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает _op->apply(view)
```

<a id="sym-1659096"></a>

## boost::gil::detail::dynamic_io_fnobj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 57 · function

```
void boost::gil::detail::dynamic_io_fnobj::apply(View const & view,Info const & info,const std::true_type)
```

Передаёт управление _op->apply с аргументами view, info. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает _op->apply(view, info)
```

<a id="sym-1659097"></a>

## boost::gil::detail::dynamic_io_fnobj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 60 · function

```
void boost::gil::detail::dynamic_io_fnobj::apply(View const &,std::false_type)
```

Передаёт управление io_error с аргументами "dynamic_io: unsupported view type for the given file format". Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает io_error("dynamic_io: unsupported view type for the given file format")
```

<a id="sym-1659098"></a>

## boost::gil::detail::dynamic_io_fnobj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 66 · function

```
void boost::gil::detail::dynamic_io_fnobj::apply(View const &,Info const &,const std::false_type)
```

Передаёт управление io_error с аргументами "dynamic_io: unsupported view type for the given file format". Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает io_error("dynamic_io: unsupported view type for the given file format")
```

<a id="sym-1659099"></a>

## boost::gil::detail::dynamic_io_fnobj::dynamic_io_fnobj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 72 · function

```
boost::gil::detail::dynamic_io_fnobj::dynamic_io_fnobj(OpClass * op)
```

AST · строки 72–72

```
72 Инициализирует — : _op(op)
72 Пустое тело функции.
```

<a id="sym-1659100"></a>

## boost::gil::detail::dynamic_io_fnobj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 77 · function

```
void boost::gil::detail::dynamic_io_fnobj::operator ()(View const & view)
```

AST с фрагментами · строки 77–80

```
79 Фрагмент с неоднозначным синтаксисом — apply(view, typename IsSupported::template apply<View>::type())
79 Операция — ;
```

<a id="sym-1659101"></a>

## boost::gil::detail::dynamic_io_fnobj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 83 · function

```
void boost::gil::detail::dynamic_io_fnobj::operator ()(View const & view,Info const & info)
```

AST с фрагментами · строки 83–86

```
85 Фрагмент с неоднозначным синтаксисом — apply(view, info, typename IsSupported::template apply<View>::type())
85 Операция — ;
```

<a id="sym-1659102"></a>

## boost::gil::detail::construct_matched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/detail/dynamic.hpp, строка 92 · function

```
bool boost::gil::detail::construct_matched(any_image<Images...> & img,Pred pred)
```

AST · строки 92–96

```
94 Объявляет — constexpr auto size = mp11::mp_size<any_image<Images...>>::value;
95 Возвращает construct_matched_t<size>::apply(img, pred)
```

<a id="sym-1659103"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 64 · function

```
boost::gil::detail::file_stream_device::file_stream_device(const std::string & file_name,read_tag tag=read_tag ())
```

AST · строки 64–68

```
67 Инициализирует — : file_stream_device(file_name.c_str(), tag)
68 Пустое тело функции.
```

<a id="sym-1659104"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 73 · function

```
boost::gil::detail::file_stream_device::file_stream_device(const char * file_name,read_tag=read_tag ())
```

AST · строки 73–86

```
77 Объявляет — FILE* file = nullptr;
79 Вызывает io_error_if( ( file = fopen( file_name, "rb" )) == nullptr , "file_stream_device: failed to open file for reading" )
83 Записывает в _file значение file_ptr_t( file , file_deleter )
```

<a id="sym-1659105"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 91 · function

```
boost::gil::detail::file_stream_device::file_stream_device(const std::string & file_name,write_tag tag)
```

AST · строки 91–95

```
94 Инициализирует — : file_stream_device(file_name.c_str(), tag)
95 Пустое тело функции.
```

<a id="sym-1659106"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 100 · function

```
boost::gil::detail::file_stream_device::file_stream_device(const char * file_name,write_tag)
```

AST · строки 100–113

```
104 Объявляет — FILE* file = nullptr;
106 Вызывает io_error_if( ( file = fopen( file_name, "wb" )) == nullptr , "file_stream_device: failed to open file for writing" )
110 Записывает в _file значение file_ptr_t( file , file_deleter )
```

<a id="sym-1659107"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 118 · function

```
boost::gil::detail::file_stream_device::file_stream_device(FILE * file)
```

AST · строки 118–122

```
119 Инициализирует — : _file( file , file_deleter )
122 Пустое тело функции.
```

<a id="sym-1659108"></a>

## boost::gil::detail::file_stream_device::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 124 · function

```
FILE * boost::gil::detail::file_stream_device::get()
```

Возвращает результат _file.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает _file.get()
```

<a id="sym-1659109"></a>

## boost::gil::detail::file_stream_device::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 125 · function

```
FILE const * boost::gil::detail::file_stream_device::get() const
```

Возвращает результат _file.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает _file.get()
```

<a id="sym-1659110"></a>

## boost::gil::detail::file_stream_device::getc_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 127 · function

```
int boost::gil::detail::file_stream_device::getc_unchecked()
```

AST · строки 127–130

```
129 Возвращает std::getc( get() )
```

<a id="sym-1659111"></a>

## boost::gil::detail::file_stream_device::getc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 132 · function

```
char boost::gil::detail::file_stream_device::getc()
```

AST · строки 132–141

```
134 Объявляет — int ch;
136 Вызывает io_error_if( ( ch = std::getc( get() )) == EOF , "file_stream_device: unexpected EOF" )
140 Возвращает ( char ) ch
```

<a id="sym-1659112"></a>

## boost::gil::detail::file_stream_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 144 · function

```
std::size_t boost::gil::detail::file_stream_device::read(byte_t * data,std::size_t count)
```

AST · строки 144–161

```
146 Объявляет — std::size_t num_elements = fread( data , 1 , static_cast<int>( count ) , get() );
153 Вызывает io_error_if( ferror( get() ) , "file_stream_device: file read error" )
160 Возвращает num_elements
```

<a id="sym-1659113"></a>

## boost::gil::detail::file_stream_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 165 · function

```
void boost::gil::detail::file_stream_device::read(T (& buf)[N])
```

AST · строки 165–170

```
167 Вызывает io_error_if( read( buf, N ) < N , "file_stream_device: file read error" )
```

<a id="sym-1659114"></a>

## boost::gil::detail::file_stream_device::read_uint8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 173 · function

```
uint8_t boost::gil::detail::file_stream_device::read_uint8()
```

AST · строки 173–179

```
175 Объявляет — byte_t m[1];
177 Вызывает read( m )
178 Возвращает m[0]
```

<a id="sym-1659115"></a>

## boost::gil::detail::file_stream_device::read_uint16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 182 · function

```
uint16_t boost::gil::detail::file_stream_device::read_uint16()
```

AST · строки 182–188

```
184 Объявляет — byte_t m[2];
186 Вызывает read( m )
187 Возвращает (m[1] << 8) | m[0]
```

<a id="sym-1659116"></a>

## boost::gil::detail::file_stream_device::read_uint32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 191 · function

```
uint32_t boost::gil::detail::file_stream_device::read_uint32()
```

AST · строки 191–197

```
193 Объявляет — byte_t m[4];
195 Вызывает read( m )
196 Возвращает (m[3] << 24) | (m[2] << 16) | (m[1] << 8) | m[0]
```

<a id="sym-1659117"></a>

## boost::gil::detail::file_stream_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 201 · function

```
std::size_t boost::gil::detail::file_stream_device::write(T const * buf,std::size_t count)
```

AST · строки 201–212

```
203 Объявляет — std::size_t num_elements = fwrite( buf , buff_item<T>::size , count , get() );
211 Возвращает num_elements
```

<a id="sym-1659118"></a>

## boost::gil::detail::file_stream_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 218 · function

```
void boost::gil::detail::file_stream_device::write(const T (& buf)[N])
```

AST · строки 218–224

```
220 Вызывает io_error_if( write( buf, N ) < N , "file_stream_device: file write error" )
223 Завершает вызов без значения
```

<a id="sym-1659119"></a>

## boost::gil::detail::file_stream_device::write_uint8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 227 · function

```
void boost::gil::detail::file_stream_device::write_uint8(uint8_t x)
```

AST · строки 227–231

```
229 Объявляет — byte_t m[1] = { x };
230 Вызывает write(m)
```

<a id="sym-1659120"></a>

## boost::gil::detail::file_stream_device::write_uint16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 234 · function

```
void boost::gil::detail::file_stream_device::write_uint16(uint16_t x)
```

AST · строки 234–242

```
236 Объявляет — byte_t m[2];
238 Записывает в m[0] значение byte_t( x >> 0 )
239 Записывает в m[1] значение byte_t( x >> 8 )
241 Вызывает write( m )
```

<a id="sym-1659121"></a>

## boost::gil::detail::file_stream_device::write_uint32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 245 · function

```
void boost::gil::detail::file_stream_device::write_uint32(uint32_t x)
```

AST · строки 245–255

```
247 Объявляет — byte_t m[4];
249 Записывает в m[0] значение byte_t( x >> 0 )
250 Записывает в m[1] значение byte_t( x >> 8 )
251 Записывает в m[2] значение byte_t( x >> 16 )
252 Записывает в m[3] значение byte_t( x >> 24 )
254 Вызывает write( m )
```

<a id="sym-1659122"></a>

## boost::gil::detail::file_stream_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 257 · function

```
void boost::gil::detail::file_stream_device::seek(long count,int whence=SEEK_SET)
```

AST · строки 257–265

```
259 Вызывает io_error_if( fseek( get() , count , whence ) != 0 , "file_stream_device: file seek error" )
```

<a id="sym-1659123"></a>

## boost::gil::detail::file_stream_device::tell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 267 · function

```
long int boost::gil::detail::file_stream_device::tell()
```

AST · строки 267–276

```
269 Объявляет — long int pos = ftell( get() );
271 Вызывает io_error_if( pos == -1L , "file_stream_device: file position error" )
275 Возвращает pos
```

<a id="sym-1659124"></a>

## boost::gil::detail::file_stream_device::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 278 · function

```
void boost::gil::detail::file_stream_device::flush()
```

AST · строки 278–281

```
280 Вызывает fflush( get() )
```

<a id="sym-1659125"></a>

## boost::gil::detail::file_stream_device::print_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 284 · function

```
void boost::gil::detail::file_stream_device::print_line(const std::string & line)
```

AST · строки 284–295

```
286 Объявляет — std::size_t num_elements = fwrite( line.c_str() , sizeof( char ) , line.size() , get() );
292 Вызывает io_error_if( num_elements < line.size() , "file_stream_device: line print error" )
```

<a id="sym-1659126"></a>

## boost::gil::detail::file_stream_device::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 297 · function

```
int boost::gil::detail::file_stream_device::error()
```

AST · строки 297–300

```
299 Возвращает ferror( get() )
```

<a id="sym-1659127"></a>

## boost::gil::detail::file_stream_device::file_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 304 · function

```
void boost::gil::detail::file_stream_device::file_deleter(FILE * file)
```

AST · строки 304–310

```
306 Если ( file )
308   Вызывает fclose( file )
```

<a id="sym-1659128"></a>

## boost::gil::detail::istream_device::istream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 325 · function

```
boost::gil::detail::istream_device::istream_device(std::istream & in)
```

AST · строки 325–332

```
326 Инициализирует — : _in( in )
329 Вызывает io_error_if( !in , "istream_device: Stream is not valid." )
```

<a id="sym-1659129"></a>

## boost::gil::detail::istream_device::getc_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 334 · function

```
int boost::gil::detail::istream_device::getc_unchecked()
```

Возвращает результат _in.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает _in.get()
```

<a id="sym-1659130"></a>

## boost::gil::detail::istream_device::getc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 339 · function

```
char boost::gil::detail::istream_device::getc()
```

AST · строки 339–348

```
341 Объявляет — int ch;
343 Вызывает io_error_if( ( ch = _in.get() ) == EOF , "istream_device: unexpected EOF" )
347 Возвращает ( char ) ch
```

<a id="sym-1659131"></a>

## boost::gil::detail::istream_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 350 · function

```
std::size_t boost::gil::detail::istream_device::read(byte_t * data,std::size_t count)
```

AST · строки 350–368

```
353 Объявляет — std::streamsize cr = 0;
355 Тело цикла — do
357   Вызывает _in.peek()
358   Объявляет — std::streamsize c = _in.readsome( reinterpret_cast< char* >( data ) , static_cast< std::streamsize >( count ));
361   Обновляет count операцией -= с static_cast< std::size_t >( c )
362   Обновляет data операцией += с c
363   Обновляет cr операцией += с c
355 Условие продолжения — ( count && _in )
367 Возвращает static_cast< std::size_t >( cr )
```

<a id="sym-1659132"></a>

## boost::gil::detail::istream_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 372 · function

```
void boost::gil::detail::istream_device::read(T (& buf)[N])
```

Передаёт управление read с аргументами buf, N. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает read(buf, N)
```

<a id="sym-1659133"></a>

## boost::gil::detail::istream_device::read_uint8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 378 · function

```
uint8_t boost::gil::detail::istream_device::read_uint8()
```

AST · строки 378–384

```
380 Объявляет — byte_t m[1];
382 Вызывает read( m )
383 Возвращает m[0]
```

<a id="sym-1659134"></a>

## boost::gil::detail::istream_device::read_uint16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 387 · function

```
uint16_t boost::gil::detail::istream_device::read_uint16()
```

AST · строки 387–393

```
389 Объявляет — byte_t m[2];
391 Вызывает read( m )
392 Возвращает (m[1] << 8) | m[0]
```

<a id="sym-1659135"></a>

## boost::gil::detail::istream_device::read_uint32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 396 · function

```
uint32_t boost::gil::detail::istream_device::read_uint32()
```

AST · строки 396–402

```
398 Объявляет — byte_t m[4];
400 Вызывает read( m )
401 Возвращает (m[3] << 24) | (m[2] << 16) | (m[1] << 8) | m[0]
```

<a id="sym-1659136"></a>

## boost::gil::detail::istream_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 404 · function

```
void boost::gil::detail::istream_device::seek(long count,int whence=SEEK_SET)
```

AST · строки 404–411

```
406 Вызывает _in.seekg( count , whence == SEEK_SET ? std::ios::beg :( whence == SEEK_CUR ? std::ios::cur : std::ios::end ) )
```

<a id="sym-1659137"></a>

## boost::gil::detail::istream_device::tell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 413 · function

```
long int boost::gil::detail::istream_device::tell()
```

AST · строки 413–422

```
415 Объявляет — auto pos = _in.tellg();
417 Вызывает io_error_if( pos == std::istream::pos_type(-1) , "istream_device: file position error" )
421 Возвращает static_cast<long int>(pos)
```

<a id="sym-1659138"></a>

## boost::gil::detail::istream_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 424 · function

```
void boost::gil::detail::istream_device::write(const byte_t *,std::size_t)
```

Передаёт управление io_error с аргументами  "istream_device: Bad io error." . Сам вызов записан как отдельная инструкция.

AST · строки 424–427

```
426 Вызывает io_error( "istream_device: Bad io error." )
```

<a id="sym-1659139"></a>

## boost::gil::detail::istream_device::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 429 · function

```
void boost::gil::detail::istream_device::flush()
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-1659140"></a>

## boost::gil::detail::istream_device::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 431 · function

```
int boost::gil::detail::istream_device::error()
```

Возвращает результат _in.fail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает _in.fail()
```

<a id="sym-1659141"></a>

## boost::gil::detail::ostream_device::ostream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 448 · function

```
boost::gil::detail::ostream_device::ostream_device(std::ostream & out)
```

AST · строки 448–451

```
449 Инициализирует — : _out( out )
450 Пустое тело функции.
```

<a id="sym-1659142"></a>

## boost::gil::detail::ostream_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 453 · function

```
std::size_t boost::gil::detail::ostream_device::read(byte_t *,std::size_t)
```

AST · строки 453–457

```
455 Вызывает io_error( "ostream_device: Bad io error." )
456 Возвращает 0
```

<a id="sym-1659143"></a>

## boost::gil::detail::ostream_device::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 459 · function

```
void boost::gil::detail::ostream_device::seek(long count,int whence)
```

AST · строки 459–468

```
461 Вызывает _out.seekp( count , whence == SEEK_SET ? std::ios::beg : ( whence == SEEK_CUR ?std::ios::cur :std::ios::end ) )
```

<a id="sym-1659144"></a>

## boost::gil::detail::ostream_device::tell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 470 · function

```
long int boost::gil::detail::ostream_device::tell()
```

AST · строки 470–479

```
472 Объявляет — auto pos = _out.tellp();
474 Вызывает io_error_if( pos == std::ostream::pos_type(-1) , "ostream_device: file position error" )
478 Возвращает static_cast<long int>(pos)
```

<a id="sym-1659145"></a>

## boost::gil::detail::ostream_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 481 · function

```
void boost::gil::detail::ostream_device::write(const byte_t * data,std::size_t count)
```

AST · строки 481–487

```
484 Вызывает _out.write( reinterpret_cast<char const*>( data ) , static_cast<std::streamsize>( count ) )
```

<a id="sym-1659146"></a>

## boost::gil::detail::ostream_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 493 · function

```
void boost::gil::detail::ostream_device::write(const T (& buf)[N])
```

Передаёт управление write с аргументами  buf, N . Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает write( buf, N )
```

<a id="sym-1659147"></a>

## boost::gil::detail::ostream_device::write_uint8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 499 · function

```
void boost::gil::detail::ostream_device::write_uint8(uint8_t x)
```

AST · строки 499–503

```
501 Объявляет — byte_t m[1] = { x };
502 Вызывает write(m)
```

<a id="sym-1659148"></a>

## boost::gil::detail::ostream_device::write_uint16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 506 · function

```
void boost::gil::detail::ostream_device::write_uint16(uint16_t x)
```

AST · строки 506–514

```
508 Объявляет — byte_t m[2];
510 Записывает в m[0] значение byte_t( x >> 0 )
511 Записывает в m[1] значение byte_t( x >> 8 )
513 Вызывает write( m )
```

<a id="sym-1659149"></a>

## boost::gil::detail::ostream_device::write_uint32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 517 · function

```
void boost::gil::detail::ostream_device::write_uint32(uint32_t x)
```

AST · строки 517–527

```
519 Объявляет — byte_t m[4];
521 Записывает в m[0] значение byte_t( x >> 0 )
522 Записывает в m[1] значение byte_t( x >> 8 )
523 Записывает в m[2] значение byte_t( x >> 16 )
524 Записывает в m[3] значение byte_t( x >> 24 )
526 Вызывает write( m )
```

<a id="sym-1659150"></a>

## boost::gil::detail::ostream_device::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 529 · function

```
void boost::gil::detail::ostream_device::flush()
```

AST · строки 529–532

```
531 Операция — _out << std::flush
```

<a id="sym-1659151"></a>

## boost::gil::detail::ostream_device::print_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 535 · function

```
void boost::gil::detail::ostream_device::print_line(const std::string & line)
```

AST · строки 535–538

```
537 Операция — _out << line
```

<a id="sym-1659152"></a>

## boost::gil::detail::ostream_device::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/device.hpp, строка 540 · function

```
int boost::gil::detail::ostream_device::error()
```

Возвращает результат _out.fail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает _out.fail()
```

<a id="sym-1659153"></a>

## boost::gil::io_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/error.hpp, строка 15 · function

```
void boost::gil::io_error(const char * descr)
```

AST · строки 15–18

```
17 Выбрасывает исключение — throw std::ios_base::failure(descr);
```

<a id="sym-1659154"></a>

## boost::gil::io_error_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/error.hpp, строка 20 · function

```
void boost::gil::io_error_if(bool expr,const char * descr)
```

AST · строки 20–24

```
22 Если (expr)
23   Вызывает io_error(descr)
```

<a id="sym-1659155"></a>

## boost::gil::make_reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_backend.hpp, строка 21 · function

```
get_reader_backend<String,FormatTag>::type boost::gil::make_reader_backend(String const & file_name,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 21–40

```
33 Операция — using device_t = typename get_read_device<String, FormatTag>::type;
35 Объявляет — device_t device( detail::convert_to_native_string(file_name), typename detail::file_stream_device<FormatTag>::read_tag());
39 Возвращает reader_backend<device_t, FormatTag>(device, settings)
```

<a id="sym-1659156"></a>

## boost::gil::make_reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_backend.hpp, строка 44 · function

```
get_reader_backend<std::wstring,FormatTag>::type boost::gil::make_reader_backend(std::wstring const & file_name,image_read_settings<FormatTag> const & settings)
```

AST · строки 44–56

```
48 Объявляет — char const* str = detail::convert_to_native_string(file_name);
50 Операция — using device_t = typename get_read_device<std::wstring, FormatTag>::type;
51 Объявляет — device_t device(str, typename detail::file_stream_device<FormatTag>::read_tag());
53 Операция — delete[] str
55 Возвращает reader_backend<device_t, FormatTag>(device, settings)
```

<a id="sym-1659157"></a>

## boost::gil::make_reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_backend.hpp, строка 60 · function

```
get_reader_backend<std::wstring,FormatTag>::type boost::gil::make_reader_backend(detail::filesystem::path const & path,image_read_settings<FormatTag> const & settings)
```

AST · строки 60–66

```
65 Возвращает make_reader_backend(path.wstring(), settings)
```

<a id="sym-1659158"></a>

## boost::gil::make_reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_backend.hpp, строка 70 · function

```
get_reader_backend<Device,FormatTag>::type boost::gil::make_reader_backend(Device & io_dev,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 70–85

```
81 Операция — using device_t = typename get_read_device<Device, FormatTag>::type;
82 Объявляет — device_t device(io_dev);
84 Возвращает reader_backend<device_t, FormatTag>(device, settings)
```

<a id="sym-1659159"></a>

## boost::gil::make_reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_backend.hpp, строка 89 · function

```
get_reader_backend<String,FormatTag>::type boost::gil::make_reader_backend(String const & file_name,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 89–101

```
100 Возвращает make_reader_backend(file_name, image_read_settings<FormatTag>())
```

<a id="sym-1659160"></a>

## boost::gil::make_reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_backend.hpp, строка 105 · function

```
get_reader_backend<Device,FormatTag>::type boost::gil::make_reader_backend(Device & io_dev,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 105–117

```
116 Возвращает make_reader_backend(io_dev, image_read_settings<FormatTag>())
```

<a id="sym-1659161"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 20 · function

```
get_dynamic_image_reader<String,FormatTag>::type boost::gil::make_dynamic_image_reader(String const & file_name,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 20–38

```
32 Операция — using device_t = typename get_read_device<String, FormatTag>::type;
33 Объявляет — device_t device( detail::convert_to_native_string(file_name), typename detail::file_stream_device<FormatTag>::read_tag());
37 Возвращает typename get_dynamic_image_reader<String, FormatTag>::type(device, settings)
```

<a id="sym-1659162"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 42 · function

```
get_dynamic_image_reader<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_reader(std::wstring const & file_name,image_read_settings<FormatTag> const & settings)
```

AST с фрагментами · строки 42–55

```
46 Объявляет — char const* str = detail::convert_to_native_string(file_name);
48 Операция — using device_t = typename get_read_device<std::wstring, FormatTag>::type;
49 Объявляет — device_t device(str, typename detail::file_stream_device<FormatTag>::read_tag());
51 Операция — delete[] str
53 Возвращает typename get_dynamic_image_reader<std::wstring, FormatTag>::type(device, settings)
```

<a id="sym-1659163"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 59 · function

```
get_dynamic_image_reader<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_reader(detail::filesystem::path const & path,image_read_settings<FormatTag> const & settings)
```

AST · строки 59–64

```
63 Возвращает make_dynamic_image_reader(path.wstring(), settings)
```

<a id="sym-1659164"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 68 · function

```
get_dynamic_image_reader<Device,FormatTag>::type boost::gil::make_dynamic_image_reader(Device & file,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 68–82

```
80 Объявляет — typename get_read_device<Device, FormatTag>::type device(file);
81 Возвращает typename get_dynamic_image_reader<Device, FormatTag>::type(device, settings)
```

<a id="sym-1659165"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 88 · function

```
get_dynamic_image_reader<String,FormatTag>::type boost::gil::make_dynamic_image_reader(String const & file_name,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 88–100

```
99 Возвращает make_dynamic_image_reader(file_name, image_read_settings<FormatTag>())
```

<a id="sym-1659166"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 104 · function

```
get_dynamic_image_reader<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_reader(std::wstring const & file_name,FormatTag const &)
```

AST · строки 104–108

```
107 Возвращает make_dynamic_image_reader(file_name, image_read_settings<FormatTag>())
```

<a id="sym-1659167"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 112 · function

```
get_dynamic_image_reader<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_reader(detail::filesystem::path const & path,FormatTag const &)
```

AST · строки 112–116

```
115 Возвращает make_dynamic_image_reader(path.wstring(), image_read_settings<FormatTag>())
```

<a id="sym-1659168"></a>

## boost::gil::make_dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_reader.hpp, строка 120 · function

```
get_dynamic_image_reader<Device,FormatTag>::type boost::gil::make_dynamic_image_reader(Device & file,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 120–132

```
131 Возвращает make_dynamic_image_reader(file, image_read_settings<FormatTag>())
```

<a id="sym-1659169"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 20 · function

```
get_dynamic_image_writer<String,FormatTag>::type boost::gil::make_dynamic_image_writer(String const & file_name,image_write_info<FormatTag> const & info,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 20–38

```
32 Операция — using deveice_t = typename get_write_device<String, FormatTag>::type;
33 Объявляет — deveice_t device( detail::convert_to_native_string(file_name), typename detail::file_stream_device<FormatTag>::write_tag());
37 Возвращает typename get_dynamic_image_writer<String, FormatTag>::type(device, info)
```

<a id="sym-1659170"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 42 · function

```
get_dynamic_image_writer<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_writer(std::wstring const & file_name,image_write_info<FormatTag> const & info)
```

AST с фрагментами · строки 42–60

```
45 Объявляет — const char* str = detail::convert_to_native_string( file_name );
47 Объявляет — typename get_write_device< std::wstring , FormatTag >::type device( str , typename detail::file_stream_device< FormatTag >::write_tag() );
53 Операция — delete[] str
55 Возвращает typename get_dynamic_image_writer< std::wstring , FormatTag >::type( device , info )
```

<a id="sym-1659171"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 64 · function

```
get_dynamic_image_writer<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_writer(detail::filesystem::path const & path,image_write_info<FormatTag> const & info)
```

AST · строки 64–68

```
67 Возвращает make_dynamic_image_writer(path.wstring(), info)
```

<a id="sym-1659172"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 72 · function

```
get_dynamic_image_writer<Device,FormatTag>::type boost::gil::make_dynamic_image_writer(Device & file,image_write_info<FormatTag> const & info,typename std::enable_if<mp11::mp_and<typename detail::is_adaptable_output_device<FormatTag,Device>::type,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 72–85

```
83 Объявляет — typename get_write_device<Device, FormatTag>::type device(file);
84 Возвращает typename get_dynamic_image_writer<Device, FormatTag>::type(device, info)
```

<a id="sym-1659173"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 91 · function

```
get_dynamic_image_writer<String,FormatTag>::type boost::gil::make_dynamic_image_writer(String const & file_name,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 91–103

```
102 Возвращает make_dynamic_image_writer(file_name, image_write_info<FormatTag>())
```

<a id="sym-1659174"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 107 · function

```
get_dynamic_image_writer<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_writer(std::wstring const & file_name,FormatTag const &)
```

AST · строки 107–113

```
110 Возвращает make_dynamic_image_writer( file_name , image_write_info< FormatTag >() )
```

<a id="sym-1659175"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 117 · function

```
get_dynamic_image_writer<std::wstring,FormatTag>::type boost::gil::make_dynamic_image_writer(detail::filesystem::path const & path,FormatTag const &)
```

AST · строки 117–121

```
120 Возвращает make_dynamic_image_writer(path.wstring(), image_write_info<FormatTag>())
```

<a id="sym-1659176"></a>

## boost::gil::make_dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_dynamic_image_writer.hpp, строка 125 · function

```
get_dynamic_image_writer<Device,FormatTag>::type boost::gil::make_dynamic_image_writer(Device & file,FormatTag const &,typename std::enable_if<mp11::mp_and<typename detail::is_adaptable_output_device<FormatTag,Device>::type,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 125–137

```
136 Возвращает make_dynamic_image_writer(file, image_write_info<FormatTag>())
```

<a id="sym-1659177"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 20 · function

```
get_reader<String,FormatTag,ConversionPolicy>::type boost::gil::make_reader(String const & file_name,image_read_settings<FormatTag> const & settings,ConversionPolicy const &,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 20–40

```
34 Объявляет — typename get_read_device<String, FormatTag>::type device( detail::convert_to_native_string(file_name), typename detail::file_stream_device<FormatTag>::read_tag());
38 Возвращает typename get_reader<String, FormatTag, ConversionPolicy>::type(device, settings)
```

<a id="sym-1659178"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 44 · function

```
get_reader<std::wstring,FormatTag,ConversionPolicy>::type boost::gil::make_reader(std::wstring const & file_name,image_read_settings<FormatTag> const & settings,ConversionPolicy const &)
```

AST с фрагментами · строки 44–63

```
47 Объявляет — const char* str = detail::convert_to_native_string( file_name );
49 Объявляет — typename get_read_device< std::wstring , FormatTag >::type device( str , typename detail::file_stream_device< FormatTag >::read_tag() );
55 Операция — delete[] str
57 Возвращает typename get_reader< std::wstring , FormatTag , ConversionPolicy >::type( device , settings )
```

<a id="sym-1659179"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 67 · function

```
get_reader<std::wstring,FormatTag,ConversionPolicy>::type boost::gil::make_reader(detail::filesystem::path const & path,image_read_settings<FormatTag> const & settings,ConversionPolicy const & cc)
```

AST · строки 67–71

```
70 Возвращает make_reader(path.wstring(), settings, cc)
```

<a id="sym-1659180"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 75 · function

```
get_reader<Device,FormatTag,ConversionPolicy>::type boost::gil::make_reader(Device & file,image_read_settings<FormatTag> const & settings,ConversionPolicy const &,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 75–93

```
89 Объявляет — typename get_read_device<Device, FormatTag>::type device(file);
91 Возвращает typename get_reader<Device, FormatTag, ConversionPolicy>::type(device, settings)
```

<a id="sym-1659181"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 99 · function

```
get_reader<String,FormatTag,ConversionPolicy>::type boost::gil::make_reader(String const & file_name,FormatTag const &,ConversionPolicy const & cc,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 99–114

```
113 Возвращает make_reader(file_name, image_read_settings<FormatTag>(), cc)
```

<a id="sym-1659182"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 118 · function

```
get_reader<std::wstring,FormatTag,ConversionPolicy>::type boost::gil::make_reader(std::wstring const & file_name,FormatTag const &,ConversionPolicy const & cc)
```

AST · строки 118–125

```
121 Возвращает make_reader( file_name , image_read_settings< FormatTag >() , cc )
```

<a id="sym-1659183"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 129 · function

```
get_reader<std::wstring,FormatTag,ConversionPolicy>::type boost::gil::make_reader(detail::filesystem::path const & path,FormatTag const &,ConversionPolicy const & cc)
```

AST · строки 129–133

```
132 Возвращает make_reader(path.wstring(), image_read_settings<FormatTag>(), cc)
```

<a id="sym-1659184"></a>

## boost::gil::make_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_reader.hpp, строка 137 · function

```
get_reader<Device,FormatTag,ConversionPolicy>::type boost::gil::make_reader(Device & file,FormatTag const &,ConversionPolicy const & cc,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 137–152

```
151 Возвращает make_reader(file, image_read_settings<FormatTag>(), cc)
```

<a id="sym-1659185"></a>

## boost::gil::make_scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_scanline_reader.hpp, строка 20 · function

```
get_scanline_reader<String,FormatTag>::type boost::gil::make_scanline_reader(String const & file_name,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 20–38

```
31 Операция — using device_t = typename get_read_device<String, FormatTag>::type;
32 Объявляет — device_t device( detail::convert_to_native_string(file_name), typename detail::file_stream_device<FormatTag>::read_tag());
36 Возвращает typename get_scanline_reader<String, FormatTag>::type( device, image_read_settings<FormatTag>())
```

<a id="sym-1659186"></a>

## boost::gil::make_scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_scanline_reader.hpp, строка 42 · function

```
get_scanline_reader<std::wstring,FormatTag>::type boost::gil::make_scanline_reader(std::wstring const & file_name,FormatTag const &)
```

AST с фрагментами · строки 42–60

```
45 Объявляет — const char* str = detail::convert_to_native_string( file_name );
47 Объявляет — typename get_read_device< std::wstring , FormatTag >::type device( str , typename detail::file_stream_device< FormatTag >::read_tag() );
53 Операция — delete[] str
55 Возвращает typename get_scanline_reader< std::wstring , FormatTag >::type( device , image_read_settings< FormatTag >() )
```

<a id="sym-1659187"></a>

## boost::gil::make_scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_scanline_reader.hpp, строка 64 · function

```
get_scanline_reader<std::wstring,FormatTag>::type boost::gil::make_scanline_reader(detail::filesystem::path const & path,FormatTag const &)
```

AST · строки 64–68

```
67 Возвращает make_scanline_reader(path.wstring(), image_read_settings<FormatTag>())
```

<a id="sym-1659188"></a>

## boost::gil::make_scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_scanline_reader.hpp, строка 72 · function

```
get_scanline_reader<Device,FormatTag>::type boost::gil::make_scanline_reader(Device & io_dev,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 72–84

```
83 Возвращает make_scanline_reader(io_dev, image_read_settings<FormatTag>())
```

<a id="sym-1659189"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 20 · function

```
get_writer<String,FormatTag>::type boost::gil::make_writer(String const & file_name,image_write_info<FormatTag> const & info,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 20–35

```
30 Объявляет — typename get_write_device<String, FormatTag>::type device( detail::convert_to_native_string(file_name), typename detail::file_stream_device<FormatTag>::write_tag());
34 Возвращает typename get_writer<String, FormatTag>::type(device, info)
```

<a id="sym-1659190"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 39 · function

```
get_writer<std::wstring,FormatTag>::type boost::gil::make_writer(std::wstring const & file_name,image_write_info<FormatTag> const & info)
```

AST с фрагментами · строки 39–57

```
42 Объявляет — const char* str = detail::convert_to_native_string( file_name );
44 Объявляет — typename get_write_device< std::wstring , FormatTag >::type device( str , typename detail::file_stream_device< FormatTag >::write_tag() );
50 Операция — delete[] str
52 Возвращает typename get_writer< std::wstring , FormatTag >::type( device , info )
```

<a id="sym-1659191"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 61 · function

```
get_writer<std::wstring,FormatTag>::type boost::gil::make_writer(detail::filesystem::path const & path,image_write_info<FormatTag> const & info)
```

AST · строки 61–65

```
64 Возвращает make_writer(path.wstring(), info)
```

<a id="sym-1659192"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 69 · function

```
get_writer<Device,FormatTag>::type boost::gil::make_writer(Device & file,image_write_info<FormatTag> const & info,typename std::enable_if<mp11::mp_and<typename detail::is_adaptable_output_device<FormatTag,Device>::type,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST с фрагментами · строки 69–82

```
80 Объявляет — typename get_write_device<Device, FormatTag>::type device(file);
81 Возвращает typename get_writer<Device, FormatTag>::type(device, info)
```

<a id="sym-1659193"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 88 · function

```
get_writer<String,FormatTag>::type boost::gil::make_writer(String const & file_name,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 88–100

```
99 Возвращает make_writer(file_name, image_write_info<FormatTag>())
```

<a id="sym-1659194"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 104 · function

```
get_writer<std::wstring,FormatTag>::type boost::gil::make_writer(std::wstring const & file_name,FormatTag const &)
```

AST · строки 104–110

```
107 Возвращает make_writer( file_name , image_write_info< FormatTag >() )
```

<a id="sym-1659195"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 114 · function

```
get_writer<std::wstring,FormatTag>::type boost::gil::make_writer(detail::filesystem::path const & path,FormatTag const & tag)
```

AST · строки 114–118

```
117 Возвращает make_writer(path.wstring(), tag)
```

<a id="sym-1659196"></a>

## boost::gil::make_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/make_writer.hpp, строка 122 · function

```
get_writer<Device,FormatTag>::type boost::gil::make_writer(Device & file,FormatTag const &,typename std::enable_if<mp11::mp_and<typename detail::is_adaptable_output_device<FormatTag,Device>::type,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 122–134

```
133 Возвращает make_writer(file, image_write_info<FormatTag>())
```

<a id="sym-1659197"></a>

## boost::gil::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 39 · function

```
std::string boost::gil::detail::convert_to_string(std::string const & obj)
```

AST · строки 39–42

```
41 Возвращает obj
```

<a id="sym-1659198"></a>

## boost::gil::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 44 · function

```
std::string boost::gil::detail::convert_to_string(std::wstring const & s)
```

AST · строки 44–53

```
46 Объявляет — std::mbstate_t state = std::mbstate_t();
47 Объявляет — const wchar_t* str = s.c_str();
48 Объявляет — const std::size_t len = std::wcsrtombs(nullptr, &str, 0, &state);
49 Объявляет — std::string result(len, '\0');
50 Вызывает std::wcstombs( &result[0], s.c_str(), len )
52 Возвращает result
```

<a id="sym-1659199"></a>

## boost::gil::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 55 · function

```
std::string boost::gil::detail::convert_to_string(char const * str)
```

Возвращает результат std::string с аргументами  str . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает std::string( str )
```

<a id="sym-1659200"></a>

## boost::gil::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 60 · function

```
std::string boost::gil::detail::convert_to_string(char * str)
```

Возвращает результат std::string с аргументами  str . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает std::string( str )
```

<a id="sym-1659201"></a>

## boost::gil::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 65 · function

```
std::string boost::gil::detail::convert_to_string(filesystem::path const & path)
```

AST · строки 65–68

```
67 Возвращает convert_to_string(path.string())
```

<a id="sym-1659202"></a>

## boost::gil::detail::convert_to_native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 70 · function

```
char const * boost::gil::detail::convert_to_native_string(char * str)
```

AST · строки 70–73

```
72 Возвращает str
```

<a id="sym-1659203"></a>

## boost::gil::detail::convert_to_native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 75 · function

```
char const * boost::gil::detail::convert_to_native_string(char const * str)
```

AST · строки 75–78

```
77 Возвращает str
```

<a id="sym-1659204"></a>

## boost::gil::detail::convert_to_native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 80 · function

```
char const * boost::gil::detail::convert_to_native_string(const std::string & str)
```

Возвращает результат str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает str.c_str()
```

<a id="sym-1659205"></a>

## boost::gil::detail::convert_to_native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 85 · function

```
char const * boost::gil::detail::convert_to_native_string(const wchar_t * str)
```

AST · строки 85–93

```
87 Объявляет — std::mbstate_t state = std::mbstate_t();
88 Объявляет — const std::size_t len = std::wcsrtombs(nullptr, &str, 0, &state) + 1;
89 Объявляет — char* c = new char[len];
90 Вызывает std::wcstombs( c, str, len )
92 Возвращает c
```

<a id="sym-1659206"></a>

## boost::gil::detail::convert_to_native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/path_spec.hpp, строка 95 · function

```
char const * boost::gil::detail::convert_to_native_string(std::wstring const & str)
```

AST · строки 95–104

```
97 Объявляет — std::mbstate_t state = std::mbstate_t();
98 Объявляет — const wchar_t* wstr = str.c_str();
99 Объявляет — const std::size_t len = std::wcsrtombs(nullptr, &wstr, 0, &state) + 1;
100 Объявляет — char* c = new char[len];
101 Вызывает std::wcstombs( c, str.c_str(), len )
103 Возвращает c
```

<a id="sym-1659207"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 32 · function

```
void boost::gil::read_and_convert_image(Reader & reader,Image & img,typename std::enable_if<mp11::mp_and<detail::is_reader<Reader>,is_format_tag<typename Reader::format_tag_t>>::value>::type * =nullptr)
```

AST · строки 32–44

```
42 Вызывает reader.init_image(img, reader._settings)
43 Вызывает reader.apply(view(img))
```

<a id="sym-1659208"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 54 · function

```
void boost::gil::read_and_convert_image(Device & device,Image & img,image_read_settings<FormatTag> const & settings,ColorConverter const & cc,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 54–73

```
68 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
69 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
71 Объявляет — reader_t reader = make_reader(device, settings, read_and_convert_t{cc});
72 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659209"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 83 · function

```
void boost::gil::read_and_convert_image(String const & file_name,Image & img,image_read_settings<FormatTag> const & settings,ColorConverter const & cc,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 83–102

```
97 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
98 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
100 Объявляет — reader_t reader = make_reader(file_name, settings, read_and_convert_t{cc});
101 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659210"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 112 · function

```
void boost::gil::read_and_convert_image(String const & file_name,Image & img,ColorConverter const & cc,FormatTag const & tag,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 112–131

```
126 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
127 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
129 Объявляет — reader_t reader = make_reader(file_name, tag, read_and_convert_t{cc});
130 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659211"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 141 · function

```
void boost::gil::read_and_convert_image(Device & device,Image & img,ColorConverter const & cc,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 141–160

```
155 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
156 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
158 Объявляет — reader_t reader = make_reader(device, tag, read_and_convert_t{cc});
159 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659212"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 168 · function

```
void boost::gil::read_and_convert_image(String const & file_name,Image & img,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 168–186

```
181 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
182 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
184 Объявляет — reader_t reader = make_reader(file_name, settings, read_and_convert_t{});
185 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659213"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 194 · function

```
void boost::gil::read_and_convert_image(Device & device,Image & img,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 194–212

```
207 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
208 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
210 Объявляет — reader_t reader = make_reader(device, settings, read_and_convert_t{});
211 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659214"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 221 · function

```
void boost::gil::read_and_convert_image(String const & file_name,Image & img,FormatTag const & tag,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 221–239

```
234 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
235 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
237 Объявляет — reader_t reader = make_reader(file_name, tag, read_and_convert_t{});
238 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659215"></a>

## boost::gil::read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_image.hpp, строка 247 · function

```
void boost::gil::read_and_convert_image(Device & device,Image & img,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 247–265

```
260 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
261 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
263 Объявляет — reader_t reader = make_reader(device, tag, read_and_convert_t{});
264 Вызывает read_and_convert_image(reader, img)
```

<a id="sym-1659216"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 32 · function

```
void boost::gil::read_and_convert_view(Reader & reader,View const & view,typename std::enable_if<mp11::mp_and<detail::is_reader<Reader>,is_format_tag<typename Reader::format_tag_t>>::value>::type * =nullptr)
```

AST · строки 32–45

```
42 Вызывает reader.check_image_size(view.dimensions())
43 Вызывает reader.init_view(view, reader._settings)
44 Вызывает reader.apply(view)
```

<a id="sym-1659217"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 55 · function

```
void boost::gil::read_and_convert_view(Device & device,View const & view,image_read_settings<FormatTag> const & settings,ColorConverter const & cc,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 55–74

```
69 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
70 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
72 Объявляет — reader_t reader = make_reader(device, settings, read_and_convert_t{cc});
73 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659218"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 84 · function

```
void boost::gil::read_and_convert_view(String const & file_name,View const & view,image_read_settings<FormatTag> const & settings,ColorConverter const & cc,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 84–103

```
98 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
99 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
101 Объявляет — reader_t reader = make_reader(file_name, settings, read_and_convert_t{cc});
102 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659219"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 113 · function

```
void boost::gil::read_and_convert_view(String const & file_name,View const & view,ColorConverter const & cc,FormatTag const & tag,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 113–132

```
127 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
128 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
130 Объявляет — reader_t reader = make_reader(file_name, tag, read_and_convert_t{cc});
131 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659220"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 142 · function

```
void boost::gil::read_and_convert_view(Device & device,View const & view,ColorConverter const & cc,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 142–161

```
156 Операция — using read_and_convert_t = detail::read_and_convert<ColorConverter>;
157 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
159 Объявляет — reader_t reader = make_reader(device, tag, read_and_convert_t{cc});
160 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659221"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 170 · function

```
void boost::gil::read_and_convert_view(String const & file_name,View const & view,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 170–188

```
183 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
184 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
186 Объявляет — reader_t reader = make_reader(file_name, settings, read_and_convert_t{});
187 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659222"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 197 · function

```
void boost::gil::read_and_convert_view(Device & device,View const & view,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 197–215

```
210 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
211 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
213 Объявляет — reader_t reader = make_reader(device, settings, read_and_convert_t{});
214 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659223"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 224 · function

```
void boost::gil::read_and_convert_view(String const & file_name,View const & view,FormatTag const & tag,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 224–242

```
237 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
238 Операция — using reader_t = typename get_reader<String, FormatTag, read_and_convert_t>::type;
240 Объявляет — reader_t reader = make_reader(file_name, tag, read_and_convert_t{});
241 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659224"></a>

## boost::gil::read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_and_convert_view.hpp, строка 251 · function

```
void boost::gil::read_and_convert_view(Device & device,View const & view,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 251–269

```
264 Операция — using read_and_convert_t = detail::read_and_convert<default_color_converter>;
265 Операция — using reader_t = typename get_reader<Device, FormatTag, read_and_convert_t>::type;
267 Объявляет — reader_t reader = make_reader(device, tag, read_and_convert_t{});
268 Вызывает read_and_convert_view(reader, view)
```

<a id="sym-1659225"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 32 · function

```
void boost::gil::read_image(Reader reader,Image & img,typename std::enable_if<mp11::mp_and<detail::is_reader<Reader>,is_format_tag<typename Reader::format_tag_t>,is_read_supported<typename get_pixel_type<typename Image::view_t>::type,typename Reader::format_tag_t>>::value>::type * =nullptr)
```

AST · строки 32–49

```
47 Вызывает reader.init_image(img, reader._settings)
48 Вызывает reader.apply(view(img))
```

<a id="sym-1659226"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 58 · function

```
void boost::gil::read_image(Device & file,Image & img,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>,is_read_supported<typename get_pixel_type<typename Image::view_t>::type,FormatTag>>::value>::type * =nullptr)
```

AST · строки 58–81

```
76 Операция — using reader_t = typename get_reader<Device, FormatTag, detail::read_and_no_convert>::type;
79 Объявляет — reader_t reader = make_reader(file, settings, detail::read_and_no_convert());
80 Вызывает read_image(reader, img)
```

<a id="sym-1659227"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 90 · function

```
void boost::gil::read_image(Device & file,Image & img,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>,is_read_supported<typename get_pixel_type<typename Image::view_t>::type,FormatTag>>::value>::type * =nullptr)
```

AST · строки 90–110

```
105 Операция — using reader_t = typename get_reader<Device, FormatTag, detail::read_and_no_convert>::type;
108 Объявляет — reader_t reader = make_reader(file, tag, detail::read_and_no_convert());
109 Вызывает read_image(reader, img)
```

<a id="sym-1659228"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 119 · function

```
void boost::gil::read_image(String const & file_name,Image & img,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>,is_read_supported<typename get_pixel_type<typename Image::view_t>::type,FormatTag>>::value>::type * =nullptr)
```

AST · строки 119–142

```
137 Операция — using reader_t = typename get_reader<String, FormatTag, detail::read_and_no_convert>::type;
140 Объявляет — reader_t reader = make_reader(file_name, settings, detail::read_and_no_convert());
141 Вызывает read_image(reader, img)
```

<a id="sym-1659229"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 151 · function

```
void boost::gil::read_image(String const & file_name,Image & img,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>,is_read_supported<typename get_pixel_type<typename Image::view_t>::type,FormatTag>>::value>::type * =nullptr)
```

AST · строки 151–169

```
164 Операция — using reader_t = typename get_reader<String, FormatTag, detail::read_and_no_convert>::type;
167 Объявляет — reader_t reader = make_reader(file_name, tag, detail::read_and_no_convert());
168 Вызывает read_image(reader, img)
```

<a id="sym-1659230"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 175 · function

```
void boost::gil::read_image(Reader & reader,any_image<Images...> & images,typename std::enable_if<mp11::mp_and<detail::is_dynamic_image_reader<Reader>,is_format_tag<typename Reader::format_tag_t>>::value>::type * =nullptr)
```

Передаёт управление reader.apply с аргументами images. Сам вызов записан как отдельная инструкция.

AST · строки 175–186

```
185 Вызывает reader.apply(images)
```

<a id="sym-1659231"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 195 · function

```
void boost::gil::read_image(Device & file,any_image<Images...> & images,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 195–212

```
208 Операция — using reader_t = typename get_dynamic_image_reader<Device, FormatTag>::type;
210 Объявляет — reader_t reader = make_dynamic_image_reader(file, settings);
211 Вызывает read_image(reader, images)
```

<a id="sym-1659232"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 221 · function

```
void boost::gil::read_image(Device & file,any_image<Images...> & images,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 221–235

```
231 Операция — using reader_t = typename get_dynamic_image_reader<Device, FormatTag>::type;
233 Объявляет — reader_t reader = make_dynamic_image_reader(file, tag);
234 Вызывает read_image(reader, images)
```

<a id="sym-1659233"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 244 · function

```
void boost::gil::read_image(String const & file_name,any_image<Images...> & images,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 244–261

```
257 Операция — using reader_t = typename get_dynamic_image_reader<String, FormatTag>::type;
259 Объявляет — reader_t reader = make_dynamic_image_reader(file_name, settings);
260 Вызывает read_image(reader, images)
```

<a id="sym-1659234"></a>

## boost::gil::read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image.hpp, строка 270 · function

```
void boost::gil::read_image(String const & file_name,any_image<Images...> & images,FormatTag const & tag,typename std::enable_if<mp11::mp_and<detail::is_supported_path_spec<String>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 270–284

```
280 Операция — using reader_t = typename get_dynamic_image_reader<String, FormatTag>::type;
282 Объявляет — reader_t reader = make_dynamic_image_reader(file_name, tag);
283 Вызывает read_image(reader, images)
```

<a id="sym-1659235"></a>

## boost::gil::read_image_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image_info.hpp, строка 30 · function

```
get_reader_backend<Device,FormatTag>::type boost::gil::read_image_info(Device & file,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

Возвращает результат make_reader_backend с аргументами file, settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–42

```
41 Возвращает make_reader_backend(file, settings)
```

<a id="sym-1659236"></a>

## boost::gil::read_image_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image_info.hpp, строка 51 · function

```
get_reader_backend<Device,FormatTag>::type boost::gil::read_image_info(Device & file,FormatTag const &,typename std::enable_if<mp11::mp_and<detail::is_adaptable_input_device<FormatTag,Device>,is_format_tag<FormatTag>>::value>::type * =nullptr)
```

AST · строки 51–63

```
62 Возвращает read_image_info(file, image_read_settings<FormatTag>())
```

<a id="sym-1659237"></a>

## boost::gil::read_image_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image_info.hpp, строка 72 · function

```
get_reader_backend<String,FormatTag>::type boost::gil::read_image_info(String const & file_name,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

Возвращает результат make_reader_backend с аргументами file_name, settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–85

```
84 Возвращает make_reader_backend(file_name, settings)
```

<a id="sym-1659238"></a>

## boost::gil::read_image_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_image_info.hpp, строка 94 · function

```
get_reader_backend<String,FormatTag>::type boost::gil::read_image_info(String const & file_name,FormatTag const &,typename std::enable_if<mp11::mp_and<is_format_tag<FormatTag>,detail::is_supported_path_spec<String>>::value>::type * =nullptr)
```

AST · строки 94–106

```
105 Возвращает read_image_info(file_name, image_read_settings<FormatTag>())
```

<a id="sym-1659239"></a>

## boost::gil::read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_view.hpp, строка 31 · function

```
void boost::gil::read_view(Reader reader,View const & view,typename std::enable_if<mp11::mp_and<detail::is_reader<Reader>,typename is_format_tag<typename Reader::format_tag_t>::type,typename is_read_supported<typename get_pixel_type<View>::type,typename Reader::format_tag_t>::type>::value>::type * =nullptr)
```

AST · строки 31–49

```
46 Вызывает reader.check_image_size(view.dimensions())
47 Вызывает reader.init_view(view, reader._settings)
48 Вызывает reader.apply(view)
```

<a id="sym-1659240"></a>

## boost::gil::read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_view.hpp, строка 58 · function

```
void boost::gil::read_view(Device & file,View const & view,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<detail::is_read_device<FormatTag,Device>,typename is_format_tag<FormatTag>::type,typename is_read_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 58–81

```
76 Операция — using reader_t = typename get_reader<Device, FormatTag, detail::read_and_no_convert>::type;
79 Объявляет — reader_t reader = make_reader(file, settings, detail::read_and_no_convert());
80 Вызывает read_view(reader, view)
```

<a id="sym-1659241"></a>

## boost::gil::read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_view.hpp, строка 90 · function

```
void boost::gil::read_view(Device & file,View const & view,FormatTag const & tag,typename std::enable_if<mp11::mp_and<typename is_format_tag<FormatTag>::type,detail::is_read_device<FormatTag,Device>,typename is_read_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 90–109

```
104 Операция — using reader_t = typename get_reader<Device, FormatTag, detail::read_and_no_convert>::type;
107 Объявляет — reader_t reader = make_reader(file, tag, detail::read_and_no_convert());
108 Вызывает read_view(reader, view)
```

<a id="sym-1659242"></a>

## boost::gil::read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_view.hpp, строка 118 · function

```
void boost::gil::read_view(String const & file_name,View const & view,image_read_settings<FormatTag> const & settings,typename std::enable_if<mp11::mp_and<typename detail::is_supported_path_spec<String>::type,typename is_format_tag<FormatTag>::type,typename is_read_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 118–141

```
136 Операция — using reader_t = typename get_reader<String, FormatTag, detail::read_and_no_convert>::type;
139 Объявляет — reader_t reader = make_reader(file_name, settings, detail::read_and_no_convert());
140 Вызывает read_view(reader, view)
```

<a id="sym-1659243"></a>

## boost::gil::read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/read_view.hpp, строка 150 · function

```
void boost::gil::read_view(String const & file_name,View const & view,FormatTag const & tag,typename std::enable_if<mp11::mp_and<typename detail::is_supported_path_spec<String>::type,typename is_format_tag<FormatTag>::type,typename is_read_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 150–170

```
165 Операция — using reader_t = typename get_reader<String, FormatTag, detail::read_and_no_convert>::type;
168 Объявляет — reader_t reader = make_reader(file_name, tag, detail::read_and_no_convert());
169 Вызывает read_view(reader, view)
```

<a id="sym-1659244"></a>

## boost::gil::reader_base::reader_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/reader_base.hpp, строка 35 · function

```
boost::gil::reader_base::reader_base()
```

AST · строки 35–37

```
36 Инициализирует — :_cc_policy()
37 Пустое тело функции.
```

<a id="sym-1659245"></a>

## boost::gil::reader_base::reader_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/reader_base.hpp, строка 42 · function

```
boost::gil::reader_base::reader_base(const ConversionPolicy & cc)
```

AST · строки 42–44

```
43 Инициализирует — :_cc_policy( cc )
44 Пустое тело функции.
```

<a id="sym-1659246"></a>

## boost::gil::reader_base::init_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/reader_base.hpp, строка 53 · function

```
void boost::gil::reader_base::init_image(Image & img,const image_read_settings<FormatTag> & settings)
```

AST · строки 53–64

```
59 Вызывает BOOST_ASSERT(settings._dim.x && settings._dim.y)
61 Вызывает img.recreate( settings._dim.x , settings._dim.y )
```

<a id="sym-1659247"></a>

## boost::gil::reader_base::init_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/reader_base.hpp, строка 67 · function

```
void boost::gil::reader_base::init_view(const View & view,const image_read_settings<FormatTag> &)
```

AST · строки 67–72

```
71 Вызывает setup( view.dimensions() )
```

<a id="sym-1659248"></a>

## boost::gil::reader_base::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/reader_base.hpp, строка 76 · function

```
void boost::gil::reader_base::setup(point_t const &)
```

AST · строки 76–89

```
77 Пустое тело функции.
```

<a id="sym-1659249"></a>

## boost::gil::reader_base::check_coordinates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/reader_base.hpp, строка 91 · function

```
void boost::gil::reader_base::check_coordinates(point_t const &)
```

AST · строки 91–116

```
92 Пустое тело функции.
```

<a id="sym-1659250"></a>

## boost::gil::detail::row_buffer_helper::row_buffer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 34 · function

```
boost::gil::detail::row_buffer_helper::row_buffer_helper(std::size_t width,bool)
```

AST · строки 34–38

```
37 Инициализирует — : _row_buffer( width )
38 Пустое тело функции.
```

<a id="sym-1659251"></a>

## boost::gil::detail::row_buffer_helper::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 40 · function

```
element_t * boost::gil::detail::row_buffer_helper::data()
```

AST · строки 40–40

```
40 Возвращает &_row_buffer[0]
```

<a id="sym-1659252"></a>

## boost::gil::detail::row_buffer_helper::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 42 · function

```
iterator_t boost::gil::detail::row_buffer_helper::begin()
```

Возвращает результат _row_buffer.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает _row_buffer.begin()
```

<a id="sym-1659253"></a>

## boost::gil::detail::row_buffer_helper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 43 · function

```
iterator_t boost::gil::detail::row_buffer_helper::end()
```

Возвращает результат _row_buffer.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает _row_buffer.end()
```

<a id="sym-1659254"></a>

## boost::gil::detail::row_buffer_helper::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 45 · function

```
buffer_t & boost::gil::detail::row_buffer_helper::buffer()
```

Границы Ctags · строки 45–45

```
45 Возвращает _row_buffer
```

<a id="sym-1659255"></a>

## boost::gil::detail::row_buffer_helper::row_buffer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 67 · function

```
boost::gil::detail::row_buffer_helper::row_buffer_helper(std::size_t width,bool in_bytes)
```

AST · строки 67–80

```
68 Инициализирует — : _c{( width * pixel_bit_size< pixel_type >::value) >> 3} , _r{width * pixel_bit_size< pixel_type >::value - (_c << 3)}
71 Если (in_bytes)
73   Вызывает _row_buffer.resize(width)
75 Иначе
78   Вызывает _row_buffer.resize(_c + (_r != 0))
```

<a id="sym-1659256"></a>

## boost::gil::detail::row_buffer_helper::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 82 · function

```
element_t * boost::gil::detail::row_buffer_helper::data()
```

AST · строки 82–82

```
82 Возвращает &_row_buffer[0]
```

<a id="sym-1659257"></a>

## boost::gil::detail::row_buffer_helper::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 84 · function

```
iterator_t boost::gil::detail::row_buffer_helper::begin()
```

AST · строки 84–84

```
84 Возвращает iterator_t( &_row_buffer.front(),0 )
```

<a id="sym-1659258"></a>

## boost::gil::detail::row_buffer_helper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 85 · function

```
iterator_t boost::gil::detail::row_buffer_helper::end()
```

AST · строки 85–87

```
85 Возвращает _r == 0 ? iterator_t( &_row_buffer.back() + 1, 0 ) : iterator_t( &_row_buffer.back() , (int) _r )
```

<a id="sym-1659259"></a>

## boost::gil::detail::row_buffer_helper::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 89 · function

```
buffer_t & boost::gil::detail::row_buffer_helper::buffer()
```

Границы Ctags · строки 89–89

```
89 Возвращает _row_buffer
```

<a id="sym-1659260"></a>

## boost::gil::detail::row_buffer_helper::row_buffer_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 123 · function

```
boost::gil::detail::row_buffer_helper::row_buffer_helper(std::size_t width,bool in_bytes)
```

AST · строки 123–148

```
126 Инициализирует — : _c( ( width * num_channels< pixel_type >::value * channel_type< pixel_type >::type::num_bits ) >> 3 ) , _r( width * num_channels< pixel_type >::value * channel_type< pixel_type >::type::num_bits - ( _c << 3 ) )
139 Если ( in_bytes )
141   Вызывает _row_buffer.resize( width )
143 Иначе
146   Вызывает _row_buffer.resize( _c + ( _r!=0 ))
```

<a id="sym-1659261"></a>

## boost::gil::detail::row_buffer_helper::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 150 · function

```
element_t * boost::gil::detail::row_buffer_helper::data()
```

AST · строки 150–150

```
150 Возвращает &_row_buffer[0]
```

<a id="sym-1659262"></a>

## boost::gil::detail::row_buffer_helper::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 152 · function

```
iterator_t boost::gil::detail::row_buffer_helper::begin()
```

AST · строки 152–152

```
152 Возвращает iterator_t( &_row_buffer.front(),0 )
```

<a id="sym-1659263"></a>

## boost::gil::detail::row_buffer_helper::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 153 · function

```
iterator_t boost::gil::detail::row_buffer_helper::end()
```

AST · строки 153–155

```
153 Возвращает _r == 0 ? iterator_t( &_row_buffer.back() + 1, 0 ) : iterator_t( &_row_buffer.back() , (int) _r )
```

<a id="sym-1659264"></a>

## boost::gil::detail::row_buffer_helper::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 157 · function

```
buffer_t & boost::gil::detail::row_buffer_helper::buffer()
```

Границы Ctags · строки 157–157

```
157 Возвращает _row_buffer
```

<a id="sym-1659265"></a>

## boost::gil::detail::row_buffer_helper_view::row_buffer_helper_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 175 · function

```
boost::gil::detail::row_buffer_helper_view::row_buffer_helper_view(std::size_t width,bool in_bytes)
```

AST · строки 175–177

```
176 Инициализирует — : row_buffer_helper<typename View::value_type>(width, in_bytes)
177 Пустое тело функции.
```

<a id="sym-1659266"></a>

## boost::gil::detail::row_buffer_helper_view::row_buffer_helper_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/row_buffer_helper.hpp, строка 190 · function

```
boost::gil::detail::row_buffer_helper_view::row_buffer_helper_view(std::size_t width,bool in_bytes)
```

AST · строки 190–192

```
191 Инициализирует — : row_buffer_helper<typename View::reference>(width, in_bytes)
192 Пустое тело функции.
```

<a id="sym-1659267"></a>

## boost::gil::scanline_read_iterator::scanline_read_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/scanline_read_iterator.hpp, строка 40 · function

```
boost::gil::scanline_read_iterator::scanline_read_iterator(Reader & reader,int pos=0)
```

AST · строки 40–45

```
41 Инициализирует — : reader_(reader), pos_(pos)
43 Записывает в buffer_ значение std::make_shared<buffer_t>(buffer_t(reader_._scanline_length))
44 Записывает в buffer_start_ значение &buffer_->front()
```

<a id="sym-1659268"></a>

## boost::gil::scanline_read_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/scanline_read_iterator.hpp, строка 50 · function

```
void boost::gil::scanline_read_iterator::increment()
```

AST · строки 50–61

```
52 Если (skip_scanline_)
54   Вызывает reader_.skip(buffer_start_, pos_)
57 Операция — ++pos_
59 Записывает в skip_scanline_ значение true
60 Записывает в read_scanline_ значение true
```

<a id="sym-1659269"></a>

## boost::gil::scanline_read_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/scanline_read_iterator.hpp, строка 63 · function

```
bool boost::gil::scanline_read_iterator::equal(scanline_read_iterator const & rhs) const
```

Результат определяет оператор == для левого операнда pos_ и правого операнда rhs.pos_.

AST · строки 63–66

```
65 Возвращает pos_ == rhs.pos_
```

<a id="sym-1659270"></a>

## boost::gil::scanline_read_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/scanline_read_iterator.hpp, строка 68 · function

```
base_t::reference boost::gil::scanline_read_iterator::dereference() const
```

AST · строки 68–78

```
70 Если (read_scanline_)
72   Вызывает reader_.read(buffer_start_, pos_)
74 Записывает в skip_scanline_ значение false
75 Записывает в read_scanline_ значение false
77 Возвращает buffer_start_
```

<a id="sym-1659271"></a>

## boost::gil::double_zero::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/typedefs.hpp, строка 24 · function

```
double boost::gil::double_zero::apply()
```

AST · строки 24–24

```
24 Возвращает 0.0
```

<a id="sym-1659272"></a>

## boost::gil::double_one::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/typedefs.hpp, строка 25 · function

```
double boost::gil::double_one::apply()
```

AST · строки 25–25

```
25 Возвращает 1.0
```

<a id="sym-1659273"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 25 · function

```
void boost::gil::write_view(Writer & writer,View const & view,typename std::enable_if<mp11::mp_and<typename detail::is_writer<Writer>::type,typename is_format_tag<typename Writer::format_tag_t>::type,typename is_write_supported<typename get_pixel_type<View>::type,typename Writer::format_tag_t>::type>::value>::type * =nullptr)
```

Передаёт управление writer.apply с аргументами view. Сам вызов записан как отдельная инструкция.

AST · строки 25–41

```
40 Вызывает writer.apply(view)
```

<a id="sym-1659274"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 46 · function

```
void boost::gil::write_view(Device & device,View const & view,FormatTag const & tag,typename std::enable_if<mp11::mp_and<typename detail::is_write_device<FormatTag,Device>::type,typename is_format_tag<FormatTag>::type,typename is_write_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 46–64

```
61 Операция — using writer_t = typename get_writer<Device, FormatTag>::type;
62 Объявляет — writer_t writer = make_writer(device, tag);
63 Вызывает write_view(writer, view)
```

<a id="sym-1659275"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 69 · function

```
void boost::gil::write_view(String const & file_name,View const & view,FormatTag const & tag,typename std::enable_if<mp11::mp_and<typename detail::is_supported_path_spec<String>::type,typename is_format_tag<FormatTag>::type,typename is_write_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 69–87

```
84 Операция — using writer_t = typename get_writer<String, FormatTag>::type;
85 Объявляет — writer_t writer = make_writer(file_name, tag);
86 Вызывает write_view(writer, view)
```

<a id="sym-1659276"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 92 · function

```
void boost::gil::write_view(Device & device,View const & view,image_write_info<FormatTag,Log> const & info,typename std::enable_if<mp11::mp_and<typename detail::is_write_device<FormatTag,Device>::type,typename is_format_tag<FormatTag>::type,typename is_write_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 92–111

```
108 Операция — using writer_t = typename get_writer<Device, FormatTag>::type;
109 Объявляет — writer_t writer = make_writer(device, info);
110 Вызывает write_view(writer, view)
```

<a id="sym-1659277"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 116 · function

```
void boost::gil::write_view(String const & file_name,View const & view,image_write_info<FormatTag,Log> const & info,typename std::enable_if<mp11::mp_and<typename detail::is_supported_path_spec<String>::type,typename is_format_tag<FormatTag>::type,typename is_write_supported<typename get_pixel_type<View>::type,FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 116–135

```
132 Операция — using writer_t = typename get_writer<String, FormatTag>::type;
133 Объявляет — writer_t writer = make_writer(file_name, info);
134 Вызывает write_view(writer, view)
```

<a id="sym-1659278"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 142 · function

```
void boost::gil::write_view(Writer & writer,any_image_view<Views...> const & view,typename std::enable_if<mp11::mp_and<typename detail::is_dynamic_image_writer<Writer>::type,typename is_format_tag<typename Writer::format_tag_t>::type>::value>::type * =nullptr)
```

Передаёт управление writer.apply с аргументами view. Сам вызов записан как отдельная инструкция.

AST · строки 142–153

```
152 Вызывает writer.apply(view)
```

<a id="sym-1659279"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 158 · function

```
void boost::gil::write_view(Device & device,any_image_view<Views...> const & views,FormatTag const & tag,typename std::enable_if<mp11::mp_and<typename detail::is_write_device<FormatTag,Device>::type,typename is_format_tag<FormatTag>::type>::value>::type * =0)
```

AST · строки 158–172

```
169 Операция — using writer_t = typename get_dynamic_image_writer<Device, FormatTag>::type;
170 Объявляет — writer_t writer = make_dynamic_image_writer(device, tag);
171 Вызывает write_view(writer, views)
```

<a id="sym-1659280"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 176 · function

```
void boost::gil::write_view(String const & file_name,any_image_view<Views...> const & views,FormatTag const & tag,typename std::enable_if<mp11::mp_and<typename detail::is_supported_path_spec<String>::type,typename is_format_tag<FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 176–190

```
187 Операция — using writer_t = typename get_dynamic_image_writer<String, FormatTag>::type;
188 Объявляет — writer_t writer = make_dynamic_image_writer(file_name, tag);
189 Вызывает write_view(writer, views)
```

<a id="sym-1659281"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 196 · function

```
void boost::gil::write_view(Device & device,any_image_view<Views...> const & views,image_write_info<FormatTag,Log> const & info,typename std::enable_if<mp11::mp_and<typename detail::is_write_device<FormatTag,Device>::type,typename is_format_tag<FormatTag>::type>::value>::type * =0)
```

AST · строки 196–210

```
207 Операция — using writer_t = typename get_dynamic_image_writer<Device, FormatTag>::type;
208 Объявляет — writer_t writer = make_dynamic_image_writer(device, info);
209 Вызывает write_view(writer, views)
```

<a id="sym-1659282"></a>

## boost::gil::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/io/write_view.hpp, строка 214 · function

```
void boost::gil::write_view(String const & file_name,any_image_view<Views...> const & views,image_write_info<FormatTag,Log> const & info,typename std::enable_if<mp11::mp_and<typename detail::is_supported_path_spec<String>::type,typename is_format_tag<FormatTag>::type>::value>::type * =nullptr)
```

AST · строки 214–228

```
225 Операция — using writer_t = typename get_dynamic_image_writer<String, FormatTag>::type;
226 Объявляет — writer_t writer = make_dynamic_image_writer(file_name, info);
227 Вызывает write_view(writer, views)
```

<a id="sym-1659283"></a>

## boost::gil::iterator_from_2d::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 59 · function

```
std::ptrdiff_t boost::gil::iterator_from_2d::width() const
```

AST · строки 59–59

```
59 Возвращает _width
```

<a id="sym-1659284"></a>

## boost::gil::iterator_from_2d::x_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 60 · function

```
std::ptrdiff_t boost::gil::iterator_from_2d::x_pos() const
```

AST · строки 60–60

```
60 Возвращает _coords.x
```

<a id="sym-1659285"></a>

## boost::gil::iterator_from_2d::y_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 61 · function

```
std::ptrdiff_t boost::gil::iterator_from_2d::y_pos() const
```

AST · строки 61–61

```
61 Возвращает _coords.y
```

<a id="sym-1659286"></a>

## boost::gil::iterator_from_2d::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 65 · function

```
reference boost::gil::iterator_from_2d::operator [](difference_type d) const
```

AST · строки 65–65

```
65 Возвращает *(*this+d)
```

<a id="sym-1659287"></a>

## boost::gil::iterator_from_2d::is_1d_traversable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 67 · function

```
bool boost::gil::iterator_from_2d::is_1d_traversable() const
```

AST · строки 67–67

```
67 Возвращает _p.is_1d_traversable(width())
```

<a id="sym-1659288"></a>

## boost::gil::iterator_from_2d::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 68 · function

```
x_iterator & boost::gil::iterator_from_2d::x()
```

Возвращает результат _p.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–68

```
68 Возвращает _p.x()
```

<a id="sym-1659289"></a>

## boost::gil::iterator_from_2d::iterator_from_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 70 · prototype

```
boost::gil::iterator_from_2d::iterator_from_2d()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1659290"></a>

## boost::gil::iterator_from_2d::iterator_from_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 71 · function

```
boost::gil::iterator_from_2d::iterator_from_2d(const Loc2 & p,std::ptrdiff_t width,std::ptrdiff_t x=0,std::ptrdiff_t y=0)
```

AST · строки 71–71

```
71 Инициализирует — : _coords(x,y), _width(width), _p(p)
71 Пустое тело функции.
```

<a id="sym-1659291"></a>

## boost::gil::iterator_from_2d::iterator_from_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 72 · function

```
boost::gil::iterator_from_2d::iterator_from_2d(const iterator_from_2d & pit)
```

AST · строки 72–72

```
72 Инициализирует — : _coords(pit._coords), _width(pit._width), _p(pit._p)
72 Пустое тело функции.
```

<a id="sym-1659292"></a>

## boost::gil::iterator_from_2d::iterator_from_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 73 · function

```
boost::gil::iterator_from_2d::iterator_from_2d(const iterator_from_2d<Loc> & pit)
```

AST · строки 73–73

```
73 Инициализирует — : _coords(pit._coords), _width(pit._width), _p(pit._p)
73 Пустое тело функции.
```

<a id="sym-1659293"></a>

## boost::gil::iterator_from_2d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 74 · prototype

```
iterator_from_2d & boost::gil::iterator_from_2d::operator =(iterator_from_2d const & other)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1659294"></a>

## boost::gil::iterator_from_2d::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 79 · function

```
reference boost::gil::iterator_from_2d::dereference() const
```

AST · строки 79–79

```
79 Возвращает *_p
```

<a id="sym-1659295"></a>

## boost::gil::iterator_from_2d::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 80 · function

```
void boost::gil::iterator_from_2d::increment()
```

AST · строки 80–88

```
81 Операция — ++_coords.x
82 Операция — ++_p.x()
83 Если (_coords.x>=_width)
84   Записывает в _coords.x значение 0
85   Операция — ++_coords.y
86   Обновляет _p операцией += с point_t(-_width,1)
```

<a id="sym-1659296"></a>

## boost::gil::iterator_from_2d::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 89 · function

```
void boost::gil::iterator_from_2d::decrement()
```

AST · строки 89–97

```
90 Операция — --_coords.x
91 Операция — --_p.x()
92 Если (_coords.x<0)
93   Записывает в _coords.x значение _width-1
94   Операция — --_coords.y
95   Обновляет _p операцией += с point_t(_width,-1)
```

<a id="sym-1659297"></a>

## boost::gil::iterator_from_2d::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 99 · function

```
BOOST_FORCEINLINE void boost::gil::iterator_from_2d::advance(difference_type d)
```

AST · строки 99–112

```
100 Если (_width==0)
100   Завершает вызов без значения
101 Объявляет — point_t delta;
102 Если (_coords.x+d>=0)
103   Записывает в delta.x значение (_coords.x+(std::ptrdiff_t)d)%_width - _coords.x
104   Записывает в delta.y значение (_coords.x+(std::ptrdiff_t)d)/_width
105 Иначе
106   Записывает в delta.x значение (_coords.x+(std::ptrdiff_t)d*(1-_width))%_width -_coords.x
107   Записывает в delta.y значение -(_width-_coords.x-(std::ptrdiff_t)d-1)/_width
109 Обновляет _p операцией += с delta
110 Обновляет _coords.x операцией += с delta.x
111 Обновляет _coords.y операцией += с delta.y
```

<a id="sym-1659298"></a>

## boost::gil::iterator_from_2d::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 114 · function

```
difference_type boost::gil::iterator_from_2d::distance_to(const iterator_from_2d & it) const
```

AST · строки 114–117

```
115 Если (_width==0)
115   Возвращает 0
116 Возвращает (it.y_pos()-_coords.y)*_width + (it.x_pos()-_coords.x)
```

<a id="sym-1659299"></a>

## boost::gil::iterator_from_2d::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/iterator_from_2d.hpp, строка 119 · function

```
bool boost::gil::iterator_from_2d::equal(iterator_from_2d const & it) const
```

AST · строки 119–123

```
121 Вызывает BOOST_ASSERT(_width == it.width())
122 Возвращает _coords == it._coords && _p == it._p
```

<a id="sym-1659300"></a>

## boost::gil::memunit_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 23 · prototype

```
std::ptrdiff_t boost::gil::memunit_step(const P *)
```

Комментарий исходника

```
forward declarations
```

<a id="sym-1659301"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 24 · prototype

```
P * boost::gil::memunit_advanced(const P * p,std::ptrdiff_t diff)
```

[Разбор связанной реализации](symbols-1660.md#sym-1659408)

Комментарий исходника

```
forward declarations
```

<a id="sym-1659302"></a>

## boost::gil::memunit_advanced_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 25 · prototype

```
P & boost::gil::memunit_advanced_ref(P * p,std::ptrdiff_t diff)
```

[Разбор связанной реализации](symbols-1660.md#sym-1659409)

Комментарий исходника

```
forward declarations
```

<a id="sym-1659303"></a>

## boost::gil::pixel_2d_locator_base::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 131 · function

```
bool boost::gil::pixel_2d_locator_base::operator !=(const Loc & p) const
```

AST · строки 131–131

```
131 Возвращает !(concrete()==p)
```

<a id="sym-1659304"></a>

## boost::gil::pixel_2d_locator_base::x_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 133 · function

```
x_iterator boost::gil::pixel_2d_locator_base::x_at(x_coord_t dx,y_coord_t dy) const
```

AST · строки 133–133

```
133 Объявляет — Loc tmp=concrete();
133 Обновляет tmp операцией += с point_t(dx,dy)
133 Возвращает tmp.x()
```

<a id="sym-1659305"></a>

## boost::gil::pixel_2d_locator_base::x_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 134 · function

```
x_iterator boost::gil::pixel_2d_locator_base::x_at(const difference_type & d) const
```

AST · строки 134–134

```
134 Объявляет — Loc tmp=concrete();
134 Обновляет tmp операцией += с d
134 Возвращает tmp.x()
```

<a id="sym-1659306"></a>

## boost::gil::pixel_2d_locator_base::y_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 135 · function

```
y_iterator boost::gil::pixel_2d_locator_base::y_at(x_coord_t dx,y_coord_t dy) const
```

AST · строки 135–135

```
135 Объявляет — Loc tmp=concrete();
135 Обновляет tmp операцией += с point_t(dx,dy)
135 Возвращает tmp.y()
```

<a id="sym-1659307"></a>

## boost::gil::pixel_2d_locator_base::y_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 136 · function

```
y_iterator boost::gil::pixel_2d_locator_base::y_at(const difference_type & d) const
```

AST · строки 136–136

```
136 Объявляет — Loc tmp=concrete();
136 Обновляет tmp операцией += с d
136 Возвращает tmp.y()
```

<a id="sym-1659308"></a>

## boost::gil::pixel_2d_locator_base::xy_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 137 · function

```
Loc boost::gil::pixel_2d_locator_base::xy_at(x_coord_t dx,y_coord_t dy) const
```

AST · строки 137–137

```
137 Объявляет — Loc tmp=concrete();
137 Обновляет tmp операцией += с point_t(dx,dy)
137 Возвращает tmp
```

<a id="sym-1659309"></a>

## boost::gil::pixel_2d_locator_base::xy_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 138 · function

```
Loc boost::gil::pixel_2d_locator_base::xy_at(const difference_type & d) const
```

AST · строки 138–138

```
138 Объявляет — Loc tmp=concrete();
138 Обновляет tmp операцией += с d
138 Возвращает tmp
```

<a id="sym-1659310"></a>

## boost::gil::pixel_2d_locator_base::axis_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 140 · function

```
axis<D>::iterator & boost::gil::pixel_2d_locator_base::axis_iterator()
```

Границы Ctags · строки 140–140

```
140 Возвращает detail::locator_axis<D,Loc>()(concrete())
```

<a id="sym-1659311"></a>

## boost::gil::pixel_2d_locator_base::axis_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 141 · function

```
axis<D>::iterator const & boost::gil::pixel_2d_locator_base::axis_iterator() const
```

Границы Ctags · строки 141–141

```
141 Возвращает detail::locator_axis<D,Loc>()(concrete())
```

<a id="sym-1659312"></a>

## boost::gil::pixel_2d_locator_base::axis_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 142 · function

```
axis<D>::iterator boost::gil::pixel_2d_locator_base::axis_iterator(point_t const & p) const
```

AST · строки 142–142

```
142 Возвращает detail::locator_axis<D,Loc>()(concrete(),p)
```

<a id="sym-1659313"></a>

## boost::gil::pixel_2d_locator_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 144 · function

```
reference boost::gil::pixel_2d_locator_base::operator ()(x_coord_t dx,y_coord_t dy) const
```

AST · строки 144–144

```
144 Возвращает *x_at(dx,dy)
```

<a id="sym-1659314"></a>

## boost::gil::pixel_2d_locator_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 145 · function

```
reference boost::gil::pixel_2d_locator_base::operator [](const difference_type & d) const
```

AST · строки 145–145

```
145 Возвращает *x_at(d.x,d.y)
```

<a id="sym-1659315"></a>

## boost::gil::pixel_2d_locator_base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 147 · function

```
reference boost::gil::pixel_2d_locator_base::operator *() const
```

AST · строки 147–147

```
147 Возвращает *concrete().x()
```

<a id="sym-1659316"></a>

## boost::gil::pixel_2d_locator_base::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 149 · function

```
Loc & boost::gil::pixel_2d_locator_base::operator +=(const difference_type & d)
```

Границы Ctags · строки 149–149

```
149 Обновляет concrete().x() операцией += с d.x
149 Обновляет concrete().y() операцией += с d.y
149 Возвращает concrete()
```

<a id="sym-1659317"></a>

## boost::gil::pixel_2d_locator_base::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 150 · function

```
Loc & boost::gil::pixel_2d_locator_base::operator -=(const difference_type & d)
```

Границы Ctags · строки 150–150

```
150 Обновляет concrete().x() операцией -= с d.x
150 Обновляет concrete().y() операцией -= с d.y
150 Возвращает concrete()
```

<a id="sym-1659318"></a>

## boost::gil::pixel_2d_locator_base::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 152 · function

```
Loc boost::gil::pixel_2d_locator_base::operator +(const difference_type & d) const
```

Возвращает результат xy_at с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает xy_at(d)
```

<a id="sym-1659319"></a>

## boost::gil::pixel_2d_locator_base::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 153 · function

```
Loc boost::gil::pixel_2d_locator_base::operator -(const difference_type & d) const
```

Возвращает результат xy_at с аргументами -d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает xy_at(-d)
```

<a id="sym-1659320"></a>

## boost::gil::pixel_2d_locator_base::cache_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 157 · function

```
cached_location_t boost::gil::pixel_2d_locator_base::cache_location(const difference_type & d) const
```

AST · строки 157–157

```
157 Возвращает d
```

<a id="sym-1659321"></a>

## boost::gil::pixel_2d_locator_base::cache_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 158 · function

```
cached_location_t boost::gil::pixel_2d_locator_base::cache_location(x_coord_t dx,y_coord_t dy) const
```

Возвращает результат difference_type с аргументами dx,dy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает difference_type(dx,dy)
```

<a id="sym-1659322"></a>

## boost::gil::pixel_2d_locator_base::concrete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 161 · function

```
Loc & boost::gil::pixel_2d_locator_base::concrete()
```

Границы Ctags · строки 161–161

```
161 Возвращает (Loc&)*this
```

<a id="sym-1659323"></a>

## boost::gil::pixel_2d_locator_base::concrete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 162 · function

```
const Loc & boost::gil::pixel_2d_locator_base::concrete() const
```

Границы Ctags · строки 162–162

```
162 Возвращает (const Loc&)*this
```

<a id="sym-1659324"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 176 · function

```
iterator & boost::gil::detail::locator_axis::operator ()(Loc & loc) const
```

Возвращает результат loc.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–176

```
176 Возвращает loc.x()
```

<a id="sym-1659325"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 177 · function

```
iterator const & boost::gil::detail::locator_axis::operator ()(const Loc & loc) const
```

Возвращает результат loc.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–177

```
177 Возвращает loc.x()
```

<a id="sym-1659326"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 178 · function

```
iterator boost::gil::detail::locator_axis::operator ()(Loc & loc,point_t const & d) const
```

Возвращает результат loc.x_at с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает loc.x_at(d)
```

<a id="sym-1659327"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 179 · function

```
iterator boost::gil::detail::locator_axis::operator ()(const Loc & loc,point_t const & d) const
```

Возвращает результат loc.x_at с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает loc.x_at(d)
```

<a id="sym-1659328"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 189 · function

```
iterator & boost::gil::detail::locator_axis::operator ()(Loc & loc) const
```

Возвращает результат loc.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189–189

```
189 Возвращает loc.y()
```

<a id="sym-1659329"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 190 · function

```
iterator const & boost::gil::detail::locator_axis::operator ()(const Loc & loc) const
```

Возвращает результат loc.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–190

```
190 Возвращает loc.y()
```

<a id="sym-1659330"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 191 · function

```
iterator boost::gil::detail::locator_axis::operator ()(Loc & loc,point_t const & d) const
```

Возвращает результат loc.y_at с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает loc.y_at(d)
```

<a id="sym-1659331"></a>

## boost::gil::detail::locator_axis::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 192 · function

```
iterator boost::gil::detail::locator_axis::operator ()(const Loc & loc,point_t const & d) const
```

Возвращает результат loc.y_at с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает loc.y_at(d)
```

<a id="sym-1659332"></a>

## boost::gil::memory_based_2d_locator::add_deref::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 248 · function

```
type boost::gil::memory_based_2d_locator::add_deref::make(const memory_based_2d_locator<StepIterator> & loc,const Deref & nderef)
```

AST · строки 248–250

```
249 Возвращает type(iterator_add_deref<StepIterator,Deref>::make(loc.y(),nderef))
```

<a id="sym-1659333"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 253 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator()
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1659334"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 254 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator(const StepIterator & yit)
```

AST · строки 254–254

```
254 Инициализирует — : _p(yit)
254 Пустое тело функции.
```

<a id="sym-1659335"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 255 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator(const memory_based_2d_locator<SI> & loc,coord_t y_step)
```

AST · строки 255–255

```
255 Инициализирует — : _p(loc.x(), loc.row_size()*y_step)
255 Пустое тело функции.
```

<a id="sym-1659336"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 256 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator(const memory_based_2d_locator<SI> & loc,coord_t x_step,coord_t y_step,bool transpose=false)
```

AST · строки 256–258

```
257 Инициализирует — : _p(make_step_iterator(loc.x(),(transpose ? loc.row_size() : loc.pixel_size())*x_step), (transpose ? loc.pixel_size() : loc.row_size())*y_step )
258 Пустое тело функции.
```

<a id="sym-1659337"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 260 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator(x_iterator xit,std::ptrdiff_t row_bytes)
```

AST · строки 260–260

```
260 Инициализирует — : _p(xit,row_bytes)
260 Пустое тело функции.
```

<a id="sym-1659338"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 261 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator(const memory_based_2d_locator<X> & pl)
```

AST · строки 261–261

```
261 Инициализирует — : _p(pl._p)
261 Пустое тело функции.
```

<a id="sym-1659339"></a>

## boost::gil::memory_based_2d_locator::memory_based_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 262 · function

```
boost::gil::memory_based_2d_locator::memory_based_2d_locator(const memory_based_2d_locator & pl)
```

AST · строки 262–262

```
262 Инициализирует — : _p(pl._p)
262 Пустое тело функции.
```

<a id="sym-1659340"></a>

## boost::gil::memory_based_2d_locator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 263 · prototype

```
memory_based_2d_locator & boost::gil::memory_based_2d_locator::operator =(memory_based_2d_locator const & other)
```

Явное объявление · строки 263–263

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1659341"></a>

## boost::gil::memory_based_2d_locator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 265 · function

```
bool boost::gil::memory_based_2d_locator::operator ==(const this_t & p) const
```

Результат определяет оператор == для левого операнда _p и правого операнда p._p.

AST · строки 265–265

```
265 Возвращает _p==p._p
```

<a id="sym-1659342"></a>

## boost::gil::memory_based_2d_locator::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 267 · function

```
x_iterator const & boost::gil::memory_based_2d_locator::x() const
```

Возвращает результат _p.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–267

```
267 Возвращает _p.base()
```

<a id="sym-1659343"></a>

## boost::gil::memory_based_2d_locator::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 268 · function

```
y_iterator const & boost::gil::memory_based_2d_locator::y() const
```

Границы Ctags · строки 268–268

```
268 Возвращает _p
```

<a id="sym-1659344"></a>

## boost::gil::memory_based_2d_locator::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 269 · function

```
x_iterator & boost::gil::memory_based_2d_locator::x()
```

Возвращает результат _p.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–269

```
269 Возвращает _p.base()
```

<a id="sym-1659345"></a>

## boost::gil::memory_based_2d_locator::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 270 · function

```
y_iterator & boost::gil::memory_based_2d_locator::y()
```

Границы Ctags · строки 270–270

```
270 Возвращает _p
```

<a id="sym-1659346"></a>

## boost::gil::memory_based_2d_locator::x_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 273 · function

```
x_iterator boost::gil::memory_based_2d_locator::x_at(x_coord_t dx,y_coord_t dy) const
```

AST · строки 273–273

```
273 Возвращает memunit_advanced(x(), offset(dx,dy))
```

<a id="sym-1659347"></a>

## boost::gil::memory_based_2d_locator::x_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 274 · function

```
x_iterator boost::gil::memory_based_2d_locator::x_at(const difference_type & d) const
```

AST · строки 274–274

```
274 Возвращает memunit_advanced(x(), offset(d.x,d.y))
```

<a id="sym-1659348"></a>

## boost::gil::memory_based_2d_locator::xy_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 275 · function

```
this_t boost::gil::memory_based_2d_locator::xy_at(x_coord_t dx,y_coord_t dy) const
```

AST · строки 275–275

```
275 Возвращает this_t(x_at( dx , dy ), row_size())
```

<a id="sym-1659349"></a>

## boost::gil::memory_based_2d_locator::xy_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 276 · function

```
this_t boost::gil::memory_based_2d_locator::xy_at(const difference_type & d) const
```

AST · строки 276–276

```
276 Возвращает this_t(x_at( d.x, d.y), row_size())
```

<a id="sym-1659350"></a>

## boost::gil::memory_based_2d_locator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 277 · function

```
reference boost::gil::memory_based_2d_locator::operator ()(x_coord_t dx,y_coord_t dy) const
```

AST · строки 277–277

```
277 Возвращает memunit_advanced_ref(x(),offset(dx,dy))
```

<a id="sym-1659351"></a>

## boost::gil::memory_based_2d_locator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 278 · function

```
reference boost::gil::memory_based_2d_locator::operator [](const difference_type & d) const
```

AST · строки 278–278

```
278 Возвращает memunit_advanced_ref(x(),offset(d.x,d.y))
```

<a id="sym-1659352"></a>

## boost::gil::memory_based_2d_locator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 279 · function

```
this_t & boost::gil::memory_based_2d_locator::operator +=(const difference_type & d)
```

Границы Ctags · строки 279–279

```
279 Вызывает memunit_advance(x(),offset(d.x,d.y))
279 Возвращает *this
```

<a id="sym-1659353"></a>

## boost::gil::memory_based_2d_locator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 280 · function

```
this_t & boost::gil::memory_based_2d_locator::operator -=(const difference_type & d)
```

Границы Ctags · строки 280–280

```
280 Вызывает memunit_advance(x(),offset(-d.x,-d.y))
280 Возвращает *this
```

<a id="sym-1659354"></a>

## boost::gil::memory_based_2d_locator::cache_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 284 · function

```
cached_location_t boost::gil::memory_based_2d_locator::cache_location(const difference_type & d) const
```

Возвращает результат offset с аргументами d.x,d.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает offset(d.x,d.y)
```

<a id="sym-1659355"></a>

## boost::gil::memory_based_2d_locator::cache_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 285 · function

```
cached_location_t boost::gil::memory_based_2d_locator::cache_location(x_coord_t dx,y_coord_t dy) const
```

Возвращает результат offset с аргументами dx,dy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает offset(dx,dy)
```

<a id="sym-1659356"></a>

## boost::gil::memory_based_2d_locator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 286 · function

```
reference boost::gil::memory_based_2d_locator::operator [](const cached_location_t & loc) const
```

AST · строки 286–286

```
286 Возвращает memunit_advanced_ref(x(),loc)
```

<a id="sym-1659357"></a>

## boost::gil::memory_based_2d_locator::row_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 289 · function

```
std::ptrdiff_t boost::gil::memory_based_2d_locator::row_size() const
```

AST · строки 289–289

```
289 Возвращает memunit_step(y())
```

<a id="sym-1659358"></a>

## boost::gil::memory_based_2d_locator::pixel_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 290 · function

```
std::ptrdiff_t boost::gil::memory_based_2d_locator::pixel_size() const
```

AST · строки 290–290

```
290 Возвращает memunit_step(x())
```

<a id="sym-1659359"></a>

## boost::gil::memory_based_2d_locator::is_1d_traversable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 292 · function

```
bool boost::gil::memory_based_2d_locator::is_1d_traversable(x_coord_t width) const
```

AST · строки 292–292

```
292 Возвращает row_size()-pixel_size()*width==0
```

<a id="sym-1659360"></a>

## boost::gil::memory_based_2d_locator::y_distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 295 · function

```
std::ptrdiff_t boost::gil::memory_based_2d_locator::y_distance_to(this_t const & p2,x_coord_t xDiff) const
```

AST · строки 295–300

```
297 Объявляет — std::ptrdiff_t rowDiff = memunit_distance(x(), p2.x()) - pixel_size() * xDiff;
298 Вызывает BOOST_ASSERT((rowDiff % row_size()) == 0)
299 Возвращает rowDiff / row_size()
```

<a id="sym-1659361"></a>

## boost::gil::memory_based_2d_locator::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/locator.hpp, строка 304 · function

```
std::ptrdiff_t boost::gil::memory_based_2d_locator::offset(x_coord_t x,y_coord_t y) const
```

AST · строки 304–304

```
304 Возвращает y*row_size() + x*pixel_size()
```

<a id="sym-1659362"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 61 · prototype

```
boost::gil::packed_pixel::packed_pixel()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1659363"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 62 · function

```
boost::gil::packed_pixel::packed_pixel(const BitField & bitfield)
```

AST · строки 62–62

```
62 Инициализирует — : _bitfield(bitfield)
62 Пустое тело функции.
```

<a id="sym-1659364"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 65 · function

```
boost::gil::packed_pixel::packed_pixel(Pixel const & p,typename std::enable_if<is_pixel<Pixel>::value>::type * =nullptr)
```

AST · строки 65–70

```
68 Вызывает check_compatible<Pixel>()
69 Вызывает static_copy(p, *this)
```

<a id="sym-1659365"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 72 · function

```
boost::gil::packed_pixel::packed_pixel(int chan0,int chan1)
```

AST · строки 72–78

```
73 Инициализирует — : _bitfield(0)
75 Операция — static_assert(num_channels<packed_pixel>::value == 2, "");
76 Записывает в gil::at_c<0>(*this) значение chan0
77 Записывает в gil::at_c<1>(*this) значение chan1
```

<a id="sym-1659366"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 80 · function

```
boost::gil::packed_pixel::packed_pixel(int chan0,int chan1,int chan2)
```

AST · строки 80–87

```
81 Инициализирует — : _bitfield(0)
83 Операция — static_assert(num_channels<packed_pixel>::value == 3, "");
84 Записывает в gil::at_c<0>(*this) значение chan0
85 Записывает в gil::at_c<1>(*this) значение chan1
86 Записывает в gil::at_c<2>(*this) значение chan2
```

<a id="sym-1659367"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 89 · function

```
boost::gil::packed_pixel::packed_pixel(int chan0,int chan1,int chan2,int chan3)
```

AST · строки 89–97

```
90 Инициализирует — : _bitfield(0)
92 Операция — static_assert(num_channels<packed_pixel>::value == 4, "");
93 Записывает в gil::at_c<0>(*this) значение chan0
94 Записывает в gil::at_c<1>(*this) значение chan1
95 Записывает в gil::at_c<2>(*this) значение chan2
96 Записывает в gil::at_c<3>(*this) значение chan3
```

<a id="sym-1659368"></a>

## boost::gil::packed_pixel::packed_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 99 · function

```
boost::gil::packed_pixel::packed_pixel(int chan0,int chan1,int chan2,int chan3,int chan4)
```

AST · строки 99–108

```
100 Инициализирует — : _bitfield(0)
102 Операция — static_assert(num_channels<packed_pixel>::value == 5, "");
103 Записывает в gil::at_c<0>(*this) значение chan0
104 Записывает в gil::at_c<1>(*this) значение chan1
105 Записывает в gil::at_c<2>(*this) значение chan2
106 Записывает в gil::at_c<3>(*this) значение chan3
107 Записывает в gil::at_c<4>(*this) значение chan4
```

<a id="sym-1659369"></a>

## boost::gil::packed_pixel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 111 · function

```
packed_pixel & boost::gil::packed_pixel::operator =(Pixel const & p)
```

AST · строки 111–115

```
113 Вызывает assign(p, is_pixel<Pixel>())
114 Возвращает *this
```

<a id="sym-1659370"></a>

## boost::gil::packed_pixel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 118 · function

```
bool boost::gil::packed_pixel::operator ==(Pixel const & p) const
```

AST · строки 118–121

```
120 Возвращает equal(p, is_pixel<Pixel>())
```

<a id="sym-1659371"></a>

## boost::gil::packed_pixel::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 124 · function

```
bool boost::gil::packed_pixel::operator !=(Pixel const & p) const
```

AST · строки 124–124

```
124 Возвращает !(*this==p)
```

<a id="sym-1659372"></a>

## boost::gil::packed_pixel::check_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 128 · function

```
void boost::gil::packed_pixel::check_compatible()
```

AST · строки 128–131

```
130 Вызывает gil_function_requires<PixelsCompatibleConcept<Pixel, packed_pixel>>()
```

<a id="sym-1659373"></a>

## boost::gil::packed_pixel::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 134 · function

```
void boost::gil::packed_pixel::assign(Pixel const & p,std::true_type)
```

AST · строки 134–138

```
136 Вызывает check_compatible<Pixel>()
137 Вызывает static_copy(p, *this)
```

<a id="sym-1659374"></a>

## boost::gil::packed_pixel::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 141 · function

```
bool boost::gil::packed_pixel::equal(Pixel const & p,std::true_type) const
```

AST · строки 141–145

```
143 Вызывает check_compatible<Pixel>()
144 Возвращает static_equal(*this, p)
```

<a id="sym-1659375"></a>

## boost::gil::packed_pixel::check_gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 148 · function

```
void boost::gil::packed_pixel::check_gray()
```

AST · строки 148–151

```
150 Операция — static_assert(std::is_same<typename Layout::color_space_t, gray_t>::value, "");
```

<a id="sym-1659376"></a>

## boost::gil::packed_pixel::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 154 · function

```
void boost::gil::packed_pixel::assign(Channel const & channel,std::false_type)
```

AST · строки 154–158

```
156 Вызывает check_gray()
157 Записывает в gil::at_c<0>(*this) значение channel
```

<a id="sym-1659377"></a>

## boost::gil::packed_pixel::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 161 · function

```
bool boost::gil::packed_pixel::equal(Channel const & channel,std::false_type) const
```

AST · строки 161–165

```
163 Вызывает check_gray()
164 Возвращает gil::at_c<0>(*this) == channel
```

<a id="sym-1659378"></a>

## boost::gil::packed_pixel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 168 · function

```
packed_pixel & boost::gil::packed_pixel::operator =(int channel)
```

AST · строки 168–173

```
170 Вызывает check_gray()
171 Записывает в gil::at_c<0>(*this) значение channel
172 Возвращает *this
```

<a id="sym-1659379"></a>

## boost::gil::packed_pixel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 175 · function

```
bool boost::gil::packed_pixel::operator ==(int channel) const
```

AST · строки 175–179

```
177 Вызывает check_gray()
178 Возвращает gil::at_c<0>(*this) == channel
```

<a id="sym-1659380"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 206 · function

```
kth_element_reference_type<packed_pixel<P,C,L>,K>::type boost::gil::at_c(packed_pixel<P,C,L> & p)
```

AST с фрагментами · строки 206–214

```
209 Возвращает typename kth_element_reference_type < packed_pixel<P, C, L>, K >::type{&p._bitfield}
```

<a id="sym-1659381"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/packed_pixel.hpp, строка 218 · function

```
kth_element_const_reference_type<packed_pixel<P,C,L>,K>::type boost::gil::at_c(const packed_pixel<P,C,L> & p)
```

AST с фрагментами · строки 218–225

```
221 Возвращает typename kth_element_const_reference_type < packed_pixel<P, C, L>, K>::type{&p._bitfield}
```

<a id="sym-1659382"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 121 · prototype

```
boost::gil::pixel::pixel()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1659383"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 122 · function

```
boost::gil::pixel::pixel(channel_t v)
```

AST · строки 122–122

```
122 Инициализирует — : parent_t(v)
122 Пустое тело функции.
```

<a id="sym-1659384"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 123 · function

```
boost::gil::pixel::pixel(channel_t v0,channel_t v1)
```

AST · строки 123–123

```
123 Инициализирует — : parent_t(v0, v1)
123 Пустое тело функции.
```

<a id="sym-1659385"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 124 · function

```
boost::gil::pixel::pixel(channel_t v0,channel_t v1,channel_t v2)
```

AST · строки 124–124

```
124 Инициализирует — : parent_t(v0, v1, v2)
124 Пустое тело функции.
```

<a id="sym-1659386"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 126 · function

```
boost::gil::pixel::pixel(channel_t v0,channel_t v1,channel_t v2,channel_t v3)
```

AST · строки 126–128

```
127 Инициализирует — : parent_t(v0, v1, v2, v3)
128 Пустое тело функции.
```

<a id="sym-1659387"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 130 · function

```
boost::gil::pixel::pixel(channel_t v0,channel_t v1,channel_t v2,channel_t v3,channel_t v4)
```

AST · строки 130–132

```
131 Инициализирует — : parent_t(v0, v1, v2, v3, v4)
132 Пустое тело функции.
```

<a id="sym-1659388"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 134 · function

```
boost::gil::pixel::pixel(channel_t v0,channel_t v1,channel_t v2,channel_t v3,channel_t v4,channel_t v5)
```

AST · строки 134–136

```
135 Инициализирует — : parent_t(v0, v1, v2, v3, v4, v5)
136 Пустое тело функции.
```

<a id="sym-1659389"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 138 · function

```
boost::gil::pixel::pixel(const pixel & p)
```

AST · строки 138–138

```
138 Инициализирует — : parent_t(p)
138 Пустое тело функции.
```

<a id="sym-1659390"></a>

## boost::gil::pixel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 140 · function

```
pixel & boost::gil::pixel::operator =(pixel const & p)
```

Границы Ctags · строки 140–144

```
142 Вызывает static_copy(p,*this)
143 Возвращает *this
```

<a id="sym-1659391"></a>

## boost::gil::pixel::pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 148 · function

```
boost::gil::pixel::pixel(Pixel const & p,typename std::enable_if<is_pixel<Pixel>::value>::type * =nullptr)
```

AST · строки 148–153

```
150 Инициализирует — : parent_t(p)
152 Вызывает check_compatible<Pixel>()
```

<a id="sym-1659392"></a>

## boost::gil::pixel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 156 · function

```
pixel & boost::gil::pixel::operator =(Pixel const & p)
```

Границы Ctags · строки 156–160

```
158 Вызывает assign(p, is_pixel<Pixel>())
159 Возвращает *this
```

<a id="sym-1659393"></a>

## boost::gil::pixel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 163 · function

```
bool boost::gil::pixel::operator ==(Pixel const & p) const
```

AST · строки 163–163

```
163 Возвращает equal(p, is_pixel<Pixel>())
```

<a id="sym-1659394"></a>

## boost::gil::pixel::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 166 · function

```
bool boost::gil::pixel::operator !=(Pixel const & p) const
```

AST · строки 166–166

```
166 Возвращает !(*this == p)
```

<a id="sym-1659395"></a>

## boost::gil::pixel::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 169 · function

```
channel_traits<channel_t>::reference boost::gil::pixel::operator [](std::size_t index)
```

Возвращает результат dynamic_at_c с аргументами *this, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–173

```
172 Возвращает dynamic_at_c(*this, index)
```

<a id="sym-1659396"></a>

## boost::gil::pixel::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 175 · function

```
channel_traits<channel_t>::const_reference boost::gil::pixel::operator [](std::size_t index) const
```

Возвращает результат dynamic_at_c с аргументами *this, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–179

```
178 Возвращает dynamic_at_c(*this, index)
```

<a id="sym-1659397"></a>

## boost::gil::pixel::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 183 · function

```
void boost::gil::pixel::assign(Pixel const & p,std::true_type)
```

AST · строки 183–187

```
185 Вызывает check_compatible<Pixel>()
186 Вызывает static_copy(p, *this)
```

<a id="sym-1659398"></a>

## boost::gil::pixel::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 190 · function

```
bool boost::gil::pixel::equal(Pixel const & p,std::true_type) const
```

AST · строки 190–194

```
192 Вызывает check_compatible<Pixel>()
193 Возвращает static_equal(*this, p)
```

<a id="sym-1659399"></a>

## boost::gil::pixel::check_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 197 · function

```
void boost::gil::pixel::check_compatible() const
```

AST · строки 197–200

```
199 Вызывает gil_function_requires<PixelsCompatibleConcept<Pixel, pixel>>()
```

<a id="sym-1659400"></a>

## boost::gil::pixel::check_gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 205 · function

```
void boost::gil::pixel::check_gray()
```

AST · строки 205–208

```
207 Операция — static_assert(std::is_same<typename Layout::color_space_t, gray_t>::value, "");
```

<a id="sym-1659401"></a>

## boost::gil::pixel::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 211 · function

```
void boost::gil::pixel::assign(Channel const & channel,std::false_type)
```

AST · строки 211–215

```
213 Вызывает check_gray()
214 Записывает в gil::at_c<0>(*this) значение channel
```

<a id="sym-1659402"></a>

## boost::gil::pixel::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 218 · function

```
bool boost::gil::pixel::equal(Channel const & channel,std::false_type) const
```

AST · строки 218–222

```
220 Вызывает check_gray()
221 Возвращает gil::at_c<0>(*this) == channel
```

<a id="sym-1659403"></a>

## boost::gil::pixel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 225 · function

```
pixel & boost::gil::pixel::operator =(channel_t channel)
```

Границы Ctags · строки 225–230

```
227 Вызывает check_gray()
228 Записывает в gil::at_c<0>(*this) значение channel
229 Возвращает *this
```

<a id="sym-1659404"></a>

## boost::gil::pixel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel.hpp, строка 232 · function

```
bool boost::gil::pixel::operator ==(channel_t channel) const
```

AST · строки 232–236

```
234 Вызывает check_gray()
235 Возвращает gil::at_c<0>(*this) == channel
```

<a id="sym-1659405"></a>

## boost::gil::memunit_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator.hpp, строка 127 · function

```
std::ptrdiff_t boost::gil::memunit_step(P const *)
```

Возвращает результат sizeof с аргументами P. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает sizeof(P)
```

<a id="sym-1659406"></a>

## boost::gil::memunit_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator.hpp, строка 130 · function

```
std::ptrdiff_t boost::gil::memunit_distance(P const * p1,P const * p2)
```

AST · строки 130–135

```
132 Возвращает ( gil_reinterpret_cast_c<unsigned char const*>(p2) - gil_reinterpret_cast_c<unsigned char const*>(p1))
```

<a id="sym-1659407"></a>

## boost::gil::memunit_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator.hpp, строка 138 · function

```
void boost::gil::memunit_advance(P * & p,std::ptrdiff_t diff)
```

AST · строки 138–141

```
140 Записывает в p значение (P*)((unsigned char*)(p)+diff)
```

<a id="sym-1659408"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator.hpp, строка 144 · function

```
P * boost::gil::memunit_advanced(const P * p,std::ptrdiff_t diff)
```

AST · строки 144–147

```
146 Возвращает (P*)((char*)(p)+diff)
```

<a id="sym-1659409"></a>

## boost::gil::memunit_advanced_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator.hpp, строка 153 · function

```
P & boost::gil::memunit_advanced_ref(P * p,std::ptrdiff_t diff)
```

Границы Ctags · строки 153–155

```
154 Возвращает *memunit_advanced(p,diff)
```

<a id="sym-1659410"></a>

## boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 47 · function

```
boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1659411"></a>

## boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 49 · function

```
boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor(const dereference_iterator_adaptor<Iterator1,DFn> & dit)
```

AST · строки 49–49

```
49 Инициализирует — : parent_t(dit.base()), _deref_fn(dit._deref_fn)
49 Пустое тело функции.
```

<a id="sym-1659412"></a>

## boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 50 · function

```
boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor(Iterator it,DFn deref_fn=DFn ())
```

AST · строки 50–50

```
50 Инициализирует — : parent_t(it), _deref_fn(deref_fn)
50 Пустое тело функции.
```

<a id="sym-1659413"></a>

## boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 52 · function

```
boost::gil::dereference_iterator_adaptor::dereference_iterator_adaptor(const dereference_iterator_adaptor<Iterator1,DFn1> & it)
```

AST · строки 52–52

```
52 Инициализирует — : parent_t(it.base()), _deref_fn(it._deref_fn)
52 Пустое тело функции.
```

<a id="sym-1659414"></a>

## boost::gil::dereference_iterator_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 55 · function

```
reference boost::gil::dereference_iterator_adaptor::operator [](difference_type d) const
```

AST · строки 55–55

```
55 Возвращает *(*this+d)
```

<a id="sym-1659415"></a>

## boost::gil::dereference_iterator_adaptor::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 59 · function

```
bool boost::gil::dereference_iterator_adaptor::operator >(const dereference_iterator_adaptor & p) const
```

AST · строки 59–59

```
59 Возвращает this->base_reference()> p.base_reference()
```

<a id="sym-1659416"></a>

## boost::gil::dereference_iterator_adaptor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 60 · function

```
bool boost::gil::dereference_iterator_adaptor::operator <(const dereference_iterator_adaptor & p) const
```

AST · строки 60–60

```
60 Возвращает this->base_reference()< p.base_reference()
```

<a id="sym-1659417"></a>

## boost::gil::dereference_iterator_adaptor::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 61 · function

```
bool boost::gil::dereference_iterator_adaptor::operator >=(const dereference_iterator_adaptor & p) const
```

AST · строки 61–61

```
61 Возвращает this->base_reference()>=p.base_reference()
```

<a id="sym-1659418"></a>

## boost::gil::dereference_iterator_adaptor::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 62 · function

```
bool boost::gil::dereference_iterator_adaptor::operator <=(const dereference_iterator_adaptor & p) const
```

AST · строки 62–62

```
62 Возвращает this->base_reference()<=p.base_reference()
```

<a id="sym-1659419"></a>

## boost::gil::dereference_iterator_adaptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 63 · function

```
bool boost::gil::dereference_iterator_adaptor::operator ==(const dereference_iterator_adaptor & p) const
```

AST · строки 63–63

```
63 Возвращает this->base_reference()==p.base_reference()
```

<a id="sym-1659420"></a>

## boost::gil::dereference_iterator_adaptor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 64 · function

```
bool boost::gil::dereference_iterator_adaptor::operator !=(const dereference_iterator_adaptor & p) const
```

AST · строки 64–64

```
64 Возвращает this->base_reference()!=p.base_reference()
```

<a id="sym-1659421"></a>

## boost::gil::dereference_iterator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 66 · function

```
Iterator & boost::gil::dereference_iterator_adaptor::base()
```

Возвращает результат this->base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает this->base_reference()
```

<a id="sym-1659422"></a>

## boost::gil::dereference_iterator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 67 · function

```
const Iterator & boost::gil::dereference_iterator_adaptor::base() const
```

Возвращает результат this->base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает this->base_reference()
```

<a id="sym-1659423"></a>

## boost::gil::dereference_iterator_adaptor::deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 68 · function

```
const DFn & boost::gil::dereference_iterator_adaptor::deref_fn() const
```

Границы Ctags · строки 68–68

```
68 Возвращает _deref_fn
```

<a id="sym-1659424"></a>

## boost::gil::dereference_iterator_adaptor::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 74 · function

```
reference boost::gil::dereference_iterator_adaptor::dereference() const
```

AST · строки 74–74

```
74 Возвращает _deref_fn(*(this->base_reference()))
```

<a id="sym-1659425"></a>

## boost::gil::memunit_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 127 · function

```
std::iterator_traits<Iterator>::difference_type boost::gil::memunit_step(dereference_iterator_adaptor<Iterator,DFn> const & p)
```

AST · строки 127–131

```
130 Возвращает memunit_step(p.base())
```

<a id="sym-1659426"></a>

## boost::gil::memunit_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 134 · function

```
std::iterator_traits<Iterator>::difference_type boost::gil::memunit_distance(dereference_iterator_adaptor<Iterator,DFn> const & p1,dereference_iterator_adaptor<Iterator,DFn> const & p2)
```

AST · строки 134–139

```
138 Возвращает memunit_distance(p1.base(),p2.base())
```

<a id="sym-1659427"></a>

## boost::gil::memunit_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 142 · function

```
void boost::gil::memunit_advance(dereference_iterator_adaptor<Iterator,DFn> & p,typename std::iterator_traits<Iterator>::difference_type diff)
```

AST · строки 142–145

```
144 Вызывает memunit_advance(p.base(), diff)
```

<a id="sym-1659428"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 148 · function

```
dereference_iterator_adaptor<Iterator,DFn> boost::gil::memunit_advanced(dereference_iterator_adaptor<Iterator,DFn> const & p,typename std::iterator_traits<Iterator>::difference_type diff)
```

AST · строки 148–153

```
152 Возвращает dereference_iterator_adaptor<Iterator,DFn>(memunit_advanced(p.base(), diff), p.deref_fn())
```

<a id="sym-1659429"></a>

## boost::gil::memunit_advanced_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 157 · function

```
std::iterator_traits<dereference_iterator_adaptor<Iterator,DFn>>::reference boost::gil::memunit_advanced_ref(dereference_iterator_adaptor<Iterator,DFn> const & p,typename std::iterator_traits<Iterator>::difference_type diff)
```

AST · строки 157–162

```
161 Возвращает *memunit_advanced(p, diff)
```

<a id="sym-1659430"></a>

## boost::gil::iterator_add_deref::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 181 · function

```
type boost::gil::iterator_add_deref::make(const Iterator & it,const Deref & d)
```

Возвращает результат type с аргументами it,d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает type(it,d)
```

<a id="sym-1659431"></a>

## boost::gil::iterator_add_deref::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_iterator_adaptor.hpp, строка 192 · function

```
type boost::gil::iterator_add_deref::make(const dereference_iterator_adaptor<Iterator,PREV_DEREF> & it,const Deref & d)
```

AST · строки 192–194

```
193 Возвращает type(it.base(),deref_compose<Deref,PREV_DEREF>(d,it.deref_fn()))
```

<a id="sym-1659432"></a>

## boost::gil::pixel_plus_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 39 · function

```
PixelResult boost::gil::pixel_plus_t::operator ()(PixelRef1 const & p1,PixelRef2 const & p2) const
```

AST · строки 39–50

```
41 Объявляет — PixelResult result;
42 Вызывает static_transform(p1, p2, result, channel_plus_t < typename channel_type<PixelRef1>::type, typename channel_type<PixelRef2>::type, typename channel_type<PixelResult>::type >())
49 Возвращает result
```

<a id="sym-1659433"></a>

## boost::gil::pixel_minus_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 61 · function

```
PixelResult boost::gil::pixel_minus_t::operator ()(PixelRef1 const & p1,PixelRef2 const & p2) const
```

AST · строки 61–72

```
63 Объявляет — PixelResult result;
64 Вызывает static_transform(p1, p2, result, channel_minus_t < typename channel_type<PixelRef1>::type, typename channel_type<PixelRef2>::type, typename channel_type<PixelResult>::type >())
71 Возвращает result
```

<a id="sym-1659434"></a>

## boost::gil::pixel_multiplies_scalar_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 83 · function

```
PixelResult boost::gil::pixel_multiplies_scalar_t::operator ()(PixelRef const & p,Scalar const & s) const
```

AST · строки 83–93

```
85 Объявляет — PixelResult result;
86 Вызывает static_transform(p, result, std::bind( channel_multiplies_scalar_t<typename channel_type<PixelRef>::type, Scalar, typename channel_type<PixelResult>::type>(), std::placeholders::_1, s))
92 Возвращает result
```

<a id="sym-1659435"></a>

## boost::gil::pixel_multiplies_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 104 · function

```
PixelResult boost::gil::pixel_multiplies_t::operator ()(PixelRef1 const & p1,PixelRef2 const & p2) const
```

AST · строки 104–115

```
106 Объявляет — PixelResult result;
107 Вызывает static_transform(p1, p2, result, channel_multiplies_t < typename channel_type<PixelRef1>::type, typename channel_type<PixelRef2>::type, typename channel_type<PixelResult>::type >())
114 Возвращает result
```

<a id="sym-1659436"></a>

## boost::gil::pixel_divides_scalar_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 129 · function

```
PixelResult boost::gil::pixel_divides_scalar_t::operator ()(PixelRef const & p,Scalar const & s) const
```

AST · строки 129–138

```
131 Объявляет — PixelResult result;
132 Вызывает static_transform(p, result, std::bind(channel_divides_scalar_t<typename channel_type<PixelRef>::type, Scalar, typename channel_type<PixelResult>::type>(), std::placeholders::_1, s))
137 Возвращает result
```

<a id="sym-1659437"></a>

## boost::gil::pixel_divides_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 149 · function

```
PixelResult boost::gil::pixel_divides_t::operator ()(PixelRef1 const & p1,PixelRef2 const & p2) const
```

AST · строки 149–160

```
151 Объявляет — PixelResult result;
152 Вызывает static_transform(p1, p2, result, channel_divides_t < typename channel_type<PixelRef1>::type, typename channel_type<PixelRef2>::type, typename channel_type<PixelResult>::type >())
159 Возвращает result
```

<a id="sym-1659438"></a>

## boost::gil::pixel_halves_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 172 · function

```
PixelRef & boost::gil::pixel_halves_t::operator ()(PixelRef & p) const
```

AST · строки 172–176

```
174 Вызывает static_for_each(p, channel_halves_t<typename channel_type<PixelRef>::type>())
175 Возвращает p
```

<a id="sym-1659439"></a>

## boost::gil::pixel_zeros_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 185 · function

```
PixelRef & boost::gil::pixel_zeros_t::operator ()(PixelRef & p) const
```

AST · строки 185–189

```
187 Вызывает static_for_each(p, channel_zeros_t<typename channel_type<PixelRef>::type>())
188 Возвращает p
```

<a id="sym-1659440"></a>

## boost::gil::zero_channels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 195 · function

```
void boost::gil::zero_channels(Pixel & p)
```

AST · строки 195–198

```
197 Вызывает static_for_each(p, channel_zeros_t<typename channel_type<Pixel>::type>())
```

<a id="sym-1659441"></a>

## boost::gil::pixel_assigns_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/pixel_numeric_operations.hpp, строка 211 · function

```
PixelResult boost::gil::pixel_assigns_t::operator ()(PixelRef const & src,PixelResult & dst) const
```

AST · строки 211–220

```
213 Вызывает static_for_each(src, dst, channel_assigns_t < typename channel_type<PixelRef>::type, typename channel_type<PixelResult>::type >())
219 Возвращает dst
```

<a id="sym-1659442"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 82 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator()
```

AST · строки 82–82

```
82 Инициализирует — : color_base_parent_t(0)
82 Пустое тело функции.
```

<a id="sym-1659443"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 83 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(bool)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1659444"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 85 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(const ChannelPtr & v0,const ChannelPtr & v1)
```

AST · строки 85–85

```
85 Инициализирует — : color_base_parent_t(v0,v1)
85 Пустое тело функции.
```

<a id="sym-1659445"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 86 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(const ChannelPtr & v0,const ChannelPtr & v1,const ChannelPtr & v2)
```

AST · строки 86–86

```
86 Инициализирует — : color_base_parent_t(v0,v1,v2)
86 Пустое тело функции.
```

<a id="sym-1659446"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 87 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(const ChannelPtr & v0,const ChannelPtr & v1,const ChannelPtr & v2,const ChannelPtr & v3)
```

AST · строки 87–87

```
87 Инициализирует — : color_base_parent_t(v0,v1,v2,v3)
87 Пустое тело функции.
```

<a id="sym-1659447"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 88 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(const ChannelPtr & v0,const ChannelPtr & v1,const ChannelPtr & v2,const ChannelPtr & v3,const ChannelPtr & v4)
```

AST · строки 88–88

```
88 Инициализирует — : color_base_parent_t(v0,v1,v2,v3,v4)
88 Пустое тело функции.
```

<a id="sym-1659448"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 91 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(const planar_pixel_iterator<IC1,C1> & ptr)
```

AST · строки 91–91

```
91 Инициализирует — : color_base_parent_t(ptr)
91 Пустое тело функции.
```

<a id="sym-1659449"></a>

## boost::gil::planar_pixel_iterator::planar_pixel_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 97 · function

```
boost::gil::planar_pixel_iterator::planar_pixel_iterator(P * pix)
```

AST · строки 97–99

```
97 Инициализирует — : color_base_parent_t(pix, true)
98 Вызывает function_requires<PixelsCompatibleConcept<P,value_type> >()
```

<a id="sym-1659450"></a>

## boost::gil::planar_pixel_iterator::address_of::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 101 · function

```
T * boost::gil::planar_pixel_iterator::address_of::operator ()(T & t)
```

Применяет унарный оператор & к t и возвращает результат.

AST · строки 101–101

```
101 Возвращает &t
```

<a id="sym-1659451"></a>

## boost::gil::planar_pixel_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 103 · function

```
planar_pixel_iterator & boost::gil::planar_pixel_iterator::operator =(P * pix)
```

Границы Ctags · строки 103–112

```
104 Вызывает function_requires<PixelsCompatibleConcept<P,value_type> >()
105 Вызывает static_transform(*pix,*this, address_of())
111 Возвращает *this
```

<a id="sym-1659452"></a>

## boost::gil::planar_pixel_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 116 · function

```
reference boost::gil::planar_pixel_iterator::operator [](difference_type d) const
```

AST · строки 116–116

```
116 Возвращает memunit_advanced_ref(*this,d*sizeof(channel_t))
```

<a id="sym-1659453"></a>

## boost::gil::planar_pixel_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 118 · function

```
reference boost::gil::planar_pixel_iterator::operator ->() const
```

AST · строки 118–118

```
118 Возвращает **this
```

<a id="sym-1659454"></a>

## boost::gil::planar_pixel_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 121 · function

```
bool boost::gil::planar_pixel_iterator::operator <(const planar_pixel_iterator & ptr) const
```

AST · строки 121–121

```
121 Возвращает gil::at_c<0>(*this)< gil::at_c<0>(ptr)
```

<a id="sym-1659455"></a>

## boost::gil::planar_pixel_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 122 · function

```
bool boost::gil::planar_pixel_iterator::operator !=(const planar_pixel_iterator & ptr) const
```

AST · строки 122–122

```
122 Возвращает gil::at_c<0>(*this)!=gil::at_c<0>(ptr)
```

<a id="sym-1659456"></a>

## boost::gil::planar_pixel_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 126 · function

```
void boost::gil::planar_pixel_iterator::increment()
```

AST · строки 126–126

```
126 Вызывает static_transform(*this,*this,detail::inc<ChannelPtr>())
```

<a id="sym-1659457"></a>

## boost::gil::planar_pixel_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 127 · function

```
void boost::gil::planar_pixel_iterator::decrement()
```

AST · строки 127–127

```
127 Вызывает static_transform(*this,*this,detail::dec<ChannelPtr>())
```

<a id="sym-1659458"></a>

## boost::gil::planar_pixel_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 128 · function

```
void boost::gil::planar_pixel_iterator::advance(std::ptrdiff_t d)
```

AST · строки 128–128

```
128 Вызывает static_transform(*this,*this,std::bind(detail::plus_asymmetric<ChannelPtr,std::ptrdiff_t>(),std::placeholders::_1,d))
```

<a id="sym-1659459"></a>

## boost::gil::planar_pixel_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 129 · function

```
reference boost::gil::planar_pixel_iterator::dereference() const
```

AST · строки 129–129

```
129 Возвращает this->template deref<reference>()
```

<a id="sym-1659460"></a>

## boost::gil::planar_pixel_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 131 · function

```
std::ptrdiff_t boost::gil::planar_pixel_iterator::distance_to(const planar_pixel_iterator & it) const
```

AST · строки 131–131

```
131 Возвращает gil::at_c<0>(it)-gil::at_c<0>(*this)
```

<a id="sym-1659461"></a>

## boost::gil::planar_pixel_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 132 · function

```
bool boost::gil::planar_pixel_iterator::equal(const planar_pixel_iterator & it) const
```

AST · строки 132–132

```
132 Возвращает gil::at_c<0>(*this)==gil::at_c<0>(it)
```

<a id="sym-1659462"></a>

## boost::gil::memunit_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 204 · function

```
std::ptrdiff_t boost::gil::memunit_step(planar_pixel_iterator<IC,C> const &)
```

Возвращает результат sizeof с аргументами typename std::iterator_traits<IC>::value_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–208

```
207 Возвращает sizeof(typename std::iterator_traits<IC>::value_type)
```

<a id="sym-1659463"></a>

## boost::gil::memunit_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 211 · function

```
std::ptrdiff_t boost::gil::memunit_distance(planar_pixel_iterator<IC,C> const & p1,planar_pixel_iterator<IC,C> const & p2)
```

AST · строки 211–215

```
214 Возвращает memunit_distance(gil::at_c<0>(p1),gil::at_c<0>(p2))
```

<a id="sym-1659464"></a>

## boost::gil::memunit_advance_fn::memunit_advance_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 219 · function

```
boost::gil::memunit_advance_fn::memunit_advance_fn(std::ptrdiff_t diff)
```

AST · строки 219–219

```
219 Инициализирует — : _diff(diff)
219 Пустое тело функции.
```

<a id="sym-1659465"></a>

## boost::gil::memunit_advance_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 220 · function

```
IC boost::gil::memunit_advance_fn::operator ()(const IC & p) const
```

Возвращает результат memunit_advanced с аргументами p,_diff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает memunit_advanced(p,_diff)
```

<a id="sym-1659466"></a>

## boost::gil::memunit_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 226 · function

```
void boost::gil::memunit_advance(planar_pixel_iterator<IC,C> & p,std::ptrdiff_t diff)
```

AST · строки 226–228

```
227 Вызывает static_transform(p, p, memunit_advance_fn<IC>(diff))
```

<a id="sym-1659467"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 231 · function

```
planar_pixel_iterator<IC,C> boost::gil::memunit_advanced(planar_pixel_iterator<IC,C> const & p,std::ptrdiff_t diff)
```

AST · строки 231–237

```
234 Объявляет — planar_pixel_iterator<IC,C> ret=p;
235 Вызывает memunit_advance(ret, diff)
236 Возвращает ret
```

<a id="sym-1659468"></a>

## boost::gil::memunit_advanced_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_iterator.hpp, строка 240 · function

```
planar_pixel_reference<typename std::iterator_traits<ChannelPtr>::reference,ColorSpace> boost::gil::memunit_advanced_ref(planar_pixel_iterator<ChannelPtr,ColorSpace> const & ptr,std::ptrdiff_t diff)
```

AST · строки 240–244

```
243 Возвращает planar_pixel_reference<typename std::iterator_traits<ChannelPtr>::reference,ColorSpace>(ptr, diff)
```

<a id="sym-1659469"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 65 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(ChannelReference v0,ChannelReference v1)
```

AST · строки 65–67

```
66 Инициализирует — : parent_t(v0, v1)
67 Пустое тело функции.
```

<a id="sym-1659470"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 69 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(ChannelReference v0,ChannelReference v1,ChannelReference v2)
```

AST · строки 69–71

```
70 Инициализирует — : parent_t(v0, v1, v2)
71 Пустое тело функции.
```

<a id="sym-1659471"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 73 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(ChannelReference v0,ChannelReference v1,ChannelReference v2,ChannelReference v3)
```

AST · строки 73–75

```
74 Инициализирует — : parent_t(v0, v1, v2, v3)
75 Пустое тело функции.
```

<a id="sym-1659472"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 77 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(ChannelReference v0,ChannelReference v1,ChannelReference v2,ChannelReference v3,ChannelReference v4)
```

AST · строки 77–79

```
78 Инициализирует — : parent_t(v0, v1, v2, v3, v4)
79 Пустое тело функции.
```

<a id="sym-1659473"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 81 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(ChannelReference v0,ChannelReference v1,ChannelReference v2,ChannelReference v3,ChannelReference v4,ChannelReference v5)
```

AST · строки 81–83

```
82 Инициализирует — : parent_t(v0, v1, v2, v3, v4, v5)
83 Пустое тело функции.
```

<a id="sym-1659474"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 85 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(planar_pixel_reference const & p)
```

AST · строки 85–85

```
85 Инициализирует — : parent_t(p)
85 Пустое тело функции.
```

<a id="sym-1659475"></a>

## boost::gil::planar_pixel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 88 · function

```
planar_pixel_reference const & boost::gil::planar_pixel_reference::operator =(planar_pixel_reference const & p) const
```

AST · строки 88–92

```
90 Вызывает static_copy(p, *this)
91 Возвращает *this
```

<a id="sym-1659476"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 95 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(Pixel const & p)
```

AST · строки 95–98

```
95 Инициализирует — : parent_t(p)
97 Вызывает check_compatible<Pixel>()
```

<a id="sym-1659477"></a>

## boost::gil::planar_pixel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 102 · function

```
planar_pixel_reference const & boost::gil::planar_pixel_reference::operator =(Pixel const & p) const
```

AST · строки 102–107

```
104 Вызывает check_compatible<Pixel>()
105 Вызывает static_copy(p, *this)
106 Возвращает *this
```

<a id="sym-1659478"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 111 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(pixel<ChannelV,layout<ColorSpace,Mapping>> & p)
```

AST · строки 111–115

```
112 Инициализирует — : parent_t(p)
114 Вызывает check_compatible<pixel<ChannelV, layout<ColorSpace, Mapping>>>()
```

<a id="sym-1659479"></a>

## boost::gil::planar_pixel_reference::planar_pixel_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 119 · function

```
boost::gil::planar_pixel_reference::planar_pixel_reference(planar_pixel_iterator<ChannelPtr,ColorSpace> const & p,std::ptrdiff_t diff)
```

AST · строки 119–121

```
120 Инициализирует — : parent_t(p, diff)
121 Пустое тело функции.
```

<a id="sym-1659480"></a>

## boost::gil::planar_pixel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 131 · function

```
const planar_pixel_reference & boost::gil::planar_pixel_reference::operator =(const planar_pixel_reference & p)
```

Границы Ctags · строки 131–131

```
131 Вызывает static_copy(p,*this)
131 Возвращает *this
```

<a id="sym-1659481"></a>

## boost::gil::planar_pixel_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 132 · function

```
const planar_pixel_reference & boost::gil::planar_pixel_reference::operator =(const P & p)
```

Границы Ctags · строки 132–132

```
132 Вызывает check_compatible<P>()
132 Вызывает static_copy(p,*this)
132 Возвращает *this
```

<a id="sym-1659482"></a>

## boost::gil::planar_pixel_reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 136 · function

```
bool boost::gil::planar_pixel_reference::operator ==(Pixel const & p) const
```

AST · строки 136–140

```
138 Вызывает check_compatible<Pixel>()
139 Возвращает static_equal(*this, p)
```

<a id="sym-1659483"></a>

## boost::gil::planar_pixel_reference::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 143 · function

```
bool boost::gil::planar_pixel_reference::operator !=(Pixel const & p) const
```

AST · строки 143–143

```
143 Возвращает !(*this == p)
```

<a id="sym-1659484"></a>

## boost::gil::planar_pixel_reference::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 145 · function

```
ChannelReference boost::gil::planar_pixel_reference::operator [](std::size_t i) const
```

Возвращает результат this->at_c_dynamic с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает this->at_c_dynamic(i)
```

<a id="sym-1659485"></a>

## boost::gil::planar_pixel_reference::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 146 · function

```
planar_pixel_reference const * boost::gil::planar_pixel_reference::operator ->() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 146–146

```
146 Возвращает this
```

<a id="sym-1659486"></a>

## boost::gil::planar_pixel_reference::check_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 150 · function

```
void boost::gil::planar_pixel_reference::check_compatible()
```

AST · строки 150–153

```
152 Вызывает gil_function_requires<PixelsCompatibleConcept<Pixel, planar_pixel_reference>>()
```

<a id="sym-1659487"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 243 · function

```
void std::swap(const boost::gil::planar_pixel_reference<CR,CS> x,R & y)
```

AST · строки 243–245

```
244 Вызывает boost::gil::swap_proxy<typename boost::gil::planar_pixel_reference<CR,CS>::value_type>(x,y)
```

<a id="sym-1659488"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 250 · function

```
void std::swap(typename boost::gil::planar_pixel_reference<CR,CS>::value_type & x,const boost::gil::planar_pixel_reference<CR,CS> y)
```

AST · строки 250–252

```
251 Вызывает boost::gil::swap_proxy<typename boost::gil::planar_pixel_reference<CR,CS>::value_type>(x,y)
```

<a id="sym-1659489"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/planar_pixel_reference.hpp, строка 257 · function

```
void std::swap(const boost::gil::planar_pixel_reference<CR,CS> x,const boost::gil::planar_pixel_reference<CR,CS> y)
```

AST · строки 257–259

```
258 Вызывает boost::gil::swap_proxy<typename boost::gil::planar_pixel_reference<CR,CS>::value_type>(x,y)
```

<a id="sym-1659490"></a>

## boost::gil::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 48 · prototype

```
boost::gil::point::point()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1659491"></a>

## boost::gil::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 49 · function

```
boost::gil::point::point(T px,T py)
```

AST · строки 49–49

```
49 Инициализирует — : x(px), y(py)
49 Пустое тело функции.
```

<a id="sym-1659492"></a>

## boost::gil::point::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 51 · function

```
point boost::gil::point::operator <<(std::ptrdiff_t shift) const
```

Возвращает результат point с аргументами x << shift, y << shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает point(x << shift, y << shift)
```

<a id="sym-1659493"></a>

## boost::gil::point::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 56 · function

```
point boost::gil::point::operator >>(std::ptrdiff_t shift) const
```

Возвращает результат point с аргументами x >> shift, y >> shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает point(x >> shift, y >> shift)
```

<a id="sym-1659494"></a>

## boost::gil::point::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 61 · function

```
point & boost::gil::point::operator +=(point const & p)
```

Границы Ctags · строки 61–66

```
63 Обновляет x операцией += с p.x
64 Обновляет y операцией += с p.y
65 Возвращает *this
```

<a id="sym-1659495"></a>

## boost::gil::point::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 68 · function

```
point & boost::gil::point::operator -=(point const & p)
```

Границы Ctags · строки 68–73

```
70 Обновляет x операцией -= с p.x
71 Обновляет y операцией -= с p.y
72 Возвращает *this
```

<a id="sym-1659496"></a>

## boost::gil::point::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 75 · function

```
point & boost::gil::point::operator /=(double d)
```

Границы Ctags · строки 75–83

```
77 Если (d < 0 || 0 < d)
79   Записывает в x значение static_cast<T>(x / d)
80   Записывает в y значение static_cast<T>(y / d)
82 Возвращает *this
```

<a id="sym-1659497"></a>

## boost::gil::point::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 85 · function

```
point & boost::gil::point::operator *=(double d)
```

Границы Ctags · строки 85–90

```
87 Записывает в x значение static_cast<T>(x * d)
88 Записывает в y значение static_cast<T>(y * d)
89 Возвращает *this
```

<a id="sym-1659498"></a>

## boost::gil::point::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 92 · function

```
T const & boost::gil::point::operator [](std::size_t i) const
```

Границы Ctags с фрагментами · строки 92–95

```
94 Возвращает this->*mem_array[i]
```

<a id="sym-1659499"></a>

## boost::gil::point::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 97 · function

```
T & boost::gil::point::operator [](std::size_t i)
```

Границы Ctags с фрагментами · строки 97–100

```
99 Возвращает this->*mem_array[i]
```

<a id="sym-1659500"></a>

## boost::gil::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 129 · function

```
BOOST_FORCEINLINE bool boost::gil::operator ==(const point<T> & p1,const point<T> & p2)
```

AST · строки 129–132

```
131 Возвращает p1.x == p2.x && p1.y == p2.y
```

<a id="sym-1659501"></a>

## boost::gil::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 137 · function

```
BOOST_FORCEINLINE bool boost::gil::operator !=(const point<T> & p1,const point<T> & p2)
```

AST · строки 137–140

```
139 Возвращает p1.x != p2.x || p1.y != p2.y
```

<a id="sym-1659502"></a>

## boost::gil::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 145 · function

```
BOOST_FORCEINLINE point<T> boost::gil::operator +(const point<T> & p1,const point<T> & p2)
```

AST · строки 145–148

```
147 Возвращает { p1.x + p2.x, p1.y + p2.y }
```

<a id="sym-1659503"></a>

## boost::gil::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 153 · function

```
BOOST_FORCEINLINE point<T> boost::gil::operator -(const point<T> & p)
```

AST · строки 153–156

```
155 Возвращает { -p.x, -p.y }
```

<a id="sym-1659504"></a>

## boost::gil::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 161 · function

```
BOOST_FORCEINLINE point<T> boost::gil::operator -(const point<T> & p1,const point<T> & p2)
```

AST · строки 161–164

```
163 Возвращает { p1.x - p2.x, p1.y - p2.y }
```

<a id="sym-1659505"></a>

## boost::gil::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 169 · function

```
std::enable_if<std::is_arithmetic<D>::value,point<typename detail::std_common_type<T,D>::type>>::type boost::gil::operator /(point<T> const & p,D d)
```

AST · строки 169–190

```
176 Операция — static_assert(std::is_arithmetic<D>::value, "denominator is not arithmetic type");
177 Операция — using result_type = typename detail::std_common_type<T, D>::type;
178 Если (d < 0 || 0 < d)
180   Объявляет — double const x = static_cast<double>(p.x) / static_cast<double>(d);
181   Объявляет — double const y = static_cast<double>(p.y) / static_cast<double>(d);
182   Возвращает point<result_type>{ static_cast<result_type>(iround(x)), static_cast<result_type>(iround(y))}
186 Иначе
188   Возвращает point<result_type>{0, 0}
```

<a id="sym-1659506"></a>

## boost::gil::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 195 · function

```
std::enable_if<std::is_arithmetic<M>::value,point<typename detail::std_common_type<T,M>::type>>::type boost::gil::operator *(point<T> const & p,M m)
```

AST · строки 195–205

```
202 Операция — static_assert(std::is_arithmetic<M>::value, "multiplier is not arithmetic type");
203 Операция — using result_type = typename detail::std_common_type<T, M>::type;
204 Возвращает point<result_type>{p.x * m, p.y * m}
```

<a id="sym-1659507"></a>

## boost::gil::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 210 · function

```
std::enable_if<std::is_arithmetic<M>::value,point<typename detail::std_common_type<T,M>::type>>::type boost::gil::operator *(M m,point<T> const & p)
```

AST · строки 210–220

```
217 Операция — static_assert(std::is_arithmetic<M>::value, "multiplier is not arithmetic type");
218 Операция — using result_type = typename detail::std_common_type<T, M>::type;
219 Возвращает point<result_type>{p.x * m, p.y * m}
```

<a id="sym-1659508"></a>

## boost::gil::axis_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 225 · function

```
BOOST_FORCEINLINE T const & boost::gil::axis_value(point<T> const & p)
```

Границы Ctags · строки 225–229

```
227 Операция — static_assert(K < point<T>::num_dimensions, "axis index out of range");
228 Возвращает p[K]
```

<a id="sym-1659509"></a>

## boost::gil::axis_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 234 · function

```
BOOST_FORCEINLINE T & boost::gil::axis_value(point<T> & p)
```

Границы Ctags · строки 234–238

```
236 Операция — static_assert(K < point<T>::num_dimensions, "axis index out of range");
237 Возвращает p[K]
```

<a id="sym-1659510"></a>

## boost::gil::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 249 · function

```
point<std::ptrdiff_t> boost::gil::iround(point<T> const & p)
```

AST · строки 249–253

```
251 Операция — static_assert(std::is_integral<T>::value, "T is not integer");
252 Возвращает { static_cast<std::ptrdiff_t>(p.x), static_cast<std::ptrdiff_t>(p.y) }
```

<a id="sym-1659511"></a>

## boost::gil::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 256 · function

```
point<std::ptrdiff_t> boost::gil::iround(point<float> const & p)
```

AST · строки 256–259

```
258 Возвращает { iround(p.x), iround(p.y) }
```

<a id="sym-1659512"></a>

## boost::gil::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 262 · function

```
point<std::ptrdiff_t> boost::gil::iround(point<double> const & p)
```

AST · строки 262–265

```
264 Возвращает { iround(p.x), iround(p.y) }
```

<a id="sym-1659513"></a>

## boost::gil::ifloor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 268 · function

```
point<std::ptrdiff_t> boost::gil::ifloor(point<float> const & p)
```

AST · строки 268–271

```
270 Возвращает { ifloor(p.x), ifloor(p.y) }
```

<a id="sym-1659514"></a>

## boost::gil::ifloor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 274 · function

```
point<std::ptrdiff_t> boost::gil::ifloor(point<double> const & p)
```

AST · строки 274–277

```
276 Возвращает { ifloor(p.x), ifloor(p.y) }
```

<a id="sym-1659515"></a>

## boost::gil::iceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 280 · function

```
point<std::ptrdiff_t> boost::gil::iceil(point<float> const & p)
```

AST · строки 280–283

```
282 Возвращает { iceil(p.x), iceil(p.y) }
```

<a id="sym-1659516"></a>

## boost::gil::iceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/point.hpp, строка 286 · function

```
point<std::ptrdiff_t> boost::gil::iceil(point<double> const & p)
```

AST · строки 286–289

```
288 Возвращает { iceil(p.x), iceil(p.y) }
```

<a id="sym-1659517"></a>

## boost::gil::position_iterator::position_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 45 · function

```
boost::gil::position_iterator::position_iterator()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1659518"></a>

## boost::gil::position_iterator::position_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 46 · function

```
boost::gil::position_iterator::position_iterator(point_t const & p,point_t const & step,Deref const & d)
```

AST · строки 46–46

```
46 Инициализирует — : _p(p), _step(step), _d(d)
46 Пустое тело функции.
```

<a id="sym-1659519"></a>

## boost::gil::position_iterator::position_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 48 · function

```
boost::gil::position_iterator::position_iterator(position_iterator const & p)
```

AST · строки 48–48

```
48 Инициализирует — : _p(p._p), _step(p._step), _d(p._d)
48 Пустое тело функции.
```

<a id="sym-1659520"></a>

## boost::gil::position_iterator::position_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 51 · function

```
boost::gil::position_iterator::position_iterator(position_iterator<D,Dim> const & p)
```

AST · строки 51–51

```
51 Инициализирует — : _p(p._p), _step(p._step), _d(p._d)
51 Пустое тело функции.
```

<a id="sym-1659521"></a>

## boost::gil::position_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 53 · function

```
position_iterator & boost::gil::position_iterator::operator =(position_iterator const & p)
```

AST · строки 53–59

```
55 Записывает в _p значение p._p
56 Записывает в _d значение p._d
57 Записывает в _step значение p._step
58 Возвращает *this
```

<a id="sym-1659522"></a>

## boost::gil::position_iterator::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 61 · function

```
point_t const & boost::gil::position_iterator::pos() const
```

AST · строки 61–61

```
61 Возвращает _p
```

<a id="sym-1659523"></a>

## boost::gil::position_iterator::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 62 · function

```
point_t const & boost::gil::position_iterator::step() const
```

AST · строки 62–62

```
62 Возвращает _step
```

<a id="sym-1659524"></a>

## boost::gil::position_iterator::deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 63 · function

```
Deref const & boost::gil::position_iterator::deref_fn() const
```

AST · строки 63–63

```
63 Возвращает _d
```

<a id="sym-1659525"></a>

## boost::gil::position_iterator::set_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 65 · function

```
void boost::gil::position_iterator::set_step(difference_type s)
```

AST · строки 65–65

```
65 Записывает в _step[Dim] значение s
```

<a id="sym-1659526"></a>

## boost::gil::position_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 68 · function

```
reference boost::gil::position_iterator::operator [](difference_type d) const
```

AST · строки 68–73

```
70 Объявляет — point_t p=_p;
71 Обновляет p[Dim] операцией += с d*_step[Dim]
72 Возвращает _d(p)
```

<a id="sym-1659527"></a>

## boost::gil::position_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 81 · function

```
reference boost::gil::position_iterator::dereference() const
```

Возвращает результат _d с аргументами _p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает _d(_p)
```

<a id="sym-1659528"></a>

## boost::gil::position_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 82 · function

```
void boost::gil::position_iterator::increment()
```

AST · строки 82–82

```
82 Обновляет _p[Dim] операцией += с _step[Dim]
```

<a id="sym-1659529"></a>

## boost::gil::position_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 83 · function

```
void boost::gil::position_iterator::decrement()
```

AST · строки 83–83

```
83 Обновляет _p[Dim] операцией -= с _step[Dim]
```

<a id="sym-1659530"></a>

## boost::gil::position_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 84 · function

```
void boost::gil::position_iterator::advance(difference_type d)
```

AST · строки 84–84

```
84 Обновляет _p[Dim] операцией += с d*_step[Dim]
```

<a id="sym-1659531"></a>

## boost::gil::position_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 86 · function

```
difference_type boost::gil::position_iterator::distance_to(const position_iterator & it) const
```

AST · строки 86–86

```
86 Возвращает (it._p[Dim]-_p[Dim])/_step[Dim]
```

<a id="sym-1659532"></a>

## boost::gil::position_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/position_iterator.hpp, строка 87 · function

```
bool boost::gil::position_iterator::equal(const position_iterator & it) const
```

Результат определяет оператор == для левого операнда _p и правого операнда it._p.

AST · строки 87–87

```
87 Возвращает _p==it._p
```

<a id="sym-1659533"></a>

## boost::gil::channel_premultiply::channel_premultiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 23 · function

```
boost::gil::channel_premultiply::channel_premultiply(SrcP const & src,DstP & dst)
```

AST · строки 23–25

```
24 Инициализирует — : src_(src), dst_(dst)
25 Пустое тело функции.
```

<a id="sym-1659534"></a>

## boost::gil::channel_premultiply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 28 · function

```
void boost::gil::channel_premultiply::operator ()(Channel) const
```

AST · строки 28–34

```
33 Записывает в get_color(dst_, Channel()) значение channel_multiply(get_color(src_,Channel()), alpha_or_max(src_))
```

<a id="sym-1659535"></a>

## boost::gil::detail::assign_alpha_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 42 · function

```
void boost::gil::detail::assign_alpha_if(std::true_type,SrcP const & src,DstP & dst)
```

AST · строки 42–45

```
44 Записывает в get_color(dst,alpha_t()) значение alpha_or_max(src)
```

<a id="sym-1659536"></a>

## boost::gil::detail::assign_alpha_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 48 · function

```
void boost::gil::detail::assign_alpha_if(std::false_type,SrcP const & src,DstP & dst)
```

AST · строки 48–53

```
51 Вызывает boost::ignore_unused(src)
52 Вызывает boost::ignore_unused(dst)
```

<a id="sym-1659537"></a>

## boost::gil::premultiply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 59 · function

```
void boost::gil::premultiply::operator ()(const SrcP & src,DstP & dst) const
```

AST · строки 59–68

```
61 Операция — using src_colour_space_t = typename color_space_type<SrcP>::type;
62 Операция — using dst_colour_space_t = typename color_space_type<DstP>::type;
63 Операция — using src_colour_channels = mp11::mp_remove<src_colour_space_t, alpha_t>;
65 Операция — using has_alpha_t = std::integral_constant<bool, mp11::mp_contains<dst_colour_space_t, alpha_t>::value>;
66 Вызывает mp11::mp_for_each<src_colour_channels>(channel_premultiply<SrcP, DstP>(src, dst))
67 Вызывает detail::assign_alpha_if(has_alpha_t(), src, dst)
```

<a id="sym-1659538"></a>

## boost::gil::premultiply_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 84 · function

```
result_type boost::gil::premultiply_deref_fn::operator ()(argument_type srcP) const
```

AST · строки 84–89

```
86 Объявляет — result_type dstP;
87 Вызывает premultiply()(srcP,dstP)
88 Возвращает dstP
```

<a id="sym-1659539"></a>

## boost::gil::premultiplied_view_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 101 · function

```
type boost::gil::premultiplied_view_type::make(SrcView const & sv)
```

AST · строки 101–101

```
101 Возвращает add_ref_t::make(sv, deref_t())
```

<a id="sym-1659540"></a>

## boost::gil::premultiply_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/premultiply.hpp, строка 105 · function

```
premultiplied_view_type<View,DstP>::type boost::gil::premultiply_view(View const & src)
```

AST · строки 105–109

```
108 Возвращает premultiplied_view_type<View,DstP>::make(src)
```

<a id="sym-1659541"></a>

## boost::gil::planar_rgb_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/rgb.hpp, строка 45 · function

```
type_from_x_iterator<planar_pixel_iterator<IC,rgb_t>>::view_t boost::gil::planar_rgb_view(std::size_t width,std::size_t height,IC r,IC g,IC b,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 45–58

```
51 Операция — using view_t = typename type_from_x_iterator<planar_pixel_iterator<IC, rgb_t>>::view_t;
53 Возвращает view_t( width, height, typename view_t::locator( planar_pixel_iterator<IC, rgb_t>(r, g, b), rowsize_in_bytes))
```

<a id="sym-1659542"></a>

## boost::gil::planar_rgba_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/rgba.hpp, строка 42 · function

```
type_from_x_iterator<planar_pixel_iterator<ChannelPtr,rgba_t>>::view_t boost::gil::planar_rgba_view(std::size_t width,std::size_t height,ChannelPtr r,ChannelPtr g,ChannelPtr b,ChannelPtr a,std::ptrdiff_t rowsize_in_bytes)
```

AST · строки 42–53

```
47 Операция — using pixel_iterator_t = planar_pixel_iterator<ChannelPtr, rgba_t>;
48 Операция — using view_t = typename type_from_x_iterator<pixel_iterator_t>::view_t;
49 Операция — using locator_t = typename view_t::locator;
51 Объявляет — locator_t loc(pixel_iterator_t(r, g, b, a), rowsize_in_bytes);
52 Возвращает view_t(width, height, loc)
```

<a id="sym-1659543"></a>

## boost::gil::detail::step_iterator_adaptor::step_iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 49 · function

```
boost::gil::detail::step_iterator_adaptor::step_iterator_adaptor()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1659544"></a>

## boost::gil::detail::step_iterator_adaptor::step_iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 50 · function

```
boost::gil::detail::step_iterator_adaptor::step_iterator_adaptor(Iterator const & it,SFn step_fn=SFn ())
```

AST · строки 50–50

```
50 Инициализирует — : parent_t(it), _step_fn(step_fn)
50 Пустое тело функции.
```

<a id="sym-1659545"></a>

## boost::gil::detail::step_iterator_adaptor::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 52 · function

```
difference_type boost::gil::detail::step_iterator_adaptor::step() const
```

Возвращает результат _step_fn.step без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает _step_fn.step()
```

<a id="sym-1659546"></a>

## boost::gil::detail::step_iterator_adaptor::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 59 · function

```
void boost::gil::detail::step_iterator_adaptor::increment()
```

AST · строки 59–59

```
59 Вызывает _step_fn.advance(this->base_reference(),1)
```

<a id="sym-1659547"></a>

## boost::gil::detail::step_iterator_adaptor::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 60 · function

```
void boost::gil::detail::step_iterator_adaptor::decrement()
```

AST · строки 60–60

```
60 Вызывает _step_fn.advance(this->base_reference(),-1)
```

<a id="sym-1659548"></a>

## boost::gil::detail::step_iterator_adaptor::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 61 · function

```
void boost::gil::detail::step_iterator_adaptor::advance(base_difference_type d)
```

AST · строки 61–61

```
61 Вызывает _step_fn.advance(this->base_reference(),d)
```

<a id="sym-1659549"></a>

## boost::gil::detail::step_iterator_adaptor::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 63 · function

```
difference_type boost::gil::detail::step_iterator_adaptor::distance_to(step_iterator_adaptor const & it) const
```

AST · строки 63–66

```
65 Возвращает _step_fn.difference(this->base_reference(),it.base_reference())
```

<a id="sym-1659550"></a>

## boost::gil::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 72 · function

```
bool boost::gil::detail::operator >(const step_iterator_adaptor<D,Iterator,SFn> & p1,const step_iterator_adaptor<D,Iterator,SFn> & p2)
```

AST · строки 72–74

```
73 Возвращает p1.step()>0 ? p1.base()> p2.base() : p1.base()< p2.base()
```

<a id="sym-1659551"></a>

## boost::gil::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 77 · function

```
bool boost::gil::detail::operator <(const step_iterator_adaptor<D,Iterator,SFn> & p1,const step_iterator_adaptor<D,Iterator,SFn> & p2)
```

AST · строки 77–79

```
78 Возвращает p1.step()>0 ? p1.base()< p2.base() : p1.base()> p2.base()
```

<a id="sym-1659552"></a>

## boost::gil::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 82 · function

```
bool boost::gil::detail::operator >=(const step_iterator_adaptor<D,Iterator,SFn> & p1,const step_iterator_adaptor<D,Iterator,SFn> & p2)
```

AST · строки 82–84

```
83 Возвращает p1.step()>0 ? p1.base()>=p2.base() : p1.base()<=p2.base()
```

<a id="sym-1659553"></a>

## boost::gil::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 87 · function

```
bool boost::gil::detail::operator <=(const step_iterator_adaptor<D,Iterator,SFn> & p1,const step_iterator_adaptor<D,Iterator,SFn> & p2)
```

AST · строки 87–89

```
88 Возвращает p1.step()>0 ? p1.base()<=p2.base() : p1.base()>=p2.base()
```

<a id="sym-1659554"></a>

## boost::gil::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 92 · function

```
bool boost::gil::detail::operator ==(const step_iterator_adaptor<D,Iterator,SFn> & p1,const step_iterator_adaptor<D,Iterator,SFn> & p2)
```

AST · строки 92–94

```
93 Возвращает p1.base()==p2.base()
```

<a id="sym-1659555"></a>

## boost::gil::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 97 · function

```
bool boost::gil::detail::operator !=(const step_iterator_adaptor<D,Iterator,SFn> & p1,const step_iterator_adaptor<D,Iterator,SFn> & p2)
```

AST · строки 97–99

```
98 Возвращает p1.base()!=p2.base()
```

<a id="sym-1659556"></a>

## boost::gil::memunit_step_fn::memunit_step_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 129 · function

```
boost::gil::memunit_step_fn::memunit_step_fn(difference_type step=memunit_step (Iterator ()))
```

AST · строки 129–129

```
129 Инициализирует — : _step(step)
129 Пустое тело функции.
```

<a id="sym-1659557"></a>

## boost::gil::memunit_step_fn::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 131 · function

```
difference_type boost::gil::memunit_step_fn::difference(Iterator const & it1,Iterator const & it2) const
```

AST · строки 131–134

```
133 Возвращает memunit_distance(it1,it2)/_step
```

<a id="sym-1659558"></a>

## boost::gil::memunit_step_fn::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 136 · function

```
void boost::gil::memunit_step_fn::advance(Iterator & it,difference_type d) const
```

Передаёт управление memunit_advance с аргументами it,d*_step. Сам вызов записан как отдельная инструкция.

AST · строки 136–136

```
136 Вызывает memunit_advance(it,d*_step)
```

<a id="sym-1659559"></a>

## boost::gil::memunit_step_fn::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 137 · function

```
difference_type boost::gil::memunit_step_fn::step() const
```

AST · строки 137–137

```
137 Возвращает _step
```

<a id="sym-1659560"></a>

## boost::gil::memunit_step_fn::set_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 139 · function

```
void boost::gil::memunit_step_fn::set_step(std::ptrdiff_t step)
```

Выполняет присваивание _step из step. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в _step значение step
```

<a id="sym-1659561"></a>

## boost::gil::memunit_step_fn::BOOST_GIL_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 141 · prototype

```
boost::gil::memunit_step_fn::BOOST_GIL_CLASS_REQUIRE(Iterator,boost::gil,MemoryBasedIteratorConcept)
```

[Одноимённые определения макроса](macros.md#macro-75)

<a id="sym-1659562"></a>

## boost::gil::memory_based_step_iterator::memory_based_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 159 · function

```
boost::gil::memory_based_step_iterator::memory_based_step_iterator()
```

AST · строки 159–159

```
159 Инициализирует — : parent_t(Iterator())
159 Пустое тело функции.
```

<a id="sym-1659563"></a>

## boost::gil::memory_based_step_iterator::memory_based_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 160 · function

```
boost::gil::memory_based_step_iterator::memory_based_step_iterator(Iterator it,std::ptrdiff_t memunit_step)
```

AST · строки 160–160

```
160 Инициализирует — : parent_t(it, memunit_step_fn<Iterator>(memunit_step))
160 Пустое тело функции.
```

<a id="sym-1659564"></a>

## boost::gil::memory_based_step_iterator::memory_based_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 162 · function

```
boost::gil::memory_based_step_iterator::memory_based_step_iterator(const memory_based_step_iterator<I2> & it)
```

AST · строки 162–163

```
163 Инициализирует — : parent_t(it.base(), memunit_step_fn<Iterator>(it.step()))
163 Пустое тело функции.
```

<a id="sym-1659565"></a>

## boost::gil::memory_based_step_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 167 · function

```
reference boost::gil::memory_based_step_iterator::operator [](difference_type d) const
```

AST · строки 167–167

```
167 Возвращает *(*this+d)
```

<a id="sym-1659566"></a>

## boost::gil::memory_based_step_iterator::set_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 169 · function

```
void boost::gil::memory_based_step_iterator::set_step(std::ptrdiff_t memunit_step)
```

Передаёт управление this->_step_fn.set_step с аргументами memunit_step. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает this->_step_fn.set_step(memunit_step)
```

<a id="sym-1659567"></a>

## boost::gil::memory_based_step_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 171 · function

```
x_iterator & boost::gil::memory_based_step_iterator::base()
```

Возвращает результат parent_t::base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает parent_t::base_reference()
```

<a id="sym-1659568"></a>

## boost::gil::memory_based_step_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 172 · function

```
x_iterator const & boost::gil::memory_based_step_iterator::base() const
```

Возвращает результат parent_t::base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает parent_t::base_reference()
```

<a id="sym-1659569"></a>

## boost::gil::memunit_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 226 · function

```
std::ptrdiff_t boost::gil::memunit_step(memory_based_step_iterator<Iterator> const & p)
```

Возвращает результат p.step без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает p.step()
```

<a id="sym-1659570"></a>

## boost::gil::memunit_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 229 · function

```
std::ptrdiff_t boost::gil::memunit_distance(memory_based_step_iterator<Iterator> const & p1,memory_based_step_iterator<Iterator> const & p2)
```

AST · строки 229–233

```
232 Возвращает memunit_distance(p1.base(),p2.base())
```

<a id="sym-1659571"></a>

## boost::gil::memunit_advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 236 · function

```
void boost::gil::memunit_advance(memory_based_step_iterator<Iterator> & p,std::ptrdiff_t diff)
```

AST · строки 236–239

```
238 Вызывает memunit_advance(p.base(), diff)
```

<a id="sym-1659572"></a>

## boost::gil::memunit_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 242 · function

```
memory_based_step_iterator<Iterator> boost::gil::memunit_advanced(const memory_based_step_iterator<Iterator> & p,std::ptrdiff_t diff)
```

AST · строки 242–246

```
245 Возвращает memory_based_step_iterator<Iterator>(memunit_advanced(p.base(), diff),p.step())
```

<a id="sym-1659573"></a>

## boost::gil::memunit_advanced_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 249 · function

```
std::iterator_traits<Iterator>::reference boost::gil::memunit_advanced_ref(const memory_based_step_iterator<Iterator> & p,std::ptrdiff_t diff)
```

AST · строки 249–253

```
252 Возвращает memunit_advanced_ref(p.base(), diff)
```

<a id="sym-1659574"></a>

## boost::gil::iterator_add_deref::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 271 · function

```
type boost::gil::iterator_add_deref::make(const memory_based_step_iterator<Iterator> & it,const Deref & d)
```

AST · строки 271–274

```
273 Возвращает type(iterator_add_deref<Iterator, Deref>::make(it.base(),d),it.step())
```

<a id="sym-1659575"></a>

## boost::gil::make_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 281 · prototype

```
dynamic_x_step_type<I>::type boost::gil::make_step_iterator(const I & it,std::ptrdiff_t step)
```

Реализация для этой записи пока не установлена.

<a id="sym-1659576"></a>

## boost::gil::detail::make_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 287 · function

```
dynamic_x_step_type<I>::type boost::gil::detail::make_step_iterator_impl(I const & it,std::ptrdiff_t step,std::false_type)
```

AST · строки 287–291

```
290 Возвращает memory_based_step_iterator<I>(it, step)
```

<a id="sym-1659577"></a>

## boost::gil::detail::make_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 295 · function

```
dynamic_x_step_type<I>::type boost::gil::detail::make_step_iterator_impl(I const & it,std::ptrdiff_t step,std::true_type)
```

AST · строки 295–299

```
298 Возвращает make_step_iterator(it.base(), step)
```

<a id="sym-1659578"></a>

## boost::gil::detail::make_step_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 303 · function

```
memory_based_step_iterator<BaseIt> boost::gil::detail::make_step_iterator_impl(memory_based_step_iterator<BaseIt> const & it,std::ptrdiff_t step,std::true_type)
```

AST · строки 303–310

```
309 Возвращает memory_based_step_iterator<BaseIt>(it.base(), step)
```

<a id="sym-1659579"></a>

## boost::gil::make_step_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/step_iterator.hpp, строка 328 · function

```
dynamic_x_step_type<I>::type boost::gil::make_step_iterator(I const & it,std::ptrdiff_t step)
```

AST с фрагментами · строки 328–332

```
331 Возвращает detail::make_step_iterator_impl(it, step, typename is_iterator_adaptor<I>::type())
```

<a id="sym-1659580"></a>

## boost::gil::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 53 · function

```
std::ptrdiff_t boost::gil::iround(float x)
```

AST · строки 53–56

```
55 Возвращает static_cast<std::ptrdiff_t>(x + (x < 0.0f ? -0.5f : 0.5f))
```

<a id="sym-1659581"></a>

## boost::gil::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 58 · function

```
std::ptrdiff_t boost::gil::iround(double x)
```

AST · строки 58–61

```
60 Возвращает static_cast<std::ptrdiff_t>(x + (x < 0.0 ? -0.5 : 0.5))
```

<a id="sym-1659582"></a>

## boost::gil::ifloor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 63 · function

```
std::ptrdiff_t boost::gil::ifloor(float x)
```

AST · строки 63–66

```
65 Возвращает static_cast<std::ptrdiff_t>(std::floor(x))
```

<a id="sym-1659583"></a>

## boost::gil::ifloor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 68 · function

```
std::ptrdiff_t boost::gil::ifloor(double x)
```

AST · строки 68–71

```
70 Возвращает static_cast<std::ptrdiff_t>(std::floor(x))
```

<a id="sym-1659584"></a>

## boost::gil::iceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 73 · function

```
std::ptrdiff_t boost::gil::iceil(float x)
```

AST · строки 73–76

```
75 Возвращает static_cast<std::ptrdiff_t>(std::ceil(x))
```

<a id="sym-1659585"></a>

## boost::gil::iceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 78 · function

```
std::ptrdiff_t boost::gil::iceil(double x)
```

AST · строки 78–81

```
80 Возвращает static_cast<std::ptrdiff_t>(std::ceil(x))
```

<a id="sym-1659586"></a>

## boost::gil::align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 88 · function

```
T boost::gil::align(T val,std::size_t alignment)
```

AST · строки 88–91

```
90 Возвращает val+(alignment - val%alignment)%alignment
```

<a id="sym-1659587"></a>

## boost::gil::deref_compose::deref_compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 139 · prototype

```
boost::gil::deref_compose::deref_compose()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1659588"></a>

## boost::gil::deref_compose::deref_compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 140 · function

```
boost::gil::deref_compose::deref_compose(const D1 & x,const D2 & y)
```

AST · строки 140–140

```
140 Инициализирует — : _fn1(x), _fn2(y)
140 Пустое тело функции.
```

<a id="sym-1659589"></a>

## boost::gil::deref_compose::deref_compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 141 · function

```
boost::gil::deref_compose::deref_compose(const deref_compose & dc)
```

AST · строки 141–141

```
141 Инициализирует — : _fn1(dc._fn1), _fn2(dc._fn2)
141 Пустое тело функции.
```

<a id="sym-1659590"></a>

## boost::gil::deref_compose::deref_compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 144 · function

```
boost::gil::deref_compose::deref_compose(const deref_compose<_D1,_D2> & dc)
```

AST · строки 144–146

```
145 Инициализирует — : _fn1(dc._fn1), _fn2(dc._fn2)
146 Пустое тело функции.
```

<a id="sym-1659591"></a>

## boost::gil::deref_compose::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 148 · function

```
result_type boost::gil::deref_compose::operator ()(argument_type x) const
```

AST · строки 148–148

```
148 Возвращает _fn1(_fn2(x))
```

<a id="sym-1659592"></a>

## boost::gil::deref_compose::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 149 · function

```
result_type boost::gil::deref_compose::operator ()(argument_type x)
```

AST · строки 149–149

```
149 Возвращает _fn1(_fn2(x))
```

<a id="sym-1659593"></a>

## boost::gil::gil_reinterpret_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 155 · function

```
OutPtr boost::gil::gil_reinterpret_cast(In * p)
```

AST · строки 155–158

```
157 Возвращает static_cast<OutPtr>(static_cast<void*>(p))
```

<a id="sym-1659594"></a>

## boost::gil::gil_reinterpret_cast_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 162 · function

```
OutPtr const boost::gil::gil_reinterpret_cast_c(In const * p)
```

AST · строки 162–165

```
164 Возвращает static_cast<OutPtr const>(static_cast<void const*>(p))
```

<a id="sym-1659595"></a>

## boost::gil::detail::_copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 174 · function

```
std::pair<InputIter,OutputIter> boost::gil::detail::_copy_n(InputIter first,Size count,OutputIter result,std::input_iterator_tag)
```

AST · строки 174–184

```
177 Цикл — for ( ; count > 0; --count)
179   Записывает в *result значение *first
180   Операция — ++first
181   Операция — ++result
183 Возвращает std::pair<InputIter, OutputIter>(first, result)
```

<a id="sym-1659596"></a>

## boost::gil::detail::_copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 187 · function

```
std::pair<RAIter,OutputIter> boost::gil::detail::_copy_n(RAIter first,Size count,OutputIter result,std::random_access_iterator_tag)
```

AST · строки 187–192

```
190 Объявляет — RAIter last = first + count;
191 Возвращает std::pair<RAIter, OutputIter>(last, std::copy(first, last, result))
```

<a id="sym-1659597"></a>

## boost::gil::detail::_copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 195 · function

```
std::pair<InputIter,OutputIter> boost::gil::detail::_copy_n(InputIter first,Size count,OutputIter result)
```

AST с фрагментами · строки 195–199

```
198 Возвращает _copy_n(first, count, result, typename std::iterator_traits<InputIter>::iterator_category())
```

<a id="sym-1659598"></a>

## boost::gil::detail::copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 202 · function

```
std::pair<InputIter,OutputIter> boost::gil::detail::copy_n(InputIter first,Size count,OutputIter result)
```

Возвращает результат detail::_copy_n с аргументами first, count, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–206

```
205 Возвращает detail::_copy_n(first, count, result)
```

<a id="sym-1659599"></a>

## boost::gil::detail::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 214 · function

```
const T & boost::gil::detail::identity::operator ()(const T & val) const
```

Границы Ctags · строки 214–214

```
214 Возвращает val
```

<a id="sym-1659600"></a>

## boost::gil::detail::plus_asymmetric::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 223 · function

```
T1 boost::gil::detail::plus_asymmetric::operator ()(T1 f1,T2 f2) const
```

AST · строки 223–226

```
225 Возвращает f1+f2
```

<a id="sym-1659601"></a>

## boost::gil::detail::inc::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 235 · function

```
T boost::gil::detail::inc::operator ()(T x) const
```

AST · строки 235–235

```
235 Возвращает ++x
```

<a id="sym-1659602"></a>

## boost::gil::detail::dec::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 244 · function

```
T boost::gil::detail::dec::operator ()(T x) const
```

AST · строки 244–244

```
244 Возвращает --x
```

<a id="sym-1659603"></a>

## boost::gil::swap_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 279 · function

```
void boost::gil::swap_proxy(T1 & left,T2 & right)
```

AST · строки 279–284

```
281 Объявляет — Value tmp = left;
282 Записывает в left значение right
283 Записывает в right значение tmp
```

<a id="sym-1659604"></a>

## boost::gil::little_endian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 287 · function

```
BOOST_FORCEINLINE bool boost::gil::little_endian()
```

AST · строки 287–291

```
289 Объявляет — short tester = 0x0001;
290 Возвращает *(char*)&tester!=0
```

<a id="sym-1659605"></a>

## boost::gil::big_endian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/utilities.hpp, строка 293 · function

```
BOOST_FORCEINLINE bool boost::gil::big_endian()
```

AST · строки 293–296

```
295 Возвращает !little_endian()
```

<a id="sym-1659606"></a>

## boost::gil::virtual_2d_locator::add_deref::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 62 · function

```
type boost::gil::virtual_2d_locator::add_deref::make(this_t const & loc,NewDerefFn const & new_deref_fn)
```

AST · строки 62–66

```
64 Возвращает type(loc.pos(), loc.step(), deref_compose<NewDerefFn, DerefFn>(new_deref_fn, loc.deref_fn()))
```

<a id="sym-1659607"></a>

## boost::gil::virtual_2d_locator::virtual_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 69 · function

```
boost::gil::virtual_2d_locator::virtual_2d_locator(point_t const & p={0, 0},point_t const & step={1, 1},deref_fn_t const & deref_fn=deref_fn_t ())
```

AST · строки 69–74

```
73 Инициализирует — : y_pos_(p, step, deref_fn)
74 Пустое тело функции.
```

<a id="sym-1659608"></a>

## boost::gil::virtual_2d_locator::virtual_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 77 · function

```
boost::gil::virtual_2d_locator::virtual_2d_locator(virtual_2d_locator<D,TR> const & loc,coord_t y_step)
```

AST · строки 77–79

```
78 Инициализирует — : y_pos_(loc.pos(), point_t(loc.step().x, loc.step().y * y_step), loc.deref_fn())
79 Пустое тело функции.
```

<a id="sym-1659609"></a>

## boost::gil::virtual_2d_locator::virtual_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 82 · function

```
boost::gil::virtual_2d_locator::virtual_2d_locator(virtual_2d_locator<D,TR> const & loc,coord_t x_step,coord_t y_step,bool transpose=false)
```

AST · строки 82–90

```
83 Инициализирует — : y_pos_(loc.pos() , transpose ? point_t(loc.step().x * y_step, loc.step().y * x_step) : point_t(loc.step().x * x_step, loc.step().y * y_step) , loc.deref_fn())
89 Вызывает BOOST_ASSERT(transpose == (IsTransposed != TR))
```

<a id="sym-1659610"></a>

## boost::gil::virtual_2d_locator::virtual_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 93 · function

```
boost::gil::virtual_2d_locator::virtual_2d_locator(virtual_2d_locator<D,TR> const & other)
```

AST · строки 93–93

```
93 Инициализирует — : y_pos_(other.y_pos_)
93 Пустое тело функции.
```

<a id="sym-1659611"></a>

## boost::gil::virtual_2d_locator::virtual_2d_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 95 · function

```
boost::gil::virtual_2d_locator::virtual_2d_locator(virtual_2d_locator const & other)
```

AST · строки 95–95

```
95 Инициализирует — : y_pos_(other.y_pos_)
95 Пустое тело функции.
```

<a id="sym-1659612"></a>

## boost::gil::virtual_2d_locator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 96 · prototype

```
virtual_2d_locator & boost::gil::virtual_2d_locator::operator =(virtual_2d_locator const & other)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1659613"></a>

## boost::gil::virtual_2d_locator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 98 · function

```
bool boost::gil::virtual_2d_locator::operator ==(const this_t & p) const
```

Результат определяет оператор == для левого операнда y_pos_ и правого операнда p.y_pos_.

AST · строки 98–98

```
98 Возвращает y_pos_ == p.y_pos_
```

<a id="sym-1659614"></a>

## boost::gil::virtual_2d_locator::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 100 · function

```
x_iterator & boost::gil::virtual_2d_locator::x()
```

AST · строки 100–103

```
102 Возвращает *gil_reinterpret_cast<x_iterator*>(this)
```

<a id="sym-1659615"></a>

## boost::gil::virtual_2d_locator::x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 105 · function

```
x_iterator const & boost::gil::virtual_2d_locator::x() const
```

AST · строки 105–108

```
107 Возвращает *gil_reinterpret_cast_c<x_iterator const*>(this)
```

<a id="sym-1659616"></a>

## boost::gil::virtual_2d_locator::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 110 · function

```
y_iterator & boost::gil::virtual_2d_locator::y()
```

AST · строки 110–110

```
110 Возвращает y_pos_
```

<a id="sym-1659617"></a>

## boost::gil::virtual_2d_locator::y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 111 · function

```
y_iterator const & boost::gil::virtual_2d_locator::y() const
```

AST · строки 111–111

```
111 Возвращает y_pos_
```

<a id="sym-1659618"></a>

## boost::gil::virtual_2d_locator::y_distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 114 · function

```
y_coord_t boost::gil::virtual_2d_locator::y_distance_to(this_t const & it2,x_coord_t) const
```

AST · строки 114–118

```
116 Возвращает (it2.pos()[1 - IsTransposed] - pos()[1 - IsTransposed]) / step()[1 - IsTransposed]
```

<a id="sym-1659619"></a>

## boost::gil::virtual_2d_locator::is_1d_traversable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 122 · function

```
bool boost::gil::virtual_2d_locator::is_1d_traversable(x_coord_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-1659620"></a>

## boost::gil::virtual_2d_locator::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 125 · function

```
point_t const & boost::gil::virtual_2d_locator::pos() const
```

Возвращает результат y_pos_.pos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает y_pos_.pos()
```

<a id="sym-1659621"></a>

## boost::gil::virtual_2d_locator::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 126 · function

```
point_t const & boost::gil::virtual_2d_locator::step() const
```

Возвращает результат y_pos_.step без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает y_pos_.step()
```

<a id="sym-1659622"></a>

## boost::gil::virtual_2d_locator::deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/virtual_locator.hpp, строка 127 · function

```
deref_fn_t const & boost::gil::virtual_2d_locator::deref_fn() const
```

Возвращает результат y_pos_.deref_fn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает y_pos_.deref_fn()
```

<a id="sym-1659623"></a>

## boost::graph::accounting::get_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/accounting.hpp, строка 22 · function

```
time_type boost::graph::accounting::get_time()
```

Возвращает результат MPI_Wtime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MPI_Wtime()
```

<a id="sym-1659624"></a>

## boost::graph::accounting::print_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/accounting.hpp, строка 27 · function

```
std::string boost::graph::accounting::print_time(time_type t)
```

AST · строки 27–32

```
29 Объявляет — std::ostringstream out;
30 Операция — out << std::setiosflags(std::ios::fixed) << std::setprecision(2) << t
31 Возвращает out.str()
```

<a id="sym-1659625"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adj_list_serialize.hpp, строка 36 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=tracking_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1659626"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adj_list_serialize.hpp, строка 41 · function

```
void boost::serialization::save(Archive & ar,const boost::adjacency_list<OEL,VL,D,VP,EP,GP,EL> & graph,const unsigned int)
```

AST · строки 41–75

```
46 Операция — typedef adjacency_list< OEL, VL, D, VP, EP, GP, EL > Graph;
47 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
49 Объявляет — int V = num_vertices(graph);
50 Объявляет — int E = num_edges(graph);
51 Операция — ar << BOOST_SERIALIZATION_NVP(V)
52 Операция — ar << BOOST_SERIALIZATION_NVP(E)
55 Объявляет — std::map< Vertex, int > indices;
56 Объявляет — int num = 0;
57 Вложенное определение — BGL_FORALL_VERTICES_T(v, graph, Graph)
65 Вложенное определение — BGL_FORALL_EDGES_T(e, graph, Graph)
73 Операция — ar << serialization::make_nvp( "graph_property", get_property(graph, graph_all_t()))
```

<a id="sym-1659627"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adj_list_serialize.hpp, строка 79 · function

```
void boost::serialization::load(Archive & ar,boost::adjacency_list<OEL,VL,D,VP,EP,GP,EL> & graph,const unsigned int)
```

AST · строки 79–116

```
84 Операция — typedef adjacency_list< OEL, VL, D, VP, EP, GP, EL > Graph;
85 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
86 Операция — typedef typename graph_traits< Graph >::edge_descriptor Edge;
88 Объявляет — unsigned int V;
89 Операция — ar >> BOOST_SERIALIZATION_NVP(V)
90 Объявляет — unsigned int E;
91 Операция — ar >> BOOST_SERIALIZATION_NVP(E)
93 Объявляет — std::vector< Vertex > verts(V);
94 Объявляет — int i = 0;
95 Цикл с условием — while (V-- > 0)
97   Объявляет — Vertex v = add_vertex(graph);
98   Записывает в verts[i++] значение v
99   Операция — ar >> serialization::make_nvp( "vertex_property", get(vertex_all_t(), graph, v))
102 Цикл с условием — while (E-- > 0)
104   Объявляет — int u;
105   Объявляет — int v;
106   Операция — ar >> BOOST_SERIALIZATION_NVP(u)
107   Операция — ar >> BOOST_SERIALIZATION_NVP(v)
108   Объявляет — Edge e;
109   Объявляет — bool inserted;
110   Записывает в boost::tie(e, inserted) значение add_edge(verts[u], verts[v], graph)
111   Операция — ar >> serialization::make_nvp( "edge_property", get(edge_all_t(), graph, e))
114 Операция — ar >> serialization::make_nvp( "graph_property", get_property(graph, graph_all_t()))
```

<a id="sym-1659628"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adj_list_serialize.hpp, строка 120 · function

```
void boost::serialization::serialize(Archive & ar,boost::adjacency_list<OEL,VL,D,VP,EP,GP,EL> & graph,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, graph, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 120–125

```
124 Вызывает boost::serialization::split_free(ar, graph, file_version)
```

<a id="sym-1659629"></a>

## boost::adjacency_iterator::adjacency_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_iterator.hpp, строка 31 · function

```
boost::adjacency_iterator::adjacency_iterator()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1659630"></a>

## boost::adjacency_iterator::adjacency_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_iterator.hpp, строка 32 · function

```
boost::adjacency_iterator::adjacency_iterator(OutEdgeIter const & i,const Graph * g)
```

AST · строки 32–35

```
33 Инициализирует — : super_t(i), m_g(g)
34 Пустое тело функции.
```

<a id="sym-1659631"></a>

## boost::adjacency_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_iterator.hpp, строка 37 · function

```
Vertex boost::adjacency_iterator::dereference() const
```

AST · строки 37–37

```
37 Возвращает target(*this->base(), *m_g)
```

<a id="sym-1659632"></a>

## boost::inv_adjacency_iterator::inv_adjacency_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_iterator.hpp, строка 67 · function

```
boost::inv_adjacency_iterator::inv_adjacency_iterator()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1659633"></a>

## boost::inv_adjacency_iterator::inv_adjacency_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_iterator.hpp, строка 68 · function

```
boost::inv_adjacency_iterator::inv_adjacency_iterator(InEdgeIter const & i,const Graph * g)
```

AST · строки 68–71

```
69 Инициализирует — : super_t(i), m_g(g)
70 Пустое тело функции.
```

<a id="sym-1659634"></a>

## boost::inv_adjacency_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_iterator.hpp, строка 73 · function

```
Vertex boost::inv_adjacency_iterator::dereference() const
```

AST · строки 73–73

```
73 Возвращает source(*this->base(), *m_g)
```

<a id="sym-1659635"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 318 · function

```
boost::adjacency_list::adjacency_list(const GraphProperty & p=GraphProperty ())
```

AST · строки 318–321

```
319 Инициализирует — : m_property(new graph_property_type(p))
320 Пустое тело функции.
```

<a id="sym-1659636"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 323 · function

```
boost::adjacency_list::adjacency_list(const adjacency_list & x)
```

AST · строки 323–326

```
324 Инициализирует — : Base(x), m_property(new graph_property_type(*x.m_property))
325 Пустое тело функции.
```

<a id="sym-1659637"></a>

## boost::adjacency_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 328 · function

```
adjacency_list & boost::adjacency_list::operator =(const adjacency_list & x)
```

Границы Ctags · строки 328–340

```
331 Если (&x != this)
333   Вызывает Base::operator=(x)
336   Объявляет — property_ptr p(new graph_property_type(*x.m_property));
337   Вызывает m_property.swap(p)
339 Возвращает *this
```

<a id="sym-1659638"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 343 · function

```
boost::adjacency_list::adjacency_list(vertices_size_type num_vertices,const GraphProperty & p=GraphProperty ())
```

AST · строки 343–347

```
345 Инициализирует — : Base(num_vertices), m_property(new graph_property_type(p))
346 Пустое тело функции.
```

<a id="sym-1659639"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 351 · function

```
boost::adjacency_list::adjacency_list(EdgeIterator first,EdgeIterator last,vertices_size_type n,edges_size_type=0,const GraphProperty & p=GraphProperty ())
```

AST · строки 351–355

```
353 Инициализирует — : Base(n, first, last), m_property(new graph_property_type(p))
354 Пустое тело функции.
```

<a id="sym-1659640"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 358 · function

```
boost::adjacency_list::adjacency_list(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type n,edges_size_type=0,const GraphProperty & p=GraphProperty ())
```

AST · строки 358–363

```
361 Инициализирует — : Base(n, first, last, ep_iter), m_property(new graph_property_type(p))
362 Пустое тело функции.
```

<a id="sym-1659641"></a>

## boost::adjacency_list::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 365 · function

```
void boost::adjacency_list::swap(adjacency_list & x)
```

AST · строки 365–371

```
368 Объявляет — adjacency_list tmp(x);
369 Записывает в x значение *this
370 Записывает в *this значение tmp
```

<a id="sym-1659642"></a>

## boost::adjacency_list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 373 · function

```
void boost::adjacency_list::clear()
```

AST · строки 373–377

```
375 Вызывает this->clearing_graph()
376 Вызывает Base::clear()
```

<a id="sym-1659643"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 381 · function

```
vertex_bundled & boost::adjacency_list::operator [](vertex_descriptor v)
```

Границы Ctags · строки 381–384

```
383 Возвращает get(vertex_bundle, *this)[v]
```

<a id="sym-1659644"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 386 · function

```
const vertex_bundled & boost::adjacency_list::operator [](vertex_descriptor v) const
```

Границы Ctags · строки 386–389

```
388 Возвращает get(vertex_bundle, *this)[v]
```

<a id="sym-1659645"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 391 · function

```
edge_bundled & boost::adjacency_list::operator [](edge_descriptor e)
```

Границы Ctags · строки 391–394

```
393 Возвращает get(edge_bundle, *this)[e]
```

<a id="sym-1659646"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 396 · function

```
const edge_bundled & boost::adjacency_list::operator [](edge_descriptor e) const
```

Границы Ctags · строки 396–399

```
398 Возвращает get(edge_bundle, *this)[e]
```

<a id="sym-1659647"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 401 · function

```
graph_bundled & boost::adjacency_list::operator [](graph_bundle_t)
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 401–401

```
401 Возвращает get_property(*this)
```

<a id="sym-1659648"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 403 · function

```
graph_bundled const & boost::adjacency_list::operator [](graph_bundle_t) const
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 403–406

```
405 Возвращает get_property(*this)
```

<a id="sym-1659649"></a>

## boost::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 420 · function

```
void boost::set_property(ADJLIST & g,Tag tag,Value const & value)
```

AST · строки 420–423

```
422 Записывает в get_property_value(*g.m_property, tag) значение value
```

<a id="sym-1659650"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 426 · function

```
graph_property<ADJLIST,Tag>::type & boost::get_property(ADJLIST & g,Tag tag)
```

Возвращает результат get_property_value с аргументами *g.m_property, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 426–430

```
429 Возвращает get_property_value(*g.m_property, tag)
```

<a id="sym-1659651"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 433 · function

```
graph_property<ADJLIST,Tag>::type const & boost::get_property(ADJLIST const & g,Tag tag)
```

Возвращает результат get_property_value с аргументами *g.m_property, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 433–437

```
436 Возвращает get_property_value(*g.m_property, tag)
```

<a id="sym-1659652"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 443 · function

```
Vertex boost::source(const detail::edge_base<Directed,Vertex> & e,const adjacency_list<OutEdgeListS,VertexListS,DirectedS,VertexProperty,EdgeProperty,GraphProperty,EdgeListS> &)
```

AST · строки 443–448

```
447 Возвращает e.m_source
```

<a id="sym-1659653"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list.hpp, строка 453 · function

```
Vertex boost::target(const detail::edge_base<Directed,Vertex> & e,const adjacency_list<OutEdgeListS,VertexListS,DirectedS,VertexProperty,EdgeProperty,GraphProperty,EdgeListS> &)
```

AST · строки 453–458

```
457 Возвращает e.m_target
```

<a id="sym-1659654"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 42 · function

```
std::istream & boost::operator >>(std::istream & in,property<Tag,Value,Next> & p)
```

Границы Ctags · строки 42–46

```
44 Операция — in >> p.m_value >> p.m_base
45 Возвращает in
```

<a id="sym-1659655"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 49 · function

```
std::istream & boost::operator >>(std::istream & in,property<Tag,Value,no_property> & p)
```

Границы Ctags · строки 49–54

```
52 Операция — in >> p.m_value
53 Возвращает in
```

<a id="sym-1659656"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 56 · function

```
std::istream & boost::operator >>(std::istream & in,no_property &)
```

Границы Ctags · строки 56–56

```
56 Возвращает in
```

<a id="sym-1659657"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 64 · function

```
void boost::get(property<Tag,Value,Next> & p,const V & v,Stag s)
```

Передаёт управление get с аргументами p.m_base, v, s. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает get(p.m_base, v, s)
```

<a id="sym-1659658"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 70 · function

```
void boost::get(property<Stag,Value,Next> & p,const V & v,Stag)
```

Выполняет присваивание p.m_value из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в p.m_value значение v
```

<a id="sym-1659659"></a>

## boost::getSubset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 78 · function

```
void boost::getSubset(property<Tag,Value,Next> & p,const property<Stag,Svalue,Snext> & s)
```

AST · строки 78–83

```
81 Вызывает get(p, s.m_value, Stag())
82 Вызывает getSubset(p, s.m_base)
```

<a id="sym-1659660"></a>

## boost::getSubset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 86 · function

```
void boost::getSubset(property<Tag,Value,Next> & p,const property<Stag,Svalue,no_property> & s)
```

AST · строки 86–90

```
89 Вызывает get(p, s.m_value, Stag())
```

<a id="sym-1659661"></a>

## boost::getSubset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 92 · function

```
void boost::getSubset(no_property &,const no_property &)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1659662"></a>

## boost::getSubset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 95 · function

```
void boost::getSubset(T & p,const U & s)
```

Выполняет присваивание p из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в p значение s
```

<a id="sym-1659663"></a>

## boost::getSubset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 97 · function

```
void boost::getSubset(T &,const no_property &)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1659664"></a>

## boost::GraphParser::GraphParser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 118 · function

```
boost::GraphParser::GraphParser(Graph * g)
```

AST · строки 118–118

```
118 Инициализирует — : graph(g)
118 Пустое тело функции.
```

<a id="sym-1659665"></a>

## boost::GraphParser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 120 · function

```
GraphParser & boost::GraphParser::operator ()(std::istream & in)
```

Границы Ctags · строки 120–187

```
122 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
123 Объявляет — std::vector< Vertex > nodes;
125 Объявляет — GraphParserState state = PARSE_VERTEX;
127 Объявляет — unsigned int numLine = 1;
128 Объявляет — char c;
129 Цикл с условием — while (in.get(c))
131   Если (c == '#')
132     Вызывает skip(in)
133   Иначе
133     Если (c == 'n')
134       Записывает в state значение PARSE_NUM_NODES
135     Иначе
135       Если (c == 'v')
136         Записывает в state значение PARSE_VERTEX
137       Иначе
137         Если (c == 'e')
138           Записывает в state значение PARSE_EDGE
139         Иначе
139           Если (c == '\n')
140             Операция — numLine++
141           Иначе
141             Если (!std::isspace(c))
143               Вызывает in.putback(c)
144               Если (state == PARSE_VERTEX)
146                 Объявляет — VertexPropertySubset readProp;
147                 Если (in >> readProp)
149                   Объявляет — VertexProperty vp;
150                   Вызывает getSubset(vp, readProp)
151                   Вызывает nodes.push_back(add_vertex(vp, *graph))
153                 Иначе
154                   Операция — std::cerr << "read vertex, parse error at line" << numLine << std::endl
157               Иначе
157                 Если (state == PARSE_EDGE)
159                   Объявляет — int source, target;
160                   Объявляет — EdgePropertySubset readProp;
161                   Операция — in >> source >> target
162                   Если (in >> readProp)
164                     Объявляет — EdgeProperty ep;
165                     Вызывает getSubset(ep, readProp)
166                     Вызывает add_edge(nodes[source], nodes[target], ep, *graph)
168                   Иначе
169                     Операция — std::cerr << "read edge, parse error at line" << numLine << std::endl
172                 Иначе
174                   Объявляет — int n;
175                   Если (in >> n)
177                     Цикл — for (int i = 0; i < n; ++i)
178                       Вызывает nodes.push_back(add_vertex(*graph))
180                   Иначе
181                     Операция — std::cerr << "read num_nodes, parse error at line " << numLine << std::endl
186 Возвращает (*this)
```

<a id="sym-1659666"></a>

## boost::GraphParser::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 192 · function

```
void boost::GraphParser::skip(std::istream & in)
```

AST · строки 192–198

```
194 Объявляет — char c = 0;
195 Цикл с условием — while (c != '\n' && !in.eof())
196   Вызывает in.get(c)
197 Вызывает in.putback(c)
```

<a id="sym-1659667"></a>

## boost::PropertyPrinter::PropertyPrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 212 · function

```
boost::PropertyPrinter::PropertyPrinter(const Graph & g)
```

AST · строки 212–212

```
212 Инициализирует — : graph(&g)
212 Пустое тело функции.
```

<a id="sym-1659668"></a>

## boost::PropertyPrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 215 · function

```
PropertyPrinter & boost::PropertyPrinter::operator ()(std::ostream & out,const Val & v)
```

Границы Ctags · строки 215–222

```
217 Объявляет — typename property_map< Graph, Tag >::const_type ps = get(Tag(), *graph);
218 Операция — out << ps[v] << " "
219 Объявляет — PropertyPrinter< Graph, Next > print(*graph);
220 Вызывает print(out, v)
221 Возвращает (*this)
```

<a id="sym-1659669"></a>

## boost::PropertyPrinter::PropertyPrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 230 · function

```
boost::PropertyPrinter::PropertyPrinter(const Graph & g)
```

AST · строки 230–230

```
230 Инициализирует — : graph(&g)
230 Пустое тело функции.
```

<a id="sym-1659670"></a>

## boost::PropertyPrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 233 · function

```
PropertyPrinter & boost::PropertyPrinter::operator ()(std::ostream & out,const Val & v)
```

Границы Ctags · строки 233–237

```
235 Операция — out << (*graph)[v] << " "
236 Возвращает (*this)
```

<a id="sym-1659671"></a>

## boost::PropertyPrinter::PropertyPrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 246 · function

```
boost::PropertyPrinter::PropertyPrinter(const Graph & g)
```

AST · строки 246–246

```
246 Инициализирует — : graph(&g)
246 Пустое тело функции.
```

<a id="sym-1659672"></a>

## boost::PropertyPrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 249 · function

```
PropertyPrinter & boost::PropertyPrinter::operator ()(std::ostream & out,const Val & v)
```

Границы Ctags · строки 249–256

```
251 Объявляет — typename property_map< Graph, Tag >::const_type ps = get(Tag(), *graph);
252 Операция — out << ps[v] << " "
253 Объявляет — PropertyPrinter< Graph, Next > print(*graph);
254 Вызывает print(out, v)
255 Возвращает (*this)
```

<a id="sym-1659673"></a>

## boost::PropertyPrinter::PropertyPrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 265 · function

```
boost::PropertyPrinter::PropertyPrinter(const Graph &)
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1659674"></a>

## boost::PropertyPrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 268 · function

```
PropertyPrinter & boost::PropertyPrinter::operator ()(std::ostream &,const Val &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 268–271

```
270 Возвращает *this
```

<a id="sym-1659675"></a>

## boost::EdgePrinter::EdgePrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 284 · function

```
boost::EdgePrinter::EdgePrinter(const Graph & g)
```

AST · строки 284–284

```
284 Инициализирует — : graph(g)
284 Пустое тело функции.
```

<a id="sym-1659676"></a>

## boost::EdgePrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 286 · function

```
const EdgePrinter & boost::EdgePrinter::operator ()(std::ostream & out) const
```

Границы Ctags · строки 286–305

```
289 Объявляет — std::map< Vertex, int > indices;
290 Объявляет — int num = 0;
291 Вложенное определение — BGL_FORALL_VERTICES_T(v, graph, Graph) { indices[v] = num++; }
294 Объявляет — PropertyPrinter< Graph, EdgeProperty > print_Edge(graph);
295 Операция — out << "e" << std::endl
296 Вложенное определение — BGL_FORALL_EDGES_T(e, graph, Graph)
303 Операция — out << std::endl
304 Возвращает (*this)
```

<a id="sym-1659677"></a>

## boost::GraphPrinter::GraphPrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 314 · function

```
boost::GraphPrinter::GraphPrinter(const Graph & g)
```

AST · строки 314–314

```
314 Инициализирует — : EdgePrinter< Graph, E >(g)
314 Пустое тело функции.
```

<a id="sym-1659678"></a>

## boost::GraphPrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 316 · function

```
const GraphPrinter & boost::GraphPrinter::operator ()(std::ostream & out) const
```

Границы Ctags с фрагментами · строки 316–328

```
318 Объявляет — PropertyPrinter< Graph, V > printNode(this->graph);
319 Операция — out << "v" << std::endl
320 Вызывает BGL_FORALL_VERTICES_T(v, this->graph, Graph)
322 Вызывает printNode(out, v)
323 Операция — out << std::endl
326 Вызывает EdgePrinter< Graph, E >::operator()(out)
327 Возвращает (*this)
```

<a id="sym-1659679"></a>

## boost::GraphPrinter::GraphPrinter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 334 · function

```
boost::GraphPrinter::GraphPrinter(const Graph & g)
```

AST · строки 334–334

```
334 Инициализирует — : EdgePrinter< Graph, E >(g)
334 Пустое тело функции.
```

<a id="sym-1659680"></a>

## boost::GraphPrinter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 336 · function

```
const GraphPrinter & boost::GraphPrinter::operator ()(std::ostream & out) const
```

Границы Ctags · строки 336–341

```
338 Операция — out << "n " << num_vertices(this->graph) << std::endl
339 Вызывает EdgePrinter< Graph, E >::operator()(out)
340 Возвращает (*this)
```

<a id="sym-1659681"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 350 · function

```
std::istream & boost::operator >>(std::istream & in,GraphParser<Graph,VP,EP,VPS,EPS> gp)
```

Границы Ctags · строки 350–355

```
353 Вызывает gp(in)
354 Возвращает in
```

<a id="sym-1659682"></a>

## boost::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 360 · function

```
GraphParser<adjacency_list<EL,VL,D,VP,EP,GP>,VP,EP,VPS,EPS> boost::read(adjacency_list<EL,VL,D,VP,EP,GP> & g,VPS vps,EPS eps)
```

AST · строки 360–365

```
363 Возвращает GraphParser< adjacency_list< EL, VL, D, VP, EP, GP >, VP, EP, VPS, EPS >(&g)
```

<a id="sym-1659683"></a>

## boost::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 369 · function

```
GraphParser<adjacency_list<EL,VL,D,VP,EP,GP>,VP,EP,VP,EP> boost::read(adjacency_list<EL,VL,D,VP,EP,GP> & g)
```

AST · строки 369–374

```
372 Возвращает GraphParser< adjacency_list< EL, VL, D, VP, EP, GP >, VP, EP, VP, EP >(&g)
```

<a id="sym-1659684"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 378 · function

```
std::ostream & boost::operator <<(std::ostream & out,const GraphPrinter<Graph,VP,EP> & gp)
```

Границы Ctags · строки 378–383

```
381 Вызывает gp(out)
382 Возвращает out
```

<a id="sym-1659685"></a>

## boost::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 388 · function

```
GraphPrinter<adjacency_list<EL,VL,D,VP,EP,GP>,VPS,EPS> boost::write(const adjacency_list<EL,VL,D,VP,EP,GP> & g,VPS,EPS)
```

AST · строки 388–392

```
391 Возвращает GraphPrinter< adjacency_list< EL, VL, D, VP, EP, GP >, VPS, EPS >(g)
```

<a id="sym-1659686"></a>

## boost::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_list_io.hpp, строка 396 · function

```
GraphPrinter<adjacency_list<EL,VL,D,VP,EP,GP>,VP,EP> boost::write(const adjacency_list<EL,VL,D,VP,EP,GP> & g)
```

AST · строки 396–400

```
399 Возвращает GraphPrinter< adjacency_list< EL, VL, D, VP, EP, GP >, VP, EP >(g)
```

<a id="sym-1659687"></a>

## boost::detail::matrix_edge_desc_impl::matrix_edge_desc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 50 · function

```
boost::detail::matrix_edge_desc_impl::matrix_edge_desc_impl()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1659688"></a>

## boost::detail::matrix_edge_desc_impl::matrix_edge_desc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 51 · function

```
boost::detail::matrix_edge_desc_impl::matrix_edge_desc_impl(bool exists,Vertex s,Vertex d,const void * ep=0)
```

AST · строки 51–55

```
53 Инициализирует — : Base(s, d, ep), m_exists(exists)
54 Пустое тело функции.
```

<a id="sym-1659689"></a>

## boost::detail::matrix_edge_desc_impl::exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 56 · function

```
bool boost::detail::matrix_edge_desc_impl::exists() const
```

AST · строки 56–56

```
56 Возвращает m_exists
```

<a id="sym-1659690"></a>

## boost::detail::does_edge_exist::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 64 · function

```
bool boost::detail::does_edge_exist::operator ()(const Edge & e) const
```

Возвращает результат e.exists без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает e.exists()
```

<a id="sym-1659691"></a>

## boost::detail::get_edge_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 73 · function

```
bool boost::detail::get_edge_exists(const std::pair<bool,EdgeProperty> & stored_edge,int)
```

AST · строки 73–77

```
76 Возвращает stored_edge.first
```

<a id="sym-1659692"></a>

## boost::detail::set_edge_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 79 · function

```
void boost::detail::set_edge_exists(std::pair<bool,EdgeProperty> & stored_edge,bool flag,int)
```

Выполняет присваивание stored_edge.first из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–83

```
82 Записывает в stored_edge.first значение flag
```

<a id="sym-1659693"></a>

## boost::detail::get_edge_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 86 · function

```
bool boost::detail::get_edge_exists(const EdgeProxy & edge_proxy,...)
```

AST · строки 86–89

```
88 Возвращает edge_proxy
```

<a id="sym-1659694"></a>

## boost::detail::set_edge_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 91 · function

```
EdgeProxy & boost::detail::set_edge_exists(EdgeProxy & edge_proxy,bool flag,...)
```

Границы Ctags · строки 91–95

```
93 Записывает в edge_proxy значение flag
94 Возвращает edge_proxy
```

<a id="sym-1659695"></a>

## boost::detail::get_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 100 · function

```
const EdgeProperty & boost::detail::get_edge_property(const std::pair<bool,EdgeProperty> & stored_edge)
```

Границы Ctags · строки 100–104

```
103 Возвращает stored_edge.second
```

<a id="sym-1659696"></a>

## boost::detail::get_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 106 · function

```
EdgeProperty & boost::detail::get_edge_property(std::pair<bool,EdgeProperty> & stored_edge)
```

Границы Ctags · строки 106–110

```
109 Возвращает stored_edge.second
```

<a id="sym-1659697"></a>

## boost::detail::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 113 · function

```
void boost::detail::set_edge_property(std::pair<bool,StoredEdgeProperty> & stored_edge,const EdgeProperty & ep,int)
```

Выполняет присваивание stored_edge.second из ep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–118

```
117 Записывает в stored_edge.second значение ep
```

<a id="sym-1659698"></a>

## boost::detail::get_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 120 · function

```
const no_property & boost::detail::get_edge_property(const char &)
```

Границы Ctags · строки 120–124

```
122 Объявляет — static no_property s_prop;
123 Возвращает s_prop
```

<a id="sym-1659699"></a>

## boost::detail::get_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 125 · function

```
no_property & boost::detail::get_edge_property(char &)
```

Границы Ctags · строки 125–129

```
127 Объявляет — static no_property s_prop;
128 Возвращает s_prop
```

<a id="sym-1659700"></a>

## boost::detail::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 131 · function

```
void boost::detail::set_edge_property(EdgeProxy,const EdgeProperty &,...)
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-1659701"></a>

## boost::detail::dir_adj_matrix_out_edge_iter::dir_adj_matrix_out_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 153 · function

```
boost::detail::dir_adj_matrix_out_edge_iter::dir_adj_matrix_out_edge_iter()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1659702"></a>

## boost::detail::dir_adj_matrix_out_edge_iter::dir_adj_matrix_out_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 155 · function

```
boost::detail::dir_adj_matrix_out_edge_iter::dir_adj_matrix_out_edge_iter(const MatrixIter & i,const VertexDescriptor & src,const VerticesSizeType & n)
```

AST · строки 155–159

```
157 Инициализирует — : super_t(i), m_src(src), m_targ(0), m_n(n)
158 Пустое тело функции.
```

<a id="sym-1659703"></a>

## boost::detail::dir_adj_matrix_out_edge_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 161 · function

```
void boost::detail::dir_adj_matrix_out_edge_iter::increment()
```

AST · строки 161–165

```
163 Операция — ++this->base_reference()
164 Операция — ++m_targ
```

<a id="sym-1659704"></a>

## boost::detail::dir_adj_matrix_out_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 167 · function

```
EdgeDescriptor boost::detail::dir_adj_matrix_out_edge_iter::dereference() const
```

AST · строки 167–171

```
169 Возвращает EdgeDescriptor(get_edge_exists(*this->base(), 0), m_src, m_targ, &get_edge_property(*this->base()))
```

<a id="sym-1659705"></a>

## boost::detail::dir_adj_matrix_in_edge_iter::dir_adj_matrix_in_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 194 · function

```
boost::detail::dir_adj_matrix_in_edge_iter::dir_adj_matrix_in_edge_iter()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1659706"></a>

## boost::detail::dir_adj_matrix_in_edge_iter::dir_adj_matrix_in_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 196 · function

```
boost::detail::dir_adj_matrix_in_edge_iter::dir_adj_matrix_in_edge_iter(const MatrixIter & i,const MatrixIter & last,const VertexDescriptor & tgt,const VerticesSizeType & n)
```

AST · строки 196–200

```
198 Инициализирует — : super_t(i), m_last(last), m_src(0), m_targ(tgt), m_n(n)
199 Пустое тело функции.
```

<a id="sym-1659707"></a>

## boost::detail::dir_adj_matrix_in_edge_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 202 · function

```
void boost::detail::dir_adj_matrix_in_edge_iter::increment()
```

AST · строки 202–213

```
204 Если (VerticesSizeType(m_last - this->base_reference()) >= m_n)
206   Обновляет this->base_reference() операцией += с m_n
207   Операция — ++m_src
209 Иначе
211   Записывает в this->base_reference() значение m_last
```

<a id="sym-1659708"></a>

## boost::detail::dir_adj_matrix_in_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 215 · function

```
EdgeDescriptor boost::detail::dir_adj_matrix_in_edge_iter::dereference() const
```

AST · строки 215–219

```
217 Возвращает EdgeDescriptor(get_edge_exists(*this->base(), 0), m_src, m_targ, &get_edge_property(*this->base()))
```

<a id="sym-1659709"></a>

## boost::detail::undir_adj_matrix_out_edge_iter::undir_adj_matrix_out_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 243 · function

```
boost::detail::undir_adj_matrix_out_edge_iter::undir_adj_matrix_out_edge_iter()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1659710"></a>

## boost::detail::undir_adj_matrix_out_edge_iter::undir_adj_matrix_out_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 245 · function

```
boost::detail::undir_adj_matrix_out_edge_iter::undir_adj_matrix_out_edge_iter(const MatrixIter & i,const VertexDescriptor & src,const VerticesSizeType & n)
```

AST · строки 245–249

```
247 Инициализирует — : super_t(i), m_src(src), m_inc(src), m_targ(0), m_n(n)
248 Пустое тело функции.
```

<a id="sym-1659711"></a>

## boost::detail::undir_adj_matrix_out_edge_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 251 · function

```
void boost::detail::undir_adj_matrix_out_edge_iter::increment()
```

AST · строки 251–267

```
253 Если (m_targ < m_src)
255   Операция — ++this->base_reference()
257 Иначе
257   Если (m_targ < m_n - 1)
259     Операция — ++m_inc
260     Обновляет this->base_reference() операцией += с m_inc
262   Иначе
264     Обновляет this->base_reference() операцией += с m_n - m_src
266 Операция — ++m_targ
```

<a id="sym-1659712"></a>

## boost::detail::undir_adj_matrix_out_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 269 · function

```
EdgeDescriptor boost::detail::undir_adj_matrix_out_edge_iter::dereference() const
```

AST · строки 269–273

```
271 Возвращает EdgeDescriptor(get_edge_exists(*this->base(), 0), m_src, m_targ, &get_edge_property(*this->base()))
```

<a id="sym-1659713"></a>

## boost::detail::undir_adj_matrix_in_edge_iter::undir_adj_matrix_in_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 297 · function

```
boost::detail::undir_adj_matrix_in_edge_iter::undir_adj_matrix_in_edge_iter()
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-1659714"></a>

## boost::detail::undir_adj_matrix_in_edge_iter::undir_adj_matrix_in_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 299 · function

```
boost::detail::undir_adj_matrix_in_edge_iter::undir_adj_matrix_in_edge_iter(const MatrixIter & i,const VertexDescriptor & src,const VerticesSizeType & n)
```

AST · строки 299–303

```
301 Инициализирует — : super_t(i), m_src(src), m_inc(src), m_targ(0), m_n(n)
302 Пустое тело функции.
```

<a id="sym-1659715"></a>

## boost::detail::undir_adj_matrix_in_edge_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 305 · function

```
void boost::detail::undir_adj_matrix_in_edge_iter::increment()
```

AST · строки 305–321

```
307 Если (m_targ < m_src)
309   Операция — ++this->base_reference()
311 Иначе
311   Если (m_targ < m_n - 1)
313     Операция — ++m_inc
314     Обновляет this->base_reference() операцией += с m_inc
316   Иначе
318     Обновляет this->base_reference() операцией += с m_n - m_src
320 Операция — ++m_targ
```

<a id="sym-1659716"></a>

## boost::detail::undir_adj_matrix_in_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 323 · function

```
EdgeDescriptor boost::detail::undir_adj_matrix_in_edge_iter::dereference() const
```

AST · строки 323–327

```
325 Возвращает EdgeDescriptor(get_edge_exists(*this->base(), 0), m_targ, m_src, &get_edge_property(*this->base()))
```

<a id="sym-1659717"></a>

## boost::detail::adj_matrix_edge_iter::adj_matrix_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 350 · function

```
boost::detail::adj_matrix_edge_iter::adj_matrix_edge_iter()
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-1659718"></a>

## boost::detail::adj_matrix_edge_iter::adj_matrix_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 352 · function

```
boost::detail::adj_matrix_edge_iter::adj_matrix_edge_iter(const MatrixIter & i,const MatrixIter & start,const VerticesSizeType & n)
```

AST · строки 352–356

```
354 Инициализирует — : super_t(i), m_start(start), m_src(0), m_targ(0), m_n(n)
355 Пустое тело функции.
```

<a id="sym-1659719"></a>

## boost::detail::adj_matrix_edge_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 358 · function

```
void boost::detail::adj_matrix_edge_iter::increment()
```

AST · строки 358–361

```
360 Вызывает increment_dispatch(this->base_reference(), Directed())
```

<a id="sym-1659720"></a>

## boost::detail::adj_matrix_edge_iter::increment_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 363 · function

```
void boost::detail::adj_matrix_edge_iter::increment_dispatch(MatrixIter & i,directedS)
```

AST · строки 363–375

```
365 Операция — ++i
366 Если (m_targ == m_n - 1)
368   Записывает в m_targ значение 0
369   Операция — ++m_src
371 Иначе
373   Операция — ++m_targ
```

<a id="sym-1659721"></a>

## boost::detail::adj_matrix_edge_iter::increment_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 377 · function

```
void boost::detail::adj_matrix_edge_iter::increment_dispatch(MatrixIter & i,undirectedS)
```

AST · строки 377–389

```
379 Операция — ++i
380 Если (m_targ == m_src)
382   Записывает в m_targ значение 0
383   Операция — ++m_src
385 Иначе
387   Операция — ++m_targ
```

<a id="sym-1659722"></a>

## boost::detail::adj_matrix_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 391 · function

```
EdgeDescriptor boost::detail::adj_matrix_edge_iter::dereference() const
```

AST · строки 391–395

```
393 Возвращает EdgeDescriptor(get_edge_exists(*this->base(), 0), m_src, m_targ, &get_edge_property(*this->base()))
```

<a id="sym-1659723"></a>

## boost::adjacency_matrix::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 497 · function

```
vertex_descriptor boost::adjacency_matrix::null_vertex()
```

AST · строки 497–500

```
499 Возвращает (std::numeric_limits< vertex_descriptor >::max)()
```

<a id="sym-1659724"></a>

## boost::adjacency_matrix::adjacency_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 559 · function

```
boost::adjacency_matrix::adjacency_matrix(vertices_size_type n_vertices,const GraphProperty & p=GraphProperty ())
```

AST · строки 559–568

```
561 Инициализирует — : m_matrix(Directed::is_directed ? (n_vertices * n_vertices) : (n_vertices * (n_vertices + 1) / 2)) , m_vertex_set(0, n_vertices) , m_vertex_properties(n_vertices) , m_num_edges(0) , m_property(p)
567 Пустое тело функции.
```

<a id="sym-1659725"></a>

## boost::adjacency_matrix::adjacency_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 571 · function

```
boost::adjacency_matrix::adjacency_matrix(EdgeIterator first,EdgeIterator last,vertices_size_type n_vertices,const GraphProperty & p=GraphProperty ())
```

AST · строки 571–584

```
573 Инициализирует — : m_matrix(Directed::is_directed ? (n_vertices * n_vertices) : (n_vertices * (n_vertices + 1) / 2)) , m_vertex_set(0, n_vertices) , m_vertex_properties(n_vertices) , m_num_edges(0) , m_property(p)
580 Цикл — for (; first != last; ++first)
582   Вызывает add_edge(first->first, first->second, *this)
```

<a id="sym-1659726"></a>

## boost::adjacency_matrix::adjacency_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 587 · function

```
boost::adjacency_matrix::adjacency_matrix(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type n_vertices,const GraphProperty & p=GraphProperty ())
```

AST · строки 587–601

```
590 Инициализирует — : m_matrix(Directed::is_directed ? (n_vertices * n_vertices) : (n_vertices * (n_vertices + 1) / 2)) , m_vertex_set(0, n_vertices) , m_vertex_properties(n_vertices) , m_num_edges(0) , m_property(p)
597 Цикл — for (; first != last; ++first, ++ep_iter)
599   Вызывает add_edge(first->first, first->second, *ep_iter, *this)
```

<a id="sym-1659727"></a>

## boost::adjacency_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 605 · function

```
vertex_bundled & boost::adjacency_matrix::operator [](vertex_descriptor v)
```

Возвращает результат get с аргументами vertex_bundle, *this, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 605–608

```
607 Возвращает get(vertex_bundle, *this, v)
```

<a id="sym-1659728"></a>

## boost::adjacency_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 610 · function

```
const vertex_bundled & boost::adjacency_matrix::operator [](vertex_descriptor v) const
```

Возвращает результат get с аргументами vertex_bundle, *this, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 610–613

```
612 Возвращает get(vertex_bundle, *this, v)
```

<a id="sym-1659729"></a>

## boost::adjacency_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 615 · function

```
edge_bundled & boost::adjacency_matrix::operator [](edge_descriptor e)
```

Возвращает результат get с аргументами edge_bundle, *this, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 615–618

```
617 Возвращает get(edge_bundle, *this, e)
```

<a id="sym-1659730"></a>

## boost::adjacency_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 620 · function

```
const edge_bundled & boost::adjacency_matrix::operator [](edge_descriptor e) const
```

Возвращает результат get с аргументами edge_bundle, *this, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 620–623

```
622 Возвращает get(edge_bundle, *this, e)
```

<a id="sym-1659731"></a>

## boost::adjacency_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 625 · function

```
graph_bundled & boost::adjacency_matrix::operator [](graph_bundle_t)
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 625–625

```
625 Возвращает get_property(*this)
```

<a id="sym-1659732"></a>

## boost::adjacency_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 627 · function

```
const graph_bundled & boost::adjacency_matrix::operator [](graph_bundle_t) const
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 627–630

```
629 Возвращает get_property(*this)
```

<a id="sym-1659733"></a>

## boost::adjacency_matrix::get_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 635 · function

```
Matrix::const_reference boost::adjacency_matrix::get_edge(vertex_descriptor u,vertex_descriptor v) const
```

AST · строки 635–646

```
638 Если (Directed::is_directed)
639   Возвращает m_matrix[u * m_vertex_set.size() + v]
640 Иначе
642   Если (v > u)
643     Вызывает std::swap(u, v)
644   Возвращает m_matrix[u * (u + 1) / 2 + v]
```

<a id="sym-1659734"></a>

## boost::adjacency_matrix::get_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 647 · function

```
Matrix::reference boost::adjacency_matrix::get_edge(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 647–658

```
650 Если (Directed::is_directed)
651   Возвращает m_matrix[u * m_vertex_set.size() + v]
652 Иначе
654   Если (v > u)
655     Вызывает std::swap(u, v)
656   Возвращает m_matrix[u * (u + 1) / 2 + v]
```

<a id="sym-1659735"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 673 · function

```
std::pair<typename adjacency_matrix<D,VP,EP,GP,A>::edge_descriptor,bool> boost::edge(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor v,const adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 673–681

```
677 Объявляет — bool exists = detail::get_edge_exists(g.get_edge(u, v), 0);
678 Объявляет — typename adjacency_matrix< D, VP, EP, GP, A >::edge_descriptor e( exists, u, v, &detail::get_edge_property(g.get_edge(u, v)));
680 Возвращает std::make_pair(e, exists)
```

<a id="sym-1659736"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 691 · function

```
boost::out_edges(typename adjacency_matrix<directedS,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<directedS,VP,EP,GP,A> & g_)
```

AST · строки 691–706

```
695 Операция — typedef adjacency_matrix< directedS, VP, EP, GP, A > Graph;
696 Объявляет — Graph& g = const_cast< Graph& >(g_);
697 Объявляет — typename Graph::vertices_size_type offset = u * g.m_vertex_set.size();
698 Объявляет — typename Graph::MatrixIter f = g.m_matrix.begin() + offset;
699 Объявляет — typename Graph::MatrixIter l = f + g.m_vertex_set.size();
700 Объявляет — typename Graph::unfiltered_out_edge_iter first(f, u, g.m_vertex_set.size()), last(l, u, g.m_vertex_set.size());
702 Объявляет — detail::does_edge_exist pred;
703 Операция — typedef typename Graph::out_edge_iterator out_edge_iterator;
704 Возвращает std::make_pair(out_edge_iterator(pred, first, last), out_edge_iterator(pred, last, last))
```

<a id="sym-1659737"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 713 · function

```
boost::out_edges(typename adjacency_matrix<undirectedS,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<undirectedS,VP,EP,GP,A> & g_)
```

AST · строки 713–731

```
718 Операция — typedef adjacency_matrix< undirectedS, VP, EP, GP, A > Graph;
719 Объявляет — Graph& g = const_cast< Graph& >(g_);
720 Объявляет — typename Graph::vertices_size_type offset = u * (u + 1) / 2;
721 Объявляет — typename Graph::MatrixIter f = g.m_matrix.begin() + offset;
722 Объявляет — typename Graph::MatrixIter l = g.m_matrix.end();
724 Объявляет — typename Graph::unfiltered_out_edge_iter first(f, u, g.m_vertex_set.size()), last(l, u, g.m_vertex_set.size());
727 Объявляет — detail::does_edge_exist pred;
728 Операция — typedef typename Graph::out_edge_iterator out_edge_iterator;
729 Возвращает std::make_pair(out_edge_iterator(pred, first, last), out_edge_iterator(pred, last, last))
```

<a id="sym-1659738"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 735 · function

```
adjacency_matrix<D,VP,EP,GP,A>::degree_size_type boost::out_degree(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 735–744

```
739 Объявляет — typename adjacency_matrix< D, VP, EP, GP, A >::degree_size_type n = 0;
740 Объявляет — typename adjacency_matrix< D, VP, EP, GP, A >::out_edge_iterator f, l;
741 Цикл — for (boost::tie(f, l) = out_edges(u, g); f != l; ++f)
742   Операция — ++n
743 Возвращает n
```

<a id="sym-1659739"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 749 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::source(const detail::matrix_edge_desc_impl<Dir,Vertex> & e,const adjacency_matrix<D,VP,EP,GP,A> &)
```

AST · строки 749–754

```
753 Возвращает e.m_source
```

<a id="sym-1659740"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 759 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::target(const detail::matrix_edge_desc_impl<Dir,Vertex> & e,const adjacency_matrix<D,VP,EP,GP,A> &)
```

AST · строки 759–764

```
763 Возвращает e.m_target
```

<a id="sym-1659741"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 774 · function

```
boost::in_edges(typename adjacency_matrix<directedS,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<directedS,VP,EP,GP,A> & g_)
```

AST · строки 774–789

```
778 Операция — typedef adjacency_matrix< directedS, VP, EP, GP, A > Graph;
779 Объявляет — Graph& g = const_cast< Graph& >(g_);
780 Объявляет — typename Graph::MatrixIter f = g.m_matrix.begin() + u;
781 Объявляет — typename Graph::MatrixIter l = g.m_matrix.end();
782 Объявляет — typename Graph::unfiltered_in_edge_iter first( f, l, u, g.m_vertex_set.size()), last(l, l, u, g.m_vertex_set.size());
785 Объявляет — detail::does_edge_exist pred;
786 Операция — typedef typename Graph::in_edge_iterator in_edge_iterator;
787 Возвращает std::make_pair(in_edge_iterator(pred, first, last), in_edge_iterator(pred, last, last))
```

<a id="sym-1659742"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 796 · function

```
boost::in_edges(typename adjacency_matrix<undirectedS,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<undirectedS,VP,EP,GP,A> & g_)
```

AST · строки 796–814

```
801 Операция — typedef adjacency_matrix< undirectedS, VP, EP, GP, A > Graph;
802 Объявляет — Graph& g = const_cast< Graph& >(g_);
803 Объявляет — typename Graph::vertices_size_type offset = u * (u + 1) / 2;
804 Объявляет — typename Graph::MatrixIter f = g.m_matrix.begin() + offset;
805 Объявляет — typename Graph::MatrixIter l = g.m_matrix.end();
807 Объявляет — typename Graph::unfiltered_in_edge_iter first(f, u, g.m_vertex_set.size()), last(l, u, g.m_vertex_set.size());
810 Объявляет — detail::does_edge_exist pred;
811 Операция — typedef typename Graph::in_edge_iterator in_edge_iterator;
812 Возвращает std::make_pair(in_edge_iterator(pred, first, last), in_edge_iterator(pred, last, last))
```

<a id="sym-1659743"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 818 · function

```
adjacency_matrix<D,VP,EP,GP,A>::degree_size_type boost::in_degree(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 818–827

```
822 Объявляет — typename adjacency_matrix< D, VP, EP, GP, A >::degree_size_type n = 0;
823 Объявляет — typename adjacency_matrix< D, VP, EP, GP, A >::in_edge_iterator f, l;
824 Цикл — for (boost::tie(f, l) = in_edges(u, g); f != l; ++f)
825   Операция — ++n
826 Возвращает n
```

<a id="sym-1659744"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 835 · function

```
boost::adjacent_vertices(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,const adjacency_matrix<D,VP,EP,GP,A> & g_)
```

AST · строки 835–847

```
839 Операция — typedef adjacency_matrix< D, VP, EP, GP, A > Graph;
840 Объявляет — const Graph& cg = static_cast< const Graph& >(g_);
841 Объявляет — Graph& g = const_cast< Graph& >(cg);
842 Операция — typedef typename Graph::adjacency_iterator adjacency_iterator;
843 Объявляет — typename Graph::out_edge_iterator first, last;
844 Записывает в boost::tie(first, last) значение out_edges(u, g)
845 Возвращает std::make_pair( adjacency_iterator(first, &g), adjacency_iterator(last, &g))
```

<a id="sym-1659745"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 855 · function

```
boost::vertices(const adjacency_matrix<D,VP,EP,GP,A> & g_)
```

AST · строки 855–860

```
857 Операция — typedef adjacency_matrix< D, VP, EP, GP, A > Graph;
858 Объявляет — Graph& g = const_cast< Graph& >(g_);
859 Возвращает std::make_pair(g.m_vertex_set.begin(), g.m_vertex_set.end())
```

<a id="sym-1659746"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 863 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertices_size_type boost::num_vertices(const adjacency_matrix<D,VP,EP,GP,A> & g)
```

Возвращает результат g.m_vertex_set.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–867

```
866 Возвращает g.m_vertex_set.size()
```

<a id="sym-1659747"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 875 · function

```
boost::edges(const adjacency_matrix<D,VP,EP,GP,A> & g_)
```

AST · строки 875–887

```
877 Операция — typedef adjacency_matrix< D, VP, EP, GP, A > Graph;
878 Объявляет — Graph& g = const_cast< Graph& >(g_);
880 Объявляет — typename Graph::unfiltered_edge_iter first( g.m_matrix.begin(), g.m_matrix.begin(), g.m_vertex_set.size()), last(g.m_matrix.end(), g.m_matrix.begin(), g.m_vertex_set.size());
883 Объявляет — detail::does_edge_exist pred;
884 Операция — typedef typename Graph::edge_iterator edge_iterator;
885 Возвращает std::make_pair( edge_iterator(pred, first, last), edge_iterator(pred, last, last))
```

<a id="sym-1659748"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 891 · function

```
adjacency_matrix<D,VP,EP,GP,A>::edges_size_type boost::num_edges(const adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 891–895

```
894 Возвращает g.m_num_edges
```

<a id="sym-1659749"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 905 · function

```
std::pair<typename adjacency_matrix<D,VP,EP,GP,A>::edge_descriptor,bool> boost::add_edge(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor v,const EP2 & ep,adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 905–924

```
909 Операция — typedef typename adjacency_matrix< D, VP, EP, GP, A >::edge_descriptor edge_descriptor;
911 Если (detail::get_edge_exists(g.get_edge(u, v), 0) == false)
913   Операция — ++(g.m_num_edges)
914   Вызывает detail::set_edge_property(g.get_edge(u, v), EP(ep), 0)
915   Вызывает detail::set_edge_exists(g.get_edge(u, v), true, 0)
916   Возвращает std::make_pair(edge_descriptor(true, u, v, &detail::get_edge_property(g.get_edge(u, v))), true)
920 Иначе
921   Возвращает std::make_pair(edge_descriptor(true, u, v, &detail::get_edge_property(g.get_edge(u, v))), false)
```

<a id="sym-1659750"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 929 · function

```
std::pair<typename adjacency_matrix<D,VP,EP,GP,A>::edge_descriptor,bool> boost::add_edge(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor v,adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 929–935

```
933 Объявляет — EP ep;
934 Возвращает add_edge(u, v, ep, g)
```

<a id="sym-1659751"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 939 · function

```
void boost::remove_edge(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor u,typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor v,adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 939–950

```
945 Если (detail::get_edge_exists(g.get_edge(u, v), 0))
947   Операция — --(g.m_num_edges)
948   Вызывает detail::set_edge_exists(g.get_edge(u, v), false, 0)
```

<a id="sym-1659752"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 954 · function

```
void boost::remove_edge(typename adjacency_matrix<D,VP,EP,GP,A>::edge_descriptor e,adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 954–959

```
958 Вызывает remove_edge(source(e, g), target(e, g), g)
```

<a id="sym-1659753"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 963 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::add_vertex(adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 963–968

```
966 Вызывает BOOST_ASSERT(false)
967 Возвращает *vertices(g).first
```

<a id="sym-1659754"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 973 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::add_vertex(const VP2 &,adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 973–978

```
976 Вызывает BOOST_ASSERT(false)
977 Возвращает *vertices(g).first
```

<a id="sym-1659755"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 981 · function

```
void boost::remove_vertex(typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor,adjacency_matrix<D,VP,EP,GP,A> &)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 981–987

```
986 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1659756"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 991 · function

```
void boost::clear_vertex(typename adjacency_matrix<directedS,VP,EP,GP,A>::vertex_descriptor u,adjacency_matrix<directedS,VP,EP,GP,A> & g)
```

AST · строки 991–1001

```
995 Объявляет — typename adjacency_matrix< directedS, VP, EP, GP, A >::vertex_iterator vi, vi_end;
997 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
998   Вызывает remove_edge(u, *vi, g)
999 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
1000   Вызывает remove_edge(*vi, u, g)
```

<a id="sym-1659757"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1005 · function

```
void boost::clear_vertex(typename adjacency_matrix<undirectedS,VP,EP,GP,A>::vertex_descriptor u,adjacency_matrix<undirectedS,VP,EP,GP,A> & g)
```

AST · строки 1005–1014

```
1010 Объявляет — typename adjacency_matrix< undirectedS, VP, EP, GP, A >::vertex_iterator vi, vi_end;
1012 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
1013   Вызывает remove_edge(u, *vi, g)
```

<a id="sym-1659758"></a>

## boost::adj_mat_pm_helper::get_nonconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1045 · function

```
type boost::adj_mat_pm_helper::get_nonconst(adjacency_matrix<D,VP,EP,GP,A> & g,Prop prop)
```

AST · строки 1045–1049

```
1047 Возвращает type( prop, all_map_type(g.m_vertex_properties.begin(), vi_map_type()))
```

<a id="sym-1659759"></a>

## boost::adj_mat_pm_helper::get_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1051 · function

```
const_type boost::adj_mat_pm_helper::get_const(const adjacency_matrix<D,VP,EP,GP,A> & g,Prop prop)
```

AST · строки 1051–1056

```
1054 Возвращает const_type(prop, all_map_const_type(g.m_vertex_properties.begin(), vi_map_type()))
```

<a id="sym-1659760"></a>

## boost::adj_mat_pm_helper::get_nonconst_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1058 · function

```
single_nonconst_type boost::adj_mat_pm_helper::get_nonconst_one(adjacency_matrix<D,VP,EP,GP,A> & g,Prop prop,arg_type v)
```

AST · строки 1058–1063

```
1061 Возвращает lookup_one_property< VP, Prop >::lookup( g.m_vertex_properties[v], prop)
```

<a id="sym-1659761"></a>

## boost::adj_mat_pm_helper::get_const_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1065 · function

```
single_const_type boost::adj_mat_pm_helper::get_const_one(const adjacency_matrix<D,VP,EP,GP,A> & g,Prop prop,arg_type v)
```

AST · строки 1065–1070

```
1068 Возвращает lookup_one_property< const VP, Prop >::lookup( g.m_vertex_properties[v], prop)
```

<a id="sym-1659762"></a>

## boost::adj_mat_pm_helper::lookup_property_from_edge::lookup_property_from_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1083 · function

```
boost::adj_mat_pm_helper::lookup_property_from_edge::lookup_property_from_edge(Tag tag)
```

AST · строки 1083–1083

```
1083 Инициализирует — : tag(tag)
1083 Пустое тело функции.
```

<a id="sym-1659763"></a>

## boost::adj_mat_pm_helper::lookup_property_from_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1089 · function

```
result_type boost::adj_mat_pm_helper::lookup_property_from_edge::operator ()(edge_descriptor e) const
```

AST · строки 1089–1093

```
1091 Возвращает lookup_one_property< ep_type_nonref, Tag >::lookup( *static_cast< ep_type_nonref* >(e.get_property()), tag)
```

<a id="sym-1659764"></a>

## boost::adj_mat_pm_helper::get_nonconst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1113 · function

```
type boost::adj_mat_pm_helper::get_nonconst(adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag)
```

Возвращает результат type с аргументами tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1113–1116

```
1115 Возвращает type(tag)
```

<a id="sym-1659765"></a>

## boost::adj_mat_pm_helper::get_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1118 · function

```
const_type boost::adj_mat_pm_helper::get_const(const adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag)
```

Возвращает результат const_type с аргументами tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1118–1122

```
1121 Возвращает const_type(tag)
```

<a id="sym-1659766"></a>

## boost::adj_mat_pm_helper::get_nonconst_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1124 · function

```
single_nonconst_type boost::adj_mat_pm_helper::get_nonconst_one(adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag,edge_descriptor e)
```

AST · строки 1124–1129

```
1127 Возвращает lookup_one_property< EP, Tag >::lookup( *static_cast< EP* >(e.get_property()), tag)
```

<a id="sym-1659767"></a>

## boost::adj_mat_pm_helper::get_const_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1131 · function

```
single_const_type boost::adj_mat_pm_helper::get_const_one(const adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag,edge_descriptor e)
```

AST · строки 1131–1137

```
1135 Возвращает lookup_one_property< const EP, Tag >::lookup( *static_cast< const EP* >(e.get_property()), tag)
```

<a id="sym-1659768"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1151 · function

```
property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::type boost::get(Tag tag,adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 1151–1156

```
1154 Возвращает property_map< adjacency_matrix< D, VP, EP, GP, A >, Tag >::get_nonconst(g, tag)
```

<a id="sym-1659769"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1161 · function

```
property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::const_type boost::get(Tag tag,const adjacency_matrix<D,VP,EP,GP,A> & g)
```

AST · строки 1161–1165

```
1163 Возвращает property_map< adjacency_matrix< D, VP, EP, GP, A >, Tag >::get_const( g, tag)
```

<a id="sym-1659770"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1171 · function

```
property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::single_nonconst_type boost::get(Tag tag,adjacency_matrix<D,VP,EP,GP,A> & g,typename property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::arg_type a)
```

AST · строки 1171–1177

```
1175 Возвращает property_map< adjacency_matrix< D, VP, EP, GP, A >, Tag >::get_nonconst_one(g, tag, a)
```

<a id="sym-1659771"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1183 · function

```
property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::single_const_type boost::get(Tag tag,const adjacency_matrix<D,VP,EP,GP,A> & g,typename property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::arg_type a)
```

AST · строки 1183–1189

```
1187 Возвращает property_map< adjacency_matrix< D, VP, EP, GP, A >, Tag >::get_const_one(g, tag, a)
```

<a id="sym-1659772"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1193 · function

```
void boost::put(Tag tag,adjacency_matrix<D,VP,EP,GP,A> & g,typename property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::arg_type a,typename property_map<adjacency_matrix<D,VP,EP,GP,A>,Tag>::single_const_type val)
```

AST · строки 1193–1202

```
1199 Записывает в property_map< adjacency_matrix< D, VP, EP, GP, A >, Tag >::get_nonconst_one( g, tag, a) значение val
```

<a id="sym-1659773"></a>

## boost::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1207 · function

```
void boost::set_property(adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag,const Value & value)
```

AST · строки 1207–1211

```
1210 Записывает в get_property_value(g.m_property, tag) значение value
```

<a id="sym-1659774"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1217 · function

```
graph_property<adjacency_matrix<D,VP,EP,GP,A>,Tag>::type & boost::get_property(adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag)
```

Возвращает результат get_property_value с аргументами g.m_property, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1217–1220

```
1219 Возвращает get_property_value(g.m_property, tag)
```

<a id="sym-1659775"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1226 · function

```
const typename graph_property<adjacency_matrix<D,VP,EP,GP,A>,Tag>::type & boost::get_property(const adjacency_matrix<D,VP,EP,GP,A> & g,Tag tag)
```

Возвращает результат get_property_value с аргументами g.m_property, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1229

```
1228 Возвращает get_property_value(g.m_property, tag)
```

<a id="sym-1659776"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1246 · function

```
property_map<adjacency_matrix<D,VP,EP,GP,A>,vertex_index_t>::const_type boost::get(vertex_index_t,adjacency_matrix<D,VP,EP,GP,A> &)
```

AST с фрагментами · строки 1246–1250

```
1248 Возвращает typename property_map< adjacency_matrix< D, VP, EP, GP, A >, vertex_index_t >::const_type()
```

<a id="sym-1659777"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1253 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::get(vertex_index_t,adjacency_matrix<D,VP,EP,GP,A> &,typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor v)
```

AST · строки 1253–1258

```
1257 Возвращает v
```

<a id="sym-1659778"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1263 · function

```
property_map<adjacency_matrix<D,VP,EP,GP,A>,vertex_index_t>::const_type boost::get(vertex_index_t,const adjacency_matrix<D,VP,EP,GP,A> &)
```

AST с фрагментами · строки 1263–1267

```
1265 Возвращает typename property_map< adjacency_matrix< D, VP, EP, GP, A >, vertex_index_t >::const_type()
```

<a id="sym-1659779"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1270 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::get(vertex_index_t,const adjacency_matrix<D,VP,EP,GP,A> &,typename adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor v)
```

AST · строки 1270–1275

```
1274 Возвращает v
```

<a id="sym-1659780"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/adjacency_matrix.hpp, строка 1281 · function

```
adjacency_matrix<D,VP,EP,GP,A>::vertex_descriptor boost::vertex(typename adjacency_matrix<D,VP,EP,GP,A>::vertices_size_type n,const adjacency_matrix<D,VP,EP,GP,A> &)
```

AST · строки 1281–1286

```
1285 Возвращает n
```

<a id="sym-1659781"></a>

## boost::AStarHeuristicConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 37 · function

```
void boost::AStarHeuristicConcept::constraints()
```

AST · строки 37–41

```
39 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Heuristic >))
40 Вызывает h(u)
```

<a id="sym-1659782"></a>

## boost::astar_heuristic::astar_heuristic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 52 · function

```
boost::astar_heuristic::astar_heuristic()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1659783"></a>

## boost::astar_heuristic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 53 · function

```
CostType boost::astar_heuristic::operator ()(Vertex u)
```

AST · строки 53–53

```
53 Возвращает static_cast< CostType >(0)
```

<a id="sym-1659784"></a>

## boost::AStarVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 58 · function

```
void boost::AStarVisitorConcept::constraints()
```

AST · строки 58–69

```
60 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
61 Вызывает vis.initialize_vertex(u, g)
62 Вызывает vis.discover_vertex(u, g)
63 Вызывает vis.examine_vertex(u, g)
64 Вызывает vis.examine_edge(e, g)
65 Вызывает vis.edge_relaxed(e, g)
66 Вызывает vis.edge_not_relaxed(e, g)
67 Вызывает vis.black_target(e, g)
68 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1659785"></a>

## boost::astar_visitor::astar_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 80 · function

```
boost::astar_visitor::astar_visitor()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1659786"></a>

## boost::astar_visitor::astar_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 81 · function

```
boost::astar_visitor::astar_visitor(Visitors vis)
```

AST · строки 81–81

```
81 Инициализирует — : bfs_visitor< Visitors >(vis)
81 Пустое тело функции.
```

<a id="sym-1659787"></a>

## boost::astar_visitor::edge_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 84 · function

```
void boost::astar_visitor::edge_relaxed(Edge e,const Graph & g)
```

AST · строки 84–87

```
86 Вызывает invoke_visitors(this->m_vis, e, g, on_edge_relaxed())
```

<a id="sym-1659788"></a>

## boost::astar_visitor::edge_not_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 89 · function

```
void boost::astar_visitor::edge_not_relaxed(Edge e,const Graph & g)
```

AST · строки 89–92

```
91 Вызывает invoke_visitors(this->m_vis, e, g, on_edge_not_relaxed())
```

<a id="sym-1659789"></a>

## boost::astar_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 95 · function

```
void boost::astar_visitor::tree_edge(Edge e,const Graph & g)
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1659790"></a>

## boost::astar_visitor::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 99 · function

```
void boost::astar_visitor::non_tree_edge(Edge e,const Graph & g)
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-1659791"></a>

## boost::make_astar_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 104 · function

```
astar_visitor<Visitors> boost::make_astar_visitor(Visitors vis)
```

AST · строки 104–107

```
106 Возвращает astar_visitor< Visitors >(vis)
```

<a id="sym-1659792"></a>

## boost::detail::astar_bfs_visitor::astar_bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 126 · function

```
boost::detail::astar_bfs_visitor::astar_bfs_visitor(AStarHeuristic h,UniformCostVisitor vis,UpdatableQueue & Q,PredecessorMap p,CostMap c,DistanceMap d,WeightMap w,ColorMap col,BinaryFunction combine,BinaryPredicate compare,C zero)
```

AST · строки 126–142

```
130 Инициализирует — : m_h(h) , m_vis(vis) , m_Q(Q) , m_predecessor(p) , m_cost(c) , m_distance(d) , m_weight(w) , m_color(col) , m_combine(combine) , m_compare(compare) , m_zero(zero)
141 Пустое тело функции.
```

<a id="sym-1659793"></a>

## boost::detail::astar_bfs_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 145 · function

```
void boost::detail::astar_bfs_visitor::initialize_vertex(Vertex u,const Graph & g)
```

Передаёт управление m_vis.initialize_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает m_vis.initialize_vertex(u, g)
```

<a id="sym-1659794"></a>

## boost::detail::astar_bfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 150 · function

```
void boost::detail::astar_bfs_visitor::discover_vertex(Vertex u,const Graph & g)
```

Передаёт управление m_vis.discover_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает m_vis.discover_vertex(u, g)
```

<a id="sym-1659795"></a>

## boost::detail::astar_bfs_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 155 · function

```
void boost::detail::astar_bfs_visitor::examine_vertex(Vertex u,const Graph & g)
```

Передаёт управление m_vis.examine_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает m_vis.examine_vertex(u, g)
```

<a id="sym-1659796"></a>

## boost::detail::astar_bfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 160 · function

```
void boost::detail::astar_bfs_visitor::finish_vertex(Vertex u,const Graph & g)
```

Передаёт управление m_vis.finish_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает m_vis.finish_vertex(u, g)
```

<a id="sym-1659797"></a>

## boost::detail::astar_bfs_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 165 · function

```
void boost::detail::astar_bfs_visitor::examine_edge(Edge e,const Graph & g)
```

AST · строки 165–170

```
167 Если (m_compare(get(m_weight, e), m_zero))
168   Вызывает BOOST_THROW_EXCEPTION(negative_edge())
169 Вызывает m_vis.examine_edge(e, g)
```

<a id="sym-1659798"></a>

## boost::detail::astar_bfs_visitor::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 172 · function

```
void boost::detail::astar_bfs_visitor::non_tree_edge(Edge,const Graph &)
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-1659799"></a>

## boost::detail::astar_bfs_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 177 · function

```
void boost::detail::astar_bfs_visitor::tree_edge(Edge e,const Graph & g)
```

AST · строки 177–192

```
179 Объявляет — using boost::get;
180 Объявляет — bool m_decreased = relax(e, g, m_weight, m_predecessor, m_distance, m_combine, m_compare);
183 Если (m_decreased)
185   Вызывает m_vis.edge_relaxed(e, g)
186   Вызывает put(m_cost, target(e, g), m_combine( get(m_distance, target(e, g)), m_h(target(e, g))))
190 Иначе
191   Вызывает m_vis.edge_not_relaxed(e, g)
```

<a id="sym-1659800"></a>

## boost::detail::astar_bfs_visitor::gray_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 195 · function

```
void boost::detail::astar_bfs_visitor::gray_target(Edge e,const Graph & g)
```

AST · строки 195–211

```
197 Объявляет — using boost::get;
198 Объявляет — bool m_decreased = relax(e, g, m_weight, m_predecessor, m_distance, m_combine, m_compare);
201 Если (m_decreased)
203   Вызывает put(m_cost, target(e, g), m_combine( get(m_distance, target(e, g)), m_h(target(e, g))))
206   Вызывает m_Q.update(target(e, g))
207   Вызывает m_vis.edge_relaxed(e, g)
209 Иначе
210   Вызывает m_vis.edge_not_relaxed(e, g)
```

<a id="sym-1659801"></a>

## boost::detail::astar_bfs_visitor::black_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 214 · function

```
void boost::detail::astar_bfs_visitor::black_target(Edge e,const Graph & g)
```

AST · строки 214–232

```
216 Объявляет — using boost::get;
217 Объявляет — bool m_decreased = relax(e, g, m_weight, m_predecessor, m_distance, m_combine, m_compare);
220 Если (m_decreased)
222   Вызывает m_vis.edge_relaxed(e, g)
223   Вызывает put(m_cost, target(e, g), m_combine( get(m_distance, target(e, g)), m_h(target(e, g))))
226   Вызывает m_Q.push(target(e, g))
227   Вызывает put(m_color, target(e, g), Color::gray())
228   Вызывает m_vis.black_target(e, g)
230 Иначе
231   Вызывает m_vis.edge_not_relaxed(e, g)
```

<a id="sym-1659802"></a>

## boost::astar_search_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 254 · function

```
void boost::astar_search_no_init(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,AStarVisitor vis,PredecessorMap predecessor,CostMap cost,DistanceMap distance,WeightMap weight,ColorMap color,VertexIndexMap index_map,CompareFunction compare,CombineFunction combine,CostInf,CostZero zero)
```

AST · строки 254–277

```
261 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor Vertex;
262 Операция — typedef boost::vector_property_map< std::size_t, VertexIndexMap > IndexInHeapMap;
264 Объявляет — IndexInHeapMap index_in_heap(index_map);
265 Операция — typedef d_ary_heap_indirect< Vertex, 4, IndexInHeapMap, CostMap, CompareFunction > MutableQueue;
268 Объявляет — MutableQueue Q(cost, index_in_heap, compare);
270 Объявляет — detail::astar_bfs_visitor< AStarHeuristic, AStarVisitor, MutableQueue, PredecessorMap, CostMap, DistanceMap, WeightMap, ColorMap, CombineFunction, CompareFunction > bfs_vis(h, vis, Q, predecessor, cost, distance, weight, color, combine, compare, zero);
276 Вызывает breadth_first_visit(g, s, Q, bfs_vis, color)
```

<a id="sym-1659803"></a>

## boost::graph_detail::select1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 285 · function

```
A boost::graph_detail::select1st::operator ()(const std::pair<A,B> & p) const
```

AST · строки 285–285

```
285 Возвращает p.first
```

<a id="sym-1659804"></a>

## boost::astar_search_no_init_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 293 · function

```
void boost::astar_search_no_init_tree(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,AStarVisitor vis,PredecessorMap predecessor,CostMap cost,DistanceMap distance,WeightMap weight,CompareFunction compare,CombineFunction combine,CostInf,CostZero zero)
```

AST · строки 293–346

```
300 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor Vertex;
301 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
302 Операция — typedef d_ary_heap_indirect< std::pair< Distance, Vertex >, 4, null_property_map< std::pair< Distance, Vertex >, std::size_t >, function_property_map< graph_detail::select1st< Distance, Vertex >, std::pair< Distance, Vertex > >, CompareFunction > MutableQueue;
308 Объявляет — MutableQueue Q(make_function_property_map< std::pair< Distance, Vertex > >( graph_detail::select1st< Distance, Vertex >()), null_property_map< std::pair< Distance, Vertex >, std::size_t >(), compare);
313 Вызывает vis.discover_vertex(s, g)
314 Вызывает Q.push(std::make_pair(get(cost, s), s))
315 Цикл с условием — while (!Q.empty())
317   Объявляет — Vertex v;
318   Объявляет — Distance v_rank;
319   Записывает в boost::tie(v_rank, v) значение Q.top()
320   Вызывает Q.pop()
321   Вызывает vis.examine_vertex(v, g)
322   Вложенное определение — BGL_FORALL_OUTEDGES_T(v, e, g, VertexListGraph)
344   Вызывает vis.finish_vertex(v, g)
```

<a id="sym-1659805"></a>

## boost::astar_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 354 · function

```
void boost::astar_search(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,AStarVisitor vis,PredecessorMap predecessor,CostMap cost,DistanceMap distance,WeightMap weight,VertexIndexMap index_map,ColorMap color,CompareFunction compare,CombineFunction combine,CostInf inf,CostZero zero)
```

AST · строки 354–378

```
362 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
363 Операция — typedef color_traits< ColorValue > Color;
364 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator ui, ui_end;
365 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
367   Вызывает put(color, *ui, Color::white())
368   Вызывает put(distance, *ui, inf)
369   Вызывает put(cost, *ui, inf)
370   Вызывает put(predecessor, *ui, *ui)
371   Вызывает vis.initialize_vertex(*ui, g)
373 Вызывает put(distance, s, zero)
374 Вызывает put(cost, s, h(s))
376 Вызывает astar_search_no_init(g, s, h, vis, predecessor, cost, distance, weight, color, index_map, compare, combine, inf, zero)
```

<a id="sym-1659806"></a>

## boost::astar_search_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 385 · function

```
void boost::astar_search_tree(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,AStarVisitor vis,PredecessorMap predecessor,CostMap cost,DistanceMap distance,WeightMap weight,CompareFunction compare,CombineFunction combine,CostInf inf,CostZero zero)
```

AST · строки 385–406

```
393 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator ui, ui_end;
394 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
396   Вызывает put(distance, *ui, inf)
397   Вызывает put(cost, *ui, inf)
398   Вызывает put(predecessor, *ui, *ui)
399   Вызывает vis.initialize_vertex(*ui, g)
401 Вызывает put(distance, s, zero)
402 Вызывает put(cost, s, h(s))
404 Вызывает astar_search_no_init_tree(g, s, h, vis, predecessor, cost, distance, weight, compare, combine, inf, zero)
```

<a id="sym-1659807"></a>

## boost::astar_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 411 · function

```
void boost::astar_search(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 411–474

```
415 Объявляет — using namespace boost::graph::keywords;
416 Операция — typedef bgl_named_params< P, T, R > params_type;
417 Вызывает BOOST_GRAPH_DECLARE_CONVERTED_PARAMETERS(params_type, params)
421 Операция — typedef typename boost::detail::override_const_property_result< arg_pack_type, boost::graph::keywords::tag::weight_map, edge_weight_t, VertexListGraph >::type weight_map_type;
425 Операция — typedef typename boost::property_traits< weight_map_type >::value_type D;
426 Объявляет — const D inf = arg_pack[_distance_inf || detail::get_max< D >()];
427 Объявляет — const D zero_actual = D();
428 Объявляет — const D zero_d = arg_pack[_distance_zero | zero_actual];
429 Объявляет — null_visitor null_vis;
430 Объявляет — astar_visitor< null_visitor > default_visitor(null_vis);
431 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::visitor, dummy_property_map& >::type vis = arg_pack[_visitor | default_visitor];
434 Объявляет — dummy_property_map dummy_prop;
435 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::predecessor_map, dummy_property_map& >::type pred_map = arg_pack[_predecessor_map | dummy_prop];
439 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::rank_map, D > rank_map_gen(zero_actual);
442 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::rank_map, D >::map_type r_map = rank_map_gen(g, arg_pack);
445 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::distance_map, D > dist_map_gen(zero_actual);
448 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::distance_map, D >::map_type dist_map = dist_map_gen(g, arg_pack);
451 Объявляет — weight_map_type w_map = detail::override_const_property( arg_pack, _weight_map, g, edge_weight);
453 Объявляет — typename boost::detail::override_const_property_result< arg_pack_type, boost::graph::keywords::tag::vertex_index_map, vertex_index_t, VertexListGraph >::type v_i_map = detail::override_const_property( arg_pack, _vertex_index_map, g, vertex_index);
458 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::color_map, boost::default_color_type >::map_type c_map = boost::detail::make_color_map_from_arg_pack(g, arg_pack);
462 Объявляет — std::less< D > default_compare;
463 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_compare, std::less< D >& >::type dist_comp = arg_pack[_distance_compare | default_compare];
467 Объявляет — closed_plus< D > default_combine(inf);
468 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_combine, closed_plus< D >& >::type dist_comb = arg_pack[_distance_combine | default_combine];
472 Вызывает astar_search(g, s, h, vis, pred_map, r_map, dist_map, w_map, v_i_map, c_map, dist_comp, dist_comb, inf, zero_d)
```

<a id="sym-1659808"></a>

## boost::astar_search_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 478 · function

```
void boost::astar_search_tree(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 478–532

```
482 Объявляет — using namespace boost::graph::keywords;
483 Операция — typedef bgl_named_params< P, T, R > params_type;
484 Вызывает BOOST_GRAPH_DECLARE_CONVERTED_PARAMETERS(params_type, params)
488 Операция — typedef typename boost::detail::override_const_property_result< arg_pack_type, boost::graph::keywords::tag::weight_map, edge_weight_t, VertexListGraph >::type weight_map_type;
492 Операция — typedef typename boost::property_traits< weight_map_type >::value_type D;
493 Объявляет — const D inf = arg_pack[_distance_inf || detail::get_max< D >()];
494 Объявляет — const D zero_actual = D();
495 Объявляет — const D zero_d = arg_pack[_distance_zero | zero_actual];
496 Объявляет — null_visitor null_vis;
497 Объявляет — astar_visitor< null_visitor > default_visitor(null_vis);
498 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::visitor, dummy_property_map& >::type vis = arg_pack[_visitor | default_visitor];
501 Объявляет — dummy_property_map dummy_prop;
502 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::predecessor_map, dummy_property_map& >::type pred_map = arg_pack[_predecessor_map | dummy_prop];
506 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::rank_map, D > rank_map_gen(zero_actual);
509 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::rank_map, D >::map_type r_map = rank_map_gen(g, arg_pack);
512 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::distance_map, D > dist_map_gen(zero_actual);
515 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::distance_map, D >::map_type dist_map = dist_map_gen(g, arg_pack);
518 Объявляет — weight_map_type w_map = detail::override_const_property( arg_pack, _weight_map, g, edge_weight);
520 Объявляет — std::less< D > default_compare;
521 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_compare, std::less< D >& >::type dist_comp = arg_pack[_distance_compare | default_compare];
525 Объявляет — closed_plus< D > default_combine(inf);
526 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_combine, closed_plus< D >& >::type dist_comb = arg_pack[_distance_combine | default_combine];
530 Вызывает astar_search_tree(g, s, h, vis, pred_map, r_map, dist_map, w_map, dist_comp, dist_comb, inf, zero_d)
```

<a id="sym-1659809"></a>

## boost::astar_search_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 536 · function

```
void boost::astar_search_no_init(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 536–596

```
540 Объявляет — using namespace boost::graph::keywords;
541 Операция — typedef bgl_named_params< P, T, R > params_type;
542 Вызывает BOOST_GRAPH_DECLARE_CONVERTED_PARAMETERS(params_type, params)
543 Операция — typedef typename boost::detail::override_const_property_result< arg_pack_type, boost::graph::keywords::tag::weight_map, edge_weight_t, VertexListGraph >::type weight_map_type;
547 Операция — typedef typename boost::property_traits< weight_map_type >::value_type D;
548 Объявляет — const D inf = arg_pack[_distance_inf || detail::get_max< D >()];
549 Объявляет — const D zero_actual = D();
550 Объявляет — const D zero_d = arg_pack[_distance_zero | zero_actual];
551 Объявляет — null_visitor null_vis;
552 Объявляет — astar_visitor< null_visitor > default_visitor(null_vis);
553 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::visitor, dummy_property_map& >::type vis = arg_pack[_visitor | default_visitor];
556 Объявляет — dummy_property_map dummy_prop;
557 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::predecessor_map, dummy_property_map& >::type pred_map = arg_pack[_predecessor_map | dummy_prop];
561 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::rank_map, D > rank_map_gen(zero_actual);
564 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::rank_map, D >::map_type r_map = rank_map_gen(g, arg_pack);
567 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::distance_map, D > dist_map_gen(zero_actual);
570 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::distance_map, D >::map_type dist_map = dist_map_gen(g, arg_pack);
573 Объявляет — weight_map_type w_map = detail::override_const_property( arg_pack, _weight_map, g, edge_weight);
575 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::color_map, boost::default_color_type >::map_type c_map = boost::detail::make_color_map_from_arg_pack(g, arg_pack);
579 Объявляет — typename boost::detail::override_const_property_result< arg_pack_type, boost::graph::keywords::tag::vertex_index_map, vertex_index_t, VertexListGraph >::type v_i_map = detail::override_const_property( arg_pack, _vertex_index_map, g, vertex_index);
584 Объявляет — std::less< D > default_compare;
585 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_compare, std::less< D >& >::type dist_comp = arg_pack[_distance_compare | default_compare];
589 Объявляет — closed_plus< D > default_combine(inf);
590 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_combine, closed_plus< D >& >::type dist_comb = arg_pack[_distance_combine | default_combine];
594 Вызывает astar_search_no_init(g, s, h, vis, pred_map, r_map, dist_map, w_map, c_map, v_i_map, dist_comp, dist_comb, inf, zero_d)
```

<a id="sym-1659810"></a>

## boost::astar_search_no_init_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/astar_search.hpp, строка 600 · function

```
void boost::astar_search_no_init_tree(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,AStarHeuristic h,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 600–651

```
604 Объявляет — using namespace boost::graph::keywords;
605 Операция — typedef bgl_named_params< P, T, R > params_type;
606 Вызывает BOOST_GRAPH_DECLARE_CONVERTED_PARAMETERS(params_type, params)
607 Операция — typedef typename boost::detail::override_const_property_result< arg_pack_type, boost::graph::keywords::tag::weight_map, edge_weight_t, VertexListGraph >::type weight_map_type;
611 Операция — typedef typename boost::property_traits< weight_map_type >::value_type D;
612 Объявляет — const D inf = arg_pack[_distance_inf || detail::get_max< D >()];
613 Объявляет — const D zero_actual = D();
614 Объявляет — const D zero_d = arg_pack[_distance_zero | zero_actual];
615 Объявляет — null_visitor null_vis;
616 Объявляет — astar_visitor< null_visitor > default_visitor(null_vis);
617 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::visitor, dummy_property_map& >::type vis = arg_pack[_visitor | default_visitor];
620 Объявляет — dummy_property_map dummy_prop;
621 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::predecessor_map, dummy_property_map& >::type pred_map = arg_pack[_predecessor_map | dummy_prop];
625 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::rank_map, D > rank_map_gen(zero_actual);
628 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::rank_map, D >::map_type r_map = rank_map_gen(g, arg_pack);
631 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::distance_map, D > dist_map_gen(zero_actual);
634 Объявляет — typename boost::detail::map_maker< VertexListGraph, arg_pack_type, boost::graph::keywords::tag::distance_map, D >::map_type dist_map = dist_map_gen(g, arg_pack);
637 Объявляет — weight_map_type w_map = detail::override_const_property( arg_pack, _weight_map, g, edge_weight);
639 Объявляет — std::less< D > default_compare;
640 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_compare, std::less< D >& >::type dist_comp = arg_pack[_distance_compare | default_compare];
644 Объявляет — closed_plus< D > default_combine(inf);
645 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::distance_combine, closed_plus< D >& >::type dist_comb = arg_pack[_distance_combine | default_combine];
649 Вызывает astar_search_no_init_tree(g, s, h, vis, pred_map, r_map, dist_map, w_map, dist_comp, dist_comb, inf, zero_d)
```

<a id="sym-1659811"></a>

## boost::ith_bandwidth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bandwidth.hpp, строка 20 · function

```
graph_traits<Graph>::vertices_size_type boost::ith_bandwidth(typename graph_traits<Graph>::vertex_descriptor i,const Graph & g,VertexIndexMap index)
```

AST с фрагментами · строки 20–38

```
24 Вызывает BOOST_USING_STD_MAX()
25 Объявляет — using std::abs;
26 Операция — typedef typename graph_traits< Graph >::vertices_size_type vertices_size_type;
28 Объявляет — vertices_size_type b = 0;
29 Объявляет — typename graph_traits< Graph >::out_edge_iterator e, end;
30 Цикл — for (boost::tie(e, end) = out_edges(i, g); e != end; ++e)
32   Объявляет — int f_i = get(index, i);
33   Объявляет — int f_j = get(index, target(*e, g));
34   Обновляет b операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( b, vertices_size_type(abs(f_i - f_j)))
37 Возвращает b
```

<a id="sym-1659812"></a>

## boost::ith_bandwidth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bandwidth.hpp, строка 41 · function

```
graph_traits<Graph>::vertices_size_type boost::ith_bandwidth(typename graph_traits<Graph>::vertex_descriptor i,const Graph & g)
```

AST · строки 41–45

```
44 Возвращает ith_bandwidth(i, g, get(vertex_index, g))
```

<a id="sym-1659813"></a>

## boost::bandwidth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bandwidth.hpp, строка 48 · function

```
graph_traits<Graph>::vertices_size_type boost::bandwidth(const Graph & g,VertexIndexMap index)
```

AST с фрагментами · строки 48–65

```
51 Вызывает BOOST_USING_STD_MAX()
52 Объявляет — using std::abs;
53 Операция — typedef typename graph_traits< Graph >::vertices_size_type vertices_size_type;
55 Объявляет — vertices_size_type b = 0;
56 Объявляет — typename graph_traits< Graph >::edge_iterator i, end;
57 Цикл — for (boost::tie(i, end) = edges(g); i != end; ++i)
59   Объявляет — int f_i = get(index, source(*i, g));
60   Объявляет — int f_j = get(index, target(*i, g));
61   Обновляет b операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( b, vertices_size_type(abs(f_i - f_j)))
64 Возвращает b
```

<a id="sym-1659814"></a>

## boost::bandwidth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bandwidth.hpp, строка 68 · function

```
graph_traits<Graph>::vertices_size_type boost::bandwidth(const Graph & g)
```

AST · строки 68–71

```
70 Возвращает bandwidth(g, get(vertex_index, g))
```

<a id="sym-1659815"></a>

## boost::edgesum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bandwidth.hpp, строка 74 · function

```
graph_traits<Graph>::vertices_size_type boost::edgesum(const Graph & g,VertexIndexMap index_map)
```

AST · строки 74–90

```
77 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
78 Операция — typedef typename detail::numeric_traits< size_type >::difference_type diff_t;
80 Объявляет — size_type sum = 0;
81 Объявляет — typename graph_traits< Graph >::edge_iterator i, end;
82 Цикл — for (boost::tie(i, end) = edges(g); i != end; ++i)
84   Объявляет — diff_t f_u = get(index_map, source(*i, g));
85   Объявляет — diff_t f_v = get(index_map, target(*i, g));
86   Объявляет — using namespace std;
87   Обновляет sum операцией += с abs(f_u - f_v)
89 Возвращает sum
```

<a id="sym-1659816"></a>

## boost::bc_clustering_threshold::bc_clustering_threshold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bc_clustering.hpp, строка 32 · function

```
boost::bc_clustering_threshold::bc_clustering_threshold(T threshold)
```

AST · строки 32–35

```
33 Инициализирует — : threshold(threshold), dividend(1.0)
34 Пустое тело функции.
```

<a id="sym-1659817"></a>

## boost::bc_clustering_threshold::bc_clustering_threshold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bc_clustering.hpp, строка 50 · function

```
boost::bc_clustering_threshold::bc_clustering_threshold(T threshold,const Graph & g,bool normalize=true)
```

AST · строки 50–59

```
51 Инициализирует — : threshold(threshold), dividend(1.0)
53 Если (normalize)
55   Объявляет — typename graph_traits< Graph >::vertices_size_type n = num_vertices(g);
57   Записывает в dividend значение T((n - 1) * (n - 2)) / T(2)
```

<a id="sym-1659818"></a>

## boost::bc_clustering_threshold::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bc_clustering.hpp, строка 65 · function

```
bool boost::bc_clustering_threshold::operator ()(T max_centrality,Edge,const Graph &)
```

AST · строки 65–68

```
67 Возвращает (max_centrality / dividend) < threshold
```

<a id="sym-1659819"></a>

## boost::betweenness_centrality_clustering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bc_clustering.hpp, строка 112 · function

```
void boost::betweenness_centrality_clustering(MutableGraph & g,Done done,EdgeCentralityMap edge_centrality,VertexIndexMap vertex_index)
```

AST · строки 112–141

```
115 Операция — typedef typename property_traits< EdgeCentralityMap >::value_type centrality_type;
117 Операция — typedef typename graph_traits< MutableGraph >::edge_iterator edge_iterator;
118 Операция — typedef typename graph_traits< MutableGraph >::edge_descriptor edge_descriptor;
121 Если (has_no_edges(g))
122   Завершает вызов без значения
125 Объявляет — indirect_cmp< EdgeCentralityMap, std::less< centrality_type > > cmp( edge_centrality);
128 Объявляет — bool is_done;
129 Тело цикла — do
131   Вызывает brandes_betweenness_centrality(g, edge_centrality_map(edge_centrality) .vertex_index_map(vertex_index))
134   Объявляет — std::pair< edge_iterator, edge_iterator > edges_iters = edges(g);
135   Объявляет — edge_descriptor e = *boost::first_max_element(edges_iters.first, edges_iters.second, cmp);
137   Записывает в is_done значение done(get(edge_centrality, e), e, g)
138   Если (!is_done)
139     Вызывает remove_edge(e, g)
129 Условие продолжения — (!is_done && !has_no_edges(g))
```

<a id="sym-1659820"></a>

## boost::betweenness_centrality_clustering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bc_clustering.hpp, строка 147 · function

```
void boost::betweenness_centrality_clustering(MutableGraph & g,Done done,EdgeCentralityMap edge_centrality)
```

AST · строки 147–152

```
150 Вызывает betweenness_centrality_clustering( g, done, edge_centrality, get(vertex_index, g))
```

<a id="sym-1659821"></a>

## boost::betweenness_centrality_clustering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bc_clustering.hpp, строка 158 · function

```
void boost::betweenness_centrality_clustering(MutableGraph & g,Done done)
```

AST · строки 158–165

```
160 Операция — typedef typename Done::centrality_type centrality_type;
161 Объявляет — std::vector< centrality_type > edge_centrality(num_edges(g));
162 Вызывает betweenness_centrality_clustering(g, done, make_iterator_property_map(edge_centrality.begin(), get(edge_index, g)), get(vertex_index, g))
```

<a id="sym-1659822"></a>

## boost::BellmanFordVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 38 · function

```
void boost::BellmanFordVisitorConcept::constraints()
```

AST · строки 38–46

```
40 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
41 Вызывает vis.examine_edge(e, g)
42 Вызывает vis.edge_relaxed(e, g)
43 Вызывает vis.edge_not_relaxed(e, g)
44 Вызывает vis.edge_minimized(e, g)
45 Вызывает vis.edge_not_minimized(e, g)
```

<a id="sym-1659823"></a>

## boost::bellman_visitor::bellman_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 55 · function

```
boost::bellman_visitor::bellman_visitor()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1659824"></a>

## boost::bellman_visitor::bellman_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 56 · function

```
boost::bellman_visitor::bellman_visitor(Visitors vis)
```

AST · строки 56–56

```
56 Инициализирует — : m_vis(vis)
56 Пустое тело функции.
```

<a id="sym-1659825"></a>

## boost::bellman_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 58 · function

```
void boost::bellman_visitor::examine_edge(Edge u,Graph & g)
```

AST · строки 58–61

```
60 Вызывает invoke_visitors(m_vis, u, g, on_examine_edge())
```

<a id="sym-1659826"></a>

## boost::bellman_visitor::edge_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 62 · function

```
void boost::bellman_visitor::edge_relaxed(Edge u,Graph & g)
```

AST · строки 62–65

```
64 Вызывает invoke_visitors(m_vis, u, g, on_edge_relaxed())
```

<a id="sym-1659827"></a>

## boost::bellman_visitor::edge_not_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 66 · function

```
void boost::bellman_visitor::edge_not_relaxed(Edge u,Graph & g)
```

AST · строки 66–69

```
68 Вызывает invoke_visitors(m_vis, u, g, on_edge_not_relaxed())
```

<a id="sym-1659828"></a>

## boost::bellman_visitor::edge_minimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 70 · function

```
void boost::bellman_visitor::edge_minimized(Edge u,Graph & g)
```

AST · строки 70–73

```
72 Вызывает invoke_visitors(m_vis, u, g, on_edge_minimized())
```

<a id="sym-1659829"></a>

## boost::bellman_visitor::edge_not_minimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 75 · function

```
void boost::bellman_visitor::edge_not_minimized(Edge u,Graph & g)
```

AST · строки 75–78

```
77 Вызывает invoke_visitors(m_vis, u, g, on_edge_not_minimized())
```

<a id="sym-1659830"></a>

## boost::make_bellman_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 84 · function

```
bellman_visitor<Visitors> boost::make_bellman_visitor(Visitors vis)
```

AST · строки 84–87

```
86 Возвращает bellman_visitor< Visitors >(vis)
```

<a id="sym-1659831"></a>

## boost::bellman_ford_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 93 · function

```
bool boost::bellman_ford_shortest_paths(EdgeListGraph & g,Size N,WeightMap weight,PredecessorMap pred,DistanceMap distance,BinaryFunction combine,BinaryPredicate compare,BellmanFordVisitor v)
```

AST · строки 93–135

```
97 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< EdgeListGraph >))
98 Операция — typedef graph_traits< EdgeListGraph > GTraits;
99 Операция — typedef typename GTraits::edge_descriptor Edge;
100 Операция — typedef typename GTraits::vertex_descriptor Vertex;
101 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< DistanceMap, Vertex >))
102 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< WeightMap, Edge >))
104 Объявляет — typename GTraits::edge_iterator i, end;
106 Цикл — for (Size k = 0; k < N; ++k)
108   Объявляет — bool at_least_one_edge_relaxed = false;
109   Цикл — for (boost::tie(i, end) = edges(g); i != end; ++i)
111     Вызывает v.examine_edge(*i, g)
112     Если (relax(*i, g, weight, pred, distance, combine, compare))
114       Записывает в at_least_one_edge_relaxed значение true
115       Вызывает v.edge_relaxed(*i, g)
117     Иначе
118       Вызывает v.edge_not_relaxed(*i, g)
120   Если (!at_least_one_edge_relaxed)
121     Выходит из ближайшего цикла или switch — break;
124 Цикл — for (boost::tie(i, end) = edges(g); i != end; ++i)
125   Если (compare(combine(get(distance, source(*i, g)), get(weight, *i)), get(distance, target(*i, g))))
128     Вызывает v.edge_not_minimized(*i, g)
129     Возвращает false
131   Иначе
132     Вызывает v.edge_minimized(*i, g)
134 Возвращает true
```

<a id="sym-1659832"></a>

## boost::detail::bellman_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 143 · function

```
bool boost::detail::bellman_dispatch2(VertexAndEdgeListGraph & g,typename graph_traits<VertexAndEdgeListGraph>::vertex_descriptor s,Size N,WeightMap weight,PredecessorMap pred,DistanceMap distance,const bgl_named_params<P,T,R> & params)
```

AST · строки 143–165

```
148 Операция — typedef typename property_traits< DistanceMap >::value_type D;
149 Объявляет — bellman_visitor<> null_vis;
150 Операция — typedef typename property_traits< WeightMap >::value_type weight_type;
151 Объявляет — typename graph_traits< VertexAndEdgeListGraph >::vertex_iterator v, v_end;
153 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
155   Вызывает put(distance, *v, (std::numeric_limits< weight_type >::max)())
156   Вызывает put(pred, *v, *v)
158 Вызывает put(distance, s, weight_type(0))
159 Возвращает bellman_ford_shortest_paths(g, N, weight, pred, distance, choose_param( get_param(params, distance_combine_t()), closed_plus< D >()), choose_param( get_param(params, distance_compare_t()), std::less< D >()), choose_param(get_param(params, graph_visitor), null_vis))
```

<a id="sym-1659833"></a>

## boost::detail::bellman_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 170 · function

```
bool boost::detail::bellman_dispatch2(VertexAndEdgeListGraph & g,param_not_found,Size N,WeightMap weight,PredecessorMap pred,DistanceMap distance,const bgl_named_params<P,T,R> & params)
```

AST · строки 170–182

```
174 Операция — typedef typename property_traits< DistanceMap >::value_type D;
175 Объявляет — bellman_visitor<> null_vis;
176 Возвращает bellman_ford_shortest_paths(g, N, weight, pred, distance, choose_param( get_param(params, distance_combine_t()), closed_plus< D >()), choose_param( get_param(params, distance_compare_t()), std::less< D >()), choose_param(get_param(params, graph_visitor), null_vis))
```

<a id="sym-1659834"></a>

## boost::detail::bellman_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 186 · function

```
bool boost::detail::bellman_dispatch(EdgeListGraph & g,Size N,WeightMap weight,DistanceMap distance,const bgl_named_params<P,T,R> & params)
```

AST · строки 186–194

```
189 Объявляет — dummy_property_map dummy_pred;
190 Возвращает detail::bellman_dispatch2(g, get_param(params, root_vertex_t()), N, weight, choose_param(get_param(params, vertex_predecessor), dummy_pred), distance, params)
```

<a id="sym-1659835"></a>

## boost::bellman_ford_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 198 · function

```
bool boost::bellman_ford_shortest_paths(EdgeListGraph & g,Size N,const bgl_named_params<P,T,R> & params)
```

AST · строки 198–205

```
201 Возвращает detail::bellman_dispatch(g, N, choose_const_pmap(get_param(params, edge_weight), g, edge_weight), choose_pmap(get_param(params, vertex_distance), g, vertex_distance), params)
```

<a id="sym-1659836"></a>

## boost::bellman_ford_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 208 · function

```
bool boost::bellman_ford_shortest_paths(EdgeListGraph & g,Size N)
```

AST · строки 208–212

```
210 Объявляет — bgl_named_params< int, int > params(0);
211 Возвращает bellman_ford_shortest_paths(g, N, params)
```

<a id="sym-1659837"></a>

## boost::bellman_ford_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bellman_ford_shortest_paths.hpp, строка 215 · function

```
bool boost::bellman_ford_shortest_paths(VertexAndEdgeListGraph & g,const bgl_named_params<P,T,R> & params)
```

AST · строки 215–223

```
218 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< VertexAndEdgeListGraph >))
219 Возвращает detail::bellman_dispatch(g, num_vertices(g), choose_const_pmap(get_param(params, edge_weight), g, edge_weight), choose_pmap(get_param(params, vertex_distance), g, vertex_distance), params)
```

<a id="sym-1659838"></a>

## boost::detail::graph::brandes_dijkstra_visitor::brandes_dijkstra_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 51 · function

```
boost::detail::graph::brandes_dijkstra_visitor::brandes_dijkstra_visitor(std::stack<vertex_descriptor> & ordered_vertices,WeightMap weight,IncomingMap incoming,DistanceMap distance,PathCountMap path_count)
```

AST · строки 51–61

```
55 Инициализирует — : ordered_vertices(ordered_vertices) , weight(weight) , incoming(incoming) , distance(distance) , path_count(path_count)
60 Пустое тело функции.
```

<a id="sym-1659839"></a>

## boost::detail::graph::brandes_dijkstra_visitor::edge_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 68 · function

```
void boost::detail::graph::brandes_dijkstra_visitor::edge_relaxed(edge_descriptor e,const Graph & g)
```

AST · строки 68–74

```
70 Объявляет — vertex_descriptor v = source(e, g), w = target(e, g);
71 Вызывает incoming[w].clear()
72 Вызывает incoming[w].push_back(e)
73 Вызывает put(path_count, w, get(path_count, v))
```

<a id="sym-1659840"></a>

## boost::detail::graph::brandes_dijkstra_visitor::edge_not_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 82 · function

```
void boost::detail::graph::brandes_dijkstra_visitor::edge_not_relaxed(edge_descriptor e,const Graph & g)
```

AST · строки 82–98

```
84 Операция — typedef typename property_traits< WeightMap >::value_type weight_type;
86 Операция — typedef typename property_traits< DistanceMap >::value_type distance_type;
88 Объявляет — vertex_descriptor v = source(e, g), w = target(e, g);
89 Объявляет — distance_type d_v = get(distance, v), d_w = get(distance, w);
90 Объявляет — weight_type w_e = get(weight, e);
92 Объявляет — closed_plus< distance_type > combine;
93 Если (d_w == combine(d_v, w_e))
95   Вызывает put(path_count, w, get(path_count, w) + get(path_count, v))
96   Вызывает incoming[w].push_back(e)
```

<a id="sym-1659841"></a>

## boost::detail::graph::brandes_dijkstra_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 101 · function

```
void boost::detail::graph::brandes_dijkstra_visitor::examine_vertex(vertex_descriptor w,const Graph &)
```

Передаёт управление ordered_vertices.push с аргументами w. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает ordered_vertices.push(w)
```

<a id="sym-1659842"></a>

## boost::detail::graph::brandes_dijkstra_shortest_paths::brandes_dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 121 · function

```
boost::detail::graph::brandes_dijkstra_shortest_paths::brandes_dijkstra_shortest_paths(WeightMap weight_map)
```

AST · строки 121–124

```
122 Инициализирует — : weight_map(weight_map)
123 Пустое тело функции.
```

<a id="sym-1659843"></a>

## boost::detail::graph::brandes_dijkstra_shortest_paths::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 129 · function

```
void boost::detail::graph::brandes_dijkstra_shortest_paths::operator ()(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,std::stack<typename graph_traits<Graph>::vertex_descriptor> & ov,IncomingMap incoming,DistanceMap distance,PathCountMap path_count,VertexIndexMap vertex_index)
```

AST · строки 129–147

```
136 Операция — typedef brandes_dijkstra_visitor< Graph, WeightMap, IncomingMap, DistanceMap, PathCountMap > visitor_type;
139 Объявляет — visitor_type visitor( ov, weight_map, incoming, distance, path_count);
142 Вызывает dijkstra_shortest_paths(g, s, boost::weight_map(weight_map) .vertex_index_map(vertex_index) .distance_map(distance) .visitor(visitor))
```

<a id="sym-1659844"></a>

## boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::visitor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 173 · function

```
boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::visitor_type(IncomingMap incoming,DistanceMap distance,PathCountMap path_count,std::stack<vertex_descriptor> & ordered_vertices)
```

AST · строки 173–181

```
176 Инициализирует — : incoming(incoming) , distance(distance) , path_count(path_count) , ordered_vertices(ordered_vertices)
180 Пустое тело функции.
```

<a id="sym-1659845"></a>

## boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 184 · function

```
void boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::examine_vertex(vertex_descriptor v,Graph &)
```

Передаёт управление ordered_vertices.push с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает ordered_vertices.push(v)
```

<a id="sym-1659846"></a>

## boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 194 · function

```
void boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::tree_edge(edge_descriptor e,Graph & g)
```

AST · строки 194–202

```
196 Объявляет — vertex_descriptor v = source(e, g);
197 Объявляет — vertex_descriptor w = target(e, g);
198 Вызывает put(distance, w, get(distance, v) + 1)
200 Вызывает put(path_count, w, get(path_count, v))
201 Вызывает incoming[w].push_back(e)
```

<a id="sym-1659847"></a>

## boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 210 · function

```
void boost::detail::graph::brandes_unweighted_shortest_paths::visitor_type::non_tree_edge(edge_descriptor e,Graph & g)
```

AST · строки 210–220

```
212 Объявляет — vertex_descriptor v = source(e, g);
213 Объявляет — vertex_descriptor w = target(e, g);
214 Если (get(distance, w) == get(distance, v) + 1)
216   Вызывает put(path_count, w, get(path_count, w) + get(path_count, v))
218   Вызывает incoming[w].push_back(e)
```

<a id="sym-1659848"></a>

## boost::detail::graph::brandes_unweighted_shortest_paths::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 232 · function

```
void boost::detail::graph::brandes_unweighted_shortest_paths::operator ()(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,std::stack<typename graph_traits<Graph>::vertex_descriptor> & ov,IncomingMap incoming,DistanceMap distance,PathCountMap path_count,VertexIndexMap vertex_index)
```

AST · строки 232–250

```
239 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
242 Объявляет — visitor_type< Graph, IncomingMap, DistanceMap, PathCountMap > visitor(incoming, distance, path_count, ov);
245 Объявляет — std::vector< default_color_type > colors(num_vertices(g), color_traits< default_color_type >::white());
247 Объявляет — boost::queue< vertex_descriptor > Q;
248 Вызывает breadth_first_visit(g, s, Q, visitor, make_iterator_property_map(colors.begin(), vertex_index))
```

<a id="sym-1659849"></a>

## boost::detail::graph::init_centrality_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 256 · function

```
void boost::detail::graph::init_centrality_map(std::pair<Iter,Iter>,dummy_property_map)
```

AST · строки 256–259

```
258 Пустое тело функции.
```

<a id="sym-1659850"></a>

## boost::detail::graph::init_centrality_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 264 · function

```
void boost::detail::graph::init_centrality_map(std::pair<Iter,Iter> keys,Centrality centrality_map)
```

AST · строки 264–274

```
267 Операция — typedef typename property_traits< Centrality >::value_type centrality_type;
269 Цикл с условием — while (keys.first != keys.second)
271   Вызывает put(centrality_map, *keys.first, centrality_type(0))
272   Операция — ++keys.first
```

<a id="sym-1659851"></a>

## boost::detail::graph::update_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 279 · function

```
void boost::detail::graph::update_centrality(dummy_property_map,const Key &,const T &)
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-1659852"></a>

## boost::detail::graph::update_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 285 · function

```
void boost::detail::graph::update_centrality(CentralityMap centrality_map,Key k,const T & x)
```

AST · строки 285–289

```
288 Вызывает put(centrality_map, k, get(centrality_map, k) + x)
```

<a id="sym-1659853"></a>

## boost::detail::graph::divide_centrality_by_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 292 · function

```
void boost::detail::graph::divide_centrality_by_two(std::pair<Iter,Iter>,dummy_property_map)
```

AST · строки 292–295

```
294 Пустое тело функции.
```

<a id="sym-1659854"></a>

## boost::detail::graph::divide_centrality_by_two

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 298 · function

```
void boost::detail::graph::divide_centrality_by_two(std::pair<Iter,Iter> keys,CentralityMap centrality_map)
```

AST · строки 298–308

```
301 Объявляет — typename property_traits< CentralityMap >::value_type two(2);
302 Цикл с условием — while (keys.first != keys.second)
304   Вызывает put(centrality_map, *keys.first, get(centrality_map, *keys.first) / two)
306   Операция — ++keys.first
```

<a id="sym-1659855"></a>

## boost::detail::graph::brandes_betweenness_centrality_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 314 · function

```
void boost::detail::graph::brandes_betweenness_centrality_impl(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,ShortestPaths shortest_paths)
```

AST · строки 314–392

```
323 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
325 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
329 Вызывает init_centrality_map(vertices(g), centrality)
330 Вызывает init_centrality_map(edges(g), edge_centrality_map)
332 Объявляет — std::stack< vertex_descriptor > ordered_vertices;
333 Объявляет — vertex_iterator s, s_end;
334 Цикл — for (boost::tie(s, s_end) = vertices(g); s != s_end; ++s)
337   Объявляет — vertex_iterator w, w_end;
338   Цикл — for (boost::tie(w, w_end) = vertices(g); w != w_end; ++w)
340     Вызывает incoming[*w].clear()
341     Вызывает put(path_count, *w, 0)
342     Вызывает put(dependency, *w, 0)
344   Вызывает put(path_count, *s, 1)
349   Вызывает shortest_paths(g, *s, ordered_vertices, incoming, distance, path_count, vertex_index)
352   Цикл с условием — while (!ordered_vertices.empty())
354     Объявляет — vertex_descriptor w = ordered_vertices.top();
355     Вызывает ordered_vertices.pop()
357     Операция — typedef typename property_traits< IncomingMap >::value_type incoming_type;
359     Операция — typedef typename incoming_type::iterator incoming_iterator;
360     Операция — typedef typename property_traits< DependencyMap >::value_type dependency_type;
364     Цикл — for (incoming_iterator vw = incoming[w].begin(); vw != incoming[w].end(); ++vw)
367       Объявляет — vertex_descriptor v = source(*vw, g);
368       Объявляет — dependency_type factor = dependency_type(get(path_count, v)) / dependency_type(get(path_count, w));
371       Обновляет factor операцией *= с (dependency_type(1) + get(dependency, w))
372       Вызывает put(dependency, v, get(dependency, v) + factor)
373       Вызывает update_centrality(edge_centrality_map, *vw, factor)
376     Если (w != *s)
378       Вызывает update_centrality(centrality, w, get(dependency, w))
383 Операция — typedef typename graph_traits< Graph >::directed_category directed_category;
385 Объявляет — const bool is_undirected = is_convertible< directed_category*, undirected_tag* >::value;
387 Если (is_undirected)
389   Вызывает divide_centrality_by_two(vertices(g), centrality)
390   Вызывает divide_centrality_by_two(edges(g), edge_centrality_map)
```

<a id="sym-1659856"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 400 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 400–415

```
410 Объявляет — detail::graph::brandes_unweighted_shortest_paths shortest_paths;
412 Вызывает detail::graph::brandes_betweenness_centrality_impl(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths)
```

<a id="sym-1659857"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 420 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,WeightMap weight_map BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 420–437

```
431 Объявляет — detail::graph::brandes_dijkstra_shortest_paths< WeightMap > shortest_paths( weight_map);
434 Вызывает detail::graph::brandes_betweenness_centrality_impl(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths)
```

<a id="sym-1659858"></a>

## boost::detail::graph::brandes_betweenness_centrality_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 446 · function

```
void boost::detail::graph::brandes_betweenness_centrality_dispatch2(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,WeightMap weight_map,VertexIndexMap vertex_index)
```

AST · строки 446–474

```
450 Операция — typedef typename graph_traits< Graph >::degree_size_type degree_size_type;
452 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
454 Операция — typedef typename mpl::if_c< (is_same< CentralityMap, dummy_property_map >::value), EdgeCentralityMap, CentralityMap >::type a_centrality_map;
457 Операция — typedef typename property_traits< a_centrality_map >::value_type centrality_type;
460 Объявляет — typename graph_traits< Graph >::vertices_size_type V = num_vertices(g);
463 Объявляет — std::vector< std::vector< edge_descriptor > > incoming(V);
464 Объявляет — std::vector< centrality_type > distance(V);
465 Объявляет — std::vector< centrality_type > dependency(V);
466 Объявляет — std::vector< degree_size_type > path_count(V);
468 Вызывает brandes_betweenness_centrality(g, centrality, edge_centrality_map, make_iterator_property_map(incoming.begin(), vertex_index), make_iterator_property_map(distance.begin(), vertex_index), make_iterator_property_map(dependency.begin(), vertex_index), make_iterator_property_map(path_count.begin(), vertex_index), vertex_index, weight_map)
```

<a id="sym-1659859"></a>

## boost::detail::graph::brandes_betweenness_centrality_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 478 · function

```
void boost::detail::graph::brandes_betweenness_centrality_dispatch2(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index)
```

AST · строки 478–506

```
482 Операция — typedef typename graph_traits< Graph >::degree_size_type degree_size_type;
484 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
486 Операция — typedef typename mpl::if_c< (is_same< CentralityMap, dummy_property_map >::value), EdgeCentralityMap, CentralityMap >::type a_centrality_map;
489 Операция — typedef typename property_traits< a_centrality_map >::value_type centrality_type;
492 Объявляет — typename graph_traits< Graph >::vertices_size_type V = num_vertices(g);
495 Объявляет — std::vector< std::vector< edge_descriptor > > incoming(V);
496 Объявляет — std::vector< centrality_type > distance(V);
497 Объявляет — std::vector< centrality_type > dependency(V);
498 Объявляет — std::vector< degree_size_type > path_count(V);
500 Вызывает brandes_betweenness_centrality(g, centrality, edge_centrality_map, make_iterator_property_map(incoming.begin(), vertex_index), make_iterator_property_map(distance.begin(), vertex_index), make_iterator_property_map(dependency.begin(), vertex_index), make_iterator_property_map(path_count.begin(), vertex_index), vertex_index)
```

<a id="sym-1659860"></a>

## boost::detail::graph::brandes_betweenness_centrality_dispatch1::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 513 · function

```
void boost::detail::graph::brandes_betweenness_centrality_dispatch1::run(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,WeightMap weight_map)
```

Передаёт управление brandes_betweenness_centrality_dispatch2 с аргументами g, centrality, edge_centrality_map, weight_map, vertex_index. Сам вызов записан как отдельная инструкция.

AST · строки 513–519

```
517 Вызывает brandes_betweenness_centrality_dispatch2(g, centrality, edge_centrality_map, weight_map, vertex_index)
```

<a id="sym-1659861"></a>

## boost::detail::graph::brandes_betweenness_centrality_dispatch1::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 527 · function

```
void boost::detail::graph::brandes_betweenness_centrality_dispatch1::run(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,param_not_found)
```

Передаёт управление brandes_betweenness_centrality_dispatch2 с аргументами  g, centrality, edge_centrality_map, vertex_index. Сам вызов записан как отдельная инструкция.

AST · строки 527–533

```
531 Вызывает brandes_betweenness_centrality_dispatch2( g, centrality, edge_centrality_map, vertex_index)
```

<a id="sym-1659862"></a>

## boost::detail::graph::is_bgl_named_params::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 538 · prototype

```
boost::detail::graph::is_bgl_named_params::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1659863"></a>

## boost::detail::graph::is_bgl_named_params::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 544 · prototype

```
boost::detail::graph::is_bgl_named_params::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1659864"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 551 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,const bgl_named_params<Param,Tag,Rest> & params BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 551–564

```
555 Операция — typedef bgl_named_params< Param, Tag, Rest > named_params;
557 Операция — typedef typename get_param_type< edge_weight_t, named_params >::type ew;
558 Вызывает detail::graph::brandes_betweenness_centrality_dispatch1< ew >::run(g, choose_param( get_param(params, vertex_centrality), dummy_property_map()), choose_param(get_param(params, edge_centrality), dummy_property_map()), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), get_param(params, edge_weight))
```

<a id="sym-1659865"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 571 · function

```
disable_if<detail::graph::is_bgl_named_params<CentralityMap>,void>::type boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 571–577

```
575 Вызывает detail::graph::brandes_betweenness_centrality_dispatch2( g, centrality, dummy_property_map(), get(vertex_index, g))
```

<a id="sym-1659866"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 580 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 580–586

```
584 Вызывает detail::graph::brandes_betweenness_centrality_dispatch2( g, centrality, edge_centrality_map, get(vertex_index, g))
```

<a id="sym-1659867"></a>

## boost::relative_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 595 · function

```
void boost::relative_betweenness_centrality(const Graph & g,CentralityMap centrality)
```

AST · строки 595–609

```
597 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
598 Операция — typedef typename property_traits< CentralityMap >::value_type centrality_type;
601 Объявляет — typename graph_traits< Graph >::vertices_size_type n = num_vertices(g);
602 Объявляет — centrality_type factor = centrality_type(2) / centrality_type(n * n - 3 * n + 2);
604 Объявляет — vertex_iterator v, v_end;
605 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
607   Вызывает put(centrality, *v, factor * get(centrality, *v))
```

<a id="sym-1659868"></a>

## boost::central_point_dominance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/betweenness_centrality.hpp, строка 613 · function

```
property_traits<CentralityMap>::value_type boost::central_point_dominance(const Graph & g,CentralityMap centrality BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 613–641

```
618 Объявляет — using std::max;
620 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
621 Операция — typedef typename property_traits< CentralityMap >::value_type centrality_type;
624 Объявляет — typename graph_traits< Graph >::vertices_size_type n = num_vertices(g);
627 Объявляет — centrality_type max_centrality(0);
628 Объявляет — vertex_iterator v, v_end;
629 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
631   Записывает в max_centrality значение (max)(max_centrality, get(centrality, *v))
635 Объявляет — centrality_type sum(0);
636 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
638   Обновляет sum операцией += с (max_centrality - get(centrality, *v))
640 Возвращает sum / (n - 1)
```

<a id="sym-1659869"></a>

## boost::detail::biconnected_components_visitor::biconnected_components_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 36 · function

```
boost::detail::biconnected_components_visitor::biconnected_components_visitor(ComponentMap comp,std::size_t & c,std::size_t & children_of_root,DiscoverTimeMap dtm,std::size_t & dfs_time,LowPointMap lowpt,PredecessorMap pred,OutputIterator out,Stack & S,ArticulationVector & is_articulation_point,IndexMap index_map,DFSVisitor vis)
```

AST · строки 36–55

```
42 Инициализирует — : comp(comp) , c(c) , children_of_root(children_of_root) , dtm(dtm) , dfs_time(dfs_time) , lowpt(lowpt) , pred(pred) , out(out) , S(S) , is_articulation_point(is_articulation_point) , index_map(index_map) , vis(vis)
54 Пустое тело функции.
```

<a id="sym-1659870"></a>

## boost::detail::biconnected_components_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 58 · function

```
void boost::detail::biconnected_components_visitor::initialize_vertex(const Vertex & u,Graph & g)
```

AST · строки 58–62

```
60 Вызывает put(pred, u, u)
61 Вызывает vis.initialize_vertex(u, g)
```

<a id="sym-1659871"></a>

## boost::detail::biconnected_components_visitor::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 65 · function

```
void boost::detail::biconnected_components_visitor::start_vertex(const Vertex & u,Graph & g)
```

AST · строки 65–69

```
67 Записывает в children_of_root значение 0
68 Вызывает vis.start_vertex(u, g)
```

<a id="sym-1659872"></a>

## boost::detail::biconnected_components_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 72 · function

```
void boost::detail::biconnected_components_visitor::discover_vertex(const Vertex & u,Graph & g)
```

AST · строки 72–77

```
74 Вызывает put(dtm, u, ++dfs_time)
75 Вызывает put(lowpt, u, get(dtm, u))
76 Вызывает vis.discover_vertex(u, g)
```

<a id="sym-1659873"></a>

## boost::detail::biconnected_components_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 80 · function

```
void boost::detail::biconnected_components_visitor::examine_edge(const Edge & e,Graph & g)
```

Передаёт управление vis.examine_edge с аргументами e, g. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает vis.examine_edge(e, g)
```

<a id="sym-1659874"></a>

## boost::detail::biconnected_components_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 86 · function

```
void boost::detail::biconnected_components_visitor::tree_edge(const Edge & e,Graph & g)
```

AST · строки 86–100

```
88 Объявляет — typename boost::graph_traits< Graph >::vertex_descriptor src = source(e, g);
90 Объявляет — typename boost::graph_traits< Graph >::vertex_descriptor tgt = target(e, g);
93 Вызывает S.push(e)
94 Вызывает put(pred, tgt, src)
95 Если (get(pred, src) == src)
97   Операция — ++children_of_root
99 Вызывает vis.tree_edge(e, g)
```

<a id="sym-1659875"></a>

## boost::detail::biconnected_components_visitor::back_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 103 · function

```
void boost::detail::biconnected_components_visitor::back_edge(const Edge & e,Graph & g)
```

AST с фрагментами · строки 103–119

```
105 Вызывает BOOST_USING_STD_MIN()
107 Объявляет — typename boost::graph_traits< Graph >::vertex_descriptor src = source(e, g);
109 Объявляет — typename boost::graph_traits< Graph >::vertex_descriptor tgt = target(e, g);
111 Если (tgt != get(pred, src))
113   Вызывает S.push(e)
114   Фрагмент с неоднозначным синтаксисом — put(lowpt, src, min BOOST_PREVENT_MACRO_SUBSTITUTION( get(lowpt, src), get(dtm, tgt)))
116   Операция — ;
118 Вызывает vis.back_edge(e, g)
```

<a id="sym-1659876"></a>

## boost::detail::biconnected_components_visitor::forward_or_cross_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 122 · function

```
void boost::detail::biconnected_components_visitor::forward_or_cross_edge(const Edge & e,Graph & g)
```

Передаёт управление vis.forward_or_cross_edge с аргументами e, g. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает vis.forward_or_cross_edge(e, g)
```

<a id="sym-1659877"></a>

## boost::detail::biconnected_components_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 128 · function

```
void boost::detail::biconnected_components_visitor::finish_vertex(const Vertex & u,Graph & g)
```

AST с фрагментами · строки 128–162

```
130 Вызывает BOOST_USING_STD_MIN()
131 Объявляет — Vertex parent = get(pred, u);
132 Если (parent == u)
134   Записывает в is_articulation_point[get(index_map, u)] значение (children_of_root > 1)
137 Иначе
139   Фрагмент с неоднозначным синтаксисом — put(lowpt, parent, min BOOST_PREVENT_MACRO_SUBSTITUTION( get(lowpt, parent), get(lowpt, u)))
141   Операция — ;
142   Если (get(lowpt, u) >= get(dtm, parent))
144     Записывает в is_articulation_point[get(index_map, parent)] значение true
145     Цикл с условием — while (get(dtm, source(S.top(), g)) >= get(dtm, u))
147       Вызывает put(comp, S.top(), c)
148       Вызывает S.pop()
150     Вызывает BOOST_ASSERT(source(S.top(), g) == parent)
151     Вызывает BOOST_ASSERT(target(S.top(), g) == u)
152     Вызывает put(comp, S.top(), c)
153     Вызывает S.pop()
154     Операция — ++c
157 Если (is_articulation_point[get(index_map, u)])
159   Записывает в *out++ значение u
161 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1659878"></a>

## boost::detail::biconnected_components_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 181 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::biconnected_components_impl(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,DiscoverTimeMap dtm,LowPointMap lowpt,PredecessorMap pred,DFSVisitor dfs_vis)
```

AST · строки 181–215

```
186 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
187 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
188 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
189 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
190 Вызывает BOOST_CONCEPT_ASSERT( (WritablePropertyMapConcept< ComponentMap, edge_t >))
192 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< DiscoverTimeMap, vertex_t >))
194 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< LowPointMap, vertex_t >))
196 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< PredecessorMap, vertex_t >))
199 Объявляет — std::size_t num_components = 0;
200 Объявляет — std::size_t children_of_root;
201 Объявляет — std::size_t dfs_time = 0;
202 Объявляет — std::stack< edge_t > S;
203 Объявляет — std::vector< char > is_articulation_point(num_vertices(g));
205 Объявляет — biconnected_components_visitor< ComponentMap, DiscoverTimeMap, LowPointMap, PredecessorMap, OutputIterator, std::stack< edge_t >, std::vector< char >, VertexIndexMap, DFSVisitor > vis(comp, num_components, children_of_root, dtm, dfs_time, lowpt, pred, out, S, is_articulation_point, index_map, dfs_vis);
211 Вызывает depth_first_search(g, visitor(vis).vertex_index_map(index_map))
213 Возвращает std::pair< std::size_t, OutputIterator >( num_components, vis.out)
```

<a id="sym-1659879"></a>

## boost::detail::bicomp_dispatch3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 223 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::bicomp_dispatch3::apply(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,DiscoverTimeMap dtm,LowPointMap lowpt,const bgl_named_params<P,T,R> & params,PredecessorMap pred)
```

AST · строки 223–232

```
228 Возвращает biconnected_components_impl(g, comp, out, index_map, dtm, lowpt, pred, choose_param(get_param(params, graph_visitor), make_dfs_visitor(null_visitor())))
```

<a id="sym-1659880"></a>

## boost::detail::bicomp_dispatch3::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 241 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::bicomp_dispatch3::apply(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,DiscoverTimeMap dtm,LowPointMap lowpt,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 241–255

```
246 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
247 Объявляет — std::vector< vertex_t > pred(num_vertices(g));
248 Объявляет — vertex_t vert = graph_traits< Graph >::null_vertex();
250 Возвращает biconnected_components_impl(g, comp, out, index_map, dtm, lowpt, make_iterator_property_map(pred.begin(), index_map, vert), choose_param(get_param(params, graph_visitor), make_dfs_visitor(null_visitor())))
```

<a id="sym-1659881"></a>

## boost::detail::bicomp_dispatch2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 263 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::bicomp_dispatch2::apply(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,DiscoverTimeMap dtm,const bgl_named_params<P,T,R> & params,LowPointMap lowpt)
```

AST · строки 263–274

```
268 Операция — typedef typename get_param_type< vertex_predecessor_t, bgl_named_params< P, T, R > >::type dispatch_type;
271 Возвращает bicomp_dispatch3< dispatch_type >::apply(g, comp, out, index_map, dtm, lowpt, params, get_param(params, vertex_predecessor))
```

<a id="sym-1659882"></a>

## boost::detail::bicomp_dispatch2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 282 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::bicomp_dispatch2::apply(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,DiscoverTimeMap dtm,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 282–299

```
287 Операция — typedef typename graph_traits< Graph >::vertices_size_type vertices_size_type;
289 Объявляет — std::vector< vertices_size_type > lowpt(num_vertices(g));
290 Объявляет — vertices_size_type vst(0);
292 Операция — typedef typename get_param_type< vertex_predecessor_t, bgl_named_params< P, T, R > >::type dispatch_type;
295 Возвращает bicomp_dispatch3< dispatch_type >::apply(g, comp, out, index_map, dtm, make_iterator_property_map(lowpt.begin(), index_map, vst), params, get_param(params, vertex_predecessor))
```

<a id="sym-1659883"></a>

## boost::detail::bicomp_dispatch1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 307 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::bicomp_dispatch1::apply(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,const bgl_named_params<P,T,R> & params,DiscoverTimeMap dtm)
```

AST · строки 307–316

```
311 Операция — typedef typename get_param_type< vertex_lowpoint_t, bgl_named_params< P, T, R > >::type dispatch_type;
314 Возвращает bicomp_dispatch2< dispatch_type >::apply(g, comp, out, index_map, dtm, params, get_param(params, vertex_lowpoint))
```

<a id="sym-1659884"></a>

## boost::detail::bicomp_dispatch1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 324 · function

```
std::pair<std::size_t,OutputIterator> boost::detail::bicomp_dispatch1::apply(const Graph & g,ComponentMap comp,OutputIterator out,VertexIndexMap index_map,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 324–341

```
328 Операция — typedef typename graph_traits< Graph >::vertices_size_type vertices_size_type;
330 Объявляет — std::vector< vertices_size_type > discover_time(num_vertices(g));
331 Объявляет — vertices_size_type vst(0);
333 Операция — typedef typename get_param_type< vertex_lowpoint_t, bgl_named_params< P, T, R > >::type dispatch_type;
336 Возвращает bicomp_dispatch2< dispatch_type >::apply(g, comp, out, index_map, make_iterator_property_map( discover_time.begin(), index_map, vst), params, get_param(params, vertex_lowpoint))
```

<a id="sym-1659885"></a>

## boost::biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 348 · function

```
std::pair<std::size_t,OutputIterator> boost::biconnected_components(const Graph & g,ComponentMap comp,OutputIterator out,DiscoverTimeMap dtm,LowPointMap lowpt)
```

AST · строки 348–357

```
352 Операция — typedef param_not_found dispatch_type;
354 Возвращает detail::bicomp_dispatch3< dispatch_type >::apply(g, comp, out, get(vertex_index, g), dtm, lowpt, bgl_named_params< int, buffer_param_t >(0), param_not_found())
```

<a id="sym-1659886"></a>

## boost::biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 361 · function

```
std::pair<std::size_t,OutputIterator> boost::biconnected_components(const Graph & g,ComponentMap comp,OutputIterator out,const bgl_named_params<P,T,R> & params)
```

AST · строки 361–371

```
365 Операция — typedef typename get_param_type< vertex_discover_time_t, bgl_named_params< P, T, R > >::type dispatch_type;
368 Возвращает detail::bicomp_dispatch1< dispatch_type >::apply(g, comp, out, choose_const_pmap(get_param(params, vertex_index), g, vertex_index), params, get_param(params, vertex_discover_time))
```

<a id="sym-1659887"></a>

## boost::biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 374 · function

```
std::pair<std::size_t,OutputIterator> boost::biconnected_components(const Graph & g,ComponentMap comp,OutputIterator out)
```

AST · строки 374–379

```
377 Возвращает biconnected_components( g, comp, out, bgl_named_params< int, buffer_param_t >(0))
```

<a id="sym-1659888"></a>

## boost::graph_detail::dummy_output_iterator::reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 392 · function

```
reference & boost::graph_detail::dummy_output_iterator::reference::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 392–395

```
394 Возвращает *this
```

<a id="sym-1659889"></a>

## boost::graph_detail::dummy_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 398 · function

```
reference boost::graph_detail::dummy_output_iterator::operator *() const
```

Возвращает результат reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–398

```
398 Возвращает reference()
```

<a id="sym-1659890"></a>

## boost::graph_detail::dummy_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 399 · function

```
dummy_output_iterator & boost::graph_detail::dummy_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 399–399

```
399 Возвращает *this
```

<a id="sym-1659891"></a>

## boost::graph_detail::dummy_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 400 · function

```
dummy_output_iterator boost::graph_detail::dummy_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 400–400

```
400 Возвращает *this
```

<a id="sym-1659892"></a>

## boost::biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 406 · function

```
std::size_t boost::biconnected_components(const Graph & g,ComponentMap comp,const bgl_named_params<P,T,R> & params)
```

AST · строки 406–412

```
409 Возвращает biconnected_components( g, comp, graph_detail::dummy_output_iterator(), params) .first
```

<a id="sym-1659893"></a>

## boost::biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 415 · function

```
std::size_t boost::biconnected_components(const Graph & g,ComponentMap comp)
```

AST · строки 415–420

```
417 Возвращает biconnected_components( g, comp, graph_detail::dummy_output_iterator()) .first
```

<a id="sym-1659894"></a>

## boost::articulation_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 424 · function

```
OutputIterator boost::articulation_points(const Graph & g,OutputIterator out,const bgl_named_params<P,T,R> & params)
```

AST · строки 424–428

```
427 Возвращает biconnected_components(g, dummy_property_map(), out, params).second
```

<a id="sym-1659895"></a>

## boost::articulation_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/biconnected_components.hpp, строка 431 · function

```
OutputIterator boost::articulation_points(const Graph & g,OutputIterator out)
```

AST · строки 431–436

```
433 Возвращает biconnected_components(g, dummy_property_map(), out, bgl_named_params< int, buffer_param_t >(0)) .second
```

<a id="sym-1659896"></a>

## boost::detail::bipartite_visitor_error::bipartite_visitor_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 40 · function

```
boost::detail::bipartite_visitor_error::bipartite_visitor_error(Vertex a,Vertex b)
```

AST · строки 40–40

```
40 Инициализирует — : witnesses(a, b)
40 Пустое тело функции.
```

<a id="sym-1659897"></a>

## boost::detail::bipartite_visitor_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 42 · function

```
const char * boost::detail::bipartite_visitor_error::what() const
```

AST · строки 42–42

```
42 Возвращает "Graph is not bipartite."
```

<a id="sym-1659898"></a>

## boost::detail::bipartition_colorize::bipartition_colorize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 53 · function

```
boost::detail::bipartition_colorize::bipartition_colorize(PartitionMap partition_map)
```

AST · строки 53–56

```
54 Инициализирует — : partition_map_(partition_map)
55 Пустое тело функции.
```

<a id="sym-1659899"></a>

## boost::detail::bipartition_colorize::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 59 · function

```
void boost::detail::bipartition_colorize::operator ()(Edge e,const Graph & g)
```

AST · строки 59–73

```
61 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor_t;
63 Операция — typedef color_traits< typename property_traits< PartitionMap >::value_type > color_traits;
67 Объявляет — vertex_descriptor_t source_vertex = source(e, g);
68 Объявляет — vertex_descriptor_t target_vertex = target(e, g);
69 Если (get(partition_map_, source_vertex) == color_traits::white())
70   Вызывает put(partition_map_, target_vertex, color_traits::black())
71 Иначе
72   Вызывает put(partition_map_, target_vertex, color_traits::white())
```

<a id="sym-1659900"></a>

## boost::detail::colorize_bipartition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 88 · function

```
bipartition_colorize<PartitionMap> boost::detail::colorize_bipartition(PartitionMap partition_map)
```

AST · строки 88–92

```
91 Возвращает bipartition_colorize< PartitionMap >(partition_map)
```

<a id="sym-1659901"></a>

## boost::detail::bipartition_check::bipartition_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 102 · function

```
boost::detail::bipartition_check::bipartition_check(PartitionMap partition_map)
```

AST · строки 102–105

```
103 Инициализирует — : partition_map_(partition_map)
104 Пустое тело функции.
```

<a id="sym-1659902"></a>

## boost::detail::bipartition_check::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 108 · function

```
void boost::detail::bipartition_check::operator ()(Edge e,const Graph & g)
```

AST · строки 108–119

```
110 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor_t;
113 Объявляет — vertex_descriptor_t source_vertex = source(e, g);
114 Объявляет — vertex_descriptor_t target_vertex = target(e, g);
115 Если (get(partition_map_, source_vertex) == get(partition_map_, target_vertex))
117   Выбрасывает исключение — throw bipartite_visitor_error< vertex_descriptor_t >( source_vertex, target_vertex);
```

<a id="sym-1659903"></a>

## boost::detail::check_bipartition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 134 · function

```
bipartition_check<PartitionMap> boost::detail::check_bipartition(PartitionMap partition_map)
```

AST · строки 134–138

```
137 Возвращает bipartition_check< PartitionMap >(partition_map)
```

<a id="sym-1659904"></a>

## boost::detail::reverse_mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 153 · function

```
std::pair<BiDirectionalIterator1,BiDirectionalIterator2> boost::detail::reverse_mismatch(std::pair<BiDirectionalIterator1,BiDirectionalIterator1> sequence1,std::pair<BiDirectionalIterator2,BiDirectionalIterator2> sequence2)
```

AST · строки 153–181

```
157 Если (sequence1.first == sequence1.second || sequence2.first == sequence2.second)
159   Возвращает std::make_pair(sequence1.first, sequence2.first)
161 Объявляет — BiDirectionalIterator1 iter1 = sequence1.second;
162 Объявляет — BiDirectionalIterator2 iter2 = sequence2.second;
164 Цикл с условием — while (true)
166   Операция — --iter1
167   Операция — --iter2
168   Если (*iter1 != *iter2)
170     Операция — ++iter1
171     Операция — ++iter2
172     Выходит из ближайшего цикла или switch — break;
174   Если (iter1 == sequence1.first)
175     Выходит из ближайшего цикла или switch — break;
176   Если (iter2 == sequence2.first)
177     Выходит из ближайшего цикла или switch — break;
180 Возвращает std::make_pair(iter1, iter2)
```

<a id="sym-1659905"></a>

## boost::is_bipartite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 199 · function

```
bool boost::is_bipartite(const Graph & graph,const IndexMap index_map,PartitionMap partition_map)
```

AST · строки 199–231

```
203 Операция — typedef typename property_traits< PartitionMap >::value_type partition_color_t;
205 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor_t;
215 Защищённый блок — try
217   Вызывает depth_first_search(graph, vertex_index_map(index_map).visitor(make_dfs_visitor( std::make_pair(detail::colorize_bipartition(partition_map), std::make_pair(detail::check_bipartition(partition_map), put_property(partition_map, color_traits< partition_color_t >::white(), on_start_vertex()))))))
225   Обработчик исключения — catch (const detail::bipartite_visitor_error< vertex_descriptor_t >&)
227     Возвращает false
230 Возвращает true
```

<a id="sym-1659906"></a>

## boost::is_bipartite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 242 · function

```
bool boost::is_bipartite(const Graph & graph,const IndexMap index_map)
```

AST · строки 242–248

```
244 Операция — typedef one_bit_color_map< IndexMap > partition_map_t;
245 Объявляет — partition_map_t partition_map(num_vertices(graph), index_map);
247 Возвращает is_bipartite(graph, index_map, partition_map)
```

<a id="sym-1659907"></a>

## boost::is_bipartite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 259 · function

```
bool boost::is_bipartite(const Graph & graph)
```

AST · строки 259–262

```
261 Возвращает is_bipartite(graph, get(vertex_index, graph))
```

<a id="sym-1659908"></a>

## boost::find_odd_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 281 · function

```
OutputIterator boost::find_odd_cycle(const Graph & graph,const IndexMap index_map,PartitionMap partition_map,OutputIterator result)
```

AST · строки 281–360

```
285 Операция — typedef typename property_traits< PartitionMap >::value_type partition_color_t;
287 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor_t;
289 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
290 Объявляет — vertex_iterator_t vertex_iter, vertex_end;
293 Операция — typedef std::vector< vertex_descriptor_t > predecessors_t;
294 Операция — typedef iterator_property_map< typename predecessors_t::iterator, IndexMap, vertex_descriptor_t, vertex_descriptor_t& > predecessor_map_t;
298 Объявляет — predecessors_t predecessors( num_vertices(graph), graph_traits< Graph >::null_vertex());
300 Объявляет — predecessor_map_t predecessor_map(predecessors.begin(), index_map);
303 Цикл — for (boost::tie(vertex_iter, vertex_end) = vertices(graph); vertex_iter != vertex_end; ++vertex_iter)
306   Вызывает put(predecessor_map, *vertex_iter, *vertex_iter)
310 Защищённый блок — try
312   Вызывает depth_first_search(graph, vertex_index_map(index_map).visitor(make_dfs_visitor( std::make_pair(detail::colorize_bipartition(partition_map), std::make_pair(detail::check_bipartition(partition_map), std::make_pair( put_property(partition_map, color_traits< partition_color_t >::white(), on_start_vertex()), record_predecessors( predecessor_map, on_tree_edge())))))))
323   Обработчик исключения — catch (const detail::bipartite_visitor_error< vertex_descriptor_t >& error)
325     Операция — typedef std::vector< vertex_descriptor_t > path_t;
327     Объявляет — path_t path1, path2;
328     Объявляет — vertex_descriptor_t next, current;
331     Записывает в next значение error.witnesses.first
332     Тело цикла — do
334       Записывает в current значение next
335       Вызывает path1.push_back(current)
336       Записывает в next значение predecessor_map[current]
332     Условие продолжения — (current != next)
340     Записывает в next значение error.witnesses.second
341     Тело цикла — do
343       Записывает в current значение next
344       Вызывает path2.push_back(current)
345       Записывает в next значение predecessor_map[current]
341     Условие продолжения — (current != next)
349     Объявляет — std::pair< typename path_t::iterator, typename path_t::iterator > mismatch = detail::reverse_mismatch( std::make_pair(path1.begin(), path1.end()), std::make_pair(path2.begin(), path2.end()));
355     Записывает в result значение std::copy(path1.begin(), mismatch.first + 1, result)
356     Возвращает std::reverse_copy(path2.begin(), mismatch.second, result)
359 Возвращает result
```

<a id="sym-1659909"></a>

## boost::find_odd_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 375 · function

```
OutputIterator boost::find_odd_cycle(const Graph & graph,const IndexMap index_map,OutputIterator result)
```

AST · строки 375–382

```
378 Операция — typedef one_bit_color_map< IndexMap > partition_map_t;
379 Объявляет — partition_map_t partition_map(num_vertices(graph), index_map);
381 Возвращает find_odd_cycle(graph, index_map, partition_map, result)
```

<a id="sym-1659910"></a>

## boost::find_odd_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bipartite.hpp, строка 397 · function

```
OutputIterator boost::find_odd_cycle(const Graph & graph,OutputIterator result)
```

AST · строки 397–400

```
399 Возвращает find_odd_cycle(graph, get(vertex_index, graph), result)
```

<a id="sym-1659911"></a>

## boost::boyer_myrvold_params::core::dispatched_boyer_myrvold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 45 · function

```
bool boost::boyer_myrvold_params::core::dispatched_boyer_myrvold(ArgumentPack const & args,mpl::true_,mpl::true_)
```

AST · строки 45–69

```
51 Операция — typedef typename remove_const< typename parameter::value_type< ArgumentPack, tag::graph >::type >::type graph_t;
54 Операция — typedef typename property_map< graph_t, vertex_index_t >::const_type vertex_default_index_map_t;
57 Операция — typedef typename parameter::value_type< ArgumentPack, tag::vertex_index_map, vertex_default_index_map_t >::type vertex_index_map_t;
61 Объявляет — graph_t const& g = args[graph];
62 Объявляет — vertex_default_index_map_t v_d_map = get(vertex_index, g);
63 Объявляет — vertex_index_map_t v_i_map = args[vertex_index_map | v_d_map];
64 Объявляет — boyer_myrvold_impl< graph_t, vertex_index_map_t, graph::detail::no_old_handles, graph::detail::no_embedding > planarity_tester(g, v_i_map);
68 Возвращает planarity_tester.is_planar() ? true : false
```

<a id="sym-1659912"></a>

## boost::boyer_myrvold_params::core::dispatched_boyer_myrvold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 72 · function

```
bool boost::boyer_myrvold_params::core::dispatched_boyer_myrvold(ArgumentPack const & args,mpl::true_,mpl::false_)
```

AST · строки 72–110

```
76 Операция — typedef typename remove_const< typename parameter::value_type< ArgumentPack, tag::graph >::type >::type graph_t;
79 Операция — typedef typename property_map< graph_t, vertex_index_t >::const_type vertex_default_index_map_t;
82 Операция — typedef typename parameter::value_type< ArgumentPack, tag::vertex_index_map, vertex_default_index_map_t >::type vertex_index_map_t;
86 Операция — typedef typename property_map< graph_t, edge_index_t >::const_type edge_default_index_map_t;
89 Операция — typedef typename parameter::value_type< ArgumentPack, tag::edge_index_map, edge_default_index_map_t >::type edge_index_map_t;
93 Объявляет — graph_t const& g = args[graph];
94 Объявляет — vertex_default_index_map_t v_d_map = get(vertex_index, g);
95 Объявляет — vertex_index_map_t v_i_map = args[vertex_index_map | v_d_map];
96 Объявляет — edge_default_index_map_t e_d_map = get(edge_index, g);
97 Объявляет — edge_index_map_t e_i_map = args[edge_index_map | e_d_map];
98 Объявляет — boyer_myrvold_impl< graph_t, vertex_index_map_t, graph::detail::store_old_handles, graph::detail::no_embedding > planarity_tester(g, v_i_map);
102 Если (planarity_tester.is_planar())
103   Возвращает true
104 Иначе
106   Вызывает planarity_tester.extract_kuratowski_subgraph( args[kuratowski_subgraph], e_i_map)
108   Возвращает false
```

<a id="sym-1659913"></a>

## boost::boyer_myrvold_params::core::dispatched_boyer_myrvold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 113 · function

```
bool boost::boyer_myrvold_params::core::dispatched_boyer_myrvold(ArgumentPack const & args,mpl::false_,mpl::true_)
```

AST с фрагментами · строки 113–147

```
117 Операция — typedef typename remove_const< typename parameter::value_type< ArgumentPack, tag::graph >::type >::type graph_t;
120 Операция — typedef typename property_map< graph_t, vertex_index_t >::const_type vertex_default_index_map_t;
123 Операция — typedef typename parameter::value_type< ArgumentPack, tag::vertex_index_map, vertex_default_index_map_t >::type vertex_index_map_t;
127 Объявляет — graph_t const& g = args[graph];
128 Объявляет — vertex_default_index_map_t v_d_map = get(vertex_index, g);
129 Объявляет — vertex_index_map_t v_i_map = args[vertex_index_map | v_d_map];
130 Объявляет — boyer_myrvold_impl< graph_t, vertex_index_map_t, graph::detail::no_old_handles, #ifdef BOOST_GRAPH_PREFER_STD_LIB graph::detail::std_list #else graph::detail::recursive_lazy_list #endif > planarity_tester(g, v_i_map);
140 Если (planarity_tester.is_planar())
142   Вызывает planarity_tester.make_edge_permutation(args[embedding])
143   Возвращает true
145 Иначе
146   Возвращает false
```

<a id="sym-1659914"></a>

## boost::boyer_myrvold_params::core::dispatched_boyer_myrvold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 150 · function

```
bool boost::boyer_myrvold_params::core::dispatched_boyer_myrvold(ArgumentPack const & args,mpl::false_,mpl::false_)
```

AST с фрагментами · строки 150–197

```
154 Операция — typedef typename remove_const< typename parameter::value_type< ArgumentPack, tag::graph >::type >::type graph_t;
157 Операция — typedef typename property_map< graph_t, vertex_index_t >::const_type vertex_default_index_map_t;
160 Операция — typedef typename parameter::value_type< ArgumentPack, tag::vertex_index_map, vertex_default_index_map_t >::type vertex_index_map_t;
164 Операция — typedef typename property_map< graph_t, edge_index_t >::const_type edge_default_index_map_t;
167 Операция — typedef typename parameter::value_type< ArgumentPack, tag::edge_index_map, edge_default_index_map_t >::type edge_index_map_t;
171 Объявляет — graph_t const& g = args[graph];
172 Объявляет — vertex_default_index_map_t v_d_map = get(vertex_index, g);
173 Объявляет — vertex_index_map_t v_i_map = args[vertex_index_map | v_d_map];
174 Объявляет — edge_default_index_map_t e_d_map = get(edge_index, g);
175 Объявляет — edge_index_map_t e_i_map = args[edge_index_map | e_d_map];
176 Объявляет — boyer_myrvold_impl< graph_t, vertex_index_map_t, graph::detail::store_old_handles, #ifdef BOOST_BGL_PREFER_STD_LIB graph::detail::std_list #else graph::detail::recursive_lazy_list #endif > planarity_tester(g, v_i_map);
186 Если (planarity_tester.is_planar())
188   Вызывает planarity_tester.make_edge_permutation(args[embedding])
189   Возвращает true
191 Иначе
193   Вызывает planarity_tester.extract_kuratowski_subgraph( args[kuratowski_subgraph], e_i_map)
195   Возвращает false
```

<a id="sym-1659915"></a>

## boost::boyer_myrvold_params::core::boyer_myrvold_planarity_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 200 · function

```
bool boost::boyer_myrvold_params::core::boyer_myrvold_planarity_test(ArgumentPack const & args)
```

AST · строки 200–215

```
203 Операция — typedef typename parameter::binding< ArgumentPack, tag::kuratowski_subgraph, const no_kuratowski_subgraph_isolation& >::type kuratowski_arg_t;
208 Операция — typedef typename parameter::binding< ArgumentPack, tag::embedding, const no_planar_embedding& >::type embedding_arg_t;
211 Возвращает dispatched_boyer_myrvold(args, boost::is_same< embedding_arg_t, const no_planar_embedding& >(), boost::is_same< kuratowski_arg_t, const no_kuratowski_subgraph_isolation& >())
```

<a id="sym-1659916"></a>

## boost::boyer_myrvold_planarity_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 221 · function

```
bool boost::boyer_myrvold_planarity_test(A0 const & arg0)
```

AST · строки 221–225

```
223 Возвращает boyer_myrvold_params::core::boyer_myrvold_planarity_test( boyer_myrvold_params::boyer_myrvold_params_t()(arg0))
```

<a id="sym-1659917"></a>

## boost::boyer_myrvold_planarity_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 229 · function

```
bool boost::boyer_myrvold_planarity_test(A0 const & arg0,A1 const & arg1)
```

AST · строки 229–233

```
231 Возвращает boyer_myrvold_params::core::boyer_myrvold_planarity_test( boyer_myrvold_params::boyer_myrvold_params_t()(arg0, arg1))
```

<a id="sym-1659918"></a>

## boost::boyer_myrvold_planarity_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 236 · function

```
bool boost::boyer_myrvold_planarity_test(A0 const & arg0,A1 const & arg1,A2 const & arg2)
```

AST · строки 236–241

```
239 Возвращает boyer_myrvold_params::core::boyer_myrvold_planarity_test( boyer_myrvold_params::boyer_myrvold_params_t()(arg0, arg1, arg2))
```

<a id="sym-1659919"></a>

## boost::boyer_myrvold_planarity_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 244 · function

```
bool boost::boyer_myrvold_planarity_test(A0 const & arg0,A1 const & arg1,A2 const & arg2,A3 const & arg3)
```

AST · строки 244–249

```
247 Возвращает boyer_myrvold_params::core::boyer_myrvold_planarity_test( boyer_myrvold_params::boyer_myrvold_params_t()(arg0, arg1, arg2, arg3))
```

<a id="sym-1659920"></a>

## boost::boyer_myrvold_planarity_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boyer_myrvold_planar_test.hpp, строка 252 · function

```
bool boost::boyer_myrvold_planarity_test(A0 const & arg0,A1 const & arg1,A2 const & arg2,A3 const & arg3,A4 const & arg4)
```

AST · строки 252–258

```
255 Возвращает boyer_myrvold_params::core::boyer_myrvold_planarity_test( boyer_myrvold_params::boyer_myrvold_params_t()( arg0, arg1, arg2, arg3, arg4))
```

<a id="sym-1659921"></a>

## boost::detail::bk_max_flow::bk_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 92 · function

```
boost::detail::bk_max_flow::bk_max_flow(Graph & g,EdgeCapacityMap cap,ResidualCapacityEdgeMap res,ReverseEdgeMap rev,PredecessorMap pre,ColorMap color,DistanceMap dist,IndexMap idx,vertex_descriptor src,vertex_descriptor sink)
```

AST · строки 92–141

```
96 Инициализирует — : m_g(g) , m_index_map(idx) , m_cap_map(cap) , m_res_cap_map(res) , m_rev_edge_map(rev) , m_pre_map(pre) , m_tree_map(color) , m_dist_map(dist) , m_source(src) , m_sink(sink) , m_active_nodes() , m_in_active_list_vec(num_vertices(g), false) , m_in_active_list_map(make_iterator_property_map( m_in_active_list_vec.begin(), m_index_map)) , m_has_parent_vec(num_vertices(g), false) , m_has_parent_map( make_iterator_property_map(m_has_parent_vec.begin(), m_index_map)) , m_time_vec(num_vertices(g), 0) , m_time_map( make_iterator_property_map(m_time_vec.begin(), m_index_map)) , m_flow(0) , m_time(1) , m_last_grow_vertex(graph_traits< Graph >::null_vertex())
121 Объявляет — vertex_iterator vi, v_end;
122 Цикл — for (boost::tie(vi, v_end) = vertices(m_g); vi != v_end; ++vi)
124   Вызывает set_tree(*vi, tColorTraits::gray())
128 Объявляет — edge_iterator ei, e_end;
129 Цикл — for (boost::tie(ei, e_end) = edges(m_g); ei != e_end; ++ei)
131   Вызывает put(m_res_cap_map, *ei, get(m_cap_map, *ei))
132   Вызывает BOOST_ASSERT(get(m_rev_edge_map, get(m_rev_edge_map, *ei)) == *ei)
137 Вызывает set_tree(m_source, tColorTraits::black())
138 Вызывает set_tree(m_sink, tColorTraits::white())
139 Вызывает put(m_time_map, m_source, 1)
140 Вызывает put(m_time_map, m_sink, 1)
```

<a id="sym-1659922"></a>

## boost::detail::bk_max_flow::max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 143 · function

```
tEdgeVal boost::detail::bk_max_flow::max_flow()
```

AST · строки 143–164

```
146 Вызывает augment_direct_paths()
148 Цикл с условием — while (true)
150   Объявляет — bool path_found;
151   Объявляет — edge_descriptor connecting_edge;
152   Записывает в boost::tie(connecting_edge, path_found) значение grow()
154   Если (!path_found)
157     Выходит из ближайшего цикла или switch — break;
159   Операция — ++m_time
160   Вызывает augment(connecting_edge)
161   Вызывает adopt()
163 Возвращает m_flow
```

<a id="sym-1659923"></a>

## boost::detail::bk_max_flow::augment_direct_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 169 · function

```
void boost::detail::bk_max_flow::augment_direct_paths()
```

AST · строки 169–254

```
176 Объявляет — out_edge_iterator ei, e_end;
177 Цикл — for (boost::tie(ei, e_end) = out_edges(m_source, m_g); ei != e_end; ++ei)
180   Объявляет — edge_descriptor from_source = *ei;
181   Объявляет — vertex_descriptor current_node = target(from_source, m_g);
182   Если (current_node == m_sink)
184     Объявляет — tEdgeVal cap = get(m_res_cap_map, from_source);
185     Вызывает put(m_res_cap_map, from_source, 0)
186     Обновляет m_flow операцией += с cap
187     Переходит к следующей итерации — continue;
189   Объявляет — edge_descriptor to_sink;
190   Объявляет — bool is_there;
191   Записывает в boost::tie(to_sink, is_there) значение lookup_edge(current_node, m_sink, m_g)
193   Если (is_there)
195     Объявляет — tEdgeVal cap_from_source = get(m_res_cap_map, from_source);
196     Объявляет — tEdgeVal cap_to_sink = get(m_res_cap_map, to_sink);
197     Если (cap_from_source > cap_to_sink)
199       Вызывает set_tree(current_node, tColorTraits::black())
200       Вызывает add_active_node(current_node)
201       Вызывает set_edge_to_parent(current_node, from_source)
202       Вызывает put(m_dist_map, current_node, 1)
203       Вызывает put(m_time_map, current_node, 1)
207       Вызывает put(m_res_cap_map, from_source, get(m_res_cap_map, from_source) - cap_to_sink)
209       Вызывает put(m_res_cap_map, to_sink, 0)
210       Обновляет m_flow операцией += с cap_to_sink
212     Иначе
212       Если (cap_to_sink > 0)
214         Вызывает set_tree(current_node, tColorTraits::white())
215         Вызывает add_active_node(current_node)
216         Вызывает set_edge_to_parent(current_node, to_sink)
217         Вызывает put(m_dist_map, current_node, 1)
218         Вызывает put(m_time_map, current_node, 1)
222         Вызывает put(m_res_cap_map, to_sink, get(m_res_cap_map, to_sink) - cap_from_source)
224         Вызывает put(m_res_cap_map, from_source, 0)
225         Обновляет m_flow операцией += с cap_from_source
228   Иначе
228     Если (get(m_res_cap_map, from_source))
233       Вызывает set_tree(current_node, tColorTraits::black())
234       Вызывает set_edge_to_parent(current_node, from_source)
235       Вызывает put(m_dist_map, current_node, 1)
236       Вызывает put(m_time_map, current_node, 1)
237       Вызывает add_active_node(current_node)
240 Цикл — for (boost::tie(ei, e_end) = out_edges(m_sink, m_g); ei != e_end; ++ei)
243   Объявляет — edge_descriptor to_sink = get(m_rev_edge_map, *ei);
244   Объявляет — vertex_descriptor current_node = source(to_sink, m_g);
245   Если (get(m_res_cap_map, to_sink))
247     Вызывает set_tree(current_node, tColorTraits::white())
248     Вызывает set_edge_to_parent(current_node, to_sink)
249     Вызывает put(m_dist_map, current_node, 1)
250     Вызывает put(m_time_map, current_node, 1)
251     Вызывает add_active_node(current_node)
```

<a id="sym-1659924"></a>

## boost::detail::bk_max_flow::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 263 · function

```
std::pair<edge_descriptor,bool> boost::detail::bk_max_flow::grow()
```

AST · строки 263–406

```
265 Вызывает BOOST_ASSERT(m_orphans.empty())
266 Объявляет — vertex_descriptor current_node;
267 Цикл с условием — while ((current_node = get_next_active_node()) != graph_traits< Graph >::null_vertex())
270   Вызывает BOOST_ASSERT(get_tree(current_node) != tColorTraits::gray() && (has_parent(current_node) || current_node == m_source || current_node == m_sink))
274   Если (get_tree(current_node) == tColorTraits::black())
277     Объявляет — out_edge_iterator ei, e_end;
278     Если (current_node != m_last_grow_vertex)
280       Записывает в m_last_grow_vertex значение current_node
281       Записывает в boost::tie(m_last_grow_edge_it, m_last_grow_edge_end) значение out_edges(current_node, m_g)
284     Цикл — for (; m_last_grow_edge_it != m_last_grow_edge_end; ++m_last_grow_edge_it)
287       Объявляет — edge_descriptor out_edge = *m_last_grow_edge_it;
288       Если (get(m_res_cap_map, out_edge) > 0)
290         Объявляет — vertex_descriptor other_node = target(out_edge, m_g);
292         Если (get_tree(other_node) == tColorTraits::gray())
294           Вызывает set_tree(other_node, tColorTraits::black())
298           Вызывает set_edge_to_parent( other_node, out_edge)
300           Вызывает put(m_dist_map, other_node, get(m_dist_map, current_node) + 1)
304           Вызывает put(m_time_map, other_node, get(m_time_map, current_node))
306           Вызывает add_active_node(other_node)
308         Иначе
308           Если (get_tree(other_node) == tColorTraits::black())
313             Если (is_closer_to_terminal( current_node, other_node))
316               Вызывает set_edge_to_parent(other_node, out_edge)
317               Вызывает put(m_dist_map, other_node, get(m_dist_map, current_node) + 1)
319               Вызывает put(m_time_map, other_node, get(m_time_map, current_node))
323           Иначе
325             Вызывает BOOST_ASSERT(get_tree(other_node) == tColorTraits::white())
330             Возвращает std::make_pair(out_edge, true)
335   Иначе
337     Вызывает BOOST_ASSERT( get_tree(current_node) == tColorTraits::white())
339     Объявляет — out_edge_iterator ei, e_end;
340     Если (current_node != m_last_grow_vertex)
342       Записывает в m_last_grow_vertex значение current_node
343       Записывает в boost::tie(m_last_grow_edge_it, m_last_grow_edge_end) значение out_edges(current_node, m_g)
346     Цикл — for (; m_last_grow_edge_it != m_last_grow_edge_end; ++m_last_grow_edge_it)
349       Объявляет — edge_descriptor in_edge = get(m_rev_edge_map, *m_last_grow_edge_it);
351       Если (get(m_res_cap_map, in_edge) > 0)
353         Объявляет — vertex_descriptor other_node = source(in_edge, m_g);
354         Если (get_tree(other_node) == tColorTraits::gray())
356           Вызывает set_tree(other_node, tColorTraits::white())
360           Вызывает set_edge_to_parent( other_node, in_edge)
362           Вызывает add_active_node( other_node)
364           Вызывает put(m_dist_map, other_node, get(m_dist_map, current_node) + 1)
367           Вызывает put(m_time_map, other_node, get(m_time_map, current_node))
370         Иначе
370           Если (get_tree(other_node) == tColorTraits::white())
373             Если (is_closer_to_terminal( current_node, other_node))
378               Вызывает set_edge_to_parent(other_node, in_edge)
379               Вызывает put(m_dist_map, other_node, get(m_dist_map, current_node) + 1)
381               Вызывает put(m_time_map, other_node, get(m_time_map, current_node))
385           Иначе
387             Вызывает BOOST_ASSERT(get_tree(other_node) == tColorTraits::black())
392             Возвращает std::make_pair(in_edge, true)
401   Вызывает finish_node(current_node)
405 Возвращает std::make_pair(edge_descriptor(), false)
```

<a id="sym-1659925"></a>

## boost::detail::bk_max_flow::augment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 420 · function

```
void boost::detail::bk_max_flow::augment(edge_descriptor e)
```

AST · строки 420–470

```
422 Вызывает BOOST_ASSERT(get_tree(target(e, m_g)) == tColorTraits::white())
423 Вызывает BOOST_ASSERT(get_tree(source(e, m_g)) == tColorTraits::black())
424 Вызывает BOOST_ASSERT(m_orphans.empty())
426 Объявляет — const tEdgeVal bottleneck = find_bottleneck(e);
431 Вызывает put(m_res_cap_map, e, get(m_res_cap_map, e) - bottleneck)
432 Вызывает BOOST_ASSERT(get(m_res_cap_map, e) >= 0)
433 Вызывает put(m_res_cap_map, get(m_rev_edge_map, e), get(m_res_cap_map, get(m_rev_edge_map, e)) + bottleneck)
437 Объявляет — vertex_descriptor current_node = source(e, m_g);
438 Цикл с условием — while (current_node != m_source)
440   Объявляет — edge_descriptor pred = get_edge_to_parent(current_node);
441   Вызывает put(m_res_cap_map, pred, get(m_res_cap_map, pred) - bottleneck)
442   Вызывает BOOST_ASSERT(get(m_res_cap_map, pred) >= 0)
443   Вызывает put(m_res_cap_map, get(m_rev_edge_map, pred), get(m_res_cap_map, get(m_rev_edge_map, pred)) + bottleneck)
445   Если (get(m_res_cap_map, pred) == 0)
447     Вызывает set_no_parent(current_node)
448     Вызывает m_orphans.push_front(current_node)
450   Записывает в current_node значение source(pred, m_g)
453 Записывает в current_node значение target(e, m_g)
454 Цикл с условием — while (current_node != m_sink)
456   Объявляет — edge_descriptor pred = get_edge_to_parent(current_node);
457   Вызывает put(m_res_cap_map, pred, get(m_res_cap_map, pred) - bottleneck)
458   Вызывает BOOST_ASSERT(get(m_res_cap_map, pred) >= 0)
459   Вызывает put(m_res_cap_map, get(m_rev_edge_map, pred), get(m_res_cap_map, get(m_rev_edge_map, pred)) + bottleneck)
461   Если (get(m_res_cap_map, pred) == 0)
463     Вызывает set_no_parent(current_node)
464     Вызывает m_orphans.push_front(current_node)
466   Записывает в current_node значение target(pred, m_g)
469 Обновляет m_flow операцией += с bottleneck
```

<a id="sym-1659926"></a>

## boost::detail::bk_max_flow::find_bottleneck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 476 · function

```
tEdgeVal boost::detail::bk_max_flow::find_bottleneck(edge_descriptor e)
```

AST с фрагментами · строки 476–499

```
478 Вызывает BOOST_USING_STD_MIN()
479 Объявляет — tEdgeVal minimum_cap = get(m_res_cap_map, e);
480 Объявляет — vertex_descriptor current_node = source(e, m_g);
482 Цикл с условием — while (current_node != m_source)
484   Объявляет — edge_descriptor pred = get_edge_to_parent(current_node);
485   Обновляет minimum_cap операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( minimum_cap, get(m_res_cap_map, pred))
487   Записывает в current_node значение source(pred, m_g)
490 Записывает в current_node значение target(e, m_g)
491 Цикл с условием — while (current_node != m_sink)
493   Объявляет — edge_descriptor pred = get_edge_to_parent(current_node);
494   Обновляет minimum_cap операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( minimum_cap, get(m_res_cap_map, pred))
496   Записывает в current_node значение target(pred, m_g)
498 Возвращает minimum_cap
```

<a id="sym-1659927"></a>

## boost::detail::bk_max_flow::adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 506 · function

```
void boost::detail::bk_max_flow::adopt()
```

AST · строки 506–655

```
508 Цикл с условием — while (!m_orphans.empty() || !m_child_orphans.empty())
510   Объявляет — vertex_descriptor current_node;
511   Если (m_child_orphans.empty())
514     Записывает в current_node значение m_orphans.front()
515     Вызывает m_orphans.pop_front()
517   Иначе
519     Записывает в current_node значение m_child_orphans.front()
520     Вызывает m_child_orphans.pop()
522   Если (get_tree(current_node) == tColorTraits::black())
525     Объявляет — tDistanceVal min_distance = (std::numeric_limits< tDistanceVal >::max)();
527     Объявляет — edge_descriptor new_parent_edge;
528     Объявляет — out_edge_iterator ei, e_end;
529     Цикл — for (boost::tie(ei, e_end) = out_edges(current_node, m_g); ei != e_end; ++ei)
532       Объявляет — const edge_descriptor in_edge = get(m_rev_edge_map, *ei);
534       Вызывает BOOST_ASSERT(target(in_edge, m_g) == current_node)
537       Если (get(m_res_cap_map, in_edge) > 0)
539         Объявляет — vertex_descriptor other_node = source(in_edge, m_g);
540         Если (get_tree(other_node) == tColorTraits::black() && has_source_connect(other_node))
543           Если (get(m_dist_map, other_node) < min_distance)
545             Записывает в min_distance значение get(m_dist_map, other_node)
546             Записывает в new_parent_edge значение in_edge
551     Если (min_distance != (std::numeric_limits< tDistanceVal >::max)())
554       Вызывает set_edge_to_parent(current_node, new_parent_edge)
555       Вызывает put(m_dist_map, current_node, min_distance + 1)
556       Вызывает put(m_time_map, current_node, m_time)
558     Иначе
560       Вызывает put(m_time_map, current_node, 0)
561       Цикл — for (boost::tie(ei, e_end) = out_edges(current_node, m_g); ei != e_end; ++ei)
565         Объявляет — edge_descriptor in_edge = get(m_rev_edge_map, *ei);
566         Объявляет — vertex_descriptor other_node = source(in_edge, m_g);
567         Если (get_tree(other_node) == tColorTraits::black() && other_node != m_source)
570           Если (get(m_res_cap_map, in_edge) > 0)
572             Вызывает add_active_node(other_node)
574           Если (has_parent(other_node) && source( get_edge_to_parent(other_node), m_g) == current_node)
581             Вызывает set_no_parent(other_node)
582             Вызывает m_child_orphans.push(other_node)
586       Вызывает set_tree(current_node, tColorTraits::gray())
589   Иначе
592     Вызывает BOOST_ASSERT( get_tree(current_node) == tColorTraits::white())
594     Объявляет — out_edge_iterator ei, e_end;
595     Объявляет — edge_descriptor new_parent_edge;
596     Объявляет — tDistanceVal min_distance = (std::numeric_limits< tDistanceVal >::max)();
598     Цикл — for (boost::tie(ei, e_end) = out_edges(current_node, m_g); ei != e_end; ++ei)
601       Объявляет — const edge_descriptor out_edge = *ei;
602       Если (get(m_res_cap_map, out_edge) > 0)
604         Объявляет — const vertex_descriptor other_node = target(out_edge, m_g);
606         Если (get_tree(other_node) == tColorTraits::white() && has_sink_connect(other_node))
608           Если (get(m_dist_map, other_node) < min_distance)
610             Записывает в min_distance значение get(m_dist_map, other_node)
611             Записывает в new_parent_edge значение out_edge
615     Если (min_distance != (std::numeric_limits< tDistanceVal >::max)())
618       Вызывает set_edge_to_parent(current_node, new_parent_edge)
619       Вызывает put(m_dist_map, current_node, min_distance + 1)
620       Вызывает put(m_time_map, current_node, m_time)
622     Иначе
624       Вызывает put(m_time_map, current_node, 0)
625       Цикл — for (boost::tie(ei, e_end) = out_edges(current_node, m_g); ei != e_end; ++ei)
629         Объявляет — const edge_descriptor out_edge = *ei;
630         Объявляет — const vertex_descriptor other_node = target(out_edge, m_g);
632         Если (get_tree(other_node) == tColorTraits::white() && other_node != m_sink)
635           Если (get(m_res_cap_map, out_edge) > 0)
637             Вызывает add_active_node(other_node)
639           Если (has_parent(other_node) && target( get_edge_to_parent(other_node), m_g) == current_node)
646             Вызывает set_no_parent(other_node)
647             Вызывает m_child_orphans.push(other_node)
651       Вызывает set_tree(current_node, tColorTraits::gray())
```

<a id="sym-1659928"></a>

## boost::detail::bk_max_flow::get_next_active_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 660 · function

```
vertex_descriptor boost::detail::bk_max_flow::get_next_active_node()
```

AST · строки 660–682

```
662 Цикл с условием — while (true)
664   Если (m_active_nodes.empty())
665     Возвращает graph_traits< Graph >::null_vertex()
666   Объявляет — vertex_descriptor v = m_active_nodes.front();
670   Если (!has_parent(v) && v != m_source && v != m_sink)
672     Вызывает m_active_nodes.pop()
673     Вызывает put(m_in_active_list_map, v, false)
675   Иначе
677     Вызывает BOOST_ASSERT(get_tree(v) == tColorTraits::black() || get_tree(v) == tColorTraits::white())
679     Возвращает v
```

<a id="sym-1659929"></a>

## boost::detail::bk_max_flow::add_active_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 687 · function

```
void boost::detail::bk_max_flow::add_active_node(vertex_descriptor v)
```

AST · строки 687–703

```
689 Вызывает BOOST_ASSERT(get_tree(v) != tColorTraits::gray())
690 Если (get(m_in_active_list_map, v))
692   Если (m_last_grow_vertex == v)
694     Записывает в m_last_grow_vertex значение graph_traits< Graph >::null_vertex()
696   Завершает вызов без значения
698 Иначе
700   Вызывает put(m_in_active_list_map, v, true)
701   Вызывает m_active_nodes.push(v)
```

<a id="sym-1659930"></a>

## boost::detail::bk_max_flow::finish_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 709 · function

```
void boost::detail::bk_max_flow::finish_node(vertex_descriptor v)
```

AST · строки 709–715

```
711 Вызывает BOOST_ASSERT(m_active_nodes.front() == v)
712 Вызывает m_active_nodes.pop()
713 Вызывает put(m_in_active_list_map, v, false)
714 Записывает в m_last_grow_vertex значение graph_traits< Graph >::null_vertex()
```

<a id="sym-1659931"></a>

## boost::detail::bk_max_flow::remove_active_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 722 · function

```
void boost::detail::bk_max_flow::remove_active_node(vertex_descriptor v)
```

AST · строки 722–725

```
724 Вызывает BOOST_ASSERT(!has_parent(v))
```

<a id="sym-1659932"></a>

## boost::detail::bk_max_flow::get_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 731 · function

```
tColorValue boost::detail::bk_max_flow::get_tree(vertex_descriptor v) const
```

Возвращает результат get с аргументами m_tree_map, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает get(m_tree_map, v)
```

<a id="sym-1659933"></a>

## boost::detail::bk_max_flow::set_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 740 · function

```
void boost::detail::bk_max_flow::set_tree(vertex_descriptor v,tColorValue t)
```

Передаёт управление put с аргументами m_tree_map, v, t. Сам вызов записан как отдельная инструкция.

AST · строки 740–743

```
742 Вызывает put(m_tree_map, v, t)
```

<a id="sym-1659934"></a>

## boost::detail::bk_max_flow::get_edge_to_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 748 · function

```
edge_descriptor boost::detail::bk_max_flow::get_edge_to_parent(vertex_descriptor v) const
```

Возвращает результат get с аргументами m_pre_map, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает get(m_pre_map, v)
```

<a id="sym-1659935"></a>

## boost::detail::bk_max_flow::has_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 756 · function

```
bool boost::detail::bk_max_flow::has_parent(vertex_descriptor v) const
```

Возвращает результат get с аргументами m_has_parent_map, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает get(m_has_parent_map, v)
```

<a id="sym-1659936"></a>

## boost::detail::bk_max_flow::set_edge_to_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 764 · function

```
void boost::detail::bk_max_flow::set_edge_to_parent(vertex_descriptor v,edge_descriptor f_edge_to_parent)
```

AST · строки 764–770

```
767 Вызывает BOOST_ASSERT(get(m_res_cap_map, f_edge_to_parent) > 0)
768 Вызывает put(m_pre_map, v, f_edge_to_parent)
769 Вызывает put(m_has_parent_map, v, true)
```

<a id="sym-1659937"></a>

## boost::detail::bk_max_flow::set_no_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 776 · function

```
void boost::detail::bk_max_flow::set_no_parent(vertex_descriptor v)
```

Передаёт управление put с аргументами m_has_parent_map, v, false. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает put(m_has_parent_map, v, false)
```

<a id="sym-1659938"></a>

## boost::detail::bk_max_flow::has_sink_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 786 · function

```
bool boost::detail::bk_max_flow::has_sink_connect(vertex_descriptor v)
```

AST · строки 786–827

```
788 Объявляет — tDistanceVal current_distance = 0;
789 Объявляет — vertex_descriptor current_vertex = v;
790 Цикл с условием — while (true)
792   Если (get(m_time_map, current_vertex) == m_time)
796     Обновляет current_distance операцией += с get(m_dist_map, current_vertex)
797     Выходит из ближайшего цикла или switch — break;
799   Если (current_vertex == m_sink)
801     Вызывает put(m_time_map, m_sink, m_time)
802     Выходит из ближайшего цикла или switch — break;
804   Если (has_parent(current_vertex))
807     Записывает в current_vertex значение target(get_edge_to_parent(current_vertex), m_g)
809     Операция — ++current_distance
811   Иначе
814     Возвращает false
817 Записывает в current_vertex значение v
818 Цикл с условием — while (get(m_time_map, current_vertex) != m_time)
820   Вызывает put(m_dist_map, current_vertex, current_distance)
821   Операция — --current_distance
822   Вызывает put(m_time_map, current_vertex, m_time)
823   Записывает в current_vertex значение target(get_edge_to_parent(current_vertex), m_g)
826 Возвращает true
```

<a id="sym-1659939"></a>

## boost::detail::bk_max_flow::has_source_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 834 · function

```
bool boost::detail::bk_max_flow::has_source_connect(vertex_descriptor v)
```

AST · строки 834–875

```
836 Объявляет — tDistanceVal current_distance = 0;
837 Объявляет — vertex_descriptor current_vertex = v;
838 Цикл с условием — while (true)
840   Если (get(m_time_map, current_vertex) == m_time)
844     Обновляет current_distance операцией += с get(m_dist_map, current_vertex)
845     Выходит из ближайшего цикла или switch — break;
847   Если (current_vertex == m_source)
849     Вызывает put(m_time_map, m_source, m_time)
850     Выходит из ближайшего цикла или switch — break;
852   Если (has_parent(current_vertex))
855     Записывает в current_vertex значение source(get_edge_to_parent(current_vertex), m_g)
857     Операция — ++current_distance
859   Иначе
862     Возвращает false
865 Записывает в current_vertex значение v
866 Цикл с условием — while (get(m_time_map, current_vertex) != m_time)
868   Вызывает put(m_dist_map, current_vertex, current_distance)
869   Операция — --current_distance
870   Вызывает put(m_time_map, current_vertex, m_time)
871   Записывает в current_vertex значение source(get_edge_to_parent(current_vertex), m_g)
874 Возвращает true
```

<a id="sym-1659940"></a>

## boost::detail::bk_max_flow::is_closer_to_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 880 · function

```
bool boost::detail::bk_max_flow::is_closer_to_terminal(vertex_descriptor p,vertex_descriptor q)
```

AST · строки 880–887

```
885 Возвращает (get(m_time_map, q) <= get(m_time_map, p) && get(m_dist_map, q) > get(m_dist_map, p) + 1)
```

<a id="sym-1659941"></a>

## boost::boykov_kolmogorov_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 938 · function

```
property_traits<CapacityEdgeMap>::value_type boost::boykov_kolmogorov_max_flow(Graph & g,CapacityEdgeMap cap,ResidualCapacityEdgeMap res_cap,ReverseEdgeMap rev_map,PredecessorMap pre_map,ColorMap color,DistanceMap dist,IndexMap idx,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink)
```

AST · строки 938–977

```
944 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
945 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
949 Вызывает BOOST_CONCEPT_ASSERT( (VertexListGraphConcept< Graph >))
952 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph >))
953 Вызывает BOOST_CONCEPT_ASSERT( (IncidenceGraphConcept< Graph >))
956 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< CapacityEdgeMap, edge_descriptor >))
958 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< ResidualCapacityEdgeMap, edge_descriptor >))
960 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< ReverseEdgeMap, edge_descriptor >))
962 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< PredecessorMap, vertex_descriptor >))
964 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< ColorMap, vertex_descriptor >))
966 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< DistanceMap, vertex_descriptor >))
968 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< IndexMap, vertex_descriptor >))
970 Вызывает BOOST_ASSERT(num_vertices(g) >= 2 && src != sink)
972 Объявляет — detail::bk_max_flow< Graph, CapacityEdgeMap, ResidualCapacityEdgeMap, ReverseEdgeMap, PredecessorMap, ColorMap, DistanceMap, IndexMap > algo(g, cap, res_cap, rev_map, pre_map, color, dist, idx, src, sink);
976 Возвращает algo.max_flow()
```

<a id="sym-1659942"></a>

## boost::boykov_kolmogorov_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 986 · function

```
property_traits<CapacityEdgeMap>::value_type boost::boykov_kolmogorov_max_flow(Graph & g,CapacityEdgeMap cap,ResidualCapacityEdgeMap res_cap,ReverseEdgeMap rev,IndexMap idx,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink)
```

AST · строки 986–1002

```
991 Объявляет — typename graph_traits< Graph >::vertices_size_type n_verts = num_vertices(g);
993 Объявляет — std::vector< typename graph_traits< Graph >::edge_descriptor > predecessor_vec(n_verts);
995 Объявляет — std::vector< default_color_type > color_vec(n_verts);
996 Объявляет — std::vector< typename graph_traits< Graph >::vertices_size_type > distance_vec(n_verts);
998 Возвращает boykov_kolmogorov_max_flow(g, cap, res_cap, rev, make_iterator_property_map(predecessor_vec.begin(), idx), make_iterator_property_map(color_vec.begin(), idx), make_iterator_property_map(distance_vec.begin(), idx), idx, src, sink)
```

<a id="sym-1659943"></a>

## boost::boykov_kolmogorov_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 1012 · function

```
property_traits<CapacityEdgeMap>::value_type boost::boykov_kolmogorov_max_flow(Graph & g,CapacityEdgeMap cap,ResidualCapacityEdgeMap res_cap,ReverseEdgeMap rev,ColorMap color,IndexMap idx,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink)
```

AST · строки 1012–1026

```
1017 Объявляет — typename graph_traits< Graph >::vertices_size_type n_verts = num_vertices(g);
1019 Объявляет — std::vector< typename graph_traits< Graph >::edge_descriptor > predecessor_vec(n_verts);
1021 Объявляет — std::vector< typename graph_traits< Graph >::vertices_size_type > distance_vec(n_verts);
1023 Возвращает boykov_kolmogorov_max_flow(g, cap, res_cap, rev, make_iterator_property_map(predecessor_vec.begin(), idx), color, make_iterator_property_map(distance_vec.begin(), idx), idx, src, sink)
```

<a id="sym-1659944"></a>

## boost::boykov_kolmogorov_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 1033 · function

```
detail::edge_capacity_value<Graph,P,T,R>::type boost::boykov_kolmogorov_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,const bgl_named_params<P,T,R> & params)
```

AST · строки 1033–1049

```
1038 Возвращает boykov_kolmogorov_max_flow(g, choose_const_pmap(get_param(params, edge_capacity), g, edge_capacity), choose_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), choose_const_pmap(get_param(params, edge_reverse), g, edge_reverse), choose_pmap( get_param(params, vertex_predecessor), g, vertex_predecessor), choose_pmap(get_param(params, vertex_color), g, vertex_color), choose_pmap(get_param(params, vertex_distance), g, vertex_distance), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), src, sink)
```

<a id="sym-1659945"></a>

## boost::boykov_kolmogorov_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/boykov_kolmogorov_max_flow.hpp, строка 1057 · function

```
property_traits<typename property_map<Graph,edge_capacity_t>::const_type>::value_type boost::boykov_kolmogorov_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink)
```

AST · строки 1057–1063

```
1061 Объявляет — bgl_named_params< int, buffer_param_t > params(0);
1062 Возвращает boykov_kolmogorov_max_flow(g, src, sink, params)
```

<a id="sym-1659946"></a>

## boost::BFSVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 37 · function

```
void boost::BFSVisitorConcept::constraints()
```

AST · строки 37–49

```
39 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
40 Вызывает vis.initialize_vertex(u, g)
41 Вызывает vis.discover_vertex(u, g)
42 Вызывает vis.examine_vertex(u, g)
43 Вызывает vis.examine_edge(e, g)
44 Вызывает vis.tree_edge(e, g)
45 Вызывает vis.non_tree_edge(e, g)
46 Вызывает vis.gray_target(e, g)
47 Вызывает vis.black_target(e, g)
48 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1659947"></a>

## boost::breadth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 59 · function

```
void boost::breadth_first_visit(const IncidenceGraph & g,SourceIterator sources_begin,SourceIterator sources_end,Buffer & Q,BFSVisitor vis,ColorMap color)
```

AST · строки 59–107

```
62 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< IncidenceGraph >))
63 Операция — typedef graph_traits< IncidenceGraph > GTraits;
64 Операция — typedef typename GTraits::vertex_descriptor Vertex;
65 Вызывает BOOST_CONCEPT_ASSERT((BFSVisitorConcept< BFSVisitor, IncidenceGraph >))
66 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< ColorMap, Vertex >))
67 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
68 Операция — typedef color_traits< ColorValue > Color;
69 Объявляет — typename GTraits::out_edge_iterator ei, ei_end;
71 Цикл — for (; sources_begin != sources_end; ++sources_begin)
73   Объявляет — Vertex s = *sources_begin;
74   Вызывает put(color, s, Color::gray())
75   Вызывает vis.discover_vertex(s, g)
76   Вызывает Q.push(s)
78 Цикл с условием — while (!Q.empty())
80   Объявляет — Vertex u = Q.top();
81   Вызывает Q.pop()
82   Вызывает vis.examine_vertex(u, g)
83   Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
85     Объявляет — Vertex v = target(*ei, g);
86     Вызывает vis.examine_edge(*ei, g)
87     Объявляет — ColorValue v_color = get(color, v);
88     Если (v_color == Color::white())
90       Вызывает vis.tree_edge(*ei, g)
91       Вызывает put(color, v, Color::gray())
92       Вызывает vis.discover_vertex(v, g)
93       Вызывает Q.push(v)
95     Иначе
97       Вызывает vis.non_tree_edge(*ei, g)
98       Если (v_color == Color::gray())
99         Вызывает vis.gray_target(*ei, g)
100       Иначе
101         Вызывает vis.black_target(*ei, g)
104   Вызывает put(color, u, Color::black())
105   Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1659948"></a>

## boost::breadth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 112 · function

```
void boost::breadth_first_visit(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor s,Buffer & Q,BFSVisitor vis,ColorMap color)
```

AST · строки 112–119

```
116 Объявляет — typename graph_traits< IncidenceGraph >::vertex_descriptor sources[1] = { s };
118 Вызывает breadth_first_visit(g, sources, sources + 1, Q, vis, color)
```

<a id="sym-1659949"></a>

## boost::breadth_first_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 123 · function

```
void boost::breadth_first_search(const VertexListGraph & g,SourceIterator sources_begin,SourceIterator sources_end,Buffer & Q,BFSVisitor vis,ColorMap color)
```

AST · строки 123–137

```
128 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
129 Операция — typedef color_traits< ColorValue > Color;
130 Объявляет — typename boost::graph_traits< VertexListGraph >::vertex_iterator i, i_end;
131 Цикл — for (boost::tie(i, i_end) = vertices(g); i != i_end; ++i)
133   Вызывает vis.initialize_vertex(*i, g)
134   Вызывает put(color, *i, Color::white())
136 Вызывает breadth_first_visit(g, sources_begin, sources_end, Q, vis, color)
```

<a id="sym-1659950"></a>

## boost::breadth_first_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 141 · function

```
void boost::breadth_first_search(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,Buffer & Q,BFSVisitor vis,ColorMap color)
```

AST · строки 141–148

```
145 Объявляет — typename graph_traits< VertexListGraph >::vertex_descriptor sources[1] = { s };
147 Вызывает breadth_first_search(g, sources, sources + 1, Q, vis, color)
```

<a id="sym-1659951"></a>

## boost::bfs_visitor::bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 160 · function

```
boost::bfs_visitor::bfs_visitor()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1659952"></a>

## boost::bfs_visitor::bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 161 · function

```
boost::bfs_visitor::bfs_visitor(Visitors vis)
```

AST · строки 161–161

```
161 Инициализирует — : m_vis(vis)
161 Пустое тело функции.
```

<a id="sym-1659953"></a>

## boost::bfs_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 164 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::initialize_vertex(Vertex u,Graph & g)
```

AST · строки 164–169

```
167 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_initialize_vertex())
168 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659954"></a>

## boost::bfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 172 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::discover_vertex(Vertex u,Graph & g)
```

AST · строки 172–176

```
174 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_discover_vertex())
175 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659955"></a>

## boost::bfs_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 179 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::examine_vertex(Vertex u,Graph & g)
```

AST · строки 179–183

```
181 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_examine_vertex())
182 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659956"></a>

## boost::bfs_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 186 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::examine_edge(Edge e,Graph & g)
```

AST · строки 186–190

```
188 Вызывает invoke_visitors(m_vis, e, g, ::boost::on_examine_edge())
189 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659957"></a>

## boost::bfs_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 193 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::tree_edge(Edge e,Graph & g)
```

AST · строки 193–197

```
195 Вызывает invoke_visitors(m_vis, e, g, ::boost::on_tree_edge())
196 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659958"></a>

## boost::bfs_visitor::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 200 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::non_tree_edge(Edge e,Graph & g)
```

AST · строки 200–204

```
202 Вызывает invoke_visitors(m_vis, e, g, ::boost::on_non_tree_edge())
203 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659959"></a>

## boost::bfs_visitor::gray_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 207 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::gray_target(Edge e,Graph & g)
```

AST · строки 207–211

```
209 Вызывает invoke_visitors(m_vis, e, g, ::boost::on_gray_target())
210 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659960"></a>

## boost::bfs_visitor::black_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 214 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::black_target(Edge e,Graph & g)
```

AST · строки 214–218

```
216 Вызывает invoke_visitors(m_vis, e, g, ::boost::on_black_target())
217 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659961"></a>

## boost::bfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 221 · function

```
graph::bfs_visitor_event_not_overridden boost::bfs_visitor::finish_vertex(Vertex u,Graph & g)
```

AST · строки 221–225

```
223 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_finish_vertex())
224 Возвращает graph::bfs_visitor_event_not_overridden()
```

<a id="sym-1659962"></a>

## boost::make_bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 241 · function

```
bfs_visitor<Visitors> boost::make_bfs_visitor(Visitors vis)
```

AST · строки 241–244

```
243 Возвращает bfs_visitor< Visitors >(vis)
```

<a id="sym-1659963"></a>

## boost::detail::bfs_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 252 · function

```
void boost::detail::bfs_helper(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,ColorMap color,BFSVisitor vis,const bgl_named_params<P,T,R> & params,boost::mpl::false_)
```

AST · строки 252–266

```
257 Операция — typedef graph_traits< VertexListGraph > Traits;
259 Операция — typedef typename Traits::vertex_descriptor Vertex;
260 Операция — typedef boost::queue< Vertex > queue_t;
261 Объявляет — queue_t Q;
262 Вызывает breadth_first_search(g, s, choose_param(get_param(params, buffer_param_t()), boost::ref(Q)) .get(), vis, color)
```

<a id="sym-1659964"></a>

## boost::detail::bfs_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 271 · prototype

```
void boost::detail::bfs_helper(DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,ColorMap color,BFSVisitor vis,const bgl_named_params<P,T,R> & params,boost::mpl::true_)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661431)

<a id="sym-1659965"></a>

## boost::detail::bfs_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 285 · function

```
void boost::detail::bfs_dispatch::apply(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params,ColorMap color)
```

AST · строки 285–297

```
289 Вызывает bfs_helper(g, s, color, choose_param(get_param(params, graph_visitor), make_bfs_visitor(null_visitor())), params, boost::mpl::bool_< boost::is_base_and_derived< distributed_graph_tag, typename graph_traits< VertexListGraph >::traversal_category >::value >())
```

<a id="sym-1659966"></a>

## boost::detail::bfs_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 303 · function

```
void boost::detail::bfs_dispatch::apply(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 303–320

```
307 Объявляет — null_visitor null_vis;
309 Вызывает bfs_helper(g, s, make_two_bit_color_map(num_vertices(g), choose_const_pmap( get_param(params, vertex_index), g, vertex_index)), choose_param(get_param(params, graph_visitor), make_bfs_visitor(null_vis)), params, boost::mpl::bool_< boost::is_base_and_derived< distributed_graph_tag, typename graph_traits< VertexListGraph >::traversal_category >::value >())
```

<a id="sym-1659967"></a>

## boost::breadth_first_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 328 · function

```
void boost::breadth_first_search(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params)
```

AST · строки 328–341

```
336 Объявляет — VertexListGraph& ng = const_cast< VertexListGraph& >(g);
337 Операция — typedef typename get_param_type< vertex_color_t, bgl_named_params< P, T, R > >::type C;
339 Вызывает detail::bfs_dispatch< C >::apply( ng, s, params, get_param(params, vertex_color))
```

<a id="sym-1659968"></a>

## boost::breadth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 347 · function

```
void boost::breadth_first_visit(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params)
```

AST · строки 347–368

```
355 Объявляет — IncidenceGraph& ng = const_cast< IncidenceGraph& >(g);
357 Операция — typedef graph_traits< IncidenceGraph > Traits;
359 Операция — typedef typename Traits::vertex_descriptor vertex_descriptor;
360 Операция — typedef boost::queue< vertex_descriptor > queue_t;
361 Объявляет — queue_t Q;
363 Вызывает breadth_first_visit(ng, s, choose_param(get_param(params, buffer_param_t()), boost::ref(Q)).get(), choose_param( get_param(params, graph_visitor), make_bfs_visitor(null_visitor())), choose_pmap(get_param(params, vertex_color), ng, vertex_color))
```

<a id="sym-1659969"></a>

## boost::graph::detail::breadth_first_search_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/breadth_first_search.hpp, строка 379 · function

```
void boost::graph::detail::breadth_first_search_impl::operator ()(const Graph & g,const Source & source,const ArgPack & arg_pack)
```

AST · строки 379–393

```
382 Объявляет — using namespace boost::graph::keywords;
383 Объявляет — typename boost::graph_traits< Graph >::vertex_descriptor sources[1] = { source };
386 Объявляет — boost::queue< typename boost::graph_traits< Graph >::vertex_descriptor > Q;
389 Вызывает boost::breadth_first_search(g, &sources[0], &sources[1], boost::unwrap_ref(arg_pack[_buffer | boost::ref(Q)]), arg_pack[_visitor | make_bfs_visitor(null_visitor())], boost::detail::make_color_map_from_arg_pack(g, arg_pack))
```

<a id="sym-1659970"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 26 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(CliqueVisitor)
```

Передаёт управление vis.clique с аргументами k, g. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает vis.clique(k, g)
```

<a id="sym-1659971"></a>

## boost::clique_visitor::clique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 93 · function

```
void boost::clique_visitor::clique(const VertexSet &,Graph &)
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1659972"></a>

## boost::max_clique_visitor::max_clique_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 104 · function

```
boost::max_clique_visitor::max_clique_visitor(std::size_t & max)
```

AST · строки 104–104

```
104 Инициализирует — : maximum(max)
104 Пустое тело функции.
```

<a id="sym-1659973"></a>

## boost::max_clique_visitor::clique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 107 · function

```
void boost::max_clique_visitor::clique(const Clique & p,const Graph &)
```

AST с фрагментами · строки 107–111

```
109 Вызывает BOOST_USING_STD_MAX()
110 Обновляет maximum операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION(maximum, p.size())
```

<a id="sym-1659974"></a>

## boost::find_max_clique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 115 · function

```
max_clique_visitor boost::find_max_clique(std::size_t & max)
```

Возвращает результат max_clique_visitor с аргументами max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает max_clique_visitor(max)
```

<a id="sym-1659975"></a>

## boost::detail::is_connected_to_clique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 123 · function

```
bool boost::detail::is_connected_to_clique(const Graph & g,typename graph_traits<Graph>::vertex_descriptor u,typename graph_traits<Graph>::vertex_descriptor v,typename graph_traits<Graph>::undirected_category)
```

AST · строки 123–129

```
128 Возвращает lookup_edge(u, v, g).second
```

<a id="sym-1659976"></a>

## boost::detail::is_connected_to_clique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 132 · function

```
bool boost::detail::is_connected_to_clique(const Graph & g,typename graph_traits<Graph>::vertex_descriptor u,typename graph_traits<Graph>::vertex_descriptor v,typename graph_traits<Graph>::directed_category)
```

AST · строки 132–143

```
142 Возвращает lookup_edge(u, v, g).second && lookup_edge(v, u, g).second
```

<a id="sym-1659977"></a>

## boost::detail::filter_unconnected_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 146 · function

```
void boost::detail::filter_unconnected_vertices(const Graph & g,typename graph_traits<Graph>::vertex_descriptor v,const Container & in,Container & out)
```

AST · строки 146–161

```
150 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
152 Объявляет — typename graph_traits< Graph >::directed_category cat;
153 Объявляет — typename Container::const_iterator i, end = in.end();
154 Цикл — for (i = in.begin(); i != end; ++i)
156   Если (is_connected_to_clique(g, v, *i, cat))
158     Вызывает out.push_back(*i)
```

<a id="sym-1659978"></a>

## boost::detail::extend_clique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 167 · function

```
void boost::detail::extend_clique(const Graph & g,Clique & clique,Container & cands,Container & nots,Visitor vis,std::size_t min)
```

AST · строки 167–265

```
170 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
171 Вызывает BOOST_CONCEPT_ASSERT((CliqueVisitorConcept< Visitor, Clique, Graph >))
172 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
178 Объявляет — typename Container::iterator ni, nend = nots.end();
179 Объявляет — typename Container::iterator ci, cend = cands.end();
180 Цикл — for (ni = nots.begin(); ni != nend; ++ni)
182   Цикл — for (ci = cands.begin(); ci != cend; ++ci)
185     Если (!lookup_edge(*ni, *ci, g).second)
186       Выходит из ближайшего цикла или switch — break;
190   Если (ci == cend)
191     Выходит из ближайшего цикла или switch — break;
194 Если (ni != nend)
195   Завершает вызов без значения
223 Объявляет — typename Container::iterator i;
224 Цикл — for (i = cands.begin(); i != cands.end();)
226   Объявляет — Vertex candidate = *i;
231   Вызывает clique.push_back(candidate)
234   Записывает в i значение cands.erase(i)
240   Объявляет — Container new_cands, new_nots;
241   Вызывает filter_unconnected_vertices(g, candidate, cands, new_cands)
242   Вызывает filter_unconnected_vertices(g, candidate, nots, new_nots)
244   Если (new_cands.empty() && new_nots.empty())
249     Если (clique.size() >= min)
251       Вызывает vis.clique(clique, g)
254   Иначе
257     Вызывает extend_clique(g, clique, new_cands, new_nots, vis, min)
262   Вызывает nots.push_back(candidate)
263   Вызывает clique.pop_back()
```

<a id="sym-1659979"></a>

## boost::bron_kerbosch_all_cliques

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 269 · function

```
void boost::bron_kerbosch_all_cliques(const Graph & g,Visitor vis,std::size_t min)
```

AST · строки 269–292

```
272 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
273 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
274 Вызывает BOOST_CONCEPT_ASSERT( (AdjacencyMatrixConcept< Graph >))
276 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
277 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
278 Операция — typedef std::vector< Vertex > VertexSet;
279 Операция — typedef std::deque< Vertex > Clique;
280 Вызывает BOOST_CONCEPT_ASSERT((CliqueVisitorConcept< Visitor, Clique, Graph >))
285 Объявляет — VertexIterator i, end;
286 Записывает в boost::tie(i, end) значение vertices(g)
287 Объявляет — VertexSet cands(i, end);
288 Объявляет — VertexSet nots;
290 Объявляет — Clique clique;
291 Вызывает detail::extend_clique(g, clique, cands, nots, vis, min)
```

<a id="sym-1659980"></a>

## boost::bron_kerbosch_all_cliques

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 297 · function

```
void boost::bron_kerbosch_all_cliques(const Graph & g,Visitor vis)
```

Передаёт управление bron_kerbosch_all_cliques с аргументами g, vis, 2. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает bron_kerbosch_all_cliques(g, vis, 2)
```

<a id="sym-1659981"></a>

## boost::bron_kerbosch_clique_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/bron_kerbosch_all_cliques.hpp, строка 303 · function

```
std::size_t boost::bron_kerbosch_clique_number(const Graph & g)
```

AST · строки 303–308

```
305 Объявляет — std::size_t ret = 0;
306 Вызывает bron_kerbosch_all_cliques(g, find_max_clique(ret))
307 Возвращает ret
```

<a id="sym-1659982"></a>

## boost::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/buffer_concepts.hpp, строка 24 · function

```
boost::BOOST_CONCEPT_USAGE(Buffer)
```

AST · строки 24–34

```
26 Операция — typedef typename boost::add_reference< value_type >::type reference;
28 Вызывает BOOST_CONCEPT_ASSERT((Assignable< value_type >))
30 Вызывает buf.push(g_ct)
31 Вызывает buf.pop()
32 Объявляет — reference t = buf.top();
33 Вызывает boost::ignore_unused_variable_warning(t)
```

<a id="sym-1659983"></a>

## boost::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/buffer_concepts.hpp, строка 36 · function

```
void boost::const_constraints(const B & cbuf)
```

AST · строки 36–46

```
38 Операция — typedef typename boost::add_const< typename boost::remove_reference< value_type >::type >::type& const_reference;
42 Объявляет — const_reference ct = cbuf.top();
43 Записывает в s значение cbuf.size()
44 Если (cbuf.empty())
45   Записывает в dummy значение __LINE__
```

<a id="sym-1659984"></a>

## boost::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/buffer_concepts.hpp, строка 57 · function

```
boost::BOOST_CONCEPT_USAGE(UpdatableQueue)
```

Передаёт управление q.update с аргументами g_ct. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает q.update(g_ct)
```

<a id="sym-1659985"></a>

## boost::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/buffer_concepts.hpp, строка 59 · function

```
void boost::const_constraints(const Q & cq)
```

AST · строки 59–63

```
61 Если (cq.contains(g_ct))
62   Записывает в dummy значение __LINE__
```

<a id="sym-1659986"></a>

## boost::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/buffer_concepts.hpp, строка 76 · function

```
boost::BOOST_CONCEPT_USAGE(KeyedUpdatableQueue)
```

AST · строки 76–80

```
78 Вызывает BOOST_CONCEPT_ASSERT((boost::ReadWritePropertyMapConcept< key_map, typename Buffer< Q >::value_type >))
```

<a id="sym-1659987"></a>

## boost::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/buffer_concepts.hpp, строка 82 · function

```
void boost::const_constraints(const Q & cq)
```

AST · строки 82–86

```
84 Записывает в km значение cq.keys()
85 Записывает в k значение get(km, g_ct)
```

<a id="sym-1659988"></a>

## boost::graph::detail::accumulate_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/chrobak_payne_drawing.hpp, строка 30 · function

```
void boost::graph::detail::accumulate_offsets(typename graph_traits<Graph>::vertex_descriptor v,std::size_t offset,const Graph & g,VertexTo1DCoordMap x,VertexTo1DCoordMap delta_x,VertexToVertexMap left,VertexToVertexMap right)
```

AST · строки 30–55

```
36 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
40 Операция — typedef std::pair< vertex_descriptor, std::size_t > stack_entry;
41 Объявляет — std::stack< stack_entry > st;
42 Вызывает st.push(stack_entry(v, offset))
43 Цикл с условием — while (!st.empty())
45   Объявляет — vertex_descriptor v = st.top().first;
46   Объявляет — std::size_t offset = st.top().second;
47   Вызывает st.pop()
48   Если (v != graph_traits< Graph >::null_vertex())
50     Обновляет x[v] операцией += с delta_x[v] + offset
51     Вызывает st.push(stack_entry(left[v], x[v]))
52     Вызывает st.push(stack_entry(right[v], x[v]))
```

<a id="sym-1659989"></a>

## boost::chrobak_payne_straight_line_drawing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/chrobak_payne_drawing.hpp, строка 62 · function

```
void boost::chrobak_payne_straight_line_drawing(const Graph & g,PlanarEmbedding embedding,ForwardIterator ordering_begin,ForwardIterator ordering_end,GridPositionMap drawing,VertexIndexMap vm)
```

AST · строки 62–237

```
67 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
68 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
69 Операция — typedef typename PlanarEmbedding::value_type::const_iterator edge_permutation_iterator_t;
71 Операция — typedef typename graph_traits< Graph >::vertices_size_type v_size_t;
72 Операция — typedef std::vector< vertex_t > vertex_vector_t;
73 Операция — typedef std::vector< v_size_t > vsize_vector_t;
74 Операция — typedef std::vector< bool > bool_vector_t;
75 Операция — typedef boost::iterator_property_map< typename vertex_vector_t::iterator, VertexIndexMap > vertex_to_vertex_map_t;
78 Операция — typedef boost::iterator_property_map< typename vsize_vector_t::iterator, VertexIndexMap > vertex_to_vsize_map_t;
81 Операция — typedef boost::iterator_property_map< typename bool_vector_t::iterator, VertexIndexMap > vertex_to_bool_map_t;
85 Объявляет — vertex_vector_t left_vector( num_vertices(g), graph_traits< Graph >::null_vertex());
87 Объявляет — vertex_vector_t right_vector( num_vertices(g), graph_traits< Graph >::null_vertex());
89 Объявляет — vsize_vector_t seen_as_right_vector(num_vertices(g), 0);
90 Объявляет — vsize_vector_t seen_vector(num_vertices(g), 0);
91 Объявляет — vsize_vector_t delta_x_vector(num_vertices(g), 0);
92 Объявляет — vsize_vector_t y_vector(num_vertices(g));
93 Объявляет — vsize_vector_t x_vector(num_vertices(g), 0);
94 Объявляет — bool_vector_t installed_vector(num_vertices(g), false);
96 Объявляет — vertex_to_vertex_map_t left(left_vector.begin(), vm);
97 Объявляет — vertex_to_vertex_map_t right(right_vector.begin(), vm);
98 Объявляет — vertex_to_vsize_map_t seen_as_right(seen_as_right_vector.begin(), vm);
99 Объявляет — vertex_to_vsize_map_t seen(seen_vector.begin(), vm);
100 Объявляет — vertex_to_vsize_map_t delta_x(delta_x_vector.begin(), vm);
101 Объявляет — vertex_to_vsize_map_t y(y_vector.begin(), vm);
102 Объявляет — vertex_to_vsize_map_t x(x_vector.begin(), vm);
103 Объявляет — vertex_to_bool_map_t installed(installed_vector.begin(), vm);
105 Объявляет — v_size_t timestamp = 1;
106 Объявляет — vertex_vector_t installed_neighbors;
108 Объявляет — ForwardIterator itr = ordering_begin;
109 Объявляет — vertex_t v1 = *itr;
110 Операция — ++itr
111 Объявляет — vertex_t v2 = *itr;
112 Операция — ++itr
113 Объявляет — vertex_t v3 = *itr;
114 Операция — ++itr
116 Записывает в delta_x[v2] значение 1
117 Записывает в delta_x[v3] значение 1
119 Записывает в y[v1] значение 0
120 Записывает в y[v2] значение 0
121 Записывает в y[v3] значение 1
123 Записывает в right[v1] значение v3
124 Записывает в right[v3] значение v2
126 Записывает в installed[v1] значение installed[v2] = installed[v3] = true
128 Цикл — for (ForwardIterator itr_end = ordering_end; itr != itr_end; ++itr)
130   Объявляет — vertex_t v = *itr;
139   Объявляет — vertex_t leftmost = graph_traits< Graph >::null_vertex();
140   Объявляет — vertex_t rightmost = graph_traits< Graph >::null_vertex();
142   Вызывает installed_neighbors.clear()
144   Объявляет — vertex_t prev_vertex = graph_traits< Graph >::null_vertex();
145   Объявляет — edge_permutation_iterator_t pi, pi_end;
146   Записывает в pi_end значение embedding[v].end()
147   Цикл — for (pi = embedding[v].begin(); pi != pi_end; ++pi)
149     Объявляет — vertex_t curr_vertex = source(*pi, g) == v ? target(*pi, g) : source(*pi, g);
153     Если (curr_vertex == v || curr_vertex == prev_vertex)
154       Переходит к следующей итерации — continue;
156     Если (installed[curr_vertex])
158       Записывает в seen[curr_vertex] значение timestamp
160       Если (right[curr_vertex] != graph_traits< Graph >::null_vertex())
162         Записывает в seen_as_right[right[curr_vertex]] значение timestamp
164       Вызывает installed_neighbors.push_back(curr_vertex)
167     Записывает в prev_vertex значение curr_vertex
170   Объявляет — typename vertex_vector_t::iterator vi, vi_end;
171   Записывает в vi_end значение installed_neighbors.end()
172   Цикл — for (vi = installed_neighbors.begin(); vi != vi_end; ++vi)
174     Если (right[*vi] == graph_traits< Graph >::null_vertex() || seen[right[*vi]] != timestamp)
176       Записывает в rightmost значение *vi
177     Если (seen_as_right[*vi] != timestamp)
178       Записывает в leftmost значение *vi
181   Операция — ++timestamp
184   Операция — ++delta_x[right[leftmost]]
185   Операция — ++delta_x[rightmost]
188   Объявляет — std::size_t delta_p_q = 0;
189   Объявляет — vertex_t stopping_vertex = right[rightmost];
190   Цикл — for (vertex_t temp = right[leftmost]; temp != stopping_vertex; temp = right[temp])
193     Обновляет delta_p_q операцией += с delta_x[temp]
196   Записывает в delta_x[v] значение ((y[rightmost] + delta_p_q) - y[leftmost]) / 2
197   Записывает в y[v] значение y[leftmost] + delta_x[v]
198   Записывает в delta_x[rightmost] значение delta_p_q - delta_x[v]
200   Объявляет — bool leftmost_and_rightmost_adjacent = right[leftmost] == rightmost;
201   Если (!leftmost_and_rightmost_adjacent)
202     Обновляет delta_x[right[leftmost]] операцией -= с delta_x[v]
205   Если (!leftmost_and_rightmost_adjacent)
207     Записывает в left[v] значение right[leftmost]
208     Объявляет — vertex_t next_to_rightmost;
209     Цикл — for (vertex_t temp = leftmost; temp != rightmost; temp = right[temp])
212       Записывает в next_to_rightmost значение temp
215     Записывает в right[next_to_rightmost] значение graph_traits< Graph >::null_vertex()
217   Иначе
219     Записывает в left[v] значение graph_traits< Graph >::null_vertex()
222   Записывает в right[leftmost] значение v
223   Записывает в right[v] значение rightmost
224   Записывает в installed[v] значение true
227 Вызывает graph::detail::accumulate_offsets( *ordering_begin, 0, g, x, delta_x, left, right)
230 Объявляет — vertex_iterator_t vi, vi_end;
231 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
233   Объявляет — vertex_t v(*vi);
234   Записывает в drawing[v].x значение x[v]
235   Записывает в drawing[v].y значение y[v]
```

<a id="sym-1659990"></a>

## boost::chrobak_payne_straight_line_drawing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/chrobak_payne_drawing.hpp, строка 241 · function

```
void boost::chrobak_payne_straight_line_drawing(const Graph & g,PlanarEmbedding embedding,ForwardIterator ord_begin,ForwardIterator ord_end,GridPositionMap drawing)
```

AST · строки 241–247

```
245 Вызывает chrobak_payne_straight_line_drawing( g, embedding, ord_begin, ord_end, drawing, get(vertex_index, g))
```

<a id="sym-1659991"></a>

## boost::circle_graph_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/circle_layout.hpp, строка 33 · function

```
void boost::circle_graph_layout(const VertexListGraph & g,PositionMap position,Radius radius)
```

AST · строки 33–58

```
36 Вызывает BOOST_STATIC_ASSERT( property_traits< PositionMap >::value_type::dimensions >= 2)
38 Объявляет — const double pi = boost::math::constants::pi< double >();
40 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
41   Объявляет — using std::cos;
42   Объявляет — using std::sin;
45 Операция — typedef typename graph_traits< VertexListGraph >::vertices_size_type vertices_size_type;
48 Объявляет — vertices_size_type n = num_vertices(g);
50 Объявляет — vertices_size_type i = 0;
51 Объявляет — double two_pi_over_n = 2. * pi / n;
52 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, VertexListGraph)
```

<a id="sym-1659992"></a>

## boost::closeness_measure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 25 · function

```
result_type boost::closeness_measure::operator ()(distance_type d,const Graph &)
```

AST · строки 25–33

```
27 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< DistanceType >))
28 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< ResultType >))
29 Вызывает BOOST_CONCEPT_ASSERT((AdaptableUnaryFunctionConcept< Reciprocal, ResultType, ResultType >))
31 Возвращает (d == base_type::infinite_distance()) ? base_type::zero_result() : rec(result_type(d))
```

<a id="sym-1659993"></a>

## boost::measure_closeness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 41 · function

```
closeness_measure<Graph,typename property_traits<DistanceMap>::value_type,double,detail::reciprocal<double>> boost::measure_closeness(const Graph &,DistanceMap)
```

AST · строки 41–46

```
43 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
44 Возвращает closeness_measure< Graph, Distance, double, detail::reciprocal< double > >()
```

<a id="sym-1659994"></a>

## boost::measure_closeness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 52 · function

```
closeness_measure<Graph,typename property_traits<DistanceMap>::value_type,T,detail::reciprocal<T>> boost::measure_closeness(const Graph &,DistanceMap)
```

AST · строки 52–56

```
54 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
55 Возвращает closeness_measure< Graph, Distance, T, detail::reciprocal< T > >()
```

<a id="sym-1659995"></a>

## boost::measure_closeness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 62 · function

```
closeness_measure<Graph,typename property_traits<DistanceMap>::value_type,T,Reciprocal> boost::measure_closeness(const Graph &,DistanceMap)
```

AST · строки 62–66

```
64 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
65 Возвращает closeness_measure< Graph, Distance, T, Reciprocal >()
```

<a id="sym-1659996"></a>

## boost::closeness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 70 · function

```
Measure::result_type boost::closeness_centrality(const Graph & g,DistanceMap dist,Measure measure,Combinator combine)
```

AST · строки 70–82

```
73 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
74 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
75 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< DistanceMap, Vertex >))
76 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
77 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< Distance >))
78 Вызывает BOOST_CONCEPT_ASSERT((DistanceMeasureConcept< Measure, Graph >))
80 Объявляет — Distance n = detail::combine_distances(g, dist, combine, Distance(0));
81 Возвращает measure(n, g)
```

<a id="sym-1659997"></a>

## boost::closeness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 85 · function

```
Measure::result_type boost::closeness_centrality(const Graph & g,DistanceMap dist,Measure measure)
```

AST · строки 85–94

```
88 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
89 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
90 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< DistanceMap, Vertex >))
91 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
93 Возвращает closeness_centrality(g, dist, measure, std::plus< Distance >())
```

<a id="sym-1659998"></a>

## boost::closeness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 97 · function

```
double boost::closeness_centrality(const Graph & g,DistanceMap dist)
```

AST · строки 97–100

```
99 Возвращает closeness_centrality(g, dist, measure_closeness(g, dist))
```

<a id="sym-1659999"></a>

## boost::closeness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 103 · function

```
T boost::closeness_centrality(const Graph & g,DistanceMap dist)
```

AST · строки 103–106

```
105 Возвращает closeness_centrality(g, dist, measure_closeness< T >(g, dist))
```

<a id="sym-1660000"></a>

## boost::all_closeness_centralities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 110 · function

```
void boost::all_closeness_centralities(const Graph & g,DistanceMatrixMap dist,CentralityMap cent,Measure measure)
```

AST · строки 110–130

```
113 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
114 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
115 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< DistanceMatrixMap, Vertex >))
117 Операция — typedef typename property_traits< DistanceMatrixMap >::value_type DistanceMap;
119 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< DistanceMap, Vertex >))
120 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< CentralityMap, Vertex >))
121 Операция — typedef typename property_traits< CentralityMap >::value_type Centrality;
123 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
124 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
126   Объявляет — DistanceMap dm = get(dist, *i);
127   Объявляет — Centrality c = closeness_centrality(g, dm, measure);
128   Вызывает put(cent, *i, c)
```

