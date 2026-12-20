# Записи 1658001–1659000

[По модулям](README.md) · [Предыдущий том](symbols-1658.md) · [Следующий том](symbols-1660.md)

<a id="sym-1658001"></a>

## boost::gil::RandomAccess2DImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 223 · function

```
void boost::gil::RandomAccess2DImageViewConcept::constraints()
```

AST · строки 223–265

```
225 Вызывает gil_function_requires<RandomAccessNDImageViewConcept<View>>()
226 Операция — static_assert(View::num_dimensions == 2, "");
229 Вызывает gil_function_requires<RandomAccess2DLocatorConcept<typename View::locator>>()
231 Операция — using dynamic_x_step_t = typename dynamic_x_step_type<View>::type;
232 Операция — using dynamic_y_step_t = typename dynamic_y_step_type<View>::type;
233 Операция — using transposed_t = typename transposed_type<View>::type;
234 Операция — using x_iterator = typename View::x_iterator;
235 Операция — using y_iterator = typename View::y_iterator;
236 Операция — using x_coord_t = typename View::x_coord_t;
237 Операция — using y_coord_t = typename View::y_coord_t;
238 Операция — using xy_locator = typename View::xy_locator;
240 Объявляет — x_coord_t xd = 0;
240 Вызывает ignore_unused_variable_warning(xd)
241 Объявляет — y_coord_t yd = 0;
241 Вызывает ignore_unused_variable_warning(yd)
242 Объявляет — x_iterator xit;
243 Объявляет — y_iterator yit;
244 Объявляет — typename View::point_t d;
246 Вызывает View(xd, yd, xy_locator())
248 Объявляет — xy_locator lc = view.xy_at(xd, yd);
249 Записывает в lc значение view.xy_at(d)
251 Объявляет — typename View::reference r = view(xd, yd);
252 Вызывает ignore_unused_variable_warning(r)
253 Записывает в xd значение view.width()
254 Записывает в yd значение view.height()
256 Записывает в xit значение view.x_at(d)
257 Записывает в xit значение view.x_at(xd,yd)
258 Записывает в xit значение view.row_begin(xd)
259 Записывает в xit значение view.row_end(xd)
261 Записывает в yit значение view.y_at(d)
262 Записывает в yit значение view.y_at(xd,yd)
263 Записывает в yit значение view.col_begin(xd)
264 Записывает в yit значение view.col_end(xd)
```

<a id="sym-1658002"></a>

## boost::gil::CollectionImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 276 · function

```
void boost::gil::CollectionImageViewConcept::constraints()
```

AST · строки 276–303

```
278 Операция — using value_type = typename View::value_type;
279 Операция — using iterator = typename View::iterator;
280 Операция — using const_iterator = typename View::const_iterator;
281 Операция — using reference = typename View::reference;
282 Операция — using const_reference = typename View::const_reference;
283 Операция — using pointer = typename View::pointer;
284 Операция — using difference_type = typename View::difference_type;
285 Операция — using size_type= typename View::size_type;
287 Объявляет — iterator i;
288 Записывает в i значение view1.begin()
289 Записывает в i значение view2.end()
291 Объявляет — const_iterator ci;
292 Записывает в ci значение view1.begin()
293 Записывает в ci значение view2.end()
295 Объявляет — size_type s;
296 Записывает в s значение view1.size()
297 Записывает в s значение view2.size()
298 Вызывает ignore_unused_variable_warning(s)
300 Вызывает view1.empty()
302 Вызывает view1.swap(view2)
```

<a id="sym-1658003"></a>

## boost::gil::ForwardCollectionImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 315 · function

```
void boost::gil::ForwardCollectionImageViewConcept::constraints()
```

AST · строки 315–327

```
317 Вызывает gil_function_requires<CollectionImageViewConcept<View>>()
319 Операция — using reference = typename View::reference;
320 Операция — using const_reference = typename View::const_reference;
322 Объявляет — reference r = view.front();
323 Вызывает ignore_unused_variable_warning(r)
325 Объявляет — const_reference cr = view.front();
326 Вызывает ignore_unused_variable_warning(cr)
```

<a id="sym-1658004"></a>

## boost::gil::ReversibleCollectionImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 338 · function

```
void boost::gil::ReversibleCollectionImageViewConcept::constraints()
```

AST · строки 338–355

```
340 Вызывает gil_function_requires<CollectionImageViewConcept<View>>()
342 Операция — using reverse_iterator = typename View::reverse_iterator;
343 Операция — using reference = typename View::reference;
344 Операция — using const_reference = typename View::const_reference;
346 Объявляет — reverse_iterator i;
347 Записывает в i значение view.rbegin()
348 Записывает в i значение view.rend()
350 Объявляет — reference r = view.back();
351 Вызывает ignore_unused_variable_warning(r)
353 Объявляет — const_reference cr = view.back();
354 Вызывает ignore_unused_variable_warning(cr)
```

<a id="sym-1658005"></a>

## boost::gil::ImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 377 · function

```
void boost::gil::ImageViewConcept::constraints()
```

AST · строки 377–388

```
379 Вызывает gil_function_requires<RandomAccess2DImageViewConcept<View>>()
382 Вызывает gil_function_requires<PixelLocatorConcept<typename View::xy_locator>>()
384 Операция — static_assert(std::is_same<typename View::x_coord_t, typename View::y_coord_t>::value, "");
386 Операция — using coord_t = typename View::coord_t;
387 Объявляет — std::size_t num_chan = view.num_channels();
387 Вызывает ignore_unused_variable_warning(num_chan)
```

<a id="sym-1658006"></a>

## boost::gil::detail::RandomAccessNDImageViewIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 398 · function

```
void boost::gil::detail::RandomAccessNDImageViewIsMutableConcept::constraints()
```

AST · строки 398–429

```
400 Вызывает gil_function_requires<detail::RandomAccessNDLocatorIsMutableConcept<typename View::locator>>()
402 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept<typename View::iterator>>()
404 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept < typename View::reverse_iterator >>()
409 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept < typename View::template axis<0>::iterator >>()
414 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept < typename View::template axis<View::num_dimensions - 1>::iterator >>()
419 Объявляет — typename View::difference_type diff;
420 Вызывает initialize_it(diff)
421 Вызывает ignore_unused_variable_warning(diff)
423 Объявляет — typename View::point_t pt;
424 Объявляет — typename View::value_type v;
425 Вызывает initialize_it(v)
427 Записывает в view[diff] значение v
428 Записывает в view(pt) значение v
```

<a id="sym-1658007"></a>

## boost::gil::detail::RandomAccess2DImageViewIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 437 · function

```
void boost::gil::detail::RandomAccess2DImageViewIsMutableConcept::constraints()
```

AST · строки 437–444

```
439 Вызывает gil_function_requires<detail::RandomAccessNDImageViewIsMutableConcept<View>>()
440 Объявляет — typename View::x_coord_t xd = 0;
440 Вызывает ignore_unused_variable_warning(xd)
441 Объявляет — typename View::y_coord_t yd = 0;
441 Вызывает ignore_unused_variable_warning(yd)
442 Объявляет — typename View::value_type v;
442 Вызывает initialize_it(v)
443 Записывает в view(xd, yd) значение v
```

<a id="sym-1658008"></a>

## boost::gil::detail::PixelImageViewIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 452 · function

```
void boost::gil::detail::PixelImageViewIsMutableConcept::constraints()
```

AST · строки 452–455

```
454 Вызывает gil_function_requires<detail::RandomAccess2DImageViewIsMutableConcept<View>>()
```

<a id="sym-1658009"></a>

## boost::gil::MutableRandomAccessNDImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 472 · function

```
void boost::gil::MutableRandomAccessNDImageViewConcept::constraints()
```

AST · строки 472–476

```
474 Вызывает gil_function_requires<RandomAccessNDImageViewConcept<View>>()
475 Вызывает gil_function_requires<detail::RandomAccessNDImageViewIsMutableConcept<View>>()
```

<a id="sym-1658010"></a>

## boost::gil::MutableRandomAccess2DImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 489 · function

```
void boost::gil::MutableRandomAccess2DImageViewConcept::constraints()
```

AST · строки 489–493

```
491 Вызывает gil_function_requires<RandomAccess2DImageViewConcept<View>>()
492 Вызывает gil_function_requires<detail::RandomAccess2DImageViewIsMutableConcept<View>>()
```

<a id="sym-1658011"></a>

## boost::gil::MutableImageViewConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 506 · function

```
void boost::gil::MutableImageViewConcept::constraints()
```

AST · строки 506–510

```
508 Вызывает gil_function_requires<ImageViewConcept<View>>()
509 Вызывает gil_function_requires<detail::PixelImageViewIsMutableConcept<View>>()
```

<a id="sym-1658012"></a>

## boost::gil::ViewsCompatibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/image_view.hpp, строка 541 · function

```
void boost::gil::ViewsCompatibleConcept::constraints()
```

AST · строки 541–544

```
543 Операция — static_assert(views_are_compatible<V1, V2>::value, "");
```

<a id="sym-1658013"></a>

## boost::gil::PixelConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 65 · function

```
void boost::gil::PixelConcept::constraints()
```

AST · строки 65–89

```
67 Вызывает gil_function_requires<ColorBaseConcept<P>>()
68 Вызывает gil_function_requires<PixelBasedConcept<P>>()
70 Операция — static_assert(is_pixel<P>::value, "");
71 Объявляет — static const bool is_mutable = P::is_mutable;
72 Вызывает ignore_unused_variable_warning(is_mutable)
74 Операция — using value_type = typename P::value_type;
78 Операция — using reference = typename P::reference;
79 Вызывает gil_function_requires<PixelConcept < typename detail::remove_const_and_reference<reference>::type >>()
84 Операция — using const_reference = typename P::const_reference;
85 Вызывает gil_function_requires<PixelConcept < typename detail::remove_const_and_reference<const_reference>::type >>()
```

<a id="sym-1658014"></a>

## boost::gil::MutablePixelConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 103 · function

```
void boost::gil::MutablePixelConcept::constraints()
```

AST · строки 103–107

```
105 Вызывает gil_function_requires<PixelConcept<P>>()
106 Операция — static_assert(P::is_mutable, "");
```

<a id="sym-1658015"></a>

## boost::gil::HomogeneousPixelConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 125 · function

```
void boost::gil::HomogeneousPixelConcept::constraints()
```

AST · строки 125–131

```
127 Вызывает gil_function_requires<PixelConcept<P>>()
128 Вызывает gil_function_requires<HomogeneousColorBaseConcept<P>>()
129 Вызывает gil_function_requires<HomogeneousPixelBasedConcept<P>>()
130 Операция — p[0]
```

<a id="sym-1658016"></a>

## boost::gil::MutableHomogeneousPixelConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 150 · function

```
void boost::gil::MutableHomogeneousPixelConcept::constraints()
```

AST · строки 150–156

```
152 Вызывает gil_function_requires<HomogeneousPixelConcept<P>>()
153 Вызывает gil_function_requires<MutableHomogeneousColorBaseConcept<P>>()
154 Записывает в p[0] значение v
155 Записывает в v значение p[0]
```

<a id="sym-1658017"></a>

## boost::gil::PixelValueConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 172 · function

```
void boost::gil::PixelValueConcept::constraints()
```

AST · строки 172–176

```
174 Вызывает gil_function_requires<PixelConcept<P>>()
175 Вызывает gil_function_requires<Regular<P>>()
```

<a id="sym-1658018"></a>

## boost::gil::HomogeneousPixelValueConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 190 · function

```
void boost::gil::HomogeneousPixelValueConcept::constraints()
```

AST · строки 190–195

```
192 Вызывает gil_function_requires<HomogeneousPixelConcept<P>>()
193 Вызывает gil_function_requires<Regular<P>>()
194 Операция — static_assert(std::is_same<P, typename P::value_type>::value, "");
```

<a id="sym-1658019"></a>

## boost::gil::PixelsCompatibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 258 · function

```
void boost::gil::PixelsCompatibleConcept::constraints()
```

AST · строки 258–261

```
260 Операция — static_assert(pixels_are_compatible<P1, P2>::value, "");
```

<a id="sym-1658020"></a>

## boost::gil::PixelConvertibleConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel.hpp, строка 279 · function

```
void boost::gil::PixelConvertibleConcept::constraints()
```

AST · строки 279–284

```
281 Вызывает gil_function_requires<PixelConcept<SrcP>>()
282 Вызывает gil_function_requires<MutablePixelConcept<DstP>>()
283 Вызывает color_convert(src, dst)
```

<a id="sym-1658021"></a>

## boost::gil::PixelBasedConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_based.hpp, строка 55 · function

```
void boost::gil::PixelBasedConcept::constraints()
```

AST · строки 55–69

```
57 Операция — using color_space_t = typename color_space_type<P>::type;
58 Вызывает gil_function_requires<ColorSpaceConcept<color_space_t>>()
60 Операция — using channel_mapping_t = typename channel_mapping_type<P>::type ;
61 Вызывает gil_function_requires<ChannelMappingConcept<channel_mapping_t>>()
63 Объявляет — static const bool planar = is_planar<P>::value;
64 Вызывает ignore_unused_variable_warning(planar)
67 Объявляет — static const std::size_t nc = num_channels<P>::value;
68 Вызывает ignore_unused_variable_warning(nc)
```

<a id="sym-1658022"></a>

## boost::gil::HomogeneousPixelBasedConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_based.hpp, строка 85 · function

```
void boost::gil::HomogeneousPixelBasedConcept::constraints()
```

AST · строки 85–91

```
87 Вызывает gil_function_requires<PixelBasedConcept<P>>()
89 Операция — using channel_t = typename channel_type<P>::type;
90 Вызывает gil_function_requires<ChannelConcept<channel_t>>()
```

<a id="sym-1658023"></a>

## boost::gil::PixelDereferenceAdaptorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_dereference.hpp, строка 55 · function

```
void boost::gil::PixelDereferenceAdaptorConcept::constraints()
```

AST · строки 55–87

```
57 Вызывает gil_function_requires < boost::UnaryFunctionConcept < D, typename detail::remove_const_and_reference<typename D::result_type>::type, typename D::argument_type > >()
66 Вызывает gil_function_requires<boost::DefaultConstructibleConcept<D>>()
67 Вызывает gil_function_requires<boost::CopyConstructibleConcept<D>>()
68 Вызывает gil_function_requires<boost::AssignableConcept<D>>()
70 Вызывает gil_function_requires<PixelConcept < typename detail::remove_const_and_reference<typename D::result_type>::type >>()
75 Операция — using const_t = typename D::const_t;
76 Вызывает gil_function_requires<PixelDereferenceAdaptorConcept<const_t>>()
78 Операция — using value_type = typename D::value_type;
79 Вызывает gil_function_requires<PixelValueConcept<value_type>>()
82 Операция — using reference = typename D::reference;
83 Операция — using const_reference = typename D::const_reference;
85 Объявляет — bool const is_mutable = D::is_mutable;
86 Вызывает ignore_unused_variable_warning(is_mutable)
```

<a id="sym-1658024"></a>

## boost::gil::PixelDereferenceAdaptorArchetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_dereference.hpp, строка 102 · function

```
P boost::gil::PixelDereferenceAdaptorArchetype::operator ()(P) const
```

AST · строки 102–102

```
102 Выбрасывает исключение — throw;
```

<a id="sym-1658025"></a>

## boost::gil::detail::ForwardIteratorIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 52 · function

```
void boost::gil::detail::ForwardIteratorIsMutableConcept::constraints()
```

AST · строки 52–56

```
54 Объявляет — auto const tmp = *i;
55 Записывает в *i++ значение tmp
```

<a id="sym-1658026"></a>

## boost::gil::detail::BidirectionalIteratorIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 64 · function

```
void boost::gil::detail::BidirectionalIteratorIsMutableConcept::constraints()
```

AST · строки 64–69

```
66 Вызывает gil_function_requires< ForwardIteratorIsMutableConcept<TT>>()
67 Объявляет — auto const tmp = *i;
68 Записывает в *i-- значение tmp
```

<a id="sym-1658027"></a>

## boost::gil::detail::RandomAccessIteratorIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 77 · function

```
void boost::gil::detail::RandomAccessIteratorIsMutableConcept::constraints()
```

AST · строки 77–84

```
79 Вызывает gil_function_requires<BidirectionalIteratorIsMutableConcept<TT>>()
81 Объявляет — typename std::iterator_traits<TT>::difference_type n = 0;
82 Вызывает ignore_unused_variable_warning(n)
83 Записывает в i[n] значение *i
```

<a id="sym-1658028"></a>

## boost::gil::detail::RandomAccessIteratorIsMemoryBasedConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 93 · function

```
void boost::gil::detail::RandomAccessIteratorIsMemoryBasedConcept::constraints()
```

AST · строки 93–104

```
95 Объявляет — std::ptrdiff_t bs = memunit_step(it);
96 Вызывает ignore_unused_variable_warning(bs)
98 Записывает в it значение memunit_advanced(it, 3)
99 Объявляет — std::ptrdiff_t bd = memunit_distance(it, it);
100 Вызывает ignore_unused_variable_warning(bd)
102 Вызывает memunit_advance(it,3)
```

<a id="sym-1658029"></a>

## boost::gil::detail::PixelIteratorIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 112 · function

```
void boost::gil::detail::PixelIteratorIsMutableConcept::constraints()
```

AST · строки 112–122

```
114 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept<Iterator>>()
116 Операция — using ref_t = typename std::remove_reference < typename std::iterator_traits<Iterator>::reference >::type;
120 Операция — using channel_t = typename element_type<ref_t>::type;
121 Вызывает gil_function_requires<detail::ChannelIsMutableConcept<channel_t>>()
```

<a id="sym-1658030"></a>

## boost::gil::HasTransposedTypeConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 139 · function

```
void boost::gil::HasTransposedTypeConcept::constraints()
```

AST · строки 139–143

```
141 Операция — using type = typename transposed_type<T>::type;
142 Вызывает ignore_unused_variable_warning(type{})
```

<a id="sym-1658031"></a>

## boost::gil::PixelIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 172 · function

```
void boost::gil::PixelIteratorConcept::constraints()
```

AST с фрагментами · строки 172–189

```
174 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<Iterator>>()
175 Вызывает gil_function_requires<PixelBasedConcept<Iterator>>()
177 Операция — using value_type = typename std::iterator_traits<Iterator>::value_type;
178 Вызывает gil_function_requires<PixelValueConcept<value_type>>()
180 Операция — using const_t = typename const_iterator_type<Iterator>::type;
181 Объявляет — static bool const is_mutable = iterator_is_mutable<Iterator>::value;
182 Вызывает ignore_unused_variable_warning(is_mutable)
185 Объявляет — const_t const_it(it);
186 Вызывает ignore_unused_variable_warning(const_it)
188 Фрагмент с неоднозначным синтаксисом — check_base(typename is_iterator_adaptor<Iterator>::type())
188 Операция — ;
```

<a id="sym-1658032"></a>

## boost::gil::PixelIteratorConcept::check_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 191 · function

```
void boost::gil::PixelIteratorConcept::check_base(std::false_type)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1658033"></a>

## boost::gil::PixelIteratorConcept::check_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 193 · function

```
void boost::gil::PixelIteratorConcept::check_base(std::true_type)
```

AST · строки 193–197

```
195 Операция — using base_t = typename iterator_adaptor_get_base<Iterator>::type;
196 Вызывает gil_function_requires<PixelIteratorConcept<base_t>>()
```

<a id="sym-1658034"></a>

## boost::gil::MutablePixelIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 211 · function

```
void boost::gil::MutablePixelIteratorConcept::constraints()
```

AST · строки 211–215

```
213 Вызывает gil_function_requires<PixelIteratorConcept<Iterator>>()
214 Вызывает gil_function_requires<detail::PixelIteratorIsMutableConcept<Iterator>>()
```

<a id="sym-1658035"></a>

## boost::gil::MemoryBasedIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 238 · function

```
void boost::gil::MemoryBasedIteratorConcept::constraints()
```

AST · строки 238–242

```
240 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<Iterator>>()
241 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMemoryBasedConcept<Iterator>>()
```

<a id="sym-1658036"></a>

## boost::gil::StepIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 259 · function

```
void boost::gil::StepIteratorConcept::constraints()
```

AST · строки 259–263

```
261 Вызывает gil_function_requires<boost_concepts::ForwardTraversalConcept<Iterator>>()
262 Вызывает it.set_step(0)
```

<a id="sym-1658037"></a>

## boost::gil::MutableStepIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 277 · function

```
void boost::gil::MutableStepIteratorConcept::constraints()
```

AST · строки 277–281

```
279 Вызывает gil_function_requires<StepIteratorConcept<Iterator>>()
280 Вызывает gil_function_requires<detail::ForwardIteratorIsMutableConcept<Iterator>>()
```

<a id="sym-1658038"></a>

## boost::gil::IteratorAdaptorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 319 · function

```
void boost::gil::IteratorAdaptorConcept::constraints()
```

AST · строки 319–331

```
321 Вызывает gil_function_requires<boost_concepts::ForwardTraversalConcept<Iterator>>()
323 Операция — using base_t = typename iterator_adaptor_get_base<Iterator>::type;
324 Вызывает gil_function_requires<boost_concepts::ForwardTraversalConcept<base_t>>()
326 Операция — static_assert(is_iterator_adaptor<Iterator>::value, "");
327 Операция — using rebind_t = typename iterator_adaptor_rebind<Iterator, void*>::type;
329 Объявляет — base_t base = it.base();
330 Вызывает ignore_unused_variable_warning(base)
```

<a id="sym-1658039"></a>

## boost::gil::MutableIteratorAdaptorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_iterator.hpp, строка 344 · function

```
void boost::gil::MutableIteratorAdaptorConcept::constraints()
```

AST · строки 344–348

```
346 Вызывает gil_function_requires<IteratorAdaptorConcept<Iterator>>()
347 Вызывает gil_function_requires<detail::ForwardIteratorIsMutableConcept<Iterator>>()
```

<a id="sym-1658040"></a>

## boost::gil::RandomAccessNDLocatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 106 · function

```
void boost::gil::RandomAccessNDLocatorConcept::constraints()
```

AST · строки 106–176

```
108 Вызывает gil_function_requires<Regular<Loc>>()
112 Операция — using value_type = typename Loc::value_type;
113 Вызывает ignore_unused_variable_warning(value_type{})
116 Операция — using reference = typename Loc::reference;
120 Операция — using difference_type = typename Loc::difference_type;
121 Вызывает ignore_unused_variable_warning(difference_type{})
124 Операция — using cached_location_t = typename Loc::cached_location_t;
125 Вызывает ignore_unused_variable_warning(cached_location_t{})
128 Операция — using const_t = typename Loc::const_t;
129 Вызывает ignore_unused_variable_warning(const_t{})
132 Операция — using point_t = typename Loc::point_t;
133 Вызывает ignore_unused_variable_warning(point_t{})
135 Объявляет — static std::size_t const N = Loc::num_dimensions;
135 Вызывает ignore_unused_variable_warning(N)
137 Операция — using first_it_type = typename Loc::template axis<0>::iterator;
138 Операция — using last_it_type = typename Loc::template axis<N-1>::iterator;
139 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<first_it_type>>()
140 Вызывает gil_function_requires<boost_concepts::RandomAccessTraversalConcept<last_it_type>>()
144 Вызывает gil_function_requires<PointNDConcept<point_t>>()
145 Операция — static_assert(point_t::num_dimensions == N, "");
146 Операция — static_assert(std::is_same < typename std::iterator_traits<first_it_type>::difference_type, typename point_t::template axis<0>::coord_t >::value, "");
151 Операция — static_assert(std::is_same < typename std::iterator_traits<last_it_type>::difference_type, typename point_t::template axis<N-1>::coord_t >::value, "");
157 Объявляет — difference_type d;
158 Обновляет loc операцией += с d
159 Обновляет loc операцией -= с d
160 Записывает в loc значение loc + d
161 Записывает в loc значение loc - d
162 Объявляет — reference r1 = loc[d];
162 Вызывает ignore_unused_variable_warning(r1)
163 Объявляет — reference r2 = *loc;
163 Вызывает ignore_unused_variable_warning(r2)
164 Объявляет — cached_location_t cl = loc.cache_location(d);
164 Вызывает ignore_unused_variable_warning(cl)
165 Объявляет — reference r3 = loc[d];
165 Вызывает ignore_unused_variable_warning(r3)
167 Объявляет — first_it_type fi = loc.template axis_iterator<0>();
168 Записывает в fi значение loc.template axis_iterator<0>(d)
169 Объявляет — last_it_type li = loc.template axis_iterator<N-1>();
170 Записывает в li значение loc.template axis_iterator<N-1>(d)
172 Операция — using deref_t = PixelDereferenceAdaptorArchetype<typename Loc::value_type>;
173 Операция — using dtype = typename Loc::template add_deref<deref_t>::type;
```

<a id="sym-1658041"></a>

## boost::gil::RandomAccess2DLocatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 223 · function

```
void boost::gil::RandomAccess2DLocatorConcept::constraints()
```

AST · строки 223–273

```
225 Вызывает gil_function_requires<RandomAccessNDLocatorConcept<Loc>>()
226 Операция — static_assert(Loc::num_dimensions == 2, "");
228 Операция — using dynamic_x_step_t = typename dynamic_x_step_type<Loc>::type;
229 Операция — using dynamic_y_step_t = typename dynamic_y_step_type<Loc>::type;
230 Операция — using transposed_t = typename transposed_type<Loc>::type;
232 Операция — using cached_location_t = typename Loc::cached_location_t;
233 Вызывает gil_function_requires<Point2DConcept<typename Loc::point_t>>()
235 Операция — using x_iterator = typename Loc::x_iterator;
236 Операция — using y_iterator = typename Loc::y_iterator;
237 Операция — using x_coord_t = typename Loc::x_coord_t;
238 Операция — using y_coord_t = typename Loc::y_coord_t;
240 Объявляет — x_coord_t xd = 0;
240 Вызывает ignore_unused_variable_warning(xd)
241 Объявляет — y_coord_t yd = 0;
241 Вызывает ignore_unused_variable_warning(yd)
243 Объявляет — typename Loc::difference_type d;
244 Объявляет — typename Loc::reference r=loc(xd,yd);
244 Вызывает ignore_unused_variable_warning(r)
246 Объявляет — dynamic_x_step_t loc2(dynamic_x_step_t(), yd);
247 Объявляет — dynamic_x_step_t loc3(dynamic_x_step_t(), xd, yd);
249 Операция — using dynamic_xy_step_transposed_t = typename dynamic_y_step_type < typename dynamic_x_step_type<transposed_t>::type >::type;
253 Объявляет — dynamic_xy_step_transposed_t loc4(loc, xd,yd,true);
255 Объявляет — bool is_contiguous = loc.is_1d_traversable(xd);
256 Вызывает ignore_unused_variable_warning(is_contiguous)
258 Вызывает loc.y_distance_to(loc, xd)
260 Записывает в loc значение loc.xy_at(d)
261 Записывает в loc значение loc.xy_at(xd, yd)
263 Объявляет — x_iterator xit = loc.x_at(d);
264 Записывает в xit значение loc.x_at(xd, yd)
265 Записывает в xit значение loc.x()
267 Объявляет — y_iterator yit = loc.y_at(d);
268 Записывает в yit значение loc.y_at(xd, yd)
269 Записывает в yit значение loc.y()
271 Объявляет — cached_location_t cl = loc.cache_location(xd, yd);
272 Вызывает ignore_unused_variable_warning(cl)
```

<a id="sym-1658042"></a>

## boost::gil::PixelLocatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 293 · function

```
void boost::gil::PixelLocatorConcept::constraints()
```

AST · строки 293–300

```
295 Вызывает gil_function_requires<RandomAccess2DLocatorConcept<Loc>>()
296 Вызывает gil_function_requires<PixelIteratorConcept<typename Loc::x_iterator>>()
297 Вызывает gil_function_requires<PixelIteratorConcept<typename Loc::y_iterator>>()
298 Операция — using coord_t = typename Loc::coord_t;
299 Операция — static_assert(std::is_same<typename Loc::x_coord_t, typename Loc::y_coord_t>::value, "");
```

<a id="sym-1658043"></a>

## boost::gil::detail::RandomAccessNDLocatorIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 310 · function

```
void boost::gil::detail::RandomAccessNDLocatorIsMutableConcept::constraints()
```

AST · строки 310–327

```
312 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept < typename Loc::template axis<0>::iterator >>()
316 Вызывает gil_function_requires<detail::RandomAccessIteratorIsMutableConcept < typename Loc::template axis<Loc::num_dimensions-1>::iterator >>()
321 Объявляет — typename Loc::difference_type d;
321 Вызывает initialize_it(d)
322 Объявляет — typename Loc::value_type v;
322 Вызывает initialize_it(v)
323 Объявляет — typename Loc::cached_location_t cl = loc.cache_location(d);
324 Записывает в *loc значение v
325 Записывает в loc[d] значение v
326 Записывает в loc[cl] значение v
```

<a id="sym-1658044"></a>

## boost::gil::detail::RandomAccess2DLocatorIsMutableConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 335 · function

```
void boost::gil::detail::RandomAccess2DLocatorIsMutableConcept::constraints()
```

AST · строки 335–342

```
337 Вызывает gil_function_requires<detail::RandomAccessNDLocatorIsMutableConcept<Loc>>()
338 Объявляет — typename Loc::x_coord_t xd = 0;
338 Вызывает ignore_unused_variable_warning(xd)
339 Объявляет — typename Loc::y_coord_t yd = 0;
339 Вызывает ignore_unused_variable_warning(yd)
340 Объявляет — typename Loc::value_type v;
340 Вызывает initialize_it(v)
341 Записывает в loc(xd, yd) значение v
```

<a id="sym-1658045"></a>

## boost::gil::MutableRandomAccessNDLocatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 360 · function

```
void boost::gil::MutableRandomAccessNDLocatorConcept::constraints()
```

AST · строки 360–364

```
362 Вызывает gil_function_requires<RandomAccessNDLocatorConcept<Loc>>()
363 Вызывает gil_function_requires<detail::RandomAccessNDLocatorIsMutableConcept<Loc>>()
```

<a id="sym-1658046"></a>

## boost::gil::MutableRandomAccess2DLocatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 377 · function

```
void boost::gil::MutableRandomAccess2DLocatorConcept::constraints()
```

AST · строки 377–381

```
379 Вызывает gil_function_requires<RandomAccess2DLocatorConcept<Loc>>()
380 Вызывает gil_function_requires<detail::RandomAccess2DLocatorIsMutableConcept<Loc>>()
```

<a id="sym-1658047"></a>

## boost::gil::MutablePixelLocatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/pixel_locator.hpp, строка 394 · function

```
void boost::gil::MutablePixelLocatorConcept::constraints()
```

AST · строки 394–398

```
396 Вызывает gil_function_requires<PixelLocatorConcept<Loc>>()
397 Вызывает gil_function_requires<detail::RandomAccess2DLocatorIsMutableConcept<Loc>>()
```

<a id="sym-1658048"></a>

## boost::gil::axis_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/point.hpp, строка 34 · prototype

```
T const & boost::gil::axis_value(point<T> const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1658049"></a>

## boost::gil::axis_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/point.hpp, строка 37 · prototype

```
T & boost::gil::axis_value(point<T> & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1658050"></a>

## boost::gil::PointNDConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/point.hpp, строка 63 · function

```
void boost::gil::PointNDConcept::constraints()
```

AST · строки 63–81

```
65 Вызывает gil_function_requires<Regular<P>>()
67 Операция — using value_type = typename P::value_type;
68 Вызывает ignore_unused_variable_warning(value_type{})
70 Объявляет — static const std::size_t N = P::num_dimensions;
71 Вызывает ignore_unused_variable_warning(N)
72 Операция — using FT = typename P::template axis<0>::coord_t;
73 Операция — using LT = typename P::template axis<N - 1>::coord_t;
74 Объявляет — FT ft = gil::axis_value<0>(point);
75 Записывает в axis_value<0>(point) значение ft
76 Объявляет — LT lt = axis_value<N - 1>(point);
77 Записывает в axis_value<N - 1>(point) значение lt
```

<a id="sym-1658051"></a>

## boost::gil::Point2DConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/concepts/point.hpp, строка 105 · function

```
void boost::gil::Point2DConcept::constraints()
```

AST · строки 105–111

```
107 Вызывает gil_function_requires<PointNDConcept<P>>()
108 Операция — static_assert(P::num_dimensions == 2, "");
109 Записывает в point.x значение point.y
110 Записывает в point[0] значение point[1]
```

<a id="sym-1658052"></a>

## boost::gil::detail::get_identity_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/detail/math.hpp, строка 24 · function

```
detail::kernel_2d<T,Allocator> boost::gil::detail::get_identity_kernel()
```

AST · строки 24–29

```
26 Объявляет — detail::kernel_2d<T, Allocator> kernel(1, 0, 0);
27 Записывает в kernel[0] значение 1
28 Возвращает kernel
```

<a id="sym-1658053"></a>

## boost::gil::planar_devicen_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/device_n.hpp, строка 62 · function

```
type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<2>>>::view_t boost::gil::planar_devicen_view(std::size_t width,std::size_t height,IC c0,IC c1,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 62–67

```
65 Операция — using view_t = typename type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<2>>>::view_t;
66 Возвращает view_t(width, height, typename view_t::locator(typename view_t::x_iterator(c0,c1), rowsize_in_bytes))
```

<a id="sym-1658054"></a>

## boost::gil::planar_devicen_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/device_n.hpp, строка 73 · function

```
type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<3>>>::view_t boost::gil::planar_devicen_view(std::size_t width,std::size_t height,IC c0,IC c1,IC c2,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 73–78

```
76 Операция — using view_t = typename type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<3>>>::view_t;
77 Возвращает view_t(width, height, typename view_t::locator(typename view_t::x_iterator(c0,c1,c2), rowsize_in_bytes))
```

<a id="sym-1658055"></a>

## boost::gil::planar_devicen_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/device_n.hpp, строка 84 · function

```
type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<4>>>::view_t boost::gil::planar_devicen_view(std::size_t width,std::size_t height,IC c0,IC c1,IC c2,IC c3,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 84–89

```
87 Операция — using view_t = typename type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<4>>>::view_t;
88 Возвращает view_t(width, height, typename view_t::locator(typename view_t::x_iterator(c0,c1,c2,c3), rowsize_in_bytes))
```

<a id="sym-1658056"></a>

## boost::gil::planar_devicen_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/device_n.hpp, строка 95 · function

```
type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<5>>>::view_t boost::gil::planar_devicen_view(std::size_t width,std::size_t height,IC c0,IC c1,IC c2,IC c3,IC c4,std::ptrdiff_t rowsize_in_bytes)
```

AST с фрагментами · строки 95–100

```
98 Операция — using view_t = typename type_from_x_iterator<planar_pixel_iterator<IC,devicen_t<5>>>::view_t;
99 Возвращает view_t(width, height, typename view_t::locator(typename view_t::x_iterator(c0,c1,c2,c3,c4), rowsize_in_bytes))
```

<a id="sym-1658057"></a>

## boost::gil::detail::equal_pixels_fn::apply_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 38 · function

```
BOOST_FORCEINLINE bool boost::gil::detail::equal_pixels_fn::apply_compatible(V1 const & v1,V2 const & v2) const
```

Возвращает результат equal_pixels с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает equal_pixels(v1, v2)
```

<a id="sym-1658058"></a>

## boost::gil::equal_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 50 · function

```
bool boost::gil::equal_pixels(any_image_view<Types...> const & src,View const & dst)
```

AST · строки 50–55

```
52 Возвращает variant2::visit( std::bind(detail::equal_pixels_fn(), std::placeholders::_1, dst), src)
```

<a id="sym-1658059"></a>

## boost::gil::equal_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 61 · function

```
bool boost::gil::equal_pixels(View const & src,any_image_view<Types...> const & dst)
```

AST · строки 61–66

```
63 Возвращает variant2::visit( std::bind(detail::equal_pixels_fn(), src, std::placeholders::_1), dst)
```

<a id="sym-1658060"></a>

## boost::gil::equal_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 72 · function

```
bool boost::gil::equal_pixels(any_image_view<Types1...> const & src,any_image_view<Types2...> const & dst)
```

AST · строки 72–75

```
74 Возвращает variant2::visit(detail::equal_pixels_fn(), src, dst)
```

<a id="sym-1658061"></a>

## boost::gil::detail::copy_pixels_fn::apply_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 83 · function

```
BOOST_FORCEINLINE void boost::gil::detail::copy_pixels_fn::apply_compatible(View1 const & src,View2 const & dst) const
```

Передаёт управление copy_pixels с аргументами src,dst. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает copy_pixels(src,dst)
```

<a id="sym-1658062"></a>

## boost::gil::copy_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 95 · function

```
void boost::gil::copy_pixels(any_image_view<Types...> const & src,View const & dst)
```

AST · строки 95–98

```
97 Вызывает variant2::visit(std::bind(detail::copy_pixels_fn(), std::placeholders::_1, dst), src)
```

<a id="sym-1658063"></a>

## boost::gil::copy_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 104 · function

```
void boost::gil::copy_pixels(View const & src,any_image_view<Types...> const & dst)
```

AST · строки 104–107

```
106 Вызывает variant2::visit(std::bind(detail::copy_pixels_fn(), src, std::placeholders::_1), dst)
```

<a id="sym-1658064"></a>

## boost::gil::copy_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 113 · function

```
void boost::gil::copy_pixels(any_image_view<Types1...> const & src,any_image_view<Types2...> const & dst)
```

AST · строки 113–116

```
115 Вызывает variant2::visit(detail::copy_pixels_fn(), src, dst)
```

<a id="sym-1658065"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 126 · function

```
void boost::gil::copy_and_convert_pixels(any_image_view<Types...> const & src,View const & dst,CC cc)
```

AST · строки 126–130

```
128 Операция — using cc_fn = detail::copy_and_convert_pixels_fn<CC>;
129 Вызывает variant2::visit(std::bind(cc_fn{cc}, std::placeholders::_1, dst), src)
```

<a id="sym-1658066"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 136 · function

```
void boost::gil::copy_and_convert_pixels(any_image_view<Types...> const & src,View const & dst)
```

AST · строки 136–140

```
138 Операция — using cc_fn = detail::copy_and_convert_pixels_fn<default_color_converter>;
139 Вызывает variant2::visit(std::bind(cc_fn{}, std::placeholders::_1, dst), src)
```

<a id="sym-1658067"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 147 · function

```
void boost::gil::copy_and_convert_pixels(View const & src,any_image_view<Types...> const & dst,CC cc)
```

AST · строки 147–151

```
149 Операция — using cc_fn = detail::copy_and_convert_pixels_fn<CC>;
150 Вызывает variant2::visit(std::bind(cc_fn{cc}, src, std::placeholders::_1), dst)
```

<a id="sym-1658068"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 157 · function

```
void boost::gil::copy_and_convert_pixels(View const & src,any_image_view<Types...> const & dst)
```

AST · строки 157–161

```
159 Операция — using cc_fn = detail::copy_and_convert_pixels_fn<default_color_converter>;
160 Вызывает variant2::visit(std::bind(cc_fn{}, src, std::placeholders::_1), dst)
```

<a id="sym-1658069"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 168 · function

```
void boost::gil::copy_and_convert_pixels(any_image_view<Types1...> const & src,any_image_view<Types2...> const & dst,CC cc)
```

AST · строки 168–173

```
172 Вызывает variant2::visit(detail::copy_and_convert_pixels_fn<CC>(cc), src, dst)
```

<a id="sym-1658070"></a>

## boost::gil::copy_and_convert_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 179 · function

```
void boost::gil::copy_and_convert_pixels(any_image_view<Types1...> const & src,any_image_view<Types2...> const & dst)
```

AST · строки 179–185

```
183 Вызывает variant2::visit( detail::copy_and_convert_pixels_fn<default_color_converter>(), src, dst)
```

<a id="sym-1658071"></a>

## boost::gil::detail::fill_pixels_fn1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 193 · function

```
void boost::gil::detail::fill_pixels_fn1::apply(V const & src,Value const & val)
```

Передаёт управление fill_pixels с аргументами src, val. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает fill_pixels(src, val)
```

<a id="sym-1658072"></a>

## boost::gil::detail::fill_pixels_fn1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 201 · function

```
void boost::gil::detail::fill_pixels_fn1::apply(V const &,Value const &)
```

AST · строки 201–201

```
201 Выбрасывает исключение — throw std::bad_cast();
```

<a id="sym-1658073"></a>

## boost::gil::detail::fill_pixels_fn::fill_pixels_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 207 · function

```
boost::gil::detail::fill_pixels_fn::fill_pixels_fn(Value const & val)
```

AST · строки 207–207

```
207 Инициализирует — : val_(val)
207 Пустое тело функции.
```

<a id="sym-1658074"></a>

## boost::gil::detail::fill_pixels_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 211 · function

```
result_type boost::gil::detail::fill_pixels_fn::operator ()(V const & view) const
```

AST · строки 211–221

```
213 Вызывает fill_pixels_fn1 < pixels_are_compatible < typename V::value_type, Value >::value >::apply(view, val_)
```

<a id="sym-1658075"></a>

## boost::gil::fill_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 232 · function

```
void boost::gil::fill_pixels(any_image_view<Types...> const & view,Value const & val)
```

AST · строки 232–235

```
234 Вызывает variant2::visit(detail::fill_pixels_fn<Value>(val), view)
```

<a id="sym-1658076"></a>

## boost::gil::detail::for_each_pixel_fn::for_each_pixel_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 242 · function

```
boost::gil::detail::for_each_pixel_fn::for_each_pixel_fn(F && fun)
```

AST · строки 242–242

```
242 Инициализирует — : fun_(std::move(fun))
242 Пустое тело функции.
```

<a id="sym-1658077"></a>

## boost::gil::detail::for_each_pixel_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 245 · function

```
F boost::gil::detail::for_each_pixel_fn::operator ()(View const & view)
```

Возвращает результат for_each_pixel с аргументами view, fun_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает for_each_pixel(view, fun_)
```

<a id="sym-1658078"></a>

## boost::gil::for_each_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/algorithm.hpp, строка 261 · function

```
F boost::gil::for_each_pixel(any_image_view<Types...> const & view,F fun)
```

AST · строки 261–264

```
263 Возвращает variant2::visit(detail::for_each_pixel_fn<F>(std::move(fun)), view)
```

<a id="sym-1658079"></a>

## boost::gil::detail::recreate_image_fnobj::recreate_image_fnobj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 47 · function

```
boost::gil::detail::recreate_image_fnobj::recreate_image_fnobj(point<std::ptrdiff_t> const & dims,unsigned alignment)
```

AST · строки 47–49

```
48 Инициализирует — : _dimensions(dims), _alignment(alignment)
49 Пустое тело функции.
```

<a id="sym-1658080"></a>

## boost::gil::detail::recreate_image_fnobj::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 52 · function

```
result_type boost::gil::detail::recreate_image_fnobj::operator ()(Image & img) const
```

Передаёт управление img.recreate с аргументами _dimensions,_alignment. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает img.recreate(_dimensions,_alignment)
```

<a id="sym-1658081"></a>

## boost::gil::detail::any_image_get_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 60 · function

```
result_type boost::gil::detail::any_image_get_view::operator ()(Image & img) const
```

AST · строки 60–63

```
62 Возвращает result_type(view(img))
```

<a id="sym-1658082"></a>

## boost::gil::detail::any_image_get_const_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 71 · function

```
result_type boost::gil::detail::any_image_get_const_view::operator ()(Image const & img) const
```

AST · строки 71–71

```
71 Возвращает result_type{const_view(img)}
```

<a id="sym-1658083"></a>

## boost::gil::any_image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 101 · function

```
any_image & boost::gil::any_image::operator =(any_image const & img)
```

Границы Ctags · строки 101–105

```
103 Вызывает parent_t::operator=((parent_t const&)img)
104 Возвращает *this
```

<a id="sym-1658084"></a>

## boost::gil::any_image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 108 · function

```
any_image & boost::gil::any_image::operator =(Image const & img)
```

Границы Ctags · строки 108–112

```
110 Вызывает parent_t::operator=(img)
111 Возвращает *this
```

<a id="sym-1658085"></a>

## boost::gil::any_image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 115 · function

```
any_image & boost::gil::any_image::operator =(any_image<OtherImages...> const & img)
```

Границы Ctags · строки 115–119

```
117 Вызывает parent_t::operator=((typename variant2::variant<OtherImages...> const&)img)
118 Возвращает *this
```

<a id="sym-1658086"></a>

## boost::gil::any_image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 121 · function

```
void boost::gil::any_image::recreate(point_t const & dims,unsigned alignment=1)
```

AST · строки 121–124

```
123 Вызывает variant2::visit(detail::recreate_image_fnobj(dims, alignment), *this)
```

<a id="sym-1658087"></a>

## boost::gil::any_image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 126 · function

```
void boost::gil::any_image::recreate(x_coord_t width,y_coord_t height,unsigned alignment=1)
```

Передаёт управление recreate с аргументами { width, height }, alignment. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает recreate({ width, height }, alignment)
```

<a id="sym-1658088"></a>

## boost::gil::any_image::num_channels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 131 · function

```
std::size_t boost::gil::any_image::num_channels() const
```

AST · строки 131–134

```
133 Возвращает variant2::visit(detail::any_type_get_num_channels(), *this)
```

<a id="sym-1658089"></a>

## boost::gil::any_image::dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 136 · function

```
point_t boost::gil::any_image::dimensions() const
```

AST · строки 136–139

```
138 Возвращает variant2::visit(detail::any_type_get_dimensions(), *this)
```

<a id="sym-1658090"></a>

## boost::gil::any_image::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 141 · function

```
x_coord_t boost::gil::any_image::width() const
```

AST · строки 141–141

```
141 Возвращает dimensions().x
```

<a id="sym-1658091"></a>

## boost::gil::any_image::height

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 142 · function

```
y_coord_t boost::gil::any_image::height() const
```

AST · строки 142–142

```
142 Возвращает dimensions().y
```

<a id="sym-1658092"></a>

## boost::gil::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 155 · function

```
any_image<Images...>::view_t boost::gil::view(any_image<Images...> & img)
```

AST · строки 155–159

```
157 Операция — using view_t = typename any_image<Images...>::view_t;
158 Возвращает variant2::visit(detail::any_image_get_view<view_t>(), img)
```

<a id="sym-1658093"></a>

## boost::gil::const_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image.hpp, строка 165 · function

```
any_image<Images...>::const_view_t boost::gil::const_view(any_image<Images...> const & img)
```

AST · строки 165–169

```
167 Операция — using view_t = typename any_image<Images...>::const_view_t;
168 Возвращает variant2::visit(detail::any_image_get_const_view<view_t>(), img)
```

<a id="sym-1658094"></a>

## boost::gil::detail::any_type_get_num_channels::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 38 · function

```
result_type boost::gil::detail::any_type_get_num_channels::operator ()(const T &) const
```

AST · строки 38–38

```
38 Возвращает num_channels<T>::value
```

<a id="sym-1658095"></a>

## boost::gil::detail::any_type_get_dimensions::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 46 · function

```
result_type boost::gil::detail::any_type_get_dimensions::operator ()(const T & v) const
```

Возвращает результат v.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает v.dimensions()
```

<a id="sym-1658096"></a>

## boost::gil::detail::any_type_get_size::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 54 · function

```
result_type boost::gil::detail::any_type_get_size::operator ()(const T & v) const
```

Возвращает результат v.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает v.size()
```

<a id="sym-1658097"></a>

## boost::gil::any_image_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 88 · function

```
any_image_view & boost::gil::any_image_view::operator =(any_image_view const & view)
```

Границы Ctags · строки 88–92

```
90 Вызывает parent_t::operator=((parent_t const&)view)
91 Возвращает *this
```

<a id="sym-1658098"></a>

## boost::gil::any_image_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 95 · function

```
any_image_view & boost::gil::any_image_view::operator =(View const & view)
```

Границы Ctags · строки 95–99

```
97 Вызывает parent_t::operator=(view)
98 Возвращает *this
```

<a id="sym-1658099"></a>

## boost::gil::any_image_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 102 · function

```
any_image_view & boost::gil::any_image_view::operator =(any_image_view<OtherViews...> const & view)
```

Границы Ctags · строки 102–106

```
104 Вызывает parent_t::operator=((variant2::variant<OtherViews...> const&)view)
105 Возвращает *this
```

<a id="sym-1658100"></a>

## boost::gil::any_image_view::num_channels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 108 · function

```
std::size_t boost::gil::any_image_view::num_channels() const
```

AST · строки 108–108

```
108 Возвращает variant2::visit(detail::any_type_get_num_channels(), *this)
```

<a id="sym-1658101"></a>

## boost::gil::any_image_view::dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 109 · function

```
point_t boost::gil::any_image_view::dimensions() const
```

AST · строки 109–109

```
109 Возвращает variant2::visit(detail::any_type_get_dimensions(), *this)
```

<a id="sym-1658102"></a>

## boost::gil::any_image_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 110 · function

```
size_type boost::gil::any_image_view::size() const
```

AST · строки 110–110

```
110 Возвращает variant2::visit(detail::any_type_get_size(), *this)
```

<a id="sym-1658103"></a>

## boost::gil::any_image_view::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 111 · function

```
x_coord_t boost::gil::any_image_view::width() const
```

AST · строки 111–111

```
111 Возвращает dimensions().x
```

<a id="sym-1658104"></a>

## boost::gil::any_image_view::height

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/any_image_view.hpp, строка 112 · function

```
y_coord_t boost::gil::any_image_view::height() const
```

AST · строки 112–112

```
112 Возвращает dimensions().y
```

<a id="sym-1658105"></a>

## boost::gil::apply_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/apply_operation.hpp, строка 20 · function

```
decltype(variant2::visit (std::forward<Visitor> (op),std::forward<Variant1> (arg1))) boost::gil::apply_operation(Variant1 && arg1,Visitor && op)
```

Границы Ctags · строки 20–26

```
25 Возвращает variant2::visit(std::forward<Visitor>(op), std::forward<Variant1>(arg1))
```

<a id="sym-1658106"></a>

## boost::gil::apply_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/apply_operation.hpp, строка 33 · function

```
decltype(variant2::visit (std::forward<Visitor> (op),std::forward<Variant1> (arg1),std::forward<Variant2> (arg2))) boost::gil::apply_operation(Variant1 && arg1,Variant2 && arg2,Visitor && op)
```

Границы Ctags · строки 33–39

```
38 Возвращает variant2::visit(std::forward<Visitor>(op), std::forward<Variant1>(arg1), std::forward<Variant2>(arg2))
```

<a id="sym-1658107"></a>

## boost::gil::detail::at_c::at_c_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/dynamic_at_c.hpp, строка 47 · function

```
ValueType boost::gil::detail::at_c::at_c_impl::apply(std::size_t index)
```

AST · строки 47–49

```
48 Возвращает at_c_fn<0, mp11::mp_size<IntTypes>::value>::template apply<IntTypes,ValueType>(index)
```

<a id="sym-1658108"></a>

## boost::gil::detail::at_c::at_c_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/dynamic_at_c.hpp, строка 55 · function

```
ValueType boost::gil::detail::at_c::at_c_impl::apply(std::size_t index)
```

AST · строки 55–63

```
56 Объявляет — const std::size_t SIZE = mp11::mp_size<IntTypes>::value;
57 Объявляет — const std::size_t REM = SIZE % BOOST_GIL_DYNAMIC_AT_C_LIMIT;
58 Выбор ветви — switch (index / BOOST_GIL_DYNAMIC_AT_C_LIMIT)
59   Ветка 0
59     Возвращает at_c_fn<0 ,BOOST_GIL_DYNAMIC_AT_C_LIMIT-1>::template apply<IntTypes,ValueType>(index)
60   Ветка 1
60     Возвращает at_c_fn<BOOST_GIL_DYNAMIC_AT_C_LIMIT ,REM >::template apply<IntTypes,ValueType>(index - BOOST_GIL_DYNAMIC_AT_C_LIMIT)
61 Операция — ;
62 Выбрасывает исключение — throw;
```

<a id="sym-1658109"></a>

## boost::gil::detail::at_c::at_c_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/dynamic_at_c.hpp, строка 69 · function

```
ValueType boost::gil::detail::at_c::at_c_impl::apply(std::size_t index)
```

AST · строки 69–78

```
70 Объявляет — const std::size_t SIZE = mp11::mp_size<IntTypes>::value;
71 Объявляет — const std::size_t REM = SIZE % BOOST_GIL_DYNAMIC_AT_C_LIMIT;
72 Выбор ветви — switch (index / BOOST_GIL_DYNAMIC_AT_C_LIMIT)
73   Ветка 0
73     Возвращает at_c_fn<0 ,BOOST_GIL_DYNAMIC_AT_C_LIMIT-1>::template apply<IntTypes,ValueType>(index)
74   Ветка 1
74     Возвращает at_c_fn<BOOST_GIL_DYNAMIC_AT_C_LIMIT ,BOOST_GIL_DYNAMIC_AT_C_LIMIT-1>::template apply<IntTypes,ValueType>(index - BOOST_GIL_DYNAMIC_AT_C_LIMIT)
75   Ветка 2
75     Возвращает at_c_fn<BOOST_GIL_DYNAMIC_AT_C_LIMIT*2,REM >::template apply<IntTypes,ValueType>(index - BOOST_GIL_DYNAMIC_AT_C_LIMIT*2)
76 Операция — ;
77 Выбрасывает исключение — throw;
```

<a id="sym-1658110"></a>

## boost::gil::detail::at_c::at_c_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/dynamic_at_c.hpp, строка 84 · function

```
ValueType boost::gil::detail::at_c::at_c_impl::apply(std::size_t index)
```

AST · строки 84–94

```
85 Объявляет — const std::size_t SIZE = mp11::mp_size<IntTypes>::value;
86 Объявляет — const std::size_t REM = SIZE % BOOST_GIL_DYNAMIC_AT_C_LIMIT;
87 Выбор ветви — switch (index / BOOST_GIL_DYNAMIC_AT_C_LIMIT)
88   Ветка 0
88     Возвращает at_c_fn<0 ,BOOST_GIL_DYNAMIC_AT_C_LIMIT-1>::template apply<IntTypes,ValueType>(index)
89   Ветка 1
89     Возвращает at_c_fn<BOOST_GIL_DYNAMIC_AT_C_LIMIT ,BOOST_GIL_DYNAMIC_AT_C_LIMIT-1>::template apply<IntTypes,ValueType>(index - BOOST_GIL_DYNAMIC_AT_C_LIMIT)
90   Ветка 2
90     Возвращает at_c_fn<BOOST_GIL_DYNAMIC_AT_C_LIMIT*2,BOOST_GIL_DYNAMIC_AT_C_LIMIT-1>::template apply<IntTypes,ValueType>(index - BOOST_GIL_DYNAMIC_AT_C_LIMIT*2)
91   Ветка 3
91     Возвращает at_c_fn<BOOST_GIL_DYNAMIC_AT_C_LIMIT*3,REM >::template apply<IntTypes,ValueType>(index - BOOST_GIL_DYNAMIC_AT_C_LIMIT*3)
92 Операция — ;
93 Выбрасывает исключение — throw;
```

<a id="sym-1658111"></a>

## boost::gil::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/dynamic_at_c.hpp, строка 108 · function

```
ValueType boost::gil::at_c(std::size_t index)
```

AST · строки 108–111

```
109 Объявляет — const std::size_t Size=mp11::mp_size<IntTypes>::value;
110 Возвращает detail::at_c::at_c_impl<Size/BOOST_GIL_DYNAMIC_AT_C_LIMIT>::template apply<IntTypes,ValueType>(index)
```

<a id="sym-1658112"></a>

## boost::gil::detail::flipped_up_down_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 33 · function

```
result_type boost::gil::detail::flipped_up_down_view_fn::operator ()(View const & src) const
```

AST · строки 33–36

```
35 Возвращает result_type{flipped_up_down_view(src)}
```

<a id="sym-1658113"></a>

## boost::gil::detail::flipped_left_right_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 45 · function

```
result_type boost::gil::detail::flipped_left_right_view_fn::operator ()(View const & src) const
```

AST · строки 45–48

```
47 Возвращает result_type{flipped_left_right_view(src)}
```

<a id="sym-1658114"></a>

## boost::gil::detail::rotated90cw_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 57 · function

```
result_type boost::gil::detail::rotated90cw_view_fn::operator ()(View const & src) const
```

AST · строки 57–60

```
59 Возвращает result_type{rotated90cw_view(src)}
```

<a id="sym-1658115"></a>

## boost::gil::detail::rotated90ccw_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 69 · function

```
result_type boost::gil::detail::rotated90ccw_view_fn::operator ()(View const & src) const
```

AST · строки 69–72

```
71 Возвращает result_type{rotated90ccw_view(src)}
```

<a id="sym-1658116"></a>

## boost::gil::detail::tranposed_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 81 · function

```
result_type boost::gil::detail::tranposed_view_fn::operator ()(View const & src) const
```

AST · строки 81–84

```
83 Возвращает result_type{tranposed_view(src)}
```

<a id="sym-1658117"></a>

## boost::gil::detail::rotated180_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 93 · function

```
result_type boost::gil::detail::rotated180_view_fn::operator ()(View const & src) const
```

AST · строки 93–96

```
95 Возвращает result_type{rotated180_view(src)}
```

<a id="sym-1658118"></a>

## boost::gil::detail::subimage_view_fn::subimage_view_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 104 · function

```
boost::gil::detail::subimage_view_fn::subimage_view_fn(point_t const & topleft,point_t const & dimensions)
```

AST · строки 104–106

```
105 Инициализирует — : _topleft(topleft), _size2(dimensions)
106 Пустое тело функции.
```

<a id="sym-1658119"></a>

## boost::gil::detail::subimage_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 109 · function

```
result_type boost::gil::detail::subimage_view_fn::operator ()(View const & src) const
```

AST · строки 109–112

```
111 Возвращает result_type{subimage_view(src,_topleft,_size2)}
```

<a id="sym-1658120"></a>

## boost::gil::detail::subsampled_view_fn::subsampled_view_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 123 · function

```
boost::gil::detail::subsampled_view_fn::subsampled_view_fn(point_t const & step)
```

AST · строки 123–123

```
123 Инициализирует — : _step(step)
123 Пустое тело функции.
```

<a id="sym-1658121"></a>

## boost::gil::detail::subsampled_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 126 · function

```
result_type boost::gil::detail::subsampled_view_fn::operator ()(View const & src) const
```

AST · строки 126–129

```
128 Возвращает result_type{subsampled_view(src,_step)}
```

<a id="sym-1658122"></a>

## boost::gil::detail::nth_channel_view_fn::nth_channel_view_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 139 · function

```
boost::gil::detail::nth_channel_view_fn::nth_channel_view_fn(int n)
```

AST · строки 139–139

```
139 Инициализирует — : _n(n)
139 Пустое тело функции.
```

<a id="sym-1658123"></a>

## boost::gil::detail::nth_channel_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 142 · function

```
result_type boost::gil::detail::nth_channel_view_fn::operator ()(View const & src) const
```

AST · строки 142–145

```
144 Возвращает result_type(nth_channel_view(src,_n))
```

<a id="sym-1658124"></a>

## boost::gil::detail::color_converted_view_fn::color_converted_view_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 155 · function

```
boost::gil::detail::color_converted_view_fn::color_converted_view_fn(CC cc=CC ())
```

AST · строки 155–155

```
155 Инициализирует — : _cc(cc)
155 Пустое тело функции.
```

<a id="sym-1658125"></a>

## boost::gil::detail::color_converted_view_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 158 · function

```
result_type boost::gil::detail::color_converted_view_fn::operator ()(View const & src) const
```

AST · строки 158–161

```
160 Возвращает result_type{color_converted_view<DstP>(src, _cc)}
```

<a id="sym-1658126"></a>

## boost::gil::flipped_up_down_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 173 · function

```
dynamic_y_step_type<any_image_view<Views...>>::type boost::gil::flipped_up_down_view(any_image_view<Views...> const & src)
```

AST · строки 173–178

```
176 Операция — using result_view_t = typename dynamic_y_step_type<any_image_view<Views...>>::type;
177 Возвращает variant2::visit(detail::flipped_up_down_view_fn<result_view_t>(), src)
```

<a id="sym-1658127"></a>

## boost::gil::flipped_left_right_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 184 · function

```
dynamic_x_step_type<any_image_view<Views...>>::type boost::gil::flipped_left_right_view(any_image_view<Views...> const & src)
```

AST · строки 184–189

```
187 Операция — using result_view_t = typename dynamic_x_step_type<any_image_view<Views...>>::type;
188 Возвращает variant2::visit(detail::flipped_left_right_view_fn<result_view_t>(), src)
```

<a id="sym-1658128"></a>

## boost::gil::transposed_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 195 · function

```
dynamic_xy_step_transposed_type<any_image_view<Views...>>::type boost::gil::transposed_view(any_image_view<Views...> const & src)
```

AST · строки 195–200

```
198 Операция — using result_view_t = typename dynamic_xy_step_transposed_type<any_image_view<Views...>>::type;
199 Возвращает variant2::visit(detail::tranposed_view_fn<result_view_t>(), src)
```

<a id="sym-1658129"></a>

## boost::gil::rotated90cw_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 206 · function

```
dynamic_xy_step_transposed_type<any_image_view<Views...>>::type boost::gil::rotated90cw_view(any_image_view<Views...> const & src)
```

AST · строки 206–211

```
209 Операция — using result_view_t = typename dynamic_xy_step_transposed_type<any_image_view<Views...>>::type;
210 Возвращает variant2::visit(detail::rotated90cw_view_fn<result_view_t>(), src)
```

<a id="sym-1658130"></a>

## boost::gil::rotated90ccw_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 217 · function

```
dynamic_xy_step_transposed_type<any_image_view<Views...>>::type boost::gil::rotated90ccw_view(any_image_view<Views...> const & src)
```

AST · строки 217–222

```
220 Операция — using result_view_t = typename dynamic_xy_step_transposed_type<any_image_view<Views...>>::type;
221 Возвращает variant2::visit(detail::rotated90ccw_view_fn<result_view_t>(), src)
```

<a id="sym-1658131"></a>

## boost::gil::rotated180_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 228 · function

```
dynamic_xy_step_type<any_image_view<Views...>>::type boost::gil::rotated180_view(any_image_view<Views...> const & src)
```

AST · строки 228–233

```
231 Операция — using result_view_t = typename dynamic_xy_step_type<any_image_view<Views...>>::type;
232 Возвращает variant2::visit(detail::rotated180_view_fn<result_view_t>(), src)
```

<a id="sym-1658132"></a>

## boost::gil::subimage_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 239 · function

```
any_image_view<Views...> boost::gil::subimage_view(any_image_view<Views...> const & src,point_t const & topleft,point_t const & dimensions)
```

AST · строки 239–247

```
245 Операция — using subimage_view_fn = detail::subimage_view_fn<any_image_view<Views...>>;
246 Возвращает variant2::visit(subimage_view_fn(topleft, dimensions), src)
```

<a id="sym-1658133"></a>

## boost::gil::subimage_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 253 · function

```
any_image_view<Views...> boost::gil::subimage_view(any_image_view<Views...> const & src,std::ptrdiff_t x_min,std::ptrdiff_t y_min,std::ptrdiff_t width,std::ptrdiff_t height)
```

AST · строки 253–260

```
258 Операция — using subimage_view_fn = detail::subimage_view_fn<any_image_view<Views...>>;
259 Возвращает variant2::visit(subimage_view_fn(point_t(x_min, y_min),point_t(width, height)), src)
```

<a id="sym-1658134"></a>

## boost::gil::subsampled_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 266 · function

```
dynamic_xy_step_type<any_image_view<Views...>>::type boost::gil::subsampled_view(any_image_view<Views...> const & src,point_t const & step)
```

AST · строки 266–272

```
269 Операция — using step_type = typename dynamic_xy_step_type<any_image_view<Views...>>::type;
270 Операция — using subsampled_view = detail::subsampled_view_fn<step_type>;
271 Возвращает variant2::visit(subsampled_view(step), src)
```

<a id="sym-1658135"></a>

## boost::gil::subsampled_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 278 · function

```
dynamic_xy_step_type<any_image_view<Views...>>::type boost::gil::subsampled_view(any_image_view<Views...> const & src,std::ptrdiff_t x_step,std::ptrdiff_t y_step)
```

AST · строки 278–284

```
281 Операция — using step_type = typename dynamic_xy_step_type<any_image_view<Views...>>::type;
282 Операция — using subsampled_view_fn = detail::subsampled_view_fn<step_type>;
283 Возвращает variant2::visit(subsampled_view_fn(point_t(x_step, y_step)), src)
```

<a id="sym-1658136"></a>

## boost::gil::nth_channel_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 308 · function

```
nth_channel_view_type<any_image_view<Views...>>::type boost::gil::nth_channel_view(any_image_view<Views...> const & src,int n)
```

AST · строки 308–313

```
311 Операция — using result_view_t = typename nth_channel_view_type<any_image_view<Views...>>::type;
312 Возвращает variant2::visit(detail::nth_channel_view_fn<result_view_t>(n), src)
```

<a id="sym-1658137"></a>

## boost::gil::color_converted_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 343 · function

```
color_converted_view_type<any_image_view<Views...>,DstP,CC>::type boost::gil::color_converted_view(any_image_view<Views...> const & src,CC cc)
```

AST · строки 343–348

```
346 Операция — using cc_view_t = typename color_converted_view_type<any_image_view<Views...>, DstP, CC>::type;
347 Возвращает variant2::visit(detail::color_converted_view_fn<DstP, cc_view_t, CC>(cc), src)
```

<a id="sym-1658138"></a>

## boost::gil::color_converted_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 363 · function

```
color_converted_view_type<any_image_view<Views...>,DstP>::type boost::gil::color_converted_view(any_image_view<Views...> const & src)
```

AST · строки 363–368

```
366 Операция — using cc_view_t = typename color_converted_view_type<any_image_view<Views...>, DstP>::type;
367 Возвращает variant2::visit(detail::color_converted_view_fn<DstP, cc_view_t>(), src)
```

<a id="sym-1658139"></a>

## boost::gil::any_color_converted_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 377 · function

```
color_converted_view_type<any_image_view<Views...>,DstP,CC>::type boost::gil::any_color_converted_view(const any_image_view<Views...> & src,CC cc)
```

Возвращает результат color_converted_view с аргументами src, cc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–381

```
380 Возвращает color_converted_view(src, cc)
```

<a id="sym-1658140"></a>

## boost::gil::any_color_converted_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/dynamic_image/image_view_factory.hpp, строка 390 · function

```
color_converted_view_type<any_image_view<Views...>,DstP>::type boost::gil::any_color_converted_view(const any_image_view<Views...> & src)
```

Возвращает результат color_converted_view с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–394

```
393 Возвращает color_converted_view(src)
```

<a id="sym-1658141"></a>

## boost::gil::fill_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 49 · function

```
void boost::gil::fill_histogram(SrcView const & srcview,std::vector<T> & histogram,bool accumulate=false)
```

AST · строки 49–67

```
51 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
52 Операция — static_assert(std::is_arithmetic<T>::value, "Improper container type for images.");
53 Операция — static_assert( std::is_unsigned<typename channel_type<SrcView>::type>::value, "Improper container type for signed images.");
57 Операция — using channel_t = typename channel_type<SrcView>::type;
58 Операция — using pixel_t = pixel<channel_t, gray_layout_t>;
60 Если (!accumulate)
61   Вызывает histogram.clear()
62 Вызывает histogram.resize((std::numeric_limits<channel_t>::max)() + 1)
64 Вызывает for_each_pixel(color_converted_view<pixel_t>(srcview), [&](pixel_t const& p) { ++histogram[static_cast<std::size_t>(p)]; })
```

<a id="sym-1658142"></a>

## boost::gil::fill_histogram::__anonef3b33bf0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 64 · function

```
boost::gil::fill_histogram::__anonef3b33bf0102(pixel_t const& p)
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — [&]
65 Операция — ++histogram[static_cast<std::size_t>(p)]
```

<a id="sym-1658143"></a>

## boost::gil::fill_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 73 · function

```
void boost::gil::fill_histogram(SrcView const & srcview,std::array<T,N> & histogram,bool accumulate=false)
```

AST · строки 73–93

```
75 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
76 Операция — static_assert(std::is_arithmetic<T>::value && N > 0, "Improper container type for images.");
77 Операция — static_assert( std::is_unsigned<typename channel_type<SrcView>::type>::value, "Improper container type for signed images.");
81 Операция — using channel_t = typename channel_type<SrcView>::type;
82 Операция — using pixel_t = pixel<channel_t, gray_layout_t>;
84 Объявляет — const size_t pixel_max = (std::numeric_limits<channel_t>::max)();
85 Объявляет — const float scale = (histogram.size() - 1.0f) / pixel_max;
87 Если (!accumulate)
88   Вызывает std::fill(std::begin(histogram), std::end(histogram), 0)
90 Вызывает for_each_pixel(color_converted_view<pixel_t>(srcview), [&](pixel_t const& p) { ++histogram[static_cast<std::size_t>(p * scale)]; })
```

<a id="sym-1658144"></a>

## boost::gil::fill_histogram::__anonef3b33bf0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 90 · function

```
boost::gil::fill_histogram::__anonef3b33bf0202(pixel_t const& p)
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — [&]
91 Операция — ++histogram[static_cast<std::size_t>(p * scale)]
```

<a id="sym-1658145"></a>

## boost::gil::fill_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 99 · function

```
void boost::gil::fill_histogram(SrcView const & srcview,std::map<T1,T2> & histogram,bool accumulate=false)
```

AST · строки 99–115

```
101 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
102 Операция — static_assert( std::is_arithmetic<T1>::value && std::is_integral<T2>::value, "Improper container type for images.");
106 Операция — using channel_t = typename channel_type<SrcView>::type;
107 Операция — using pixel_t = pixel<channel_t, gray_layout_t>;
109 Если (!accumulate)
110   Вызывает histogram.clear()
112 Вызывает for_each_pixel(color_converted_view<pixel_t>(srcview), [&](pixel_t const& p) { ++histogram[static_cast<std::size_t>(p)]; })
```

<a id="sym-1658146"></a>

## boost::gil::fill_histogram::__anonef3b33bf0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 112 · function

```
boost::gil::fill_histogram::__anonef3b33bf0302(pixel_t const& p)
```

Лямбда AST · строки 112–114

```
112 Захват лямбды — [&]
113 Операция — ++histogram[static_cast<std::size_t>(p)]
```

<a id="sym-1658147"></a>

## boost::gil::cumulative_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 121 · function

```
std::vector<T> boost::gil::cumulative_histogram(std::vector<T> & hist)
```

AST · строки 121–132

```
123 Объявляет — std::vector<T> cumulative_hist(hist.size());
124 Операция — static_assert(std::is_arithmetic<T>::value, "Improper container type for images.");
125 Объявляет — T cumulative_counter = 0;
126 Цикл — for (std::size_t i = 0; i < hist.size(); i++)
128   Обновляет cumulative_counter операцией += с hist[i]
129   Записывает в cumulative_hist[i] значение cumulative_counter
131 Возвращает cumulative_hist
```

<a id="sym-1658148"></a>

## boost::gil::cumulative_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 138 · function

```
std::array<T,N> boost::gil::cumulative_histogram(std::array<T,N> & histogram)
```

AST · строки 138–149

```
140 Объявляет — std::array<T, N> cumulative_hist;
141 Операция — static_assert(std::is_arithmetic<T>::value && N > 0, "Improper container type for images.");
142 Объявляет — T cumulative_counter = 0;
143 Цикл — for (std::size_t i = 0; i < N; i++)
145   Обновляет cumulative_counter операцией += с histogram[i]
146   Записывает в cumulative_hist[i] значение cumulative_counter
148 Возвращает cumulative_hist
```

<a id="sym-1658149"></a>

## boost::gil::cumulative_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/histogram/std.hpp, строка 155 · function

```
std::map<T1,T2> boost::gil::cumulative_histogram(std::map<T1,T2> & histogram)
```

AST · строки 155–168

```
157 Объявляет — std::map<T1, T2> cumulative_hist;
158 Операция — static_assert( std::is_arithmetic<T1>::value && std::is_integral<T2>::value, "Improper container type for images.");
161 Объявляет — T2 cumulative_counter = 0;
162 Перебор — for (auto const& it : histogram)
164   Обновляет cumulative_counter операцией += с it.second
165   Записывает в cumulative_hist[it.first] значение cumulative_counter
167 Возвращает cumulative_hist
```

<a id="sym-1658150"></a>

## boost::gil::conductivity::perona_malik_conductivity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 33 · function

```
Pixel boost::gil::conductivity::perona_malik_conductivity::operator ()(Pixel input)
```

AST · строки 33–43

```
35 Операция — using channel_type = typename channel_type<Pixel>::type;
37 Вызывает static_transform(input, input, [this](channel_type value) { value /= kappa; return std::exp(-std::abs(value)); })
42 Возвращает input
```

<a id="sym-1658151"></a>

## boost::gil::conductivity::perona_malik_conductivity::operator ()::__anon6ff269ec0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 37 · function

```
boost::gil::conductivity::perona_malik_conductivity::operator ()::__anon6ff269ec0102(channel_type value)
```

Лямбда AST · строки 37–40

```
37 Захват лямбды — [this]
38 Обновляет value операцией /= с kappa
39 Возвращает std::exp(-std::abs(value))
```

<a id="sym-1658152"></a>

## boost::gil::conductivity::gaussian_conductivity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 50 · function

```
Pixel boost::gil::conductivity::gaussian_conductivity::operator ()(Pixel input)
```

AST · строки 50–60

```
52 Операция — using channel_type = typename channel_type<Pixel>::type;
54 Вызывает static_transform(input, input, [this](channel_type value) { value /= kappa; return std::exp(-value * value); })
59 Возвращает input
```

<a id="sym-1658153"></a>

## boost::gil::conductivity::gaussian_conductivity::operator ()::__anon6ff269ec0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 54 · function

```
boost::gil::conductivity::gaussian_conductivity::operator ()::__anon6ff269ec0202(channel_type value)
```

Лямбда AST · строки 54–57

```
54 Захват лямбды — [this]
55 Обновляет value операцией /= с kappa
56 Возвращает std::exp(-value * value)
```

<a id="sym-1658154"></a>

## boost::gil::conductivity::wide_regions_conductivity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 67 · function

```
Pixel boost::gil::conductivity::wide_regions_conductivity::operator ()(Pixel input)
```

AST · строки 67–77

```
69 Операция — using channel_type = typename channel_type<Pixel>::type;
71 Вызывает static_transform(input, input, [this](channel_type value) { value /= kappa; return 1.0 / (1.0 + value * value); })
76 Возвращает input
```

<a id="sym-1658155"></a>

## boost::gil::conductivity::wide_regions_conductivity::operator ()::__anon6ff269ec0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 71 · function

```
boost::gil::conductivity::wide_regions_conductivity::operator ()::__anon6ff269ec0302(channel_type value)
```

Лямбда AST · строки 71–74

```
71 Захват лямбды — [this]
72 Обновляет value операцией /= с kappa
73 Возвращает 1.0 / (1.0 + value * value)
```

<a id="sym-1658156"></a>

## boost::gil::conductivity::more_wide_regions_conductivity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 84 · function

```
Pixel boost::gil::conductivity::more_wide_regions_conductivity::operator ()(Pixel input)
```

AST · строки 84–94

```
86 Операция — using channel_type = typename channel_type<Pixel>::type;
88 Вызывает static_transform(input, input, [this](channel_type value) { value /= kappa; return 1.0 / std::sqrt((1.0 + value * value)); })
93 Возвращает input
```

<a id="sym-1658157"></a>

## boost::gil::conductivity::more_wide_regions_conductivity::operator ()::__anon6ff269ec0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 88 · function

```
boost::gil::conductivity::more_wide_regions_conductivity::operator ()::__anon6ff269ec0402(channel_type value)
```

Лямбда AST · строки 88–91

```
88 Захват лямбды — [this]
89 Обновляет value операцией /= с kappa
90 Возвращает 1.0 / std::sqrt((1.0 + value * value))
```

<a id="sym-1658158"></a>

## boost::gil::laplace_function::get_directed_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 115 · function

```
std::array<gil::point_t,8> boost::gil::laplace_function::get_directed_offsets()
```

AST · строки 115–119

```
117 Возвращает {point_t{-1, -1}, point_t{0, -1}, point_t{+1, -1}, point_t{+1, 0}, point_t{+1, +1}, point_t{0, +1}, point_t{-1, +1}, point_t{-1, 0}}
```

<a id="sym-1658159"></a>

## boost::gil::laplace_function::stencil_5points::compute_laplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 134 · function

```
stencil_type<typename SubImageView::value_type> boost::gil::laplace_function::stencil_5points::compute_laplace(SubImageView view,point_t origin)
```

AST · строки 134–156

```
137 Объявляет — auto current = view(origin);
138 Объявляет — stencil_type<typename SubImageView::value_type> stencil;
139 Операция — using channel_type = typename channel_type<typename SubImageView::value_type>::type;
140 Объявляет — std::array<gil::point_t, 8> offsets(get_directed_offsets());
141 Объявляет — typename SubImageView::value_type zero_pixel;
142 Вызывает static_fill(zero_pixel, 0)
143 Цикл — for (std::size_t index = 0; index < offsets.size(); ++index)
145   Если (index % 2 != 0)
147     Вызывает static_transform(view(origin.x + offsets[index].x, origin.y + offsets[index].y), current, stencil[index], std::minus<channel_type>{})
150   Иначе
152     Записывает в stencil[index] значение zero_pixel
155 Возвращает stencil
```

<a id="sym-1658160"></a>

## boost::gil::laplace_function::stencil_5points::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 159 · function

```
Pixel boost::gil::laplace_function::stencil_5points::reduce(const stencil_type<Pixel> & stencil)
```

AST · строки 159–177

```
161 Операция — using channel_type = typename channel_type<Pixel>::type;
162 Объявляет — auto result = []() { Pixel zero_pixel; static_fill(zero_pixel, channel_type(0)); return zero_pixel; }();
168 Перебор — for (std::size_t index : {1u, 3u, 5u, 7u})
170   Вызывает static_transform(result, stencil[index], result, std::plus<channel_type>{})
172 Объявляет — Pixel delta_t_pixel;
173 Вызывает static_fill(delta_t_pixel, delta_t)
174 Вызывает static_transform(result, delta_t_pixel, result, std::multiplies<channel_type>{})
176 Возвращает result
```

<a id="sym-1658161"></a>

## boost::gil::laplace_function::stencil_5points::reduce::__anon6ff269ec0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 162 · function

```
boost::gil::laplace_function::stencil_5points::reduce::__anon6ff269ec0502()
```

Лямбда AST · строки 162–166

```
162 Захват лямбды — []
163 Объявляет — Pixel zero_pixel;
164 Вызывает static_fill(zero_pixel, channel_type(0))
165 Возвращает zero_pixel
```

<a id="sym-1658162"></a>

## boost::gil::laplace_function::stencil_9points_standard::compute_laplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 191 · function

```
stencil_type<typename SubImageView::value_type> boost::gil::laplace_function::stencil_9points_standard::compute_laplace(SubImageView view,point_t origin)
```

AST · строки 191–206

```
194 Объявляет — stencil_type<typename SubImageView::value_type> stencil;
195 Объявляет — auto out = stencil.begin();
196 Объявляет — auto current = view(origin);
197 Операция — using channel_type = typename channel_type<typename SubImageView::value_type>::type;
198 Объявляет — std::array<gil::point_t, 8> offsets(get_directed_offsets());
199 Перебор — for (auto offset : offsets)
201   Вызывает static_transform(view(origin.x + offset.x, origin.y + offset.y), current, *out++, std::minus<channel_type>{})
205 Возвращает stencil
```

<a id="sym-1658163"></a>

## boost::gil::laplace_function::stencil_9points_standard::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 209 · function

```
Pixel boost::gil::laplace_function::stencil_9points_standard::reduce(const stencil_type<Pixel> & stencil)
```

AST · строки 209–236

```
211 Операция — using channel_type = typename channel_type<Pixel>::type;
212 Объявляет — auto result = []() { Pixel zero_pixel; static_fill(zero_pixel, channel_type(0)); return zero_pixel; }();
217 Перебор — for (std::size_t index : {1u, 3u, 5u, 7u})
219   Вызывает static_transform(result, stencil[index], result, std::plus<channel_type>{})
222 Перебор — for (std::size_t index : {0u, 2u, 4u, 6u})
224   Объявляет — Pixel half_pixel;
225   Вызывает static_fill(half_pixel, channel_type(1 / 2.0))
226   Вызывает static_transform(stencil[index], half_pixel, half_pixel, std::multiplies<channel_type>{})
228   Вызывает static_transform(result, half_pixel, result, std::plus<channel_type>{})
231 Объявляет — Pixel delta_t_pixel;
232 Вызывает static_fill(delta_t_pixel, delta_t)
233 Вызывает static_transform(result, delta_t_pixel, result, std::multiplies<channel_type>{})
235 Возвращает result
```

<a id="sym-1658164"></a>

## boost::gil::laplace_function::stencil_9points_standard::reduce::__anon6ff269ec0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 212 · function

```
boost::gil::laplace_function::stencil_9points_standard::reduce::__anon6ff269ec0602()
```

Лямбда AST · строки 212–216

```
212 Захват лямбды — []
213 Объявляет — Pixel zero_pixel;
214 Вызывает static_fill(zero_pixel, channel_type(0))
215 Возвращает zero_pixel
```

<a id="sym-1658165"></a>

## boost::gil::brightness_function::identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 245 · function

```
stencil_type<Pixel> boost::gil::brightness_function::identity::operator ()(const stencil_type<Pixel> & stencil)
```

AST · строки 245–248

```
247 Возвращает stencil
```

<a id="sym-1658166"></a>

## boost::gil::brightness_function::rgb_luminance::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 257 · function

```
stencil_type<pixel_type> boost::gil::brightness_function::rgb_luminance::operator ()(const stencil_type<pixel_type> & stencil)
```

AST · строки 257–267

```
259 Объявляет — stencil_type<pixel_type> output;
260 Вызывает std::transform(stencil.begin(), stencil.end(), output.begin(), [](const pixel_type& pixel) { float32_t luminance = 0.2126f * pixel[0] + 0.7152f * pixel[1] + 0.0722f * pixel[2]; pixel_type result_pixel; static_fill(result_pixel, luminance); return result_pixel; })
266 Возвращает output
```

<a id="sym-1658167"></a>

## boost::gil::brightness_function::rgb_luminance::operator ()::__anon6ff269ec0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 260 · function

```
boost::gil::brightness_function::rgb_luminance::operator ()::__anon6ff269ec0702(const pixel_type& pixel)
```

Лямбда AST · строки 260–265

```
260 Захват лямбды — []
261 Объявляет — float32_t luminance = 0.2126f * pixel[0] + 0.7152f * pixel[1] + 0.0722f * pixel[2];
262 Объявляет — pixel_type result_pixel;
263 Вызывает static_fill(result_pixel, luminance)
264 Возвращает result_pixel
```

<a id="sym-1658168"></a>

## boost::gil::classic_anisotropic_diffusion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 285 · function

```
void boost::gil::classic_anisotropic_diffusion(const InputView & input,const OutputView & output,unsigned int num_iter,double kappa)
```

Передаёт управление anisotropic_diffusion с аргументами input, output, num_iter, laplace_function::stencil_5points{}, brightness_function::identity{}, conductivity::perona_malik_conductivity{kappa}. Сам вызов записан как отдельная инструкция.

AST · строки 285–291

```
288 Вызывает anisotropic_diffusion(input, output, num_iter, laplace_function::stencil_5points{}, brightness_function::identity{}, conductivity::perona_malik_conductivity{kappa})
```

<a id="sym-1658169"></a>

## boost::gil::matlab_anisotropic_diffusion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 294 · function

```
void boost::gil::matlab_anisotropic_diffusion(const InputView & input,const OutputView & output,unsigned int num_iter,double kappa,matlab_connectivity connectivity,matlab_conduction_method conduction_method)
```

AST · строки 294–341

```
299 Если (connectivity == matlab_connectivity::minimal)
301   Если (conduction_method == matlab_conduction_method::exponential)
303     Вызывает anisotropic_diffusion(input, output, num_iter, laplace_function::stencil_5points{}, brightness_function::identity{}, conductivity::gaussian_conductivity{kappa})
307   Иначе
307     Если (conduction_method == matlab_conduction_method::quadratic)
309       Вызывает anisotropic_diffusion(input, output, num_iter, laplace_function::stencil_5points{}, brightness_function::identity{}, conductivity::gaussian_conductivity{kappa})
313     Иначе
315       Выбрасывает исключение — throw std::logic_error("unhandled conduction method found");
318 Иначе
318   Если (connectivity == matlab_connectivity::maximal)
320     Если (conduction_method == matlab_conduction_method::exponential)
322       Вызывает anisotropic_diffusion(input, output, num_iter, laplace_function::stencil_5points{}, brightness_function::identity{}, conductivity::gaussian_conductivity{kappa})
326     Иначе
326       Если (conduction_method == matlab_conduction_method::quadratic)
328         Вызывает anisotropic_diffusion(input, output, num_iter, laplace_function::stencil_5points{}, brightness_function::identity{}, conductivity::gaussian_conductivity{kappa})
332       Иначе
334         Выбрасывает исключение — throw std::logic_error("unhandled conduction method found");
337   Иначе
339     Выбрасывает исключение — throw std::logic_error("unhandled connectivity found");
```

<a id="sym-1658170"></a>

## boost::gil::default_anisotropic_diffusion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 344 · function

```
void boost::gil::default_anisotropic_diffusion(const InputView & input,const OutputView & output,unsigned int num_iter,double kappa)
```

Передаёт управление anisotropic_diffusion с аргументами input, output, num_iter, laplace_function::stencil_9points_standard{}, brightness_function::identity{}, conductivity::gaussian_conductivity{kappa}. Сам вызов записан как отдельная инструкция.

AST · строки 344–349

```
347 Вызывает anisotropic_diffusion(input, output, num_iter, laplace_function::stencil_9points_standard{}, brightness_function::identity{}, conductivity::gaussian_conductivity{kappa})
```

<a id="sym-1658171"></a>

## boost::gil::anisotropic_diffusion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 364 · function

```
void boost::gil::anisotropic_diffusion(const InputView & input,const OutputView & output,unsigned int num_iter,LaplaceStrategy laplace,BrightnessFunction brightness,DiffusivityFunction diffusivity)
```

AST · строки 364–422

```
368 Операция — using input_pixel_type = typename InputView::value_type;
369 Операция — using pixel_type = typename OutputView::value_type;
370 Операция — using channel_type = typename channel_type<pixel_type>::type;
371 Операция — using computation_image = image<pixel_type>;
372 Объявляет — const auto width = input.width();
373 Объявляет — const auto height = input.height();
374 Объявляет — const auto zero_pixel = []() { pixel_type pixel; static_fill(pixel, static_cast<channel_type>(0)); return pixel; }();
380 Объявляет — computation_image result_image(width + 2, height + 2, zero_pixel);
381 Объявляет — auto result = view(result_image);
382 Объявляет — computation_image scratch_result_image(width + 2, height + 2, zero_pixel);
383 Объявляет — auto scratch_result = view(scratch_result_image);
384 Вызывает transform_pixels(input, subimage_view(result, 1, 1, width, height), [](const input_pixel_type& pixel) { pixel_type converted; for (std::size_t i = 0; i < num_channels<pixel_type>{}; ++i) { converted[i] = pixel[i]; } return converted; })
394 Цикл — for (unsigned int iteration = 0; iteration < num_iter; ++iteration)
396   Цикл — for (std::ptrdiff_t relative_y = 0; relative_y < height; ++relative_y)
398     Цикл — for (std::ptrdiff_t relative_x = 0; relative_x < width; ++relative_x)
400       Объявляет — auto x = relative_x + 1;
401       Объявляет — auto y = relative_y + 1;
402       Объявляет — auto stencil = laplace.compute_laplace(result, point_t(x, y));
403       Объявляет — auto brightness_stencil = brightness(stencil);
404       Объявляет — laplace_function::stencil_type<pixel_type> diffusivity_stencil;
405       Вызывает std::transform(brightness_stencil.begin(), brightness_stencil.end(), diffusivity_stencil.begin(), diffusivity)
407       Объявляет — laplace_function::stencil_type<pixel_type> product_stencil;
408       Вызывает std::transform(stencil.begin(), stencil.end(), diffusivity_stencil.begin(), product_stencil.begin(), [](pixel_type lhs, pixel_type rhs) { static_transform(lhs, rhs, lhs, std::multiplies<channel_type>{}); return lhs; })
413       Вызывает static_transform(result(x, y), laplace.reduce(product_stencil), scratch_result(x, y), std::plus<channel_type>{})
417   Объявляет — using std::swap;
418   Вызывает swap(result, scratch_result)
421 Вызывает copy_pixels(subimage_view(result, 1, 1, width, height), output)
```

<a id="sym-1658172"></a>

## boost::gil::anisotropic_diffusion::__anon6ff269ec0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 374 · function

```
boost::gil::anisotropic_diffusion::__anon6ff269ec0802()
```

Лямбда AST · строки 374–379

```
374 Захват лямбды — []
375 Объявляет — pixel_type pixel;
376 Вызывает static_fill(pixel, static_cast<channel_type>(0))
378 Возвращает pixel
```

<a id="sym-1658173"></a>

## boost::gil::anisotropic_diffusion::__anon6ff269ec0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 385 · function

```
boost::gil::anisotropic_diffusion::__anon6ff269ec0902(const input_pixel_type& pixel)
```

Лямбда AST · строки 385–392

```
385 Захват лямбды — []
386 Объявляет — pixel_type converted;
387 Цикл — for (std::size_t i = 0; i < num_channels<pixel_type>{}; ++i)
389   Записывает в converted[i] значение pixel[i]
391 Возвращает converted
```

<a id="sym-1658174"></a>

## boost::gil::anisotropic_diffusion::__anon6ff269ec0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/diffusion.hpp, строка 409 · function

```
boost::gil::anisotropic_diffusion::__anon6ff269ec0a02(pixel_type lhs, pixel_type rhs)
```

Лямбда AST · строки 409–412

```
409 Захват лямбды — []
410 Вызывает static_transform(lhs, rhs, lhs, std::multiplies<channel_type>{})
411 Возвращает lhs
```

<a id="sym-1658175"></a>

## boost::gil::hough_parameter::from_step_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_parameter.hpp, строка 39 · function

```
hough_parameter<T> boost::gil::hough_parameter::from_step_count(T start_point,T neighborhood,std::size_t half_step_count)
```

AST · строки 39–50

```
42 Объявляет — T step_size = neighborhood / half_step_count;
43 Объявляет — std::size_t step_count = half_step_count * 2 + 1;
45 Объявляет — hough_parameter<T> parameter;
46 Записывает в parameter.start_point значение start_point - neighborhood
47 Записывает в parameter.step_size значение step_size
48 Записывает в parameter.step_count значение step_count
49 Возвращает parameter
```

<a id="sym-1658176"></a>

## boost::gil::hough_parameter::from_step_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_parameter.hpp, строка 58 · function

```
hough_parameter<T> boost::gil::hough_parameter::from_step_size(T start_point,T neighborhood,T step_size)
```

AST · строки 58–73

```
60 Объявляет — std::size_t step_count = 2 * static_cast<std::size_t>(std::floor(neighborhood / step_size)) + 1;
68 Объявляет — hough_parameter<T> parameter;
69 Записывает в parameter.start_point значение start_point - step_size * (step_count / 2)
70 Записывает в parameter.step_size значение step_size
71 Записывает в parameter.step_count значение step_count
72 Возвращает parameter
```

<a id="sym-1658177"></a>

## boost::gil::minimum_angle_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_parameter.hpp, строка 86 · function

```
double boost::gil::minimum_angle_step(point_t dimensions)
```

AST · строки 86–90

```
88 Объявляет — auto longer_dimension = dimensions.x > dimensions.y ? dimensions.x : dimensions.y;
89 Возвращает std::atan2(1, longer_dimension)
```

<a id="sym-1658178"></a>

## boost::gil::make_theta_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_parameter.hpp, строка 102 · function

```
hough_parameter<double> boost::gil::make_theta_parameter(double approx_angle,double neighborhood,point_t dimensions)
```

AST · строки 102–111

```
105 Объявляет — auto angle_step = minimum_angle_step(dimensions);
110 Возвращает hough_parameter<double>::from_step_size(approx_angle, neighborhood, angle_step)
```

<a id="sym-1658179"></a>

## boost::gil::hough_line_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_transform.hpp, строка 38 · function

```
void boost::gil::hough_line_transform(InputView const & input_view,OutputView const & accumulator_array,hough_parameter<double> const & theta,hough_parameter<std::ptrdiff_t> const & radius)
```

AST · строки 38–75

```
42 Объявляет — std::ptrdiff_t r_lower_bound = radius.start_point;
43 Объявляет — std::ptrdiff_t r_upper_bound = r_lower_bound + radius.step_size * (radius.step_count - 1);
45 Цикл — for (std::ptrdiff_t y = 0; y < input_view.height(); ++y)
47   Цикл — for (std::ptrdiff_t x = 0; x < input_view.width(); ++x)
49     Если (!input_view(x, y)[0])
51       Переходит к следующей итерации — continue;
54     Цикл — for (std::size_t theta_index = 0; theta_index < theta.step_count; ++theta_index)
56       Объявляет — double theta_current = theta.start_point + theta.step_size * static_cast<double>(theta_index);
58       Объявляет — std::ptrdiff_t current_r = std::llround(static_cast<double>(x) * std::cos(theta_current) + static_cast<double>(y) * std::sin(theta_current));
61       Если (current_r < r_lower_bound || current_r > r_upper_bound)
63         Переходит к следующей итерации — continue;
65       Объявляет — std::size_t r_index = static_cast<std::size_t>( std::llround((current_r - radius.start_point) / radius.step_size));
68       Если (r_index < radius.step_count)
70         Обновляет accumulator_array(theta_index, r_index)[0] операцией += с 1
```

<a id="sym-1658180"></a>

## boost::gil::hough_circle_transform_brute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_transform.hpp, строка 85 · function

```
void boost::gil::hough_circle_transform_brute(ImageView const & input,hough_parameter<std::ptrdiff_t> const & radius_parameter,hough_parameter<std::ptrdiff_t> const & x_parameter,hough_parameter<std::ptrdiff_t> const & y_parameter,ForwardIterator d_first,Rasterizer rasterizer)
```

AST · строки 85–134

```
91 Цикл — for (std::size_t radius_index = 0; radius_index < radius_parameter.step_count; ++radius_index)
93   Объявляет — const auto radius = radius_parameter.start_point + radius_parameter.step_size * static_cast<std::ptrdiff_t>(radius_index);
95   Объявляет — Rasterizer rasterizer{point_t{}, radius};
96   Объявляет — std::vector<point_t> circle_points(rasterizer.point_count());
97   Вызывает rasterizer(circle_points.begin())
99   Вызывает std::sort(circle_points.begin(), circle_points.end(), [](point_t const& lhs, point_t const& rhs) { return lhs.y < rhs.y; })
101   Объявляет — const auto translate = [](std::vector<point_t>& points, point_t offset) { std::transform(points.begin(), points.end(), points.begin(), [offset](point_t point) { return point_t(point.x + offset.x, point.y + offset.y); }); };
108   Объявляет — typename std::iterator_traits<ForwardIterator>::reference current_image = *d_first;
114   Цикл — for (std::size_t x_index = 0; x_index < x_parameter.step_count; ++x_index)
116     Цикл — for (std::size_t y_index = 0; y_index < y_parameter.step_count; ++y_index)
118       Объявляет — const std::ptrdiff_t x = x_parameter.start_point + x_index * x_parameter.step_size;
119       Объявляет — const std::ptrdiff_t y = y_parameter.start_point + y_index * y_parameter.step_size;
121       Объявляет — auto translated_circle = circle_points;
122       Вызывает translate(translated_circle, {x, y})
123       Перебор — for (const auto& point : translated_circle)
125         Если (input(point))
127           Операция — ++current_image(x_index, y_index)[0]
132   Операция — ++d_first
```

<a id="sym-1658181"></a>

## boost::gil::hough_circle_transform_brute::__anon8eb64cbb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_transform.hpp, строка 100 · function

```
boost::gil::hough_circle_transform_brute::__anon8eb64cbb0102(point_t const& lhs, point_t const& rhs)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает lhs.y < rhs.y
```

<a id="sym-1658182"></a>

## boost::gil::hough_circle_transform_brute::__anon8eb64cbb0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_transform.hpp, строка 101 · function

```
boost::gil::hough_circle_transform_brute::__anon8eb64cbb0202(std::vector<point_t>& points, point_t offset)
```

Лямбда AST · строки 101–105

```
101 Захват лямбды — []
102 Вызывает std::transform(points.begin(), points.end(), points.begin(), [offset](point_t point) { return point_t(point.x + offset.x, point.y + offset.y); })
```

<a id="sym-1658183"></a>

## boost::gil::hough_circle_transform_brute::__anon8eb64cbb0202::__anon8eb64cbb0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/image_processing/hough_transform.hpp, строка 102 · function

```
boost::gil::hough_circle_transform_brute::__anon8eb64cbb0202::__anon8eb64cbb0302(point_t point)
```

Лямбда AST · строки 102–104

```
102 Захват лямбды — [offset]
103 Возвращает point_t(point.x + offset.x, point.y + offset.y)
```

<a id="sym-1658184"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/is_allowed.hpp, строка 19 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<bmp_tag> & info,std::true_type)
```

AST · строки 19–72

```
23 Объявляет — bmp_bits_per_pixel::type src_bits_per_pixel = 0;
25 Выбор ветви — switch( info._bits_per_pixel )
27   Ветка 1
28   Ветка 4
29   Ветка 8
31     Если ( info._header_size == bmp_header_size::_win32_info_size && info._compression != bmp_compression::_rle8 && info._compression != bmp_compression::_rle4 )
36       Записывает в src_bits_per_pixel значение 32
38     Иначе
40       Записывает в src_bits_per_pixel значение 24
43     Выходит из ближайшего цикла или switch — break;
46   Ветка 15
47   Ветка 16
49     Записывает в src_bits_per_pixel значение 24
51     Выходит из ближайшего цикла или switch — break;
54   Ветка 24
55   Ветка 32
57     Записывает в src_bits_per_pixel значение info._bits_per_pixel
59     Выходит из ближайшего цикла или switch — break;
61   Ветка default
63     Вызывает io_error( "Pixel size not supported." )
67 Операция — using channel_t = typename channel_traits<typename element_type<typename View::value_type>::type>::value_type;
68 Объявляет — bmp_bits_per_pixel::type dst_bits_per_pixel = detail::unsigned_integral_num_bits< channel_t >::value * num_channels< View >::value;
71 Возвращает ( dst_bits_per_pixel == src_bits_per_pixel )
```

<a id="sym-1658185"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/is_allowed.hpp, строка 75 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<bmp_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–80

```
79 Возвращает true
```

<a id="sym-1658186"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 66 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<bmp_tag> & settings)
```

AST · строки 66–73

```
69 Инициализирует — : backend_t( io_dev , settings ) , _pitch( 0 )
73 Пустое тело функции.
```

<a id="sym-1658187"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 78 · function

```
boost::gil::reader::reader(const Device & io_dev,const ConversionPolicy & cc,const image_read_settings<bmp_tag> & settings)
```

AST · строки 78–89

```
82 Инициализирует — : reader_base< bmp_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings ) , _pitch( 0 )
89 Пустое тело функции.
```

<a id="sym-1658188"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 94 · function

```
void boost::gil::reader::apply(const View & dst_view)
```

AST · строки 94–234

```
96 Если ( this->_info._valid == false )
98   Вызывает io_error( "Image header was not read." )
101 Операция — using is_read_and_convert_t = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
107 Вызывает io_error_if( !detail::is_allowed< View >( this->_info , is_read_and_convert_t() ) , "Image types aren't compatible." )
114 Если ( this->_info._bits_per_pixel < 8 )
116   Записывает в _pitch значение static_cast<long>((( this->_info._width * this->_info._bits_per_pixel ) + 7 ) >> 3 )
118 Иначе
120   Записывает в _pitch значение static_cast<long>( this->_info._width * (( this->_info._bits_per_pixel + 7 ) >> 3 ))
123 Записывает в _pitch значение (_pitch + 3) & ~3
125 Выбор ветви — switch( this->_info._bits_per_pixel )
127   Ветка 1
129     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
131     Вызывает read_palette_image < gray1_image_t::view_t, detail::mirror_bits<byte_vector_t, std::true_type> >(dst_view)
136     Выходит из ближайшего цикла или switch — break;
139   Ветка 4
141     Выбор ветви — switch ( this->_info._compression )
143       Ветка bmp_compression::_rle4
146         Записывает в this->_scanline_length значение 0
148         Вызывает read_palette_image_rle( dst_view )
150         Выходит из ближайшего цикла или switch — break;
153       Ветка bmp_compression::_rgb
155         Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
157         Вызывает read_palette_image < gray4_image_t::view_t, detail::swap_half_bytes<byte_vector_t, std::true_type> >(dst_view)
162         Выходит из ближайшего цикла или switch — break;
165       Ветка default
167         Вызывает io_error( "Unsupported compression mode in BMP file." )
168         Выходит из ближайшего цикла или switch — break;
171     Выходит из ближайшего цикла или switch — break;
174   Ветка 8
176     Выбор ветви — switch ( this->_info._compression )
178       Ветка bmp_compression::_rle8
181         Записывает в this->_scanline_length значение 0
183         Вызывает read_palette_image_rle( dst_view )
184         Выходит из ближайшего цикла или switch — break;
187       Ветка bmp_compression::_rgb
189         Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
191         Вызывает read_palette_image< gray8_image_t::view_t , detail::do_nothing< std::vector< gray8_pixel_t > > > ( dst_view )
194         Выходит из ближайшего цикла или switch — break;
197       Ветка default
199         Вызывает io_error( "Unsupported compression mode in BMP file." )
200         Выходит из ближайшего цикла или switch — break;
204     Выходит из ближайшего цикла или switch — break;
207   Ветка 15
207   Ветка 16
209     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgb8_view_t >::value + 3 ) & ~3
211     Вызывает read_data_15( dst_view )
213     Выходит из ближайшего цикла или switch — break;
216   Ветка 24
218     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgb8_view_t >::value + 3 ) & ~3
220     Вызывает read_data< bgr8_view_t >( dst_view )
222     Выходит из ближайшего цикла или switch — break;
225   Ветка 32
227     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
229     Вызывает read_data< bgra8_view_t >( dst_view )
231     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1658189"></a>

## boost::gil::reader::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 238 · function

```
long boost::gil::reader::get_offset(std::ptrdiff_t pos)
```

AST · строки 238–253

```
240 Если ( this->_info._height > 0 )
243   Возвращает static_cast<long>( ( this->_info._offset + ( this->_info._height - 1 - pos ) * _pitch ))
247 Иначе
249   Возвращает static_cast<long>( ( this->_info._offset + pos * _pitch ))
```

<a id="sym-1658190"></a>

## boost::gil::reader::read_palette_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 259 · function

```
void boost::gil::reader::read_palette_image(const View_Dst & view)
```

AST · строки 259–295

```
261 Вызывает this->read_palette()
263 Операция — using rh_t = detail::row_buffer_helper_view<View_Src>;
264 Операция — using it_t = typename rh_t::iterator_t;
266 Объявляет — rh_t rh( _pitch, true );
269 Объявляет — Byte_Manipulator byte_manipulator;
271 Цикл — for( std::ptrdiff_t y = 0 ; y < this->_settings._dim.y ; ++y )
276   Вызывает this->_io_dev.seek( get_offset( y + this->_settings._top_left.y ))
278   Вызывает this->_io_dev.read( reinterpret_cast< byte_t* >( rh.data() ) , _pitch )
282   Вызывает byte_manipulator( rh.buffer() )
284   Объявляет — typename View_Dst::x_iterator dst_it = view.row_begin( y );
286   Объявляет — it_t it = rh.begin() + this->_settings._top_left.x;
287   Объявляет — it_t end = it + this->_settings._dim.x;
289   Цикл — for( ; it != end; ++it, ++dst_it )
291     Объявляет — unsigned char c = get_color( *it, gray_color_t() );
292     Записывает в *dst_it значение this->_palette[ c ]
```

<a id="sym-1658191"></a>

## boost::gil::reader::read_data_15

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 298 · function

```
void boost::gil::reader::read_data_15(const View & view)
```

AST · строки 298–387

```
300 Объявляет — byte_vector_t row( _pitch );
303 Если ( this->_info._compression == bmp_compression::_bitfield )
305   Записывает в this->_mask.red.mask значение this->_io_dev.read_uint32()
306   Записывает в this->_mask.green.mask значение this->_io_dev.read_uint32()
307   Записывает в this->_mask.blue.mask значение this->_io_dev.read_uint32()
309   Записывает в this->_mask.red.width значение detail::count_ones( this->_mask.red.mask )
310   Записывает в this->_mask.green.width значение detail::count_ones( this->_mask.green.mask )
311   Записывает в this->_mask.blue.width значение detail::count_ones( this->_mask.blue.mask )
313   Записывает в this->_mask.red.shift значение detail::trailing_zeros( this->_mask.red.mask )
314   Записывает в this->_mask.green.shift значение detail::trailing_zeros( this->_mask.green.mask )
315   Записывает в this->_mask.blue.shift значение detail::trailing_zeros( this->_mask.blue.mask )
317 Иначе
317   Если ( this->_info._compression == bmp_compression::_rgb )
319     Выбор ветви — switch( this->_info._bits_per_pixel )
321       Ветка 15
322       Ветка 16
324         Записывает в this->_mask.red.mask значение 0x007C00
324         Записывает в this->_mask.red.width значение 5
324         Записывает в this->_mask.red.shift значение 10
325         Записывает в this->_mask.green.mask значение 0x0003E0
325         Записывает в this->_mask.green.width значение 5
325         Записывает в this->_mask.green.shift значение 5
326         Записывает в this->_mask.blue.mask значение 0x00001F
326         Записывает в this->_mask.blue.width значение 5
326         Записывает в this->_mask.blue.shift значение 0
328         Выходит из ближайшего цикла или switch — break;
331       Ветка 24
332       Ветка 32
334         Записывает в this->_mask.red.mask значение 0xFF0000
334         Записывает в this->_mask.red.width значение 8
334         Записывает в this->_mask.red.shift значение 16
335         Записывает в this->_mask.green.mask значение 0x00FF00
335         Записывает в this->_mask.green.width значение 8
335         Записывает в this->_mask.green.shift значение 8
336         Записывает в this->_mask.blue.mask значение 0x0000FF
336         Записывает в this->_mask.blue.width значение 8
336         Записывает в this->_mask.blue.shift значение 0
338         Выходит из ближайшего цикла или switch — break;
342   Иначе
344     Вызывает io_error( "bmp_reader::apply(): unsupported BMP compression" )
347 Операция — using image_t = rgb8_image_t;
348 Операция — using it_t = typename image_t::view_t::x_iterator;
350 Цикл — for( std::ptrdiff_t y = 0 ; y < this->_settings._dim.y ; ++y )
355   Вызывает this->_io_dev.seek( get_offset( y + this->_settings._top_left.y ))
357   Вызывает this->_io_dev.read( &row.front() , row.size() )
361   Объявляет — image_t img_row( this->_info._width, 1 );
362   Объявляет — image_t::view_t v = gil::view( img_row );
363   Объявляет — it_t it = v.row_begin( 0 );
365   Объявляет — it_t beg = v.row_begin( 0 ) + this->_settings._top_left.x;
366   Объявляет — it_t end = beg + this->_settings._dim.x;
368   Объявляет — byte_t* src = &row.front();
369   Цикл — for( int32_t i = 0 ; i < this->_info._width; ++i, src += 2 )
371     Объявляет — int p = ( src[1] << 8 ) | src[0];
373     Объявляет — int r = ((p & this->_mask.red.mask) >> this->_mask.red.shift) << (8 - this->_mask.red.width);
374     Объявляет — int g = ((p & this->_mask.green.mask) >> this->_mask.green.shift) << (8 - this->_mask.green.width);
375     Объявляет — int b = ((p & this->_mask.blue.mask) >> this->_mask.blue.shift) << (8 - this->_mask.blue.width);
377     Записывает в get_color( it[i], red_t() ) значение static_cast< byte_t >( r )
378     Записывает в get_color( it[i], green_t() ) значение static_cast< byte_t >( g )
379     Записывает в get_color( it[i], blue_t() ) значение static_cast< byte_t >( b )
382   Вызывает this->_cc_policy.read( beg , end , view.row_begin( y ) )
```

<a id="sym-1658192"></a>

## boost::gil::reader::read_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 395 · function

```
void boost::gil::reader::read_data(const View_Dst & view)
```

AST · строки 395–424

```
397 Объявляет — byte_vector_t row( _pitch );
399 Объявляет — View_Src v = interleaved_view( this->_info._width , 1 , (typename View_Src::value_type*) &row.front() , this->_info._width * num_channels< View_Src >::value );
405 Объявляет — typename View_Src::x_iterator beg = v.row_begin( 0 ) + this->_settings._top_left.x;
406 Объявляет — typename View_Src::x_iterator end = beg + this->_settings._dim.x;
408 Цикл — for( std::ptrdiff_t y = 0 ; y < this->_settings._dim.y ; ++y )
413   Вызывает this->_io_dev.seek( get_offset( y + this->_settings._top_left.y ))
415   Вызывает this->_io_dev.read( &row.front() , row.size() )
419   Вызывает this->_cc_policy.read( beg , end , view.row_begin( y ) )
```

<a id="sym-1658193"></a>

## boost::gil::reader::copy_row_if_needed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 429 · function

```
void boost::gil::reader::copy_row_if_needed(const Buffer & buf,const View & view,std::ptrdiff_t y)
```

AST · строки 429–446

```
434 Если ( y >= this->_settings._top_left.y && y < this->_settings._dim.y )
438   Объявляет — typename Buffer::const_iterator beg = buf.begin() + this->_settings._top_left.x;
439   Объявляет — typename Buffer::const_iterator end = beg + this->_settings._dim.x;
441   Вызывает std::copy( beg , end , view.row_begin( y ) )
```

<a id="sym-1658194"></a>

## boost::gil::reader::read_palette_image_rle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 449 · function

```
void boost::gil::reader::read_palette_image_rle(const View_Dst & view)
```

AST · строки 449–628

```
451 Вызывает BOOST_ASSERT( this->_info._compression == bmp_compression::_rle4 || this->_info._compression == bmp_compression::_rle8)
455 Вызывает this->read_palette()
458 Вызывает this->_io_dev.seek( this->_info._offset )
461 Объявляет — std::size_t stream_pos = this->_info._offset;
463 Операция — using Buf_type = std::vector<rgba8_pixel_t>;
464 Объявляет — Buf_type buf( this->_settings._dim.x );
465 Объявляет — Buf_type::iterator dst_it = buf.begin();
466 Объявляет — Buf_type::iterator dst_end = buf.end();
475 Объявляет — std::ptrdiff_t ybeg = 0;
476 Объявляет — std::ptrdiff_t yend = this->_settings._dim.y;
477 Объявляет — std::ptrdiff_t yinc = 1;
478 Если ( this->_info._height > 0 )
480   Записывает в ybeg значение this->_settings._dim.y - 1
481   Записывает в yend значение -1
482   Записывает в yinc значение -1
485 Объявляет — std::ptrdiff_t y = ybeg;
486 Объявляет — bool finished = false;
488 Цикл с условием — while ( !finished )
490   Объявляет — std::ptrdiff_t count = this->_io_dev.read_uint8();
491   Объявляет — std::ptrdiff_t second = this->_io_dev.read_uint8();
492   Обновляет stream_pos операцией += с 2
494   Если ( count )
499     Если ( count > dst_end - dst_it )
501       Записывает в count значение dst_end - dst_it
504     Если ( this->_info._compression == bmp_compression::_rle4 )
506       Объявляет — std::ptrdiff_t cs[2] = { second >> 4, second & 0x0f };
508       Цикл — for( int i = 0; i < count; ++i )
510         Записывает в *dst_it++ значение this->_palette[ cs[i & 1] ]
513     Иначе
515       Цикл — for( int i = 0; i < count; ++i )
517         Записывает в *dst_it++ значение this->_palette[ second ]
521   Иначе
523     Выбор ветви — switch( second )
525       Ветка 0
527         Вызывает copy_row_if_needed( buf, view, y )
529         Обновляет y операцией += с yinc
530         Если ( y == yend )
532           Записывает в finished значение true
534         Иначе
536           Записывает в dst_it значение buf.begin()
537           Записывает в dst_end значение buf.end()
540         Выходит из ближайшего цикла или switch — break;
543       Ветка 1
545         Вызывает copy_row_if_needed( buf, view, y )
546         Записывает в finished значение true
548         Выходит из ближайшего цикла или switch — break;
551       Ветка 2
553         Объявляет — std::ptrdiff_t dx = this->_io_dev.read_uint8();
554         Объявляет — std::ptrdiff_t dy = this->_io_dev.read_uint8() * yinc;
555         Обновляет stream_pos операцией += с 2
557         Если ( dy )
559           Вызывает copy_row_if_needed( buf, view, y )
562         Объявляет — std::ptrdiff_t x = dst_it - buf.begin();
563         Обновляет x операцией += с dx
565         Если ( x > this->_info._width )
567           Вызывает io_error( "Mangled BMP file." )
570         Обновляет y операцией += с dy
571         Если ( yinc > 0 ? y > yend : y < yend )
573           Вызывает io_error( "Mangled BMP file." )
576         Записывает в dst_it значение buf.begin() + x
577         Записывает в dst_end значение buf.end()
579         Выходит из ближайшего цикла или switch — break;
582       Ветка default
584         Записывает в count значение second
587         Если ( count > dst_end - dst_it )
589           Записывает в count значение dst_end - dst_it
592         Если ( this->_info._compression == bmp_compression::_rle4 )
594           Цикл — for( int i = 0; i < count; ++i )
596             Объявляет — uint8_t packed_indices = this->_io_dev.read_uint8();
597             Операция — ++stream_pos
599             Записывает в *dst_it++ значение this->_palette[ packed_indices >> 4 ]
600             Если ( ++i == second )
601               Выходит из ближайшего цикла или switch — break;
603             Записывает в *dst_it++ значение this->_palette[ packed_indices & 0x0f ]
606         Иначе
608           Цикл — for( int i = 0; i < count; ++i )
610             Объявляет — uint8_t c = this->_io_dev.read_uint8();
611             Операция — ++stream_pos
612             Записывает в *dst_it++ значение this->_palette[ c ]
617         Если ( ( stream_pos - get_offset( 0 )) & 1 )
619           Вызывает this->_io_dev.seek( 1, SEEK_CUR )
620           Операция — ++stream_pos
623         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1658195"></a>

## boost::gil::detail::bmp_type_format_checker::bmp_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 641 · function

```
boost::gil::detail::bmp_type_format_checker::bmp_type_format_checker(const bmp_bits_per_pixel::type & bpp)
```

AST · строки 641–643

```
642 Инициализирует — : _bpp( bpp )
643 Пустое тело функции.
```

<a id="sym-1658196"></a>

## boost::gil::detail::bmp_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 646 · function

```
bool boost::gil::detail::bmp_type_format_checker::apply()
```

AST · строки 646–660

```
648 Если ( _bpp < 32 )
650   Возвращает pixels_are_compatible< typename Image::value_type, rgb8_pixel_t >::value ? true : false
654 Иначе
656   Возвращает pixels_are_compatible< typename Image::value_type, rgba8_pixel_t >::value ? true : false
```

<a id="sym-1658197"></a>

## boost::gil::detail::bmp_type_format_checker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 665 · function

```
bmp_type_format_checker & boost::gil::detail::bmp_type_format_checker::operator =(const bmp_type_format_checker &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 665–665

```
665 Возвращает *this
```

<a id="sym-1658198"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 699 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<bmp_tag> & settings)
```

AST · строки 699–705

```
702 Инициализирует — : parent_t( io_dev , settings )
705 Пустое тело функции.
```

<a id="sym-1658199"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/read.hpp, строка 708 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 708–732

```
710 Объявляет — detail::bmp_type_format_checker format_checker( this->_info._bits_per_pixel );
712 Если ( !detail::construct_matched( images , format_checker ))
716   Вызывает io_error( "No matching image type between those of the given any_image and that of the file" )
718 Иначе
720   Вызывает this->init_image( images , this->_settings )
724   Объявляет — detail::dynamic_io_fnobj< detail::bmp_read_is_supported , parent_t > op( this );
728   Вызывает variant2::visit( op ,view( images ) )
```

<a id="sym-1658200"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/reader_backend.hpp, строка 51 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<bmp_tag> & settings)
```

AST · строки 51–71

```
54 Инициализирует — : _io_dev ( io_dev ) , _settings( settings ) , _info() , _scanline_length( 0 ) , _palette()
60 Вызывает read_header()
62 Если ( _settings._dim.x == 0 )
64   Записывает в _settings._dim.x значение _info._width
67 Если ( _settings._dim.y == 0 )
69   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658201"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/reader_backend.hpp, строка 73 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 73–173

```
77 Если ( _io_dev.read_uint16() == 0x424D )
79   Вызывает io_error( "Wrong magic number for bmp file." )
83 Вызывает _io_dev.read_uint32()
86 Вызывает _io_dev.read_uint16()
88 Вызывает _io_dev.read_uint16()
90 Записывает в _info._offset значение _io_dev.read_uint32()
96 Записывает в _info._header_size значение _io_dev.read_uint32()
98 Если ( _info._header_size == bmp_header_size::_win32_info_size )
100   Записывает в _info._width значение _io_dev.read_uint32()
101   Записывает в _info._height значение _io_dev.read_uint32()
103   Если (_info._height < 0)
105     Записывает в _info._height значение -_info._height
106     Записывает в _info._top_down значение true
110   Вызывает _io_dev.read_uint16()
112   Записывает в _info._bits_per_pixel значение _io_dev.read_uint16()
114   Записывает в _info._compression значение _io_dev.read_uint32()
116   Записывает в _info._image_size значение _io_dev.read_uint32()
118   Записывает в _info._horizontal_resolution значение _io_dev.read_uint32()
119   Записывает в _info._vertical_resolution значение _io_dev.read_uint32()
121   Записывает в _info._num_colors значение _io_dev.read_uint32()
122   Записывает в _info._num_important_colors значение _io_dev.read_uint32()
125 Иначе
125   Если ( _info._header_size == bmp_header_size::_os2_info_size )
127     Записывает в _info._width значение static_cast< bmp_image_width::type >( _io_dev.read_uint16() )
128     Записывает в _info._height значение static_cast< bmp_image_height::type >( _io_dev.read_uint16() )
131     Вызывает _io_dev.read_uint16()
133     Записывает в _info._bits_per_pixel значение _io_dev.read_uint16()
135     Записывает в _info._compression значение bmp_compression::_rgb
138     Записывает в _info._image_size значение 0
139     Записывает в _info._horizontal_resolution значение 0
140     Записывает в _info._vertical_resolution значение 0
141     Записывает в _info._num_colors значение 0
142     Записывает в _info._num_important_colors значение 0
144   Иначе
144     Если (_info._header_size > bmp_header_size::_win32_info_size)
149       Записывает в _info._width значение _io_dev.read_uint32()
150       Записывает в _info._height значение _io_dev.read_uint32()
153       Вызывает _io_dev.read_uint16()
155       Записывает в _info._bits_per_pixel значение _io_dev.read_uint16()
157       Записывает в _info._compression значение _io_dev.read_uint32()
159       Записывает в _info._image_size значение _io_dev.read_uint32()
161       Записывает в _info._horizontal_resolution значение _io_dev.read_uint32()
162       Записывает в _info._vertical_resolution значение _io_dev.read_uint32()
164       Записывает в _info._num_colors значение _io_dev.read_uint32()
165       Записывает в _info._num_important_colors значение _io_dev.read_uint32()
167     Иначе
169       Вызывает io_error( "Invalid BMP info header." )
172 Записывает в _info._valid значение true
```

<a id="sym-1658202"></a>

## boost::gil::reader_backend::read_palette

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/reader_backend.hpp, строка 175 · function

```
void boost::gil::reader_backend::read_palette()
```

AST · строки 175–200

```
177 Объявляет — int entries = this->_info._num_colors;
179 Если ( entries == 0 )
181   Записывает в entries значение 1u << this->_info._bits_per_pixel
184 Вызывает _palette.resize( entries, rgba8_pixel_t(0, 0, 0, 0))
186 Цикл — for( int i = 0; i < entries; ++i )
188   Записывает в get_color( _palette[i], blue_t() ) значение _io_dev.read_uint8()
189   Записывает в get_color( _palette[i], green_t() ) значение _io_dev.read_uint8()
190   Записывает в get_color( _palette[i], red_t() ) значение _io_dev.read_uint8()
194   Если ( _info._header_size == bmp_header_size::_win32_info_size )
196     Вызывает _io_dev.read_uint8()
```

<a id="sym-1658203"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/reader_backend.hpp, строка 203 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 203–223

```
205 Если ( _settings._dim.x > 0 )
207   Если ( img_dim.x < _settings._dim.x )
207     Вызывает io_error( "Supplied image is too small" )
209 Иначе
211   Если ( img_dim.x < _info._width )
211     Вызывает io_error( "Supplied image is too small" )
215 Если ( _settings._dim.y > 0 )
217   Если ( img_dim.y < _settings._dim.y )
217     Вызывает io_error( "Supplied image is too small" )
219 Иначе
221   Если ( img_dim.y < _info._height )
221     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658204"></a>

## boost::gil::scanline_reader::scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 52 · function

```
boost::gil::scanline_reader::scanline_reader(Device & device,const image_read_settings<bmp_tag> & settings)
```

AST · строки 52–62

```
55 Инициализирует — : backend_t( device , settings ) , _pitch( 0 )
61 Вызывает initialize()
```

<a id="sym-1658205"></a>

## boost::gil::scanline_reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 65 · function

```
void boost::gil::scanline_reader::read(byte_t * dst,int pos)
```

AST · строки 65–87

```
68 Объявляет — long offset = 0;
70 Если ( this->_info._height > 0 )
73   Записывает в offset значение this->_info._offset + ( this->_info._height - 1 - pos ) * this->_pitch
76 Иначе
78   Записывает в offset значение this->_info._offset + pos * _pitch
82 Вызывает this->_io_dev.seek( offset )
86 Вызывает _read_function(this, dst)
```

<a id="sym-1658206"></a>

## boost::gil::scanline_reader::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 90 · function

```
void boost::gil::scanline_reader::skip(byte_t *,int)
```

AST · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-1658207"></a>

## boost::gil::scanline_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 95 · function

```
iterator_t boost::gil::scanline_reader::begin()
```

Возвращает результат iterator_t с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает iterator_t( *this )
```

<a id="sym-1658208"></a>

## boost::gil::scanline_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 96 · function

```
iterator_t boost::gil::scanline_reader::end()
```

Возвращает результат iterator_t с аргументами  *this, this->_info._height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает iterator_t( *this, this->_info._height )
```

<a id="sym-1658209"></a>

## boost::gil::scanline_reader::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 100 · function

```
void boost::gil::scanline_reader::initialize()
```

AST · строки 100–267

```
102 Если ( this->_info._bits_per_pixel < 8 )
104   Записывает в _pitch значение (( this->_info._width * this->_info._bits_per_pixel ) + 7 ) >> 3
106 Иначе
108   Записывает в _pitch значение this->_info._width * (( this->_info._bits_per_pixel + 7 ) >> 3)
111 Записывает в _pitch значение (_pitch + 3) & ~3
115 Выбор ветви — switch( this->_info._bits_per_pixel )
117   Ветка 1
119     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
121     Вызывает read_palette()
122     Вызывает _buffer.resize( _pitch )
124     Записывает в _read_function значение std::mem_fn(&this_t::read_1_bit_row)
126     Выходит из ближайшего цикла или switch — break;
129   Ветка 4
131     Выбор ветви — switch( this->_info._compression )
133       Ветка bmp_compression::_rle4
135         Вызывает io_error( "Cannot read run-length encoded images in iterator mode. Try to read as whole image." )
137         Выходит из ближайшего цикла или switch — break;
140       Ветка bmp_compression::_rgb
142         Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
144         Вызывает read_palette()
145         Вызывает _buffer.resize( _pitch )
147         Записывает в _read_function значение std::mem_fn(&this_t::read_4_bits_row)
149         Выходит из ближайшего цикла или switch — break;
152       Ветка default
154         Вызывает io_error( "Unsupported compression mode in BMP file." )
158     Выходит из ближайшего цикла или switch — break;
161   Ветка 8
163     Выбор ветви — switch( this->_info._compression )
165       Ветка bmp_compression::_rle8
167         Вызывает io_error( "Cannot read run-length encoded images in iterator mode. Try to read as whole image." )
169         Выходит из ближайшего цикла или switch — break;
171       Ветка bmp_compression::_rgb
173         Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
175         Вызывает read_palette()
176         Вызывает _buffer.resize( _pitch )
178         Записывает в _read_function значение std::mem_fn(&this_t::read_8_bits_row)
180         Выходит из ближайшего цикла или switch — break;
183       Ветка default
183         Вызывает io_error( "Unsupported compression mode in BMP file." )
183         Выходит из ближайшего цикла или switch — break;
186     Выходит из ближайшего цикла или switch — break;
189   Ветка 15
190   Ветка 16
192     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgb8_view_t >::value + 3 ) & ~3
194     Вызывает _buffer.resize( _pitch )
196     Если ( this->_info._compression == bmp_compression::_bitfield )
198       Записывает в this->_mask.red.mask значение this->_io_dev.read_uint32()
199       Записывает в this->_mask.green.mask значение this->_io_dev.read_uint32()
200       Записывает в this->_mask.blue.mask значение this->_io_dev.read_uint32()
202       Записывает в this->_mask.red.width значение detail::count_ones( this->_mask.red.mask )
203       Записывает в this->_mask.green.width значение detail::count_ones( this->_mask.green.mask )
204       Записывает в this->_mask.blue.width значение detail::count_ones( this->_mask.blue.mask )
206       Записывает в this->_mask.red.shift значение detail::trailing_zeros( this->_mask.red.mask )
207       Записывает в this->_mask.green.shift значение detail::trailing_zeros( this->_mask.green.mask )
208       Записывает в this->_mask.blue.shift значение detail::trailing_zeros( this->_mask.blue.mask )
210     Иначе
210       Если ( this->_info._compression == bmp_compression::_rgb )
212         Выбор ветви — switch( this->_info._bits_per_pixel )
214           Ветка 15
215           Ветка 16
217             Записывает в this->_mask.red.mask значение 0x007C00
217             Записывает в this->_mask.red.width значение 5
217             Записывает в this->_mask.red.shift значение 10
218             Записывает в this->_mask.green.mask значение 0x0003E0
218             Записывает в this->_mask.green.width значение 5
218             Записывает в this->_mask.green.shift значение 5
219             Записывает в this->_mask.blue.mask значение 0x00001F
219             Записывает в this->_mask.blue.width значение 5
219             Записывает в this->_mask.blue.shift значение 0
221             Выходит из ближайшего цикла или switch — break;
224           Ветка 24
225           Ветка 32
227             Записывает в this->_mask.red.mask значение 0xFF0000
227             Записывает в this->_mask.red.width значение 8
227             Записывает в this->_mask.red.shift значение 16
228             Записывает в this->_mask.green.mask значение 0x00FF00
228             Записывает в this->_mask.green.width значение 8
228             Записывает в this->_mask.green.shift значение 8
229             Записывает в this->_mask.blue.mask значение 0x0000FF
229             Записывает в this->_mask.blue.width значение 8
229             Записывает в this->_mask.blue.shift значение 0
231             Выходит из ближайшего цикла или switch — break;
235       Иначе
237         Вызывает io_error( "Unsupported BMP compression." )
241     Записывает в _read_function значение std::mem_fn(&this_t::read_15_bits_row)
243     Выходит из ближайшего цикла или switch — break;
246   Ветка 24
248     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgb8_view_t >::value + 3 ) & ~3
249     Записывает в _read_function значение std::mem_fn(&this_t::read_row)
251     Выходит из ближайшего цикла или switch — break;
254   Ветка 32
256     Записывает в this->_scanline_length значение ( this->_info._width * num_channels< rgba8_view_t >::value + 3 ) & ~3
257     Записывает в _read_function значение std::mem_fn(&this_t::read_row)
259     Выходит из ближайшего цикла или switch — break;
262   Ветка default
264     Вызывает io_error( "Unsupported bits per pixel." )
```

<a id="sym-1658210"></a>

## boost::gil::scanline_reader::read_palette

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 269 · function

```
void boost::gil::scanline_reader::read_palette()
```

AST · строки 269–300

```
271 Если ( this->_palette.size() > 0 )
274   Завершает вызов без значения
277 Объявляет — int entries = this->_info._num_colors;
279 Если ( entries == 0 )
281   Записывает в entries значение 1u << this->_info._bits_per_pixel
284 Вызывает this->_palette.resize( entries, rgba8_pixel_t(0,0,0,0) )
286 Цикл — for( int i = 0; i < entries; ++i )
288   Записывает в get_color( this->_palette[i], blue_t() ) значение this->_io_dev.read_uint8()
289   Записывает в get_color( this->_palette[i], green_t() ) значение this->_io_dev.read_uint8()
290   Записывает в get_color( this->_palette[i], red_t() ) значение this->_io_dev.read_uint8()
294   Если ( this->_info._header_size == bmp_header_size::_win32_info_size )
296     Вызывает this->_io_dev.read_uint8()
```

<a id="sym-1658211"></a>

## boost::gil::scanline_reader::read_bit_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 303 · function

```
void boost::gil::scanline_reader::read_bit_row(byte_t * dst)
```

AST · строки 303–332

```
305 Операция — using src_view_t = View;
306 Операция — using dst_view_t = rgba8_image_t::view_t;
308 Объявляет — src_view_t src_view = interleaved_view( this->_info._width , 1 , (typename src_view_t::x_iterator) &_buffer.front() , this->_pitch );
314 Объявляет — dst_view_t dst_view = interleaved_view( this->_info._width , 1 , (typename dst_view_t::value_type*) dst , num_channels< dst_view_t >::value * this->_info._width );
321 Объявляет — typename src_view_t::x_iterator src_it = src_view.row_begin( 0 );
322 Объявляет — typename dst_view_t::x_iterator dst_it = dst_view.row_begin( 0 );
324 Цикл — for( dst_view_t::x_coord_t i = 0 ; i < this->_info._width ; ++i, src_it++, dst_it++ )
329   Объявляет — unsigned char c = get_color( *src_it, gray_color_t() );
330   Записывает в *dst_it значение this->_palette[c]
```

<a id="sym-1658212"></a>

## boost::gil::scanline_reader::read_1_bit_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 335 · function

```
void boost::gil::scanline_reader::read_1_bit_row(byte_t * dst)
```

AST · строки 335–341

```
337 Вызывает this->_io_dev.read( &_buffer.front(), _pitch )
338 Вызывает _mirror_bits( _buffer )
340 Вызывает read_bit_row< gray1_image_t::view_t >( dst )
```

<a id="sym-1658213"></a>

## boost::gil::scanline_reader::read_4_bits_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 344 · function

```
void boost::gil::scanline_reader::read_4_bits_row(byte_t * dst)
```

AST · строки 344–350

```
346 Вызывает this->_io_dev.read( &_buffer.front(), _pitch )
347 Вызывает _swap_half_bytes( _buffer )
349 Вызывает read_bit_row< gray4_image_t::view_t >( dst )
```

<a id="sym-1658214"></a>

## boost::gil::scanline_reader::read_8_bits_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 353 · function

```
void boost::gil::scanline_reader::read_8_bits_row(byte_t * dst)
```

AST · строки 353–358

```
355 Вызывает this->_io_dev.read( &_buffer.front(), _pitch )
357 Вызывает read_bit_row< gray8_image_t::view_t >( dst )
```

<a id="sym-1658215"></a>

## boost::gil::scanline_reader::read_15_bits_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 361 · function

```
void boost::gil::scanline_reader::read_15_bits_row(byte_t * dst)
```

AST · строки 361–392

```
363 Операция — using dst_view_t = rgb8_view_t;
365 Объявляет — dst_view_t dst_view = interleaved_view( this->_info._width , 1 , (typename dst_view_t::value_type*) dst , this->_pitch );
371 Объявляет — typename dst_view_t::x_iterator dst_it = dst_view.row_begin( 0 );
374 Объявляет — byte_t* src = &_buffer.front();
375 Вызывает this->_io_dev.read( src, _pitch )
377 Цикл — for( dst_view_t::x_coord_t i = 0 ; i < this->_info._width ; ++i, src += 2 )
382   Объявляет — int p = ( src[1] << 8 ) | src[0];
384   Объявляет — int r = ((p & this->_mask.red.mask) >> this->_mask.red.shift) << (8 - this->_mask.red.width);
385   Объявляет — int g = ((p & this->_mask.green.mask) >> this->_mask.green.shift) << (8 - this->_mask.green.width);
386   Объявляет — int b = ((p & this->_mask.blue.mask) >> this->_mask.blue.shift) << (8 - this->_mask.blue.width);
388   Записывает в get_color( dst_it[i], red_t() ) значение static_cast< byte_t >( r )
389   Записывает в get_color( dst_it[i], green_t() ) значение static_cast< byte_t >( g )
390   Записывает в get_color( dst_it[i], blue_t() ) значение static_cast< byte_t >( b )
```

<a id="sym-1658216"></a>

## boost::gil::scanline_reader::read_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/scanline_read.hpp, строка 394 · function

```
void boost::gil::scanline_reader::read_row(byte_t * dst)
```

Передаёт управление this->_io_dev.read с аргументами  dst, _pitch . Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает this->_io_dev.read( dst, _pitch )
```

<a id="sym-1658217"></a>

## boost::gil::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/write.hpp, строка 59 · function

```
boost::gil::writer::writer(const Device & io_dev,const image_write_info<bmp_tag> & info)
```

AST · строки 59–65

```
62 Инициализирует — : backend_t( io_dev , info )
65 Пустое тело функции.
```

<a id="sym-1658218"></a>

## boost::gil::writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/write.hpp, строка 68 · function

```
void boost::gil::writer::apply(const View & view)
```

Передаёт управление write с аргументами  view . Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает write( view )
```

<a id="sym-1658219"></a>

## boost::gil::writer::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/write.hpp, строка 78 · function

```
void boost::gil::writer::write(const View & view)
```

AST · строки 78–137

```
95 Объявляет — int bpp = num_channels< View >::value * 8;
96 Объявляет — int entries = 0;
107 Объявляет — std::size_t spn = ( view.width() * num_channels< View >::value + 3 ) & ~3;
108 Объявляет — std::size_t ofs = bmp_header_size::_size + bmp_header_size::_win32_info_size + entries * 4;
112 Объявляет — std::size_t siz = ofs + spn * view.height();
115 Вызывает this->_io_dev.write_uint16( bmp_signature )
116 Вызывает this->_io_dev.write_uint32( (uint32_t) siz )
117 Вызывает this->_io_dev.write_uint16( 0 )
118 Вызывает this->_io_dev.write_uint16( 0 )
119 Вызывает this->_io_dev.write_uint32( (uint32_t) ofs )
122 Вызывает this->_io_dev.write_uint32( bmp_header_size::_win32_info_size )
123 Вызывает this->_io_dev.write_uint32( static_cast< uint32_t >( view.width() ))
124 Вызывает this->_io_dev.write_uint32( static_cast< uint32_t >( view.height() ))
125 Вызывает this->_io_dev.write_uint16( 1 )
126 Вызывает this->_io_dev.write_uint16( static_cast< uint16_t >( bpp ))
127 Вызывает this->_io_dev.write_uint32( bmp_compression::_rgb )
128 Вызывает this->_io_dev.write_uint32( 0 )
129 Вызывает this->_io_dev.write_uint32( 0 )
130 Вызывает this->_io_dev.write_uint32( 0 )
131 Вызывает this->_io_dev.write_uint32( entries )
132 Вызывает this->_io_dev.write_uint32( 0 )
134 Вызывает write_image< View , typename detail::get_bgr_cs< num_channels< View >::value >::type >( view, spn )
```

<a id="sym-1658220"></a>

## boost::gil::writer::write_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/write.hpp, строка 143 · function

```
void boost::gil::writer::write_image(const View & view,const std::size_t spn)
```

AST · строки 143–171

```
147 Объявляет — byte_vector_t buffer( spn );
148 Вызывает std::fill( buffer.begin(), buffer.end(), 0 )
151 Объявляет — BMP_View row = interleaved_view( view.width() , 1 , (typename BMP_View::value_type*) &buffer.front() , spn );
157 Цикл — for( typename View::y_coord_t y = view.height() - 1; y > -1; --y )
159   Вызывает copy_pixels( subimage_view( view , 0 , (int) y , (int) view.width() , 1 ) , row )
168   Вызывает this->_io_dev.write( &buffer.front(), spn )
```

<a id="sym-1658221"></a>

## boost::gil::dynamic_image_writer::dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/write.hpp, строка 189 · function

```
boost::gil::dynamic_image_writer::dynamic_image_writer(const Device & io_dev,const image_write_info<bmp_tag> & info)
```

AST · строки 189–195

```
192 Инициализирует — : parent_t( io_dev , info )
195 Пустое тело функции.
```

<a id="sym-1658222"></a>

## boost::gil::dynamic_image_writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/write.hpp, строка 198 · function

```
void boost::gil::dynamic_image_writer::apply(const any_image_view<Views...> & views)
```

AST · строки 198–207

```
200 Объявляет — detail::dynamic_io_fnobj< detail::bmp_write_is_supported , parent_t > op( this );
204 Вызывает variant2::visit( op ,views )
```

<a id="sym-1658223"></a>

## boost::gil::writer_backend::writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/detail/writer_backend.hpp, строка 34 · function

```
boost::gil::writer_backend::writer_backend(const Device & io_dev,const image_write_info<bmp_tag> & info)
```

AST · строки 34–39

```
37 Инициализирует — : _io_dev( io_dev ) , _info ( info )
39 Пустое тело функции.
```

<a id="sym-1658224"></a>

## boost::gil::bmp_read_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 19 · function

```
point_t boost::gil::bmp_read_dimensions(String const & filename)
```

AST · строки 19–24

```
21 Операция — using backend_t = typename get_reader_backend<String, bmp_tag>::type;
22 Объявляет — backend_t backend = read_image_info(filename, bmp_tag());
23 Возвращает { backend._info._width, backend._info._height }
```

<a id="sym-1658225"></a>

## boost::gil::bmp_read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 35 · function

```
void boost::gil::bmp_read_view(const String & filename,const View & view)
```

AST · строки 35–43

```
39 Вызывает read_view( filename , view , bmp_tag() )
```

<a id="sym-1658226"></a>

## boost::gil::bmp_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 54 · function

```
void boost::gil::bmp_read_image(const String & filename,Image & img)
```

AST · строки 54–62

```
58 Вызывает read_image( filename , img , bmp_tag() )
```

<a id="sym-1658227"></a>

## boost::gil::bmp_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 72 · function

```
void boost::gil::bmp_read_and_convert_view(const String & filename,const View & view,CC cc)
```

AST · строки 72–82

```
77 Вызывает read_and_convert_view( filename , view , cc , bmp_tag() )
```

<a id="sym-1658228"></a>

## boost::gil::bmp_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 91 · function

```
void boost::gil::bmp_read_and_convert_view(const String & filename,const View & view)
```

AST · строки 91–99

```
95 Вызывает read_and_convert_view( filename , view , bmp_tag() )
```

<a id="sym-1658229"></a>

## boost::gil::bmp_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 109 · function

```
void boost::gil::bmp_read_and_convert_image(const String & filename,Image & img,CC cc)
```

AST · строки 109–119

```
114 Вызывает read_and_convert_image( filename , img , cc , bmp_tag() )
```

<a id="sym-1658230"></a>

## boost::gil::bmp_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 128 · function

```
void boost::gil::bmp_read_and_convert_image(const String filename,Image & img)
```

AST · строки 128–136

```
132 Вызывает read_and_convert_image( filename , img , bmp_tag() )
```

<a id="sym-1658231"></a>

## boost::gil::bmp_write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/old.hpp, строка 147 · function

```
void boost::gil::bmp_write_view(const String & filename,const View & view)
```

AST · строки 147–155

```
151 Вызывает write_view( filename , view , bmp_tag() )
```

<a id="sym-1658232"></a>

## boost::gil::image_read_info::image_read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/tags.hpp, строка 76 · function

```
boost::gil::image_read_info::image_read_info()
```

AST · строки 76–79

```
77 Инициализирует — : _top_down(false) , _valid( false )
79 Пустое тело функции.
```

<a id="sym-1658233"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/tags.hpp, строка 132 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 132–134

```
133 Инициализирует — : image_read_settings_base()
134 Пустое тело функции.
```

<a id="sym-1658234"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/bmp/tags.hpp, строка 139 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim)
```

AST · строки 139–145

```
142 Инициализирует — : image_read_settings_base( top_left , dim )
145 Пустое тело функции.
```

<a id="sym-1658235"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/is_allowed.hpp, строка 18 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<jpeg_tag> & info,std::true_type)
```

AST · строки 18–33

```
22 Если ( info._color_space == JCS_YCbCr )
25   Возвращает ( is_read_supported< typename View::value_type , jpeg_tag >::_color_space == JCS_RGB )
30 Возвращает ( is_read_supported< typename View::value_type , jpeg_tag >::_color_space == info._color_space )
```

<a id="sym-1658236"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/is_allowed.hpp, строка 36 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<jpeg_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–41

```
40 Возвращает true
```

<a id="sym-1658237"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 65 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<jpeg_tag> & settings)
```

AST · строки 65–75

```
68 Инициализирует — : reader_base< jpeg_tag , ConversionPolicy >() , backend_t( io_dev , settings )
75 Пустое тело функции.
```

<a id="sym-1658238"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 80 · function

```
boost::gil::reader::reader(const Device & io_dev,const typename ConversionPolicy::color_converter_type & cc,const image_read_settings<jpeg_tag> & settings)
```

AST · строки 80–90

```
84 Инициализирует — : reader_base< jpeg_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings )
90 Пустое тело функции.
```

<a id="sym-1658239"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 93 · function

```
void boost::gil::reader::apply(const View & view)
```

AST · строки 93–155

```
96 Если ( setjmp( this->_mark ))
98   Вызывает this->raise_error()
101 Записывает в this->get()->dct_method значение this->_settings._dct_method
103 Операция — using is_read_and_convert_t = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
109 Вызывает io_error_if( !detail::is_allowed< View >( this->_info , is_read_and_convert_t() ) , "Image types aren't compatible." )
115 Если ( jpeg_start_decompress( this->get() ) == false )
117   Вызывает io_error( "Cannot start decompression." )
120 Выбор ветви — switch( this->_info._color_space )
122   Ветка JCS_GRAYSCALE
124     Записывает в this->_scanline_length значение this->_info._width
125     Вызывает read_rows< gray8_pixel_t >( view )
127     Выходит из ближайшего цикла или switch — break;
130   Ветка JCS_RGB
132   Ветка JCS_YCbCr
134     Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb8_view_t >::value
136     Вызывает read_rows< rgb8_pixel_t >( view )
137     Выходит из ближайшего цикла или switch — break;
140   Ветка JCS_CMYK
142   Ветка JCS_YCCK
144     Записывает в this->get()->out_color_space значение JCS_CMYK
145     Записывает в this->_scanline_length значение this->_info._width * num_channels< cmyk8_view_t >::value
147     Вызывает read_rows< cmyk8_pixel_t >( view )
149     Выходит из ближайшего цикла или switch — break;
151   Ветка default
151     Вызывает io_error( "Unsupported jpeg color space." )
154 Вызывает jpeg_finish_decompress ( this->get() )
```

<a id="sym-1658240"></a>

## boost::gil::reader::read_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 162 · function

```
void boost::gil::reader::read_rows(const View & view)
```

AST · строки 162–220

```
164 Операция — using buffer_t = std::vector<ImagePixel>;
165 Объявляет — buffer_t buffer( this->_info._width );
171 Если ( setjmp( this->_mark ))
173   Вызывает this->raise_error()
177 Объявляет — JSAMPLE *row_adr = reinterpret_cast< JSAMPLE* >( &buffer[0] );
180 Цикл — for( int y = 0; y < this->_settings._top_left.y; ++y )
182   Вызывает io_error_if( jpeg_read_scanlines( this->get() , &row_adr , 1 ) !=1 , "jpeg_read_scanlines: fail to read JPEG file" )
191 Цикл — for( int y = 0; y < view.height(); ++y )
193   Вызывает io_error_if( jpeg_read_scanlines( this->get() , &row_adr , 1 ) != 1 , "jpeg_read_scanlines: fail to read JPEG file" )
200   Объявляет — typename buffer_t::iterator beg = buffer.begin() + this->_settings._top_left.x;
201   Объявляет — typename buffer_t::iterator end = beg + this->_settings._dim.x;
203   Вызывает this->_cc_policy.read( beg , end , view.row_begin( y ) )
210 Цикл с условием — while( this->get()->output_scanline < this->get()->image_height )
212   Вызывает io_error_if( jpeg_read_scanlines( this->get() , &row_adr , 1 ) !=1 , "jpeg_read_scanlines: fail to read JPEG file" )
```

<a id="sym-1658241"></a>

## boost::gil::detail::jpeg_type_format_checker::jpeg_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 227 · function

```
boost::gil::detail::jpeg_type_format_checker::jpeg_type_format_checker(jpeg_color_space::type color_space)
```

AST · строки 227–229

```
228 Инициализирует — : _color_space( color_space )
229 Пустое тело функции.
```

<a id="sym-1658242"></a>

## boost::gil::detail::jpeg_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 232 · function

```
bool boost::gil::detail::jpeg_type_format_checker::apply()
```

AST · строки 232–237

```
234 Возвращает is_read_supported< typename get_pixel_type< typename Image::view_t >::type , jpeg_tag >::_color_space == _color_space
```

<a id="sym-1658243"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 271 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<jpeg_tag> & settings)
```

AST · строки 271–277

```
274 Инициализирует — : parent_t( io_dev , settings )
277 Пустое тело функции.
```

<a id="sym-1658244"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/read.hpp, строка 280 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 280–307

```
282 Объявляет — detail::jpeg_type_format_checker format_checker( this->_info._color_space != JCS_YCbCr ? this->_info._color_space : JCS_RGB );
287 Если ( !detail::construct_matched( images , format_checker ))
291   Вызывает io_error( "No matching image type between those of the given any_image and that of the file" )
293 Иначе
295   Вызывает this->init_image( images , this->_settings )
299   Объявляет — detail::dynamic_io_fnobj< detail::jpeg_read_is_supported , parent_t > op( this );
303   Вызывает variant2::visit( op , view( images ) )
```

<a id="sym-1658245"></a>

## boost::gil::detail::jpeg_decompress_wrapper::jpeg_decompress_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 41 · function

```
boost::gil::detail::jpeg_decompress_wrapper::jpeg_decompress_wrapper()
```

AST · строки 41–45

```
42 Инициализирует — : _jpeg_decompress_ptr( new jpeg_decompress_struct() , jpeg_decompress_deleter )
45 Пустое тело функции.
```

<a id="sym-1658246"></a>

## boost::gil::detail::jpeg_decompress_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 47 · function

```
jpeg_decompress_struct * boost::gil::detail::jpeg_decompress_wrapper::get()
```

Возвращает результат _jpeg_decompress_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает _jpeg_decompress_ptr.get()
```

<a id="sym-1658247"></a>

## boost::gil::detail::jpeg_decompress_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 48 · function

```
const jpeg_decompress_struct * boost::gil::detail::jpeg_decompress_wrapper::get() const
```

Возвращает результат _jpeg_decompress_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает _jpeg_decompress_ptr.get()
```

<a id="sym-1658248"></a>

## boost::gil::detail::jpeg_decompress_wrapper::jpeg_decompress_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 52 · function

```
void boost::gil::detail::jpeg_decompress_wrapper::jpeg_decompress_deleter(jpeg_decompress_struct * jpeg_decompress_ptr)
```

AST · строки 52–61

```
54 Если ( jpeg_decompress_ptr )
56   Вызывает jpeg_destroy_decompress( jpeg_decompress_ptr )
58   Операция — delete jpeg_decompress_ptr
59   Записывает в jpeg_decompress_ptr значение nullptr
```

<a id="sym-1658249"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 89 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<jpeg_tag> & settings)
```

AST · строки 89–145

```
92 Инициализирует — : _io_dev( io_dev ) , _settings( settings ) , _info() , _scanline_length( 0 )
98 Записывает в get()->err значение jpeg_std_error( &_jerr )
99 Записывает в get()->client_data значение this
102 Записывает в _jerr.error_exit значение &reader_backend::error_exit
104 Если ( setjmp( _mark ))
106   Вызывает raise_error()
109 Записывает в _src._jsrc.bytes_in_buffer значение 0
110 Записывает в _src._jsrc.next_input_byte значение buffer_
111 Записывает в _src._jsrc.init_source значение reinterpret_cast< void(*) ( j_decompress_ptr )>( &reader_backend< Device, jpeg_tag >::init_device )
112 Записывает в _src._jsrc.fill_input_buffer значение reinterpret_cast< boolean(*)( j_decompress_ptr )>( &reader_backend< Device, jpeg_tag >::fill_buffer )
113 Записывает в _src._jsrc.skip_input_data значение reinterpret_cast< void(*) ( j_decompress_ptr , long num_bytes ) >( &reader_backend< Device, jpeg_tag >::skip_input_data )
116 Записывает в _src._jsrc.term_source значение reinterpret_cast< void(*) ( j_decompress_ptr ) >( &reader_backend< Device, jpeg_tag >::close_device )
117 Записывает в _src._jsrc.resync_to_restart значение jpeg_resync_to_restart
118 Записывает в _src._this значение this
120 Вызывает jpeg_create_decompress( get() )
122 Записывает в get()->src значение &_src._jsrc
124 Вызывает jpeg_read_header( get() , TRUE )
128 Вызывает io_error_if( get()->data_precision != 8 , "Image file is not supported." )
133 Вызывает read_header()
136 Если ( _settings._dim.x == 0 )
138   Записывает в _settings._dim.x значение _info._width
141 Если ( _settings._dim.y == 0 )
143   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658250"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 148 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 148–177

```
150 Записывает в _info._width значение get()->image_width
151 Записывает в _info._height значение get()->image_height
152 Записывает в _info._num_components значение get()->num_components
153 Записывает в _info._color_space значение get()->jpeg_color_space
154 Записывает в _info._data_precision значение get()->data_precision
156 Записывает в _info._density_unit значение get()->density_unit
157 Записывает в _info._x_density значение get()->X_density
158 Записывает в _info._y_density значение get()->Y_density
163 Вызывает jpeg_calc_output_dimensions( get() )
165 Объявляет — double units_conversion = 0;
166 Если (get()->density_unit == 1)
168   Записывает в units_conversion значение 25.4
170 Иначе
170   Если (get()->density_unit == 2)
172     Записывает в units_conversion значение 10
175 Записывает в _info._pixel_width_mm значение get()->X_density ? (get()->output_width / double(get()->X_density)) * units_conversion : 0
176 Записывает в _info._pixel_height_mm значение get()->Y_density ? (get()->output_height / double(get()->Y_density)) * units_conversion : 0
```

<a id="sym-1658251"></a>

## boost::gil::reader_backend::get_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 180 · function

```
const image_read_settings<jpeg_tag> & boost::gil::reader_backend::get_settings()
```

Границы Ctags · строки 180–183

```
182 Возвращает _settings
```

<a id="sym-1658252"></a>

## boost::gil::reader_backend::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 186 · function

```
const image_read_info<jpeg_tag> & boost::gil::reader_backend::get_info()
```

Границы Ctags · строки 186–189

```
188 Возвращает _info
```

<a id="sym-1658253"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 192 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 192–212

```
194 Если ( _settings._dim.x > 0 )
196   Если ( img_dim.x < _settings._dim.x )
196     Вызывает io_error( "Supplied image is too small" )
198 Иначе
200   Если ( (jpeg_image_width::type) img_dim.x < _info._width )
200     Вызывает io_error( "Supplied image is too small" )
204 Если ( _settings._dim.y > 0 )
206   Если ( img_dim.y < _settings._dim.y )
206     Вызывает io_error( "Supplied image is too small" )
208 Иначе
210   Если ( (jpeg_image_height::type) img_dim.y < _info._height )
210     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658254"></a>

## boost::gil::reader_backend::error_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 229 · function

```
void boost::gil::reader_backend::error_exit(j_common_ptr cinfo)
```

AST · строки 229–234

```
231 Объявляет — reader_backend< Device, jpeg_tag >* mgr = reinterpret_cast< reader_backend< Device, jpeg_tag >* >( cinfo->client_data );
233 Вызывает longjmp( mgr->_mark, 1 )
```

<a id="sym-1658255"></a>

## boost::gil::reader_backend::raise_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 236 · function

```
void boost::gil::reader_backend::raise_error()
```

Передаёт управление io_error с аргументами  "jpeg is invalid." . Сам вызов записан как отдельная инструкция.

AST · строки 236–241

```
240 Вызывает io_error( "jpeg is invalid." )
```

<a id="sym-1658256"></a>

## boost::gil::reader_backend::init_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 247 · function

```
void boost::gil::reader_backend::init_device(jpeg_decompress_struct * cinfo)
```

AST · строки 247–252

```
249 Объявляет — gil_jpeg_source_mgr* src = reinterpret_cast< gil_jpeg_source_mgr* >( cinfo->src );
250 Записывает в src->_jsrc.bytes_in_buffer значение 0
251 Записывает в src->_jsrc.next_input_byte значение src->_this->buffer_
```

<a id="sym-1658257"></a>

## boost::gil::reader_backend::fill_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 254 · function

```
boolean boost::gil::reader_backend::fill_buffer(jpeg_decompress_struct * cinfo)
```

AST · строки 254–271

```
256 Объявляет — gil_jpeg_source_mgr* src = reinterpret_cast< gil_jpeg_source_mgr* >( cinfo->src );
257 Объявляет — size_t count = src->_this->_io_dev.read(src->_this->buffer_, sizeof(src->_this->buffer_) );
259 Если ( count <= 0 )
262   Записывает в src->_this->buffer_[0] значение (JOCTET) 0xFF
263   Записывает в src->_this->buffer_[1] значение (JOCTET) JPEG_EOI
264   Записывает в count значение 2
267 Записывает в src->_jsrc.next_input_byte значение src->_this->buffer_
268 Записывает в src->_jsrc.bytes_in_buffer значение count
270 Возвращает TRUE
```

<a id="sym-1658258"></a>

## boost::gil::reader_backend::skip_input_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 273 · function

```
void boost::gil::reader_backend::skip_input_data(jpeg_decompress_struct * cinfo,long num_bytes)
```

AST · строки 273–288

```
275 Объявляет — gil_jpeg_source_mgr* src = reinterpret_cast< gil_jpeg_source_mgr* >( cinfo->src );
277 Если ( num_bytes > 0 )
279   Цикл с условием — while( num_bytes > long( src->_jsrc.bytes_in_buffer ))
281     Обновляет num_bytes операцией -= с (long) src->_jsrc.bytes_in_buffer
282     Вызывает fill_buffer( cinfo )
285   Обновляет src->_jsrc.next_input_byte операцией += с num_bytes
286   Обновляет src->_jsrc.bytes_in_buffer операцией -= с num_bytes
```

<a id="sym-1658259"></a>

## boost::gil::reader_backend::close_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/reader_backend.hpp, строка 290 · function

```
void boost::gil::reader_backend::close_device(jpeg_decompress_struct *)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-1658260"></a>

## boost::gil::scanline_reader::scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 52 · function

```
boost::gil::scanline_reader::scanline_reader(Device & device,const image_read_settings<jpeg_tag> & settings)
```

AST · строки 52–62

```
55 Инициализирует — : reader_backend< Device , jpeg_tag >( device , settings )
61 Вызывает initialize()
```

<a id="sym-1658261"></a>

## boost::gil::scanline_reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 64 · function

```
void boost::gil::scanline_reader::read(byte_t * dst,int)
```

AST · строки 64–73

```
69 Если ( setjmp( this->_mark ))
69   Вызывает this->raise_error()
72 Вызывает read_scanline( dst )
```

<a id="sym-1658262"></a>

## boost::gil::scanline_reader::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 76 · function

```
void boost::gil::scanline_reader::skip(byte_t * dst,int)
```

AST · строки 76–83

```
79 Если ( setjmp( this->_mark ))
79   Вызывает this->raise_error()
82 Вызывает read_scanline( dst )
```

<a id="sym-1658263"></a>

## boost::gil::scanline_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 85 · function

```
iterator_t boost::gil::scanline_reader::begin()
```

Возвращает результат iterator_t с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает iterator_t( *this )
```

<a id="sym-1658264"></a>

## boost::gil::scanline_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 86 · function

```
iterator_t boost::gil::scanline_reader::end()
```

Возвращает результат iterator_t с аргументами  *this, this->_info._height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает iterator_t( *this, this->_info._height )
```

<a id="sym-1658265"></a>

## boost::gil::scanline_reader::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 90 · function

```
void boost::gil::scanline_reader::initialize()
```

AST · строки 90–128

```
92 Записывает в this->get()->dct_method значение this->_settings._dct_method
94 Вызывает io_error_if( jpeg_start_decompress( this->get() ) == false , "Cannot start decompression." )
97 Выбор ветви — switch( this->_info._color_space )
99   Ветка JCS_GRAYSCALE
101     Записывает в this->_scanline_length значение this->_info._width
103     Выходит из ближайшего цикла или switch — break;
106   Ветка JCS_RGB
108   Ветка JCS_YCbCr
110     Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb8_view_t >::value
112     Выходит из ближайшего цикла или switch — break;
116   Ветка JCS_CMYK
118   Ветка JCS_YCCK
120     Записывает в this->get()->out_color_space значение JCS_CMYK
121     Записывает в this->_scanline_length значение this->_info._width * num_channels< cmyk8_view_t >::value
123     Выходит из ближайшего цикла или switch — break;
126   Ветка default
126     Вызывает io_error( "Unsupported jpeg color space." )
```

<a id="sym-1658266"></a>

## boost::gil::scanline_reader::read_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/scanline_read.hpp, строка 130 · function

```
void boost::gil::scanline_reader::read_scanline(byte_t * dst)
```

AST · строки 130–142

```
132 Объявляет — JSAMPLE *row_adr = reinterpret_cast< JSAMPLE* >( dst );
135 Вызывает io_error_if( jpeg_read_scanlines( this->get() , &row_adr , 1 ) != 1 , "jpeg_read_scanlines: fail to read JPEG file" )
```

<a id="sym-1658267"></a>

## boost::gil::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/write.hpp, строка 60 · function

```
boost::gil::writer::writer(const Device & io_dev,const image_write_info<jpeg_tag> & info)
```

AST · строки 60–66

```
63 Инициализирует — : backend_t( io_dev , info )
66 Пустое тело функции.
```

<a id="sym-1658268"></a>

## boost::gil::writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/write.hpp, строка 69 · function

```
void boost::gil::writer::apply(const View & view)
```

Передаёт управление write_rows с аргументами  view . Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает write_rows( view )
```

<a id="sym-1658269"></a>

## boost::gil::writer::write_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/write.hpp, строка 77 · function

```
void boost::gil::writer::write_rows(const View & view)
```

AST · строки 77–137

```
79 Объявляет — std::vector< pixel< typename channel_type< View >::type , layout<typename color_space_type< View >::type > > > row_buffer( view.width() );
88 Если ( setjmp( this->_mark ))
88   Вызывает this->raise_error()
90 Операция — using channel_t = typename channel_type<typename View::value_type>::type;
92 Записывает в this->get()->image_width значение JDIMENSION( view.width() )
93 Записывает в this->get()->image_height значение JDIMENSION( view.height() )
94 Записывает в this->get()->input_components значение num_channels<View>::value
95 Записывает в this->get()->in_color_space значение detail::jpeg_write_support< channel_t , typename color_space_type< View >::type >::_color_space
99 Вызывает jpeg_set_defaults( this->get() )
101 Вызывает jpeg_set_quality( this->get() , this->_info._quality , TRUE )
107 Записывает в this->get()->dct_method значение this->_info._dct_method
111 Записывает в this->get()->density_unit значение this->_info._density_unit
112 Записывает в this->get()->X_density значение this->_info._x_density
113 Записывает в this->get()->Y_density значение this->_info._y_density
117 Вызывает jpeg_start_compress( this->get() , TRUE )
121 Объявляет — JSAMPLE* row_addr = reinterpret_cast< JSAMPLE* >( &row_buffer[0] );
123 Цикл — for( int y =0; y != view.height(); ++ y )
125   Вызывает std::copy( view.row_begin( y ) , view.row_end ( y ) , row_buffer.begin() )
130   Вызывает jpeg_write_scanlines( this->get() , &row_addr , 1 )
136 Вызывает jpeg_finish_compress ( this->get() )
```

<a id="sym-1658270"></a>

## boost::gil::dynamic_image_writer::dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/write.hpp, строка 155 · function

```
boost::gil::dynamic_image_writer::dynamic_image_writer(const Device & io_dev,const image_write_info<jpeg_tag> & info)
```

AST · строки 155–161

```
158 Инициализирует — : parent_t( io_dev , info )
161 Пустое тело функции.
```

<a id="sym-1658271"></a>

## boost::gil::dynamic_image_writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/write.hpp, строка 164 · function

```
void boost::gil::dynamic_image_writer::apply(const any_image_view<Views...> & views)
```

AST · строки 164–171

```
166 Объявляет — detail::dynamic_io_fnobj< detail::jpeg_write_is_supported , parent_t > op( this );
170 Вызывает variant2::visit( op, views )
```

<a id="sym-1658272"></a>

## boost::gil::detail::jpeg_compress_wrapper::jpeg_compress_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 40 · function

```
boost::gil::detail::jpeg_compress_wrapper::jpeg_compress_wrapper()
```

AST · строки 40–44

```
41 Инициализирует — : _jpeg_compress_ptr( new jpeg_compress_struct() , jpeg_compress_deleter )
44 Пустое тело функции.
```

<a id="sym-1658273"></a>

## boost::gil::detail::jpeg_compress_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 46 · function

```
jpeg_compress_struct * boost::gil::detail::jpeg_compress_wrapper::get()
```

Возвращает результат _jpeg_compress_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает _jpeg_compress_ptr.get()
```

<a id="sym-1658274"></a>

## boost::gil::detail::jpeg_compress_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 47 · function

```
const jpeg_compress_struct * boost::gil::detail::jpeg_compress_wrapper::get() const
```

Возвращает результат _jpeg_compress_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает _jpeg_compress_ptr.get()
```

<a id="sym-1658275"></a>

## boost::gil::detail::jpeg_compress_wrapper::jpeg_compress_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 51 · function

```
void boost::gil::detail::jpeg_compress_wrapper::jpeg_compress_deleter(jpeg_compress_struct * jpeg_compress_ptr)
```

AST · строки 51–60

```
53 Если ( jpeg_compress_ptr )
55   Вызывает jpeg_destroy_compress( jpeg_compress_ptr )
57   Операция — delete jpeg_compress_ptr
58   Записывает в jpeg_compress_ptr значение nullptr
```

<a id="sym-1658276"></a>

## boost::gil::writer_backend::writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 88 · function

```
boost::gil::writer_backend::writer_backend(const Device & io_dev,const image_write_info<jpeg_tag> & info)
```

AST · строки 88–112

```
91 Инициализирует — : _io_dev( io_dev ) , _info( info )
94 Записывает в get()->err значение jpeg_std_error( &_jerr )
95 Записывает в get()->client_data значение this
98 Записывает в _jerr.error_exit значение &writer_backend< Device, jpeg_tag >::error_exit
101 Если ( setjmp( _mark ))
101   Вызывает raise_error()
103 Записывает в _dest._jdest.free_in_buffer значение sizeof( buffer )
104 Записывает в _dest._jdest.next_output_byte значение buffer
105 Записывает в _dest._jdest.init_destination значение reinterpret_cast< void(*) ( j_compress_ptr ) >( &writer_backend< Device, jpeg_tag >::init_device )
106 Записывает в _dest._jdest.empty_output_buffer значение reinterpret_cast< boolean(*)( j_compress_ptr ) >( &writer_backend< Device, jpeg_tag >::empty_buffer )
107 Записывает в _dest._jdest.term_destination значение reinterpret_cast< void(*) ( j_compress_ptr ) >( &writer_backend< Device, jpeg_tag >::close_device )
108 Записывает в _dest._this значение this
110 Вызывает jpeg_create_compress( get() )
111 Записывает в get()->dest значение &_dest._jdest
```

<a id="sym-1658277"></a>

## boost::gil::writer_backend::~writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 114 · function

```
boost::gil::writer_backend::~writer_backend()
```

AST · строки 114–120

```
119 Вызывает jpeg_destroy_compress( get() )
```

<a id="sym-1658278"></a>

## boost::gil::writer_backend::init_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 132 · function

```
void boost::gil::writer_backend::init_device(jpeg_compress_struct * cinfo)
```

AST · строки 132–138

```
134 Объявляет — gil_jpeg_destination_mgr* dest = reinterpret_cast< gil_jpeg_destination_mgr* >( cinfo->dest );
136 Записывает в dest->_jdest.free_in_buffer значение sizeof( dest->_this->buffer )
137 Записывает в dest->_jdest.next_output_byte значение dest->_this->buffer
```

<a id="sym-1658279"></a>

## boost::gil::writer_backend::empty_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 140 · function

```
boolean boost::gil::writer_backend::empty_buffer(jpeg_compress_struct * cinfo)
```

AST · строки 140–150

```
142 Объявляет — gil_jpeg_destination_mgr* dest = reinterpret_cast< gil_jpeg_destination_mgr* >( cinfo->dest );
144 Вызывает dest->_this->_io_dev.write( dest->_this->buffer , buffer_size )
148 Вызывает writer_backend<Device,jpeg_tag>::init_device( cinfo )
149 Возвращает static_cast<boolean>(TRUE)
```

<a id="sym-1658280"></a>

## boost::gil::writer_backend::close_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 152 · function

```
void boost::gil::writer_backend::close_device(jpeg_compress_struct * cinfo)
```

AST · строки 152–161

```
154 Вызывает writer_backend< Device , jpeg_tag >::empty_buffer( cinfo )
158 Объявляет — gil_jpeg_destination_mgr* dest = reinterpret_cast< gil_jpeg_destination_mgr* >( cinfo->dest );
160 Вызывает dest->_this->_io_dev.flush()
```

<a id="sym-1658281"></a>

## boost::gil::writer_backend::raise_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 163 · function

```
void boost::gil::writer_backend::raise_error()
```

Передаёт управление io_error с аргументами  "Cannot write jpeg file." . Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает io_error( "Cannot write jpeg file." )
```

<a id="sym-1658282"></a>

## boost::gil::writer_backend::error_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/detail/writer_backend.hpp, строка 168 · function

```
void boost::gil::writer_backend::error_exit(j_common_ptr cinfo)
```

AST · строки 168–173

```
170 Объявляет — writer_backend< Device, jpeg_tag >* mgr = reinterpret_cast< writer_backend< Device, jpeg_tag >* >( cinfo->client_data );
172 Вызывает longjmp( mgr->_mark, 1 )
```

<a id="sym-1658283"></a>

## boost::gil::jpeg_read_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 19 · function

```
point_t boost::gil::jpeg_read_dimensions(String const & filename)
```

AST · строки 19–24

```
21 Операция — using backend_t = typename get_reader_backend<String, jpeg_tag>::type;
22 Объявляет — backend_t backend = read_image_info(filename, jpeg_tag());
23 Возвращает { backend._info._width, backend._info._height }
```

<a id="sym-1658284"></a>

## boost::gil::jpeg_read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 35 · function

```
void boost::gil::jpeg_read_view(const String & filename,const View & view)
```

AST · строки 35–43

```
39 Вызывает read_view( filename , view , jpeg_tag() )
```

<a id="sym-1658285"></a>

## boost::gil::jpeg_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 54 · function

```
void boost::gil::jpeg_read_image(const String & filename,Image & img)
```

AST · строки 54–62

```
58 Вызывает read_image( filename , img , jpeg_tag() )
```

<a id="sym-1658286"></a>

## boost::gil::jpeg_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 72 · function

```
void boost::gil::jpeg_read_and_convert_view(const String & filename,const View & view,CC cc)
```

AST · строки 72–82

```
77 Вызывает read_and_convert_view( filename , view , cc , jpeg_tag() )
```

<a id="sym-1658287"></a>

## boost::gil::jpeg_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 91 · function

```
void boost::gil::jpeg_read_and_convert_view(const String & filename,const View & view)
```

AST · строки 91–99

```
95 Вызывает read_and_convert_view( filename , view , jpeg_tag() )
```

<a id="sym-1658288"></a>

## boost::gil::jpeg_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 109 · function

```
void boost::gil::jpeg_read_and_convert_image(const String & filename,Image & img,CC cc)
```

AST · строки 109–119

```
114 Вызывает read_and_convert_image( filename , img , cc , jpeg_tag() )
```

<a id="sym-1658289"></a>

## boost::gil::jpeg_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 128 · function

```
void boost::gil::jpeg_read_and_convert_image(const String filename,Image & img)
```

AST · строки 128–136

```
132 Вызывает read_and_convert_image( filename , img , jpeg_tag() )
```

<a id="sym-1658290"></a>

## boost::gil::jpeg_write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/old.hpp, строка 147 · function

```
void boost::gil::jpeg_write_view(const String & filename,const View & view,int quality=jpeg_quality::default_value)
```

AST · строки 147–156

```
152 Вызывает write_view( filename , view , image_write_info< jpeg_tag >( quality ) )
```

<a id="sym-1658291"></a>

## boost::gil::image_read_info::image_read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/tags.hpp, строка 92 · function

```
boost::gil::image_read_info::image_read_info()
```

AST · строки 92–108

```
93 Инициализирует — : _width ( 0 ) , _height( 0 ) , _num_components( 0 ) , _color_space( J_COLOR_SPACE( 0 )) , _data_precision( 0 ) , _density_unit ( 0 ) , _x_density ( 0 ) , _y_density ( 0 ) , _pixel_width_mm ( 0.0 ) , _pixel_height_mm( 0.0 )
108 Пустое тело функции.
```

<a id="sym-1658292"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/tags.hpp, строка 144 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 144–147

```
145 Инициализирует — : image_read_settings_base() , _dct_method( jpeg_dct_method::default_value )
147 Пустое тело функции.
```

<a id="sym-1658293"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/tags.hpp, строка 153 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim,jpeg_dct_method::type dct_method=jpeg_dct_method::default_value)
```

AST · строки 153–161

```
157 Инициализирует — : image_read_settings_base( top_left , dim ) , _dct_method( dct_method )
161 Пустое тело функции.
```

<a id="sym-1658294"></a>

## boost::gil::image_write_info::image_write_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/tags.hpp, строка 179 · function

```
boost::gil::image_write_info::image_write_info(const jpeg_quality::type quality=jpeg_quality::default_value,const jpeg_dct_method::type dct_method=jpeg_dct_method::default_value,const jpeg_density_unit::type density_unit=jpeg_density_unit::default_value,const jpeg_pixel_density::type x_density=jpeg_pixel_density::default_value,const jpeg_pixel_density::type y_density=jpeg_pixel_density::default_value)
```

AST · строки 179–191

```
185 Инициализирует — : _quality ( quality ) , _dct_method( dct_method ) , _density_unit( density_unit ) , _x_density ( x_density ) , _y_density ( y_density )
191 Пустое тело функции.
```

<a id="sym-1658295"></a>

## boost::gil::image_write_info::set_pixel_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/tags.hpp, строка 207 · function

```
void boost::gil::image_write_info::set_pixel_dimensions(int image_width,int image_height,double pixel_width,double pixel_height)
```

AST · строки 207–217

```
213 Записывает в _density_unit значение 2
215 Записывает в _x_density значение round( image_width / ( pixel_width / 10 ))
216 Записывает в _y_density значение round( image_height / ( pixel_height / 10 ))
```

<a id="sym-1658296"></a>

## boost::gil::image_write_info::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/jpeg/tags.hpp, строка 221 · function

```
UINT16 boost::gil::image_write_info::round(double d)
```

AST · строки 221–224

```
223 Возвращает static_cast< UINT16 >( d + 0.5 )
```

<a id="sym-1658297"></a>

## boost::gil::detail::png_ptr_wrapper::png_ptr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 21 · function

```
boost::gil::detail::png_ptr_wrapper::png_ptr_wrapper()
```

AST · строки 21–24

```
22 Инициализирует — : _struct( nullptr ) , _info ( nullptr )
24 Пустое тело функции.
```

<a id="sym-1658298"></a>

## boost::gil::detail::png_struct_info_wrapper::png_struct_info_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 44 · function

```
boost::gil::detail::png_struct_info_wrapper::png_struct_info_wrapper(bool read=true)
```

AST · строки 44–48

```
45 Инициализирует — : _png_ptr( new png_ptr_wrapper() , ( ( read ) ? png_ptr_read_deleter : png_ptr_write_deleter ) )
48 Пустое тело функции.
```

<a id="sym-1658299"></a>

## boost::gil::detail::png_struct_info_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 50 · function

```
png_ptr_wrapper * boost::gil::detail::png_struct_info_wrapper::get()
```

Возвращает результат _png_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает _png_ptr.get()
```

<a id="sym-1658300"></a>

## boost::gil::detail::png_struct_info_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 51 · function

```
png_ptr_wrapper const * boost::gil::detail::png_struct_info_wrapper::get() const
```

Возвращает результат _png_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает _png_ptr.get()
```

<a id="sym-1658301"></a>

## boost::gil::detail::png_struct_info_wrapper::get_struct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 53 · function

```
png_struct * boost::gil::detail::png_struct_info_wrapper::get_struct()
```

AST · строки 53–53

```
53 Возвращает get()->_struct
```

<a id="sym-1658302"></a>

## boost::gil::detail::png_struct_info_wrapper::get_struct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 54 · function

```
png_struct const * boost::gil::detail::png_struct_info_wrapper::get_struct() const
```

AST · строки 54–54

```
54 Возвращает get()->_struct
```

<a id="sym-1658303"></a>

## boost::gil::detail::png_struct_info_wrapper::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 56 · function

```
png_info * boost::gil::detail::png_struct_info_wrapper::get_info()
```

AST · строки 56–56

```
56 Возвращает get()->_info
```

<a id="sym-1658304"></a>

## boost::gil::detail::png_struct_info_wrapper::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 57 · function

```
png_info const * boost::gil::detail::png_struct_info_wrapper::get_info() const
```

AST · строки 57–57

```
57 Возвращает get()->_info
```

<a id="sym-1658305"></a>

## boost::gil::detail::png_struct_info_wrapper::png_ptr_read_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 61 · function

```
void boost::gil::detail::png_struct_info_wrapper::png_ptr_read_deleter(png_ptr_wrapper * png_ptr)
```

AST · строки 61–76

```
63 Если ( png_ptr )
65   Если ( png_ptr->_struct && png_ptr->_info )
67     Вызывает png_destroy_read_struct( &png_ptr->_struct , &png_ptr->_info , nullptr )
73   Операция — delete png_ptr
74   Записывает в png_ptr значение nullptr
```

<a id="sym-1658306"></a>

## boost::gil::detail::png_struct_info_wrapper::png_ptr_write_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/base.hpp, строка 78 · function

```
void boost::gil::detail::png_struct_info_wrapper::png_ptr_write_deleter(png_ptr_wrapper * png_ptr)
```

AST · строки 78–92

```
80 Если ( png_ptr )
82   Если ( png_ptr->_struct && png_ptr->_info )
84     Вызывает png_destroy_write_struct( &png_ptr->_struct , &png_ptr->_info )
89   Операция — delete png_ptr
90   Записывает в png_ptr значение nullptr
```

<a id="sym-1658307"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/is_allowed.hpp, строка 18 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<png_tag> & info,std::true_type)
```

AST · строки 18–31

```
22 Операция — using pixel_t = typename get_pixel_type<View>::type;
24 Операция — using channel_t = typename channel_traits<typename element_type<pixel_t>::type>::value_type;
26 Объявляет — const png_num_channels::type dst_num_channels = num_channels< pixel_t >::value;
27 Объявляет — const png_bitdepth::type dst_bit_depth = detail::unsigned_integral_num_bits< channel_t >::value;
29 Возвращает dst_num_channels == info._num_channels && dst_bit_depth == info._bit_depth
```

<a id="sym-1658308"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/is_allowed.hpp, строка 34 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<png_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–39

```
38 Возвращает true
```

<a id="sym-1658309"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 61 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<png_tag> & settings)
```

AST · строки 61–70

```
64 Инициализирует — : reader_base< png_tag , ConversionPolicy >() , backend_t( io_dev , settings )
70 Пустое тело функции.
```

<a id="sym-1658310"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 72 · function

```
boost::gil::reader::reader(const Device & io_dev,const typename ConversionPolicy::color_converter_type & cc,const image_read_settings<png_tag> & settings)
```

AST · строки 72–82

```
76 Инициализирует — : reader_base< png_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings )
82 Пустое тело функции.
```

<a id="sym-1658311"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 85 · function

```
void boost::gil::reader::apply(const View & view)
```

AST · строки 85–231

```
88 Если (setjmp( png_jmpbuf( this->get_struct() )))
90   Вызывает io_error("png is invalid")
97 Если ( little_endian() )
99   Если ( this->_info._bit_depth == 16 )
102     Вызывает png_set_swap( this->get_struct() )
105   Если ( this->_info._bit_depth < 8 )
108     Вызывает png_set_packswap( this->get_struct() )
112 Если ( this->_info._color_type == PNG_COLOR_TYPE_PALETTE )
114   Вызывает png_set_palette_to_rgb( this->get_struct() )
117 Если ( png_get_valid( this->get_struct(), this->get_info(), PNG_INFO_tRNS ) )
119   Вызывает png_set_tRNS_to_alpha( this->get_struct() )
126 Если ( this->_settings._apply_screen_gamma )
130   Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED
131     Вызывает png_set_gamma( this->get_struct() , this->_settings._screen_gamma , this->_info._file_gamma )
135     Ветка препроцессора — #else
136       Вызывает png_set_gamma( this->get_struct() , this->_settings._screen_gamma , this->_info._file_gamma )
146 Записывает в this->_number_passes значение png_set_interlace_handling( this->get_struct() )
150 Вызывает png_read_update_info( this->get_struct() , this->get_info() )
154 Записывает в this->_info._bit_depth значение png_get_bit_depth( this->get_struct() , this->get_info() )
158 Записывает в this->_info._num_channels значение png_get_channels( this->get_struct() , this->get_info() )
162 Записывает в this->_info._color_type значение png_get_color_type( this->get_struct() , this->get_info() )
166 Записывает в this->_scanline_length значение png_get_rowbytes( this->get_struct() , this->get_info() )
170 Выбор ветви — switch( this->_info._color_type )
172   Ветка PNG_COLOR_TYPE_GRAY
174     Выбор ветви — switch( this->_info._bit_depth )
176       Ветка 1
176         Вызывает read_rows< gray1_image_t::view_t::reference >( view )
176         Выходит из ближайшего цикла или switch — break;
177       Ветка 2
177         Вызывает read_rows< gray2_image_t::view_t::reference >( view )
177         Выходит из ближайшего цикла или switch — break;
178       Ветка 4
178         Вызывает read_rows< gray4_image_t::view_t::reference >( view )
178         Выходит из ближайшего цикла или switch — break;
179       Ветка 8
179         Вызывает read_rows< gray8_pixel_t >( view )
179         Выходит из ближайшего цикла или switch — break;
180       Ветка 16
180         Вызывает read_rows< gray16_pixel_t >( view )
180         Выходит из ближайшего цикла или switch — break;
181       Ветка default
181         Вызывает io_error( "png_reader::read_data(): unknown combination of color type and bit depth" )
184     Выходит из ближайшего цикла или switch — break;
186   Ветка PNG_COLOR_TYPE_GA
188     Ветка препроцессора — #ifdef BOOST_GIL_IO_ENABLE_GRAY_ALPHA
189       Выбор ветви — switch( this->_info._bit_depth )
191         Ветка 8
191           Вызывает read_rows< gray_alpha8_pixel_t > ( view )
191           Выходит из ближайшего цикла или switch — break;
192         Ветка 16
192           Вызывает read_rows< gray_alpha16_pixel_t >( view )
192           Выходит из ближайшего цикла или switch — break;
193         Ветка default
193           Вызывает io_error( "png_reader::read_data(): unknown combination of color type and bit depth" )
195       Ветка препроцессора — #else
196         Вызывает io_error( "gray_alpha isn't enabled. Define BOOST_GIL_IO_ENABLE_GRAY_ALPHA when building application." )
200     Выходит из ближайшего цикла или switch — break;
202   Ветка PNG_COLOR_TYPE_RGB
204     Выбор ветви — switch( this->_info._bit_depth )
206       Ветка 8
206         Вызывает read_rows< rgb8_pixel_t > ( view )
206         Выходит из ближайшего цикла или switch — break;
207       Ветка 16
207         Вызывает read_rows< rgb16_pixel_t >( view )
207         Выходит из ближайшего цикла или switch — break;
208       Ветка default
208         Вызывает io_error( "png_reader::read_data(): unknown combination of color type and bit depth" )
211     Выходит из ближайшего цикла или switch — break;
213   Ветка PNG_COLOR_TYPE_RGBA
215     Выбор ветви — switch( this->_info._bit_depth )
217       Ветка 8
217         Вызывает read_rows< rgba8_pixel_t > ( view )
217         Выходит из ближайшего цикла или switch — break;
218       Ветка 16
218         Вызывает read_rows< rgba16_pixel_t >( view )
218         Выходит из ближайшего цикла или switch — break;
219       Ветка default
219         Вызывает io_error( "png_reader_color_convert::read_data(): unknown combination of color type and bit depth" )
222     Выходит из ближайшего цикла или switch — break;
224   Ветка default
224     Вызывает io_error( "png_reader_color_convert::read_data(): unknown color type" )
228 Вызывает png_read_end( this->get_struct() , nullptr )
```

<a id="sym-1658312"></a>

## boost::gil::reader::read_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 238 · function

```
void boost::gil::reader::read_rows(const View & view)
```

AST · строки 238–337

```
241 Если (setjmp( png_jmpbuf( this->get_struct() )))
243   Вызывает io_error("png is invalid")
246 Операция — using row_buffer_helper_t = detail::row_buffer_helper_view<ImagePixel>;
248 Операция — using it_t = typename row_buffer_helper_t::iterator_t;
250 Операция — using is_read_and_convert_t = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
256 Вызывает io_error_if( !detail::is_allowed< View >( this->_info , is_read_and_convert_t() ) , "Image types aren't compatible." )
262 Объявляет — std::size_t rowbytes = png_get_rowbytes( this->get_struct() , this->get_info() );
266 Объявляет — row_buffer_helper_t buffer( rowbytes , true );
270 Объявляет — png_bytep row_ptr = (png_bytep)( &( buffer.data()[0]));
272 Цикл — for( std::size_t pass = 0; pass < this->_number_passes; pass++ )
274   Если ( pass == this->_number_passes - 1 )
277     Цикл — for( std::ptrdiff_t y = 0; y < this->_settings._top_left.y; ++y )
280       Вызывает png_read_rows( this->get_struct() , &row_ptr , nullptr , 1 )
287     Цикл — for( std::ptrdiff_t y = 0 ; y < this->_settings._dim.y ; ++y )
293       Вызывает png_read_rows( this->get_struct() , &row_ptr , nullptr , 1 )
299       Объявляет — it_t first = buffer.begin() + this->_settings._top_left.x;
300       Объявляет — it_t last = first + this->_settings._dim.x;
302       Вызывает this->_cc_policy.read( first , last , view.row_begin( y ))
308     Объявляет — std::ptrdiff_t remaining_rows = static_cast< std::ptrdiff_t >( this->_info._height ) - this->_settings._top_left.y - this->_settings._dim.y;
311     Цикл — for( std::ptrdiff_t y = 0 ; y < remaining_rows ; ++y )
317       Вызывает png_read_rows( this->get_struct() , &row_ptr , nullptr , 1 )
324   Иначе
326     Цикл — for( int y = 0; y < view.height(); ++y )
329       Вызывает png_read_rows( this->get_struct() , &row_ptr , nullptr , 1 )
```

<a id="sym-1658313"></a>

## boost::gil::detail::png_type_format_checker::png_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 344 · function

```
boost::gil::detail::png_type_format_checker::png_type_format_checker(png_bitdepth::type bit_depth,png_color_type::type color_type)
```

AST · строки 344–349

```
347 Инициализирует — : _bit_depth ( bit_depth ) , _color_type( color_type )
349 Пустое тело функции.
```

<a id="sym-1658314"></a>

## boost::gil::detail::png_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 352 · function

```
bool boost::gil::detail::png_type_format_checker::apply()
```

AST · строки 352–362

```
354 Операция — using is_supported_t = is_read_supported < typename get_pixel_type<typename Image::view_t>::type, png_tag >;
360 Возвращает is_supported_t::_bit_depth == _bit_depth && is_supported_t::_color_type == _color_type
```

<a id="sym-1658315"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 404 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<png_tag> & settings)
```

AST · строки 404–410

```
407 Инициализирует — : parent_t( io_dev , settings )
410 Пустое тело функции.
```

<a id="sym-1658316"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/read.hpp, строка 413 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 413–439

```
415 Объявляет — detail::png_type_format_checker format_checker( this->_info._bit_depth , this->_info._color_type );
419 Если ( !detail::construct_matched( images , format_checker ))
423   Вызывает io_error( "No matching image type between those of the given any_image and that of the file" )
425 Иначе
427   Вызывает this->init_image( images , this->_settings )
431   Объявляет — detail::dynamic_io_fnobj< detail::png_read_is_supported , parent_t > op( this );
435   Вызывает variant2::visit( op , view( images ) )
```

<a id="sym-1658317"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 39 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<png_tag> & settings)
```

AST · строки 39–61

```
42 Инициализирует — : _io_dev( io_dev ) , _settings( settings ) , _info() , _scanline_length( 0 ) , _number_passes( 0 )
50 Вызывает read_header()
52 Если ( _settings._dim.x == 0 )
54   Записывает в _settings._dim.x значение _info._width
57 Если ( _settings._dim.y == 0 )
59   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658318"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 63 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 63–601

```
65 Объявляет — using boost::gil::detail::PNG_BYTES_TO_CHECK;
68 Объявляет — byte_t buf[PNG_BYTES_TO_CHECK];
70 Вызывает io_error_if( _io_dev.read( buf , PNG_BYTES_TO_CHECK ) != PNG_BYTES_TO_CHECK , "png_check_validity: failed to read image" )
76 Вызывает io_error_if( png_sig_cmp( png_bytep(buf) , png_size_t(0) , PNG_BYTES_TO_CHECK ) != 0 , "png_check_validity: invalid png image" )
88 Записывает в get()->_struct значение png_create_read_struct( PNG_LIBPNG_VER_STRING , nullptr // user_error_ptr , nullptr // user_error_fn , nullptr // user_warning_fn )
94 Вызывает io_error_if( get()->_struct == nullptr , "png_reader: fail to call png_create_write_struct()" )
98 Объявляет — png_uint_32 user_chunk_data[4];
99 Записывает в user_chunk_data[0] значение 0
100 Записывает в user_chunk_data[1] значение 0
101 Записывает в user_chunk_data[2] значение 0
102 Записывает в user_chunk_data[3] значение 0
103 Вызывает png_set_read_user_chunk_fn( get_struct() , user_chunk_data , this_t::read_user_chunk_callback )
109 Записывает в get()->_info значение png_create_info_struct( get_struct() )
111 Если ( get_info() == nullptr )
113   Вызывает png_destroy_read_struct( &get()->_struct , nullptr , nullptr )
118   Вызывает io_error( "png_reader: fail to call png_create_info_struct()" )
124 Если ( setjmp( png_jmpbuf( get_struct() )))
127   Вызывает png_destroy_read_struct( &get()->_struct , &get()->_info , nullptr )
132   Вызывает io_error( "png is invalid" )
135 Вызывает png_set_read_fn( get_struct() , static_cast< png_voidp >( &this->_io_dev ) , this_t::read_data )
143 Вызывает png_set_read_status_fn( get_struct() , this_t::read_row_callback )
149 Вызывает png_set_read_user_transform_fn( get_struct() , png_user_transform_ptr( nullptr ) )
153 Вызывает png_set_keep_unknown_chunks( get_struct() , PNG_HANDLE_CHUNK_ALWAYS , nullptr , 0 )
162 Вызывает png_set_sig_bytes( get_struct() , PNG_BYTES_TO_CHECK )
168 Вызывает png_read_info( get_struct() , get_info() )
177 Вызывает png_get_IHDR( get_struct() , get_info() , &this->_info._width , &this->_info._height , &this->_info._bit_depth , &this->_info._color_type , &this->_info._interlace_method , &this->_info._compression_method , &this->_info._filter_method )
189 Записывает в this->_info._num_channels значение png_get_channels( get_struct() , get_info() )
193 Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED
196   Если ( this->_settings._read_cie_chromacities )
198     Записывает в this->_info._valid_cie_colors значение png_get_cHRM( get_struct() , get_info() , &this->_info._white_x, &this->_info._white_y , &this->_info._red_x, &this->_info._red_y , &this->_info._green_x, &this->_info._green_y , &this->_info._blue_x, &this->_info._blue_y )
208   Если ( this->_settings._read_file_gamma )
210     Записывает в this->_info._valid_file_gamma значение png_get_gAMA( get_struct() , get_info() , &this->_info._file_gamma )
215     Если ( this->_info._valid_file_gamma == false )
217       Записывает в this->_info._file_gamma значение 1.0
220   Ветка препроцессора — #else
223     Если ( this->_settings._read_cie_chromacities )
225       Записывает в this->_info._valid_cie_colors значение png_get_cHRM_fixed( get_struct() , get_info() , &this->_info._white_x, &this->_info._white_y , &this->_info._red_x, &this->_info._red_y , &this->_info._green_x, &this->_info._green_y , &this->_info._blue_x, &this->_info._blue_y )
235     Если ( this->_settings._read_file_gamma )
237       Записывает в this->_info._valid_file_gamma значение png_get_gAMA_fixed( get_struct() , get_info() , &this->_info._file_gamma )
242       Если ( this->_info._valid_file_gamma == false )
244         Записывает в this->_info._file_gamma значение 1
250 Если ( this->_settings._read_icc_profile )
252   Ветка препроцессора — #if PNG_LIBPNG_VER_MINOR >= 5
253     Объявляет — png_charp icc_name = png_charp( nullptr );
254     Объявляет — png_bytep profile = png_bytep( nullptr );
256     Записывает в this->_info._valid_icc_profile значение png_get_iCCP( get_struct() , get_info() , &icc_name , &this->_info._iccp_compression_type , &profile , &this->_info._profile_length )
263     Ветка препроцессора — #else
264       Объявляет — png_charp icc_name = png_charp( NULL );
265       Объявляет — png_charp profile = png_charp( NULL );
267       Записывает в this->_info._valid_icc_profile значение png_get_iCCP( get_struct() , get_info() , &icc_name , &this->_info._iccp_compression_type , &profile , &this->_info._profile_length )
275   Если ( icc_name )
277     Вызывает this->_info._icc_name.append( icc_name , std::strlen( icc_name ) )
282   Если ( this->_info._profile_length != 0 )
284     Вызывает std:: copy_n (profile, this->_info._profile_length, std:: back_inserter (this->_info._profile))
289 Если ( this->_settings._read_intent )
291   Записывает в this->_info._valid_intent значение png_get_sRGB( get_struct() , get_info() , &this->_info._intent )
298 Если ( this->_settings._read_palette )
300   Объявляет — png_colorp palette = png_colorp( nullptr );
302   Записывает в this->_info._valid_palette значение png_get_PLTE( get_struct() , get_info() , &palette , &this->_info._num_palette )
308   Если ( this->_info._num_palette > 0 )
310     Вызывает this->_info._palette.resize( this->_info._num_palette )
311     Вызывает std::copy( palette , palette + this->_info._num_palette , &this->_info._palette.front() )
319 Если ( this->_settings._read_background )
321   Объявляет — png_color_16p background = png_color_16p( nullptr );
323   Записывает в this->_info._valid_background значение png_get_bKGD( get_struct() , get_info() , &background )
327   Если ( background )
329     Записывает в this->_info._background значение *background
334 Если ( this->_settings._read_histogram )
336   Объявляет — png_uint_16p histogram = png_uint_16p( nullptr );
338   Записывает в this->_info._valid_histogram значение png_get_hIST( get_struct() , get_info() , &histogram )
343   Если ( histogram )
347     Если ( this->_settings._read_palette == false )
349       Объявляет — png_colorp palette = png_colorp( nullptr );
350       Вызывает png_get_PLTE( get_struct() , get_info() , &palette , &this->_info._num_palette )
357     Вызывает std::copy( histogram , histogram + this->_info._num_palette , &this->_info._histogram.front() )
365 Если ( this->_settings._read_screen_offsets )
367   Записывает в this->_info._valid_offset значение png_get_oFFs( get_struct() , get_info() , &this->_info._offset_x , &this->_info._offset_y , &this->_info._off_unit_type )
377 Если ( this->_settings._read_pixel_calibration )
379   Объявляет — png_charp purpose = png_charp ( nullptr );
380   Объявляет — png_charp units = png_charp ( nullptr );
381   Объявляет — png_charpp params = png_charpp( nullptr );
383   Записывает в this->_info._valid_pixel_calibration значение png_get_pCAL( get_struct() , get_info() , &purpose , &this->_info._X0 , &this->_info._X1 , &this->_info._cal_type , &this->_info._num_params , &units , &params )
393   Если ( purpose )
395     Вызывает this->_info._purpose.append( purpose , std::strlen( purpose ) )
400   Если ( units )
402     Вызывает this->_info._units.append( units , std::strlen( units ) )
407   Если ( this->_info._num_params > 0 )
409     Вызывает this->_info._params.resize( this->_info._num_params )
411     Цикл — for( png_CAL_nparam::type i = 0 ; i < this->_info._num_params ; ++i )
416       Вызывает this->_info._params[i].append( params[i] , std::strlen( params[i] ) )
424 Если ( this->_settings._read_physical_resolution )
426   Записывает в this->_info._valid_resolution значение png_get_pHYs( get_struct() , get_info() , &this->_info._res_x , &this->_info._res_y , &this->_info._phy_unit_type )
435 Если ( this->_settings._read_pixels_per_meter )
437   Записывает в this->_info._pixels_per_meter значение png_get_pixels_per_meter( get_struct() , get_info() )
444 Если ( this->_settings._read_number_of_significant_bits )
446   Объявляет — png_color_8p sig_bits = png_color_8p( nullptr );
448   Записывает в this->_info._valid_significant_bits значение png_get_sBIT( get_struct() , get_info() , &sig_bits )
454   Если ( sig_bits )
456     Записывает в this->_info._sig_bits значение *sig_bits
460 Ветка препроцессора — #ifndef BOOST_GIL_IO_PNG_1_4_OR_LOWER
462   Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED
465     Если ( this->_settings._read_scale_factors )
467       Записывает в this->_info._valid_scale_factors значение png_get_sCAL( get_struct() , get_info() , &this->_info._scale_unit , &this->_info._scale_width , &this->_info._scale_height )
474     Ветка препроцессора — #else
475       Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FIXED_POINT_SUPPORTED
476         Если ( this->_settings._read_scale_factors )
478           Записывает в this->_info._valid_scale_factors значение png_get_sCAL_fixed( get_struct() , get_info() , &this->_info._scale_unit , &this->_info._scale_width , &this->_info._scale_height )
485         Ветка препроцессора — #else
486           Если ( this->_settings._read_scale_factors )
488             Объявляет — png_charp scale_width = nullptr;
489             Объявляет — png_charp scale_height = nullptr;
491             Записывает в this->_info._valid_scale_factors значение png_get_sCAL_s( get_struct(), get_info(), &this->_info._scale_unit, &scale_width, &scale_height)
494             Если (this->_info._valid_scale_factors)
496               Если ( scale_width )
498                 Вызывает this->_info._scale_width.append( scale_width , std::strlen( scale_width ) )
503               Если ( scale_height )
505                 Вызывает this->_info._scale_height.append( scale_height , std::strlen( scale_height ) )
516 Если ( this->_settings._read_comments )
518   Объявляет — png_textp text = png_textp( nullptr );
520   Записывает в this->_info._valid_text значение png_get_text( get_struct() , get_info() , &text , &this->_info._num_text )
526   Если ( this->_info._num_text > 0 )
528     Вызывает this->_info._text.resize( this->_info._num_text )
530     Цикл — for( png_num_text::type i = 0 ; i < this->_info._num_text ; ++i )
535       Записывает в this->_info._text[i]._compression значение text[i].compression
536       Вызывает this->_info._text[i]._key.append( text[i].key , std::strlen( text[i].key ) )
540       Вызывает this->_info._text[i]._text.append( text[i].text , std::strlen( text[i].text ) )
548 Если ( this->_settings._read_last_modification_time )
550   Объявляет — png_timep mod_time = png_timep( nullptr );
551   Записывает в this->_info._valid_modification_time значение png_get_tIME( get_struct() , get_info() , &mod_time )
555   Если ( mod_time )
557     Записывает в this->_info._mod_time значение *mod_time
562 Если ( this->_settings._read_transparency_data )
564   Объявляет — png_bytep trans = png_bytep ( nullptr );
565   Объявляет — png_color_16p trans_values = png_color_16p( nullptr );
567   Записывает в this->_info._valid_transparency_factors значение png_get_tRNS( get_struct() , get_info() , &trans , &this->_info._num_trans , &trans_values )
574   Если ( trans )
579   Если ( this->_info._num_trans )
581     Вызывает this->_info._trans_values.resize( this->_info._num_trans )
582     Вызывает std::copy( trans_values , trans_values + this->_info._num_trans , &this->_info._trans_values.front() )
```

<a id="sym-1658319"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 604 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 604–624

```
606 Если ( _settings._dim.x > 0 )
608   Если ( img_dim.x < _settings._dim.x )
608     Вызывает io_error( "Supplied image is too small" )
610 Иначе
612   Если ( img_dim.x < _info._width )
612     Вызывает io_error( "Supplied image is too small" )
616 Если ( _settings._dim.y > 0 )
618   Если ( img_dim.y < _settings._dim.y )
618     Вызывает io_error( "Supplied image is too small" )
620 Иначе
622   Если ( img_dim.y < _info._height )
622     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658320"></a>

## boost::gil::reader_backend::read_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 628 · function

```
void boost::gil::reader_backend::read_data(png_structp png_ptr,png_bytep data,png_size_t length)
```

AST · строки 628–635

```
633 Вызывает static_cast<Device*>(png_get_io_ptr(png_ptr) )->read( data , length )
```

<a id="sym-1658321"></a>

## boost::gil::reader_backend::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 637 · function

```
void boost::gil::reader_backend::flush(png_structp png_ptr)
```

AST · строки 637–640

```
639 Вызывает static_cast<Device*>(png_get_io_ptr(png_ptr) )->flush()
```

<a id="sym-1658322"></a>

## boost::gil::reader_backend::read_user_chunk_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 643 · function

```
int boost::gil::reader_backend::read_user_chunk_callback(png_struct *,png_unknown_chunkp)
```

AST · строки 643–649

```
648 Возвращает 0
```

<a id="sym-1658323"></a>

## boost::gil::reader_backend::read_row_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/reader_backend.hpp, строка 651 · function

```
void boost::gil::reader_backend::read_row_callback(png_structp,png_uint_32,int)
```

AST · строки 651–657

```
655 Пустое тело функции.
```

<a id="sym-1658324"></a>

## boost::gil::scanline_reader::scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 46 · function

```
boost::gil::scanline_reader::scanline_reader(const Device & io_dev,const image_read_settings<png_tag> & settings)
```

AST · строки 46–56

```
49 Инициализирует — : reader_backend< Device , png_tag >( io_dev , settings )
55 Вызывает initialize()
```

<a id="sym-1658325"></a>

## boost::gil::scanline_reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 58 · function

```
void boost::gil::scanline_reader::read(byte_t * dst,int)
```

Передаёт управление read_scanline с аргументами  dst . Сам вызов записан как отдельная инструкция.

AST · строки 58–63

```
62 Вызывает read_scanline( dst )
```

<a id="sym-1658326"></a>

## boost::gil::scanline_reader::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 66 · function

```
void boost::gil::scanline_reader::skip(byte_t * dst,int)
```

Передаёт управление read_scanline с аргументами  dst . Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает read_scanline( dst )
```

<a id="sym-1658327"></a>

## boost::gil::scanline_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 71 · function

```
iterator_t boost::gil::scanline_reader::begin()
```

Возвращает результат iterator_t с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает iterator_t( *this )
```

<a id="sym-1658328"></a>

## boost::gil::scanline_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 72 · function

```
iterator_t boost::gil::scanline_reader::end()
```

Возвращает результат iterator_t с аргументами  *this, this->_info._height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает iterator_t( *this, this->_info._height )
```

<a id="sym-1658329"></a>

## boost::gil::scanline_reader::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 76 · function

```
void boost::gil::scanline_reader::initialize()
```

AST · строки 76–153

```
80 Если ( little_endian() )
82   Если ( this->_info._bit_depth == 16 )
85     Вызывает png_set_swap( this->get()->_struct )
88   Если ( this->_info._bit_depth < 8 )
91     Вызывает png_set_packswap( this->get()->_struct )
95 Если ( this->_info._color_type == PNG_COLOR_TYPE_PALETTE )
97   Вызывает png_set_palette_to_rgb( this->get()->_struct )
100 Если ( this->_info._num_trans > 0 )
102   Вызывает png_set_tRNS_to_alpha( this->get()->_struct )
109 Если ( this->_settings._apply_screen_gamma )
113   Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED
114     Вызывает png_set_gamma( this->get()->_struct , this->_settings._screen_gamma , this->_info._file_gamma )
118     Ветка препроцессора — #else
119       Вызывает png_set_gamma( this->get()->_struct , this->_settings._screen_gamma , this->_info._file_gamma )
127 Записывает в this->_number_passes значение png_set_interlace_handling( this->get()->_struct )
128 Вызывает io_error_if( this->_number_passes != 1 , "scanline_read_iterator cannot read interlaced png images." )
134 Вызывает png_read_update_info( this->get()->_struct , this->get()->_info )
138 Записывает в this->_info._bit_depth значение png_get_bit_depth( this->get()->_struct , this->get()->_info )
142 Записывает в this->_info._num_channels значение png_get_channels( this->get()->_struct , this->get()->_info )
146 Записывает в this->_info._color_type значение png_get_color_type( this->get()->_struct , this->get()->_info )
150 Записывает в this->_scanline_length значение png_get_rowbytes( this->get()->_struct , this->get()->_info )
```

<a id="sym-1658330"></a>

## boost::gil::scanline_reader::read_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/scanline_read.hpp, строка 155 · function

```
void boost::gil::scanline_reader::read_scanline(byte_t * dst)
```

AST · строки 155–161

```
157 Вызывает png_read_row( this->get()->_struct , dst , NULL )
```

<a id="sym-1658331"></a>

## boost::gil::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 57 · function

```
boost::gil::writer::writer(const Device & io_dev,const image_write_info<png_tag> & info)
```

AST · строки 57–63

```
60 Инициализирует — : backend_t( io_dev , info )
63 Пустое тело функции.
```

<a id="sym-1658332"></a>

## boost::gil::writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 67 · function

```
void boost::gil::writer::apply(const View & view)
```

AST с фрагментами · строки 67–78

```
69 Вызывает io_error_if( view.width() == 0 && view.height() == 0 , "png format cannot handle empty views." )
73 Вызывает this->write_header( view )
75 Фрагмент с неоднозначным синтаксисом — write_view( view , typename is_bit_aligned< typename View::value_type >::type() )
77 Операция — ;
```

<a id="sym-1658333"></a>

## boost::gil::writer::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 83 · function

```
void boost::gil::writer::write_view(const View & view,std::false_type)
```

AST · строки 83–120

```
87 Операция — using pixel_t = typename get_pixel_type<View>::type;
89 Операция — using png_rw_info = detail::png_write_support < typename channel_type<pixel_t>::type, typename color_space_type<pixel_t>::type >;
95 Если ( little_endian() )
97   Вызывает set_swap< png_rw_info >()
100 Объявляет — std::vector< pixel< typename channel_type< View >::type , layout<typename color_space_type< View >::type > > > row_buffer( view.width() );
105 Цикл — for( int y = 0; y != view.height(); ++ y)
107   Вызывает std::copy( view.row_begin( y ) , view.row_end ( y ) , row_buffer.begin() )
112   Вызывает png_write_row( this->get_struct() , reinterpret_cast< png_bytep >( row_buffer.data() ) )
117 Вызывает png_write_end( this->get_struct() , this->get_info() )
```

<a id="sym-1658334"></a>

## boost::gil::writer::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 123 · function

```
void boost::gil::writer::write_view(const View & view,std::true_type)
```

AST · строки 123–163

```
127 Операция — using png_rw_info = detail::png_write_support < typename kth_semantic_element_type<typename View::value_type, 0>::type, typename color_space_type<View>::type >;
133 Если (little_endian() )
135   Вызывает set_swap< png_rw_info >()
138 Объявляет — detail::row_buffer_helper_view< View > row_buffer( view.width() , false );
142 Цикл — for( int y = 0; y != view.height(); ++y )
144   Вызывает std::copy( view.row_begin( y ) , view.row_end ( y ) , row_buffer.begin() )
149   Вызывает png_write_row( this->get_struct() , reinterpret_cast< png_bytep >( row_buffer.data() ) )
154 Вызывает png_free_data( this->get_struct() , this->get_info() , PNG_FREE_UNKN , -1 )
160 Вызывает png_write_end( this->get_struct() , this->get_info() )
```

<a id="sym-1658335"></a>

## boost::gil::writer::set_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 196 · function

```
void boost::gil::writer::set_swap(typename std::enable_if<is_less_than_eight<Info>::value>::type * =0)
```

AST · строки 196–199

```
198 Вызывает png_set_packswap(this->get_struct())
```

<a id="sym-1658336"></a>

## boost::gil::writer::set_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 202 · function

```
void boost::gil::writer::set_swap(typename std::enable_if<is_equal_to_sixteen<Info>::value>::type * =0)
```

AST · строки 202–205

```
204 Вызывает png_set_swap(this->get_struct())
```

<a id="sym-1658337"></a>

## boost::gil::writer::set_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 208 · function

```
void boost::gil::writer::set_swap(typename std::enable_if<mp11::mp_and<mp11::mp_not<is_less_than_eight<Info>>,mp11::mp_not<is_equal_to_sixteen<Info>>>::value>::type * =nullptr)
```

AST · строки 208–218

```
217 Пустое тело функции.
```

<a id="sym-1658338"></a>

## boost::gil::dynamic_image_writer::dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 236 · function

```
boost::gil::dynamic_image_writer::dynamic_image_writer(const Device & io_dev,const image_write_info<png_tag> & info)
```

AST · строки 236–242

```
239 Инициализирует — : parent_t( io_dev , info )
242 Пустое тело функции.
```

<a id="sym-1658339"></a>

## boost::gil::dynamic_image_writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/write.hpp, строка 245 · function

```
void boost::gil::dynamic_image_writer::apply(const any_image_view<Views...> & views)
```

AST · строки 245–252

```
247 Объявляет — detail::dynamic_io_fnobj< detail::png_write_is_supported , parent_t > op( this );
251 Вызывает variant2::visit( op, views )
```

<a id="sym-1658340"></a>

## boost::gil::writer_backend::writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/writer_backend.hpp, строка 47 · function

```
boost::gil::writer_backend::writer_backend(const Device & io_dev,const image_write_info<png_tag> & info)
```

AST · строки 47–94

```
50 Инициализирует — : png_struct_info_wrapper( false ) , _io_dev( io_dev ) , _info( info )
59 Записывает в get()->_struct значение png_create_write_struct( PNG_LIBPNG_VER_STRING , nullptr // user_error_ptr , nullptr // user_error_fn , nullptr // user_warning_fn )
65 Вызывает io_error_if( get_struct() == nullptr , "png_writer: fail to call png_create_write_struct()" )
70 Записывает в get()->_info значение png_create_info_struct( get_struct() )
72 Если ( get_info() == nullptr )
74   Вызывает png_destroy_write_struct( &get()->_struct , nullptr )
78   Вызывает io_error( "png_writer: fail to call png_create_info_struct()" )
83 Если ( setjmp( png_jmpbuf( get_struct() )))
86   Вызывает png_destroy_write_struct( &get()->_struct , &get()->_info )
90   Вызывает io_error( "png_writer: fail to call setjmp()" )
93 Вызывает init_io( get_struct() )
```

<a id="sym-1658341"></a>

## boost::gil::writer_backend::write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/writer_backend.hpp, строка 99 · function

```
void boost::gil::writer_backend::write_header(const View & view)
```

AST · строки 99–459

```
101 Операция — using png_rw_info_t = detail::png_write_support < typename channel_type<typename get_pixel_type<View>::type>::type, typename color_space_type<View>::type >;
114 Вызывает png_set_IHDR( get_struct() , get_info() , static_cast< png_image_width::type >( view.width() ) , static_cast< png_image_height::type >( view.height() ) , static_cast< png_bitdepth::type >( png_rw_info_t::_bit_depth ) , static_cast< png_color_type::type >( png_rw_info_t::_color_type ) , _info._interlace_method , _info._compression_type , _info._filter_method )
125 Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED
126   Если ( _info._valid_cie_colors )
128     Вызывает png_set_cHRM( get_struct() , get_info() , _info._white_x , _info._white_y , _info._red_x , _info._red_y , _info._green_x , _info._green_y , _info._blue_x , _info._blue_y )
141   Если ( _info._valid_file_gamma )
143     Вызывает png_set_gAMA( get_struct() , get_info() , _info._file_gamma )
148   Ветка препроцессора — #else
149     Если ( _info._valid_cie_colors )
151       Вызывает png_set_cHRM_fixed( get_struct() , get_info() , _info._white_x , _info._white_y , _info._red_x , _info._red_y , _info._green_x , _info._green_y , _info._blue_x , _info._blue_y )
164     Если ( _info._valid_file_gamma )
166       Вызывает png_set_gAMA_fixed( get_struct() , get_info() , _info._file_gamma )
173 Если ( _info._valid_icc_profile )
175   Ветка препроцессора — #if PNG_LIBPNG_VER_MINOR >= 5
176     Вызывает png_set_iCCP( get_struct() , get_info() , const_cast< png_charp >( _info._icc_name.c_str() ) , _info._iccp_compression_type , reinterpret_cast< png_const_bytep >( & (_info._profile.front ()) ) , _info._profile_length )
183     Ветка препроцессора — #else
184       Вызывает png_set_iCCP( get_struct() , get_info() , const_cast< png_charp >( _info._icc_name.c_str() ) , _info._iccp_compression_type , const_cast< png_charp >( & (_info._profile.front()) ) , _info._profile_length )
194 Если ( _info._valid_intent )
196   Вызывает png_set_sRGB( get_struct() , get_info() , _info._intent )
202 Если ( _info._valid_palette )
204   Вызывает png_set_PLTE( get_struct() , get_info() , const_cast< png_colorp >( &_info._palette.front() ) , _info._num_palette )
211 Если ( _info._valid_background )
213   Вызывает png_set_bKGD( get_struct() , get_info() , const_cast< png_color_16p >( &_info._background ) )
219 Если ( _info._valid_histogram )
221   Вызывает png_set_hIST( get_struct() , get_info() , const_cast< png_uint_16p >( &_info._histogram.front() ) )
227 Если ( _info._valid_offset )
229   Вызывает png_set_oFFs( get_struct() , get_info() , _info._offset_x , _info._offset_y , _info._off_unit_type )
237 Если ( _info._valid_pixel_calibration )
239   Объявляет — std::vector< const char* > params( _info._num_params );
240   Цикл — for( std::size_t i = 0; i < params.size(); ++i )
242     Записывает в params[i] значение _info._params[ i ].c_str()
245   Вызывает png_set_pCAL( get_struct() , get_info() , const_cast< png_charp >( _info._purpose.c_str() ) , _info._X0 , _info._X1 , _info._cal_type , _info._num_params , const_cast< png_charp >( _info._units.c_str() ) , const_cast< png_charpp >( &params.front() ) )
257 Если ( _info._valid_resolution )
259   Вызывает png_set_pHYs( get_struct() , get_info() , _info._res_x , _info._res_y , _info._phy_unit_type )
267 Если ( _info._valid_significant_bits )
269   Вызывает png_set_sBIT( get_struct() , get_info() , const_cast< png_color_8p >( &_info._sig_bits ) )
275 Ветка препроцессора — #ifndef BOOST_GIL_IO_PNG_1_4_OR_LOWER
277   Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED
278     Если ( _info._valid_scale_factors )
280       Вызывает png_set_sCAL( get_struct() , get_info() , this->_info._scale_unit , this->_info._scale_width , this->_info._scale_height )
287     Ветка препроцессора — #else
288       Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_FIXED_POINT_SUPPORTED
289         Если ( _info._valid_scale_factors )
291           Вызывает png_set_sCAL_fixed( get_struct() , get_info() , this->_info._scale_unit , this->_info._scale_width , this->_info._scale_height )
298         Ветка препроцессора — #else
299           Если ( _info._valid_scale_factors )
301             Вызывает png_set_sCAL_s( get_struct() , get_info() , this->_info._scale_unit , const_cast< png_charp >( this->_info._scale_width.c_str() ) , const_cast< png_charp >( this->_info._scale_height.c_str() ) )
313 Если ( _info._valid_text )
315   Объявляет — std::vector< png_text > texts( _info._num_text );
316   Цикл — for( std::size_t i = 0; i < texts.size(); ++i )
318     Объявляет — png_text pt;
319     Записывает в pt.compression значение _info._text[i]._compression
320     Записывает в pt.key значение const_cast< png_charp >( this->_info._text[i]._key.c_str() )
321     Записывает в pt.text значение const_cast< png_charp >( this->_info._text[i]._text.c_str() )
322     Записывает в pt.text_length значение _info._text[i]._text.length()
324     Записывает в texts[i] значение pt
327   Вызывает png_set_text( get_struct() , get_info() , &texts.front() , _info._num_text )
334 Если ( _info._valid_modification_time )
336   Вызывает png_set_tIME( get_struct() , get_info() , const_cast< png_timep >( &_info._mod_time ) )
342 Если ( _info._valid_transparency_factors )
344   Объявляет — int sample_max = ( 1u << _info._bit_depth );
347   Если ( !( ( _info._color_type == PNG_COLOR_TYPE_GRAY && (int) _info._trans_values[0].gray > sample_max ) || ( _info._color_type == PNG_COLOR_TYPE_RGB &&( (int) _info._trans_values[0].red > sample_max || (int) _info._trans_values[0].green > sample_max || (int) _info._trans_values[0].blue > sample_max ) ) ) )
372 Вызывает png_set_compression_level( get_struct() , _info._compression_level )
376 Вызывает png_set_compression_mem_level( get_struct() , _info._compression_mem_level )
380 Вызывает png_set_compression_strategy( get_struct() , _info._compression_strategy )
384 Вызывает png_set_compression_window_bits( get_struct() , _info._compression_window_bits )
388 Вызывает png_set_compression_method( get_struct() , _info._compression_method )
392 Вызывает png_set_compression_buffer_size( get_struct() , _info._compression_buffer_size )
396 Ветка препроцессора — #ifdef BOOST_GIL_IO_PNG_DITHERING_SUPPORTED
398   Если ( _info._set_dithering )
400     Вызывает png_set_dither( get_struct() , &_info._dithering_palette.front() , _info._dithering_num_palette , _info._dithering_maximum_colors , &_info._dithering_histogram.front() , _info._full_dither )
411 Если ( _info._set_filter )
413   Вызывает png_set_filter( get_struct() , 0 , _info._filter )
420 Если ( _info._invert_mono )
422   Вызывает png_set_invert_mono( get_struct() )
426 Если ( _info._set_true_bits )
428   Вызывает png_set_sBIT( get_struct() , get_info() , &_info._true_bits.front() )
435 Если ( _info._set_srgb_intent )
437   Вызывает png_set_sRGB( get_struct() , get_info() , _info._srgb_intent )
444 Если ( _info._strip_alpha )
446   Вызывает png_set_strip_alpha( get_struct() )
450 Если ( _info._swap_alpha )
452   Вызывает png_set_swap_alpha( get_struct() )
456 Вызывает png_write_info( get_struct() , get_info() )
```

<a id="sym-1658342"></a>

## boost::gil::writer_backend::write_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/writer_backend.hpp, строка 463 · function

```
void boost::gil::writer_backend::write_data(png_structp png_ptr,png_bytep data,png_size_t length)
```

AST · строки 463–470

```
468 Вызывает static_cast< Device* >( png_get_io_ptr( png_ptr ))->write( data , length )
```

<a id="sym-1658343"></a>

## boost::gil::writer_backend::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/writer_backend.hpp, строка 472 · function

```
void boost::gil::writer_backend::flush(png_structp png_ptr)
```

AST · строки 472–475

```
474 Вызывает static_cast< Device* >(png_get_io_ptr(png_ptr) )->flush()
```

<a id="sym-1658344"></a>

## boost::gil::writer_backend::init_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/detail/writer_backend.hpp, строка 479 · function

```
void boost::gil::writer_backend::init_io(png_structp png_ptr)
```

AST · строки 479–486

```
481 Вызывает png_set_write_fn( png_ptr , static_cast< void* > ( &this->_io_dev ) , static_cast< png_rw_ptr > ( &this_t::write_data ) , static_cast< png_flush_ptr >( &this_t::flush ) )
```

<a id="sym-1658345"></a>

## boost::gil::png_read_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 19 · function

```
point_t boost::gil::png_read_dimensions(String const & filename)
```

AST · строки 19–24

```
21 Операция — using backend_t = typename get_reader_backend<String, png_tag>::type;
22 Объявляет — backend_t backend = read_image_info(filename, png_tag());
23 Возвращает { static_cast<std::ptrdiff_t>(backend._info._width), static_cast<std::ptrdiff_t>(backend._info._height) }
```

<a id="sym-1658346"></a>

## boost::gil::png_read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 35 · function

```
void boost::gil::png_read_view(const String & filename,const View & view)
```

AST · строки 35–43

```
39 Вызывает read_view( filename , view , png_tag() )
```

<a id="sym-1658347"></a>

## boost::gil::png_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 54 · function

```
void boost::gil::png_read_image(const String & filename,Image & img)
```

AST · строки 54–62

```
58 Вызывает read_image( filename , img , png_tag() )
```

<a id="sym-1658348"></a>

## boost::gil::png_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 72 · function

```
void boost::gil::png_read_and_convert_view(const String & filename,const View & view,CC cc)
```

AST · строки 72–82

```
77 Вызывает read_and_convert_view( filename , view , cc , png_tag() )
```

<a id="sym-1658349"></a>

## boost::gil::png_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 91 · function

```
void boost::gil::png_read_and_convert_view(const String & filename,const View & view)
```

AST · строки 91–99

```
95 Вызывает read_and_convert_view( filename , view , png_tag() )
```

<a id="sym-1658350"></a>

## boost::gil::png_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 109 · function

```
void boost::gil::png_read_and_convert_image(const String & filename,Image & img,CC cc)
```

AST · строки 109–119

```
114 Вызывает read_and_convert_image( filename , img , cc , png_tag() )
```

<a id="sym-1658351"></a>

## boost::gil::png_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 128 · function

```
void boost::gil::png_read_and_convert_image(const String filename,Image & img)
```

AST · строки 128–136

```
132 Вызывает read_and_convert_image( filename , img , png_tag() )
```

<a id="sym-1658352"></a>

## boost::gil::png_write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/old.hpp, строка 146 · function

```
void boost::gil::png_write_view(const String & filename,const View & view)
```

AST · строки 146–154

```
150 Вызывает write_view( filename , view , png_tag() )
```

<a id="sym-1658353"></a>

## boost::gil::png_info_base::png_info_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 293 · function

```
boost::gil::png_info_base::png_info_base()
```

AST · строки 293–402

```
294 Инициализирует — : _width ( 0 ) , _height( 0 ) , _bit_depth ( 0 ) , _color_type ( 0 ) , _interlace_method ( PNG_INTERLACE_NONE ) , _compression_method( PNG_COMPRESSION_TYPE_DEFAULT ) , _filter_method ( PNG_FILTER_TYPE_DEFAULT ) , _num_channels( 0 ) #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED , _valid_cie_colors( 0 ) , _white_x ( 0.0 ) , _white_y ( 0.0 ) , _red_x ( 0.0 ) , _red_y ( 0.0 ) , _green_x ( 0.0 ) , _green_y ( 0.0 ) , _blue_x ( 0.0 ) , _blue_y ( 0.0 ) , _valid_file_gamma( 0 ) , _file_gamma ( 1.0 ) #else , _valid_cie_colors( 0 ) , _white_x ( 0 ) , _white_y ( 0 ) , _red_x ( 0 ) , _red_y ( 0 ) , _green_x ( 0 ) , _green_y ( 0 ) , _blue_x ( 0 ) , _blue_y ( 0 ) , _valid_file_gamma( 0 ) , _file_gamma ( 1 ) #endif // BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED , _valid_icc_profile ( 0 ) , _icc_name ( ) , _iccp_compression_type( PNG_COMPRESSION_TYPE_BASE ) , _profile ( ) , _profile_length ( 0 ) , _valid_intent( 0 ) , _intent ( 0 ) , _valid_palette( 0 ) , _palette ( ) , _num_palette ( 0 ) , _valid_background( 0 ) , _background ( ) , _valid_histogram( 0 ) , _histogram ( ) , _valid_offset ( 0 ) , _offset_x ( 0 ) , _offset_y ( 0 ) , _off_unit_type( PNG_OFFSET_PIXEL ) , _valid_pixel_calibration( 0 ) , _purpose ( ) , _X0 ( 0 ) , _X1 ( 0 ) , _cal_type ( 0 ) , _num_params ( 0 ) , _units ( ) , _params ( ) , _valid_resolution( 0 ) , _res_x ( 0 ) , _res_y ( 0 ) , _phy_unit_type ( PNG_RESOLUTION_UNKNOWN ) , _pixels_per_meter( 0 ) , _valid_significant_bits( 0 ) , _sig_bits ( ) , _valid_scale_factors( 0 ) , _scale_unit ( PNG_SCALE_UNKNOWN ) #ifdef BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED , _scale_width ( 0.0 ) , _scale_height( 0.0 ) #else #ifdef BOOST_GIL_IO_PNG_FIXED_POINT_SUPPORTED , _scale_width ( 0 ) , _scale_height( 0 ) #else , _scale_width () , _scale_height() #endif // BOOST_GIL_IO_PNG_FIXED_POINT_SUPPORTED #endif // BOOST_GIL_IO_PNG_FLOATING_POINT_SUPPORTED , _valid_text( 0 ) , _text ( ) , _num_text ( 0 ) , _valid_modification_time( 0 ) , _mod_time ( ) , _valid_transparency_factors( 0 ) , _trans ( ) , _num_trans ( 0 ) , _trans_values ( )
402 Пустое тело функции.
```

<a id="sym-1658354"></a>

## boost::gil::image_read_info::image_read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 576 · function

```
boost::gil::image_read_info::image_read_info()
```

AST · строки 576–578

```
577 Инициализирует — : png_info_base()
578 Пустое тело функции.
```

<a id="sym-1658355"></a>

## boost::gil::png_read_settings_base::png_read_settings_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 587 · function

```
boost::gil::png_read_settings_base::png_read_settings_base()
```

AST · строки 587–605

```
589 Записывает в _read_cie_chromacities значение false
590 Записывает в _read_file_gamma значение false
591 Записывает в _read_icc_profile значение false
592 Записывает в _read_intent значение false
593 Записывает в _read_palette значение false
594 Записывает в _read_background значение false
595 Записывает в _read_histogram значение false
596 Записывает в _read_screen_offsets значение false
597 Записывает в _read_pixel_calibration значение false
598 Записывает в _read_physical_resolution значение false
599 Записывает в _read_pixels_per_meter значение false
600 Записывает в _read_number_of_significant_bits значение false
601 Записывает в _read_scale_factors значение false
602 Записывает в _read_comments значение false
603 Записывает в _read_last_modification_time значение false
604 Записывает в _read_transparency_data значение false
```

<a id="sym-1658356"></a>

## boost::gil::png_read_settings_base::set_read_members_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 608 · function

```
void boost::gil::png_read_settings_base::set_read_members_true()
```

AST · строки 608–626

```
610 Записывает в _read_cie_chromacities значение true
611 Записывает в _read_file_gamma значение true
612 Записывает в _read_icc_profile значение true
613 Записывает в _read_intent значение true
614 Записывает в _read_palette значение true
615 Записывает в _read_background значение true
616 Записывает в _read_histogram значение true
617 Записывает в _read_screen_offsets значение true
618 Записывает в _read_pixel_calibration значение true
619 Записывает в _read_physical_resolution значение true
620 Записывает в _read_pixels_per_meter значение true
621 Записывает в _read_number_of_significant_bits значение true
622 Записывает в _read_scale_factors значение true
623 Записывает в _read_comments значение true
624 Записывает в _read_last_modification_time значение true
625 Записывает в _read_transparency_data значение true
```

<a id="sym-1658357"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 672 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 672–676

```
673 Инициализирует — : image_read_settings_base() , png_read_settings_base() , _screen_gamma( 1.0 )
676 Пустое тело функции.
```

<a id="sym-1658358"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 682 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim,const bool apply_screen_gamma=false,const png_gamma::type & screen_gamma=1.0)
```

AST · строки 682–693

```
687 Инициализирует — : image_read_settings_base( top_left , dim ) , png_read_settings_base() , _apply_screen_gamma( apply_screen_gamma ) , _screen_gamma( screen_gamma )
693 Пустое тело функции.
```

<a id="sym-1658359"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 711 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 711–716

```
712 Инициализирует — : image_read_settings_base() , png_read_settings_base() , _apply_screen_gamma( false ) , _screen_gamma ( 2 )
716 Пустое тело функции.
```

<a id="sym-1658360"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 718 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim)
```

AST · строки 718–727

```
721 Инициализирует — : image_read_settings_base( top_left , dim ) , png_read_settings_base() , _apply_screen_gamma( false ) , _screen_gamma ( 2 )
727 Пустое тело функции.
```

<a id="sym-1658361"></a>

## boost::gil::image_write_info::image_write_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/png/tags.hpp, строка 742 · function

```
boost::gil::image_write_info::image_write_info(const png_compression_type::type compression_type=png_compression_type::default_value,const png_compression_level::type compression_level=png_compression_level::default_value,const png_compression_mem_level::type compression_mem_level=png_compression_mem_level::default_value,const png_compression_strategy::type compression_strategy=png_compression_strategy::default_value,const png_compression_window_bits::type compression_window_bits=png_compression_window_bits::default_value,const png_compression_method::type compression_method=png_compression_method::default_value,const png_compression_buffer_size::type compression_buffer_size=png_compression_buffer_size::default_value,const png_dithering_num_palette::type num_palette=png_dithering_num_palette::default_value,const png_dithering_maximum_colors::type maximum_colors=png_dithering_maximum_colors::default_value,const png_full_dither::type full_dither=png_full_dither::default_value,const png_filter::type filter=png_filter::default_value,const png_invert_mono::type invert_mono=png_invert_mono::default_value,const png_srgb_intent::type srgb_intent=png_srgb_intent::default_value,const png_strip_alpha::type strip_alpha=png_strip_alpha::default_value,const png_swap_alpha::type swap_alpha=png_swap_alpha::default_value)
```

AST · строки 742–788

```
758 Инициализирует — : png_info_base() , _compression_type( compression_type ) , _compression_level( compression_level ) , _compression_mem_level( compression_mem_level ) , _compression_strategy( compression_strategy ) , _compression_window_bits( compression_window_bits ) , _compression_method( compression_method ) , _compression_buffer_size( compression_buffer_size ) , _set_dithering( false ) , _dithering_palette() , _dithering_num_palette( num_palette ) , _dithering_maximum_colors( maximum_colors ) , _dithering_histogram() , _full_dither( full_dither ) , _set_filter( false ) , _filter( filter ) , _invert_mono( invert_mono ) , _set_true_bits( false ) , _true_bits() , _set_srgb_intent( false ) , _srgb_intent( srgb_intent ) , _strip_alpha( strip_alpha ) , _swap_alpha( swap_alpha )
788 Пустое тело функции.
```

<a id="sym-1658362"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/is_allowed.hpp, строка 18 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<pnm_tag> & info,std::true_type)
```

AST · строки 18–39

```
22 Объявляет — pnm_image_type::type asc_type = is_read_supported< typename get_pixel_type< View >::type , pnm_tag >::_asc_type;
26 Объявляет — pnm_image_type::type bin_type = is_read_supported< typename get_pixel_type< View >::type , pnm_tag >::_bin_type;
29 Если ( info._type == pnm_image_type::mono_asc_t::value )
32   Возвращает ( asc_type == pnm_image_type::gray_asc_t::value )
36 Возвращает ( asc_type == info._type || bin_type == info._type )
```

<a id="sym-1658363"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/is_allowed.hpp, строка 42 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<pnm_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–47

```
46 Возвращает true
```

<a id="sym-1658364"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 62 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<pnm_tag> & settings)
```

AST · строки 62–71

```
65 Инициализирует — : reader_base< pnm_tag , ConversionPolicy >() , backend_t( io_dev , settings )
71 Пустое тело функции.
```

<a id="sym-1658365"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 73 · function

```
boost::gil::reader::reader(const Device & io_dev,const cc_t & cc,const image_read_settings<pnm_tag> & settings)
```

AST · строки 73–83

```
77 Инициализирует — : reader_base< pnm_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings )
83 Пустое тело функции.
```

<a id="sym-1658366"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 86 · function

```
void boost::gil::reader::apply(const View & view)
```

AST · строки 86–151

```
88 Операция — using is_read_and_convert_t = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
94 Вызывает io_error_if( !detail::is_allowed< View >( this->_info , is_read_and_convert_t() ) , "Image types aren't compatible." )
100 Выбор ветви — switch( this->_info._type )
103   Ветка pnm_image_type::mono_asc_t::value
104   Ветка pnm_image_type::gray_asc_t::value
106     Записывает в this->_scanline_length значение this->_info._width
108     Вызывает read_text_data< gray8_view_t >( view )
110     Выходит из ближайшего цикла или switch — break;
113   Ветка pnm_image_type::color_asc_t::value
115     Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb8_view_t >::value
117     Вызывает read_text_data< rgb8_view_t >( view )
119     Выходит из ближайшего цикла или switch — break;
122   Ветка pnm_image_type::mono_bin_t::value
125     Записывает в this->_scanline_length значение ( this->_info._width + 7 ) >> 3
127     Вызывает read_bin_data< gray1_image_t::view_t >( view )
129     Выходит из ближайшего цикла или switch — break;
132   Ветка pnm_image_type::gray_bin_t::value
135     Записывает в this->_scanline_length значение this->_info._width
137     Вызывает read_bin_data< gray8_view_t >( view )
139     Выходит из ближайшего цикла или switch — break;
142   Ветка pnm_image_type::color_bin_t::value
145     Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb8_view_t >::value
147     Вызывает read_bin_data< rgb8_view_t >( view )
148     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1658367"></a>

## boost::gil::reader::read_text_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 158 · function

```
void boost::gil::reader::read_text_data(const View_Dst & dst)
```

AST · строки 158–174

```
160 Операция — using y_t = typename View_Dst::y_coord_t;
162 Объявляет — byte_vector_t row( this->_scanline_length );
165 Цикл — for( int y = 0; y < this->_settings._top_left.y; ++y )
167   Вызывает read_text_row< View_Src >( dst, row, y, false )
170 Цикл — for( y_t y = 0; y < dst.height(); ++y )
172   Вызывает read_text_row< View_Src >( dst, row, y, true )
```

<a id="sym-1658368"></a>

## boost::gil::reader::read_text_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 179 · function

```
void boost::gil::reader::read_text_row(const View_Dst & dst,byte_vector_t & row,typename View_Dst::y_coord_t y,bool process)
```

AST с фрагментами · строки 179–245

```
185 Объявляет — View_Src src = interleaved_view( this->_info._width , 1 , (typename View_Src::value_type*) &row.front() , this->_scanline_length );
191 Цикл — for( uint32_t x = 0; x < this->_scanline_length; ++x )
193   Цикл — for( uint32_t k = 0; ; )
195     Объявляет — int ch = this->_io_dev.getc_unchecked();
197     Если ( isdigit( ch ))
199       Записывает в buf[ k++ ] значение static_cast< char >( ch )
201     Иначе
201       Если ( k )
203         Записывает в buf[ k ] значение 0
204         Выходит из ближайшего цикла или switch — break;
206       Иначе
206         Если ( ch == EOF || !isspace( ch ))
208           Завершает вызов без значения
212   Если ( process )
214     Объявляет — int value = atoi( buf );
216     Если ( this->_info._max_value == 1 )
218       Операция — using channel_t = typename channel_type<typename get_pixel_type<View_Dst>::type>::type;
221       Записывает в row[x] значение ( value != 0 ) ? typename channel_traits< channel_t >::value_type( 0 ) : channel_traits< channel_t >::max_value()
225     Иначе
227       Записывает в row[x] значение static_cast< byte_t >( value )
232 Если ( process )
236   Фрагмент с неоднозначным синтаксисом — copy_data< View_Dst , View_Src >( dst , src , y , typename std::is_same< View_Dst , gray1_image_t::view_t >::type() )
243   Операция — ;
```

<a id="sym-1658369"></a>

## boost::gil::reader::copy_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 250 · function

```
void boost::gil::reader::copy_data(const View_Dst & dst,const View_Src & src,typename View_Dst::y_coord_t y,std::true_type)
```

AST · строки 250–272

```
256 Если ( this->_info._max_value == 1 )
258   Объявляет — typename View_Dst::x_iterator it = dst.row_begin( y );
260   Цикл — for( typename View_Dst::x_coord_t x = 0 ; x < dst.width() ; ++x )
265     Записывает в it[x] значение src[x]
268 Иначе
270   Вызывает copy_data(dst, src, y, std::false_type{})
```

<a id="sym-1658370"></a>

## boost::gil::reader::copy_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 277 · function

```
void boost::gil::reader::copy_data(const View_Dst & view,const View_Src & src,typename View_Dst::y_coord_t y,std::false_type)
```

AST · строки 277–290

```
283 Объявляет — typename View_Src::x_iterator beg = src.row_begin( 0 ) + this->_settings._top_left.x;
284 Объявляет — typename View_Src::x_iterator end = beg + this->_settings._dim.x;
286 Вызывает this->_cc_policy.read( beg , end , view.row_begin( y ) )
```

<a id="sym-1658371"></a>

## boost::gil::reader::read_bin_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 296 · function

```
void boost::gil::reader::read_bin_data(const View_Dst & view)
```

AST · строки 296–343

```
298 Операция — using y_t = typename View_Dst::y_coord_t;
299 Операция — using is_bit_aligned_t = typename is_bit_aligned<typename View_Src::value_type>::type;
301 Операция — using rh_t = detail::row_buffer_helper_view<View_Src>;
302 Объявляет — rh_t rh( this->_scanline_length, true );
304 Объявляет — typename rh_t::iterator_t beg = rh.begin() + this->_settings._top_left.x;
305 Объявляет — typename rh_t::iterator_t end = beg + this->_settings._dim.x;
309 Объявляет — detail::negate_bits < typename rh_t::buffer_t, std::integral_constant<bool, is_bit_aligned_t::value> // TODO: Simplify after MPL removal > neg;
315 Объявляет — detail::swap_half_bytes < typename rh_t::buffer_t, std::integral_constant<bool, is_bit_aligned_t::value> // TODO: Simplify after MPL removal > swhb;
322 Цикл — for( y_t y = 0; y < this->_settings._top_left.y; ++y )
324   Вызывает this->_io_dev.read( reinterpret_cast< byte_t* >( rh.data() ) , this->_scanline_length )
329 Цикл — for( y_t y = 0; y < view.height(); ++y )
331   Вызывает this->_io_dev.read( reinterpret_cast< byte_t* >( rh.data() ) , this->_scanline_length )
335   Вызывает neg( rh.buffer() )
336   Вызывает swhb( rh.buffer() )
338   Вызывает this->_cc_policy.read( beg , end , view.row_begin( y ) )
```

<a id="sym-1658372"></a>

## boost::gil::detail::pnm_type_format_checker::pnm_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 356 · function

```
boost::gil::detail::pnm_type_format_checker::pnm_type_format_checker(pnm_image_type::type type)
```

AST · строки 356–358

```
357 Инициализирует — : _type( type )
358 Пустое тело функции.
```

<a id="sym-1658373"></a>

## boost::gil::detail::pnm_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 361 · function

```
bool boost::gil::detail::pnm_type_format_checker::apply()
```

AST · строки 361–371

```
363 Операция — using is_supported_t = is_read_supported < typename get_pixel_type<typename Image::view_t>::type, pnm_tag >;
369 Возвращает is_supported_t::_asc_type == _type || is_supported_t::_bin_type == _type
```

<a id="sym-1658374"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 411 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<pnm_tag> & settings)
```

AST · строки 411–417

```
414 Инициализирует — : parent_t( io_dev , settings )
417 Пустое тело функции.
```

<a id="sym-1658375"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/read.hpp, строка 420 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 420–444

```
422 Объявляет — detail::pnm_type_format_checker format_checker( this->_info._type );
424 Если ( !detail::construct_matched( images , format_checker ))
428   Вызывает io_error( "No matching image type between those of the given any_image and that of the file" )
430 Иначе
432   Вызывает this->init_image( images , this->_settings )
436   Объявляет — detail::dynamic_io_fnobj< detail::pnm_read_is_supported , parent_t > op( this );
440   Вызывает variant2::visit( op ,view( images ) )
```

<a id="sym-1658376"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/reader_backend.hpp, строка 34 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<pnm_tag> & settings)
```

AST · строки 34–54

```
37 Инициализирует — : _io_dev ( io_dev ) , _settings( settings ) , _info() , _scanline_length( 0 )
43 Вызывает read_header()
45 Если ( _settings._dim.x == 0 )
47   Записывает в _settings._dim.x значение _info._width
50 Если ( _settings._dim.y == 0 )
52   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658377"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/reader_backend.hpp, строка 56 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 56–82

```
59 Вызывает io_error_if( read_char() != 'P', "Invalid PNM signature" )
61 Записывает в _info._type значение read_char() - '0'
63 Вызывает io_error_if( _info._type < pnm_image_type::mono_asc_t::value || _info._type > pnm_image_type::color_bin_t::value , "Invalid PNM file (supports P1 to P6)" )
67 Записывает в _info._width значение read_int()
68 Записывает в _info._height значение read_int()
70 Если ( _info._type == pnm_image_type::mono_asc_t::value || _info._type == pnm_image_type::mono_bin_t::value )
72   Записывает в _info._max_value значение 1
74 Иначе
76   Записывает в _info._max_value значение read_int()
78   Вызывает io_error_if( _info._max_value > 255 , "Unsupported PNM format (supports maximum value 255)" )
```

<a id="sym-1658378"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/reader_backend.hpp, строка 85 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 85–105

```
87 Если ( _settings._dim.x > 0 )
89   Если ( img_dim.x < _settings._dim.x )
89     Вызывает io_error( "Supplied image is too small" )
91 Иначе
93   Если ( img_dim.x < _info._width )
93     Вызывает io_error( "Supplied image is too small" )
97 Если ( _settings._dim.y > 0 )
99   Если ( img_dim.y < _settings._dim.y )
99     Вызывает io_error( "Supplied image is too small" )
101 Иначе
103   Если ( img_dim.y < _info._height )
103     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658379"></a>

## boost::gil::reader_backend::read_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/reader_backend.hpp, строка 110 · function

```
char boost::gil::reader_backend::read_char()
```

AST · строки 110–125

```
112 Объявляет — char ch;
114 Если (( ch = _io_dev.getc() ) == '#' )
117   Тело цикла — do
119     Записывает в ch значение _io_dev.getc()
117   Условие продолжения — (ch != '\n' && ch != '\r')
124 Возвращает ch
```

<a id="sym-1658380"></a>

## boost::gil::reader_backend::read_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/reader_backend.hpp, строка 127 · function

```
unsigned int boost::gil::reader_backend::read_int()
```

AST · строки 127–161

```
129 Объявляет — char ch;
132 Тело цикла — do
134   Записывает в ch значение read_char()
132 Условие продолжения — (ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r')
138 Если ( ch < '0' || ch > '9' )
140   Вызывает io_error( "Unexpected characters reading decimal digits" )
143 Объявляет — unsigned val = 0;
145 Тело цикла — do
147   Объявляет — unsigned dig = ch - '0';
149   Если ( val > INT_MAX / 10 - dig )
151     Вызывает io_error( "Integer too large" )
154   Записывает в val значение val * 10 + dig
156   Записывает в ch значение read_char()
145 Условие продолжения — ( '0' <= ch && ch <= '9' )
160 Возвращает val
```

<a id="sym-1658381"></a>

## boost::gil::scanline_reader::scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 49 · function

```
boost::gil::scanline_reader::scanline_reader(Device & device,const image_read_settings<pnm_tag> & settings)
```

AST · строки 49–57

```
52 Инициализирует — : backend_t( device , settings )
56 Вызывает initialize()
```

<a id="sym-1658382"></a>

## boost::gil::scanline_reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 60 · function

```
void boost::gil::scanline_reader::read(byte_t * dst,int)
```

Передаёт управление _read_function с аргументами  this, dst . Сам вызов записан как отдельная инструкция.

AST · строки 60–65

```
64 Вызывает _read_function( this, dst )
```

<a id="sym-1658383"></a>

## boost::gil::scanline_reader::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 68 · function

```
void boost::gil::scanline_reader::skip(byte_t *,int)
```

Передаёт управление _skip_function с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает _skip_function( this )
```

<a id="sym-1658384"></a>

## boost::gil::scanline_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 73 · function

```
iterator_t boost::gil::scanline_reader::begin()
```

Возвращает результат iterator_t с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает iterator_t( *this )
```

<a id="sym-1658385"></a>

## boost::gil::scanline_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 74 · function

```
iterator_t boost::gil::scanline_reader::end()
```

Возвращает результат iterator_t с аргументами  *this, this->_info._height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает iterator_t( *this, this->_info._height )
```

<a id="sym-1658386"></a>

## boost::gil::scanline_reader::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 78 · function

```
void boost::gil::scanline_reader::initialize()
```

AST · строки 78–140

```
80 Выбор ветви — switch( this->_info._type )
83   Ветка pnm_image_type::mono_asc_t::value
84   Ветка pnm_image_type::gray_asc_t::value
86     Записывает в this->_scanline_length значение this->_info._width
88     Записывает в _read_function значение std::mem_fn(&this_t::read_text_row)
89     Записывает в _skip_function значение std::mem_fn(&this_t::skip_text_row)
91     Выходит из ближайшего цикла или switch — break;
94   Ветка pnm_image_type::color_asc_t::value
96     Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb8_view_t >::value
98     Записывает в _read_function значение std::mem_fn(&this_t::read_text_row)
99     Записывает в _skip_function значение std::mem_fn(&this_t::skip_text_row)
101     Выходит из ближайшего цикла или switch — break;
105   Ветка pnm_image_type::mono_bin_t::value
108     Записывает в this->_scanline_length значение ( this->_info._width + 7 ) >> 3
110     Записывает в _read_function значение std::mem_fn(&this_t::read_binary_bit_row)
111     Записывает в _skip_function значение std::mem_fn(&this_t::skip_binary_row)
113     Выходит из ближайшего цикла или switch — break;
116   Ветка pnm_image_type::gray_bin_t::value
119     Записывает в this->_scanline_length значение this->_info._width
121     Записывает в _read_function значение std::mem_fn(&this_t::read_binary_byte_row)
122     Записывает в _skip_function значение std::mem_fn(&this_t::skip_binary_row)
124     Выходит из ближайшего цикла или switch — break;
127   Ветка pnm_image_type::color_bin_t::value
130     Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb8_view_t >::value
132     Записывает в _read_function значение std::mem_fn(&this_t::read_binary_byte_row)
133     Записывает в _skip_function значение std::mem_fn(&this_t::skip_binary_row)
135     Выходит из ближайшего цикла или switch — break;
138   Ветка default
138     Вызывает io_error( "Unsupported pnm file." )
138     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1658387"></a>

## boost::gil::scanline_reader::read_text_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 142 · function

```
void boost::gil::scanline_reader::read_text_row(byte_t * dst)
```

AST · строки 142–179

```
144 Цикл — for( std::size_t x = 0; x < this->_scanline_length; ++x )
146   Цикл — for( uint32_t k = 0; ; )
148     Объявляет — int ch = this->_io_dev.getc_unchecked();
150     Если ( isdigit( ch ))
152       Записывает в _text_buffer[ k++ ] значение static_cast< char >( ch )
154     Иначе
154       Если ( k )
156         Записывает в _text_buffer[ k ] значение 0
157         Выходит из ближайшего цикла или switch — break;
159       Иначе
159         Если ( ch == EOF || !isspace( ch ))
161           Завершает вызов без значения
165   Объявляет — int value = atoi( _text_buffer );
167   Если ( this->_info._max_value == 1 )
170     Записывает в dst[x] значение ( value != 0 ) ? 0 : 255
174   Иначе
176     Записывает в dst[x] значение static_cast< byte_t >( value )
```

<a id="sym-1658388"></a>

## boost::gil::scanline_reader::skip_text_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 181 · function

```
void boost::gil::scanline_reader::skip_text_row()
```

AST · строки 181–203

```
183 Цикл — for( std::size_t x = 0; x < this->_scanline_length; ++x )
185   Цикл — for( uint32_t k = 0; ; )
187     Объявляет — int ch = this->_io_dev.getc_unchecked();
189     Если ( isdigit( ch ))
191       Операция — k++
193     Иначе
193       Если ( k )
195         Выходит из ближайшего цикла или switch — break;
197       Иначе
197         Если ( ch == EOF || !isspace( ch ))
199           Завершает вызов без значения
```

<a id="sym-1658389"></a>

## boost::gil::scanline_reader::read_binary_bit_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 206 · function

```
void boost::gil::scanline_reader::read_binary_bit_row(byte_t * dst)
```

AST · строки 206–215

```
208 Вызывает this->_io_dev.read( dst , this->_scanline_length )
212 Вызывает _negate_bits ( dst, this->_scanline_length )
213 Вызывает _swap_half_bytes( dst, this->_scanline_length )
```

<a id="sym-1658390"></a>

## boost::gil::scanline_reader::read_binary_byte_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 217 · function

```
void boost::gil::scanline_reader::read_binary_byte_row(byte_t * dst)
```

Передаёт управление this->_io_dev.read с аргументами  dst , this->_scanline_length . Сам вызов записан как отдельная инструкция.

AST · строки 217–222

```
219 Вызывает this->_io_dev.read( dst , this->_scanline_length )
```

<a id="sym-1658391"></a>

## boost::gil::scanline_reader::skip_binary_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/scanline_read.hpp, строка 224 · function

```
void boost::gil::scanline_reader::skip_binary_row()
```

AST · строки 224–227

```
226 Вызывает this->_io_dev.seek( static_cast<long>( this->_scanline_length ), SEEK_CUR )
```

<a id="sym-1658392"></a>

## boost::gil::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 61 · function

```
boost::gil::writer::writer(const Device & io_dev,const image_write_info<pnm_tag> & info)
```

AST · строки 61–67

```
64 Инициализирует — : backend_t( io_dev , info )
67 Пустое тело функции.
```

<a id="sym-1658393"></a>

## boost::gil::writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 70 · function

```
void boost::gil::writer::apply(const View & view)
```

AST с фрагментами · строки 70–108

```
72 Операция — using pixel_t = typename get_pixel_type<View>::type;
74 Объявляет — std::size_t width = view.width();
75 Объявляет — std::size_t height = view.height();
77 Объявляет — std::size_t chn = num_channels< View >::value;
78 Объявляет — std::size_t pitch = chn * width;
80 Объявляет — unsigned int type = get_type< num_channels< View >::value >( is_bit_aligned< pixel_t >() );
86 Объявляет — std::string str( "P" );
87 Обновляет str операцией += с std::to_string( type ) + std::string( " " )
88 Вызывает this->_io_dev.print_line( str )
90 Вызывает str.clear()
91 Обновляет str операцией += с std::to_string( width ) + std::string( " " )
92 Вызывает this->_io_dev.print_line( str )
94 Вызывает str.clear()
95 Обновляет str операцией += с std::to_string( height ) + std::string( " " )
96 Вызывает this->_io_dev.print_line( str )
98 Если ( type != pnm_image_type::mono_bin_t::value )
100   Вызывает this->_io_dev.print_line( "255 ")
104 Фрагмент с неоднозначным синтаксисом — write_data( view , pitch , typename is_bit_aligned< pixel_t >::type() )
107 Операция — ;
```

<a id="sym-1658394"></a>

## boost::gil::writer::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 113 · function

```
unsigned int boost::gil::writer::get_type(std::true_type)
```

AST · строки 113–121

```
115 Возвращает mp11::mp_if_c < Channels == 1, pnm_image_type::mono_bin_t, pnm_image_type::color_bin_t >::value
```

<a id="sym-1658395"></a>

## boost::gil::writer::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 124 · function

```
unsigned int boost::gil::writer::get_type(std::false_type)
```

AST · строки 124–132

```
126 Возвращает mp11::mp_if_c < Channels == 1, pnm_image_type::gray_bin_t, pnm_image_type::color_bin_t >::value
```

<a id="sym-1658396"></a>

## boost::gil::writer::write_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 135 · function

```
void boost::gil::writer::write_data(const View & src,std::size_t pitch,const std::true_type &)
```

AST · строки 135–158

```
140 Операция — static_assert(std::is_same<View, typename gray1_image_t::view_t>::value, "");
142 Объявляет — byte_vector_t row( pitch / 8 );
144 Операция — using x_it_t = typename View::x_iterator;
145 Объявляет — x_it_t row_it = x_it_t( &( *row.begin() ));
147 Объявляет — detail::negate_bits<byte_vector_t, std::true_type> negate;
148 Объявляет — detail::mirror_bits<byte_vector_t, std::true_type> mirror;
149 Цикл — for (typename View::y_coord_t y = 0; y < src.height(); ++y)
151   Вызывает std::copy(src.row_begin(y), src.row_end(y), row_it)
153   Вызывает mirror(row)
154   Вызывает negate(row)
156   Вызывает this->_io_dev.write(&row.front(), pitch / 8)
```

<a id="sym-1658397"></a>

## boost::gil::writer::write_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 161 · function

```
void boost::gil::writer::write_data(const View & src,std::size_t pitch,const std::false_type &)
```

AST · строки 161–203

```
166 Объявляет — std::vector< pixel< typename channel_type< View >::type , layout<typename color_space_type< View >::type > > > buf( src.width() );
180 Объявляет — byte_t* row_addr = reinterpret_cast< byte_t* >( &buf.front() );
182 Цикл — for( typename View::y_coord_t y = 0 ; y < src.height() ; ++y )
196   Вызывает std::copy( src.row_begin( y ) , src.row_end ( y ) , buf.begin() )
201   Вызывает this->_io_dev.write( row_addr, pitch )
```

<a id="sym-1658398"></a>

## boost::gil::dynamic_image_writer::dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 221 · function

```
boost::gil::dynamic_image_writer::dynamic_image_writer(const Device & io_dev,const image_write_info<pnm_tag> & info)
```

AST · строки 221–227

```
224 Инициализирует — : parent_t( io_dev , info )
227 Пустое тело функции.
```

<a id="sym-1658399"></a>

## boost::gil::dynamic_image_writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/write.hpp, строка 230 · function

```
void boost::gil::dynamic_image_writer::apply(const any_image_view<Views...> & views)
```

AST · строки 230–237

```
232 Объявляет — detail::dynamic_io_fnobj< detail::pnm_write_is_supported , parent_t > op( this );
236 Вызывает variant2::visit( op, views )
```

<a id="sym-1658400"></a>

## boost::gil::writer_backend::writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/detail/writer_backend.hpp, строка 34 · function

```
boost::gil::writer_backend::writer_backend(const Device & io_dev,const image_write_info<pnm_tag> & info)
```

AST · строки 34–39

```
37 Инициализирует — : _io_dev( io_dev ) , _info( info )
39 Пустое тело функции.
```

<a id="sym-1658401"></a>

## boost::gil::pnm_read_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 19 · function

```
point_t boost::gil::pnm_read_dimensions(String const & filename)
```

AST · строки 19–24

```
21 Операция — using backend_t = typename get_reader_backend<String, pnm_tag>::type;
22 Объявляет — backend_t backend = read_image_info(filename, pnm_tag());
23 Возвращает { backend._info._width, backend._info._height }
```

<a id="sym-1658402"></a>

## boost::gil::pnm_read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 35 · function

```
void boost::gil::pnm_read_view(const String & filename,const View & view)
```

AST · строки 35–43

```
39 Вызывает read_view( filename , view , pnm_tag() )
```

<a id="sym-1658403"></a>

## boost::gil::pnm_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 54 · function

```
void boost::gil::pnm_read_image(const String & filename,Image & img)
```

AST · строки 54–62

```
58 Вызывает read_image( filename , img , pnm_tag() )
```

<a id="sym-1658404"></a>

## boost::gil::pnm_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 72 · function

```
void boost::gil::pnm_read_and_convert_view(const String & filename,const View & view,CC cc)
```

AST · строки 72–82

```
77 Вызывает read_and_convert_view( filename , view , cc , pnm_tag() )
```

<a id="sym-1658405"></a>

## boost::gil::pnm_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 91 · function

```
void boost::gil::pnm_read_and_convert_view(const String & filename,const View & view)
```

AST · строки 91–99

```
95 Вызывает read_and_convert_view( filename , view , pnm_tag() )
```

<a id="sym-1658406"></a>

## boost::gil::pnm_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 109 · function

```
void boost::gil::pnm_read_and_convert_image(const String & filename,Image & img,CC cc)
```

AST · строки 109–119

```
114 Вызывает read_and_convert_image( filename , img , cc , pnm_tag() )
```

<a id="sym-1658407"></a>

## boost::gil::pnm_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 128 · function

```
void boost::gil::pnm_read_and_convert_image(const String filename,Image & img)
```

AST · строки 128–136

```
132 Вызывает read_and_convert_image( filename , img , pnm_tag() )
```

<a id="sym-1658408"></a>

## boost::gil::pnm_write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/old.hpp, строка 147 · function

```
void boost::gil::pnm_write_view(const String & filename,const View & view)
```

AST · строки 147–155

```
151 Вызывает write_view( filename , view , pnm_tag() )
```

<a id="sym-1658409"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/tags.hpp, строка 68 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 68–70

```
69 Инициализирует — : image_read_settings_base()
70 Пустое тело функции.
```

<a id="sym-1658410"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/pnm/tags.hpp, строка 75 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim)
```

AST · строки 75–81

```
78 Инициализирует — : image_read_settings_base( top_left , dim )
81 Пустое тело функции.
```

<a id="sym-1658411"></a>

## boost::gil::detail::raw_device_base::raw_device_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 30 · function

```
boost::gil::detail::raw_device_base::raw_device_base()
```

AST · строки 30–32

```
31 Инициализирует — : _processor_ptr( new LibRaw )
32 Пустое тело функции.
```

<a id="sym-1658412"></a>

## boost::gil::detail::raw_device_base::get_camera_manufacturer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 35 · function

```
std::string boost::gil::detail::raw_device_base::get_camera_manufacturer()
```

AST · строки 35–35

```
35 Возвращает std::string(_processor_ptr.get()->imgdata.idata.make)
```

<a id="sym-1658413"></a>

## boost::gil::detail::raw_device_base::get_camera_model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 36 · function

```
std::string boost::gil::detail::raw_device_base::get_camera_model()
```

AST · строки 36–36

```
36 Возвращает std::string(_processor_ptr.get()->imgdata.idata.model)
```

<a id="sym-1658414"></a>

## boost::gil::detail::raw_device_base::get_raw_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 37 · function

```
unsigned boost::gil::detail::raw_device_base::get_raw_count()
```

AST · строки 37–37

```
37 Возвращает _processor_ptr.get()->imgdata.idata.raw_count
```

<a id="sym-1658415"></a>

## boost::gil::detail::raw_device_base::get_dng_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 38 · function

```
unsigned boost::gil::detail::raw_device_base::get_dng_version()
```

AST · строки 38–38

```
38 Возвращает _processor_ptr.get()->imgdata.idata.dng_version
```

<a id="sym-1658416"></a>

## boost::gil::detail::raw_device_base::get_colors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 39 · function

```
int boost::gil::detail::raw_device_base::get_colors()
```

AST · строки 39–39

```
39 Возвращает _processor_ptr.get()->imgdata.idata.colors
```

<a id="sym-1658417"></a>

## boost::gil::detail::raw_device_base::get_filters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 40 · function

```
unsigned boost::gil::detail::raw_device_base::get_filters()
```

AST · строки 40–40

```
40 Возвращает _processor_ptr.get()->imgdata.idata.filters
```

<a id="sym-1658418"></a>

## boost::gil::detail::raw_device_base::get_cdesc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 41 · function

```
std::string boost::gil::detail::raw_device_base::get_cdesc()
```

AST · строки 41–41

```
41 Возвращает std::string(_processor_ptr.get()->imgdata.idata.cdesc)
```

<a id="sym-1658419"></a>

## boost::gil::detail::raw_device_base::get_raw_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 44 · function

```
unsigned short boost::gil::detail::raw_device_base::get_raw_width()
```

AST · строки 44–44

```
44 Возвращает _processor_ptr.get()->imgdata.sizes.raw_width
```

<a id="sym-1658420"></a>

## boost::gil::detail::raw_device_base::get_raw_height

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 45 · function

```
unsigned short boost::gil::detail::raw_device_base::get_raw_height()
```

AST · строки 45–45

```
45 Возвращает _processor_ptr.get()->imgdata.sizes.raw_height
```

<a id="sym-1658421"></a>

## boost::gil::detail::raw_device_base::get_image_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 46 · function

```
unsigned short boost::gil::detail::raw_device_base::get_image_width()
```

AST · строки 46–46

```
46 Возвращает _processor_ptr.get()->imgdata.sizes.width
```

<a id="sym-1658422"></a>

## boost::gil::detail::raw_device_base::get_image_height

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 47 · function

```
unsigned short boost::gil::detail::raw_device_base::get_image_height()
```

AST · строки 47–47

```
47 Возвращает _processor_ptr.get()->imgdata.sizes.height
```

<a id="sym-1658423"></a>

## boost::gil::detail::raw_device_base::get_top_margin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 48 · function

```
unsigned short boost::gil::detail::raw_device_base::get_top_margin()
```

AST · строки 48–48

```
48 Возвращает _processor_ptr.get()->imgdata.sizes.top_margin
```

<a id="sym-1658424"></a>

## boost::gil::detail::raw_device_base::get_left_margin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 49 · function

```
unsigned short boost::gil::detail::raw_device_base::get_left_margin()
```

AST · строки 49–49

```
49 Возвращает _processor_ptr.get()->imgdata.sizes.left_margin
```

<a id="sym-1658425"></a>

## boost::gil::detail::raw_device_base::get_iwidth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 50 · function

```
unsigned short boost::gil::detail::raw_device_base::get_iwidth()
```

AST · строки 50–50

```
50 Возвращает _processor_ptr.get()->imgdata.sizes.iwidth
```

<a id="sym-1658426"></a>

## boost::gil::detail::raw_device_base::get_iheight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 51 · function

```
unsigned short boost::gil::detail::raw_device_base::get_iheight()
```

AST · строки 51–51

```
51 Возвращает _processor_ptr.get()->imgdata.sizes.iheight
```

<a id="sym-1658427"></a>

## boost::gil::detail::raw_device_base::get_pixel_aspect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 52 · function

```
double boost::gil::detail::raw_device_base::get_pixel_aspect()
```

AST · строки 52–52

```
52 Возвращает _processor_ptr.get()->imgdata.sizes.pixel_aspect
```

<a id="sym-1658428"></a>

## boost::gil::detail::raw_device_base::get_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 53 · function

```
int boost::gil::detail::raw_device_base::get_flip()
```

AST · строки 53–53

```
53 Возвращает _processor_ptr.get()->imgdata.sizes.flip
```

<a id="sym-1658429"></a>

## boost::gil::detail::raw_device_base::get_iso_speed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 59 · function

```
float boost::gil::detail::raw_device_base::get_iso_speed()
```

AST · строки 59–59

```
59 Возвращает _processor_ptr.get()->imgdata.other.iso_speed
```

<a id="sym-1658430"></a>

## boost::gil::detail::raw_device_base::get_shutter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 60 · function

```
float boost::gil::detail::raw_device_base::get_shutter()
```

AST · строки 60–60

```
60 Возвращает _processor_ptr.get()->imgdata.other.shutter
```

<a id="sym-1658431"></a>

## boost::gil::detail::raw_device_base::get_aperture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 61 · function

```
float boost::gil::detail::raw_device_base::get_aperture()
```

AST · строки 61–61

```
61 Возвращает _processor_ptr.get()->imgdata.other.aperture
```

<a id="sym-1658432"></a>

## boost::gil::detail::raw_device_base::get_focal_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 62 · function

```
float boost::gil::detail::raw_device_base::get_focal_len()
```

AST · строки 62–62

```
62 Возвращает _processor_ptr.get()->imgdata.other.focal_len
```

<a id="sym-1658433"></a>

## boost::gil::detail::raw_device_base::get_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 63 · function

```
time_t boost::gil::detail::raw_device_base::get_timestamp()
```

AST · строки 63–63

```
63 Возвращает _processor_ptr.get()->imgdata.other.timestamp
```

<a id="sym-1658434"></a>

## boost::gil::detail::raw_device_base::get_shot_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 64 · function

```
unsigned int boost::gil::detail::raw_device_base::get_shot_order()
```

AST · строки 64–64

```
64 Возвращает _processor_ptr.get()->imgdata.other.shot_order
```

<a id="sym-1658435"></a>

## boost::gil::detail::raw_device_base::get_gpsdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 65 · function

```
unsigned * boost::gil::detail::raw_device_base::get_gpsdata()
```

AST · строки 65–65

```
65 Возвращает _processor_ptr.get()->imgdata.other.gpsdata
```

<a id="sym-1658436"></a>

## boost::gil::detail::raw_device_base::get_desc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 66 · function

```
std::string boost::gil::detail::raw_device_base::get_desc()
```

AST · строки 66–66

```
66 Возвращает std::string(_processor_ptr.get()->imgdata.other.desc)
```

<a id="sym-1658437"></a>

## boost::gil::detail::raw_device_base::get_artist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 67 · function

```
std::string boost::gil::detail::raw_device_base::get_artist()
```

AST · строки 67–67

```
67 Возвращает std::string(_processor_ptr.get()->imgdata.other.artist)
```

<a id="sym-1658438"></a>

## boost::gil::detail::raw_device_base::get_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 69 · function

```
std::string boost::gil::detail::raw_device_base::get_version()
```

AST · строки 69–69

```
69 Возвращает std::string(_processor_ptr.get()->version())
```

<a id="sym-1658439"></a>

## boost::gil::detail::raw_device_base::get_unpack_function_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 70 · function

```
std::string boost::gil::detail::raw_device_base::get_unpack_function_name()
```

AST · строки 70–70

```
70 Возвращает std::string(_processor_ptr.get()->unpack_function_name())
```

<a id="sym-1658440"></a>

## boost::gil::detail::raw_device_base::get_mem_image_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 72 · function

```
void boost::gil::detail::raw_device_base::get_mem_image_format(int * widthp,int * heightp,int * colorsp,int * bpp)
```

AST · строки 72–72

```
72 Вызывает _processor_ptr.get()->get_mem_image_format(widthp, heightp, colorsp, bpp)
```

<a id="sym-1658441"></a>

## boost::gil::detail::raw_device_base::unpack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 74 · function

```
int boost::gil::detail::raw_device_base::unpack()
```

AST · строки 74–74

```
74 Возвращает _processor_ptr.get()->unpack()
```

<a id="sym-1658442"></a>

## boost::gil::detail::raw_device_base::dcraw_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 75 · function

```
int boost::gil::detail::raw_device_base::dcraw_process()
```

AST · строки 75–75

```
75 Возвращает _processor_ptr.get()->dcraw_process()
```

<a id="sym-1658443"></a>

## boost::gil::detail::raw_device_base::dcraw_make_mem_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 76 · function

```
libraw_processed_image_t * boost::gil::detail::raw_device_base::dcraw_make_mem_image(int * error_code=nullptr)
```

AST · строки 76–76

```
76 Возвращает _processor_ptr.get()->dcraw_make_mem_image(error_code)
```

<a id="sym-1658444"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 98 · function

```
boost::gil::detail::file_stream_device::file_stream_device(std::string const & file_name,read_tag=read_tag ())
```

AST · строки 98–105

```
102 Вызывает io_error_if( _processor_ptr.get()->open_file( file_name.c_str() ) != LIBRAW_SUCCESS , "file_stream_device: failed to open file" )
```

<a id="sym-1658445"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/device.hpp, строка 110 · function

```
boost::gil::detail::file_stream_device::file_stream_device(const char * file_name,read_tag=read_tag ())
```

AST · строки 110–117

```
114 Вызывает io_error_if( _processor_ptr.get()->open_file( file_name ) != LIBRAW_SUCCESS , "file_stream_device: failed to open file" )
```

<a id="sym-1658446"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/is_allowed.hpp, строка 19 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<raw_tag> & info,std::true_type)
```

AST · строки 19–34

```
23 Операция — using pixel_t = typename get_pixel_type<View>::type;
24 Операция — using num_channel_t = typename num_channels<pixel_t>::value_type;
25 Операция — using channel_t = typename channel_traits<typename element_type<typename View::value_type>::type>::value_type;
27 Объявляет — constexpr num_channel_t dst_samples_per_pixel = num_channels<pixel_t>::value;
28 Объявляет — constexpr unsigned int dst_bits_per_pixel = detail::unsigned_integral_num_bits<channel_t>::value;
29 Объявляет — constexpr bool is_type_signed = std::is_signed<channel_t>::value;
31 Возвращает (dst_samples_per_pixel == info._samples_per_pixel && dst_bits_per_pixel == static_cast<unsigned int>(info._bits_per_pixel) && !is_type_signed)
```

<a id="sym-1658447"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/is_allowed.hpp, строка 37 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<raw_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–42

```
41 Возвращает true
```

<a id="sym-1658448"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 73 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<raw_tag> & settings)
```

AST · строки 73–79

```
76 Инициализирует — : backend_t( io_dev , settings )
79 Пустое тело функции.
```

<a id="sym-1658449"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 84 · function

```
boost::gil::reader::reader(const Device & io_dev,const cc_t & cc,const image_read_settings<raw_tag> & settings)
```

AST · строки 84–94

```
88 Инициализирует — : reader_base< raw_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings )
94 Пустое тело функции.
```

<a id="sym-1658450"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 97 · function

```
void boost::gil::reader::apply(const View & dst_view)
```

AST · строки 97–145

```
99 Если ( this->_info._valid == false )
101   Вызывает io_error( "Image header was not read." )
104 Операция — using is_read_and_convert_t = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
110 Вызывает io_error_if( !detail::is_allowed< View >( this->_info , is_read_and_convert_t() ) , "Image types aren't compatible." )
117 Объявляет — int return_code = this->_io_dev.unpack();
118 Вызывает io_error_if( return_code != LIBRAW_SUCCESS, "Unable to unpack image" )
119 Записывает в this->_info._unpack_function_name значение this->_io_dev.get_unpack_function_name()
121 Записывает в return_code значение this->_io_dev.dcraw_process()
122 Вызывает io_error_if( return_code != LIBRAW_SUCCESS, "Unable to emulate dcraw behavior to process image" )
124 Объявляет — libraw_processed_image_t* processed_image = this->_io_dev.dcraw_make_mem_image(&return_code);
125 Вызывает io_error_if( return_code != LIBRAW_SUCCESS, "Unable to dcraw_make_mem_image" )
127 Если (processed_image->colors!=1 && processed_image->colors!=3)
128   Вызывает io_error( "Image is neither gray nor RGB" )
130 Если (processed_image->bits!=8 && processed_image->bits!=16)
131   Вызывает io_error( "Image is neither 8bit nor 16bit" )
135 Если (processed_image->bits==8)
137   Если (processed_image->colors==1)
137     Вызывает BUILD_INTERLEAVED_VIEW(gray, 8)
138   Иначе
138     Вызывает BUILD_INTERLEAVED_VIEW(rgb, 8)
140 Иначе
140   Если (processed_image->bits==16)
142     Если (processed_image->colors==1)
142       Вызывает BUILD_INTERLEAVED_VIEW(gray, 16)
143     Иначе
143       Вызывает BUILD_INTERLEAVED_VIEW(rgb, 16)
```

<a id="sym-1658451"></a>

## boost::gil::detail::raw_type_format_checker::raw_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 161 · function

```
boost::gil::detail::raw_type_format_checker::raw_type_format_checker(const image_read_info<raw_tag> & info)
```

AST · строки 161–163

```
162 Инициализирует — : _info( info )
163 Пустое тело функции.
```

<a id="sym-1658452"></a>

## boost::gil::detail::raw_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 166 · function

```
bool boost::gil::detail::raw_type_format_checker::apply()
```

AST · строки 166–170

```
168 Операция — using view_t = typename Image::view_t;
169 Возвращает is_allowed<view_t>(_info, std::true_type{})
```

<a id="sym-1658453"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 195 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<raw_tag> & settings)
```

AST · строки 195–201

```
198 Инициализирует — : parent_t( io_dev , settings )
201 Пустое тело функции.
```

<a id="sym-1658454"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/read.hpp, строка 204 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 204–231

```
206 Объявляет — detail::raw_type_format_checker format_checker( this->_info );
208 Если ( !detail::construct_matched( images , format_checker ))
212   Объявляет — std::ostringstream error_message;
213   Операция — error_message << "No matching image type between those of the given any_image and that of the file.\n"
214   Операция — error_message << "Image type must be {gray||rgb}{8||16} unsigned for RAW image files."
215   Вызывает io_error( error_message.str().c_str() )
217 Иначе
219   Если ( !this->_info._valid )
220     Вызывает this->read_header()
221   Вызывает this->init_image(images, this->_settings)
223   Объявляет — detail::dynamic_io_fnobj< detail::raw_read_is_supported , parent_t > op( this );
227   Вызывает variant2::visit( op , view( images ) )
```

<a id="sym-1658455"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/reader_backend.hpp, строка 34 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<raw_tag> & settings)
```

AST · строки 34–53

```
37 Инициализирует — : _io_dev ( io_dev ) , _settings( settings ) , _info() , _scanline_length( 0 )
42 Вызывает read_header()
44 Если ( _settings._dim.x == 0 )
46   Записывает в _settings._dim.x значение _info._width
49 Если ( _settings._dim.y == 0 )
51   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658456"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/reader_backend.hpp, строка 55 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 55–98

```
57 Вызывает _io_dev.get_mem_image_format( &_info._width , &_info._height , &_info._samples_per_pixel , &_info._bits_per_pixel )
64 Записывает в _info._camera_manufacturer значение _io_dev.get_camera_manufacturer()
65 Записывает в _info._camera_model значение _io_dev.get_camera_model()
66 Записывает в _info._raw_images_count значение _io_dev.get_raw_count()
67 Записывает в _info._dng_version значение _io_dev.get_dng_version()
68 Записывает в _info._number_colors значение _io_dev.get_colors()
70 Записывает в _info._colors_description значение _io_dev.get_cdesc()
73 Записывает в _info._raw_width значение _io_dev.get_raw_width()
74 Записывает в _info._raw_height значение _io_dev.get_raw_height()
75 Записывает в _info._visible_width значение _io_dev.get_image_width()
76 Записывает в _info._visible_height значение _io_dev.get_image_height()
77 Записывает в _info._top_margin значение _io_dev.get_top_margin()
78 Записывает в _info._left_margin значение _io_dev.get_left_margin()
79 Записывает в _info._output_width значение _io_dev.get_iwidth()
80 Записывает в _info._output_height значение _io_dev.get_iheight()
81 Записывает в _info._pixel_aspect значение _io_dev.get_pixel_aspect()
82 Записывает в _info._flip значение _io_dev.get_flip()
85 Записывает в _info._iso_speed значение _io_dev.get_iso_speed()
86 Записывает в _info._shutter значение _io_dev.get_shutter()
87 Записывает в _info._aperture значение _io_dev.get_aperture()
88 Записывает в _info._focal_length значение _io_dev.get_focal_len()
89 Записывает в _info._timestamp значение _io_dev.get_timestamp()
90 Записывает в _info._shot_order значение static_cast< uint16_t >( _io_dev.get_shot_order() )
92 Записывает в _info._image_description значение _io_dev.get_desc()
93 Записывает в _info._artist значение _io_dev.get_artist()
95 Записывает в _info._libraw_version значение _io_dev.get_version()
97 Записывает в _info._valid значение true
```

<a id="sym-1658457"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/detail/reader_backend.hpp, строка 101 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 101–121

```
103 Если ( _settings._dim.x > 0 )
105   Если ( img_dim.x < _settings._dim.x )
105     Вызывает io_error( "Supplied image is too small" )
107 Иначе
109   Если ( img_dim.x < _info._width )
109     Вызывает io_error( "Supplied image is too small" )
113 Если ( _settings._dim.y > 0 )
115   Если ( img_dim.y < _settings._dim.y )
115     Вызывает io_error( "Supplied image is too small" )
117 Иначе
119   Если ( img_dim.y < _info._height )
119     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658458"></a>

## boost::gil::image_read_info::image_read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/tags.hpp, строка 126 · function

```
boost::gil::image_read_info::image_read_info()
```

AST · строки 126–128

```
127 Инициализирует — : _valid( false )
128 Пустое тело функции.
```

<a id="sym-1658459"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/tags.hpp, строка 178 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 178–180

```
179 Инициализирует — : image_read_settings_base()
180 Пустое тело функции.
```

<a id="sym-1658460"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/raw/tags.hpp, строка 185 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim)
```

AST · строки 185–191

```
188 Инициализирует — : image_read_settings_base( top_left , dim )
191 Пустое тело функции.
```

<a id="sym-1658461"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/is_allowed.hpp, строка 18 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<targa_tag> & info,std::true_type)
```

AST · строки 18–43

```
22 Объявляет — targa_depth::type src_bits_per_pixel = 0;
24 Выбор ветви — switch( info._bits_per_pixel )
26   Ветка 24
27   Ветка 32
29     Записывает в src_bits_per_pixel значение info._bits_per_pixel
30     Выходит из ближайшего цикла или switch — break;
32   Ветка default
34     Вызывает io_error( "Pixel size not supported." )
35     Выходит из ближайшего цикла или switch — break;
39 Операция — using channel_t = typename channel_traits<typename element_type<typename View::value_type>::type>::value_type;
40 Объявляет — targa_depth::type dst_bits_per_pixel = detail::unsigned_integral_num_bits< channel_t >::value * num_channels< View >::value;
42 Возвращает ( dst_bits_per_pixel == src_bits_per_pixel )
```

<a id="sym-1658462"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/is_allowed.hpp, строка 46 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<targa_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–51

```
50 Возвращает true
```

<a id="sym-1658463"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 60 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<targa_tag> & settings)
```

AST · строки 60–69

```
63 Инициализирует — : reader_base< targa_tag , ConversionPolicy >() , backend_t( io_dev , settings )
69 Пустое тело функции.
```

<a id="sym-1658464"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 71 · function

```
boost::gil::reader::reader(const Device & io_dev,const cc_t & cc,const image_read_settings<targa_tag> & settings)
```

AST · строки 71–81

```
75 Инициализирует — : reader_base< targa_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings )
81 Пустое тело функции.
```

<a id="sym-1658465"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 84 · function

```
void boost::gil::reader::apply(const View & dst_view)
```

AST · строки 84–204

```
86 Операция — using is_read_and_convert_t = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
92 Вызывает io_error_if( !detail::is_allowed< View >( this->_info, is_read_and_convert_t() ) , "Image types aren't compatible." )
96 Выбор ветви — switch( this->_info._image_type )
98   Ветка targa_image_type::_rgb
100     Если ( this->_info._color_map_type != targa_color_map_type::_rgb )
102       Вызывает io_error( "Inconsistent color map type and image type in targa file." )
105     Если ( this->_info._color_map_length != 0 )
107       Вызывает io_error( "Non-indexed targa files containing a palette are not supported." )
110     Выбор ветви — switch( this->_info._bits_per_pixel )
112       Ветка 24
114         Записывает в this->_scanline_length значение this->_info._width * ( this->_info._bits_per_pixel / 8 )
116         Если ( this->_info._screen_origin_bit )
118           Вызывает read_data< bgr8_view_t >( flipped_up_down_view( dst_view ) )
120         Иначе
122           Вызывает read_data< bgr8_view_t >( dst_view )
125         Выходит из ближайшего цикла или switch — break;
127       Ветка 32
129         Записывает в this->_scanline_length значение this->_info._width * ( this->_info._bits_per_pixel / 8 )
131         Если ( this->_info._screen_origin_bit )
133           Вызывает read_data< bgra8_view_t >( flipped_up_down_view( dst_view ) )
135         Иначе
137           Вызывает read_data< bgra8_view_t >( dst_view )
140         Выходит из ближайшего цикла или switch — break;
142       Ветка default
144         Вызывает io_error( "Unsupported bit depth in targa file." )
145         Выходит из ближайшего цикла или switch — break;
149     Выходит из ближайшего цикла или switch — break;
151   Ветка targa_image_type::_rle_rgb
153     Если ( this->_info._color_map_type != targa_color_map_type::_rgb )
155       Вызывает io_error( "Inconsistent color map type and image type in targa file." )
158     Если ( this->_info._color_map_length != 0 )
160       Вызывает io_error( "Non-indexed targa files containing a palette are not supported." )
163     Выбор ветви — switch( this->_info._bits_per_pixel )
165       Ветка 24
167         Если ( this->_info._screen_origin_bit )
169           Вызывает read_rle_data< bgr8_view_t >( flipped_up_down_view( dst_view ) )
171         Иначе
173           Вызывает read_rle_data< bgr8_view_t >( dst_view )
175         Выходит из ближайшего цикла или switch — break;
177       Ветка 32
179         Если ( this->_info._screen_origin_bit )
181           Вызывает read_rle_data< bgra8_view_t >( flipped_up_down_view( dst_view ) )
183         Иначе
185           Вызывает read_rle_data< bgra8_view_t >( dst_view )
187         Выходит из ближайшего цикла или switch — break;
189       Ветка default
191         Вызывает io_error( "Unsupported bit depth in targa file." )
192         Выходит из ближайшего цикла или switch — break;
196     Выходит из ближайшего цикла или switch — break;
198   Ветка default
200     Вызывает io_error( "Unsupported image type in targa file." )
201     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1658466"></a>

## boost::gil::reader::read_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 211 · function

```
void boost::gil::reader::read_data(const View_Dst & view)
```

AST · строки 211–236

```
213 Объявляет — byte_vector_t row( this->_info._width * (this->_info._bits_per_pixel / 8) );
216 Вызывает this->_io_dev.seek( static_cast< long >( this->_info._offset ))
218 Объявляет — View_Src v = interleaved_view( this->_info._width, 1, reinterpret_cast<typename View_Src::value_type*>( &row.front() ), this->_info._width * num_channels< View_Src >::value );
224 Объявляет — typename View_Src::x_iterator beg = v.row_begin( 0 ) + this->_settings._top_left.x;
225 Объявляет — typename View_Src::x_iterator end = beg + this->_settings._dim.x;
228 Цикл — for( std::ptrdiff_t y = this->_settings._dim.y - 1; y > -1; --y )
233   Вызывает this->_io_dev.read( &row.front(), row.size() )
234   Вызывает this->_cc_policy.read( beg, end, view.row_begin(y) )
```

<a id="sym-1658467"></a>

## boost::gil::reader::read_rle_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 241 · function

```
void boost::gil::reader::read_rle_data(const View_Dst & view)
```

AST · строки 241–290

```
243 Объявляет — targa_depth::type bytes_per_pixel = this->_info._bits_per_pixel / 8;
244 Объявляет — size_t image_size = this->_info._width * this->_info._height * bytes_per_pixel;
245 Объявляет — byte_vector_t image_data( image_size );
247 Вызывает this->_io_dev.seek( static_cast< long >( this->_info._offset ))
249 Цикл — for( size_t pixel = 0; pixel < image_size; )
251   Объявляет — targa_offset::type current_byte = this->_io_dev.read_uint8();
253   Если ( current_byte & 0x80 )
255     Объявляет — uint8_t chunk_length = current_byte - 127;
256     Объявляет — uint8_t pixel_data[4];
257     Цикл — for( size_t channel = 0; channel < bytes_per_pixel; ++channel )
259       Записывает в pixel_data[channel] значение this->_io_dev.read_uint8()
263     Цикл — for( uint8_t i = 0; i < chunk_length; ++i, pixel += bytes_per_pixel )
265       Вызывает memcpy( &image_data[pixel], pixel_data, bytes_per_pixel )
268   Иначе
270     Объявляет — uint8_t chunk_length = current_byte + 1;
273     Объявляет — size_t pixels_written = chunk_length * bytes_per_pixel;
274     Вызывает this->_io_dev.read( &image_data[pixel], pixels_written )
275     Обновляет pixel операцией += с pixels_written
279 Объявляет — View_Src v = flipped_up_down_view( interleaved_view( this->_info._width, this->_info._height, reinterpret_cast<typename View_Src::value_type*>( &image_data.front() ), this->_info._width * num_channels< View_Src >::value ) );
284 Цикл — for( std::ptrdiff_t y = 0; y != this->_settings._dim.y; ++y )
286   Объявляет — typename View_Src::x_iterator beg = v.row_begin( y ) + this->_settings._top_left.x;
287   Объявляет — typename View_Src::x_iterator end = beg + this->_settings._dim.x;
288   Вызывает this->_cc_policy.read( beg, end, view.row_begin(y) )
```

<a id="sym-1658468"></a>

## boost::gil::detail::targa_type_format_checker::targa_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 299 · function

```
boost::gil::detail::targa_type_format_checker::targa_type_format_checker(const targa_depth::type & bpp)
```

AST · строки 299–301

```
300 Инициализирует — : _bpp( bpp )
301 Пустое тело функции.
```

<a id="sym-1658469"></a>

## boost::gil::detail::targa_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 304 · function

```
bool boost::gil::detail::targa_type_format_checker::apply()
```

AST · строки 304–318

```
306 Если ( _bpp < 32 )
308   Возвращает pixels_are_compatible< typename Image::value_type, rgb8_pixel_t >::value ? true : false
312 Иначе
314   Возвращает pixels_are_compatible< typename Image::value_type, rgba8_pixel_t >::value ? true : false
```

<a id="sym-1658470"></a>

## boost::gil::detail::targa_type_format_checker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 323 · function

```
targa_type_format_checker & boost::gil::detail::targa_type_format_checker::operator =(const targa_type_format_checker &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 323–323

```
323 Возвращает *this
```

<a id="sym-1658471"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 357 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<targa_tag> & settings)
```

AST · строки 357–363

```
360 Инициализирует — : parent_t( io_dev , settings )
363 Пустое тело функции.
```

<a id="sym-1658472"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/read.hpp, строка 366 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 366–390

```
368 Объявляет — detail::targa_type_format_checker format_checker( this->_info._bits_per_pixel );
370 Если ( !detail::construct_matched( images , format_checker ))
374   Вызывает io_error( "No matching image type between those of the given any_image and that of the file" )
376 Иначе
378   Вызывает this->init_image( images , this->_settings )
382   Объявляет — detail::dynamic_io_fnobj< detail::targa_read_is_supported , parent_t > op( this );
386   Вызывает variant2::visit( op ,view( images ) )
```

<a id="sym-1658473"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/reader_backend.hpp, строка 34 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<targa_tag> & settings)
```

AST · строки 34–53

```
37 Инициализирует — : _io_dev ( io_dev ) , _scanline_length(0) , _settings( settings ) , _info()
42 Вызывает read_header()
44 Если ( _settings._dim.x == 0 )
46   Записывает в _settings._dim.x значение _info._width
49 Если ( _settings._dim.y == 0 )
51   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658474"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/reader_backend.hpp, строка 55 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 55–122

```
57 Записывает в _info._header_size значение targa_header_size::_size
59 Записывает в _info._offset значение _io_dev.read_uint8() + _info._header_size
61 Записывает в _info._color_map_type значение _io_dev.read_uint8()
62 Записывает в _info._image_type значение _io_dev.read_uint8()
64 Записывает в _info._color_map_start значение _io_dev.read_uint16()
65 Записывает в _info._color_map_length значение _io_dev.read_uint16()
66 Записывает в _info._color_map_depth значение _io_dev.read_uint8()
68 Записывает в _info._x_origin значение _io_dev.read_uint16()
69 Записывает в _info._y_origin значение _io_dev.read_uint16()
71 Записывает в _info._width значение _io_dev.read_uint16()
72 Записывает в _info._height значение _io_dev.read_uint16()
74 Если ( _info._width < 1 || _info._height < 1 )
76   Вызывает io_error( "Invalid dimension for targa file" )
79 Записывает в _info._bits_per_pixel значение _io_dev.read_uint8()
80 Если ( _info._bits_per_pixel != 24 && _info._bits_per_pixel != 32 )
82   Вызывает io_error( "Unsupported bit depth for targa file" )
85 Записывает в _info._descriptor значение _io_dev.read_uint8()
91 Если (_info._image_type == 1 && _info._descriptor != 0)
93   Вызывает io_error("Unsupported descriptor for targa file")
95 Иначе
95   Если (_info._bits_per_pixel == 24)
98     Если ((_info._descriptor & 0x0FU) != 0)
100       Вызывает io_error("Unsupported descriptor for targa file")
103   Иначе
103     Если (_info._bits_per_pixel == 32)
106       Если (_info._descriptor != 8 && _info._descriptor != 40)
108         Вызывает io_error("Unsupported descriptor for targa file")
111     Иначе
113       Вызывает io_error("Unsupported descriptor for targa file")
116 Если (_info._descriptor & 32)
118   Записывает в _info._screen_origin_bit значение true
121 Записывает в _info._valid значение true
```

<a id="sym-1658475"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/reader_backend.hpp, строка 125 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 125–145

```
127 Если ( _settings._dim.x > 0 )
129   Если ( img_dim.x < _settings._dim.x )
129     Вызывает io_error( "Supplied image is too small" )
131 Иначе
133   Если ( img_dim.x < _info._width )
133     Вызывает io_error( "Supplied image is too small" )
137 Если ( _settings._dim.y > 0 )
139   Если ( img_dim.y < _settings._dim.y )
139     Вызывает io_error( "Supplied image is too small" )
141 Иначе
143   Если ( img_dim.y < _info._height )
143     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658476"></a>

## boost::gil::scanline_reader::scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 48 · function

```
boost::gil::scanline_reader::scanline_reader(Device & device,const image_read_settings<targa_tag> & settings)
```

AST · строки 48–56

```
51 Инициализирует — : backend_t( device , settings )
55 Вызывает initialize()
```

<a id="sym-1658477"></a>

## boost::gil::scanline_reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 59 · function

```
void boost::gil::scanline_reader::read(byte_t * dst,int pos)
```

AST · строки 59–69

```
62 Объявляет — long offset = this->_info._offset + ( this->_info._height - 1 - pos ) * static_cast< long >( this->_scanline_length );
65 Вызывает this->_io_dev.seek( offset )
68 Вызывает read_row( dst )
```

<a id="sym-1658478"></a>

## boost::gil::scanline_reader::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 72 · function

```
void boost::gil::scanline_reader::skip(byte_t *,int)
```

AST · строки 72–77

```
74 Вызывает this->_io_dev.seek( static_cast<long>( this->_scanline_length ) , SEEK_CUR )
```

<a id="sym-1658479"></a>

## boost::gil::scanline_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 79 · function

```
iterator_t boost::gil::scanline_reader::begin()
```

Возвращает результат iterator_t с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает iterator_t( *this )
```

<a id="sym-1658480"></a>

## boost::gil::scanline_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 80 · function

```
iterator_t boost::gil::scanline_reader::end()
```

Возвращает результат iterator_t с аргументами  *this, this->_info._height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает iterator_t( *this, this->_info._height )
```

<a id="sym-1658481"></a>

## boost::gil::scanline_reader::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 84 · function

```
void boost::gil::scanline_reader::initialize()
```

AST · строки 84–142

```
86 Если ( this->_info._color_map_type != targa_color_map_type::_rgb )
88   Вызывает io_error( "scanline reader cannot read indexed targa files." )
91 Если ( this->_info._image_type != targa_image_type::_rgb )
93   Вызывает io_error( "scanline reader cannot read this targa image type." )
96 Выбор ветви — switch( this->_info._image_type )
98   Ветка targa_image_type::_rgb
100     Если ( this->_info._color_map_type != targa_color_map_type::_rgb )
102       Вызывает io_error( "Inconsistent color map type and image type in targa file." )
105     Если ( this->_info._color_map_length != 0 )
107       Вызывает io_error( "Non-indexed targa files containing a palette are not supported." )
110     Если ( this->_info._screen_origin_bit )
112       Вызывает io_error( "scanline reader cannot read targa files which have screen origin bit set." )
115     Выбор ветви — switch( this->_info._bits_per_pixel )
117       Ветка 24
118       Ветка 32
120         Записывает в this->_scanline_length значение this->_info._width * ( this->_info._bits_per_pixel / 8 )
123         Вызывает this->_io_dev.seek( static_cast< long >( this->_info._offset ))
125         Выходит из ближайшего цикла или switch — break;
127       Ветка default
129         Вызывает io_error( "Unsupported bit depth in targa file." )
130         Выходит из ближайшего цикла или switch — break;
134     Выходит из ближайшего цикла или switch — break;
136   Ветка default
138     Вызывает io_error( "Unsupported image type in targa file." )
139     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1658482"></a>

## boost::gil::scanline_reader::read_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/scanline_read.hpp, строка 144 · function

```
void boost::gil::scanline_reader::read_row(byte_t * dst)
```

Передаёт управление this->_io_dev.read с аргументами  dst, this->_scanline_length . Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает this->_io_dev.read( dst, this->_scanline_length )
```

<a id="sym-1658483"></a>

## boost::gil::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/write.hpp, строка 61 · function

```
boost::gil::writer::writer(const Device & io_dev,const image_write_info<targa_tag> & info)
```

AST · строки 61–67

```
64 Инициализирует — : backend_t( io_dev , info )
67 Пустое тело функции.
```

<a id="sym-1658484"></a>

## boost::gil::writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/write.hpp, строка 70 · function

```
void boost::gil::writer::apply(const View & view)
```

Передаёт управление write с аргументами  view . Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает write( view )
```

<a id="sym-1658485"></a>

## boost::gil::writer::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/write.hpp, строка 78 · function

```
void boost::gil::writer::write(const View & view)
```

AST · строки 78–107

```
80 Объявляет — uint8_t bit_depth = static_cast<uint8_t>( num_channels<View>::value * 8 );
83 Вызывает this->_io_dev.write_uint8( 0 )
84 Вызывает this->_io_dev.write_uint8( targa_color_map_type::_rgb )
85 Вызывает this->_io_dev.write_uint8( targa_image_type::_rgb )
86 Вызывает this->_io_dev.write_uint16( 0 )
87 Вызывает this->_io_dev.write_uint16( 0 )
88 Вызывает this->_io_dev.write_uint8( 0 )
89 Вызывает this->_io_dev.write_uint16( 0 )
90 Вызывает this->_io_dev.write_uint16( 0 )
91 Вызывает this->_io_dev.write_uint16( static_cast<uint16_t>( view.width() ) )
92 Вызывает this->_io_dev.write_uint16( static_cast<uint16_t>( view.height() ) )
93 Вызывает this->_io_dev.write_uint8( bit_depth )
95 Если ( 32 == bit_depth )
97   Вызывает this->_io_dev.write_uint8( 8 )
99 Иначе
101   Вызывает this->_io_dev.write_uint8( 0 )
104 Вызывает write_image< View , typename detail::get_targa_view_type< num_channels< View >::value >::type >( view )
```

<a id="sym-1658486"></a>

## boost::gil::writer::write_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/write.hpp, строка 113 · function

```
void boost::gil::writer::write_image(const View & view)
```

AST · строки 113–140

```
115 Объявляет — size_t row_size = view.width() * num_channels<View>::value;
116 Объявляет — byte_vector_t buffer( row_size );
117 Вызывает std::fill( buffer.begin(), buffer.end(), 0 )
120 Объявляет — TGA_View row = interleaved_view( view.width() , 1 , reinterpret_cast<typename TGA_View::value_type*>( &buffer.front() ) , row_size );
126 Цикл — for( typename View::y_coord_t y = view.height() - 1; y > -1; --y )
128   Вызывает copy_pixels( subimage_view( view , 0 , static_cast<int>( y ) , static_cast<int>( view.width() ) , 1 ) , row )
137   Вызывает this->_io_dev.write( &buffer.front(), row_size )
```

<a id="sym-1658487"></a>

## boost::gil::dynamic_image_writer::dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/write.hpp, строка 158 · function

```
boost::gil::dynamic_image_writer::dynamic_image_writer(const Device & io_dev,const image_write_info<targa_tag> & info)
```

AST · строки 158–164

```
161 Инициализирует — : parent_t( io_dev , info )
164 Пустое тело функции.
```

<a id="sym-1658488"></a>

## boost::gil::dynamic_image_writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/write.hpp, строка 167 · function

```
void boost::gil::dynamic_image_writer::apply(const any_image_view<Views...> & views)
```

AST · строки 167–174

```
169 Объявляет — detail::dynamic_io_fnobj< detail::targa_write_is_supported , parent_t > op( this );
173 Вызывает variant2::visit( op, views )
```

<a id="sym-1658489"></a>

## boost::gil::writer_backend::writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/detail/writer_backend.hpp, строка 34 · function

```
boost::gil::writer_backend::writer_backend(const Device & io_dev,const image_write_info<targa_tag> & info)
```

AST · строки 34–39

```
37 Инициализирует — : _io_dev( io_dev ) , _info( info )
39 Пустое тело функции.
```

<a id="sym-1658490"></a>

## boost::gil::targa_read_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 19 · function

```
point_t boost::gil::targa_read_dimensions(String const & filename)
```

AST · строки 19–24

```
21 Операция — using backend_t = typename get_reader_backend<String, targa_tag>::type;
22 Объявляет — backend_t backend = read_image_info(filename, targa_tag());
23 Возвращает { backend._info._width, backend._info._height }
```

<a id="sym-1658491"></a>

## boost::gil::targa_read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 35 · function

```
void boost::gil::targa_read_view(const String & filename,const View & view)
```

AST · строки 35–43

```
39 Вызывает read_view( filename , view , targa_tag() )
```

<a id="sym-1658492"></a>

## boost::gil::targa_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 54 · function

```
void boost::gil::targa_read_image(const String & filename,Image & img)
```

AST · строки 54–62

```
58 Вызывает read_image( filename , img , targa_tag() )
```

<a id="sym-1658493"></a>

## boost::gil::targa_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 72 · function

```
void boost::gil::targa_read_and_convert_view(const String & filename,const View & view,CC cc)
```

AST · строки 72–82

```
77 Вызывает read_and_convert_view( filename , view , cc , targa_tag() )
```

<a id="sym-1658494"></a>

## boost::gil::targa_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 91 · function

```
void boost::gil::targa_read_and_convert_view(const String & filename,const View & view)
```

AST · строки 91–99

```
95 Вызывает read_and_convert_view( filename , view , targa_tag() )
```

<a id="sym-1658495"></a>

## boost::gil::targa_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 109 · function

```
void boost::gil::targa_read_and_convert_image(const String & filename,Image & img,CC cc)
```

AST · строки 109–119

```
114 Вызывает read_and_convert_image( filename , img , cc , targa_tag() )
```

<a id="sym-1658496"></a>

## boost::gil::targa_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 128 · function

```
void boost::gil::targa_read_and_convert_image(const String filename,Image & img)
```

AST · строки 128–136

```
132 Вызывает read_and_convert_image( filename , img , targa_tag() )
```

<a id="sym-1658497"></a>

## boost::gil::targa_write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/old.hpp, строка 147 · function

```
void boost::gil::targa_write_view(const String & filename,const View & view)
```

AST · строки 147–155

```
151 Вызывает write_view( filename , view , targa_tag() )
```

<a id="sym-1658498"></a>

## boost::gil::image_read_info::image_read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/tags.hpp, строка 80 · function

```
boost::gil::image_read_info::image_read_info()
```

AST · строки 80–83

```
81 Инициализирует — : _screen_origin_bit(false) , _valid( false )
83 Пустое тело функции.
```

<a id="sym-1658499"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/tags.hpp, строка 139 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 139–141

```
140 Инициализирует — : image_read_settings_base()
141 Пустое тело функции.
```

<a id="sym-1658500"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/targa/tags.hpp, строка 146 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim)
```

AST · строки 146–152

```
149 Инициализирует — : image_read_settings_base( top_left , dim )
152 Пустое тело функции.
```

<a id="sym-1658501"></a>

## boost::gil::detail::get_property_f::call_me

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 42 · prototype

```
bool boost::gil::detail::get_property_f::call_me(typename Property::type & value,std::shared_ptr<TIFF> & file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1658502"></a>

## boost::gil::detail::set_property_f::call_me

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 48 · prototype

```
bool boost::gil::detail::set_property_f::call_me(const typename Property::type & value,std::shared_ptr<TIFF> & file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1658503"></a>

## boost::gil::detail::get_property_f::call_me

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 55 · function

```
bool boost::gil::detail::get_property_f::call_me(typename Property::type & value,std::shared_ptr<TIFF> & file) const
```

AST · строки 55–61

```
58 Возвращает (1 == TIFFGetFieldDefaulted( file.get() , Property:: tag , & value))
```

<a id="sym-1658504"></a>

## boost::gil::detail::get_property_f::call_me

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 69 · function

```
bool boost::gil::detail::get_property_f::call_me(typename Property::type & vs,std::shared_ptr<TIFF> & file) const
```

AST · строки 69–79

```
71 Объявляет — mp11::mp_at<typename Property::arg_types, std::integral_constant<int, 0>> length;
72 Объявляет — mp11::mp_at<typename Property::arg_types, std::integral_constant<int, 1>> pointer;
73 Если (1 == TIFFGetFieldDefaulted(file.get(), Property:: tag, & length, & pointer))
75   Вызывает std:: copy_n(static_cast<typename Property::type::const_pointer>(pointer), length, std:: back_inserter(vs))
76   Возвращает true
77 Иначе
78   Возвращает false
```

<a id="sym-1658505"></a>

## boost::gil::detail::set_property_f::call_me

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 87 · function

```
bool boost::gil::detail::set_property_f::call_me(typename Property::type const & value,std::shared_ptr<TIFF> & file) const
```

AST · строки 87–92

```
89 Возвращает (1 == TIFFSetField( file.get() , Property:: tag , value))
```

<a id="sym-1658506"></a>

## boost::gil::detail::set_property_f::call_me

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 105 · function

```
bool boost::gil::detail::set_property_f::call_me(typename Property::type const & values,std::shared_ptr<TIFF> & file) const
```

AST · строки 105–113

```
107 Операция — using length_t = mp11::mp_at_c<typename Property::arg_types, 0>;
108 Объявляет — auto const length = static_cast<length_t>(values.size());
110 Операция — using pointer_t = mp11::mp_at_c<typename Property::arg_types, 1>;
111 Объявляет — auto const pointer = static_cast<pointer_t>(&(values.front()));
112 Возвращает (1 == TIFFSetField( file.get(), Property:: tag, length, pointer))
```

<a id="sym-1658507"></a>

## boost::gil::detail::tiff_device_base::tiff_device_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 122 · function

```
boost::gil::detail::tiff_device_base::tiff_device_base()
```

AST · строки 122–123

```
123 Пустое тело функции.
```

<a id="sym-1658508"></a>

## boost::gil::detail::tiff_device_base::tiff_device_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 125 · function

```
boost::gil::detail::tiff_device_base::tiff_device_base(TIFF * tiff_file)
```

AST · строки 125–128

```
126 Инициализирует — : _tiff_file( tiff_file , TIFFClose )
128 Пустое тело функции.
```

<a id="sym-1658509"></a>

## boost::gil::detail::tiff_device_base::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 131 · function

```
bool boost::gil::detail::tiff_device_base::get_property(typename Property::type & value)
```

AST · строки 131–134

```
133 Возвращает get_property_f<mp11::mp_size<typename Property::arg_types>::value>().template call_me<Property>(value, _tiff_file)
```

<a id="sym-1658510"></a>

## boost::gil::detail::tiff_device_base::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 138 · function

```
bool boost::gil::detail::tiff_device_base::set_property(const typename Property::type & value)
```

AST · строки 138–142

```
141 Возвращает set_property_f<mp11::mp_size<typename Property::arg_types>::value>().template call_me<Property>(value, _tiff_file)
```

<a id="sym-1658511"></a>

## boost::gil::detail::tiff_device_base::are_bytes_swapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 148 · function

```
bool boost::gil::detail::tiff_device_base::are_bytes_swapped()
```

AST · строки 148–151

```
150 Возвращает ( TIFFIsByteSwapped( _tiff_file.get() )) ? true : false
```

<a id="sym-1658512"></a>

## boost::gil::detail::tiff_device_base::is_tiled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 153 · function

```
bool boost::gil::detail::tiff_device_base::is_tiled() const
```

AST · строки 153–156

```
155 Возвращает ( TIFFIsTiled( _tiff_file.get() )) ? true : false
```

<a id="sym-1658513"></a>

## boost::gil::detail::tiff_device_base::get_default_strip_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 158 · function

```
unsigned int boost::gil::detail::tiff_device_base::get_default_strip_size()
```

AST · строки 158–162

```
160 Возвращает TIFFDefaultStripSize( _tiff_file.get() , 0 )
```

<a id="sym-1658514"></a>

## boost::gil::detail::tiff_device_base::get_scanline_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 164 · function

```
std::size_t boost::gil::detail::tiff_device_base::get_scanline_size()
```

AST · строки 164–167

```
166 Возвращает TIFFScanlineSize( _tiff_file.get() )
```

<a id="sym-1658515"></a>

## boost::gil::detail::tiff_device_base::get_tile_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 169 · function

```
std::size_t boost::gil::detail::tiff_device_base::get_tile_size()
```

AST · строки 169–172

```
171 Возвращает TIFFTileSize( _tiff_file.get() )
```

<a id="sym-1658516"></a>

## boost::gil::detail::tiff_device_base::get_field_defaulted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 175 · function

```
int boost::gil::detail::tiff_device_base::get_field_defaulted(uint16_t * & red,uint16_t * & green,uint16_t * & blue)
```

AST · строки 175–186

```
180 Возвращает TIFFGetFieldDefaulted( _tiff_file.get() , TIFFTAG_COLORMAP , &red , &green , &blue )
```

<a id="sym-1658517"></a>

## boost::gil::detail::tiff_device_base::read_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 189 · function

```
void boost::gil::detail::tiff_device_base::read_scanline(Buffer & buffer,std::ptrdiff_t row,tsample_t plane)
```

AST · строки 189–200

```
194 Вызывает io_error_if( TIFFReadScanline( _tiff_file.get() , reinterpret_cast< tdata_t >( &buffer.front() ) , static_cast<std::uint32_t>( row ) , plane ) == -1 , "Read error." )
```

<a id="sym-1658518"></a>

## boost::gil::detail::tiff_device_base::read_scanline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 202 · function

```
void boost::gil::detail::tiff_device_base::read_scanline(byte_t * buffer,std::ptrdiff_t row,tsample_t plane)
```

AST · строки 202–213

```
207 Вызывает io_error_if( TIFFReadScanline( _tiff_file.get() , reinterpret_cast< tdata_t >( buffer ) , static_cast<std::uint32_t>( row ) , plane ) == -1 , "Read error." )
```

<a id="sym-1658519"></a>

## boost::gil::detail::tiff_device_base::read_tile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 216 · function

```
void boost::gil::detail::tiff_device_base::read_tile(Buffer & buffer,std::ptrdiff_t x,std::ptrdiff_t y,std::ptrdiff_t z,tsample_t plane)
```

AST · строки 216–235

```
223 Если ( TIFFReadTile( _tiff_file.get() , reinterpret_cast< tdata_t >( &buffer.front() ) , static_cast< std::uint32_t >( x ) , static_cast< std::uint32_t >( y ) , static_cast< std::uint32_t >( z ) , plane ) == -1 )
231   Объявляет — std::ostringstream oss;
232   Операция — oss << "Read tile error (" << x << "," << y << "," << z << "," << plane << ")."
233   Вызывает io_error(oss.str().c_str())
```

<a id="sym-1658520"></a>

## boost::gil::detail::tiff_device_base::write_scaline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 238 · function

```
void boost::gil::detail::tiff_device_base::write_scaline(Buffer & buffer,std::uint32_t row,tsample_t plane)
```

AST · строки 238–250

```
243 Вызывает io_error_if( TIFFWriteScanline( _tiff_file.get() , &buffer.front() , row , plane ) == -1 , "Write error" )
```

<a id="sym-1658521"></a>

## boost::gil::detail::tiff_device_base::write_scaline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 252 · function

```
void boost::gil::detail::tiff_device_base::write_scaline(byte_t * buffer,std::uint32_t row,tsample_t plane)
```

AST · строки 252–264

```
257 Вызывает io_error_if( TIFFWriteScanline( _tiff_file.get() , buffer , row , plane ) == -1 , "Write error" )
```

<a id="sym-1658522"></a>

## boost::gil::detail::tiff_device_base::write_tile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 267 · function

```
void boost::gil::detail::tiff_device_base::write_tile(Buffer & buffer,std::uint32_t x,std::uint32_t y,std::uint32_t z,tsample_t plane)
```

AST · строки 267–286

```
274 Если ( TIFFWriteTile( _tiff_file.get() , &buffer.front() , x , y , z , plane ) == -1 )
282   Объявляет — std::ostringstream oss;
283   Операция — oss << "Write tile error (" << x << "," << y << "," << z << "," << plane << ")."
284   Вызывает io_error(oss.str().c_str())
```

<a id="sym-1658523"></a>

## boost::gil::detail::tiff_device_base::set_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 288 · function

```
void boost::gil::detail::tiff_device_base::set_directory(tdir_t directory)
```

AST · строки 288–295

```
290 Вызывает io_error_if( TIFFSetDirectory( _tiff_file.get() , directory ) != 1 , "Failing to set directory" )
```

<a id="sym-1658524"></a>

## boost::gil::detail::tiff_device_base::check_tile_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 298 · function

```
bool boost::gil::detail::tiff_device_base::check_tile_size(tiff_tile_width::type & width,tiff_tile_length::type & height)
```

AST · строки 298–323

```
303 Объявляет — bool result = true;
304 Объявляет — std::uint32_t tw = static_cast< std::uint32_t >( width );
305 Объявляет — std::uint32_t th = static_cast< std::uint32_t >( height );
307 Вызывает TIFFDefaultTileSize( _tiff_file.get() , &tw , &th )
312 Если (width==0 || width%16!=0)
314   Записывает в width значение tw
315   Записывает в result значение false
317 Если (height==0 || height%16!=0)
319   Записывает в height значение th
320   Записывает в result значение false
322 Возвращает result
```

<a id="sym-1658525"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 344 · function

```
boost::gil::detail::file_stream_device::file_stream_device(std::string const & file_name,read_tag)
```

AST · строки 344–352

```
346 Объявляет — TIFF* tiff;
348 Вызывает io_error_if( ( tiff = TIFFOpen( file_name.c_str(), "r" )) == nullptr , "file_stream_device: failed to open file" )
351 Записывает в _tiff_file значение tiff_file_t( tiff, TIFFClose )
```

<a id="sym-1658526"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 354 · function

```
boost::gil::detail::file_stream_device::file_stream_device(std::string const & file_name,write_tag)
```

AST · строки 354–362

```
356 Объявляет — TIFF* tiff;
358 Вызывает io_error_if( ( tiff = TIFFOpen( file_name.c_str(), "w" )) == nullptr , "file_stream_device: failed to open file" )
361 Записывает в _tiff_file значение tiff_file_t( tiff, TIFFClose )
```

<a id="sym-1658527"></a>

## boost::gil::detail::file_stream_device::file_stream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 364 · function

```
boost::gil::detail::file_stream_device::file_stream_device(TIFF * tiff_file)
```

AST · строки 364–366

```
365 Инициализирует — : tiff_device_base( tiff_file )
366 Пустое тело функции.
```

<a id="sym-1658528"></a>

## boost::gil::detail::ostream_device::ostream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 377 · function

```
boost::gil::detail::ostream_device::ostream_device(std::ostream & out)
```

AST · строки 377–390

```
378 Инициализирует — : _out( out )
380 Объявляет — TIFF* tiff;
382 Вызывает io_error_if( ( tiff = TIFFStreamOpen( "" , &_out ) ) == nullptr , "ostream_device: failed to stream" )
389 Записывает в _tiff_file значение tiff_file_t( tiff, TIFFClose )
```

<a id="sym-1658529"></a>

## boost::gil::detail::ostream_device::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 393 · function

```
ostream_device & boost::gil::detail::ostream_device::operator =(const ostream_device &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 393–393

```
393 Возвращает *this
```

<a id="sym-1658530"></a>

## boost::gil::detail::istream_device::istream_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 408 · function

```
boost::gil::detail::istream_device::istream_device(std::istream & in)
```

AST · строки 408–421

```
409 Инициализирует — : _in( in )
411 Объявляет — TIFF* tiff;
413 Вызывает io_error_if( ( tiff = TIFFStreamOpen( "" , &_in ) ) == nullptr , "istream_device: failed to stream" )
420 Записывает в _tiff_file значение tiff_file_t( tiff, TIFFClose )
```

<a id="sym-1658531"></a>

## boost::gil::detail::istream_device::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/device.hpp, строка 424 · function

```
istream_device & boost::gil::detail::istream_device::operator =(const istream_device &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 424–424

```
424 Возвращает *this
```

<a id="sym-1658532"></a>

## boost::gil::detail::compare_channel_sizes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 139 · function

```
bool boost::gil::detail::compare_channel_sizes(const channel_sizes_t & channel_sizes,std::false_type,std::true_type)
```

AST · строки 139–150

```
144 Операция — using pixel_t = typename View::value_type;
145 Операция — using channel_t = typename channel_traits<typename element_type<pixel_t>::type>::value_type;
147 Объявляет — unsigned int s = detail::unsigned_integral_num_bits< channel_t >::value;
149 Возвращает ( s == channel_sizes[0] )
```

<a id="sym-1658533"></a>

## boost::gil::detail::compare_channel_sizes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 154 · function

```
bool boost::gil::detail::compare_channel_sizes(const channel_sizes_t & channel_sizes,std::true_type,std::true_type)
```

AST · строки 154–164

```
159 Операция — using ref_t = typename View::reference;
160 Операция — using channel_t = typename channel_traits<typename element_type<ref_t>::type>::value_type;
162 Объявляет — unsigned int s = detail::unsigned_integral_num_bits< channel_t >::value;
163 Возвращает ( s == channel_sizes[0] )
```

<a id="sym-1658534"></a>

## boost::gil::detail::compare_channel_sizes_fn::compare_channel_sizes_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 168 · function

```
boost::gil::detail::compare_channel_sizes_fn::compare_channel_sizes_fn(uint16_t * a)
```

AST · строки 168–171

```
169 Инициализирует — : _a( a ) , _b( true )
171 Пустое тело функции.
```

<a id="sym-1658535"></a>

## boost::gil::detail::compare_channel_sizes_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 174 · function

```
void boost::gil::detail::compare_channel_sizes_fn::operator ()(ChannelSize x)
```

AST · строки 174–180

```
176 Если ( x != *_a++ )
178   Записывает в _b значение false
```

<a id="sym-1658536"></a>

## boost::gil::detail::compare_channel_sizes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 196 · function

```
bool boost::gil::detail::compare_channel_sizes(channel_sizes_t & channel_sizes,std::true_type,std::false_type)
```

AST · строки 196–210

```
203 Операция — using ref_t = typename View::reference;
204 Операция — using cs_t = typename channel_sizes_type<ref_t>::type;
206 Объявляет — compare_channel_sizes_fn fn( &channel_sizes.front() );
207 Вызывает mp11::mp_for_each<cs_t>(fn)
209 Возвращает fn._b
```

<a id="sym-1658537"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 213 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<tiff_tag> & info,std::true_type)
```

AST с фрагментами · строки 213–239

```
217 Объявляет — channel_sizes_t channel_sizes( info._samples_per_pixel , info._bits_per_sample );
221 Операция — using pixel_t = typename get_pixel_type<View>::type;
222 Операция — using channel_t = typename channel_traits<typename element_type<pixel_t>::type>::value_type;
224 Операция — using num_channel_t = typename num_channels<pixel_t>::value_type;
226 Объявляет — const num_channel_t dst_samples_per_pixel = num_channels< pixel_t >::value;
229 Объявляет — const num_channel_t dst_sample_format = Format_Type<View, channel_t>::value;
232 Возвращает ( dst_samples_per_pixel == info._samples_per_pixel && compare_channel_sizes< View >( channel_sizes , typename is_bit_aligned< pixel_t >::type() , typename is_homogeneous< pixel_t >::type() ) && dst_sample_format == info._sample_format )
```

<a id="sym-1658538"></a>

## boost::gil::detail::is_allowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/is_allowed.hpp, строка 242 · function

```
bool boost::gil::detail::is_allowed(const image_read_info<tiff_tag> &,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 242–247

```
246 Возвращает true
```

<a id="sym-1658539"></a>

## boost::gil::tiff_no_log::tiff_no_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/log.hpp, строка 23 · function

```
boost::gil::tiff_no_log::tiff_no_log()
```

AST · строки 23–27

```
25 Вызывает TIFFSetErrorHandler ( nullptr )
26 Вызывает TIFFSetWarningHandler( nullptr )
```

<a id="sym-1658540"></a>

## boost::gil::console_log::console_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/log.hpp, строка 34 · function

```
boost::gil::console_log::console_log()
```

AST · строки 34–38

```
36 Вызывает TIFFSetErrorHandler ( console_log::error )
37 Вызывает TIFFSetWarningHandler( console_log::warning )
```

<a id="sym-1658541"></a>

## boost::gil::console_log::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/log.hpp, строка 42 · function

```
void boost::gil::console_log::error(const char *,const char * fmt,va_list ap)
```

AST · строки 42–50

```
47 Объявляет — char buf[1000];
48 Вызывает sprintf(buf, fmt, ap)
49 Операция — std::cout << "error: " << buf << std::endl
```

<a id="sym-1658542"></a>

## boost::gil::console_log::warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/log.hpp, строка 52 · function

```
void boost::gil::console_log::warning(char const *,char const * fmt,va_list ap)
```

AST · строки 52–60

```
57 Объявляет — char buf[1000];
58 Вызывает sprintf(buf, fmt, ap)
59 Операция — std::cout << "warning: " << fmt << std::endl
```

<a id="sym-1658543"></a>

## boost::gil::plane_recursion::read_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 57 · function

```
void boost::gil::plane_recursion::read_plane(const View & dst_view,reader<Device,tiff_tag,ConversionPolicy> * p)
```

AST · строки 57–69

```
63 Операция — using plane_t = typename kth_channel_view_type<K, View>::type;
64 Объявляет — plane_t plane = kth_channel_view<K>( dst_view );
66 Вызывает p->template read_data< detail::row_buffer_helper_view< plane_t > >( plane, K )
68 Вызывает plane_recursion< K - 1 >::read_plane( dst_view, p )
```

<a id="sym-1658544"></a>

## boost::gil::plane_recursion::read_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 80 · function

```
void boost::gil::plane_recursion::read_plane(const View &,reader<Device,tiff_tag,ConversionPolicy> *)
```

AST · строки 80–86

```
86 Пустое тело функции.
```

<a id="sym-1658545"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 115 · function

```
boost::gil::reader::reader(const Device & io_dev,const image_read_settings<tiff_tag> & settings)
```

AST · строки 115–124

```
118 Инициализирует — : reader_base< tiff_tag , ConversionPolicy >() , backend_t( io_dev , settings )
124 Пустое тело функции.
```

<a id="sym-1658546"></a>

## boost::gil::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 126 · function

```
boost::gil::reader::reader(const Device & io_dev,const typename ConversionPolicy::color_converter_type & cc,const image_read_settings<tiff_tag> & settings)
```

AST · строки 126–136

```
130 Инициализирует — : reader_base< tiff_tag , ConversionPolicy >( cc ) , backend_t( io_dev , settings )
136 Пустое тело функции.
```

<a id="sym-1658547"></a>

## boost::gil::reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 140 · function

```
void boost::gil::reader::apply(View & dst_view)
```

AST с фрагментами · строки 140–206

```
142 Если ( this->_info._photometric_interpretation == PHOTOMETRIC_PALETTE )
144   Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb16_view_t >::value * sizeof( channel_type<rgb16_view_t>::type )
155   Выбор ветви — switch( this->_info._bits_per_sample )
157     Ветка 1
157       Вызывает read_palette_image< gray1_image_t >( dst_view )
157       Выходит из ближайшего цикла или switch — break;
158     Ветка 2
158       Вызывает read_palette_image< gray2_image_t >( dst_view )
158       Выходит из ближайшего цикла или switch — break;
159     Ветка 4
159       Вызывает read_palette_image< gray4_image_t >( dst_view )
159       Выходит из ближайшего цикла или switch — break;
160     Ветка 8
160       Вызывает read_palette_image< gray8_image_t >( dst_view )
160       Выходит из ближайшего цикла или switch — break;
161     Ветка 16
161       Вызывает read_palette_image< gray16_image_t >( dst_view )
161       Выходит из ближайшего цикла или switch — break;
163     Ветка default
163       Вызывает io_error( "Not supported palette " )
166   Завершает вызов без значения
169 Иначе
171   Записывает в this->_scanline_length значение this->_io_dev.get_scanline_size()
177   Операция — using is_read_only = typename std::is_same < ConversionPolicy, detail::read_and_no_convert >::type;
183   Вызывает io_error_if( !detail::is_allowed< View >( this->_info , is_read_only() ) , "Image types aren't compatible." )
189   Если ( this->_info._planar_configuration == PLANARCONFIG_SEPARATE )
191     Вызывает plane_recursion< num_channels< View >::value - 1 >::read_plane( dst_view , this )
195   Иначе
195     Если ( this->_info._planar_configuration == PLANARCONFIG_CONTIG )
197       Фрагмент с неоднозначным синтаксисом — read( dst_view , typename is_read_only::type() )
199       Операция — ;
201     Иначе
203       Вызывает io_error( "Wrong planar configuration setting." )
```

<a id="sym-1658548"></a>

## boost::gil::reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 211 · function

```
void boost::gil::reader::read(View v,std::true_type)
```

AST · строки 211–216

```
215 Вызывает read_data< detail::row_buffer_helper_view< View > >( v, 0 )
```

<a id="sym-1658549"></a>

## boost::gil::reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 219 · function

```
void boost::gil::reader::read(View v,std::false_type)
```

AST · строки 219–295

```
226 Выбор ветви — switch( this->_info._photometric_interpretation )
228   Ветка PHOTOMETRIC_MINISWHITE
229   Ветка PHOTOMETRIC_MINISBLACK
231     Выбор ветви — switch( this->_info._bits_per_sample )
233       Ветка 1
233         Вызывает read_data< detail::row_buffer_helper_view< gray1_image_t::view_t > >( v, 0 )
233         Выходит из ближайшего цикла или switch — break;
234       Ветка 2
234         Вызывает read_data< detail::row_buffer_helper_view< gray2_image_t::view_t > >( v, 0 )
234         Выходит из ближайшего цикла или switch — break;
235       Ветка 4
235         Вызывает read_data< detail::row_buffer_helper_view< gray4_image_t::view_t > >( v, 0 )
235         Выходит из ближайшего цикла или switch — break;
236       Ветка 8
236         Вызывает read_data< detail::row_buffer_helper_view< gray8_view_t > >( v, 0 )
236         Выходит из ближайшего цикла или switch — break;
237       Ветка 16
237         Вызывает read_data< detail::row_buffer_helper_view< gray16_view_t > >( v, 0 )
237         Выходит из ближайшего цикла или switch — break;
238       Ветка 32
238         Вызывает read_data< detail::row_buffer_helper_view< gray32_view_t > >( v, 0 )
238         Выходит из ближайшего цикла или switch — break;
239       Ветка default
239         Вызывает io_error( "Image type is not supported." )
242     Выходит из ближайшего цикла или switch — break;
245   Ветка PHOTOMETRIC_RGB
247     Выбор ветви — switch( this->_info._samples_per_pixel )
249       Ветка 3
251         Выбор ветви — switch( this->_info._bits_per_sample )
253           Ветка 8
253             Вызывает read_data< detail::row_buffer_helper_view< rgb8_view_t > >( v, 0 )
253             Выходит из ближайшего цикла или switch — break;
254           Ветка 16
254             Вызывает read_data< detail::row_buffer_helper_view< rgb16_view_t > >( v, 0 )
254             Выходит из ближайшего цикла или switch — break;
255           Ветка 32
255             Вызывает read_data< detail::row_buffer_helper_view< rgb32_view_t > >( v, 0 )
255             Выходит из ближайшего цикла или switch — break;
256           Ветка default
256             Вызывает io_error( "Image type is not supported." )
259         Выходит из ближайшего цикла или switch — break;
262       Ветка 4
264         Выбор ветви — switch( this->_info._bits_per_sample )
266           Ветка 8
266             Вызывает read_data< detail::row_buffer_helper_view< rgba8_view_t > >( v, 0 )
266             Выходит из ближайшего цикла или switch — break;
267           Ветка 16
267             Вызывает read_data< detail::row_buffer_helper_view< rgba16_view_t > >( v, 0 )
267             Выходит из ближайшего цикла или switch — break;
268           Ветка 32
268             Вызывает read_data< detail::row_buffer_helper_view< rgba32_view_t > >( v, 0 )
268             Выходит из ближайшего цикла или switch — break;
269           Ветка default
269             Вызывает io_error( "Image type is not supported." )
272         Выходит из ближайшего цикла или switch — break;
275       Ветка default
275         Вызывает io_error( "Image type is not supported." )
278     Выходит из ближайшего цикла или switch — break;
280   Ветка PHOTOMETRIC_SEPARATED
282     Выбор ветви — switch( this->_info._bits_per_sample )
284       Ветка 8
284         Вызывает read_data< detail::row_buffer_helper_view< cmyk8_view_t > >( v, 0 )
284         Выходит из ближайшего цикла или switch — break;
285       Ветка 16
285         Вызывает read_data< detail::row_buffer_helper_view< cmyk16_view_t > >( v, 0 )
285         Выходит из ближайшего цикла или switch — break;
286       Ветка 32
286         Вызывает read_data< detail::row_buffer_helper_view< cmyk32_view_t > >( v, 0 )
286         Выходит из ближайшего цикла или switch — break;
287       Ветка default
287         Вызывает io_error( "Image type is not supported." )
290     Выходит из ближайшего цикла или switch — break;
293   Ветка default
293     Вызывает io_error( "Image type is not supported." )
```

<a id="sym-1658550"></a>

## boost::gil::reader::read_palette_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 300 · function

```
void boost::gil::reader::read_palette_image(const View & dst_view)
```

AST с фрагментами · строки 300–313

```
302 Объявляет — PaletteImage indices( this->_info._width - this->_settings._top_left.x , this->_info._height - this->_settings._top_left.y );
306 Вызывает read_data< detail::row_buffer_helper_view < typename PaletteImage::view_t> >(view(indices), 0)
311 Фрагмент с неоднозначным синтаксисом — read_palette_image(dst_view, view(indices), typename std::is_same<View, rgb16_view_t>::type())
312 Операция — ;
```

<a id="sym-1658551"></a>

## boost::gil::reader::read_palette_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 318 · function

```
void boost::gil::reader::read_palette_image(const View & dst_view,const Indices_View & indices_view,std::true_type)
```

AST · строки 318–354

```
323 Объявляет — tiff_color_map::red_t red = nullptr;
324 Объявляет — tiff_color_map::green_t green = nullptr;
325 Объявляет — tiff_color_map::blue_t blue = nullptr;
327 Вызывает this->_io_dev.get_field_defaulted( red, green, blue )
329 Операция — using channel_t = typename channel_traits<typename element_type<typename Indices_View::value_type>::type>::value_type;
331 Объявляет — int num_colors = channel_traits< channel_t >::max_value();
333 Объявляет — rgb16_planar_view_t palette = planar_rgb_view( num_colors , 1 , red , green , blue , sizeof(uint16_t) * num_colors );
340 Цикл — for( typename rgb16_view_t::y_coord_t y = 0; y < dst_view.height(); ++y )
342   Объявляет — typename rgb16_view_t::x_iterator it = dst_view.row_begin( y );
343   Объявляет — typename rgb16_view_t::x_iterator end = dst_view.row_end( y );
345   Объявляет — typename Indices_View::x_iterator indices_it = indices_view.row_begin( y );
347   Цикл — for( ; it != end; ++it, ++indices_it )
349     Объявляет — uint16_t i = gil::at_c<0>( *indices_it );
351     Записывает в *it значение palette[i]
```

<a id="sym-1658552"></a>

## boost::gil::reader::read_palette_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 360 · function

```
void boost::gil::reader::read_palette_image(const View &,const Indices_View &,std::false_type)
```

Передаёт управление io_error с аргументами  "User supplied image type must be rgb16_image_t." . Сам вызов записан как отдельная инструкция.

AST · строки 360–366

```
365 Вызывает io_error( "User supplied image type must be rgb16_image_t." )
```

<a id="sym-1658553"></a>

## boost::gil::reader::skip_over_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 369 · function

```
void boost::gil::reader::skip_over_rows(Buffer & buffer,int plane)
```

AST · строки 369–384

```
373 Если ( this->_info._compression != COMPRESSION_NONE )
377   Цикл — for( std::ptrdiff_t row = 0; row < this->_settings._top_left.y; ++row )
379     Вызывает this->_io_dev.read_scanline( buffer , row , static_cast< tsample_t >( plane ))
```

<a id="sym-1658554"></a>

## boost::gil::reader::read_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 389 · function

```
void boost::gil::reader::read_data(const View & dst_view,int)
```

AST · строки 389–400

```
392 Если ( this->_io_dev.is_tiled() )
394   Вызывает read_tiled_data< Buffer >( dst_view, 0 )
396 Иначе
398   Вызывает read_stripped_data< Buffer >( dst_view, 0 )
```

<a id="sym-1658555"></a>

## boost::gil::reader::read_tiled_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 406 · function

```
void boost::gil::reader::read_tiled_data(const View & dst_view,int plane)
```

AST · строки 406–422

```
410 Если ( dst_view.width() != this->_info._width || dst_view.height() != this->_info._height )
415   Вызывает read_tiled_data_subimage< Buffer >( dst_view, plane )
417 Иначе
420   Вызывает read_tiled_data_full< Buffer >( dst_view, plane )
```

<a id="sym-1658556"></a>

## boost::gil::reader::read_tiled_data_subimage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 427 · function

```
void boost::gil::reader::read_tiled_data_subimage(const View & dst_view,int plane)
```

AST · строки 427–545

```
435 Операция — using row_buffer_helper_t = detail::row_buffer_helper_view<View>;
437 Операция — using it_t = typename row_buffer_helper_t::iterator_t;
439 Объявляет — tiff_image_width::type image_width = this->_info._width;
440 Объявляет — tiff_image_height::type image_height = this->_info._height;
442 Объявляет — tiff_tile_width::type tile_width = this->_info._tile_width;
443 Объявляет — tiff_tile_length::type tile_height = this->_info._tile_length;
445 Объявляет — std::ptrdiff_t subimage_x = this->_settings._top_left.x;
446 Объявляет — std::ptrdiff_t subimage_y = this->_settings._top_left.y;
448 Объявляет — std::ptrdiff_t subimage_width = this->_settings._dim.x;
449 Объявляет — std::ptrdiff_t subimage_height = this->_settings._dim.y;
451 Объявляет — row_buffer_helper_t row_buffer_helper(this->_io_dev.get_tile_size(), true );
453 Цикл — for( unsigned int y = 0; y < image_height; y += tile_height )
455   Цикл — for( unsigned int x = 0; x < image_width; x += tile_width )
457     Объявляет — uint32_t current_tile_width = ( x + tile_width < image_width ) ? tile_width : image_width - x;
458     Объявляет — uint32_t current_tile_length = ( y + tile_height < image_height ) ? tile_height : image_height - y;
460     Вызывает this->_io_dev.read_tile( row_buffer_helper.buffer() , x , y , 0 , static_cast< tsample_t >( plane ) )
468     Объявляет — point_t tile_top_left ( x, y );
469     Объявляет — point_t tile_lower_right( x + current_tile_width - 1, y + current_tile_length - 1 );
471     Объявляет — point_t view_top_left ( subimage_x, subimage_y );
472     Объявляет — point_t view_lower_right( subimage_x + subimage_width - 1 , subimage_y + subimage_height - 1 );
475     Если ( tile_top_left.x > view_lower_right.x || tile_top_left.y > view_lower_right.y || tile_lower_right.x < view_top_left.x || tile_lower_right.y < view_top_left.y )
482       Переходит к следующей итерации — continue;
484     Иначе
491       Объявляет — std::ptrdiff_t img_x0 = ( tile_top_left.x >= view_top_left.x ) ? tile_top_left.x : view_top_left.x;
492       Объявляет — std::ptrdiff_t img_y0 = ( tile_top_left.y >= view_top_left.y ) ? tile_top_left.y : view_top_left.y;
494       Объявляет — std::ptrdiff_t img_x1 = ( tile_lower_right.x <= view_lower_right.x ) ? tile_lower_right.x : view_lower_right.x;
495       Объявляет — std::ptrdiff_t img_y1 = ( tile_lower_right.y <= view_lower_right.y ) ? tile_lower_right.y : view_lower_right.y;
498       Объявляет — std::ptrdiff_t tile_x0 = img_x0 - x;
499       Объявляет — std::ptrdiff_t tile_y0 = img_y0 - y;
500       Объявляет — std::ptrdiff_t tile_x1 = img_x1 - x;
501       Объявляет — std::ptrdiff_t tile_y1 = img_y1 - y;
503       Вызывает BOOST_ASSERT(tile_x0 >= 0 && tile_y0 >= 0 && tile_x1 >= 0 && tile_y1 >= 0)
504       Вызывает BOOST_ASSERT(tile_x0 <= img_x1 && tile_y0 <= img_y1)
505       Вызывает BOOST_ASSERT(tile_x0 < tile_width && tile_y0 < tile_height && tile_x1 < tile_width && tile_y1 < tile_height)
507       Объявляет — std::ptrdiff_t tile_subimage_view_width = tile_x1 - tile_x0 + 1;
508       Объявляет — std::ptrdiff_t tile_subimage_view_height = tile_y1 - tile_y0 + 1;
511       Объявляет — std::ptrdiff_t dst_x0 = img_x0 - subimage_x;
512       Объявляет — std::ptrdiff_t dst_y0 = img_y0 - subimage_y;
513       Вызывает BOOST_ASSERT(dst_x0 >= 0 && dst_y0 >= 0)
515       Объявляет — View dst_subimage_view = subimage_view( dst_view , (int) dst_x0 , (int) dst_y0 , (int) tile_subimage_view_width , (int) tile_subimage_view_height );
527       Цикл — for( std::ptrdiff_t dst_row = 0; dst_row < dst_subimage_view.height(); ++dst_row )
529         Объявляет — std::ptrdiff_t tile_row = dst_row + tile_y0;
532         Объявляет — it_t begin = row_buffer_helper.begin() + tile_row * tile_width;
534         Обновляет begin операцией += с tile_x0
535         Объявляет — it_t end = begin + dst_subimage_view.width();
537         Вызывает this->_cc_policy.read( begin , end , dst_subimage_view.row_begin( dst_row ) )
```

<a id="sym-1658557"></a>

## boost::gil::reader::read_tiled_data_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 550 · function

```
void boost::gil::reader::read_tiled_data_full(const View & dst_view,int plane)
```

AST · строки 550–608

```
558 Операция — using row_buffer_helper_t = detail::row_buffer_helper_view<View>;
560 Операция — using it_t = typename row_buffer_helper_t::iterator_t;
562 Объявляет — tiff_image_width::type image_width = this->_info._width;
563 Объявляет — tiff_image_height::type image_height = this->_info._height;
565 Объявляет — tiff_tile_width::type tile_width = this->_info._tile_width;
566 Объявляет — tiff_tile_length::type tile_height = this->_info._tile_length;
568 Объявляет — row_buffer_helper_t row_buffer_helper(this->_io_dev.get_tile_size(), true );
570 Цикл — for( unsigned int y = 0; y < image_height; y += tile_height )
572   Цикл — for( unsigned int x = 0; x < image_width; x += tile_width )
574     Объявляет — uint32_t current_tile_width = ( x + tile_width < image_width ) ? tile_width : image_width - x;
575     Объявляет — uint32_t current_tile_length = ( y + tile_height < image_height ) ? tile_height : image_height - y;
577     Вызывает this->_io_dev.read_tile( row_buffer_helper.buffer() , x , y , 0 , static_cast< tsample_t >( plane ) )
584     Объявляет — View dst_subimage_view = subimage_view( dst_view , x , y , current_tile_width , current_tile_length );
596     Цикл — for( int row = 0; row < dst_subimage_view.height(); ++row )
598       Объявляет — it_t begin = row_buffer_helper.begin() + row * tile_width;
599       Объявляет — it_t end = begin + dst_subimage_view.width();
601       Вызывает this->_cc_policy.read( begin , end , dst_subimage_view.row_begin( row ) )
```

<a id="sym-1658558"></a>

## boost::gil::reader::read_stripped_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 613 · function

```
void boost::gil::reader::read_stripped_data(const View & dst_view,int plane)
```

AST · строки 613–655

```
616 Операция — using is_view_bit_aligned_t = typename is_bit_aligned<typename View::value_type>::type;
619 Операция — using row_buffer_helper_t = Buffer;
620 Операция — using it_t = typename row_buffer_helper_t::iterator_t;
622 Объявляет — std::size_t size_to_allocate = buffer_size< typename View::value_type >( dst_view.width() , is_view_bit_aligned_t() );
624 Объявляет — row_buffer_helper_t row_buffer_helper( size_to_allocate, true );
626 Объявляет — it_t begin = row_buffer_helper.begin();
628 Объявляет — it_t first = begin + this->_settings._top_left.x;
629 Объявляет — it_t last = first + this->_settings._dim.x;
633 Вызывает skip_over_rows( row_buffer_helper.buffer() , plane )
637 Объявляет — std::ptrdiff_t row = this->_settings._top_left.y;
638 Объявляет — std::ptrdiff_t row_end = row + this->_settings._dim.y;
639 Объявляет — std::ptrdiff_t dst_row = 0;
641 Цикл — for( ; row < row_end ; ++row, ++dst_row )
646   Вызывает this->_io_dev.read_scanline( row_buffer_helper.buffer() , row , static_cast< tsample_t >( plane ) )
651   Вызывает this->_cc_policy.read( first , last , dst_view.row_begin( dst_row ))
```

<a id="sym-1658559"></a>

## boost::gil::reader::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 658 · function

```
std::size_t boost::gil::reader::buffer_size(std::size_t width,std::false_type)
```

AST · строки 658–671

```
662 Объявляет — std::size_t scanline_size_in_bytes = this->_io_dev.get_scanline_size();
664 Объявляет — std::size_t element_size = sizeof( Pixel );
666 Объявляет — std::size_t ret = (std::max)( width , (( scanline_size_in_bytes + element_size - 1 ) / element_size ) );
670 Возвращает ret
```

<a id="sym-1658560"></a>

## boost::gil::reader::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 674 · function

```
std::size_t boost::gil::reader::buffer_size(std::size_t,std::true_type)
```

Возвращает результат this->_io_dev.get_scanline_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–679

```
678 Возвращает this->_io_dev.get_scanline_size()
```

<a id="sym-1658561"></a>

## boost::gil::detail::tiff_type_format_checker::tiff_type_format_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 690 · function

```
boost::gil::detail::tiff_type_format_checker::tiff_type_format_checker(const image_read_info<tiff_tag> & info)
```

AST · строки 690–692

```
691 Инициализирует — : _info( info )
692 Пустое тело функции.
```

<a id="sym-1658562"></a>

## boost::gil::detail::tiff_type_format_checker::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 695 · function

```
bool boost::gil::detail::tiff_type_format_checker::apply()
```

AST · строки 695–702

```
697 Операция — using view_t = typename Image::view_t;
699 Возвращает is_allowed< view_t >( _info , std::true_type() )
```

<a id="sym-1658563"></a>

## boost::gil::detail::tiff_type_format_checker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 705 · function

```
tiff_type_format_checker & boost::gil::detail::tiff_type_format_checker::operator =(const tiff_type_format_checker &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 705–705

```
705 Возвращает *this
```

<a id="sym-1658564"></a>

## boost::gil::dynamic_image_reader::dynamic_image_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 740 · function

```
boost::gil::dynamic_image_reader::dynamic_image_reader(const Device & io_dev,const image_read_settings<tiff_tag> & settings)
```

AST · строки 740–746

```
743 Инициализирует — : parent_t( io_dev , settings )
746 Пустое тело функции.
```

<a id="sym-1658565"></a>

## boost::gil::dynamic_image_reader::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/read.hpp, строка 749 · function

```
void boost::gil::dynamic_image_reader::apply(any_image<Images...> & images)
```

AST · строки 749–773

```
751 Объявляет — detail::tiff_type_format_checker format_checker( this->_info );
753 Если ( !construct_matched( images , format_checker ))
757   Вызывает io_error( "No matching image type between those of the given any_image and that of the file" )
759 Иначе
761   Вызывает this->init_image( images , this->_settings )
765   Объявляет — detail::dynamic_io_fnobj< detail::tiff_read_is_supported , parent_t > op( this );
769   Вызывает variant2::visit( op , view( images ) )
```

<a id="sym-1658566"></a>

## boost::gil::reader_backend::reader_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/reader_backend.hpp, строка 34 · function

```
boost::gil::reader_backend::reader_backend(const Device & io_dev,const image_read_settings<tiff_tag> & settings)
```

AST · строки 34–60

```
37 Инициализирует — : _io_dev ( io_dev ) , _settings( settings ) , _info() , _scanline_length( 0 ) , _red ( nullptr ) , _green( nullptr ) , _blue ( nullptr )
47 Вызывает init_multipage_read( settings )
49 Вызывает read_header()
51 Если ( _settings._dim.x == 0 )
53   Записывает в _settings._dim.x значение _info._width
56 Если ( _settings._dim.y == 0 )
58   Записывает в _settings._dim.y значение _info._height
```

<a id="sym-1658567"></a>

## boost::gil::reader_backend::read_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/reader_backend.hpp, строка 62 · function

```
void boost::gil::reader_backend::read_header()
```

AST · строки 62–103

```
64 Вызывает io_error_if( _io_dev.template get_property<tiff_image_width> ( _info._width ) == false , "cannot read tiff tag." )
66 Вызывает io_error_if( _io_dev.template get_property<tiff_image_height> ( _info._height ) == false , "cannot read tiff tag." )
68 Вызывает io_error_if( _io_dev.template get_property<tiff_compression> ( _info._compression ) == false , "cannot read tiff tag." )
70 Вызывает io_error_if( _io_dev.template get_property<tiff_samples_per_pixel> ( _info._samples_per_pixel ) == false , "cannot read tiff tag." )
72 Вызывает io_error_if( _io_dev.template get_property<tiff_bits_per_sample> ( _info._bits_per_sample ) == false , "cannot read tiff tag." )
74 Вызывает io_error_if( _io_dev.template get_property<tiff_sample_format> ( _info._sample_format ) == false , "cannot read tiff tag." )
76 Вызывает io_error_if( _io_dev.template get_property<tiff_planar_configuration> ( _info._planar_configuration ) == false , "cannot read tiff tag." )
78 Вызывает io_error_if( _io_dev.template get_property<tiff_photometric_interpretation>( _info._photometric_interpretation ) == false , "cannot read tiff tag." )
81 Записывает в _info._is_tiled значение false
84 Если ( _io_dev.is_tiled() )
86   Записывает в _info._is_tiled значение true
88   Вызывает io_error_if( !_io_dev.template get_property< tiff_tile_width >( _info._tile_width ) , "cannot read tiff_tile_width tag." )
90   Вызывает io_error_if( !_io_dev.template get_property< tiff_tile_length >( _info._tile_length ) , "cannot read tiff_tile_length tag." )
94 Вызывает io_error_if( _io_dev.template get_property<tiff_resolution_unit>( _info._resolution_unit) == false , "cannot read tiff tag")
96 Вызывает io_error_if( _io_dev. template get_property<tiff_x_resolution>( _info._x_resolution ) == false , "cannot read tiff tag" )
98 Вызывает io_error_if( _io_dev. template get_property<tiff_y_resolution>( _info._y_resolution ) == false , "cannot read tiff tag" )
102 Вызывает _io_dev. template get_property <tiff_icc_profile> ( _info._icc_profile )
```

<a id="sym-1658568"></a>

## boost::gil::reader_backend::check_image_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/reader_backend.hpp, строка 106 · function

```
void boost::gil::reader_backend::check_image_size(point_t const & img_dim)
```

AST · строки 106–126

```
108 Если ( _settings._dim.x > 0 )
110   Если ( img_dim.x < _settings._dim.x )
110     Вызывает io_error( "Supplied image is too small" )
112 Иначе
114   Если ( (tiff_image_width::type) img_dim.x < _info._width )
114     Вызывает io_error( "Supplied image is too small" )
118 Если ( _settings._dim.y > 0 )
120   Если ( img_dim.y < _settings._dim.y )
120     Вызывает io_error( "Supplied image is too small" )
122 Иначе
124   Если ( (tiff_image_height::type) img_dim.y < _info._height )
124     Вызывает io_error( "Supplied image is too small" )
```

<a id="sym-1658569"></a>

## boost::gil::reader_backend::init_multipage_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/reader_backend.hpp, строка 130 · function

```
void boost::gil::reader_backend::init_multipage_read(const image_read_settings<tiff_tag> & settings)
```

AST · строки 130–136

```
132 Если ( settings._directory > 0 )
134   Вызывает _io_dev.set_directory( settings._directory )
```

<a id="sym-1658570"></a>

## boost::gil::scanline_reader::scanline_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 61 · function

```
boost::gil::scanline_reader::scanline_reader(Device & device,const image_read_settings<tiff_tag> & settings)
```

AST · строки 61–69

```
64 Инициализирует — : backend_t( device , settings )
68 Вызывает initialize()
```

<a id="sym-1658571"></a>

## boost::gil::scanline_reader::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 72 · function

```
void boost::gil::scanline_reader::read(byte_t * dst,int pos)
```

Передаёт управление _read_function с аргументами  this, dst, pos . Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает _read_function( this, dst, pos )
```

<a id="sym-1658572"></a>

## boost::gil::scanline_reader::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 78 · function

```
void boost::gil::scanline_reader::skip(byte_t * dst,int pos)
```

Передаёт управление this->_read_function с аргументами  this, dst, pos . Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает this->_read_function( this, dst, pos )
```

<a id="sym-1658573"></a>

## boost::gil::scanline_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 83 · function

```
iterator_t boost::gil::scanline_reader::begin()
```

Возвращает результат iterator_t с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает iterator_t( *this )
```

<a id="sym-1658574"></a>

## boost::gil::scanline_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 84 · function

```
iterator_t boost::gil::scanline_reader::end()
```

Возвращает результат iterator_t с аргументами  *this, this->_info._height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает iterator_t( *this, this->_info._height )
```

<a id="sym-1658575"></a>

## boost::gil::scanline_reader::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 88 · function

```
void boost::gil::scanline_reader::initialize()
```

AST · строки 88–356

```
90 Вызывает io_error_if( this->_info._is_tiled , "scanline_reader doesn't support tiled tiff images." )
94 Если ( this->_info._photometric_interpretation == PHOTOMETRIC_PALETTE )
97   Записывает в this->_scanline_length значение this->_info._width * num_channels< rgb16_view_t >::value * sizeof( channel_type<rgb16_view_t>::type )
101   Вызывает this->_io_dev.get_field_defaulted( this->_red , this->_green , this->_blue )
106   Записывает в _buffer значение std::vector< byte_t >( this->_io_dev.get_scanline_size() )
108   Выбор ветви — switch( this->_info._bits_per_sample )
110     Ветка 1
112       Операция — using channel_t = channel_type<get_pixel_type<gray1_image_t::view_t>::type>::type;
114       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
116       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
124       Записывает в _read_function значение std::mem_fn(&this_t::read_1_bit_index_image)
126       Выходит из ближайшего цикла или switch — break;
129     Ветка 2
131       Операция — using channel_t = channel_type<get_pixel_type<gray2_image_t::view_t>::type>::type;
133       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
135       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
143       Записывает в _read_function значение std::mem_fn(&this_t::read_2_bits_index_image)
145       Выходит из ближайшего цикла или switch — break;
147     Ветка 4
149       Операция — using channel_t = channel_type<get_pixel_type<gray4_image_t::view_t>::type>::type;
151       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
153       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
161       Записывает в _read_function значение std::mem_fn(&this_t::read_4_bits_index_image)
163       Выходит из ближайшего цикла или switch — break;
166     Ветка 8
168       Операция — using channel_t = channel_type<get_pixel_type<gray8_image_t::view_t>::type>::type;
170       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
172       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
180       Записывает в _read_function значение std::mem_fn(&this_t::read_8_bits_index_image)
182       Выходит из ближайшего цикла или switch — break;
185     Ветка 16
187       Операция — using channel_t = channel_type<get_pixel_type<gray16_image_t::view_t>::type>::type;
189       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
191       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
199       Записывает в _read_function значение std::mem_fn(&this_t::read_16_bits_index_image)
201       Выходит из ближайшего цикла или switch — break;
204     Ветка 24
206       Операция — using channel_t = channel_type<get_pixel_type<gray24_image_t::view_t>::type>::type;
208       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
210       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
218       Записывает в _read_function значение std::mem_fn(&this_t::read_24_bits_index_image)
220       Выходит из ближайшего цикла или switch — break;
223     Ветка 32
225       Операция — using channel_t = channel_type<get_pixel_type<gray32_image_t::view_t>::type>::type;
227       Объявляет — int num_colors = channel_traits< channel_t >::max_value() + 1;
229       Записывает в this->_palette значение planar_rgb_view( num_colors , 1 , this->_red , this->_green , this->_blue , sizeof(uint16_t) * num_colors )
237       Записывает в _read_function значение std::mem_fn(&this_t::read_32_bits_index_image)
239       Выходит из ближайшего цикла или switch — break;
241     Ветка default
241       Вызывает io_error( "Not supported palette " )
244 Иначе
246   Записывает в this->_scanline_length значение this->_io_dev.get_scanline_size()
248   Если ( this->_info._planar_configuration == PLANARCONFIG_SEPARATE )
250     Вызывает io_error( "scanline_reader doesn't support planar tiff images." )
252   Иначе
252     Если ( this->_info._planar_configuration == PLANARCONFIG_CONTIG )
258       Выбор ветви — switch( this->_info._photometric_interpretation )
260         Ветка PHOTOMETRIC_MINISWHITE
261         Ветка PHOTOMETRIC_MINISBLACK
263           Выбор ветви — switch( this->_info._bits_per_sample )
265             Ветка 1
266             Ветка 2
267             Ветка 4
268             Ветка 6
269             Ветка 8
270             Ветка 10
271             Ветка 12
272             Ветка 14
273             Ветка 16
274             Ветка 24
275             Ветка 32
275               Записывает в _read_function значение std::mem_fn(&this_t::read_row)
275               Выходит из ближайшего цикла или switch — break;
276             Ветка default
276               Вызывает io_error( "Image type is not supported." )
279           Выходит из ближайшего цикла или switch — break;
282         Ветка PHOTOMETRIC_RGB
284           Выбор ветви — switch( this->_info._samples_per_pixel )
286             Ветка 3
288               Выбор ветви — switch( this->_info._bits_per_sample )
290                 Ветка 2
291                 Ветка 4
292                 Ветка 8
293                 Ветка 10
294                 Ветка 12
295                 Ветка 14
296                 Ветка 16
297                 Ветка 24
298                 Ветка 32
298                   Записывает в _read_function значение std::mem_fn(&this_t::read_row)
298                   Выходит из ближайшего цикла или switch — break;
299                 Ветка default
299                   Вызывает io_error( "Image type is not supported." )
302               Выходит из ближайшего цикла или switch — break;
305             Ветка 4
307               Выбор ветви — switch( this->_info._bits_per_sample )
309                 Ветка 2
310                 Ветка 4
311                 Ветка 8
312                 Ветка 10
313                 Ветка 12
314                 Ветка 14
315                 Ветка 16
316                 Ветка 24
317                 Ветка 32
317                   Записывает в _read_function значение std::mem_fn(&this_t::read_row)
317                   Выходит из ближайшего цикла или switch — break;
318                 Ветка default
318                   Вызывает io_error( "Image type is not supported." )
321               Выходит из ближайшего цикла или switch — break;
324             Ветка default
324               Вызывает io_error( "Image type is not supported." )
327           Выходит из ближайшего цикла или switch — break;
329         Ветка PHOTOMETRIC_SEPARATED
331           Выбор ветви — switch( this->_info._bits_per_sample )
333             Ветка 2
334             Ветка 4
335             Ветка 8
336             Ветка 10
337             Ветка 12
338             Ветка 14
339             Ветка 16
340             Ветка 24
341             Ветка 32
341               Записывает в _read_function значение std::mem_fn(&this_t::read_row)
341               Выходит из ближайшего цикла или switch — break;
342             Ветка default
342               Вызывает io_error( "Image type is not supported." )
345           Выходит из ближайшего цикла или switch — break;
348         Ветка default
348           Вызывает io_error( "Image type is not supported." )
351     Иначе
353       Вызывает io_error( "Wrong planar configuration setting." )
```

<a id="sym-1658576"></a>

## boost::gil::scanline_reader::read_n_bits_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 359 · function

```
void boost::gil::scanline_reader::read_n_bits_row(byte_t * dst,int pos)
```

AST · строки 359–392

```
361 Операция — using dst_view_t = rgb16_view_t;
363 Вызывает this->_io_dev.read_scanline( _buffer , pos , 0 )
368 Объявляет — Src_View src_view = interleaved_view( this->_info._width , 1 , (typename Src_View::x_iterator) &_buffer.front() , this->_scanline_length );
374 Объявляет — dst_view_t dst_view = interleaved_view( this->_info._width , 1 , (typename dst_view_t::value_type*) dst , num_channels< dst_view_t >::value * 2 * this->_info._width );
381 Объявляет — typename Src_View::x_iterator src_it = src_view.row_begin( 0 );
382 Объявляет — typename dst_view_t::x_iterator dst_it = dst_view.row_begin( 0 );
384 Цикл — for( dst_view_t::x_coord_t i = 0 ; i < this->_info._width ; ++i, src_it++, dst_it++ )
389   Объявляет — auto const c = static_cast<std::uint16_t>(get_color(*src_it, gray_color_t()));
390   Записывает в *dst_it значение this->_palette[c]
```

<a id="sym-1658577"></a>

## boost::gil::scanline_reader::read_1_bit_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 394 · function

```
void boost::gil::scanline_reader::read_1_bit_index_image(byte_t * dst,int pos)
```

AST · строки 394–397

```
396 Вызывает read_n_bits_row< gray1_image_t::view_t >( dst, pos )
```

<a id="sym-1658578"></a>

## boost::gil::scanline_reader::read_2_bits_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 399 · function

```
void boost::gil::scanline_reader::read_2_bits_index_image(byte_t * dst,int pos)
```

AST · строки 399–402

```
401 Вызывает read_n_bits_row< gray2_image_t::view_t >( dst, pos )
```

<a id="sym-1658579"></a>

## boost::gil::scanline_reader::read_4_bits_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 404 · function

```
void boost::gil::scanline_reader::read_4_bits_index_image(byte_t * dst,int pos)
```

AST · строки 404–407

```
406 Вызывает read_n_bits_row< gray4_image_t::view_t >( dst, pos )
```

<a id="sym-1658580"></a>

## boost::gil::scanline_reader::read_8_bits_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 409 · function

```
void boost::gil::scanline_reader::read_8_bits_index_image(byte_t * dst,int pos)
```

AST · строки 409–412

```
411 Вызывает read_n_bits_row< gray8_image_t::view_t >( dst, pos )
```

<a id="sym-1658581"></a>

## boost::gil::scanline_reader::read_16_bits_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 414 · function

```
void boost::gil::scanline_reader::read_16_bits_index_image(byte_t * dst,int pos)
```

AST · строки 414–417

```
416 Вызывает read_n_bits_row< gray16_image_t::view_t >( dst, pos )
```

<a id="sym-1658582"></a>

## boost::gil::scanline_reader::read_24_bits_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 419 · function

```
void boost::gil::scanline_reader::read_24_bits_index_image(byte_t * dst,int pos)
```

AST · строки 419–422

```
421 Вызывает read_n_bits_row< gray24_image_t::view_t >( dst, pos )
```

<a id="sym-1658583"></a>

## boost::gil::scanline_reader::read_32_bits_index_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 424 · function

```
void boost::gil::scanline_reader::read_32_bits_index_image(byte_t * dst,int pos)
```

AST · строки 424–427

```
426 Вызывает read_n_bits_row< gray32_image_t::view_t >( dst, pos )
```

<a id="sym-1658584"></a>

## boost::gil::scanline_reader::read_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/scanline_read.hpp, строка 429 · function

```
void boost::gil::scanline_reader::read_row(byte_t * dst,int pos)
```

Передаёт управление this->_io_dev.read_scanline с аргументами  dst , pos , 0 . Сам вызов записан как отдельная инструкция.

AST · строки 429–435

```
431 Вызывает this->_io_dev.read_scanline( dst , pos , 0 )
```

<a id="sym-1658585"></a>

## boost::gil::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 106 · function

```
boost::gil::writer::writer(const Device & io_dev,const image_write_info<tiff_tag> & info)
```

AST · строки 106–112

```
109 Инициализирует — : backend_t( io_dev , info )
112 Пустое тело функции.
```

<a id="sym-1658586"></a>

## boost::gil::writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 115 · function

```
void boost::gil::writer::apply(const View & view)
```

Передаёт управление write_view с аргументами  view . Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает write_view( view )
```

<a id="sym-1658587"></a>

## boost::gil::writer::write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 123 · function

```
void boost::gil::writer::write_view(const View & view)
```

AST с фрагментами · строки 123–161

```
125 Операция — using pixel_t = typename View::value_type;
127 Операция — using channel_t = typename channel_traits<typename element_type<pixel_t>::type>::value_type;
128 Объявляет — tiff_bits_per_sample::type bits_per_sample = detail::unsigned_integral_num_bits< channel_t >::value;
130 Объявляет — tiff_samples_per_pixel::type samples_per_pixel = num_channels< pixel_t >::value;
132 Вызывает this->write_header( view )
134 Если ( this->_info._is_tiled == false )
136   Вызывает write_data( view , (view.width() * samples_per_pixel * bits_per_sample + 7) / 8 , typename is_bit_aligned< pixel_t >::type() )
141 Иначе
143   Объявляет — tiff_tile_width::type tw = this->_info._tile_width;
144   Объявляет — tiff_tile_length::type th = this->_info._tile_length;
146   Если (!this->_io_dev.check_tile_size( tw, th ))
148     Вызывает io_error( "Tile sizes need to be multiples of 16." )
152   Вызывает this->_io_dev.template set_property<tiff_tile_width> ( tw )
153   Вызывает this->_io_dev.template set_property<tiff_tile_length>( th )
155   Фрагмент с неоднозначным синтаксисом — write_tiled_data( view , tw , th , typename is_bit_aligned< pixel_t >::type() )
159   Операция — ;
```

<a id="sym-1658588"></a>

## boost::gil::writer::write_bit_aligned_view_to_dev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 166 · function

```
void boost::gil::writer::write_bit_aligned_view_to_dev(const View & view,const std::size_t row_size_in_bytes,const std::true_type &)
```

AST · строки 166–193

```
171 Объявляет — byte_vector_t row( row_size_in_bytes );
173 Операция — using x_it_t = typename View::x_iterator;
174 Объявляет — x_it_t row_it = x_it_t( &(*row.begin()));
176 Объявляет — auto pm_view = premultiply_view <typename View:: value_type> (view);
178 Цикл — for( typename View::y_coord_t y = 0; y < pm_view.height(); ++y )
180   Вызывает std::copy( pm_view.row_begin( y ) , pm_view.row_end( y ) , row_it )
186   Вызывает this->_io_dev.write_scaline( row , static_cast<std::uint32_t>( y ) , 0 )
```

<a id="sym-1658589"></a>

## boost::gil::writer::write_bit_aligned_view_to_dev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 196 · function

```
void boost::gil::writer::write_bit_aligned_view_to_dev(const View & view,const std::size_t row_size_in_bytes,const std::false_type &)
```

AST · строки 196–221

```
201 Объявляет — byte_vector_t row( row_size_in_bytes );
203 Операция — using x_it_t = typename View::x_iterator;
204 Объявляет — x_it_t row_it = x_it_t( &(*row.begin()));
206 Цикл — for( typename View::y_coord_t y = 0; y < view.height(); ++y )
208   Вызывает std::copy( view.row_begin( y ) , view.row_end( y ) , row_it )
214   Вызывает this->_io_dev.write_scaline( row , static_cast<std::uint32_t>( y ) , 0 )
```

<a id="sym-1658590"></a>

## boost::gil::writer::write_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 226 · function

```
void boost::gil::writer::write_data(const View & view,std::size_t row_size_in_bytes,const std::true_type &)
```

AST · строки 226–235

```
231 Операция — using colour_space_t = typename color_space_type<typename View::value_type>::type;
232 Операция — using has_alpha_t = mp11::mp_contains<colour_space_t, alpha_t>;
234 Вызывает write_bit_aligned_view_to_dev(view, row_size_in_bytes, has_alpha_t())
```

<a id="sym-1658591"></a>

## boost::gil::writer::write_tiled_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 238 · function

```
void boost::gil::writer::write_tiled_data(const View & view,tiff_tile_width::type tw,tiff_tile_length::type th,const std::true_type &)
```

AST · строки 238–250

```
244 Объявляет — byte_vector_t row( this->_io_dev.get_tile_size() );
246 Операция — using x_it_t = typename View::x_iterator;
247 Объявляет — x_it_t row_it = x_it_t( &(*row.begin()));
249 Вызывает internal_write_tiled_data(view, tw, th, row, row_it)
```

<a id="sym-1658592"></a>

## boost::gil::writer::write_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 253 · function

```
void boost::gil::writer::write_data(const View & view,std::size_t,const std::false_type &)
```

AST · строки 253–283

```
258 Объявляет — std::vector< pixel< typename channel_type< View >::type , layout<typename color_space_type< View >::type > > > row( view.size() );
263 Объявляет — byte_t* row_addr = reinterpret_cast< byte_t* >( &row.front() );
267 Объявляет — auto pm_view = premultiply_view <typename View:: value_type> (view);
269 Цикл — for( typename View::y_coord_t y = 0; y < pm_view.height(); ++y )
271   Вызывает std::copy( pm_view.row_begin( y ) , pm_view.row_end( y ) , row.begin() )
276   Вызывает this->_io_dev.write_scaline( row_addr , static_cast<std::uint32_t>( y ) , 0 )
```

<a id="sym-1658593"></a>

## boost::gil::writer::write_tiled_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 286 · function

```
void boost::gil::writer::write_tiled_data(const View & view,tiff_tile_width::type tw,tiff_tile_length::type th,const std::false_type &)
```

AST · строки 286–298

```
292 Объявляет — byte_vector_t row( this->_io_dev.get_tile_size() );
294 Операция — using x_iterator = typename detail::my_interleaved_pixel_iterator_type_from_pixel_reference<typename View::reference>::type;
295 Объявляет — x_iterator row_it = x_iterator( &(*row.begin()));
297 Вызывает internal_write_tiled_data(view, tw, th, row, row_it)
```

<a id="sym-1658594"></a>

## boost::gil::writer::write_tiled_view_to_dev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 306 · function

```
void boost::gil::writer::write_tiled_view_to_dev(const View & view,IteratorType it,const std::true_type &)
```

AST · строки 306–317

```
311 Объявляет — auto pm_view = premultiply_view <typename View:: value_type>( view );
313 Вызывает std::copy( pm_view.begin() , pm_view.end() , it )
```

<a id="sym-1658595"></a>

## boost::gil::writer::write_tiled_view_to_dev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 323 · function

```
void boost::gil::writer::write_tiled_view_to_dev(const View & view,IteratorType it,const std::false_type &)
```

AST · строки 323–332

```
328 Вызывает std::copy( view.begin() , view.end() , it )
```

<a id="sym-1658596"></a>

## boost::gil::writer::internal_write_tiled_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 341 · function

```
void boost::gil::writer::internal_write_tiled_data(const View & view,tiff_tile_width::type tw,tiff_tile_length::type th,byte_vector_t & row,IteratorType it)
```

AST · строки 341–408

```
348 Объявляет — std::ptrdiff_t i = 0, j = 0;
349 Объявляет — View tile_subimage_view;
350 Цикл с условием — while( i < view.height() )
352   Цикл с условием — while( j < view.width() )
354     Если ( j + tw < view.width() && i + th < view.height() )
357       Записывает в tile_subimage_view значение subimage_view( view , static_cast< int >( j ) , static_cast< int >( i ) , static_cast< int >( tw ) , static_cast< int >( th ) )
364       Операция — using colour_space_t = typename color_space_type<typename View::value_type>::type;
365       Операция — using has_alpha_t = mp11::mp_contains<colour_space_t, alpha_t>;
367       Вызывает write_tiled_view_to_dev(tile_subimage_view, it, has_alpha_t())
369     Иначе
371       Объявляет — std::ptrdiff_t width = view.width();
372       Объявляет — std::ptrdiff_t height = view.height();
374       Объявляет — std::ptrdiff_t current_tile_width = ( j + tw < width ) ? tw : width - j;
375       Объявляет — std::ptrdiff_t current_tile_length = ( i + th < height) ? th : height - i;
377       Записывает в tile_subimage_view значение subimage_view( view , static_cast< int >( j ) , static_cast< int >( i ) , static_cast< int >( current_tile_width ) , static_cast< int >( current_tile_length ) )
384       Цикл — for( typename View::y_coord_t y = 0; y < tile_subimage_view.height(); ++y )
386         Вызывает std::copy( tile_subimage_view.row_begin( y ) , tile_subimage_view.row_end( y ) , it )
390         Вызывает std::advance(it, tw)
393       Записывает в it значение IteratorType( &(*row.begin()))
396     Вызывает this->_io_dev.write_tile( row , static_cast< std::uint32_t >( j ) , static_cast< std::uint32_t >( i ) , 0 , 0 )
402     Обновляет j операцией += с tw
404   Записывает в j значение 0
405   Обновляет i операцией += с th
```

<a id="sym-1658597"></a>

## boost::gil::dynamic_image_writer::dynamic_image_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 426 · function

```
boost::gil::dynamic_image_writer::dynamic_image_writer(const Device & io_dev,const image_write_info<tiff_tag> & info)
```

AST · строки 426–432

```
429 Инициализирует — : parent_t( io_dev , info )
432 Пустое тело функции.
```

<a id="sym-1658598"></a>

## boost::gil::dynamic_image_writer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/write.hpp, строка 435 · function

```
void boost::gil::dynamic_image_writer::apply(const any_image_view<Views...> & views)
```

AST · строки 435–442

```
437 Объявляет — detail::dynamic_io_fnobj< detail::tiff_write_is_supported , parent_t > op( this );
441 Вызывает variant2::visit( op, views )
```

<a id="sym-1658599"></a>

## boost::gil::writer_backend::writer_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/writer_backend.hpp, строка 37 · function

```
boost::gil::writer_backend::writer_backend(const Device & io_dev,const image_write_info<tiff_tag> & info)
```

AST · строки 37–42

```
40 Инициализирует — : _io_dev( io_dev ) , _info( info )
42 Пустое тело функции.
```

<a id="sym-1658600"></a>

## boost::gil::writer_backend::write_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/detail/writer_backend.hpp, строка 47 · function

```
void boost::gil::writer_backend::write_header(const View & view)
```

AST · строки 47–120

```
49 Операция — using pixel_t = typename View::value_type;
52 Операция — using channel_t = typename channel_traits<typename element_type<pixel_t>::type>::value_type;
53 Операция — using color_space_t = typename color_space_type<View>::type;
55 Если (! this->_info._photometric_interpretation_user_defined )
64   Записывает в this->_info._photometric_interpretation значение detail::photometric_interpretation< color_space_t >::value
68 Объявляет — tiff_image_width::type width = (tiff_image_width::type) view.width();
69 Объявляет — tiff_image_height::type height = (tiff_image_height::type) view.height();
71 Вызывает this->_io_dev.template set_property< tiff_image_width >( width )
72 Вызывает this->_io_dev.template set_property< tiff_image_height >( height )
75 Вызывает this->_io_dev.template set_property<tiff_planar_configuration>( this->_info._planar_configuration )
78 Объявляет — tiff_samples_per_pixel::type samples_per_pixel = num_channels< pixel_t >::value;
79 Вызывает this->_io_dev.template set_property<tiff_samples_per_pixel>( samples_per_pixel )
81 Если (mp11::mp_contains<color_space_t, alpha_t>::value)
83   Объявляет — std:: vector <uint16_t> extra_samples {EXTRASAMPLE_ASSOCALPHA};
84   Вызывает this->_io_dev.template set_property<tiff_extra_samples>( extra_samples )
90 Объявляет — tiff_bits_per_sample::type bits_per_sample = detail::unsigned_integral_num_bits< channel_t >::value;
91 Вызывает this->_io_dev.template set_property<tiff_bits_per_sample>( bits_per_sample )
94 Объявляет — tiff_sample_format::type sampl_format = detail::sample_format< channel_t >::value;
95 Вызывает this->_io_dev.template set_property<tiff_sample_format>( sampl_format )
98 Вызывает this->_io_dev.template set_property<tiff_photometric_interpretation>( this->_info._photometric_interpretation )
101 Вызывает this->_io_dev.template set_property<tiff_compression>( this->_info._compression )
104 Вызывает this->_io_dev.template set_property<tiff_orientation>( this->_info._orientation )
107 Вызывает this->_io_dev.template set_property<tiff_rows_per_strip>( this->_io_dev.get_default_strip_size() )
110 Вызывает this->_io_dev.template set_property<tiff_resolution_unit>( this->_info._resolution_unit )
111 Вызывает this->_io_dev.template set_property<tiff_x_resolution>( this->_info._x_resolution )
112 Вызывает this->_io_dev.template set_property<tiff_y_resolution>( this->_info._y_resolution )
118 Если ( 0 != this->_info._icc_profile.size())
119   Вызывает this->_io_dev.template set_property<tiff_icc_profile>( this->_info._icc_profile )
```

<a id="sym-1658601"></a>

## boost::gil::tiff_read_dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 19 · function

```
point_t boost::gil::tiff_read_dimensions(String const & filename)
```

AST · строки 19–24

```
21 Операция — using backend_t = typename get_reader_backend<String, tiff_tag>::type;
22 Объявляет — backend_t backend = read_image_info(filename, tiff_tag());
23 Возвращает { backend._info._width, backend._info._height }
```

<a id="sym-1658602"></a>

## boost::gil::tiff_read_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 35 · function

```
void boost::gil::tiff_read_view(const String & filename,const View & view)
```

AST · строки 35–43

```
39 Вызывает read_view( filename , view , tiff_tag() )
```

<a id="sym-1658603"></a>

## boost::gil::tiff_read_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 54 · function

```
void boost::gil::tiff_read_image(const String & filename,Image & img)
```

AST · строки 54–62

```
58 Вызывает read_image( filename , img , tiff_tag() )
```

<a id="sym-1658604"></a>

## boost::gil::tiff_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 72 · function

```
void boost::gil::tiff_read_and_convert_view(const String & filename,const View & view,CC cc)
```

AST · строки 72–82

```
77 Вызывает read_and_convert_view( filename , view , cc , tiff_tag() )
```

<a id="sym-1658605"></a>

## boost::gil::tiff_read_and_convert_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 91 · function

```
void boost::gil::tiff_read_and_convert_view(const String & filename,const View & view)
```

AST · строки 91–99

```
95 Вызывает read_and_convert_view( filename , view , tiff_tag() )
```

<a id="sym-1658606"></a>

## boost::gil::tiff_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 109 · function

```
void boost::gil::tiff_read_and_convert_image(const String & filename,Image & img,CC cc)
```

AST · строки 109–119

```
114 Вызывает read_and_convert_image( filename , img , cc , tiff_tag() )
```

<a id="sym-1658607"></a>

## boost::gil::tiff_read_and_convert_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 128 · function

```
void boost::gil::tiff_read_and_convert_image(const String filename,Image & img)
```

AST · строки 128–136

```
132 Вызывает read_and_convert_image( filename , img , tiff_tag() )
```

<a id="sym-1658608"></a>

## boost::gil::tiff_write_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/old.hpp, строка 147 · function

```
void boost::gil::tiff_write_view(const String & filename,const View & view)
```

AST · строки 147–155

```
151 Вызывает write_view( filename , view , tiff_tag() )
```

<a id="sym-1658609"></a>

## boost::gil::image_read_info::image_read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/tags.hpp, строка 205 · function

```
boost::gil::image_read_info::image_read_info()
```

AST · строки 205–229

```
206 Инициализирует — : _width( 0 ) , _height( 0 ) , _compression( COMPRESSION_NONE ) , _bits_per_sample( 0 ) , _samples_per_pixel( 0 ) , _sample_format( SAMPLEFORMAT_UINT ) , _planar_configuration( PLANARCONFIG_CONTIG ) , _photometric_interpretation( PHOTOMETRIC_MINISWHITE ) , _is_tiled( false ) , _tile_width ( 0 ) , _tile_length( 0 ) , _x_resolution( 1 ) , _y_resolution( 1 ) , _resolution_unit( tiff_resolution_unit_value:: NONE ) , _icc_profile( )
229 Пустое тело функции.
```

<a id="sym-1658610"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/tags.hpp, строка 273 · function

```
boost::gil::image_read_settings::image_read_settings()
```

AST · строки 273–276

```
274 Инициализирует — : image_read_settings_base() , _directory( tiff_directory::default_value::value )
276 Пустое тело функции.
```

<a id="sym-1658611"></a>

## boost::gil::image_read_settings::image_read_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/tags.hpp, строка 282 · function

```
boost::gil::image_read_settings::image_read_settings(point_t const & top_left,point_t const & dim,const tiff_directory::type & directory=tiff_directory::default_value::value)
```

AST · строки 282–290

```
286 Инициализирует — : image_read_settings_base( top_left , dim ) , _directory( directory )
290 Пустое тело функции.
```

<a id="sym-1658612"></a>

## boost::gil::image_write_info::image_write_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/io/tiff/tags.hpp, строка 303 · function

```
boost::gil::image_write_info::image_write_info()
```

AST · строки 303–317

```
304 Инициализирует — : _photometric_interpretation ( PHOTOMETRIC_MINISBLACK ) , _photometric_interpretation_user_defined( false ) , _compression ( COMPRESSION_NONE ) , _orientation ( ORIENTATION_TOPLEFT ) , _planar_configuration ( PLANARCONFIG_CONTIG ) , _is_tiled ( false ) , _tile_width ( 0 ) , _tile_length ( 0 ) , _x_resolution ( 1 ) , _y_resolution ( 1 ) , _resolution_unit ( tiff_resolution_unit_value::NONE ) , _icc_profile ( )
317 Пустое тело функции.
```

<a id="sym-1658613"></a>

## boost::gil::matrix3x2::matrix3x2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 23 · function

```
boost::gil::matrix3x2::matrix3x2()
```

AST · строки 23–23

```
23 Инициализирует — : a(1), b(0), c(0), d(1), e(0), f(0)
23 Пустое тело функции.
```

<a id="sym-1658614"></a>

## boost::gil::matrix3x2::matrix3x2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 24 · function

```
boost::gil::matrix3x2::matrix3x2(T A,T B,T C,T D,T E,T F)
```

AST · строки 24–24

```
24 Инициализирует — : a(A),b(B),c(C),d(D),e(E),f(F)
24 Пустое тело функции.
```

<a id="sym-1658615"></a>

## boost::gil::matrix3x2::matrix3x2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 25 · function

```
boost::gil::matrix3x2::matrix3x2(const matrix3x2 & mat)
```

AST · строки 25–25

```
25 Инициализирует — : a(mat.a), b(mat.b), c(mat.c), d(mat.d), e(mat.e), f(mat.f)
25 Пустое тело функции.
```

<a id="sym-1658616"></a>

## boost::gil::matrix3x2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 26 · function

```
matrix3x2 & boost::gil::matrix3x2::operator =(const matrix3x2 & m)
```

Границы Ctags · строки 26–26

```
26 Записывает в a значение m.a
26 Записывает в b значение m.b
26 Записывает в c значение m.c
26 Записывает в d значение m.d
26 Записывает в e значение m.e
26 Записывает в f значение m.f
26 Возвращает *this
```

<a id="sym-1658617"></a>

## boost::gil::matrix3x2::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 28 · function

```
matrix3x2 & boost::gil::matrix3x2::operator *=(const matrix3x2 & m)
```

Границы Ctags · строки 28–28

```
28 Записывает в (*this) значение (*this)*m
28 Возвращает *this
```

<a id="sym-1658618"></a>

## boost::gil::matrix3x2::get_rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 30 · function

```
matrix3x2 boost::gil::matrix3x2::get_rotate(T rads)
```

AST · строки 30–30

```
30 Объявляет — T c=std::cos(rads);
30 Объявляет — T s=std::sin(rads);
30 Возвращает matrix3x2(c,s,-s,c,0,0)
```

<a id="sym-1658619"></a>

## boost::gil::matrix3x2::get_translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 31 · function

```
matrix3x2 boost::gil::matrix3x2::get_translate(point<T> const & t)
```

Возвращает результат matrix3x2 с аргументами 1, 0, 0, 1, t.x, t.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает matrix3x2(1, 0, 0, 1, t.x, t.y)
```

<a id="sym-1658620"></a>

## boost::gil::matrix3x2::get_translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 35 · function

```
matrix3x2 boost::gil::matrix3x2::get_translate(T x,T y)
```

Возвращает результат matrix3x2 с аргументами 1 ,0,0,1 ,x, y . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает matrix3x2(1 ,0,0,1 ,x, y )
```

<a id="sym-1658621"></a>

## boost::gil::matrix3x2::get_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 36 · function

```
matrix3x2 boost::gil::matrix3x2::get_scale(point<T> const & s)
```

Возвращает результат matrix3x2 с аргументами s.x, 0, 0, s.y, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает matrix3x2(s.x, 0, 0, s.y, 0, 0)
```

<a id="sym-1658622"></a>

## boost::gil::matrix3x2::get_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 40 · function

```
matrix3x2 boost::gil::matrix3x2::get_scale(T x,T y)
```

Возвращает результат matrix3x2 с аргументами x, 0,0,y, 0 ,0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает matrix3x2(x, 0,0,y, 0 ,0 )
```

<a id="sym-1658623"></a>

## boost::gil::matrix3x2::get_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 41 · function

```
matrix3x2 boost::gil::matrix3x2::get_scale(T s)
```

Возвращает результат matrix3x2 с аргументами s ,0,0,s ,0 ,0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает matrix3x2(s ,0,0,s ,0 ,0 )
```

<a id="sym-1658624"></a>

## boost::gil::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 47 · function

```
BOOST_FORCEINLINE matrix3x2<T> boost::gil::operator *(const matrix3x2<T> & m1,const matrix3x2<T> & m2)
```

AST · строки 47–55

```
48 Возвращает matrix3x2<T>( m1.a * m2.a + m1.b * m2.c, m1.a * m2.b + m1.b * m2.d, m1.c * m2.a + m1.d * m2.c, m1.c * m2.b + m1.d * m2.d, m1.e * m2.a + m1.f * m2.c + m2.e, m1.e * m2.b + m1.f * m2.d + m2.f )
```

<a id="sym-1658625"></a>

## boost::gil::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 59 · function

```
BOOST_FORCEINLINE point<F> boost::gil::operator *(point<T> const & p,matrix3x2<F> const & m)
```

AST · строки 59–62

```
61 Возвращает { m.a*p.x + m.c*p.y + m.e, m.b*p.x + m.d*p.y + m.f }
```

<a id="sym-1658626"></a>

## boost::gil::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 87 · function

```
BOOST_FORCEINLINE point<F> boost::gil::transform(matrix3x2<F> const & mat,point<F2> const & src)
```

AST · строки 87–90

```
89 Возвращает src * mat
```

<a id="sym-1658627"></a>

## boost::gil::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 96 · function

```
boost::gil::matrix3x2<T> boost::gil::inverse(boost::gil::matrix3x2<T> m)
```

AST · строки 96–109

```
98 Объявляет — T const determinant = m.a * m.d - m.b * m.c;
100 Объявляет — boost::gil::matrix3x2<T> res;
101 Записывает в res.a значение m.d / determinant
102 Записывает в res.b значение -m.b / determinant
103 Записывает в res.c значение -m.c / determinant
104 Записывает в res.d значение m.a / determinant
105 Записывает в res.e значение (m.c * m.f - m.d * m.e) / determinant
106 Записывает в res.f значение (m.b * m.e - m.a * m.f) / determinant
108 Возвращает res
```

<a id="sym-1658628"></a>

## boost::gil::center_rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/affine.hpp, строка 120 · function

```
boost::gil::matrix3x2<F> boost::gil::center_rotate(boost::gil::point<T> dims,F rads)
```

AST · строки 120–169

```
122 Объявляет — const F PI = F(3.141592653589793238);
123 Объявляет — const F c_theta = std::abs(std::cos(rads));
124 Объявляет — const F s_theta = std::abs(std::sin(rads));
127 Цикл с условием — while(rads + PI < 0)
129   Записывает в rads значение rads + PI
132 Цикл с условием — while(rads > PI)
134   Записывает в rads значение rads - PI
138 Объявляет — boost::gil::matrix3x2<F> rotate = boost::gil::matrix3x2<F>::get_rotate(rads);
141 Объявляет — boost::gil::matrix3x2<F> translation(0,0,0,0,0,0);
142 Если (rads > 0)
144   Записывает в translation.b значение s_theta
146 Иначе
148   Записывает в translation.c значение s_theta
151 Если (std::abs(rads) > PI/2)
153   Записывает в translation.a значение c_theta
154   Записывает в translation.d значение c_theta
158 Объявляет — boost::gil::matrix3x2<F> translate = boost::gil::matrix3x2<F>::get_translate(-1 * dims * translation);
162 Объявляет — boost::gil::matrix3x2<F> scale = boost::gil::matrix3x2<F>::get_scale( s_theta * dims.y / dims.x + c_theta , s_theta * dims.x / dims.y + c_theta );
168 Возвращает scale * translate * rotate
```

<a id="sym-1658629"></a>

## boost::gil::resample_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 38 · function

```
void boost::gil::resample_pixels(const SrcView & src_view,const DstView & dst_view,const MapFn & dst_to_src,Sampler sampler=Sampler ())
```

AST · строки 38–49

```
40 Объявляет — typename DstView::point_t dst_dims=dst_view.dimensions();
41 Объявляет — typename DstView::point_t dst_p;
43 Цикл — for (dst_p.y=0; dst_p.y<dst_dims.y; ++dst_p.y)
44   Объявляет — typename DstView::x_iterator xit = dst_view.row_begin(dst_p.y);
45   Цикл — for (dst_p.x=0; dst_p.x<dst_dims.x; ++dst_p.x)
46     Вызывает sample(sampler, src_view, transform(dst_to_src, dst_p), xit[dst_p.x])
```

<a id="sym-1658630"></a>

## boost::gil::detail::resample_pixels_fn::resample_pixels_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 62 · function

```
boost::gil::detail::resample_pixels_fn::resample_pixels_fn(const MapFn & dst_to_src,const Sampler & sampler)
```

AST · строки 62–62

```
62 Инициализирует — : _dst_to_src(dst_to_src), _sampler(sampler)
62 Пустое тело функции.
```

<a id="sym-1658631"></a>

## boost::gil::detail::resample_pixels_fn::apply_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 64 · function

```
BOOST_FORCEINLINE void boost::gil::detail::resample_pixels_fn::apply_compatible(const SrcView & src,const DstView & dst) const
```

Передаёт управление resample_pixels с аргументами src, dst, _dst_to_src, _sampler. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает resample_pixels(src, dst, _dst_to_src, _sampler)
```

<a id="sym-1658632"></a>

## boost::gil::resample_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 74 · function

```
void boost::gil::resample_pixels(const any_image_view<Types1...> & src,const V2 & dst,const MapFn & dst_to_src,Sampler sampler=Sampler ())
```

AST · строки 74–80

```
76 Вызывает variant2::visit(std::bind( detail::resample_pixels_fn<Sampler, MapFn>(dst_to_src, sampler), std::placeholders::_1, dst), src)
```

<a id="sym-1658633"></a>

## boost::gil::resample_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 86 · function

```
void boost::gil::resample_pixels(const V1 & src,const any_image_view<Types2...> & dst,const MapFn & dst_to_src,Sampler sampler=Sampler ())
```

AST · строки 86–93

```
88 Объявляет — using namespace std::placeholders;
89 Вызывает variant2::visit(std::bind( detail::resample_pixels_fn<Sampler, MapFn>(dst_to_src, sampler), src, std::placeholders::_1), dst)
```

<a id="sym-1658634"></a>

## boost::gil::resample_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 99 · function

```
void boost::gil::resample_pixels(const any_image_view<SrcTypes...> & src,const any_image_view<DstTypes...> & dst,const MapFn & dst_to_src,Sampler sampler=Sampler ())
```

AST · строки 99–101

```
100 Вызывает variant2::visit(detail::resample_pixels_fn<Sampler,MapFn>(dst_to_src,sampler), src, dst)
```

<a id="sym-1658635"></a>

## boost::gil::resample_subimage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 113 · function

```
void boost::gil::resample_subimage(const SrcMetaView & src,const DstMetaView & dst,double src_min_x,double src_min_y,double src_max_x,double src_max_y,double angle,const Sampler & sampler=Sampler ())
```

AST · строки 113–128

```
117 Объявляет — double src_width = std::max<double>(src_max_x - src_min_x - 1,1);
118 Объявляет — double src_height = std::max<double>(src_max_y - src_min_y - 1,1);
119 Объявляет — double dst_width = std::max<double>((double)(dst.width()-1),1);
120 Объявляет — double dst_height = std::max<double>((double)(dst.height()-1),1);
122 Объявляет — matrix3x2<double> mat = matrix3x2<double>::get_translate(-dst_width/2.0, -dst_height/2.0) * matrix3x2<double>::get_scale(src_width / dst_width, src_height / dst_height)* matrix3x2<double>::get_rotate(-angle)* matrix3x2<double>::get_translate(src_min_x + src_width/2.0, src_min_y + src_height/2.0);
127 Вызывает resample_pixels(src,dst,mat,sampler)
```

<a id="sym-1658636"></a>

## boost::gil::resize_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/resample.hpp, строка 137 · function

```
void boost::gil::resize_view(const SrcMetaView & src,const DstMetaView & dst,const Sampler & sampler=Sampler ())
```

AST · строки 137–139

```
138 Вызывает resample_subimage(src,dst,0.0,0.0,(double)src.width(),(double)src.height(),0.0,sampler)
```

<a id="sym-1658637"></a>

## boost::gil::sample

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 40 · function

```
bool boost::gil::sample(nearest_neighbor_sampler,SrcView const & src,point<F> const & p,DstP & result)
```

AST · строки 40–49

```
42 Объявляет — typename SrcView::point_t center(iround(p));
43 Если (center.x >= 0 && center.y >= 0 && center.x < src.width() && center.y < src.height())
45   Записывает в result значение src(center.x,center.y)
46   Возвращает true
48 Возвращает false
```

<a id="sym-1658638"></a>

## boost::gil::cast_channel_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 53 · function

```
void boost::gil::cast_channel_fn::operator ()(const SrcChannel & src,DstChannel & dst)
```

AST · строки 53–56

```
54 Операция — using dst_value_t = typename channel_traits<DstChannel>::value_type;
55 Записывает в dst значение dst_value_t(src)
```

<a id="sym-1658639"></a>

## boost::gil::cast_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 60 · function

```
void boost::gil::cast_pixel(const SrcPixel & src,DstPixel & dst)
```

AST · строки 60–62

```
61 Вызывает static_for_each(src,dst,cast_channel_fn())
```

<a id="sym-1658640"></a>

## boost::gil::detail::add_dst_mul_src_channel::add_dst_mul_src_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 69 · function

```
boost::gil::detail::add_dst_mul_src_channel::add_dst_mul_src_channel(Weight w)
```

AST · строки 69–69

```
69 Инициализирует — : _w(w)
69 Пустое тело функции.
```

<a id="sym-1658641"></a>

## boost::gil::detail::add_dst_mul_src_channel::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 72 · function

```
void boost::gil::detail::add_dst_mul_src_channel::operator ()(const SrcChannel & src,DstChannel & dst) const
```

AST · строки 72–74

```
73 Обновляет dst операцией += с DstChannel(src*_w)
```

<a id="sym-1658642"></a>

## boost::gil::detail::add_dst_mul_src::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 80 · function

```
void boost::gil::detail::add_dst_mul_src::operator ()(const SrcP & src,Weight weight,DstP & dst) const
```

AST · строки 80–87

```
81 Вызывает static_for_each(src,dst, add_dst_mul_src_channel<Weight>(weight))
```

<a id="sym-1658643"></a>

## boost::gil::sample

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/numeric/sampler.hpp, строка 97 · function

```
bool boost::gil::sample(bilinear_sampler,SrcView const & src,point<F> const & p,DstP & result)
```

AST · строки 97–185

```
99 Операция — using SrcP = typename SrcView::value_type;
100 Объявляет — point_t p0(ifloor(p.x), ifloor(p.y));
101 Объявляет — point<F> frac(p.x-p0.x, p.y-p0.y);
103 Если (p0.x < -1 || p0.y < -1 || p0.x>=src.width() || p0.y>=src.height())
105   Возвращает false
108 Объявляет — pixel<F,devicen_layout_t<num_channels<SrcView>::value> > mp(0);
109 Объявляет — typename SrcView::xy_locator loc=src.xy_at(p0.x,p0.y);
111 Если (p0.x == -1)
113   Если (p0.y == -1)
116     Операция — ++loc.y()
117     Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], 1 ,mp)
119   Иначе
119     Если (p0.y+1<src.height())
122       Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], (1-frac.y),mp)
123       Операция — ++loc.y()
124       Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], frac.y ,mp)
126     Иначе
129       Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], 1 ,mp)
132 Иначе
132   Если (p0.x+1<src.width())
134     Если (p0.y == -1)
137       Операция — ++loc.y()
138       Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, (1-frac.x) ,mp)
139       Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], frac.x ,mp)
141     Иначе
141       Если (p0.y+1<src.height())
144         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, (1-frac.x)*(1-frac.y),mp)
145         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], frac.x *(1-frac.y),mp)
146         Операция — ++loc.y()
147         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, (1-frac.x)* frac.y ,mp)
148         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], frac.x * frac.y ,mp)
150       Иначе
153         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, (1-frac.x) ,mp)
154         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(loc.x()[1], frac.x ,mp)
157   Иначе
159     Если (p0.y == -1)
162       Операция — ++loc.y()
163       Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, 1 ,mp)
165     Иначе
165       Если (p0.y+1<src.height())
168         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, (1-frac.y),mp)
169         Операция — ++loc.y()
170         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, frac.y ,mp)
172       Иначе
175         Вызывает detail::add_dst_mul_src<SrcP,F,pixel<F,devicen_layout_t<num_channels<SrcView>::value> > >()(*loc, 1 ,mp)
180 Объявляет — SrcP src_result;
181 Вызывает cast_pixel(mp,src_result)
183 Вызывает color_convert(src_result, result)
184 Возвращает true
```

<a id="sym-1658644"></a>

## boost::gil::detail::apply_rasterizer_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/apply_rasterizer.hpp, строка 11 · prototype

```
void boost::gil::detail::apply_rasterizer_op::operator ()(View const & view,Rasterizer const & rasterizer,Pixel const & pixel)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1659.md#sym-1658655) · [вариант 2](symbols-1659.md#sym-1658660) · [вариант 3](symbols-1659.md#sym-1658664)

<a id="sym-1658645"></a>

## boost::gil::apply_rasterizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/apply_rasterizer.hpp, строка 18 · function

```
void boost::gil::apply_rasterizer(View const & view,Rasterizer const & rasterizer,Pixel const & pixel)
```

AST · строки 18–24

```
21 Операция — using tag_t = typename Rasterizer::type;
22 Вызывает detail::apply_rasterizer_op<View, Rasterizer, Pixel, tag_t>{}( view, rasterizer, pixel)
```

<a id="sym-1658646"></a>

## boost::gil::trigonometric_circle_rasterizer::trigonometric_circle_rasterizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 45 · function

```
boost::gil::trigonometric_circle_rasterizer::trigonometric_circle_rasterizer(point_t center_point,std::ptrdiff_t circle_radius)
```

AST · строки 45–47

```
46 Инициализирует — : center(center_point), radius(circle_radius)
47 Пустое тело функции.
```

<a id="sym-1658647"></a>

## boost::gil::trigonometric_circle_rasterizer::minimum_angle_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 53 · function

```
double boost::gil::trigonometric_circle_rasterizer::minimum_angle_step() const
```

AST · строки 53–57

```
55 Объявляет — const auto diameter = radius * 2 - 1;
56 Возвращает std::atan2(1.0, diameter)
```

<a id="sym-1658648"></a>

## boost::gil::trigonometric_circle_rasterizer::point_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 60 · function

```
std::ptrdiff_t boost::gil::trigonometric_circle_rasterizer::point_count() const
```

AST · строки 60–64

```
62 Возвращает 8 * static_cast<std::ptrdiff_t>( std::round(detail::pi / 4 / minimum_angle_step()) + 1)
```

<a id="sym-1658649"></a>

## boost::gil::trigonometric_circle_rasterizer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 68 · function

```
void boost::gil::trigonometric_circle_rasterizer::operator ()(OutputIterator d_first) const
```

AST · строки 68–90

```
70 Объявляет — const double minimum_angle_step = std::atan2(1.0, radius);
71 Объявляет — auto translate_mirror_points = [this, &d_first](point_t p) { *d_first++ = point_t{center.x + p.x, center.y + p.y}; *d_first++ = point_t{center.x + p.x, center.y - p.y}; *d_first++ = point_t{center.x - p.x, center.y + p.y}; *d_first++ = point_t{center.x - p.x, center.y - p.y}; *d_first++ = point_t{center.x + p.y, center.y + p.x}; *d_first++ = point_t{center.x + p.y, center.y - p.x}; *d_first++ = point_t{center.x - p.y, center.y + p.x}; *d_first++ = point_t{center.x - p.y, center.y - p.x}; };
81 Объявляет — const std::ptrdiff_t iteration_count = point_count() / 8;
82 Объявляет — double angle = 0;
84 Цикл — for (std::ptrdiff_t i = 0; i < iteration_count; ++i, angle += minimum_angle_step)
86   Объявляет — std::ptrdiff_t x = static_cast<std::ptrdiff_t>(std::round(radius * std::cos(angle)));
87   Объявляет — std::ptrdiff_t y = static_cast<std::ptrdiff_t>(std::round(radius * std::sin(angle)));
88   Вызывает translate_mirror_points({x, y})
```

<a id="sym-1658650"></a>

## boost::gil::trigonometric_circle_rasterizer::operator ()::__anon4b4a90870102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 71 · function

```
boost::gil::trigonometric_circle_rasterizer::operator ()::__anon4b4a90870102(point_t p)
```

Лямбда AST · строки 71–80

```
71 Захват лямбды — [this, &d_first]
72 Записывает в *d_first++ значение point_t{center.x + p.x, center.y + p.y}
73 Записывает в *d_first++ значение point_t{center.x + p.x, center.y - p.y}
74 Записывает в *d_first++ значение point_t{center.x - p.x, center.y + p.y}
75 Записывает в *d_first++ значение point_t{center.x - p.x, center.y - p.y}
76 Записывает в *d_first++ значение point_t{center.x + p.y, center.y + p.x}
77 Записывает в *d_first++ значение point_t{center.x + p.y, center.y - p.x}
78 Записывает в *d_first++ значение point_t{center.x - p.y, center.y + p.x}
79 Записывает в *d_first++ значение point_t{center.x - p.y, center.y - p.x}
```

<a id="sym-1658651"></a>

## boost::gil::midpoint_circle_rasterizer::midpoint_circle_rasterizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 110 · function

```
boost::gil::midpoint_circle_rasterizer::midpoint_circle_rasterizer(point_t center_point,std::ptrdiff_t circle_radius)
```

AST · строки 110–112

```
111 Инициализирует — : center(center_point), radius(circle_radius)
112 Пустое тело функции.
```

<a id="sym-1658652"></a>

## boost::gil::midpoint_circle_rasterizer::point_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 115 · function

```
std::ptrdiff_t boost::gil::midpoint_circle_rasterizer::point_count() const
```

AST · строки 115–122

```
120 Возвращает 8 * static_cast<std::ptrdiff_t>( std::round(radius * std::cos(boost::gil::detail::pi / 4)) + 1)
```

<a id="sym-1658653"></a>

## boost::gil::midpoint_circle_rasterizer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 126 · function

```
void boost::gil::midpoint_circle_rasterizer::operator ()(OutputIterator d_first) const
```

AST · строки 126–151

```
128 Объявляет — auto translate_mirror_points = [this, &d_first](point_t p) { *d_first++ = point_t{center.x + p.x, center.y + p.y}; *d_first++ = point_t{center.x + p.x, center.y - p.y}; *d_first++ = point_t{center.x - p.x, center.y + p.y}; *d_first++ = point_t{center.x - p.x, center.y - p.y}; *d_first++ = point_t{center.x + p.y, center.y + p.x}; *d_first++ = point_t{center.x + p.y, center.y - p.x}; *d_first++ = point_t{center.x - p.y, center.y + p.x}; *d_first++ = point_t{center.x - p.y, center.y - p.x}; };
138 Объявляет — std::ptrdiff_t iteration_distance = point_count() / 8;
139 Объявляет — std::ptrdiff_t y_current = radius;
140 Объявляет — std::ptrdiff_t r_squared = radius * radius;
141 Вызывает translate_mirror_points({0, y_current})
142 Цикл — for (std::ptrdiff_t x = 1; x < iteration_distance; ++x)
144   Объявляет — std::ptrdiff_t midpoint = x * x + y_current * y_current - y_current - r_squared;
145   Если (midpoint > 0)
147     Операция — --y_current
149   Вызывает translate_mirror_points({x, y_current})
```

<a id="sym-1658654"></a>

## boost::gil::midpoint_circle_rasterizer::operator ()::__anon4b4a90870202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 128 · function

```
boost::gil::midpoint_circle_rasterizer::operator ()::__anon4b4a90870202(point_t p)
```

Лямбда AST · строки 128–137

```
128 Захват лямбды — [this, &d_first]
129 Записывает в *d_first++ значение point_t{center.x + p.x, center.y + p.y}
130 Записывает в *d_first++ значение point_t{center.x + p.x, center.y - p.y}
131 Записывает в *d_first++ значение point_t{center.x - p.x, center.y + p.y}
132 Записывает в *d_first++ значение point_t{center.x - p.x, center.y - p.y}
133 Записывает в *d_first++ значение point_t{center.x + p.y, center.y + p.x}
134 Записывает в *d_first++ значение point_t{center.x + p.y, center.y - p.x}
135 Записывает в *d_first++ значение point_t{center.x - p.y, center.y + p.x}
136 Записывает в *d_first++ значение point_t{center.x - p.y, center.y - p.x}
```

<a id="sym-1658655"></a>

## boost::gil::detail::apply_rasterizer_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/circle.hpp, строка 162 · function

```
void boost::gil::detail::apply_rasterizer_op::operator ()(View const & view,Rasterizer const & rasterizer,Pixel const & pixel)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_GIL_EXTENSION_RASTERIZATION_CIRCLE_HPP
```

AST · строки 162–172

```
165 Объявляет — std::vector<point_t> trajectory(rasterizer.point_count());
166 Вызывает rasterizer(std::begin(trajectory))
168 Перебор — for (auto const& point : trajectory)
170   Записывает в view(point) значение pixel
```

<a id="sym-1658656"></a>

## boost::gil::midpoint_ellipse_rasterizer::midpoint_ellipse_rasterizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/ellipse.hpp, строка 40 · function

```
boost::gil::midpoint_ellipse_rasterizer::midpoint_ellipse_rasterizer(point<unsigned int> center_point,point<unsigned int> semi_axes_values)
```

AST · строки 40–44

```
42 Инициализирует — : center(center_point) , semi_axes(semi_axes_values)
44 Пустое тело функции.
```

<a id="sym-1658657"></a>

## boost::gil::midpoint_ellipse_rasterizer::obtain_trajectory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/ellipse.hpp, строка 48 · function

```
std::vector<point_t> boost::gil::midpoint_ellipse_rasterizer::obtain_trajectory() const
```

AST · строки 48–110

```
56 Объявляет — std::vector<point_t> trajectory_points;
57 Объявляет — std::ptrdiff_t x = semi_axes[0], y = 0;
62 Объявляет — long long int const t1 = semi_axes[0] * semi_axes[0];
63 Объявляет — long long int const t4 = semi_axes[1] * semi_axes[1];
64 Объявляет — long long int t2, t3, t5, t6, t8, t9;
65 Операция — t2 = 2 * t1, t3 = 2 * t2
66 Операция — t5 = 2 * t4, t6 = 2 * t5
67 Объявляет — long long int const t7 = semi_axes[0] * t5;
68 Операция — t8 = 2 * t7, t9 = 0
72 Объявляет — long long int d1, d2;
73 Операция — d1 = t2 - t7 + t4 / 2, d2 = t1 / 2 - t8 + t5
75 Цикл с условием — while (d2 < 0)
77   Вызывает trajectory_points.push_back({x, y})
78   Обновляет y операцией += с 1
79   Обновляет t9 операцией += с t3
80   Если (d1 < 0)
82     Обновляет d1 операцией += с t9 + t2
83     Обновляет d2 операцией += с t9
85   Иначе
87     Обновляет x операцией -= с 1
88     Обновляет t8 операцией -= с t6
89     Обновляет d1 операцией += с t9 + t2 - t8
90     Обновляет d2 операцией += с t5 + t9 - t8
93 Цикл с условием — while (x >= 0)
95   Вызывает trajectory_points.push_back({x, y})
96   Обновляет x операцией -= с 1
97   Обновляет t8 операцией -= с t6
98   Если (d2 < 0)
100     Обновляет y операцией += с 1
101     Обновляет t9 операцией += с t3
102     Обновляет d2 операцией += с t5 + t9 - t8
104   Иначе
106     Обновляет d2 операцией += с t5 - t8
109 Возвращает trajectory_points
```

<a id="sym-1658658"></a>

## boost::gil::midpoint_ellipse_rasterizer::draw_curve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/ellipse.hpp, строка 122 · function

```
void boost::gil::midpoint_ellipse_rasterizer::draw_curve(View & view,Pixel const & pixel,std::vector<point_t> const & trajectory_points) const
```

AST · строки 122–175

```
125 Операция — using pixel_t = typename View::value_type;
126 Если (!pixels_are_compatible<pixel_t, Pixel>())
128   Выбрасывает исключение — throw std::runtime_error("Pixel type of the given image is not compatible to the " "type of the provided pixel.");
133 Объявляет — point<unsigned int> center2(center);
134 Операция — --center2[0], --center2[1]
135 Перебор — for (point_t pnt : trajectory_points)
137   Объявляет — std::array<std::ptrdiff_t, 4> co_ords = {center2[0] + pnt[0], center2[0] - pnt[0], center2[1] + pnt[1], center2[1] - pnt[1] };
140   Объявляет — bool validity[4]{};
141   Если (co_ords[0] < view.width())
143     Записывает в validity[0] значение true
145   Если (co_ords[1] >= 0 && co_ords[1] < view.width())
147     Записывает в validity[1] значение true
149   Если (co_ords[2] < view.height())
151     Записывает в validity[2] значение true
153   Если (co_ords[3] >= 0 && co_ords[3] < view.height())
155     Записывает в validity[3] значение true
158   Если (validity[0] && validity[2])
160     Записывает в view(co_ords[0], co_ords[2]) значение pixel
162   Если (validity[1] && validity[2])
164     Записывает в view(co_ords[1], co_ords[2]) значение pixel
166   Если (validity[1] && validity[3])
168     Записывает в view(co_ords[1], co_ords[3]) значение pixel
170   Если (validity[0] && validity[3])
172     Записывает в view(co_ords[0], co_ords[3]) значение pixel
```

<a id="sym-1658659"></a>

## boost::gil::midpoint_ellipse_rasterizer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/ellipse.hpp, строка 184 · function

```
void boost::gil::midpoint_ellipse_rasterizer::operator ()(View & view,Pixel const & pixel) const
```

AST · строки 184–187

```
186 Вызывает draw_curve(view, pixel, obtain_trajectory())
```

<a id="sym-1658660"></a>

## boost::gil::detail::apply_rasterizer_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/ellipse.hpp, строка 198 · function

```
void boost::gil::detail::apply_rasterizer_op::operator ()(View const & view,Rasterizer const & rasterizer,Pixel const & pixel)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_GIL_EXTENSION_RASTERIZATION_ELLIPSE_HPP
```

Передаёт управление rasterizer с аргументами view, pixel. Сам вызов записан как отдельная инструкция.

AST · строки 198–202

```
201 Вызывает rasterizer(view, pixel)
```

<a id="sym-1658661"></a>

## boost::gil::bresenham_line_rasterizer::bresenham_line_rasterizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/line.hpp, строка 50 · function

```
boost::gil::bresenham_line_rasterizer::bresenham_line_rasterizer(point_t start,point_t end)
```

AST · строки 50–52

```
51 Инициализирует — : start_point(start), end_point(end)
52 Пустое тело функции.
```

<a id="sym-1658662"></a>

## boost::gil::bresenham_line_rasterizer::point_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/line.hpp, строка 54 · function

```
std::ptrdiff_t boost::gil::bresenham_line_rasterizer::point_count() const
```

AST · строки 54–59

```
56 Объявляет — const auto abs_width = std::abs(end_point.x - start_point.x) + 1;
57 Объявляет — const auto abs_height = std::abs(end_point.y - start_point.y) + 1;
58 Возвращает abs_width > abs_height ? abs_width : abs_height
```

<a id="sym-1658663"></a>

## boost::gil::bresenham_line_rasterizer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/line.hpp, строка 62 · function

```
void boost::gil::bresenham_line_rasterizer::operator ()(OutputIterator d_first) const
```

AST · строки 62–104

```
65 Объявляет — point_t start = start_point;
66 Объявляет — point_t end = end_point;
68 Если (start == end)
72   Записывает в *d_first значение start
73   Завершает вызов без значения
76 Объявляет — auto width = std::abs(end.x - start.x) + 1;
77 Объявляет — auto height = std::abs(end.y - start.y) + 1;
78 Объявляет — bool const needs_flip = width < height;
79 Если (needs_flip)
82   Вызывает std::swap(width, height)
83   Вызывает std::swap(start.x, start.y)
84   Вызывает std::swap(end.x, end.y)
86 Объявляет — std::ptrdiff_t const x_increment = end.x >= start.x ? 1 : -1;
87 Объявляет — std::ptrdiff_t const y_increment = end.y >= start.y ? 1 : -1;
88 Объявляет — double const slope = height == 1 ? 0 : static_cast<double>(height) / static_cast<double>(width);
90 Объявляет — std::ptrdiff_t y = start.y;
91 Объявляет — double error_term = 0;
92 Цикл — for (std::ptrdiff_t x = start.x; x != end.x; x += x_increment)
95   Записывает в *d_first++ значение needs_flip ? point_t{y, x} : point_t{x, y}
96   Обновляет error_term операцией += с slope
97   Если (error_term >= 0.5)
99     Операция — --error_term
100     Обновляет y операцией += с y_increment
103 Записывает в *d_first++ значение needs_flip ? point_t{end.y, end.x} : end
```

<a id="sym-1658664"></a>

## boost::gil::detail::apply_rasterizer_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/rasterization/line.hpp, строка 115 · function

```
void boost::gil::detail::apply_rasterizer_op::operator ()(View const & view,Rasterizer const & rasterizer,Pixel const & pixel)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_GIL_EXTENSION_RASTERIZATION_LINE_HPP
```

AST · строки 115–125

```
118 Объявляет — std::vector<point_t> trajectory(rasterizer.point_count());
119 Вызывает rasterizer(std::begin(trajectory))
121 Перебор — for (auto const& point : trajectory)
123   Записывает в view(point) значение pixel
```

<a id="sym-1658665"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_converters/gray_to_rgba.hpp, строка 20 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 20–31

```
22 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type<P2, red_t >::type>(get_color(src,gray_color_t()))
24 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type<P2, green_t>::type>(get_color(src,gray_color_t()))
26 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type<P2, blue_t >::type>(get_color(src,gray_color_t()))
29 Операция — using channel_t = typename channel_type<P2>::type;
30 Записывает в get_color(dst,alpha_t()) значение channel_traits< channel_t >::max_value()
```

<a id="sym-1658666"></a>

## boost::gil::detail::rgb_to_luminance_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_converters/rgb_to_luminance.hpp, строка 20 · function

```
GrayChannelValue boost::gil::detail::rgb_to_luminance_fn::operator ()(const double & red,const double & green,const double & blue) const
```

AST · строки 20–25

```
24 Возвращает channel_convert<GrayChannelValue>( red * 0.30 + green * 0.59 + blue * 0.11 )
```

<a id="sym-1658667"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/cmyka.hpp, строка 51 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 51–59

```
52 Операция — using T1 = typename channel_type<P1>::type;
53 Вызывает default_color_converter_impl<cmyk_t,rgba_t>()( pixel<T1,cmyk_layout_t>(get_color(src,cyan_t()), get_color(src,magenta_t()), get_color(src,yellow_t()), get_color(src,black_t())) ,dst)
```

<a id="sym-1658668"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/cmyka.hpp, строка 67 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 67–69

```
68 Вызывает static_for_each(src,dst,default_channel_converter())
```

<a id="sym-1658669"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/gray_alpha.hpp, строка 45 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 45–54

```
46 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type<P2, red_t>::type>(get_color(src,gray_color_t()))
48 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type<P2, green_t>::type>(get_color(src,gray_color_t()))
50 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type<P2, blue_t>::type>(get_color(src,gray_color_t()))
52 Записывает в get_color(dst,alpha_t()) значение channel_convert<typename color_element_type<P2, alpha_t>::type>(get_color(src,alpha_t()))
```

<a id="sym-1658670"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/gray_alpha.hpp, строка 61 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 61–74

```
62 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type<P2, red_t>::type>( channel_multiply(get_color(src,gray_color_t()),get_color(src,alpha_t()) ) )
66 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type<P2, green_t>::type>( channel_multiply(get_color(src,gray_color_t()),get_color(src,alpha_t()) ) )
70 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type<P2, blue_t>::type>( channel_multiply(get_color(src,gray_color_t()),get_color(src,alpha_t()) ) )
```

<a id="sym-1658671"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/gray_alpha.hpp, строка 81 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 81–86

```
82 Записывает в get_color(dst,gray_color_t()) значение channel_convert<typename color_element_type<P2, gray_color_t>::type>( channel_multiply(get_color(src,gray_color_t()),get_color(src,alpha_t()) ) )
```

<a id="sym-1658672"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/hsl.hpp, строка 50 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 50–132

```
52 Объявляет — using namespace hsl_color_space;
55 Объявляет — float32_t temp_red = channel_convert<float32_t>( get_color( src, red_t() ));
56 Объявляет — float32_t temp_green = channel_convert<float32_t>( get_color( src, green_t() ));
57 Объявляет — float32_t temp_blue = channel_convert<float32_t>( get_color( src, blue_t() ));
59 Объявляет — float32_t hue, saturation, lightness;
61 Объявляет — float32_t min_color = (std::min)( temp_red, (std::min)( temp_green, temp_blue ));
62 Объявляет — float32_t max_color = (std::max)( temp_red, (std::max)( temp_green, temp_blue ));
64 Если ( std::abs( min_color - max_color ) < 0.001 )
68   Записывает в hue значение 0.f
69   Записывает в saturation значение 0.f
72   Записывает в lightness значение temp_red
74 Иначе
77   Объявляет — float32_t diff = max_color - min_color;
78   Объявляет — float32_t sum = max_color + min_color;
82   Записывает в lightness значение ( min_color + max_color ) / 2.f
86   Если ( lightness < 0.5f )
88     Записывает в saturation значение diff / ( sum )
90   Иначе
92     Записывает в saturation значение diff / ( 2.f - sum )
97   Если ( std::abs( max_color - temp_red ) < 0.0001f )
100     Записывает в hue значение ( temp_green - temp_blue ) / diff
104   Иначе
104     Если ( std::abs( max_color - temp_green) < 0.0001f )
108       Записывает в hue значение 2.f + ( temp_blue - temp_red ) / diff
113     Иначе
116       Записывает в hue значение 4.f + ( temp_red - temp_green ) / diff
121   Обновляет hue операцией /= с 6.f
123   Если ( hue < 0.f )
125     Обновляет hue операцией += с 1.f
129 Записывает в get_color( dst,hue_t() ) значение hue
130 Записывает в get_color( dst,saturation_t() ) значение saturation
131 Записывает в get_color( dst,lightness_t() ) значение lightness
```

<a id="sym-1658673"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/hsl.hpp, строка 141 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 141–254

```
143 Объявляет — using namespace hsl_color_space;
145 Объявляет — float32_t red, green, blue;
147 Если ( std::abs( get_color( src, saturation_t() )) < 0.0001 )
150   Записывает в red значение get_color( src, lightness_t() )
151   Записывает в green значение get_color( src, lightness_t() )
152   Записывает в blue значение get_color( src, lightness_t() )
154 Иначе
156   Объявляет — float temp1, temp2;
157   Объявляет — float tempr, tempg, tempb;
160   Если ( get_color( src, lightness_t() ) < 0.5 )
162     Записывает в temp2 значение get_color( src, lightness_t() ) * ( 1.f + get_color( src, saturation_t() ) )
165   Иначе
167     Записывает в temp2 значение ( get_color( src, lightness_t() ) + get_color( src, saturation_t() )) - ( get_color( src, lightness_t() ) * get_color( src, saturation_t() ))
171   Записывает в temp1 значение 2.f * get_color( src, lightness_t() ) - temp2
175   Записывает в tempr значение get_color( src, hue_t() ) + 1.f / 3.f
177   Если ( tempr > 1.f )
179     Операция — tempr--
182   Записывает в tempg значение get_color( src, hue_t() )
183   Записывает в tempb значение get_color( src, hue_t() ) - 1.f / 3.f
185   Если ( tempb < 0.f )
187     Операция — tempb++
191   Если ( tempr < 1.f / 6.f )
193     Записывает в red значение temp1 + ( temp2 - temp1 ) * 6.f * tempr
195   Иначе
195     Если ( tempr < 0.5f )
197       Записывает в red значение temp2
199     Иначе
199       Если ( tempr < 2.f / 3.f )
201         Записывает в red значение temp1 + (temp2 - temp1) * (( 2.f / 3.f ) - tempr) * 6.f
204       Иначе
206         Записывает в red значение temp1
210   Если ( tempg < 1.f / 6.f )
212     Записывает в green значение temp1 + ( temp2 - temp1 ) * 6.f * tempg
214   Иначе
214     Если ( tempg < 0.5f )
216       Записывает в green значение temp2
218     Иначе
218       Если ( tempg < 2.f / 3.f )
220         Записывает в green значение temp1 + ( temp2 - temp1 ) * (( 2.f / 3.f ) - tempg) * 6.f
223       Иначе
225         Записывает в green значение temp1
229   Если ( tempb < 1.f / 6.f )
231     Записывает в blue значение temp1 + (temp2 - temp1) * 6.f * tempb
233   Иначе
233     Если ( tempb < 0.5f )
235       Записывает в blue значение temp2
237     Иначе
237       Если ( tempb < 2.f / 3.f )
239         Записывает в blue значение temp1 + (temp2 - temp1) * (( 2.f / 3.f ) - tempb) * 6.f
242       Иначе
244         Записывает в blue значение temp1
248 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type< P2, red_t >::type>( red )
250 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type< P2, green_t >::type>( green )
252 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type< P2, blue_t >::type>( blue )
```

<a id="sym-1658674"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/hsv.hpp, строка 52 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 52–115

```
54 Объявляет — using namespace hsv_color_space;
57 Объявляет — float32_t temp_red = channel_convert<float32_t>( get_color( src, red_t() ));
58 Объявляет — float32_t temp_green = channel_convert<float32_t>( get_color( src, green_t() ));
59 Объявляет — float32_t temp_blue = channel_convert<float32_t>( get_color( src, blue_t() ));
61 Объявляет — float32_t hue, saturation, value;
63 Объявляет — float32_t min_color = (std::min)( temp_red, (std::min)( temp_green, temp_blue ));
64 Объявляет — float32_t max_color = (std::max)( temp_red, (std::max)( temp_green, temp_blue ));
66 Записывает в value значение max_color
68 Объявляет — float32_t diff = max_color - min_color;
70 Если ( max_color < 0.0001f )
72   Записывает в saturation значение 0.f
74 Иначе
76   Записывает в saturation значение diff / max_color
80 Если ( saturation < 0.0001f )
83   Записывает в hue значение 0.f
85 Иначе
87   Если ( (std::abs)( temp_red - max_color ) < 0.0001f )
89     Записывает в hue значение ( temp_green - temp_blue ) / diff
92   Иначе
92     Если ( temp_green >= max_color )
94       Записывает в hue значение 2.f + ( temp_blue - temp_red ) / diff
97     Иначе
99       Записывает в hue значение 4.f + ( temp_red - temp_green ) / diff
104   Обновляет hue операцией /= с 6.f
106   Если ( hue < 0.f )
108     Операция — hue++
112 Записывает в get_color( dst, hue_t() ) значение hue
113 Записывает в get_color( dst, saturation_t() ) значение saturation
114 Записывает в get_color( dst, value_t() ) значение value
```

<a id="sym-1658675"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/hsv.hpp, строка 124 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 124–225

```
126 Объявляет — using namespace hsv_color_space;
128 Объявляет — float32_t red, green, blue;
131 Если (std::abs(get_color(src, saturation_t())) < 0.0001f)
134   Записывает в red значение get_color( src, value_t() )
135   Записывает в green значение get_color( src, value_t() )
136   Записывает в blue значение get_color( src, value_t() )
138 Иначе
140   Объявляет — float32_t frac, p, q, t, h;
141   Объявляет — uint32_t i;
144   Записывает в h значение get_color( src, hue_t() )
145   Обновляет h операцией *= с 6.f
147   Записывает в i значение static_cast<uint32_t>(floor(h))
149   Записывает в frac значение h - i
151   Записывает в p значение get_color( src, value_t() ) * ( 1.f - get_color( src, saturation_t() ))
154   Записывает в q значение get_color( src, value_t() ) * ( 1.f - ( get_color( src, saturation_t() ) * frac ))
157   Записывает в t значение get_color( src, value_t() ) * ( 1.f - ( get_color( src, saturation_t() ) * ( 1.f - frac )))
160   Выбор ветви — switch( i )
162     Ветка 0
164       Записывает в red значение get_color( src, value_t() )
165       Записывает в green значение t
166       Записывает в blue значение p
168       Выходит из ближайшего цикла или switch — break;
171     Ветка 1
173       Записывает в red значение q
174       Записывает в green значение get_color( src, value_t() )
175       Записывает в blue значение p
177       Выходит из ближайшего цикла или switch — break;
180     Ветка 2
182       Записывает в red значение p
183       Записывает в green значение get_color( src, value_t() )
184       Записывает в blue значение t
186       Выходит из ближайшего цикла или switch — break;
189     Ветка 3
191       Записывает в red значение p
192       Записывает в green значение q
193       Записывает в blue значение get_color( src, value_t() )
195       Выходит из ближайшего цикла или switch — break;
198     Ветка 4
200       Записывает в red значение t
201       Записывает в green значение p
202       Записывает в blue значение get_color( src, value_t() )
204       Выходит из ближайшего цикла или switch — break;
207     Ветка 5
209       Записывает в red значение get_color( src, value_t() )
210       Записывает в green значение p
211       Записывает в blue значение q
213       Выходит из ближайшего цикла или switch — break;
219 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type< P2, red_t >::type>( red )
221 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type< P2, green_t >::type>( green )
223 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type< P2, blue_t >::type>( blue )
```

<a id="sym-1658676"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/lab.hpp, строка 51 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 51–69

```
53 Объявляет — using namespace lab_color_space;
54 Объявляет — using namespace xyz_color_space;
56 Объявляет — float32_t p = ((get_color(src, luminance_t()) + 16.f)/116.f);
58 Записывает в get_color(dst, y_t()) значение 1.f * powf(p, 3.f)
61 Записывает в get_color(dst, x_t()) значение 0.95047f * powf((p + (get_color(src, a_color_opponent_t())/500.f) ), 3.f)
65 Записывает в get_color(dst, z_t()) значение 1.08883f * powf((p - (get_color(src, b_color_opponent_t())/200.f) ), 3.f)
```

<a id="sym-1658677"></a>

## boost::gil::default_color_converter_impl::forward_companding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/lab.hpp, строка 81 · function

```
BOOST_FORCEINLINE float32_t boost::gil::default_color_converter_impl::forward_companding(float32_t value) const
```

AST · строки 81–91

```
83 Если (value > 216.f/24389.f)
85   Возвращает powf(value, 1.f/3.f)
87 Иначе
89   Возвращает ((24389.f/27.f * value + 16.f)/116.f)
```

<a id="sym-1658678"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/lab.hpp, строка 95 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 95–133

```
97 Объявляет — using namespace lab_color_space;
99 Объявляет — float32_t f_y = forward_companding( channel_convert<float32_t>( get_color(src, xyz_color_space::y_t()) ) // / 1.f );
107 Объявляет — float32_t f_x = forward_companding( channel_convert<float32_t>( get_color(src, xyz_color_space::x_t()) ) * (1.f / 0.95047f) // if the compiler is smart, it should // precalculate this, no? );
116 Объявляет — float32_t f_z = forward_companding( channel_convert<float32_t>( get_color(src, xyz_color_space::z_t()) ) * (1.f / 1.08883f) // if the compiler is smart, it should // precalculate this, no? );
125 Записывает в get_color(dst, luminance_t()) значение 116.f * f_y - 16.f
128 Записывает в get_color(dst, a_color_opponent_t()) значение 500.f * (f_x - f_y)
131 Записывает в get_color(dst, b_color_opponent_t()) значение 200.f * (f_y - f_z)
```

<a id="sym-1658679"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/lab.hpp, строка 143 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 143–150

```
145 Объявляет — using namespace lab_color_space;
147 Объявляет — xyz32f_pixel_t xyz32f_temp_pixel;
148 Вызывает default_color_converter_impl<rgb_t, xyz_t>()(src, xyz32f_temp_pixel)
149 Вызывает default_color_converter_impl<xyz_t, lab_t>()(xyz32f_temp_pixel, dst)
```

<a id="sym-1658680"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/lab.hpp, строка 159 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 159–166

```
161 Объявляет — using namespace lab_color_space;
163 Объявляет — xyz32f_pixel_t xyz32f_temp_pixel;
164 Вызывает default_color_converter_impl<lab_t, xyz_t>()(src, xyz32f_temp_pixel)
165 Вызывает default_color_converter_impl<xyz_t, rgb_t>()(xyz32f_temp_pixel, dst)
```

<a id="sym-1658681"></a>

## boost::gil::default_color_converter_impl::inverse_companding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/xyz.hpp, строка 52 · function

```
BOOST_FORCEINLINE float32_t boost::gil::default_color_converter_impl::inverse_companding(float32_t sample) const
```

AST · строки 52–62

```
54 Если ( sample > 0.04045f )
56   Возвращает powf((( sample + 0.055f ) / 1.055f ), 2.4f)
58 Иначе
60   Возвращает ( sample / 12.92f )
```

<a id="sym-1658682"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/xyz.hpp, строка 66 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 66–92

```
68 Объявляет — using namespace xyz_color_space;
70 Объявляет — float32_t red( inverse_companding( channel_convert<float32_t>(get_color(src, red_t()))));
73 Объявляет — float32_t green( inverse_companding( channel_convert<float32_t>(get_color(src, green_t()))));
76 Объявляет — float32_t blue( inverse_companding( channel_convert<float32_t>(get_color(src, blue_t()))));
80 Записывает в get_color( dst, x_t() ) значение red * 0.4124564f + green * 0.3575761f + blue * 0.1804375f
84 Записывает в get_color( dst, y_t() ) значение red * 0.2126729f + green * 0.7151522f + blue * 0.0721750f
88 Записывает в get_color( dst, z_t() ) значение red * 0.0193339f + green * 0.1191920f + blue * 0.9503041f
```

<a id="sym-1658683"></a>

## boost::gil::default_color_converter_impl::companding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/xyz.hpp, строка 102 · function

```
BOOST_FORCEINLINE float32_t boost::gil::default_color_converter_impl::companding(float32_t sample) const
```

AST · строки 102–112

```
104 Если ( sample > 0.0031308f )
106   Возвращает ( 1.055f * powf( sample, 1.f/2.4f ) - 0.055f )
108 Иначе
110   Возвращает ( 12.92f * sample )
```

<a id="sym-1658684"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/xyz.hpp, строка 116 · function

```
void boost::gil::default_color_converter_impl::operator ()(const P1 & src,P2 & dst) const
```

AST · строки 116–144

```
118 Объявляет — using namespace xyz_color_space;
122 Объявляет — float32_t x( channel_convert<float32_t>( get_color( src, x_t() ) ) );
123 Объявляет — float32_t y( channel_convert<float32_t>( get_color( src, y_t() ) ) );
124 Объявляет — float32_t z( channel_convert<float32_t>( get_color( src, z_t() ) ) );
126 Записывает в get_color(dst,red_t()) значение channel_convert<typename color_element_type<P2, red_t>::type>( companding( x * 3.2404542f + y * -1.5371385f + z * -0.4985314f ) )
132 Записывает в get_color(dst,green_t()) значение channel_convert<typename color_element_type<P2, green_t>::type>( companding( x * -0.9692660f + y * 1.8760108f + z * 0.0415560f ) )
138 Записывает в get_color(dst,blue_t()) значение channel_convert<typename color_element_type<P2, blue_t>::type>( companding( x * 0.0556434f + y * -0.2040259f + z * 1.0572252f ) )
```

<a id="sym-1658685"></a>

## boost::gil::detail::clamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 76 · function

```
BOOST_CXX14_CONSTEXPR T const & boost::gil::detail::clamp(T const & val,typename boost::mp11::mp_identity<T>::type const & lo,typename boost::mp11::mp_identity<T>::type const & hi)
```

Границы Ctags · строки 76–84

```
82 Объявляет — auto const p = std::less<T>();
83 Возвращает p(val, lo) ? lo : p(hi, val) ? hi : val
```

<a id="sym-1658686"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 103 · function

```
void boost::gil::default_color_converter_impl::operator ()(const SRCP & src,DSTP & dst) const
```

AST с фрагментами · строки 103–111

```
105 Операция — using dst_channel_t = typename channel_type<DSTP>::type;
106 Фрагмент с неоднозначным синтаксисом — convert(src, dst, typename std::is_same < std::integral_constant<int, sizeof(dst_channel_t)>, std::integral_constant<int, 1> >::type())
110 Операция — ;
```

<a id="sym-1658687"></a>

## boost::gil::default_color_converter_impl::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 119 · function

```
void boost::gil::default_color_converter_impl::convert(const Src_Pixel & src,Dst_Pixel & dst,std::true_type) const
```

AST · строки 119–144

```
124 Объявляет — using namespace ycbcr_601_color_space;
126 Операция — using src_channel_t = typename channel_type<Src_Pixel>::type;
127 Операция — using dst_channel_t = typename channel_type<Dst_Pixel>::type;
129 Объявляет — src_channel_t y = channel_convert<src_channel_t>( get_color(src, y_t()));
130 Объявляет — src_channel_t cb = channel_convert<src_channel_t>( get_color(src, cb_t()));
131 Объявляет — src_channel_t cr = channel_convert<src_channel_t>( get_color(src, cr_t()));
134 Объявляет — std::int_fast16_t c = y - 16;
135 Объявляет — std::int_fast16_t d = cb - 128;
136 Объявляет — std::int_fast16_t e = cr - 128;
137 Объявляет — std::int_fast16_t red = detail::clamp((( 298 * c + 409 * e + 128) >> 8), 0, 255);
138 Объявляет — std::int_fast16_t green = detail::clamp((( 298 * c - 100 * d - 208 * e + 128) >> 8), 0, 255);
139 Объявляет — std::int_fast16_t blue = detail::clamp((( 298 * c + 516 * d + 128) >> 8), 0, 255);
141 Записывает в get_color( dst, red_t() ) значение (dst_channel_t) red
142 Записывает в get_color( dst, green_t() ) значение (dst_channel_t) green
143 Записывает в get_color( dst, blue_t() ) значение (dst_channel_t) blue
```

<a id="sym-1658688"></a>

## boost::gil::default_color_converter_impl::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 150 · function

```
void boost::gil::default_color_converter_impl::convert(const Src_Pixel & src,Dst_Pixel & dst,std::false_type) const
```

AST · строки 150–171

```
155 Объявляет — using namespace ycbcr_601_color_space;
157 Операция — using dst_channel_t = typename channel_type<Dst_Pixel>::type;
159 Объявляет — double y = get_color( src, y_t() );
160 Объявляет — double cb = get_color( src, cb_t() );
161 Объявляет — double cr = get_color( src, cr_t() );
163 Записывает в get_color(dst, red_t()) значение static_cast<dst_channel_t>( detail::clamp(1.6438 * (y - 16.0) + 1.5960 * (cr -128.0), 0.0, 255.0))
166 Записывает в get_color(dst, green_t()) значение static_cast<dst_channel_t>( detail::clamp(1.6438 * (y - 16.0) - 0.3917 * (cb - 128.0) + 0.8129 * (cr -128.0), 0.0, 255.0))
169 Записывает в get_color(dst, blue_t()) значение static_cast<dst_channel_t>( detail::clamp(1.6438 * ( y - 16.0 ) - 2.0172 * ( cb -128.0 ), 0.0, 255.0))
```

<a id="sym-1658689"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 186 · function

```
void boost::gil::default_color_converter_impl::operator ()(const SRCP & src,DSTP & dst) const
```

AST · строки 186–204

```
188 Объявляет — using namespace ycbcr_601_color_space;
190 Операция — using src_channel_t = typename channel_type<SRCP>::type;
191 Операция — using dst_channel_t = typename channel_type<DSTP>::type;
193 Объявляет — src_channel_t red = channel_convert<src_channel_t>( get_color(src, red_t()));
194 Объявляет — src_channel_t green = channel_convert<src_channel_t>( get_color(src, green_t()));
195 Объявляет — src_channel_t blue = channel_convert<src_channel_t>( get_color(src, blue_t()));
197 Объявляет — double y = 16.0 + 0.2567 * red + 0.5041 * green + 0.0979 * blue;
198 Объявляет — double cb = 128.0 - 0.1482 * red - 0.2909 * green + 0.4392 * blue;
199 Объявляет — double cr = 128.0 + 0.4392 * red - 0.3677 * green - 0.0714 * blue;
201 Записывает в get_color( dst, y_t() ) значение (dst_channel_t) y
202 Записывает в get_color( dst, cb_t() ) значение (dst_channel_t) cb
203 Записывает в get_color( dst, cr_t() ) значение (dst_channel_t) cr
```

<a id="sym-1658690"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 214 · function

```
void boost::gil::default_color_converter_impl::operator ()(const SRCP & src,DSTP & dst) const
```

AST · строки 214–232

```
216 Объявляет — using namespace ycbcr_709_color_space;
218 Операция — using src_channel_t = typename channel_type<SRCP>::type;
219 Операция — using dst_channel_t = typename channel_type<DSTP>::type;
221 Объявляет — src_channel_t red = channel_convert<src_channel_t>( get_color(src, red_t()));
222 Объявляет — src_channel_t green = channel_convert<src_channel_t>( get_color(src, green_t()));
223 Объявляет — src_channel_t blue = channel_convert<src_channel_t>( get_color(src, blue_t()));
225 Объявляет — double y = 0.299 * red + 0.587 * green + 0.114 * blue;
226 Объявляет — double cb = 128.0 - 0.168736 * red - 0.331264 * green + 0.5 * blue;
227 Объявляет — double cr = 128.0 + 0.5 * red - 0.418688 * green - 0.081312 * blue;
229 Записывает в get_color( dst, y_t() ) значение (dst_channel_t) y
230 Записывает в get_color( dst, cb_t() ) значение (dst_channel_t) cb
231 Записывает в get_color( dst, cr_t() ) значение (dst_channel_t) cr
```

<a id="sym-1658691"></a>

## boost::gil::default_color_converter_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/color_spaces/ycbcr.hpp, строка 242 · function

```
void boost::gil::default_color_converter_impl::operator ()(const SRCP & src,DSTP & dst) const
```

AST · строки 242–260

```
244 Объявляет — using namespace ycbcr_709_color_space;
246 Операция — using src_channel_t = typename channel_type<SRCP>::type;
247 Операция — using dst_channel_t = typename channel_type<DSTP>::type;
249 Объявляет — src_channel_t y = channel_convert<src_channel_t>( get_color(src, y_t()) );
250 Объявляет — src_channel_t cb_clipped = channel_convert<src_channel_t>( get_color(src, cb_t()) - 128 );
251 Объявляет — src_channel_t cr_clipped = channel_convert<src_channel_t>( get_color(src, cr_t()) - 128 );
253 Объявляет — double red = y + 1.042 * cr_clipped;
254 Объявляет — double green = y - 0.34414 * cb_clipped - 0.71414 * cr_clipped;
255 Объявляет — double blue = y + 1.772 * cb_clipped;
257 Записывает в get_color( dst, red_t() ) значение (dst_channel_t) red
258 Записывает в get_color( dst, green_t() ) значение (dst_channel_t) green
259 Записывает в get_color( dst, blue_t() ) значение (dst_channel_t) blue
```

<a id="sym-1658692"></a>

## boost::gil::indexed_image_deref_fn_base::indexed_image_deref_fn_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 54 · function

```
boost::gil::indexed_image_deref_fn_base::indexed_image_deref_fn_base()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1658693"></a>

## boost::gil::indexed_image_deref_fn_base::indexed_image_deref_fn_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 56 · function

```
boost::gil::indexed_image_deref_fn_base::indexed_image_deref_fn_base(const indices_locator_t & indices_loc,const palette_locator_t & palette_loc)
```

AST · строки 56–61

```
59 Инициализирует — : _indices_loc( indices_loc ) , _palette_loc( palette_loc )
61 Пустое тело функции.
```

<a id="sym-1658694"></a>

## boost::gil::indexed_image_deref_fn_base::set_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 63 · function

```
void boost::gil::indexed_image_deref_fn_base::set_indices(const indices_locator_t & indices_loc)
```

Выполняет присваивание _indices_loc из indices_loc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в _indices_loc значение indices_loc
```

<a id="sym-1658695"></a>

## boost::gil::indexed_image_deref_fn_base::set_palette

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 64 · function

```
void boost::gil::indexed_image_deref_fn_base::set_palette(const palette_locator_t & palette_loc)
```

Выполняет присваивание _palette_loc из palette_loc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в _palette_loc значение palette_loc
```

<a id="sym-1658696"></a>

## boost::gil::indexed_image_deref_fn_base::indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 66 · function

```
const indices_locator_t & boost::gil::indexed_image_deref_fn_base::indices() const
```

Границы Ctags · строки 66–66

```
66 Возвращает _indices_loc
```

<a id="sym-1658697"></a>

## boost::gil::indexed_image_deref_fn_base::palette

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 67 · function

```
const palette_locator_t & boost::gil::indexed_image_deref_fn_base::palette() const
```

Границы Ctags · строки 67–67

```
67 Возвращает _palette_loc
```

<a id="sym-1658698"></a>

## boost::gil::indexed_image_deref_fn::indexed_image_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 91 · function

```
boost::gil::indexed_image_deref_fn::indexed_image_deref_fn()
```

AST · строки 91–93

```
92 Инициализирует — : base_t()
93 Пустое тело функции.
```

<a id="sym-1658699"></a>

## boost::gil::indexed_image_deref_fn::indexed_image_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 95 · function

```
boost::gil::indexed_image_deref_fn::indexed_image_deref_fn(const typename base_t::indices_locator_t & indices_loc,const typename base_t::palette_locator_t & palette_loc)
```

AST · строки 95–101

```
98 Инициализирует — : base_t( indices_loc , palette_loc )
101 Пустое тело функции.
```

<a id="sym-1658700"></a>

## boost::gil::indexed_image_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 103 · function

```
base_t::result_type boost::gil::indexed_image_deref_fn::operator ()(point_t const & p) const
```

AST · строки 103–106

```
105 Возвращает * this->_palette_loc.xy_at( at_c<0>( *this->_indices_loc.xy_at( p )), 0 )
```

<a id="sym-1658701"></a>

## boost::gil::indexed_image_deref_fn::indexed_image_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 123 · function

```
boost::gil::indexed_image_deref_fn::indexed_image_deref_fn()
```

AST · строки 123–123

```
123 Инициализирует — : base_t()
123 Пустое тело функции.
```

<a id="sym-1658702"></a>

## boost::gil::indexed_image_deref_fn::indexed_image_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 125 · function

```
boost::gil::indexed_image_deref_fn::indexed_image_deref_fn(typename base_t::indices_locator_t const & indices_loc,typename base_t::palette_locator_t const & palette_loc)
```

AST · строки 125–130

```
128 Инициализирует — : base_t(indices_loc, palette_loc)
129 Пустое тело функции.
```

<a id="sym-1658703"></a>

## boost::gil::indexed_image_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 132 · function

```
base_t::result_type boost::gil::indexed_image_deref_fn::operator ()(point_t const & p) const
```

AST · строки 132–135

```
134 Возвращает *this->_palette_loc.xy_at(*this->_indices_loc.xy_at(p), 0)
```

<a id="sym-1658704"></a>

## boost::gil::indexed_image_view::indexed_image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 164 · function

```
boost::gil::indexed_image_view::indexed_image_view()
```

AST · строки 164–167

```
165 Инициализирует — : image_view< Locator >() , _num_colors( 0 )
167 Пустое тело функции.
```

<a id="sym-1658705"></a>

## boost::gil::indexed_image_view::indexed_image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 169 · function

```
boost::gil::indexed_image_view::indexed_image_view(point_t const & dimensions,std::size_t num_colors,const Locator & locator)
```

AST · строки 169–175

```
173 Инициализирует — : image_view< Locator >( dimensions, locator ) , _num_colors( num_colors )
175 Пустое тело функции.
```

<a id="sym-1658706"></a>

## boost::gil::indexed_image_view::indexed_image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 178 · function

```
boost::gil::indexed_image_view::indexed_image_view(const IndexedView & iv)
```

AST · строки 178–181

```
179 Инициализирует — : image_view< Locator >( iv ) , _num_colors( iv._num_colors )
181 Пустое тело функции.
```

<a id="sym-1658707"></a>

## boost::gil::indexed_image_view::num_colors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 183 · function

```
std::size_t boost::gil::indexed_image_view::num_colors() const
```

AST · строки 183–183

```
183 Возвращает _num_colors
```

<a id="sym-1658708"></a>

## boost::gil::indexed_image_view::indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 186 · function

```
const indices_locator_t & boost::gil::indexed_image_view::indices() const
```

Границы Ctags · строки 186–186

```
186 Возвращает get_deref_fn().indices()
```

<a id="sym-1658709"></a>

## boost::gil::indexed_image_view::palette

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 187 · function

```
const palette_locator_t & boost::gil::indexed_image_view::palette() const
```

Границы Ctags · строки 187–187

```
187 Возвращает get_deref_fn().palette()
```

<a id="sym-1658710"></a>

## boost::gil::indexed_image_view::get_indices_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 189 · function

```
indices_view_t boost::gil::indexed_image_view::get_indices_view() const
```

AST · строки 189–189

```
189 Возвращает indices_view_t(this->dimensions(), indices() )
```

<a id="sym-1658711"></a>

## boost::gil::indexed_image_view::get_palette_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 190 · function

```
palette_view_t boost::gil::indexed_image_view::get_palette_view() const
```

AST · строки 190–190

```
190 Возвращает palette_view_t(point_t(num_colors(), 1), palette())
```

<a id="sym-1658712"></a>

## boost::gil::indexed_image_view::get_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 194 · function

```
const deref_fn_t & boost::gil::indexed_image_view::get_deref_fn() const
```

Границы Ctags · строки 194–194

```
194 Возвращает this->pixels().deref_fn()
```

<a id="sym-1658713"></a>

## boost::gil::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 213 · function

```
indexed_image_view<typename indexed_image_locator_type<typename Index_View::locator,typename Palette_View::locator>::type> boost::gil::view(Index_View iv,Palette_View pv)
```

AST с фрагментами · строки 213–235

```
215 Операция — using view_t = indexed_image_view < typename indexed_image_locator_type < typename Index_View::locator, typename Palette_View::locator >::type >;
224 Операция — using defer_fn_t = indexed_image_deref_fn < typename Index_View::locator, typename Palette_View::locator >;
230 Возвращает view_t( iv.dimensions() , pv.dimensions().x , typename view_t::locator(point_t(0, 0), point_t(1, 1), defer_fn_t(iv.xy_at(0, 0), pv.xy_at(0, 0))) )
```

<a id="sym-1658714"></a>

## boost::gil::indexed_image::indexed_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 271 · function

```
boost::gil::indexed_image::indexed_image(const x_coord_t width=0,const y_coord_t height=0,const std::size_t num_colors=1,const std::size_t indices_alignment=0,const std::size_t palette_alignment=0)
```

AST · строки 271–281

```
277 Инициализирует — : _indices( width , height, indices_alignment, IndicesAllocator() ) , _palette( num_colors, 1, palette_alignment, PalleteAllocator() )
280 Вызывает init( point_t( width, height ), num_colors )
```

<a id="sym-1658715"></a>

## boost::gil::indexed_image::indexed_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 283 · function

```
boost::gil::indexed_image::indexed_image(point_t const & dimensions,const std::size_t num_colors=1,const std::size_t indices_alignment=0,const std::size_t palette_alignment=0)
```

AST · строки 283–292

```
288 Инициализирует — : _indices( dimensions, indices_alignment, IndicesAllocator() ) , _palette( num_colors, 1, palette_alignment, PalleteAllocator() )
291 Вызывает init( dimensions, num_colors )
```

<a id="sym-1658716"></a>

## boost::gil::indexed_image::indexed_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 294 · function

```
boost::gil::indexed_image::indexed_image(const indexed_image & img)
```

AST · строки 294–297

```
295 Инициализирует — : _indices( img._indices ) , _palette( img._palette )
297 Пустое тело функции.
```

<a id="sym-1658717"></a>

## boost::gil::indexed_image::indexed_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 300 · function

```
boost::gil::indexed_image::indexed_image(const indexed_image<Pixel2,Index2> & img)
```

AST · строки 300–304

```
302 Записывает в _indices значение img._indices
303 Записывает в _palette значение img._palette
```

<a id="sym-1658718"></a>

## boost::gil::indexed_image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 306 · function

```
indexed_image & boost::gil::indexed_image::operator =(const indexed_image & img)
```

Границы Ctags · строки 306–312

```
308 Записывает в _indices значение img._indices
309 Записывает в _palette значение img._palette
311 Возвращает *this
```

<a id="sym-1658719"></a>

## boost::gil::indexed_image::get_indices_const_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 314 · function

```
indices_const_view_t boost::gil::indexed_image::get_indices_const_view() const
```

AST · строки 314–314

```
314 Возвращает static_cast< indices_const_view_t >( _view.get_indices_view())
```

<a id="sym-1658720"></a>

## boost::gil::indexed_image::get_palette_const_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 315 · function

```
palette_const_view_t boost::gil::indexed_image::get_palette_const_view() const
```

AST · строки 315–315

```
315 Возвращает static_cast< palette_const_view_t >( _view.get_palette_view())
```

<a id="sym-1658721"></a>

## boost::gil::indexed_image::get_indices_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 317 · function

```
indices_view_t boost::gil::indexed_image::get_indices_view()
```

Возвращает результат _view.get_indices_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает _view.get_indices_view()
```

<a id="sym-1658722"></a>

## boost::gil::indexed_image::get_palette_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 318 · function

```
palette_view_t boost::gil::indexed_image::get_palette_view()
```

Возвращает результат _view.get_palette_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает _view.get_palette_view()
```

<a id="sym-1658723"></a>

## boost::gil::indexed_image::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 326 · function

```
void boost::gil::indexed_image::init(point_t const & dimensions,const std::size_t num_colors)
```

AST · строки 326–349

```
330 Операция — using defer_fn_t = indexed_image_deref_fn < indices_locator_t, palette_locator_t >;
336 Объявляет — defer_fn_t deref_fn( view( _indices ).xy_at( 0, 0 ) , view( _palette ).xy_at( 0, 0 ) );
340 Объявляет — locator_t locator( point_t( 0, 0 ) // p , point_t( 1, 1 ) // step , deref_fn );
345 Записывает в _view значение view_t( dimensions , num_colors , locator )
```

<a id="sym-1658724"></a>

## boost::gil::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 361 · function

```
const typename indexed_image<Index,Pixel>::view_t & boost::gil::view(indexed_image<Index,Pixel> & img)
```

Границы Ctags · строки 361–364

```
363 Возвращает img._view
```

<a id="sym-1658725"></a>

## boost::gil::const_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 370 · function

```
const typename indexed_image<Index,Pixel>::const_view_t boost::gil::const_view(indexed_image<Index,Pixel> & img)
```

AST · строки 370–373

```
372 Возвращает static_cast< const typename indexed_image< Index, Pixel >::const_view_t>( img._view )
```

<a id="sym-1658726"></a>

## boost::gil::fill_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/indexed_image.hpp, строка 379 · function

```
void boost::gil::fill_pixels(const indexed_image_view<Locator> & view,const Value & value)
```

AST с фрагментами · строки 379–387

```
383 Операция — using view_t = indexed_image_view<Locator>;
385 Вызывает fill_pixels( view.get_indices_view(), typename view_t::indices_view_t::value_type( 0 ))
386 Записывает в *view.get_palette_view().begin() значение value
```

<a id="sym-1658727"></a>

## boost::gil::subchroma_image_deref_fn::subchroma_image_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 86 · function

```
boost::gil::subchroma_image_deref_fn::subchroma_image_deref_fn()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1658728"></a>

## boost::gil::subchroma_image_deref_fn::subchroma_image_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 89 · function

```
boost::gil::subchroma_image_deref_fn::subchroma_image_deref_fn(const plane_locator_t & y_locator,const plane_locator_t & v_locator,const plane_locator_t & u_locator)
```

AST · строки 89–96

```
93 Инициализирует — : _y_locator( y_locator ) , _v_locator( v_locator ) , _u_locator( u_locator )
96 Пустое тело функции.
```

<a id="sym-1658729"></a>

## boost::gil::subchroma_image_deref_fn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 99 · function

```
result_type boost::gil::subchroma_image_deref_fn::operator ()(point_t const & p) const
```

AST · строки 99–116

```
101 Операция — using scaling_factors_t = detail::scaling_factors < mp11::mp_at_c<Factors, 0>::value, mp11::mp_at_c<Factors, 1>::value, mp11::mp_at_c<Factors, 2>::value >;
108 Объявляет — plane_locator_t y = _y_locator.xy_at( p );
109 Объявляет — plane_locator_t v = _v_locator.xy_at( p.x / scaling_factors_t::ss_X, p.y / scaling_factors_t::ss_X );
110 Объявляет — plane_locator_t u = _u_locator.xy_at( p.x / scaling_factors_t::ss_X, p.y / scaling_factors_t::ss_X );
112 Возвращает value_type( at_c< 0 >( *y ) , at_c< 0 >( *v ) , at_c< 0 >( *u ) )
```

<a id="sym-1658730"></a>

## boost::gil::subchroma_image_deref_fn::y_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 119 · function

```
const plane_locator_t & boost::gil::subchroma_image_deref_fn::y_locator() const
```

Границы Ctags · строки 119–119

```
119 Возвращает _y_locator
```

<a id="sym-1658731"></a>

## boost::gil::subchroma_image_deref_fn::v_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 120 · function

```
const plane_locator_t & boost::gil::subchroma_image_deref_fn::v_locator() const
```

Границы Ctags · строки 120–120

```
120 Возвращает _v_locator
```

<a id="sym-1658732"></a>

## boost::gil::subchroma_image_deref_fn::u_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 121 · function

```
const plane_locator_t & boost::gil::subchroma_image_deref_fn::u_locator() const
```

Границы Ctags · строки 121–121

```
121 Возвращает _u_locator
```

<a id="sym-1658733"></a>

## boost::gil::subchroma_image_view::subchroma_image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 226 · function

```
boost::gil::subchroma_image_view::subchroma_image_view()
```

AST · строки 226–228

```
227 Инициализирует — : image_view< Locator >()
228 Пустое тело функции.
```

<a id="sym-1658734"></a>

## boost::gil::subchroma_image_view::subchroma_image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 231 · function

```
boost::gil::subchroma_image_view::subchroma_image_view(point_t const & y_dimensions,point_t const & v_dimensions,point_t const & u_dimensions,const Locator & locator)
```

AST · строки 231–240

```
236 Инициализирует — : image_view< Locator >( y_dimensions, locator ) , _y_dimensions( y_dimensions ) , _v_dimensions( v_dimensions ) , _u_dimensions( u_dimensions )
240 Пустое тело функции.
```

<a id="sym-1658735"></a>

## boost::gil::subchroma_image_view::subchroma_image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 244 · function

```
boost::gil::subchroma_image_view::subchroma_image_view(const Subchroma_View & v)
```

AST · строки 244–246

```
245 Инициализирует — : image_view< locator >( v )
246 Пустое тело функции.
```

<a id="sym-1658736"></a>

## boost::gil::subchroma_image_view::v_ssfactors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 248 · function

```
point_t boost::gil::subchroma_image_view::v_ssfactors() const
```

AST · строки 248–248

```
248 Возвращает point_t( get_deref_fn().vx_ssfactor(), get_deref_fn().vx_ssfactor() )
```

<a id="sym-1658737"></a>

## boost::gil::subchroma_image_view::u_ssfactors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 249 · function

```
point_t boost::gil::subchroma_image_view::u_ssfactors() const
```

AST · строки 249–249

```
249 Возвращает point_t( get_deref_fn().ux_ssfactor(), get_deref_fn().ux_ssfactor() )
```

<a id="sym-1658738"></a>

## boost::gil::subchroma_image_view::y_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 251 · function

```
point_t const & boost::gil::subchroma_image_view::y_dimension() const
```

Границы Ctags · строки 251–251

```
251 Возвращает _y_dimensions
```

<a id="sym-1658739"></a>

## boost::gil::subchroma_image_view::v_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 252 · function

```
point_t const & boost::gil::subchroma_image_view::v_dimension() const
```

Границы Ctags · строки 252–252

```
252 Возвращает _v_dimensions
```

<a id="sym-1658740"></a>

## boost::gil::subchroma_image_view::u_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 253 · function

```
point_t const & boost::gil::subchroma_image_view::u_dimension() const
```

Границы Ctags · строки 253–253

```
253 Возвращает _u_dimensions
```

<a id="sym-1658741"></a>

## boost::gil::subchroma_image_view::y_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 255 · function

```
const plane_locator_t & boost::gil::subchroma_image_view::y_plane() const
```

Границы Ctags · строки 255–255

```
255 Возвращает get_deref_fn().y_locator()
```

<a id="sym-1658742"></a>

## boost::gil::subchroma_image_view::v_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 256 · function

```
const plane_locator_t & boost::gil::subchroma_image_view::v_plane() const
```

Границы Ctags · строки 256–256

```
256 Возвращает get_deref_fn().v_locator()
```

<a id="sym-1658743"></a>

## boost::gil::subchroma_image_view::u_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 257 · function

```
const plane_locator_t & boost::gil::subchroma_image_view::u_plane() const
```

Границы Ctags · строки 257–257

```
257 Возвращает get_deref_fn().u_locator()
```

<a id="sym-1658744"></a>

## boost::gil::subchroma_image_view::y_plane_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 259 · function

```
plane_view_t boost::gil::subchroma_image_view::y_plane_view() const
```

AST · строки 259–259

```
259 Возвращает plane_view_t( _y_dimensions, y_plane() )
```

<a id="sym-1658745"></a>

## boost::gil::subchroma_image_view::v_plane_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 260 · function

```
plane_view_t boost::gil::subchroma_image_view::v_plane_view() const
```

AST · строки 260–260

```
260 Возвращает plane_view_t( _v_dimensions, v_plane() )
```

<a id="sym-1658746"></a>

## boost::gil::subchroma_image_view::u_plane_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 261 · function

```
plane_view_t boost::gil::subchroma_image_view::u_plane_view() const
```

AST · строки 261–261

```
261 Возвращает plane_view_t( _u_dimensions, u_plane() )
```

<a id="sym-1658747"></a>

## boost::gil::subchroma_image_view::get_deref_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 266 · function

```
const deref_fn_t & boost::gil::subchroma_image_view::get_deref_fn() const
```

Границы Ctags · строки 266–266

```
266 Возвращает this->pixels().deref_fn()
```

<a id="sym-1658748"></a>

## boost::gil::subchroma_image::subchroma_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 383 · function

```
boost::gil::subchroma_image::subchroma_image(const x_coord_t y_width,const y_coord_t y_height)
```

AST · строки 383–391

```
386 Инициализирует — : _y_plane( y_width, y_height, 0, Allocator() ) , _v_plane( y_width / parent_t::ss_X, y_height / parent_t::ss_Y, 0, Allocator() ) , _u_plane( y_width / parent_t::ss_X, y_height / parent_t::ss_Y, 0, Allocator() )
390 Вызывает init()
```

<a id="sym-1658749"></a>

## boost::gil::subchroma_image::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 399 · function

```
void boost::gil::subchroma_image::init()
```

AST · строки 399–419

```
401 Операция — using defer_fn_t = subchroma_image_deref_fn<pixel_locator_t, Factors>;
403 Объявляет — defer_fn_t deref_fn( view( _y_plane ).xy_at( 0, 0 ) , view( _v_plane ).xy_at( 0, 0 ) , view( _u_plane ).xy_at( 0, 0 ) );
409 Объявляет — locator_t locator( point_t( 0, 0 ) // p , point_t( 1, 1 ) // step , deref_fn );
414 Записывает в _view значение view_t( _y_plane.dimensions() , _v_plane.dimensions() , _u_plane.dimensions() , locator )
```

<a id="sym-1658750"></a>

## boost::gil::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 462 · function

```
const typename subchroma_image<Pixel,Factors>::view_t & boost::gil::view(subchroma_image<Pixel,Factors> & img)
```

Границы Ctags · строки 462–465

```
464 Возвращает img._view
```

<a id="sym-1658751"></a>

## boost::gil::const_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 471 · function

```
const typename subchroma_image<Pixel,Factors>::const_view_t boost::gil::const_view(subchroma_image<Pixel,Factors> & img)
```

AST · строки 471–474

```
473 Возвращает static_cast< const typename subchroma_image< Pixel, Factors >::const_view_t>( img._view )
```

<a id="sym-1658752"></a>

## boost::gil::fill_pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 484 · function

```
void boost::gil::fill_pixels(const subchroma_image_view<Locator,Factors> & view,const Pixel & value)
```

AST · строки 484–497

```
488 Операция — using channel_t = typename subchroma_image < Pixel, Factors >::plane_view_t::value_type;
494 Вызывает fill_pixels( view.y_plane_view(), channel_t( at_c< 0 >( value )))
495 Вызывает fill_pixels( view.v_plane_view(), channel_t( at_c< 1 >( value )))
496 Вызывает fill_pixels( view.u_plane_view(), channel_t( at_c< 2 >( value )))
```

<a id="sym-1658753"></a>

## boost::gil::subchroma_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/image_types/subchroma_image.hpp, строка 508 · function

```
subchroma_image<Pixel,Factors>::view_t boost::gil::subchroma_view(std::size_t y_width,std::size_t y_height,unsigned char * y_base)
```

AST · строки 508–574

```
513 Операция — using scaling_factors_t = detail::scaling_factors < mp11::mp_at_c<Factors, 0>::type::value, mp11::mp_at_c<Factors, 1>::type::value, mp11::mp_at_c<Factors, 2>::type::value >;
520 Объявляет — std::size_t y_channel_size = 1;
521 Объявляет — std::size_t u_channel_size = 1;
523 Объявляет — unsigned char* u_base = y_base + ( y_width * y_height * y_channel_size );
524 Объявляет — unsigned char* v_base = u_base + ( y_width / scaling_factors_t::ss_X ) * u_channel_size;
527 Операция — using plane_view_t = typename subchroma_image<Pixel, Factors>::plane_view_t;
528 Операция — using plane_value_t = typename plane_view_t::value_type;
530 Объявляет — plane_view_t y_plane = interleaved_view( y_width , y_height , (plane_value_t*) y_base // pixels , y_width // rowsize_in_bytes );
536 Объявляет — plane_view_t v_plane = interleaved_view( y_width / scaling_factors_t::ss_X , y_height / scaling_factors_t::ss_Y , (plane_value_t*) v_base // pixels , y_width // rowsize_in_bytes );
542 Объявляет — plane_view_t u_plane = interleaved_view( y_width / scaling_factors_t::ss_X , y_height / scaling_factors_t::ss_Y , (plane_value_t*) u_base // pixels , y_width // rowsize_in_bytes );
548 Операция — using defer_fn_t = subchroma_image_deref_fn < typename subchroma_image<Pixel, Factors>::pixel_locator_t, Factors >;
554 Объявляет — defer_fn_t deref_fn( y_plane.xy_at( 0, 0 ) , v_plane.xy_at( 0, 0 ) , u_plane.xy_at( 0, 0 ) );
560 Операция — using locator_t = typename subchroma_image<Pixel, Factors>::locator_t;
562 Объявляет — locator_t locator( point_t( 0, 0 ) // p , point_t( 1, 1 ) // step , deref_fn );
567 Операция — using view_t = typename subchroma_image<Pixel, Factors>::view_t;
569 Возвращает view_t( point_t( y_width, y_height ) , point_t( y_width / scaling_factors_t::ss_X, y_height / scaling_factors_t::ss_Y ) , point_t( y_width / scaling_factors_t::ss_X, y_height / scaling_factors_t::ss_Y ) , locator )
```

<a id="sym-1658754"></a>

## boost::gil::channel_view_type::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/metafunctions/channel_view.hpp, строка 42 · function

```
type boost::gil::channel_view_type::make(const View & src)
```

Возвращает результат parent_t::make с аргументами  src . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает parent_t::make( src )
```

<a id="sym-1658755"></a>

## boost::gil::channel_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/extension/toolbox/metafunctions/channel_view.hpp, строка 50 · function

```
channel_view_type<Channel,View>::type boost::gil::channel_view(View const & src)
```

AST · строки 50–54

```
53 Возвращает channel_view_type<Channel, View>::make(src)
```

<a id="sym-1658756"></a>

## boost::gil::detail::hash_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 48 · function

```
std::enable_if<Index==sizeof...(T),void>::type boost::gil::detail::hash_tuple_impl(std::size_t &,std::tuple<T...> const &)
```

AST · строки 48–52

```
50 Пустое тело функции.
```

<a id="sym-1658757"></a>

## boost::gil::detail::hash_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 57 · function

```
std::enable_if<Index!=sizeof...(T),void>::type boost::gil::detail::hash_tuple_impl(std::size_t & seed,std::tuple<T...> const & t)
```

AST · строки 57–62

```
60 Вызывает boost::hash_combine(seed, std::get<Index>(t))
61 Вызывает hash_tuple_impl<Index + 1>(seed, t)
```

<a id="sym-1658758"></a>

## boost::gil::detail::hash_tuple::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 76 · function

```
std::size_t boost::gil::detail::hash_tuple::operator ()(std::tuple<T...> const & t) const
```

AST · строки 76–81

```
78 Объявляет — std::size_t seed = 0;
79 Вызывает hash_tuple_impl<0>(seed, t)
80 Возвращает seed
```

<a id="sym-1658759"></a>

## boost::gil::detail::pixel_to_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 88 · function

```
decltype(std::make_tuple (p[I]...)) boost::gil::detail::pixel_to_tuple(Pixel const & p,boost::mp11::index_sequence<I...>)
```

Возвращает результат std::make_tuple с аргументами p[I].... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–92

```
91 Возвращает std::make_tuple(p[I]...)
```

<a id="sym-1658760"></a>

## boost::gil::detail::tuple_to_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 98 · function

```
decltype(std::make_tuple (std::get<I> (t)...)) boost::gil::detail::tuple_to_tuple(Tuple const & t,boost::mp11::index_sequence<I...>)
```

AST · строки 98–102

```
101 Возвращает std::make_tuple(std::get<I>(t)...)
```

<a id="sym-1658761"></a>

## boost::gil::detail::tuple_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 107 · function

```
bool boost::gil::detail::tuple_compare(Tuple const & t1,Tuple const & t2,boost::mp11::index_sequence<I...>)
```

AST · строки 107–117

```
109 Объявляет — std::array<bool, std::tuple_size<Tuple>::value> comp_list;
110 Записывает в comp_list значение {std::get<I>(t1) <= std::get<I>(t2)...}
111 Объявляет — bool comp = true;
112 Цикл — for (std::size_t i = 0; i < comp_list.size(); i++)
114   Записывает в comp значение comp & comp_list[i]
116 Возвращает comp
```

<a id="sym-1658762"></a>

## boost::gil::detail::tuple_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 125 · function

```
bool boost::gil::detail::tuple_compare(Tuple const & t1,Tuple const & t2)
```

AST · строки 125–130

```
127 Объявляет — std::size_t const tuple_size = std::tuple_size<Tuple>::value;
128 Объявляет — auto index_list = boost::mp11::make_index_sequence<tuple_size>{};
129 Возвращает tuple_compare(t1, t2, index_list)
```

<a id="sym-1658763"></a>

## boost::gil::detail::tuple_limit::Tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 139 · function

```
boost::gil::detail::tuple_limit::Tuple(min)
```

Возвращает результат min_impl с аргументами boost::mp11::make_index_sequence<std::tuple_size<Tuple>::value>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает min_impl(boost::mp11::make_index_sequence<std::tuple_size<Tuple>::value>{})
```

<a id="sym-1658764"></a>

## boost::gil::detail::tuple_limit::Tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 143 · function

```
boost::gil::detail::tuple_limit::Tuple(max)
```

Возвращает результат max_impl с аргументами boost::mp11::make_index_sequence<std::tuple_size<Tuple>::value>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает max_impl(boost::mp11::make_index_sequence<std::tuple_size<Tuple>::value>{})
```

<a id="sym-1658765"></a>

## boost::gil::detail::tuple_limit::min_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 150 · function

```
Tuple boost::gil::detail::tuple_limit::min_impl(boost::mp11::index_sequence<I...>)
```

AST · строки 150–154

```
152 Возвращает std::make_tuple( (std::numeric_limits<typename std::tuple_element<I, Tuple>::type>::min)()...)
```

<a id="sym-1658766"></a>

## boost::gil::detail::tuple_limit::max_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 157 · function

```
Tuple boost::gil::detail::tuple_limit::max_impl(boost::mp11::index_sequence<I...>)
```

AST · строки 157–161

```
159 Возвращает std::make_tuple( (std::numeric_limits<typename std::tuple_element<I, Tuple>::type>::max)()...)
```

<a id="sym-1658767"></a>

## boost::gil::detail::filler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 175 · function

```
void boost::gil::detail::filler::operator ()(Container &,Tuple &,Tuple &,std::size_t)
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-1658768"></a>

## boost::gil::detail::filler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 186 · function

```
void boost::gil::detail::filler::operator ()(Container & hist,Tuple & lower,Tuple & upper,std::size_t bin_width=1)
```

AST · строки 186–193

```
188 Цикл — for (auto i = std::get<0>(lower); static_cast<std::size_t>(std::get<0>(upper) - i) >= bin_width; i += bin_width)
190   Записывает в hist(i / bin_width) значение 0
192 Записывает в hist(std::get<0>(upper) / bin_width) значение 0
```

<a id="sym-1658769"></a>

## boost::gil::histogram::histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 223 · prototype

```
boost::gil::histogram::histogram()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1658770"></a>

## boost::gil::histogram::dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 226 · function

```
std::size_t boost::gil::histogram::dimension()
```

AST · строки 226–229

```
228 Возвращает std::tuple_size<key_t>::value
```

<a id="sym-1658771"></a>

## boost::gil::histogram::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 232 · function

```
mapped_t & boost::gil::histogram::operator ()(T...indices)
```

Границы Ctags · строки 232–240

```
234 Объявляет — auto key = std::make_tuple(indices...);
235 Объявляет — std::size_t const index_dimension = std::tuple_size<std::tuple<T...>>::value;
236 Объявляет — std::size_t const histogram_dimension = dimension();
237 Операция — static_assert(histogram_dimension == index_dimension, "Dimensions do not match.");
239 Возвращает base_t::operator[](key)
```

<a id="sym-1658772"></a>

## boost::gil::histogram::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 245 · function

```
bool boost::gil::histogram::equals(OtherType const & otherhist) const
```

AST · строки 245–262

```
247 Объявляет — bool check = (dimension() == otherhist.dimension());
249 Операция — using other_value_t = typename OtherType::value_type;
250 Вызывает std::for_each(otherhist.begin(), otherhist.end(), [&](other_value_t const& v) { key_t key = key_from_tuple(v.first); if (base_t::find(key) != base_t::end()) { check = check & (base_t::at(key) == otherhist.at(v.first)); } else { check = false; } })
261 Возвращает check
```

<a id="sym-1658773"></a>

## boost::gil::histogram::equals::__anon1da2c5190102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 250 · function

```
boost::gil::histogram::equals::__anon1da2c5190102(other_value_t const& v)
```

Лямбда AST · строки 250–260

```
250 Захват лямбды — [&]
251 Объявляет — key_t key = key_from_tuple(v.first);
252 Если (base_t::find(key) != base_t::end())
254   Записывает в check значение check & (base_t::at(key) == otherhist.at(v.first))
256 Иначе
258   Записывает в check значение false
```

<a id="sym-1658774"></a>

## boost::gil::histogram::is_pixel_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 266 · function

```
bool boost::gil::histogram::is_pixel_compatible()
```

AST · строки 266–270

```
268 Операция — using bin_types = boost::mp11::mp_list<T...>;
269 Возвращает boost::mp11::mp_all_of<bin_types, std::is_arithmetic>::value
```

<a id="sym-1658775"></a>

## boost::gil::histogram::is_tuple_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 275 · function

```
bool boost::gil::histogram::is_tuple_compatible(Tuple const &)
```

AST с фрагментами · строки 275–291

```
277 Объявляет — std::size_t const tuple_size = std::tuple_size<Tuple>::value;
278 Объявляет — std::size_t const histogram_size = dimension();
280 Операция — using sequence_type = typename std::conditional < tuple_size >= histogram_size, boost::mp11::make_index_sequence<histogram_size>, boost::mp11::make_index_sequence<tuple_size> >::type;
287 Если (is_tuple_size_compatible<Tuple>())
288   Возвращает is_tuple_type_compatible<Tuple>(sequence_type{})
289 Иначе
290   Возвращает false
```

<a id="sym-1658776"></a>

## boost::gil::histogram::key_from_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 296 · function

```
key_t boost::gil::histogram::key_from_tuple(Tuple const & t) const
```

AST · строки 296–334

```
298 Операция — using index_list = boost::mp11::mp_list_c<std::size_t, Dimensions...>;
299 Объявляет — std::size_t const index_list_size = boost::mp11::mp_size<index_list>::value;
300 Объявляет — std::size_t const tuple_size = std::tuple_size<Tuple>::value;
301 Объявляет — std::size_t const histogram_dimension = dimension();
303 Операция — static_assert( ((index_list_size != 0 && index_list_size == histogram_dimension) || (tuple_size == histogram_dimension)), "Tuple and histogram key of different sizes");
308 Операция — using new_index_list = typename std::conditional < index_list_size == 0, boost::mp11::mp_list_c<std::size_t, 0>, index_list >::type;
315 Объявляет — std::size_t const min = boost::mp11::mp_min_element<new_index_list, boost::mp11::mp_less>::value;
318 Объявляет — std::size_t const max = boost::mp11::mp_max_element<new_index_list, boost::mp11::mp_less>::value;
321 Операция — static_assert((0 <= min && max < tuple_size) || index_list_size == 0, "Index out of Range");
323 Операция — using seq1 = boost::mp11::make_index_sequence<histogram_dimension>;
324 Операция — using seq2 = boost::mp11::index_sequence<Dimensions...>;
326 Операция — using sequence_type = typename std::conditional<index_list_size == 0, seq1, seq2>::type;
328 Объявляет — auto key = detail::tuple_to_tuple(t, sequence_type{});
329 Операция — static_assert( is_tuple_type_compatible<Tuple>(seq1{}), "Tuple type and histogram type not compatible.");
333 Возвращает make_histogram_key(key, seq1{})
```

<a id="sym-1658777"></a>

## boost::gil::histogram::key_from_pixel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 339 · function

```
key_t boost::gil::histogram::key_from_pixel(Pixel const & p) const
```

AST · строки 339–374

```
341 Операция — using index_list = boost::mp11::mp_list_c<std::size_t, Dimensions...>;
342 Объявляет — std::size_t const index_list_size = boost::mp11::mp_size<index_list>::value;
343 Объявляет — std::size_t const pixel_dimension = num_channels<Pixel>::value;
344 Объявляет — std::size_t const histogram_dimension = dimension();
346 Операция — static_assert( ((index_list_size != 0 && index_list_size == histogram_dimension) || (index_list_size == 0 && pixel_dimension == histogram_dimension)) && is_pixel_compatible(), "Pixels and histogram key are not compatible.");
352 Операция — using new_index_list = typename std::conditional < index_list_size == 0, boost::mp11::mp_list_c<std::size_t, 0>, index_list >::type;
359 Объявляет — std::size_t const min = boost::mp11::mp_min_element<new_index_list, boost::mp11::mp_less>::value;
362 Объявляет — std::size_t const max = boost::mp11::mp_max_element<new_index_list, boost::mp11::mp_less>::value;
365 Операция — static_assert( (0 <= min && max < pixel_dimension) || index_list_size == 0, "Index out of Range");
368 Операция — using seq1 = boost::mp11::make_index_sequence<histogram_dimension>;
369 Операция — using seq2 = boost::mp11::index_sequence<Dimensions...>;
370 Операция — using sequence_type = typename std::conditional<index_list_size == 0, seq1, seq2>::type;
372 Объявляет — auto key = detail::pixel_to_tuple(p, sequence_type{});
373 Возвращает make_histogram_key(key, seq1{})
```

<a id="sym-1658778"></a>

## boost::gil::histogram::nearest_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 377 · function

```
key_t boost::gil::histogram::nearest_key(key_t const & k) const
```

AST · строки 377–405

```
379 Операция — using check_list = boost::mp11::mp_list<boost::has_less<T>...>;
380 Операция — static_assert( boost::mp11::mp_all_of<check_list, boost::mp11::mp_to_bool>::value, "Keys are not comparable.");
383 Объявляет — auto nearest_k = k;
384 Если (base_t::find(k) != base_t::end())
386   Возвращает nearest_k
388 Иначе
390   Объявляет — bool once = true;
391   Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { if (v.first <= k) { if (once) { once = !once; nearest_k = v.first; } else if (nearest_k < v.first) nearest_k = v.first; } })
403   Возвращает nearest_k
```

<a id="sym-1658779"></a>

## boost::gil::histogram::nearest_key::__anon1da2c5190202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 391 · function

```
boost::gil::histogram::nearest_key::__anon1da2c5190202(value_t const& v)
```

Лямбда AST · строки 391–402

```
391 Захват лямбды — [&]
392 Если (v.first <= k)
394   Если (once)
396     Записывает в once значение !once
397     Записывает в nearest_k значение v.first
399   Иначе
399     Если (nearest_k < v.first)
400       Записывает в nearest_k значение v.first
```

<a id="sym-1658780"></a>

## boost::gil::histogram::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 409 · function

```
void boost::gil::histogram::fill(SrcView const & srcview,std::size_t bin_width=1,bool applymask=false,std::vector<std::vector<bool>> mask={},key_t lower=key_t (),key_t upper=key_t (),bool setlimits=false)
```

AST · строки 409–438

```
418 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
419 Операция — using channel_t = typename channel_type<SrcView>::type;
421 Цикл — for (std::ptrdiff_t src_y = 0; src_y < srcview.height(); ++src_y)
423   Объявляет — auto src_it = srcview.row_begin(src_y);
424   Цикл — for (std::ptrdiff_t src_x = 0; src_x < srcview.width(); ++src_x)
426     Если (applymask && !mask[src_y][src_x])
427       Переходит к следующей итерации — continue;
428     Объявляет — auto scaled_px = src_it[src_x];
429     Вызывает static_for_each(scaled_px, [&](channel_t& ch) { ch = ch / bin_width; })
432     Объявляет — auto key = key_from_pixel<Dimensions...>(scaled_px);
433     Если (!setlimits || (detail::tuple_compare(lower, key) && detail::tuple_compare(key, upper)))
435       Операция — base_t::operator[](key)++
```

<a id="sym-1658781"></a>

## boost::gil::histogram::fill::__anon1da2c5190302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 429 · function

```
boost::gil::histogram::fill::__anon1da2c5190302(channel_t& ch)
```

Лямбда AST · строки 429–431

```
429 Захват лямбды — [&]
430 Записывает в ch значение ch / bin_width
```

<a id="sym-1658782"></a>

## boost::gil::histogram::sub_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 442 · function

```
histogram boost::gil::histogram::sub_histogram(Tuple const & t1,Tuple const & t2)
```

AST · строки 442–477

```
444 Операция — using index_list = boost::mp11::mp_list_c<std::size_t, Dimensions...>;
445 Объявляет — std::size_t const index_list_size = boost::mp11::mp_size<index_list>::value;
446 Объявляет — std::size_t const histogram_dimension = dimension();
448 Объявляет — std::size_t const min = boost::mp11::mp_min_element<index_list, boost::mp11::mp_less>::value;
451 Объявляет — std::size_t const max = boost::mp11::mp_max_element<index_list, boost::mp11::mp_less>::value;
454 Операция — static_assert( (0 <= min && max < histogram_dimension) && index_list_size < histogram_dimension, "Index out of Range");
458 Операция — using seq1 = boost::mp11::make_index_sequence<dimension()>;
459 Операция — using seq2 = boost::mp11::index_sequence<Dimensions...>;
461 Операция — static_assert( is_tuple_type_compatible<Tuple>(seq1{}), "Tuple type and histogram type not compatible.");
465 Объявляет — auto low = make_histogram_key(t1, seq1{});
466 Объявляет — auto low_key = detail::tuple_to_tuple(low, seq2{});
467 Объявляет — auto high = make_histogram_key(t2, seq1{});
468 Объявляет — auto high_key = detail::tuple_to_tuple(high, seq2{});
470 Объявляет — histogram sub_h;
471 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& k) { auto tmp_key = detail::tuple_to_tuple(k.first, seq2{}); if (low_key <= tmp_key && tmp_key <= high_key) sub_h[k.first] += base_t::operator[](k.first); })
476 Возвращает sub_h
```

<a id="sym-1658783"></a>

## boost::gil::histogram::sub_histogram::__anon1da2c5190402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 471 · function

```
boost::gil::histogram::sub_histogram::__anon1da2c5190402(value_t const& k)
```

Лямбда AST · строки 471–475

```
471 Захват лямбды — [&]
472 Объявляет — auto tmp_key = detail::tuple_to_tuple(k.first, seq2{});
473 Если (low_key <= tmp_key && tmp_key <= high_key)
474   Обновляет sub_h[k.first] операцией += с base_t::operator[](k.first)
```

<a id="sym-1658784"></a>

## boost::gil::histogram::sub_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 481 · function

```
histogram<boost::mp11::mp_at<bin_t,boost::mp11::mp_size_t<Dimensions>>...> boost::gil::histogram::sub_histogram()
```

AST · строки 481–505

```
483 Операция — using index_list = boost::mp11::mp_list_c<std::size_t, Dimensions...>;
484 Объявляет — std::size_t const index_list_size = boost::mp11::mp_size<index_list>::value;
485 Объявляет — std::size_t const histogram_dimension = dimension();
487 Объявляет — std::size_t const min = boost::mp11::mp_min_element<index_list, boost::mp11::mp_less>::value;
490 Объявляет — std::size_t const max = boost::mp11::mp_max_element<index_list, boost::mp11::mp_less>::value;
493 Операция — static_assert( (0 <= min && max < histogram_dimension) && index_list_size < histogram_dimension, "Index out of Range");
497 Объявляет — histogram<boost::mp11::mp_at<bin_t, boost::mp11::mp_size_t<Dimensions>>...> sub_h;
499 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { auto sub_key = detail::tuple_to_tuple(v.first, boost::mp11::index_sequence<Dimensions...>{}); sub_h[sub_key] += base_t::operator[](v.first); })
504 Возвращает sub_h
```

<a id="sym-1658785"></a>

## boost::gil::histogram::sub_histogram::__anon1da2c5190502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 499 · function

```
boost::gil::histogram::sub_histogram::__anon1da2c5190502(value_t const& v)
```

Лямбда AST · строки 499–503

```
499 Захват лямбды — [&]
500 Объявляет — auto sub_key = detail::tuple_to_tuple(v.first, boost::mp11::index_sequence<Dimensions...>{});
502 Обновляет sub_h[sub_key] операцией += с base_t::operator[](v.first)
```

<a id="sym-1658786"></a>

## boost::gil::histogram::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 508 · function

```
void boost::gil::histogram::normalize()
```

AST · строки 508–518

```
510 Объявляет — double sum = 0.0;
511 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { sum += v.second; })
515 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { base_t::operator[](v.first) = v.second / sum; })
```

<a id="sym-1658787"></a>

## boost::gil::histogram::normalize::__anon1da2c5190602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 511 · function

```
boost::gil::histogram::normalize::__anon1da2c5190602(value_t const& v)
```

Лямбда AST · строки 511–513

```
511 Захват лямбды — [&]
512 Обновляет sum операцией += с v.second
```

<a id="sym-1658788"></a>

## boost::gil::histogram::normalize::__anon1da2c5190702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 515 · function

```
boost::gil::histogram::normalize::__anon1da2c5190702(value_t const& v)
```

Лямбда AST · строки 515–517

```
515 Захват лямбды — [&]
516 Записывает в base_t::operator[](v.first) значение v.second / sum
```

<a id="sym-1658789"></a>

## boost::gil::histogram::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 521 · function

```
double boost::gil::histogram::sum() const
```

AST · строки 521–528

```
523 Объявляет — double sum = 0.0;
524 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { sum += v.second; })
527 Возвращает sum
```

<a id="sym-1658790"></a>

## boost::gil::histogram::sum::__anon1da2c5190802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 524 · function

```
boost::gil::histogram::sum::__anon1da2c5190802(value_t const& v)
```

Лямбда AST · строки 524–526

```
524 Захват лямбды — [&]
525 Обновляет sum операцией += с v.second
```

<a id="sym-1658791"></a>

## boost::gil::histogram::min_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 531 · function

```
key_t boost::gil::histogram::min_key() const
```

AST · строки 531–539

```
533 Объявляет — key_t min_key = base_t::begin()->first;
534 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { if (v.first < min_key) min_key = v.first; })
538 Возвращает min_key
```

<a id="sym-1658792"></a>

## boost::gil::histogram::min_key::__anon1da2c5190902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 534 · function

```
boost::gil::histogram::min_key::__anon1da2c5190902(value_t const& v)
```

Лямбда AST · строки 534–537

```
534 Захват лямбды — [&]
535 Если (v.first < min_key)
536   Записывает в min_key значение v.first
```

<a id="sym-1658793"></a>

## boost::gil::histogram::max_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 542 · function

```
key_t boost::gil::histogram::max_key() const
```

AST · строки 542–550

```
544 Объявляет — key_t max_key = base_t::begin()->first;
545 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { if (v.first > max_key) max_key = v.first; })
549 Возвращает max_key
```

<a id="sym-1658794"></a>

## boost::gil::histogram::max_key::__anon1da2c5190a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 545 · function

```
boost::gil::histogram::max_key::__anon1da2c5190a02(value_t const& v)
```

Лямбда AST · строки 545–548

```
545 Захват лямбды — [&]
546 Если (v.first > max_key)
547   Записывает в max_key значение v.first
```

<a id="sym-1658795"></a>

## boost::gil::histogram::sorted_keys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 553 · function

```
std::vector<key_t> boost::gil::histogram::sorted_keys() const
```

AST · строки 553–561

```
555 Объявляет — std::vector<key_t> sorted_keys;
556 Вызывает std::for_each(base_t::begin(), base_t::end(), [&](value_t const& v) { sorted_keys.push_back(v.first); })
559 Вызывает std::sort(sorted_keys.begin(), sorted_keys.end())
560 Возвращает sorted_keys
```

<a id="sym-1658796"></a>

## boost::gil::histogram::sorted_keys::__anon1da2c5190b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 556 · function

```
boost::gil::histogram::sorted_keys::__anon1da2c5190b02(value_t const& v)
```

Лямбда AST · строки 556–558

```
556 Захват лямбды — [&]
557 Вызывает sorted_keys.push_back(v.first)
```

<a id="sym-1658797"></a>

## boost::gil::histogram::make_histogram_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 565 · function

```
key_t boost::gil::histogram::make_histogram_key(Tuple const & t,boost::mp11::index_sequence<I...>) const
```

AST · строки 565–570

```
567 Возвращает std::make_tuple( static_cast<typename boost::mp11::mp_at<bin_t, boost::mp11::mp_size_t<I>>>( std::get<I>(t))...)
```

<a id="sym-1658798"></a>

## boost::gil::histogram::is_tuple_type_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 573 · function

```
bool boost::gil::histogram::is_tuple_type_compatible(boost::mp11::index_sequence<I...>)
```

AST · строки 573–584

```
575 Операция — using tp = boost::mp11::mp_list < typename std::is_convertible < boost::mp11::mp_at<bin_t, boost::mp11::mp_size_t<I>>, typename std::tuple_element<I, Tuple>::type >::type... >;
583 Возвращает boost::mp11::mp_all_of<tp, boost::mp11::mp_to_bool>::value
```

<a id="sym-1658799"></a>

## boost::gil::histogram::is_tuple_size_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 587 · function

```
bool boost::gil::histogram::is_tuple_size_compatible()
```

AST · строки 587–590

```
589 Возвращает (std::tuple_size<Tuple>::value == dimension())
```

<a id="sym-1658800"></a>

## boost::gil::fill_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 608 · prototype

```
void boost::gil::fill_histogram(SrcView const &,Container &)
```

Комментарий исходника

```

\fn void fill_histogram
\ingroup Histogram Algorithms
\tparam SrcView Input image view
\tparam Container Input histogram container
\brief Overload this function to provide support for boost::gil::histogram or
any other external histogram

Example :
\code
histogram<int> h;
fill_histogram(view(img), h);
\endcode
```

<a id="sym-1658801"></a>

## boost::gil::fill_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 632 · function

```
void boost::gil::fill_histogram(SrcView const & srcview,histogram<T...> & hist,std::size_t bin_width=1,bool accumulate=false,bool sparsefill=true,bool applymask=false,std::vector<std::vector<bool>> mask={},typename histogram<T...>::key_type lower=(detail::tuple_limit<typename histogram<T...>::key_type>::min)(),typename histogram<T...>::key_type upper=(detail::tuple_limit<typename histogram<T...>::key_type>::max)(),bool setlimits=false)
```

AST · строки 632–654

```
646 Если (!accumulate)
647   Вызывает hist.clear()
649 Объявляет — detail::filler<histogram<T...>::dimension()> f;
650 Если (!sparsefill)
651   Вызывает f(hist, lower, upper, bin_width)
653 Вызывает hist.template fill<Dimensions...>(srcview, bin_width, applymask, mask, lower, upper, setlimits)
```

<a id="sym-1658802"></a>

## boost::gil::cumulative_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 669 · prototype

```
Container boost::gil::cumulative_histogram(Container const &)
```

Комментарий исходника

```

\fn void cumulative_histogram(Container&)
\ingroup Histogram Algorithms
\tparam Container Input histogram container
\brief Optionally overload this function with any external histogram class

Cumulative histogram is calculated over any arbitrary dimensional
histogram. The only tradeoff could be the runtime complexity which in
the worst case would be max( #pixel_values , #bins ) * #dimensions.
For single dimensional histograms the complexity has been brought down to
#bins * log( #bins ) by sorting the keys and then calculating the cumulative version.
```

<a id="sym-1658803"></a>

## boost::gil::cumulative_histogram

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 672 · function

```
histogram<T...> boost::gil::cumulative_histogram(histogram<T...> const & hist)
```

AST · строки 672–715

```
674 Операция — using check_list = boost::mp11::mp_list<boost::has_less<T>...>;
675 Операция — static_assert( boost::mp11::mp_all_of<check_list, boost::mp11::mp_to_bool>::value, "Cumulative histogram not possible of this type");
679 Операция — using histogram_t = histogram<T...>;
680 Операция — using pair_t = std::pair<typename histogram_t::key_type, typename histogram_t::mapped_type>;
681 Операция — using value_t = typename histogram_t::value_type;
683 Объявляет — histogram_t cumulative_hist;
684 Объявляет — std::size_t const dims = histogram_t::dimension();
685 Если (dims == 1)
687   Объявляет — std::vector<pair_t> sorted_keys(hist.size());
688   Объявляет — std::size_t counter = 0;
689   Вызывает std::for_each(hist.begin(), hist.end(), [&](value_t const& v) { sorted_keys[counter++] = std::make_pair(v.first, v.second); })
692   Вызывает std::sort(sorted_keys.begin(), sorted_keys.end())
693   Объявляет — auto cumulative_counter = static_cast<typename histogram_t::mapped_type>(0);
694   Цикл — for (std::size_t i = 0; i < sorted_keys.size(); ++i)
696     Обновляет cumulative_counter операцией += с sorted_keys[i].second
697     Записывает в cumulative_hist[(sorted_keys[i].first)] значение cumulative_counter
700 Иначе
702   Вызывает std::for_each(hist.begin(), hist.end(), [&](value_t const& v1) { auto cumulative_counter = static_cast<typename histogram_t::mapped_type>(0); std::for_each(hist.begin(), hist.end(), [&](value_t const& v2) { bool comp = detail::tuple_compare( v2.first, v1.first, boost::mp11::make_index_sequence<histogram_t::dimension()>{}); if (comp) cumulative_counter += hist.at(v2.first); }); cumulative_hist[v1.first] = cumulative_counter; })
714 Возвращает cumulative_hist
```

<a id="sym-1658804"></a>

## boost::gil::cumulative_histogram::__anon1da2c5190c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 689 · function

```
boost::gil::cumulative_histogram::__anon1da2c5190c02(value_t const& v)
```

Лямбда AST · строки 689–691

```
689 Захват лямбды — [&]
690 Записывает в sorted_keys[counter++] значение std::make_pair(v.first, v.second)
```

<a id="sym-1658805"></a>

## boost::gil::cumulative_histogram::__anon1da2c5190d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 702 · function

```
boost::gil::cumulative_histogram::__anon1da2c5190d02(value_t const& v1)
```

Лямбда AST · строки 702–712

```
702 Захват лямбды — [&]
703 Объявляет — auto cumulative_counter = static_cast<typename histogram_t::mapped_type>(0);
704 Вызывает std::for_each(hist.begin(), hist.end(), [&](value_t const& v2) { bool comp = detail::tuple_compare( v2.first, v1.first, boost::mp11::make_index_sequence<histogram_t::dimension()>{}); if (comp) cumulative_counter += hist.at(v2.first); })
711 Записывает в cumulative_hist[v1.first] значение cumulative_counter
```

<a id="sym-1658806"></a>

## boost::gil::cumulative_histogram::__anon1da2c5190d02::__anon1da2c5190e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/histogram.hpp, строка 704 · function

```
boost::gil::cumulative_histogram::__anon1da2c5190d02::__anon1da2c5190e02(value_t const& v2)
```

Лямбда AST · строки 704–710

```
704 Захват лямбды — [&]
705 Объявляет — bool comp = detail::tuple_compare( v2.first, v1.first, boost::mp11::make_index_sequence<histogram_t::dimension()>{});
708 Если (comp)
709   Обновляет cumulative_counter операцией += с hist.at(v2.first)
```

<a id="sym-1658807"></a>

## boost::gil::image::dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 58 · function

```
point_t const & boost::gil::image::dimensions() const
```

Возвращает результат _view.dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–58

```
58 Возвращает _view.dimensions()
```

<a id="sym-1658808"></a>

## boost::gil::image::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 59 · function

```
x_coord_t boost::gil::image::width() const
```

Возвращает результат _view.width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает _view.width()
```

<a id="sym-1658809"></a>

## boost::gil::image::height

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 60 · function

```
y_coord_t boost::gil::image::height() const
```

Возвращает результат _view.height без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает _view.height()
```

<a id="sym-1658810"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 62 · function

```
boost::gil::image::image(std::size_t alignment=0,const Alloc alloc_in=Alloc ())
```

AST · строки 62–64

```
63 Инициализирует — : _memory(nullptr), _align_in_bytes(alignment), _alloc(alloc_in), _allocated_bytes( 0 )
64 Пустое тело функции.
```

<a id="sym-1658811"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 67 · function

```
boost::gil::image::image(point_t const & dimensions,std::size_t alignment=0,const Alloc alloc_in=Alloc ())
```

AST · строки 67–73

```
69 Инициализирует — : _memory(nullptr), _align_in_bytes(alignment), _alloc(alloc_in) , _allocated_bytes( 0 )
72 Вызывает allocate_and_default_construct(dimensions)
```

<a id="sym-1658812"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 75 · function

```
boost::gil::image::image(x_coord_t width,y_coord_t height,std::size_t alignment=0,const Alloc alloc_in=Alloc ())
```

AST · строки 75–81

```
77 Инициализирует — : _memory(nullptr), _align_in_bytes(alignment), _alloc(alloc_in) , _allocated_bytes( 0 )
80 Вызывает allocate_and_default_construct(point_t(width,height))
```

<a id="sym-1658813"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 83 · function

```
boost::gil::image::image(point_t const & dimensions,const Pixel & p_in,std::size_t alignment=0,const Alloc alloc_in=Alloc ())
```

AST · строки 83–90

```
86 Инициализирует — : _memory(nullptr), _align_in_bytes(alignment), _alloc(alloc_in) , _allocated_bytes( 0 )
89 Вызывает allocate_and_fill(dimensions, p_in)
```

<a id="sym-1658814"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 92 · function

```
boost::gil::image::image(x_coord_t width,y_coord_t height,const Pixel & p_in,std::size_t alignment=0,const Alloc alloc_in=Alloc ())
```

AST · строки 92–99

```
95 Инициализирует — : _memory(nullptr), _align_in_bytes(alignment), _alloc(alloc_in) , _allocated_bytes ( 0 )
98 Вызывает allocate_and_fill(point_t(width,height),p_in)
```

<a id="sym-1658815"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 101 · function

```
boost::gil::image::image(const image & img)
```

AST · строки 101–105

```
101 Инициализирует — : _memory(nullptr), _align_in_bytes(img._align_in_bytes), _alloc(img._alloc) , _allocated_bytes( img._allocated_bytes )
104 Вызывает allocate_and_copy(img.dimensions(),img._view)
```

<a id="sym-1658816"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 108 · function

```
boost::gil::image::image(const image<P2,IP2,Alloc2> & img)
```

AST · строки 108–112

```
108 Инициализирует — : _memory(nullptr), _align_in_bytes(img._align_in_bytes), _alloc(img._alloc) , _allocated_bytes( img._allocated_bytes )
111 Вызывает allocate_and_copy(img.dimensions(),img._view)
```

<a id="sym-1658817"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 116 · function

```
boost::gil::image::image(const image_view<Loc> & view,std::size_t alignment=0,const Alloc alloc_in=Alloc ())
```

AST · строки 116–122

```
118 Инициализирует — : _memory(nullptr), _align_in_bytes(alignment), _alloc(alloc_in) , _allocated_bytes( 0 )
121 Вызывает allocate_and_copy(view.dimensions(),view)
```

<a id="sym-1658818"></a>

## boost::gil::image::image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 125 · function

```
boost::gil::image::image(image && img)
```

AST · строки 125–136

```
125 Инициализирует — : _view(img._view), _memory(img._memory), _align_in_bytes(img._align_in_bytes), _alloc(std::move(img._alloc)), _allocated_bytes(img._allocated_bytes)
132 Записывает в img._view значение view_t()
133 Записывает в img._memory значение nullptr
134 Записывает в img._align_in_bytes значение 0
135 Записывает в img._allocated_bytes значение 0
```

<a id="sym-1658819"></a>

## boost::gil::image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 138 · function

```
image & boost::gil::image::operator =(const image & img)
```

Границы Ctags · строки 138–148

```
140 Если (dimensions() == img.dimensions())
141   Вызывает copy_pixels(img._view,_view)
142 Иначе
144   Объявляет — image tmp(img);
145   Вызывает swap(tmp)
147 Возвращает *this
```

<a id="sym-1658820"></a>

## boost::gil::image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 151 · function

```
image & boost::gil::image::operator =(const Img & img)
```

Границы Ctags · строки 151–161

```
153 Если (dimensions() == img.dimensions())
154   Вызывает copy_pixels(img._view,_view)
155 Иначе
157   Объявляет — image tmp(img);
158   Вызывает swap(tmp)
160 Возвращает *this
```

<a id="sym-1658821"></a>

## boost::gil::image::exchange_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 175 · function

```
void boost::gil::image::exchange_memory(image & lhs,image & rhs)
```

AST · строки 175–181

```
177 Записывает в lhs._memory значение boost::exchange(rhs._memory, nullptr)
178 Записывает в lhs._align_in_bytes значение boost::exchange(rhs._align_in_bytes, 0)
179 Записывает в lhs._allocated_bytes значение boost::exchange(rhs._allocated_bytes, 0)
180 Записывает в lhs._view значение boost::exchange(rhs._view, image::view_t{})
```

<a id="sym-1658822"></a>

## boost::gil::image::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 183 · function

```
void boost::gil::image::move_assign(image & img,propagate_allocators)
```

AST · строки 183–189

```
185 Вызывает destruct_pixels(_view)
186 Вызывает this->deallocate()
187 Записывает в this->_alloc значение img._alloc
188 Вызывает exchange_memory(*this, img)
```

<a id="sym-1658823"></a>

## boost::gil::image::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 191 · function

```
void boost::gil::image::move_assign(image & img,no_propagate_allocators)
```

AST · строки 191–213

```
192 Если (_alloc == img._alloc)
194   Вызывает destruct_pixels(_view)
195   Вызывает this->deallocate()
196   Вызывает exchange_memory(*this, img)
197 Иначе
199   Если (img._memory)
201     Вызывает allocate_and_copy(img.dimensions(), img._view)
202     Вызывает destruct_pixels(img._view)
203     Вызывает img.deallocate()
204     Записывает в img._view значение image::view_t{}
206   Иначе
208     Вызывает destruct_pixels(this->_view)
209     Вызывает this->deallocate()
210     Записывает в this->_view значение view_t{}
```

<a id="sym-1658824"></a>

## boost::gil::image::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 218 · function

```
image & boost::gil::image::operator =(image && img)
```

Границы Ctags · строки 218–224

```
219 Если (this != std::addressof(img))
221   Вызывает move_assign(img, choose_pocma<allocator_type>{})
223 Возвращает *this
```

<a id="sym-1658825"></a>

## boost::gil::image::~image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 226 · function

```
boost::gil::image::~image()
```

AST · строки 226–230

```
228 Вызывает destruct_pixels(_view)
229 Вызывает deallocate()
```

<a id="sym-1658826"></a>

## boost::gil::image::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 232 · function

```
Alloc & boost::gil::image::allocator()
```

Границы Ctags · строки 232–232

```
232 Возвращает _alloc
```

<a id="sym-1658827"></a>

## boost::gil::image::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 233 · function

```
Alloc const & boost::gil::image::allocator() const
```

Границы Ctags · строки 233–233

```
233 Возвращает _alloc
```

<a id="sym-1658828"></a>

## boost::gil::image::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 235 · function

```
void boost::gil::image::swap(image & img)
```

AST · строки 235–250

```
237 Объявляет — using std::swap;
238 Вызывает swap(_align_in_bytes, img._align_in_bytes)
239 Вызывает swap(_memory, img._memory)
240 Вызывает swap(_view, img._view)
241 Ветка препроцессора — #ifdef BOOST_NO_CXX17_HDR_MEMORY_RESOURCE
242   Вызывает swap(_alloc, img._alloc)
243   Ветка препроцессора — #else
244     Если (std::allocator_traits<Alloc>::propagate_on_container_swap::value)
245       Вызывает swap(_alloc, img._alloc)
246     Иначе
247       Вызывает BOOST_ASSERT(_alloc == img._alloc)
249 Вызывает swap(_allocated_bytes, img._allocated_bytes )
```

<a id="sym-1658829"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 257 · function

```
void boost::gil::image::recreate(point_t const & dims,std::size_t alignment=0)
```

AST · строки 257–275

```
259 Если (dims == _view.dimensions() && _align_in_bytes == alignment)
260   Завершает вызов без значения
262 Записывает в _align_in_bytes значение alignment
264 Если (_allocated_bytes >= total_allocated_size_in_bytes(dims))
266   Вызывает destruct_pixels(_view)
267   Вызывает create_view(dims, std::integral_constant<bool, IsPlanar>())
268   Вызывает default_construct_pixels(_view)
270 Иначе
272   Объявляет — image tmp(dims, alignment);
273   Вызывает swap(tmp)
```

<a id="sym-1658830"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 277 · function

```
void boost::gil::image::recreate(x_coord_t width,y_coord_t height,std::size_t alignment=0)
```

AST · строки 277–280

```
279 Вызывает recreate(point_t(width, height), alignment)
```

<a id="sym-1658831"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 282 · function

```
void boost::gil::image::recreate(point_t const & dims,const Pixel & p_in,std::size_t alignment=0)
```

AST с фрагментами · строки 282–300

```
284 Если (dims == _view.dimensions() && _align_in_bytes == alignment)
285   Завершает вызов без значения
287 Записывает в _align_in_bytes значение alignment
289 Если (_allocated_bytes >= total_allocated_size_in_bytes(dims))
291   Вызывает destruct_pixels(_view)
292   Фрагмент с неоднозначным синтаксисом — create_view(dims, typename std::integral_constant<bool, IsPlanar>())
292   Операция — ;
293   Вызывает uninitialized_fill_pixels(_view, p_in)
295 Иначе
297   Объявляет — image tmp(dims, p_in, alignment);
298   Вызывает swap(tmp)
```

<a id="sym-1658832"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 302 · function

```
void boost::gil::image::recreate(x_coord_t width,y_coord_t height,const Pixel & p_in,std::size_t alignment=0)
```

AST · строки 302–305

```
304 Вызывает recreate( point_t( width, height ), p_in, alignment )
```

<a id="sym-1658833"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 308 · function

```
void boost::gil::image::recreate(point_t const & dims,std::size_t alignment,const Alloc alloc_in)
```

AST · строки 308–326

```
310 Если (dims == _view.dimensions() && _align_in_bytes == alignment && alloc_in == _alloc)
311   Завершает вызов без значения
313 Записывает в _align_in_bytes значение alignment
315 Если (_allocated_bytes >= total_allocated_size_in_bytes(dims))
317   Вызывает destruct_pixels(_view)
318   Вызывает create_view(dims, std::integral_constant<bool, IsPlanar>())
319   Вызывает default_construct_pixels(_view)
321 Иначе
323   Объявляет — image tmp(dims, alignment, alloc_in);
324   Вызывает swap(tmp)
```

<a id="sym-1658834"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 328 · function

```
void boost::gil::image::recreate(x_coord_t width,y_coord_t height,std::size_t alignment,const Alloc alloc_in)
```

AST · строки 328–331

```
330 Вызывает recreate(point_t(width, height), alignment, alloc_in)
```

<a id="sym-1658835"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 333 · function

```
void boost::gil::image::recreate(point_t const & dims,const Pixel & p_in,std::size_t alignment,const Alloc alloc_in)
```

AST · строки 333–351

```
335 Если (dims == _view.dimensions() && _align_in_bytes == alignment && alloc_in == _alloc)
336   Завершает вызов без значения
338 Записывает в _align_in_bytes значение alignment
340 Если (_allocated_bytes >= total_allocated_size_in_bytes(dims))
342   Вызывает destruct_pixels(_view)
343   Вызывает create_view(dims, std::integral_constant<bool, IsPlanar>())
344   Вызывает uninitialized_fill_pixels(_view, p_in)
346 Иначе
348   Объявляет — image tmp(dims, p_in, alignment, alloc_in);
349   Вызывает swap(tmp)
```

<a id="sym-1658836"></a>

## boost::gil::image::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 353 · function

```
void boost::gil::image::recreate(x_coord_t width,y_coord_t height,const Pixel & p_in,std::size_t alignment,const Alloc alloc_in)
```

AST · строки 353–356

```
355 Вызывает recreate(point_t(width, height), p_in, alignment, alloc_in)
```

<a id="sym-1658837"></a>

## boost::gil::image::allocate_and_default_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 369 · function

```
void boost::gil::image::allocate_and_default_construct(point_t const & dimensions)
```

AST · строки 369–377

```
371 Защищённый блок — try
373   Вызывает allocate_(dimensions, std::integral_constant<bool, IsPlanar>())
374   Вызывает default_construct_pixels(_view)
376   Обработчик исключения — catch (...)
376     Вызывает deallocate()
376     Выбрасывает исключение — throw;
```

<a id="sym-1658838"></a>

## boost::gil::image::allocate_and_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 379 · function

```
void boost::gil::image::allocate_and_fill(point_t const & dimensions,Pixel const & p_in)
```

AST · строки 379–387

```
381 Защищённый блок — try
383   Вызывает allocate_(dimensions, std::integral_constant<bool, IsPlanar>())
384   Вызывает uninitialized_fill_pixels(_view, p_in)
386   Обработчик исключения — catch(...)
386     Вызывает deallocate()
386     Выбрасывает исключение — throw;
```

<a id="sym-1658839"></a>

## boost::gil::image::allocate_and_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 390 · function

```
void boost::gil::image::allocate_and_copy(point_t const & dimensions,View const & v)
```

AST · строки 390–398

```
392 Защищённый блок — try
394   Вызывает allocate_(dimensions, std::integral_constant<bool, IsPlanar>())
395   Вызывает uninitialized_copy_pixels(v, _view)
397   Обработчик исключения — catch(...)
397     Вызывает deallocate()
397     Выбрасывает исключение — throw;
```

<a id="sym-1658840"></a>

## boost::gil::image::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 400 · function

```
void boost::gil::image::deallocate()
```

AST · строки 400–404

```
402 Если (_memory && _allocated_bytes > 0)
403   Вызывает _alloc.deallocate(_memory, _allocated_bytes)
```

<a id="sym-1658841"></a>

## boost::gil::image::is_planar_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 406 · function

```
std::size_t boost::gil::image::is_planar_impl(std::size_t const size_in_units,std::size_t const channels_in_image,std::true_type) const
```

AST · строки 406–412

```
411 Возвращает size_in_units * channels_in_image
```

<a id="sym-1658842"></a>

## boost::gil::image::is_planar_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 414 · function

```
std::size_t boost::gil::image::is_planar_impl(std::size_t const size_in_units,std::size_t const,std::false_type) const
```

AST · строки 414–420

```
419 Возвращает size_in_units
```

<a id="sym-1658843"></a>

## boost::gil::image::total_allocated_size_in_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 422 · function

```
std::size_t boost::gil::image::total_allocated_size_in_bytes(point_t const & dimensions) const
```

AST · строки 422–444

```
424 Операция — using x_iterator = typename view_t::x_iterator;
427 Объявляет — constexpr std::size_t _channels_in_image = std::conditional < is_pixel<value_type>::value, num_channels<view_t>, std::integral_constant<std::size_t, 1> >::type::value;
435 Объявляет — std::size_t size_in_units = is_planar_impl( get_row_size_in_memunits(dimensions.x) * dimensions.y, _channels_in_image, std::integral_constant<bool, IsPlanar>());
441 Возвращает ( size_in_units + byte_to_memunit< x_iterator >::value - 1 ) / byte_to_memunit<x_iterator>::value + ( _align_in_bytes > 0 ? _align_in_bytes - 1 : 0 )
```

<a id="sym-1658844"></a>

## boost::gil::image::get_row_size_in_memunits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 446 · function

```
std::size_t boost::gil::image::get_row_size_in_memunits(x_coord_t width) const
```

AST с фрагментами · строки 446–453

```
447 Объявляет — std::size_t size_in_memunits = width*memunit_step(typename view_t::x_iterator());
448 Если (_align_in_bytes>0)
449   Объявляет — std::size_t alignment_in_memunits=_align_in_bytes*byte_to_memunit<typename view_t::x_iterator>::value;
450   Возвращает align(size_in_memunits, alignment_in_memunits)
452 Возвращает size_in_memunits
```

<a id="sym-1658845"></a>

## boost::gil::image::allocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 455 · function

```
void boost::gil::image::allocate_(point_t const & dimensions,std::false_type)
```

AST с фрагментами · строки 455–471

```
458 Записывает в _allocated_bytes значение total_allocated_size_in_bytes(dimensions)
459 Если (_allocated_bytes == 0)
461   Завершает вызов без значения
464 Записывает в _memory значение _alloc.allocate( _allocated_bytes )
466 Объявляет — unsigned char* tmp=(_align_in_bytes>0) ? (unsigned char*)align((std::size_t)_memory,_align_in_bytes) : _memory;
467 Записывает в _view значение view_t(dimensions,typename view_t::locator(typename view_t::x_iterator(tmp), get_row_size_in_memunits(dimensions.x)))
469 Вызывает BOOST_ASSERT(_view.width() == dimensions.x)
470 Вызывает BOOST_ASSERT(_view.height() == dimensions.y)
```

<a id="sym-1658846"></a>

## boost::gil::image::allocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 473 · function

```
void boost::gil::image::allocate_(point_t const & dimensions,std::true_type)
```

AST с фрагментами · строки 473–498

```
476 Объявляет — std::size_t row_size=get_row_size_in_memunits(dimensions.x);
477 Объявляет — std::size_t plane_size=row_size*dimensions.y;
479 Записывает в _allocated_bytes значение total_allocated_size_in_bytes( dimensions )
480 Если (_allocated_bytes == 0)
482   Завершает вызов без значения
485 Записывает в _memory значение _alloc.allocate( _allocated_bytes )
487 Объявляет — unsigned char* tmp=(_align_in_bytes>0) ? (unsigned char*)align((std::size_t)_memory,_align_in_bytes) : _memory;
488 Объявляет — typename view_t::x_iterator first;
489 Цикл — for (std::size_t i = 0; i < num_channels<view_t>::value; ++i)
491   Записывает в dynamic_at_c(first, i) значение (typename channel_type<view_t>::type*)tmp
492   Вызывает memunit_advance(dynamic_at_c(first, i), static_cast<std::ptrdiff_t>(plane_size * i))
494 Записывает в _view значение view_t(dimensions, typename view_t::locator(first, row_size))
496 Вызывает BOOST_ASSERT(_view.width() == dimensions.x)
497 Вызывает BOOST_ASSERT(_view.height() == dimensions.y)
```

<a id="sym-1658847"></a>

## boost::gil::image::create_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 500 · function

```
void boost::gil::image::create_view(point_t const & dims,std::true_type)
```

AST с фрагментами · строки 500–521

```
502 Объявляет — std::size_t row_size=get_row_size_in_memunits(dims.x);
503 Объявляет — std::size_t plane_size=row_size*dims.y;
505 Объявляет — unsigned char* tmp = ( _align_in_bytes > 0 ) ? (unsigned char*) align( (std::size_t) _memory ,_align_in_bytes ) : _memory;
509 Объявляет — typename view_t::x_iterator first;
511 Цикл — for (std::size_t i = 0; i < num_channels<view_t>::value; ++i)
513   Записывает в dynamic_at_c(first, i) значение (typename channel_type<view_t>::type*)tmp
514   Вызывает memunit_advance(dynamic_at_c(first, i), static_cast<std::ptrdiff_t>(plane_size * i))
517 Записывает в _view значение view_t(dims, typename view_t::locator(first, row_size))
519 Вызывает BOOST_ASSERT(_view.width() == dims.x)
520 Вызывает BOOST_ASSERT(_view.height() == dims.y)
```

<a id="sym-1658848"></a>

## boost::gil::image::create_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 523 · function

```
void boost::gil::image::create_view(point_t const & dims,std::false_type)
```

AST с фрагментами · строки 523–538

```
525 Объявляет — unsigned char* tmp = ( _align_in_bytes > 0 ) ? ( unsigned char* ) align( (std::size_t) _memory , _align_in_bytes ) : _memory;
530 Записывает в _view значение view_t( dims , typename view_t::locator( typename view_t::x_iterator( tmp ) , get_row_size_in_memunits( dims.x ) ) )
536 Вызывает BOOST_ASSERT(_view.width() == dims.x)
537 Вызывает BOOST_ASSERT(_view.height() == dims.y)
```

<a id="sym-1658849"></a>

## boost::gil::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 542 · function

```
void boost::gil::swap(image<Pixel,IsPlanar,Alloc> & im1,image<Pixel,IsPlanar,Alloc> & im2)
```

Передаёт управление im1.swap с аргументами im2. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает im1.swap(im2)
```

<a id="sym-1658850"></a>

## boost::gil::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 548 · function

```
bool boost::gil::operator ==(const image<Pixel1,IsPlanar1,Alloc1> & im1,const image<Pixel2,IsPlanar2,Alloc2> & im2)
```

AST · строки 548–553

```
550 Если ((void*)(&im1)==(void*)(&im2))
550   Возвращает true
551 Если (const_view(im1).dimensions()!=const_view(im2).dimensions())
551   Возвращает false
552 Возвращает equal_pixels(const_view(im1),const_view(im2))
```

<a id="sym-1658851"></a>

## boost::gil::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 555 · function

```
bool boost::gil::operator !=(const image<Pixel1,IsPlanar1,Alloc1> & im1,const image<Pixel2,IsPlanar2,Alloc2> & im2)
```

AST · строки 555–555

```
555 Возвращает !(im1==im2)
```

<a id="sym-1658852"></a>

## boost::gil::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 565 · function

```
image<Pixel,IsPlanar,Alloc>::view_t const & boost::gil::view(image<Pixel,IsPlanar,Alloc> & img)
```

AST · строки 565–569

```
568 Возвращает img._view
```

<a id="sym-1658853"></a>

## boost::gil::const_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image.hpp, строка 573 · function

```
image<Pixel,IsPlanar,Alloc>::const_view_t const boost::gil::const_view(const image<Pixel,IsPlanar,Alloc> & img)
```

AST · строки 573–577

```
576 Возвращает static_cast<const typename image<Pixel,IsPlanar,Alloc>::const_view_t>(img._view)
```

<a id="sym-1658854"></a>

## boost::gil::detail::actual_clip_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/adaptive_histogram_equalization.hpp, строка 49 · function

```
double boost::gil::detail::actual_clip_limit(SrcHist const & src_hist,double cliplimit=0.03)
```

AST · строки 49–74

```
51 Объявляет — double epsilon = 1.0;
52 Операция — using value_t = typename SrcHist::value_type;
53 Объявляет — double sum = src_hist.sum();
54 Объявляет — std::size_t num_bins = src_hist.size();
56 Записывает в cliplimit значение sum * cliplimit
57 Объявляет — long low = 0, high = cliplimit, middle = low;
58 Цикл с условием — while (high - low >= 1)
60   Записывает в middle значение (low + high + 1) >> 1
61   Объявляет — long excess = 0;
62   Вызывает std::for_each(src_hist.begin(), src_hist.end(), [&](value_t const& v) { if (v.second > middle) excess += v.second - middle; })
66   Если (std::abs(excess - (cliplimit - middle) * num_bins) < epsilon)
67     Выходит из ближайшего цикла или switch — break;
68   Иначе
68     Если (excess > (cliplimit - middle) * num_bins)
69       Записывает в high значение middle - 1
70     Иначе
71       Записывает в low значение middle + 1
73 Возвращает middle / sum
```

<a id="sym-1658855"></a>

## boost::gil::detail::actual_clip_limit::__anonf34e54290102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/adaptive_histogram_equalization.hpp, строка 62 · function

```
boost::gil::detail::actual_clip_limit::__anonf34e54290102(value_t const& v)
```

Лямбда AST · строки 62–65

```
62 Захват лямбды — [&]
63 Если (v.second > middle)
64   Обновляет excess операцией += с v.second - middle
```

<a id="sym-1658856"></a>

## boost::gil::detail::clip_and_redistribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/adaptive_histogram_equalization.hpp, строка 84 · function

```
void boost::gil::detail::clip_and_redistribute(SrcHist const & src_hist,DstHist & dst_hist,double clip_limit=0.03)
```

AST · строки 84–117

```
86 Операция — using value_t = typename SrcHist::value_type;
87 Объявляет — double sum = src_hist.sum();
88 Объявляет — double actual_clip_value = detail::actual_clip_limit(src_hist, clip_limit);
90 Объявляет — long actual_clip_limit = actual_clip_value * sum;
91 Объявляет — double excess = 0;
92 Вызывает std::for_each(src_hist.begin(), src_hist.end(), [&](value_t const& v) { if (v.second > actual_clip_limit) excess += v.second - actual_clip_limit; })
96 Вызывает std::for_each(src_hist.begin(), src_hist.end(), [&](value_t const& v) { if (v.second >= actual_clip_limit) dst_hist[dst_hist.key_from_tuple(v.first)] = clip_limit * sum; else dst_hist[dst_hist.key_from_tuple(v.first)] = v.second + excess / src_hist.size(); })
102 Объявляет — long rem = long(excess) % src_hist.size();
103 Если (rem == 0)
104   Завершает вызов без значения
105 Объявляет — long period = round(src_hist.size() / rem);
106 Объявляет — std::size_t index = 0;
107 Цикл с условием — while (rem)
109   Если (dst_hist(index) >= clip_limit * sum)
111     Записывает в index значение (index + 1) % src_hist.size()
113   Операция — dst_hist(index)++
114   Операция — rem--
115   Записывает в index значение (index + period) % src_hist.size()
```

<a id="sym-1658857"></a>

## boost::gil::detail::clip_and_redistribute::__anonf34e54290202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/adaptive_histogram_equalization.hpp, строка 92 · function

```
boost::gil::detail::clip_and_redistribute::__anonf34e54290202(value_t const& v)
```

Лямбда AST · строки 92–95

```
92 Захват лямбды — [&]
93 Если (v.second > actual_clip_limit)
94   Обновляет excess операцией += с v.second - actual_clip_limit
```

<a id="sym-1658858"></a>

## boost::gil::detail::clip_and_redistribute::__anonf34e54290302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/adaptive_histogram_equalization.hpp, строка 96 · function

```
boost::gil::detail::clip_and_redistribute::__anonf34e54290302(value_t const& v)
```

Лямбда AST · строки 96–101

```
96 Захват лямбды — [&]
97 Если (v.second >= actual_clip_limit)
98   Записывает в dst_hist[dst_hist.key_from_tuple(v.first)] значение clip_limit * sum
99 Иначе
100   Записывает в dst_hist[dst_hist.key_from_tuple(v.first)] значение v.second + excess / src_hist.size()
```

<a id="sym-1658859"></a>

## boost::gil::non_overlapping_interpolated_clahe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/adaptive_histogram_equalization.hpp, строка 137 · function

```
void boost::gil::non_overlapping_interpolated_clahe(SrcView const & src_view,DstView const & dst_view,std::ptrdiff_t tile_width_x=20,std::ptrdiff_t tile_width_y=20,double clip_limit=0.03,std::size_t bin_width=1.0,bool mask=false,std::vector<std::vector<bool>> src_mask={})
```

AST · строки 137–298

```
147 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
148 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
150 Операция — static_assert( color_spaces_are_compatible< typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type>::value, "Source and destination views must have same color space");
156 Операция — using source_channel_t = typename channel_type<SrcView>::type;
157 Операция — using dst_channel_t = typename channel_type<DstView>::type;
158 Операция — using coord_t = typename SrcView::x_coord_t;
160 Объявляет — std::size_t const channels = num_channels<SrcView>::value;
161 Объявляет — coord_t const width = src_view.width();
162 Объявляет — coord_t const height = src_view.height();
166 Объявляет — std::vector<coord_t> sample_x;
167 Объявляет — coord_t sample_x1 = tile_width_x / 2;
168 Объявляет — coord_t sample_y1 = tile_width_y / 2;
170 Объявляет — auto extend_left = tile_width_x;
171 Объявляет — auto extend_top = tile_width_y;
172 Объявляет — auto extend_right = (tile_width_x - width % tile_width_x) % tile_width_x + tile_width_x;
173 Объявляет — auto extend_bottom = (tile_width_y - height % tile_width_y) % tile_width_y + tile_width_y;
175 Объявляет — auto new_width = width + extend_left + extend_right;
176 Объявляет — auto new_height = height + extend_top + extend_bottom;
178 Объявляет — image<typename SrcView::value_type> padded_img(new_width, new_height);
180 Объявляет — auto top_left_x = tile_width_x;
181 Объявляет — auto top_left_y = tile_width_y;
182 Объявляет — auto bottom_right_x = tile_width_x + width;
183 Объявляет — auto bottom_right_y = tile_width_y + height;
185 Вызывает copy_pixels(src_view, subimage_view(view(padded_img), top_left_x, top_left_y, width, height))
187 Цикл — for (std::size_t k = 0; k < channels; k++)
189   Объявляет — std::vector<histogram<source_channel_t>> prev_row(new_width / tile_width_x), next_row((new_width / tile_width_x));
191   Объявляет — std::vector<std::map<source_channel_t, source_channel_t>> prev_map( new_width / tile_width_x), next_map((new_width / tile_width_x));
195   Объявляет — coord_t prev = 0, next = 1;
196   Объявляет — auto channel_view = nth_channel_view(view(padded_img), k);
198   Цикл — for (std::ptrdiff_t i = top_left_y; i < bottom_right_y; ++i)
200     Если ((i - sample_y1) / tile_width_y >= next || i == top_left_y)
202       Если (i != top_left_y)
204         Записывает в prev значение next
205         Операция — next++
207       Записывает в prev_row значение next_row
208       Записывает в prev_map значение next_map
209       Цикл — for (std::ptrdiff_t j = sample_x1; j < new_width; j += tile_width_x)
211         Объявляет — auto img_view = subimage_view( channel_view, j - sample_x1, next * tile_width_y, std::max<int>( std::min<int>(tile_width_x + j - sample_x1, bottom_right_x) - (j - sample_x1), 0), std::max<int>( std::min<int>((next + 1) * tile_width_y, bottom_right_y) - next * tile_width_y, 0));
222         Вызывает fill_histogram( img_view, next_row[(j - sample_x1) / tile_width_x], bin_width, false, false)
226         Вызывает detail::clip_and_redistribute( next_row[(j - sample_x1) / tile_width_x], next_row[(j - sample_x1) / tile_width_x], clip_limit)
230         Записывает в next_map[(j - sample_x1) / tile_width_x] значение histogram_equalization(next_row[(j - sample_x1) / tile_width_x])
234     Объявляет — bool prev_row_mask = 1, next_row_mask = 1;
235     Если (prev == 0)
236       Записывает в prev_row_mask значение false
237     Иначе
237       Если (next + 1 == new_height / tile_width_y)
238         Записывает в next_row_mask значение false
239     Цикл — for (std::ptrdiff_t j = top_left_x; j < bottom_right_x; ++j)
241       Объявляет — bool prev_col_mask = true, next_col_mask = true;
242       Если ((j - sample_x1) / tile_width_x == 0)
243         Записывает в prev_col_mask значение false
244       Иначе
244         Если ((j - sample_x1) / tile_width_x + 1 == new_width / tile_width_x - 1)
245           Записывает в next_col_mask значение false
248       Объявляет — point_t top_left( (j - sample_x1) / tile_width_x * tile_width_x + sample_x1, prev * tile_width_y + sample_y1);
251       Объявляет — point_t top_right(top_left.x + tile_width_x, top_left.y);
252       Объявляет — point_t bottom_left(top_left.x, top_left.y + tile_width_y);
253       Объявляет — point_t bottom_right(top_left.x + tile_width_x, top_left.y + tile_width_y);
255       Объявляет — long double x_diff = top_right.x - top_left.x;
256       Объявляет — long double y_diff = bottom_left.y - top_left.y;
258       Объявляет — long double x1 = (j - top_left.x) / x_diff;
259       Объявляет — long double x2 = (top_right.x - j) / x_diff;
260       Объявляет — long double y1 = (i - top_left.y) / y_diff;
261       Объявляет — long double y2 = (bottom_left.y - i) / y_diff;
263       Если (prev_row_mask == 0)
264         Записывает в y1 значение 1
265       Иначе
265         Если (next_row_mask == 0)
266           Записывает в y2 значение 1
267       Если (prev_col_mask == 0)
268         Записывает в x1 значение 1
269       Иначе
269         Если (next_col_mask == 0)
270           Записывает в x2 значение 1
272       Объявляет — long double numerator = ((prev_row_mask & prev_col_mask) * x2 * prev_map[(top_left.x - sample_x1) / tile_width_x][channel_view(j, i)] + (prev_row_mask & next_col_mask) * x1 * prev_map[(top_right.x - sample_x1) / tile_width_x][channel_view(j, i)]) * y2 + ((next_row_mask & prev_col_mask) * x2 * next_map[(bottom_left.x - sample_x1) / tile_width_x][channel_view(j, i)] + (next_row_mask & next_col_mask) * x1 * next_map[(bottom_right.x - sample_x1) / tile_width_x][channel_view(j, i)]) * y1;
284       Если (mask && !src_mask[i - top_left_y][j - top_left_x])
286         Записывает в dst_view(j - top_left_x, i - top_left_y) значение channel_convert<dst_channel_t>( static_cast<source_channel_t>(channel_view(i, j)))
290       Иначе
292         Записывает в dst_view(j - top_left_x, i - top_left_y) значение channel_convert<dst_channel_t>(static_cast<source_channel_t>(numerator))
```

<a id="sym-1658860"></a>

## boost::gil::detail::correlate_rows_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 58 · function

```
void boost::gil::detail::correlate_rows_impl(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option,Correlator correlator)
```

AST · строки 58–153

```
65 Вызывает BOOST_ASSERT(src_view.dimensions() == dst_view.dimensions())
66 Вызывает BOOST_ASSERT(kernel.size() != 0)
68 Если (kernel.size() == 1)
71   Вызывает view_multiplies_scalar<PixelAccum>(src_view, *kernel.begin(), dst_view)
72   Завершает вызов без значения
75 Операция — using src_pixel_ref_t = typename pixel_proxy<typename SrcView::value_type>::type;
76 Операция — using dst_pixel_ref_t = typename pixel_proxy<typename DstView::value_type>::type;
77 Операция — using x_coord_t = typename SrcView::x_coord_t;
78 Операция — using y_coord_t = typename SrcView::y_coord_t;
80 Объявляет — x_coord_t const width = src_view.width();
81 Объявляет — y_coord_t const height = src_view.height();
82 Если (width == 0)
83   Завершает вызов без значения
85 Объявляет — PixelAccum acc_zero;
86 Вызывает pixel_zeros_t<PixelAccum>()(acc_zero)
87 Если (option == boundary_option::output_ignore || option == boundary_option::output_zero)
89   Объявляет — typename DstView::value_type dst_zero;
90   Вызывает pixel_assigns_t<PixelAccum, dst_pixel_ref_t>()(acc_zero, dst_zero)
91   Если (width < static_cast<x_coord_t>(kernel.size()))
93     Если (option == boundary_option::output_zero)
94       Вызывает fill_pixels(dst_view, dst_zero)
96   Иначе
98     Объявляет — std::vector<PixelAccum> buffer(width);
99     Цикл — for (y_coord_t y = 0; y < height; ++y)
101       Вызывает assign_pixels(src_view.row_begin(y), src_view.row_end(y), &buffer.front())
102       Объявляет — typename DstView::x_iterator it_dst = dst_view.row_begin(y);
103       Если (option == boundary_option::output_zero)
104         Вызывает std::fill_n(it_dst, kernel.left_size(), dst_zero)
105       Обновляет it_dst операцией += с kernel.left_size()
106       Вызывает correlator(&buffer.front(), &buffer.front() + width + 1 - kernel.size(), kernel.begin(), it_dst)
108       Обновляет it_dst операцией += с width + 1 - kernel.size()
109       Если (option == boundary_option::output_zero)
110         Вызывает std::fill_n(it_dst, kernel.right_size(), dst_zero)
114 Иначе
116   Объявляет — std::vector<PixelAccum> buffer(width + kernel.size() - 1);
117   Цикл — for (y_coord_t y = 0; y < height; ++y)
119     Объявляет — PixelAccum *it_buffer = &buffer.front();
120     Если (option == boundary_option::extend_padded)
122       Вызывает assign_pixels( src_view.row_begin(y) - kernel.left_size(), src_view.row_end(y) + kernel.right_size(), it_buffer)
127     Иначе
127       Если (option == boundary_option::extend_zero)
129         Вызывает std::fill_n(it_buffer, kernel.left_size(), acc_zero)
130         Обновляет it_buffer операцией += с kernel.left_size()
131         Вызывает assign_pixels(src_view.row_begin(y), src_view.row_end(y), it_buffer)
132         Обновляет it_buffer операцией += с width
133         Вызывает std::fill_n(it_buffer, kernel.right_size(), acc_zero)
135       Иначе
135         Если (option == boundary_option::extend_constant)
137           Объявляет — PixelAccum filler;
138           Вызывает pixel_assigns_t<src_pixel_ref_t, PixelAccum>()(*src_view.row_begin(y), filler)
139           Вызывает std::fill_n(it_buffer, kernel.left_size(), filler)
140           Обновляет it_buffer операцией += с kernel.left_size()
141           Вызывает assign_pixels(src_view.row_begin(y), src_view.row_end(y), it_buffer)
142           Обновляет it_buffer операцией += с width
143           Вызывает pixel_assigns_t<src_pixel_ref_t, PixelAccum>()(src_view.row_end(y)[-1], filler)
144           Вызывает std::fill_n(it_buffer, kernel.right_size(), filler)
147     Вызывает correlator( &buffer.front(), &buffer.front() + width, kernel.begin(), dst_view.row_begin(y))
```

<a id="sym-1658861"></a>

## boost::gil::detail::correlator_n::correlator_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 162 · function

```
boost::gil::detail::correlator_n::correlator_n(std::size_t size)
```

AST · строки 162–162

```
162 Инициализирует — : size_(size)
162 Пустое тело функции.
```

<a id="sym-1658862"></a>

## boost::gil::detail::correlator_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 165 · function

```
void boost::gil::detail::correlator_n::operator ()(SrcIterator src_begin,SrcIterator src_end,KernelIterator kernel_begin,DstIterator dst_begin)
```

AST · строки 165–172

```
171 Вызывает correlate_pixels_n<PixelAccum>(src_begin, src_end, kernel_begin, size_, dst_begin)
```

<a id="sym-1658863"></a>

## boost::gil::detail::correlator_k::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 185 · function

```
void boost::gil::detail::correlator_k::operator ()(SrcIterator src_begin,SrcIterator src_end,KernelIterator kernel_begin,DstIterator dst_begin)
```

AST · строки 185–192

```
191 Вызывает correlate_pixels_k<Size, PixelAccum>(src_begin, src_end, kernel_begin, dst_begin)
```

<a id="sym-1658864"></a>

## boost::gil::correlate_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 207 · function

```
BOOST_FORCEINLINE void boost::gil::correlate_rows(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 207–215

```
213 Вызывает detail::correlate_rows_impl<PixelAccum>( src_view, kernel, dst_view, option, detail::correlator_n<PixelAccum>(kernel.size()))
```

<a id="sym-1658865"></a>

## boost::gil::correlate_cols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 227 · function

```
BOOST_FORCEINLINE void boost::gil::correlate_cols(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 227–235

```
233 Вызывает correlate_rows<PixelAccum>( transposed_view(src_view), kernel, transposed_view(dst_view), option)
```

<a id="sym-1658866"></a>

## boost::gil::convolve_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 246 · function

```
BOOST_FORCEINLINE void boost::gil::convolve_rows(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 246–253

```
252 Вызывает correlate_rows<PixelAccum>(src_view, reverse_kernel(kernel), dst_view, option)
```

<a id="sym-1658867"></a>

## boost::gil::convolve_cols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 265 · function

```
BOOST_FORCEINLINE void boost::gil::convolve_cols(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 265–273

```
271 Вызывает convolve_rows<PixelAccum>( transposed_view(src_view), kernel, transposed_view(dst_view), option)
```

<a id="sym-1658868"></a>

## boost::gil::correlate_rows_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 284 · function

```
BOOST_FORCEINLINE void boost::gil::correlate_rows_fixed(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 284–292

```
290 Операция — using correlator = detail::correlator_k<Kernel::static_size, PixelAccum>;
291 Вызывает detail::correlate_rows_impl<PixelAccum>(src_view, kernel, dst_view, option, correlator{})
```

<a id="sym-1658869"></a>

## boost::gil::correlate_cols_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 304 · function

```
BOOST_FORCEINLINE void boost::gil::correlate_cols_fixed(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 304–312

```
310 Вызывает correlate_rows_fixed<PixelAccum>( transposed_view(src_view), kernel, transposed_view(dst_view), option)
```

<a id="sym-1658870"></a>

## boost::gil::convolve_rows_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 323 · function

```
BOOST_FORCEINLINE void boost::gil::convolve_rows_fixed(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 323–330

```
329 Вызывает correlate_rows_fixed<PixelAccum>(src_view, reverse_kernel(kernel), dst_view, option)
```

<a id="sym-1658871"></a>

## boost::gil::convolve_cols_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 342 · function

```
BOOST_FORCEINLINE void boost::gil::convolve_cols_fixed(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 342–350

```
348 Вызывает convolve_rows_fixed<PixelAccum>( transposed_view(src_view), kernel, transposed_view(dst_view), option)
```

<a id="sym-1658872"></a>

## boost::gil::detail::convolve_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 365 · function

```
BOOST_FORCEINLINE void boost::gil::detail::convolve_1d(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view,boundary_option option=boundary_option::extend_zero)
```

AST · строки 365–373

```
371 Вызывает convolve_rows<PixelAccum>(src_view, kernel, dst_view, option)
372 Вызывает convolve_cols<PixelAccum>(dst_view, kernel, dst_view, option)
```

<a id="sym-1658873"></a>

## boost::gil::detail::convolve_2d_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 376 · function

```
void boost::gil::detail::convolve_2d_impl(SrcView const & src_view,DstView const & dst_view,Kernel const & kernel)
```

AST · строки 376–410

```
378 Объявляет — int flip_ker_row, flip_ker_col, row_boundary, col_boundary;
379 Объявляет — float aux_total;
380 Цикл — for (std::ptrdiff_t view_row = 0; view_row < src_view.height(); ++view_row)
382   Цикл — for (std::ptrdiff_t view_col = 0; view_col < src_view.width(); ++view_col)
384     Записывает в aux_total значение 0.0f
385     Цикл — for (std::size_t kernel_row = 0; kernel_row < kernel.size(); ++kernel_row)
387       Записывает в flip_ker_row значение kernel.size() - 1 - kernel_row
389       Цикл — for (std::size_t kernel_col = 0; kernel_col < kernel.size(); ++kernel_col)
391         Записывает в flip_ker_col значение kernel.size() - 1 - kernel_col
394         Записывает в row_boundary значение view_row + (kernel.center_y() - flip_ker_row)
395         Записывает в col_boundary значение view_col + (kernel.center_x() - flip_ker_col)
398         Если (row_boundary >= 0 && row_boundary < src_view.height() && col_boundary >= 0 && col_boundary < src_view.width())
401           Обновляет aux_total операцией += с src_view(col_boundary, row_boundary)[0] * kernel.at(flip_ker_col, flip_ker_row)
407     Записывает в dst_view(view_col, view_row) значение aux_total
```

<a id="sym-1658874"></a>

## boost::gil::detail::convolve_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/convolve.hpp, строка 420 · function

```
void boost::gil::detail::convolve_2d(SrcView const & src_view,Kernel const & kernel,DstView const & dst_view)
```

AST · строки 420–441

```
422 Вызывает BOOST_ASSERT(src_view.dimensions() == dst_view.dimensions())
423 Вызывает BOOST_ASSERT(kernel.size() != 0)
425 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
426 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
427 Операция — static_assert(color_spaces_are_compatible < typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type >::value, "Source and destination views must have pixels with the same color space");
433 Цикл — for (std::size_t i = 0; i < src_view.num_channels(); i++)
435   Вызывает detail::convolve_2d_impl( nth_channel_view(src_view, i), nth_channel_view(dst_view, i), kernel )
```

<a id="sym-1658875"></a>

## boost::gil::box_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/filter.hpp, строка 27 · function

```
void boost::gil::box_filter(SrcView const & src_view,DstView const & dst_view,std::size_t kernel_size,long int anchor=-1,bool normalize=true,boundary_option option=boundary_option::extend_zero)
```

AST · строки 27–55

```
36 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
37 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
38 Операция — static_assert(color_spaces_are_compatible < typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type >::value, "Source and destination views must have pixels with the same color space");
44 Объявляет — std::vector<float> kernel_values;
45 Если (normalize)
45   Вызывает kernel_values.resize(kernel_size, 1.0f / float(kernel_size))
46 Иначе
46   Вызывает kernel_values.resize(kernel_size, 1.0f)
48 Если (anchor == -1)
48   Записывает в anchor значение static_cast<int>(kernel_size / 2)
49 Объявляет — kernel_1d<float> kernel(kernel_values.begin(), kernel_size, anchor);
51 Вызывает detail::convolve_1d < pixel<float, typename SrcView::value_type::layout_t> >(src_view, kernel, dst_view, option)
```

<a id="sym-1658876"></a>

## boost::gil::blur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/filter.hpp, строка 58 · function

```
void boost::gil::blur(SrcView const & src_view,DstView const & dst_view,std::size_t kernel_size,long int anchor=-1,boundary_option option=boundary_option::extend_zero)
```

Передаёт управление box_filter с аргументами src_view, dst_view, kernel_size, anchor, true, option. Сам вызов записан как отдельная инструкция.

AST · строки 58–67

```
66 Вызывает box_filter(src_view, dst_view, kernel_size, anchor, true, option)
```

<a id="sym-1658877"></a>

## boost::gil::detail::filter_median_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/filter.hpp, строка 73 · function

```
void boost::gil::detail::filter_median_impl(SrcView const & src_view,DstView const & dst_view,std::size_t kernel_size)
```

AST · строки 73–101

```
75 Объявляет — std::size_t half_kernel_size = kernel_size / 2;
78 Операция — using src_channel_t = typename channel_type<SrcView>::type;
80 Объявляет — std::vector<src_channel_t> values;
81 Вызывает values.reserve(kernel_size * kernel_size)
83 Цикл — for (std::ptrdiff_t y = 0; y < src_view.height(); y++)
85   Объявляет — typename DstView::x_iterator dst_it = dst_view.row_begin(y);
87   Цикл — for (std::ptrdiff_t x = 0; x < src_view.width(); x++)
89     Объявляет — auto sub_view = subimage_view( src_view, x - half_kernel_size, y - half_kernel_size, kernel_size, kernel_size );
95     Вызывает values.assign(sub_view.begin(), sub_view.end())
97     Вызывает std::nth_element(values.begin(), values.begin() + (values.size() / 2), values.end())
98     Записывает в dst_it[x] значение values[values.size() / 2]
```

<a id="sym-1658878"></a>

## boost::gil::median_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/filter.hpp, строка 105 · function

```
void boost::gil::median_filter(SrcView const & src_view,DstView const & dst_view,std::size_t kernel_size)
```

AST · строки 105–135

```
107 Операция — static_assert(color_spaces_are_compatible < typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type >::value, "Source and destination views must have pixels with the same color space");
113 Объявляет — std::size_t half_kernel_size = kernel_size / 2;
114 Объявляет — auto extended_img = extend_boundary( src_view, half_kernel_size, boundary_option::extend_constant );
119 Объявляет — auto extended_view = subimage_view( view(extended_img), half_kernel_size, half_kernel_size, src_view.width(), src_view.height() );
127 Цикл — for (std::size_t channel = 0; channel < extended_view.num_channels(); channel++)
129   Вызывает detail::filter_median_impl( nth_channel_view(extended_view, channel), nth_channel_view(dst_view, channel), kernel_size )
```

<a id="sym-1658879"></a>

## boost::gil::compute_harris_responses

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/harris.hpp, строка 34 · function

```
void boost::gil::compute_harris_responses(boost::gil::gray32f_view_t m11,boost::gil::gray32f_view_t m12_21,boost::gil::gray32f_view_t m22,boost::gil::detail::kernel_2d<T,Allocator> weights,float k,boost::gil::gray32f_view_t harris_response)
```

AST · строки 34–79

```
42 Если (m11.dimensions() != m12_21.dimensions() || m12_21.dimensions() != m22.dimensions())
43   Выбрасывает исключение — throw std::invalid_argument("m prefixed arguments must represent" " tensor from the same image");
47 Объявляет — std::ptrdiff_t const window_length = weights.size();
48 Объявляет — auto const width = m11.width();
49 Объявляет — auto const height = m11.height();
50 Объявляет — auto const half_length = window_length / 2;
52 Цикл — for (auto y = half_length; y < height - half_length; ++y)
54   Цикл — for (auto x = half_length; x < width - half_length; ++x)
56     Объявляет — float ddxx = 0;
57     Объявляет — float dxdy = 0;
58     Объявляет — float ddyy = 0;
59     Цикл — for (gil::gray32f_view_t::coord_t y_kernel = 0; y_kernel < window_length; ++y_kernel)
62       Цикл — for (gil::gray32f_view_t::coord_t x_kernel = 0; x_kernel < window_length; ++x_kernel)
65         Обновляет ddxx операцией += с m11(x + x_kernel - half_length, y + y_kernel - half_length) .at(std::integral_constant<int, 0>{}) * weights.at(x_kernel, y_kernel)
67         Обновляет dxdy операцией += с m12_21(x + x_kernel - half_length, y + y_kernel - half_length) .at(std::integral_constant<int, 0>{}) * weights.at(x_kernel, y_kernel)
69         Обновляет ddyy операцией += с m22(x + x_kernel - half_length, y + y_kernel - half_length) .at(std::integral_constant<int, 0>{}) * weights.at(x_kernel, y_kernel)
73     Объявляет — auto det = (ddxx * ddyy) - dxdy * dxdy;
74     Объявляет — auto trace = ddxx + ddyy;
75     Объявляет — auto harris_value = det - k * trace * trace;
76     Записывает в harris_response(x, y).at(std::integral_constant<int, 0>{}) значение harris_value
```

<a id="sym-1658880"></a>

## boost::gil::compute_hessian_responses

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/hessian.hpp, строка 27 · function

```
void boost::gil::compute_hessian_responses(GradientView ddxx,GradientView dxdy,GradientView ddyy,const detail::kernel_2d<T,Allocator> & weights,OutputView dst)
```

AST · строки 27–76

```
34 Если (ddxx.dimensions() != ddyy.dimensions() || ddyy.dimensions() != dxdy.dimensions() || dxdy.dimensions() != dst.dimensions() || weights.center_x() != weights.center_y())
39   Выбрасывает исключение — throw std::invalid_argument("dimensions of views are not the same" " or weights don't have equal width and height" " or weights' dimensions are not odd");
44 Операция — using pixel_t = typename std::remove_reference<decltype(std::declval<OutputView>()(0, 0))>::type;
46 Операция — using channel_t = typename std::remove_reference < decltype(std::declval<pixel_t>().at(std::integral_constant<int, 0>{})) >::type;
52 Объявляет — auto center = weights.center_y();
53 Цикл — for (auto y = center; y < dst.height() - center; ++y)
55   Цикл — for (auto x = center; x < dst.width() - center; ++x)
57     Объявляет — auto ddxx_i = channel_t();
58     Объявляет — auto ddyy_i = channel_t();
59     Объявляет — auto dxdy_i = channel_t();
60     Цикл — for (typename OutputView::coord_t w_y = 0; w_y < static_cast<std::ptrdiff_t>(weights.size()); ++w_y)
62       Цикл — for (typename OutputView::coord_t w_x = 0; w_x < static_cast<std::ptrdiff_t>(weights.size()); ++w_x)
64         Обновляет ddxx_i операцией += с ddxx(x + w_x - center, y + w_y - center) .at(std::integral_constant<int, 0>{}) * weights.at(w_x, w_y)
66         Обновляет ddyy_i операцией += с ddyy(x + w_x - center, y + w_y - center) .at(std::integral_constant<int, 0>{}) * weights.at(w_x, w_y)
68         Обновляет dxdy_i операцией += с dxdy(x + w_x - center, y + w_y - center) .at(std::integral_constant<int, 0>{}) * weights.at(w_x, w_y)
72     Объявляет — auto determinant = ddxx_i * ddyy_i - dxdy_i * dxdy_i;
73     Записывает в dst(x, y).at(std::integral_constant<int, 0>{}) значение determinant
```

<a id="sym-1658881"></a>

## boost::gil::histogram_equalization

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_equalization.hpp, строка 44 · function

```
std::map<SrcKeyType,SrcKeyType> boost::gil::histogram_equalization(histogram<SrcKeyType> const & src_hist)
```

AST · строки 44–49

```
47 Объявляет — histogram<SrcKeyType> dst_hist;
48 Возвращает histogram_equalization(src_hist, dst_hist)
```

<a id="sym-1658882"></a>

## boost::gil::histogram_equalization

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_equalization.hpp, строка 62 · function

```
std::map<SrcKeyType,DstKeyType> boost::gil::histogram_equalization(histogram<SrcKeyType> const & src_hist,histogram<DstKeyType> & dst_hist)
```

AST · строки 62–86

```
65 Операция — static_assert( std::is_integral<SrcKeyType>::value && std::is_integral<DstKeyType>::value, "Source and destination histogram types are not appropriate");
70 Операция — using value_t = typename histogram<SrcKeyType>::value_type;
71 Вызывает dst_hist.clear()
72 Объявляет — double sum = src_hist.sum();
73 Объявляет — SrcKeyType min_key = (std::numeric_limits<DstKeyType>::min)();
74 Объявляет — SrcKeyType max_key = (std::numeric_limits<DstKeyType>::max)();
75 Объявляет — auto cumltv_srchist = cumulative_histogram(src_hist);
76 Объявляет — std::map<SrcKeyType, DstKeyType> color_map;
77 Вызывает std::for_each(cumltv_srchist.begin(), cumltv_srchist.end(), [&](value_t const& v) { DstKeyType trnsfrmd_key = static_cast<DstKeyType>((v.second * (max_key - min_key)) / sum + min_key); color_map[std::get<0>(v.first)] = trnsfrmd_key; })
82 Вызывает std::for_each(src_hist.begin(), src_hist.end(), [&](value_t const& v) { dst_hist[color_map[std::get<0>(v.first)]] += v.second; })
85 Возвращает color_map
```

<a id="sym-1658883"></a>

## boost::gil::histogram_equalization::__anonb914f01c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_equalization.hpp, строка 77 · function

```
boost::gil::histogram_equalization::__anonb914f01c0102(value_t const& v)
```

Лямбда AST · строки 77–81

```
77 Захват лямбды — [&]
78 Объявляет — DstKeyType trnsfrmd_key = static_cast<DstKeyType>((v.second * (max_key - min_key)) / sum + min_key);
80 Записывает в color_map[std::get<0>(v.first)] значение trnsfrmd_key
```

<a id="sym-1658884"></a>

## boost::gil::histogram_equalization::__anonb914f01c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_equalization.hpp, строка 82 · function

```
boost::gil::histogram_equalization::__anonb914f01c0202(value_t const& v)
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [&]
83 Обновляет dst_hist[color_map[std::get<0>(v.first)]] операцией += с v.second
```

<a id="sym-1658885"></a>

## boost::gil::histogram_equalization

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_equalization.hpp, строка 99 · function

```
void boost::gil::histogram_equalization(SrcView const & src_view,DstView const & dst_view,std::size_t bin_width=1,bool mask=false,std::vector<std::vector<bool>> src_mask={})
```

AST · строки 99–146

```
106 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
107 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
109 Операция — static_assert( color_spaces_are_compatible< typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type>::value, "Source and destination views must have same color space");
116 Операция — using source_channel_t = typename channel_type<SrcView>::type;
117 Операция — using dst_channel_t = typename channel_type<DstView>::type;
118 Операция — using coord_t = typename SrcView::x_coord_t;
120 Объявляет — std::size_t const channels = num_channels<SrcView>::value;
121 Объявляет — coord_t const width = src_view.width();
122 Объявляет — coord_t const height = src_view.height();
123 Объявляет — std::size_t pixel_max = (std::numeric_limits<dst_channel_t>::max)();
124 Объявляет — std::size_t pixel_min = (std::numeric_limits<dst_channel_t>::min)();
126 Цикл — for (std::size_t i = 0; i < channels; i++)
128   Объявляет — histogram<source_channel_t> h;
129   Вызывает fill_histogram(nth_channel_view(src_view, i), h, bin_width, false, false, mask, src_mask)
130   Вызывает h.normalize()
131   Объявляет — auto h2 = cumulative_histogram(h);
132   Цикл — for (std::ptrdiff_t src_y = 0; src_y < height; ++src_y)
134     Объявляет — auto src_it = nth_channel_view(src_view, i).row_begin(src_y);
135     Объявляет — auto dst_it = nth_channel_view(dst_view, i).row_begin(src_y);
136     Цикл — for (std::ptrdiff_t src_x = 0; src_x < width; ++src_x)
138       Если (mask && !src_mask[src_y][src_x])
139         Записывает в dst_it[src_x][0] значение channel_convert<dst_channel_t>(src_it[src_x][0])
140       Иначе
141         Записывает в dst_it[src_x][0] значение static_cast<dst_channel_t>( h2[src_it[src_x][0]] * (pixel_max - pixel_min) + pixel_min)
```

<a id="sym-1658886"></a>

## boost::gil::histogram_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_matching.hpp, строка 46 · function

```
std::map<SrcKeyType,SrcKeyType> boost::gil::histogram_matching(histogram<SrcKeyType> const & src_hist,histogram<RefKeyType> const & ref_hist)
```

AST · строки 46–51

```
49 Объявляет — histogram<SrcKeyType> dst_hist;
50 Возвращает histogram_matching(src_hist, ref_hist, dst_hist)
```

<a id="sym-1658887"></a>

## boost::gil::histogram_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_matching.hpp, строка 66 · function

```
std::map<SrcKeyType,DstKeyType> boost::gil::histogram_matching(histogram<SrcKeyType> const & src_hist,histogram<RefKeyType> const & ref_hist,histogram<DstKeyType> & dst_hist)
```

AST · строки 66–119

```
72 Операция — static_assert( std::is_integral<SrcKeyType>::value && std::is_integral<RefKeyType>::value && std::is_integral<DstKeyType>::value, "Source, Refernce or Destination histogram type is not appropriate.");
78 Операция — using value_t = typename histogram<SrcKeyType>::value_type;
79 Вызывает dst_hist.clear()
80 Объявляет — double src_sum = src_hist.sum();
81 Объявляет — double ref_sum = ref_hist.sum();
82 Объявляет — auto cumltv_srchist = cumulative_histogram(src_hist);
83 Объявляет — auto cumltv_refhist = cumulative_histogram(ref_hist);
84 Объявляет — std::map<SrcKeyType, RefKeyType> inverse_mapping;
86 Объявляет — std::vector<typename histogram<RefKeyType>::key_type> src_keys, ref_keys;
87 Записывает в src_keys значение src_hist.sorted_keys()
88 Записывает в ref_keys значение ref_hist.sorted_keys()
89 Объявляет — std::ptrdiff_t start = ref_keys.size() - 1;
90 Объявляет — RefKeyType ref_max;
91 Если (start >= 0)
92   Записывает в ref_max значение std::get<0>(ref_keys[start])
94 Цикл — for (std::ptrdiff_t j = src_keys.size() - 1; j >= 0; --j)
96   Объявляет — double src_val = (cumltv_srchist[src_keys[j]] * ref_sum) / src_sum;
97   Цикл с условием — while (cumltv_refhist[ref_keys[start]] > src_val && start > 0)
99     Операция — start--
101   Если (std::abs(cumltv_refhist[ref_keys[start]] - src_val) > std::abs(cumltv_refhist(std::min<RefKeyType>(ref_max, std::get<0>(ref_keys[start + 1]))) - src_val))
105     Записывает в inverse_mapping[std::get<0>(src_keys[j])] значение std::min<RefKeyType>(ref_max, std::get<0>(ref_keys[start + 1]))
108   Иначе
110     Записывает в inverse_mapping[std::get<0>(src_keys[j])] значение std::get<0>(ref_keys[start])
112   Если (j == 0)
113     Выходит из ближайшего цикла или switch — break;
115 Вызывает std::for_each(src_hist.begin(), src_hist.end(), [&](value_t const& v) { dst_hist[inverse_mapping[std::get<0>(v.first)]] += v.second; })
118 Возвращает inverse_mapping
```

<a id="sym-1658888"></a>

## boost::gil::histogram_matching::__anonfc3e03910102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_matching.hpp, строка 115 · function

```
boost::gil::histogram_matching::__anonfc3e03910102(value_t const& v)
```

Лямбда AST · строки 115–117

```
115 Захват лямбды — [&]
116 Обновляет dst_hist[inverse_mapping[std::get<0>(v.first)]] операцией += с v.second
```

<a id="sym-1658889"></a>

## boost::gil::histogram_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/histogram_matching.hpp, строка 135 · function

```
void boost::gil::histogram_matching(SrcView const & src_view,ReferenceView const & ref_view,DstView const & dst_view,std::size_t bin_width=1,bool mask=false,std::vector<std::vector<bool>> src_mask={},std::vector<std::vector<bool>> ref_mask={})
```

AST · строки 135–201

```
144 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
145 Вызывает gil_function_requires<ImageViewConcept<ReferenceView>>()
146 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
148 Операция — static_assert( color_spaces_are_compatible< typename color_space_type<SrcView>::type, typename color_space_type<ReferenceView>::type>::value, "Source and reference view must have same color space");
154 Операция — static_assert( color_spaces_are_compatible< typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type>::value, "Source and destination view must have same color space");
161 Операция — using source_channel_t = typename channel_type<SrcView>::type;
162 Операция — using ref_channel_t = typename channel_type<ReferenceView>::type;
163 Операция — using dst_channel_t = typename channel_type<DstView>::type;
164 Операция — using coord_t = typename SrcView::x_coord_t;
166 Объявляет — std::size_t const channels = num_channels<SrcView>::value;
167 Объявляет — coord_t const width = src_view.width();
168 Объявляет — coord_t const height = src_view.height();
169 Объявляет — source_channel_t src_pixel_min = (std::numeric_limits<source_channel_t>::min)();
170 Объявляет — source_channel_t src_pixel_max = (std::numeric_limits<source_channel_t>::max)();
171 Объявляет — ref_channel_t ref_pixel_min = (std::numeric_limits<ref_channel_t>::min)();
172 Объявляет — ref_channel_t ref_pixel_max = (std::numeric_limits<ref_channel_t>::max)();
174 Цикл — for (std::size_t i = 0; i < channels; i++)
176   Объявляет — histogram<source_channel_t> src_histogram;
177   Объявляет — histogram<ref_channel_t> ref_histogram;
178   Вызывает fill_histogram( nth_channel_view(src_view, i), src_histogram, bin_width, false, false, mask, src_mask, std::tuple<source_channel_t>(src_pixel_min), std::tuple<source_channel_t>(src_pixel_max), true)
182   Вызывает fill_histogram( nth_channel_view(ref_view, i), ref_histogram, bin_width, false, false, mask, ref_mask, std::tuple<ref_channel_t>(ref_pixel_min), std::tuple<ref_channel_t>(ref_pixel_max), true)
186   Объявляет — auto inverse_mapping = histogram_matching(src_histogram, ref_histogram);
187   Цикл — for (std::ptrdiff_t src_y = 0; src_y < height; ++src_y)
189     Объявляет — auto src_it = nth_channel_view(src_view, i).row_begin(src_y);
190     Объявляет — auto dst_it = nth_channel_view(dst_view, i).row_begin(src_y);
191     Цикл — for (std::ptrdiff_t src_x = 0; src_x < width; ++src_x)
193       Если (mask && !src_mask[src_y][src_x])
194         Записывает в dst_it[src_x][0] значение src_it[src_x][0]
195       Иначе
196         Записывает в dst_it[src_x][0] значение static_cast<dst_channel_t>(inverse_mapping[src_it[src_x][0]])
```

<a id="sym-1658890"></a>

## boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 40 · prototype

```
boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1658891"></a>

## boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 42 · function

```
boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor(std::size_t center)
```

AST · строки 42–46

```
43 Инициализирует — : center_(center)
45 Вызывает BOOST_ASSERT(center_ < this->size())
```

<a id="sym-1658892"></a>

## boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 48 · function

```
boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor(std::size_t size,std::size_t center)
```

AST · строки 48–53

```
49 Инициализирует — : Core(size) , center_(center)
51 Вызывает BOOST_ASSERT(this->size() > 0)
52 Вызывает BOOST_ASSERT(center_ < this->size())
```

<a id="sym-1658893"></a>

## boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 55 · function

```
boost::gil::detail::kernel_1d_adaptor::kernel_1d_adaptor(kernel_1d_adaptor const & other)
```

AST · строки 55–60

```
56 Инициализирует — : Core(other), center_(other.center_)
58 Вызывает BOOST_ASSERT(this->size() > 0)
59 Вызывает BOOST_ASSERT(center_ < this->size())
```

<a id="sym-1658894"></a>

## boost::gil::detail::kernel_1d_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 62 · function

```
kernel_1d_adaptor & boost::gil::detail::kernel_1d_adaptor::operator =(kernel_1d_adaptor const & other)
```

Границы Ctags · строки 62–67

```
64 Вызывает Core::operator=(other)
65 Записывает в center_ значение other.center_
66 Возвращает *this
```

<a id="sym-1658895"></a>

## boost::gil::detail::kernel_1d_adaptor::left_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 69 · function

```
std::size_t boost::gil::detail::kernel_1d_adaptor::left_size() const
```

AST · строки 69–73

```
71 Вызывает BOOST_ASSERT(center_ < this->size())
72 Возвращает center_
```

<a id="sym-1658896"></a>

## boost::gil::detail::kernel_1d_adaptor::right_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 75 · function

```
std::size_t boost::gil::detail::kernel_1d_adaptor::right_size() const
```

AST · строки 75–79

```
77 Вызывает BOOST_ASSERT(center_ < this->size())
78 Возвращает this->size() - center_ - 1
```

<a id="sym-1658897"></a>

## boost::gil::detail::kernel_1d_adaptor::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 81 · function

```
std::size_t & boost::gil::detail::kernel_1d_adaptor::center()
```

AST · строки 81–85

```
83 Вызывает BOOST_ASSERT(center_ < this->size())
84 Возвращает center_
```

<a id="sym-1658898"></a>

## boost::gil::detail::kernel_1d_adaptor::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 87 · function

```
std::size_t const & boost::gil::detail::kernel_1d_adaptor::center() const
```

AST · строки 87–91

```
89 Вызывает BOOST_ASSERT(center_ < this->size())
90 Возвращает center_
```

<a id="sym-1658899"></a>

## boost::gil::kernel_1d::kernel_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 106 · prototype

```
boost::gil::kernel_1d::kernel_1d()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1658900"></a>

## boost::gil::kernel_1d::kernel_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 107 · function

```
boost::gil::kernel_1d::kernel_1d(std::size_t size,std::size_t center)
```

AST · строки 107–107

```
107 Инициализирует — : parent_t(size, center)
107 Пустое тело функции.
```

<a id="sym-1658901"></a>

## boost::gil::kernel_1d::kernel_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 110 · function

```
boost::gil::kernel_1d::kernel_1d(FwdIterator elements,std::size_t size,std::size_t center)
```

AST · строки 110–114

```
111 Инициализирует — : parent_t(size, center)
113 Вызывает detail::copy_n(elements, size, this->begin())
```

<a id="sym-1658902"></a>

## boost::gil::kernel_1d::kernel_1d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 116 · function

```
boost::gil::kernel_1d::kernel_1d(kernel_1d const & other)
```

AST · строки 116–116

```
116 Инициализирует — : parent_t(other)
116 Пустое тело функции.
```

<a id="sym-1658903"></a>

## boost::gil::kernel_1d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 117 · prototype

```
kernel_1d & boost::gil::kernel_1d::operator =(kernel_1d const & other)
```

Явное объявление · строки 117–117

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1658904"></a>

## boost::gil::kernel_1d_fixed::kernel_1d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 130 · prototype

```
boost::gil::kernel_1d_fixed::kernel_1d_fixed()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1658905"></a>

## boost::gil::kernel_1d_fixed::kernel_1d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 131 · function

```
boost::gil::kernel_1d_fixed::kernel_1d_fixed(std::size_t center)
```

AST · строки 131–131

```
131 Инициализирует — : parent_t(center)
131 Пустое тело функции.
```

<a id="sym-1658906"></a>

## boost::gil::kernel_1d_fixed::kernel_1d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 134 · function

```
boost::gil::kernel_1d_fixed::kernel_1d_fixed(FwdIterator elements,std::size_t center)
```

AST · строки 134–138

```
135 Инициализирует — : parent_t(center)
137 Вызывает detail::copy_n(elements, Size, this->begin())
```

<a id="sym-1658907"></a>

## boost::gil::kernel_1d_fixed::kernel_1d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 140 · function

```
boost::gil::kernel_1d_fixed::kernel_1d_fixed(kernel_1d_fixed const & other)
```

AST · строки 140–140

```
140 Инициализирует — : parent_t(other)
140 Пустое тело функции.
```

<a id="sym-1658908"></a>

## boost::gil::kernel_1d_fixed::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 141 · prototype

```
kernel_1d_fixed & boost::gil::kernel_1d_fixed::operator =(kernel_1d_fixed const & other)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1658909"></a>

## boost::gil::reverse_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 151 · function

```
Kernel boost::gil::reverse_kernel(Kernel const & kernel)
```

AST · строки 151–157

```
153 Объявляет — Kernel result(kernel);
154 Записывает в result.center() значение kernel.right_size()
155 Вызывает std::reverse(result.begin(), result.end())
156 Возвращает result
```

<a id="sym-1658910"></a>

## boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 166 · prototype

```
boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1658911"></a>

## boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 168 · function

```
boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor(std::size_t center_y,std::size_t center_x)
```

AST · строки 168–172

```
169 Инициализирует — : center_(center_x, center_y)
171 Вызывает BOOST_ASSERT(center_.y < this->size() && center_.x < this->size())
```

<a id="sym-1658912"></a>

## boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 174 · function

```
boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor(std::size_t size,std::size_t center_y,std::size_t center_x)
```

AST · строки 174–179

```
175 Инициализирует — : Core(size * size), square_size(size), center_(center_x, center_y)
177 Вызывает BOOST_ASSERT(this->size() > 0)
178 Вызывает BOOST_ASSERT(center_.y < this->size() && center_.x < this->size())
```

<a id="sym-1658913"></a>

## boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 181 · function

```
boost::gil::detail::kernel_2d_adaptor::kernel_2d_adaptor(kernel_2d_adaptor const & other)
```

AST · строки 181–186

```
182 Инициализирует — : Core(other), square_size(other.square_size), center_(other.center_.x, other.center_.y)
184 Вызывает BOOST_ASSERT(this->size() > 0)
185 Вызывает BOOST_ASSERT(center_.y < this->size() && center_.x < this->size())
```

<a id="sym-1658914"></a>

## boost::gil::detail::kernel_2d_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 188 · function

```
kernel_2d_adaptor & boost::gil::detail::kernel_2d_adaptor::operator =(kernel_2d_adaptor const & other)
```

Границы Ctags · строки 188–195

```
190 Вызывает Core::operator=(other)
191 Записывает в center_.y значение other.center_.y
192 Записывает в center_.x значение other.center_.x
193 Записывает в square_size значение other.square_size
194 Возвращает *this
```

<a id="sym-1658915"></a>

## boost::gil::detail::kernel_2d_adaptor::upper_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 197 · function

```
std::size_t boost::gil::detail::kernel_2d_adaptor::upper_size() const
```

AST · строки 197–201

```
199 Вызывает BOOST_ASSERT(center_.y < this->size())
200 Возвращает center_.y
```

<a id="sym-1658916"></a>

## boost::gil::detail::kernel_2d_adaptor::lower_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 203 · function

```
std::size_t boost::gil::detail::kernel_2d_adaptor::lower_size() const
```

AST · строки 203–207

```
205 Вызывает BOOST_ASSERT(center_.y < this->size())
206 Возвращает this->size() - center_.y - 1
```

<a id="sym-1658917"></a>

## boost::gil::detail::kernel_2d_adaptor::left_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 209 · function

```
std::size_t boost::gil::detail::kernel_2d_adaptor::left_size() const
```

AST · строки 209–213

```
211 Вызывает BOOST_ASSERT(center_.x < this->size())
212 Возвращает center_.x
```

<a id="sym-1658918"></a>

## boost::gil::detail::kernel_2d_adaptor::right_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 215 · function

```
std::size_t boost::gil::detail::kernel_2d_adaptor::right_size() const
```

AST · строки 215–219

```
217 Вызывает BOOST_ASSERT(center_.x < this->size())
218 Возвращает this->size() - center_.x - 1
```

<a id="sym-1658919"></a>

## boost::gil::detail::kernel_2d_adaptor::center_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 221 · function

```
std::size_t & boost::gil::detail::kernel_2d_adaptor::center_y()
```

AST · строки 221–225

```
223 Вызывает BOOST_ASSERT(center_.y < this->size())
224 Возвращает center_.y
```

<a id="sym-1658920"></a>

## boost::gil::detail::kernel_2d_adaptor::center_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 227 · function

```
std::size_t const & boost::gil::detail::kernel_2d_adaptor::center_y() const
```

AST · строки 227–231

```
229 Вызывает BOOST_ASSERT(center_.y < this->size())
230 Возвращает center_.y
```

<a id="sym-1658921"></a>

## boost::gil::detail::kernel_2d_adaptor::center_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 233 · function

```
std::size_t & boost::gil::detail::kernel_2d_adaptor::center_x()
```

AST · строки 233–237

```
235 Вызывает BOOST_ASSERT(center_.x < this->size())
236 Возвращает center_.x
```

<a id="sym-1658922"></a>

## boost::gil::detail::kernel_2d_adaptor::center_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 239 · function

```
std::size_t const & boost::gil::detail::kernel_2d_adaptor::center_x() const
```

AST · строки 239–243

```
241 Вызывает BOOST_ASSERT(center_.x < this->size())
242 Возвращает center_.x
```

<a id="sym-1658923"></a>

## boost::gil::detail::kernel_2d_adaptor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 245 · function

```
std::size_t boost::gil::detail::kernel_2d_adaptor::size() const
```

AST · строки 245–248

```
247 Возвращает square_size
```

<a id="sym-1658924"></a>

## boost::gil::detail::kernel_2d_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 250 · function

```
Core::value_type boost::gil::detail::kernel_2d_adaptor::at(std::size_t x,std::size_t y) const
```

AST · строки 250–257

```
252 Если (x >= this->size() || y >= this->size())
254   Выбрасывает исключение — throw std::out_of_range("Index out of range");
256 Возвращает this->begin()[y * this->size() + x]
```

<a id="sym-1658925"></a>

## boost::gil::detail::kernel_2d::kernel_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 278 · prototype

```
boost::gil::detail::kernel_2d::kernel_2d()
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1658926"></a>

## boost::gil::detail::kernel_2d::kernel_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 279 · function

```
boost::gil::detail::kernel_2d::kernel_2d(std::size_t size,std::size_t center_y,std::size_t center_x)
```

AST · строки 279–281

```
280 Инициализирует — : parent_t(size, center_y, center_x)
281 Пустое тело функции.
```

<a id="sym-1658927"></a>

## boost::gil::detail::kernel_2d::kernel_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 284 · function

```
boost::gil::detail::kernel_2d::kernel_2d(FwdIterator elements,std::size_t size,std::size_t center_y,std::size_t center_x)
```

AST · строки 284–288

```
285 Инициализирует — : parent_t(static_cast<int>(std::sqrt(size)), center_y, center_x)
287 Вызывает detail::copy_n(elements, size, this->begin())
```

<a id="sym-1658928"></a>

## boost::gil::detail::kernel_2d::kernel_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 290 · function

```
boost::gil::detail::kernel_2d::kernel_2d(kernel_2d const & other)
```

AST · строки 290–290

```
290 Инициализирует — : parent_t(other)
290 Пустое тело функции.
```

<a id="sym-1658929"></a>

## boost::gil::detail::kernel_2d::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 291 · prototype

```
kernel_2d & boost::gil::detail::kernel_2d::operator =(kernel_2d const & other)
```

Явное объявление · строки 291–291

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1658930"></a>

## boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 305 · function

```
boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed()
```

Выполняет присваивание this->square_size из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в this->square_size значение Size
```

<a id="sym-1658931"></a>

## boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 310 · function

```
boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed(std::size_t center_y,std::size_t center_x)
```

AST · строки 310–314

```
310 Инициализирует — : parent_t(center_y, center_x)
313 Записывает в this->square_size значение Size
```

<a id="sym-1658932"></a>

## boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 317 · function

```
boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed(FwdIterator elements,std::size_t center_y,std::size_t center_x)
```

AST · строки 317–322

```
318 Инициализирует — : parent_t(center_y, center_x)
320 Записывает в this->square_size значение Size
321 Вызывает detail::copy_n(elements, Size * Size, this->begin())
```

<a id="sym-1658933"></a>

## boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 324 · function

```
boost::gil::detail::kernel_2d_fixed::kernel_2d_fixed(kernel_2d_fixed const & other)
```

AST · строки 324–324

```
324 Инициализирует — : parent_t(other)
324 Пустое тело функции.
```

<a id="sym-1658934"></a>

## boost::gil::detail::kernel_2d_fixed::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 325 · prototype

```
kernel_2d_fixed & boost::gil::detail::kernel_2d_fixed::operator =(kernel_2d_fixed const & other)
```

Явное объявление · строки 325–325

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1658935"></a>

## boost::gil::detail::reverse_kernel_2d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 334 · function

```
Kernel boost::gil::detail::reverse_kernel_2d(Kernel const & kernel)
```

AST · строки 334–341

```
336 Объявляет — Kernel result(kernel);
337 Записывает в result.center_x() значение kernel.lower_size()
338 Записывает в result.center_y() значение kernel.right_size()
339 Вызывает std::reverse(result.begin(), result.end())
340 Возвращает result
```

<a id="sym-1658936"></a>

## boost::gil::detail::reverse_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 346 · function

```
kernel_2d<T,Allocator> boost::gil::detail::reverse_kernel(kernel_2d<T,Allocator> const & kernel)
```

Возвращает результат reverse_kernel_2d с аргументами kernel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает reverse_kernel_2d(kernel)
```

<a id="sym-1658937"></a>

## boost::gil::detail::reverse_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/kernel.hpp, строка 353 · function

```
kernel_2d_fixed<T,Size> boost::gil::detail::reverse_kernel(kernel_2d_fixed<T,Size> const & kernel)
```

Возвращает результат reverse_kernel_2d с аргументами kernel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает reverse_kernel_2d(kernel)
```

<a id="sym-1658938"></a>

## boost::gil::detail::morph_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 40 · function

```
void boost::gil::detail::morph_impl(SrcView const & src_view,DstView const & dst_view,Kernel const & kernel,morphological_operation identifier)
```

AST · строки 40–89

```
43 Объявляет — std::ptrdiff_t flip_ker_row, flip_ker_col, row_boundary, col_boundary;
44 Объявляет — typename channel_type<typename SrcView::value_type>::type target_element;
45 Цикл — for (std::ptrdiff_t view_row = 0; view_row < src_view.height(); ++view_row)
47   Цикл — for (std::ptrdiff_t view_col = 0; view_col < src_view.width(); ++view_col)
49     Записывает в target_element значение src_view(view_col, view_row)
50     Цикл — for (std::size_t kernel_row = 0; kernel_row < kernel.size(); ++kernel_row)
52       Записывает в flip_ker_row значение kernel.size() - 1 - kernel_row
54       Цикл — for (std::size_t kernel_col = 0; kernel_col < kernel.size(); ++kernel_col)
56         Записывает в flip_ker_col значение kernel.size() - 1 - kernel_col
60         Если (kernel.at(flip_ker_row, flip_ker_col) == 0)
62           Переходит к следующей итерации — continue;
65         Записывает в row_boundary значение view_row + (kernel.center_y() - flip_ker_row)
66         Записывает в col_boundary значение view_col + (kernel.center_x() - flip_ker_col)
69         Если (row_boundary >= 0 && row_boundary < src_view.height() && col_boundary >= 0 && col_boundary < src_view.width())
73           Если (identifier == morphological_operation::dilation)
75             Записывает в target_element значение (std::max)(src_view(col_boundary, row_boundary)[0], target_element)
78           Иначе
78             Если (identifier == morphological_operation::erosion)
80               Записывает в target_element значение (std::min)(src_view(col_boundary, row_boundary)[0], target_element)
86     Записывает в dst_view(view_col, view_row) значение target_element
```

<a id="sym-1658939"></a>

## boost::gil::detail::morph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 103 · function

```
void boost::gil::detail::morph(SrcView const & src_view,DstView const & dst_view,Kernel const & ker_mat,morphological_operation identifier)
```

AST · строки 103–121

```
106 Вызывает BOOST_ASSERT(ker_mat.size() != 0 && src_view.dimensions() == dst_view.dimensions())
107 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
108 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
110 Вызывает gil_function_requires<ColorSpacesCompatibleConcept<typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type>>()
113 Объявляет — gil::image<typename DstView::value_type> intermediate_img(src_view.dimensions());
115 Цикл — for (std::size_t i = 0; i < src_view.num_channels(); i++)
117   Вызывает morph_impl(nth_channel_view(src_view, i), nth_channel_view(view(intermediate_img), i), ker_mat, identifier)
120 Вызывает copy_pixels(view(intermediate_img), dst_view)
```

<a id="sym-1658940"></a>

## boost::gil::detail::difference_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 132 · function

```
void boost::gil::detail::difference_impl(SrcView const & src_view1,SrcView const & src_view2,DiffView const & diff_view)
```

AST · строки 132–138

```
134 Цикл — for (std::ptrdiff_t view_row = 0; view_row < src_view1.height(); ++view_row)
135   Цикл — for (std::ptrdiff_t view_col = 0; view_col < src_view1.width(); ++view_col)
136     Записывает в diff_view(view_col, view_row) значение src_view1(view_col, view_row) - src_view2(view_col, view_row)
```

<a id="sym-1658941"></a>

## boost::gil::detail::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 148 · function

```
void boost::gil::detail::difference(SrcView const & src_view1,SrcView const & src_view2,DiffView const & diff_view)
```

AST · строки 148–161

```
150 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
151 Вызывает gil_function_requires<MutableImageViewConcept<DiffView>>()
153 Вызывает gil_function_requires<ColorSpacesCompatibleConcept< typename color_space_type<SrcView>::type, typename color_space_type<DiffView>::type>>()
156 Цикл — for (std::size_t i = 0; i < src_view1.num_channels(); i++)
158   Вызывает difference_impl(nth_channel_view(src_view1, i), nth_channel_view(src_view2, i), nth_channel_view(diff_view, i))
```

<a id="sym-1658942"></a>

## boost::gil::dilate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 177 · function

```
void boost::gil::dilate(SrcView const & src_view,IntOpView const & int_op_view,Kernel const & ker_mat,int iterations)
```

AST · строки 177–183

```
180 Вызывает copy_pixels(src_view, int_op_view)
181 Цикл — for (int i = 0; i < iterations; ++i)
182   Вызывает morph(int_op_view, int_op_view, ker_mat, detail::morphological_operation::dilation)
```

<a id="sym-1658943"></a>

## boost::gil::erode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 198 · function

```
void boost::gil::erode(SrcView const & src_view,IntOpView const & int_op_view,Kernel const & ker_mat,int iterations)
```

AST · строки 198–204

```
201 Вызывает copy_pixels(src_view, int_op_view)
202 Цикл — for (int i = 0; i < iterations; ++i)
203   Вызывает morph(int_op_view, int_op_view, ker_mat, detail::morphological_operation::erosion)
```

<a id="sym-1658944"></a>

## boost::gil::opening

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 216 · function

```
void boost::gil::opening(SrcView const & src_view,IntOpView const & int_op_view,Kernel const & ker_mat)
```

AST · строки 216–220

```
218 Вызывает erode(src_view, int_op_view, ker_mat, 1)
219 Вызывает dilate(int_op_view, int_op_view, ker_mat, 1)
```

<a id="sym-1658945"></a>

## boost::gil::closing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 233 · function

```
void boost::gil::closing(SrcView const & src_view,IntOpView const & int_op_view,Kernel const & ker_mat)
```

AST · строки 233–237

```
235 Вызывает dilate(src_view, int_op_view, ker_mat, 1)
236 Вызывает erode(int_op_view, int_op_view, ker_mat, 1)
```

<a id="sym-1658946"></a>

## boost::gil::morphological_gradient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 251 · function

```
void boost::gil::morphological_gradient(SrcView const & src_view,DstView const & dst_view,Kernel const & ker_mat)
```

AST · строки 251–259

```
253 Объявляет — using namespace boost::gil;
254 Объявляет — gil::image<typename DstView::value_type> int_dilate(src_view.dimensions()), int_erode(src_view.dimensions());
256 Вызывает dilate(src_view, view(int_dilate), ker_mat, 1)
257 Вызывает erode(src_view, view(int_erode), ker_mat, 1)
258 Вызывает difference(view(int_dilate), view(int_erode), dst_view)
```

<a id="sym-1658947"></a>

## boost::gil::top_hat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 271 · function

```
void boost::gil::top_hat(SrcView const & src_view,DstView const & dst_view,Kernel const & ker_mat)
```

AST · строки 271–277

```
273 Объявляет — using namespace boost::gil;
274 Объявляет — gil::image<typename DstView::value_type> int_opening(src_view.dimensions());
275 Вызывает opening(src_view, view(int_opening), ker_mat)
276 Вызывает difference(src_view, view(int_opening), dst_view)
```

<a id="sym-1658948"></a>

## boost::gil::black_hat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/morphology.hpp, строка 289 · function

```
void boost::gil::black_hat(SrcView const & src_view,DstView const & dst_view,Kernel const & ker_mat)
```

AST · строки 289–295

```
291 Объявляет — using namespace boost::gil;
292 Объявляет — gil::image<typename DstView::value_type> int_closing(src_view.dimensions());
293 Вызывает closing(src_view, view(int_closing), ker_mat)
294 Вызывает difference(view(int_closing), src_view, dst_view)
```

<a id="sym-1658949"></a>

## boost::gil::normalized_sinc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 34 · function

```
double boost::gil::normalized_sinc(double x)
```

AST · строки 34–37

```
36 Возвращает std::sin(x * boost::gil::detail::pi) / (x * boost::gil::detail::pi)
```

<a id="sym-1658950"></a>

## boost::gil::lanczos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 46 · function

```
double boost::gil::lanczos(double x,std::ptrdiff_t a)
```

AST · строки 46–56

```
49 Если (0 <= x && x <= 0)
50   Возвращает 1
52 Если (static_cast<double>(-a) < x && x < static_cast<double>(a))
53   Возвращает normalized_sinc(x) / normalized_sinc(x / static_cast<double>(a))
55 Возвращает 0
```

<a id="sym-1658951"></a>

## boost::gil::compute_tensor_entries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 63 · function

```
void boost::gil::compute_tensor_entries(boost::gil::gray16s_view_t dx,boost::gil::gray16s_view_t dy,boost::gil::gray32f_view_t m11,boost::gil::gray32f_view_t m12_21,boost::gil::gray32f_view_t m22)
```

AST · строки 63–79

```
70 Цикл — for (std::ptrdiff_t y = 0; y < dx.height(); ++y)
71   Цикл — for (std::ptrdiff_t x = 0; x < dx.width(); ++x)
72     Объявляет — auto dx_value = dx(x, y);
73     Объявляет — auto dy_value = dy(x, y);
74     Записывает в m11(x, y) значение dx_value * dx_value
75     Записывает в m12_21(x, y) значение dx_value * dy_value
76     Записывает в m22(x, y) значение dy_value * dy_value
```

<a id="sym-1658952"></a>

## boost::gil::generate_normalized_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 92 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_normalized_mean(std::size_t side_length)
```

AST · строки 92–105

```
95 Если (side_length % 2 != 1)
96   Выбрасывает исключение — throw std::invalid_argument("kernel dimensions should be odd and equal");
97 Объявляет — const float entry = 1.0f / static_cast<float>(side_length * side_length);
99 Объявляет — detail::kernel_2d<T, Allocator> result(side_length, side_length / 2, side_length / 2);
100 Перебор — for (auto& cell: result)
101   Записывает в cell значение entry
104 Возвращает result
```

<a id="sym-1658953"></a>

## boost::gil::generate_unnormalized_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 112 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_unnormalized_mean(std::size_t side_length)
```

AST · строки 112–124

```
115 Если (side_length % 2 != 1)
116   Выбрасывает исключение — throw std::invalid_argument("kernel dimensions should be odd and equal");
118 Объявляет — detail::kernel_2d<T, Allocator> result(side_length, side_length / 2, side_length / 2);
119 Перебор — for (auto& cell: result)
120   Записывает в cell значение 1.0f
123 Возвращает result
```

<a id="sym-1658954"></a>

## boost::gil::generate_gaussian_kernel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 132 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_gaussian_kernel(std::size_t side_length,double sigma)
```

AST · строки 132–160

```
135 Если (side_length % 2 != 1)
136   Выбрасывает исключение — throw std::invalid_argument("kernel dimensions should be odd and equal");
138 Объявляет — const double denominator = 2 * boost::gil::detail::pi * sigma * sigma;
139 Объявляет — auto const middle = side_length / 2;
140 Объявляет — std::vector<T, Allocator> values(side_length * side_length);
141 Объявляет — T sum{0};
142 Цикл — for (std::size_t y = 0; y < side_length; ++y)
144   Цикл — for (std::size_t x = 0; x < side_length; ++x)
146     Объявляет — const auto delta_x = x - middle;
147     Объявляет — const auto delta_y = y - middle;
148     Объявляет — const auto power = static_cast<double>(delta_x * delta_x + delta_y * delta_y) / (2 * sigma * sigma);
149     Объявляет — const double nominator = std::exp(-power);
150     Объявляет — const auto value = static_cast<T>(nominator / denominator);
151     Записывает в values[y * side_length + x] значение value
152     Обновляет sum операцией += с value
157 Вызывает std::transform(values.begin(), values.end(), values.begin(), [&sum](const auto & v) { return v/sum; })
159 Возвращает detail::kernel_2d<T, Allocator>(values.begin(), values.size(), middle, middle)
```

<a id="sym-1658955"></a>

## boost::gil::generate_gaussian_kernel::__anon509b54cc0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 157 · function

```
boost::gil::generate_gaussian_kernel::__anon509b54cc0102(const auto & v)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [&sum]
157 Возвращает v/sum
```

<a id="sym-1658956"></a>

## boost::gil::generate_dx_sobel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 170 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_dx_sobel(unsigned int degree=1)
```

AST · строки 170–191

```
173 Выбор ветви — switch (degree)
175   Ветка 0
177     Возвращает detail::get_identity_kernel<T, Allocator>()
179   Ветка 1
181     Объявляет — detail::kernel_2d<T, Allocator> result(3, 1, 1);
182     Вызывает std::copy(detail::dx_sobel.begin(), detail::dx_sobel.end(), result.begin())
183     Возвращает result
185   Ветка default
186     Выбрасывает исключение — throw std::logic_error("not supported yet");
190 Выбрасывает исключение — throw std::runtime_error("unreachable statement");
```

<a id="sym-1658957"></a>

## boost::gil::generate_dx_scharr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 201 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_dx_scharr(unsigned int degree=1)
```

AST · строки 201–222

```
204 Выбор ветви — switch (degree)
206   Ветка 0
208     Возвращает detail::get_identity_kernel<T, Allocator>()
210   Ветка 1
212     Объявляет — detail::kernel_2d<T, Allocator> result(3, 1, 1);
213     Вызывает std::copy(detail::dx_scharr.begin(), detail::dx_scharr.end(), result.begin())
214     Возвращает result
216   Ветка default
217     Выбрасывает исключение — throw std::logic_error("not supported yet");
221 Выбрасывает исключение — throw std::runtime_error("unreachable statement");
```

<a id="sym-1658958"></a>

## boost::gil::generate_dy_sobel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 232 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_dy_sobel(unsigned int degree=1)
```

AST · строки 232–253

```
235 Выбор ветви — switch (degree)
237   Ветка 0
239     Возвращает detail::get_identity_kernel<T, Allocator>()
241   Ветка 1
243     Объявляет — detail::kernel_2d<T, Allocator> result(3, 1, 1);
244     Вызывает std::copy(detail::dy_sobel.begin(), detail::dy_sobel.end(), result.begin())
245     Возвращает result
247   Ветка default
248     Выбрасывает исключение — throw std::logic_error("not supported yet");
252 Выбрасывает исключение — throw std::runtime_error("unreachable statement");
```

<a id="sym-1658959"></a>

## boost::gil::generate_dy_scharr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 263 · function

```
detail::kernel_2d<T,Allocator> boost::gil::generate_dy_scharr(unsigned int degree=1)
```

AST · строки 263–284

```
266 Выбор ветви — switch (degree)
268   Ветка 0
270     Возвращает detail::get_identity_kernel<T, Allocator>()
272   Ветка 1
274     Объявляет — detail::kernel_2d<T, Allocator> result(3, 1, 1);
275     Вызывает std::copy(detail::dy_scharr.begin(), detail::dy_scharr.end(), result.begin())
276     Возвращает result
278   Ветка default
279     Выбрасывает исключение — throw std::logic_error("not supported yet");
283 Выбрасывает исключение — throw std::runtime_error("unreachable statement");
```

<a id="sym-1658960"></a>

## boost::gil::compute_hessian_entries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/numeric.hpp, строка 296 · function

```
void boost::gil::compute_hessian_entries(GradientView dx,GradientView dy,OutputView ddxx,OutputView dxdy,OutputView ddyy)
```

AST · строки 296–308

```
303 Объявляет — auto sobel_x = generate_dx_sobel();
304 Объявляет — auto sobel_y = generate_dy_sobel();
305 Вызывает detail::convolve_2d(dx, sobel_x, ddxx)
306 Вызывает detail::convolve_2d(dx, sobel_y, dxdy)
307 Вызывает detail::convolve_2d(dy, sobel_y, ddyy)
```

<a id="sym-1658961"></a>

## boost::gil::lanczos_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/scaling.hpp, строка 37 · function

```
void boost::gil::lanczos_at(ImageView input_view,ImageView output_view,typename ImageView::x_coord_t source_x,typename ImageView::y_coord_t source_y,typename ImageView::x_coord_t target_x,typename ImageView::y_coord_t target_y,std::ptrdiff_t a)
```

AST · строки 37–83

```
46 Операция — using x_coord_t = typename ImageView::x_coord_t;
47 Операция — using y_coord_t = typename ImageView::y_coord_t;
48 Операция — using pixel_t = typename std::remove_reference<decltype(std::declval<ImageView>()(0, 0))>::type;
51 Операция — using channel_t = typename std::remove_reference < decltype(std::declval<pixel_t>().at(std::integral_constant<int, 0>{})) >::type;
56 Объявляет — pixel_t result_pixel;
57 Вызывает static_transform(result_pixel, result_pixel, [](channel_t) { return static_cast<channel_t>(0); })
60 Объявляет — auto x_zero = static_cast<x_coord_t>(0);
61 Объявляет — auto x_one = static_cast<x_coord_t>(1);
62 Объявляет — auto y_zero = static_cast<y_coord_t>(0);
63 Объявляет — auto y_one = static_cast<y_coord_t>(1);
65 Цикл — for (y_coord_t y_i = (std::max)(source_y - static_cast<y_coord_t>(a) + y_one, y_zero); y_i <= (std::min)(source_y + static_cast<y_coord_t>(a), input_view.height() - y_one); ++y_i)
69   Цикл — for (x_coord_t x_i = (std::max)(source_x - static_cast<x_coord_t>(a) + x_one, x_zero); x_i <= (std::min)(source_x + static_cast<x_coord_t>(a), input_view.width() - x_one); ++x_i)
73     Объявляет — double lanczos_response = lanczos(source_x - x_i, a) * lanczos(source_y - y_i, a);
74     Объявляет — auto op = [lanczos_response](channel_t prev, channel_t next) { return static_cast<channel_t>(prev + next * lanczos_response); };
78     Вызывает static_transform(result_pixel, input_view(source_x, source_y), result_pixel, op)
82 Записывает в output_view(target_x, target_y) значение result_pixel
```

<a id="sym-1658962"></a>

## boost::gil::lanczos_at::__anonf9ca3b3a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/scaling.hpp, строка 57 · function

```
boost::gil::lanczos_at::__anonf9ca3b3a0102(channel_t)
```

Лямбда AST · строки 57–59

```
57 Захват лямбды — []
58 Возвращает static_cast<channel_t>(0)
```

<a id="sym-1658963"></a>

## boost::gil::lanczos_at::__anonf9ca3b3a0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/scaling.hpp, строка 75 · function

```
boost::gil::lanczos_at::__anonf9ca3b3a0202(channel_t prev, channel_t next)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [lanczos_response]
76 Возвращает static_cast<channel_t>(prev + next * lanczos_response)
```

<a id="sym-1658964"></a>

## boost::gil::scale_lanczos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/scaling.hpp, строка 95 · function

```
void boost::gil::scale_lanczos(ImageView input_view,ImageView output_view,std::ptrdiff_t a)
```

AST · строки 95–111

```
97 Объявляет — double scale_x = (static_cast<double>(output_view.width())) / static_cast<double>(input_view.width());
99 Объявляет — double scale_y = (static_cast<double>(output_view.height())) / static_cast<double>(input_view.height());
102 Операция — using x_coord_t = typename ImageView::x_coord_t;
103 Операция — using y_coord_t = typename ImageView::y_coord_t;
104 Цикл — for (y_coord_t y = 0; y < output_view.height(); ++y)
106   Цикл — for (x_coord_t x = 0; x < output_view.width(); ++x)
108     Вызывает lanczos_at(input_view, output_view, x / scale_x, y / scale_y, x, y, a)
```

<a id="sym-1658965"></a>

## boost::gil::detail::threshold_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 39 · function

```
void boost::gil::detail::threshold_impl(SrcView const & src_view,DstView const & dst_view,Operator const & threshold_op)
```

AST · строки 39–60

```
41 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
42 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
43 Операция — static_assert(color_spaces_are_compatible < typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type >::value, "Source and destination views must have pixels with the same color space");
50 Цикл — for (std::ptrdiff_t y = 0; y < src_view.height(); y++)
52   Объявляет — typename SrcView::x_iterator src_it = src_view.row_begin(y);
53   Объявляет — typename DstView::x_iterator dst_it = dst_view.row_begin(y);
55   Цикл — for (std::ptrdiff_t x = 0; x < src_view.width(); x++)
57     Вызывает static_transform(src_it[x], dst_it[x], threshold_op)
```

<a id="sym-1658966"></a>

## boost::gil::threshold_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 109 · function

```
void boost::gil::threshold_binary(SrcView const & src_view,DstView const & dst_view,typename channel_type<DstView>::type threshold_value,typename channel_type<DstView>::type max_value,threshold_direction direction=threshold_direction::regular)
```

AST · строки 109–135

```
118 Операция — using source_channel_t = typename channel_type<SrcView>::type;
119 Операция — using result_channel_t = typename channel_type<DstView>::type;
121 Если (direction == threshold_direction::regular)
123   Вызывает detail::threshold_impl<source_channel_t, result_channel_t>(src_view, dst_view, [threshold_value, max_value](source_channel_t px) -> result_channel_t { return px > threshold_value ? max_value : 0; })
128 Иначе
130   Вызывает detail::threshold_impl<source_channel_t, result_channel_t>(src_view, dst_view, [threshold_value, max_value](source_channel_t px) -> result_channel_t { return px > threshold_value ? 0 : max_value; })
```

<a id="sym-1658967"></a>

## boost::gil::threshold_binary::__anon939a63260102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 124 · function

```
result_channel_t boost::gil::threshold_binary::__anon939a63260102(source_channel_t px)
```

Лямбда AST · строки 124–126

```
124 Захват лямбды — [threshold_value, max_value]
125 Возвращает px > threshold_value ? max_value : 0
```

<a id="sym-1658968"></a>

## boost::gil::threshold_binary::__anon939a63260202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 131 · function

```
result_channel_t boost::gil::threshold_binary::__anon939a63260202(source_channel_t px)
```

Лямбда AST · строки 131–133

```
131 Захват лямбды — [threshold_value, max_value]
132 Возвращает px > threshold_value ? 0 : max_value
```

<a id="sym-1658969"></a>

## boost::gil::threshold_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 148 · function

```
void boost::gil::threshold_binary(SrcView const & src_view,DstView const & dst_view,typename channel_type<DstView>::type threshold_value,threshold_direction direction=threshold_direction::regular)
```

AST · строки 148–160

```
156 Операция — using result_channel_t = typename channel_type<DstView>::type;
158 Объявляет — result_channel_t max_value = (std::numeric_limits<result_channel_t>::max)();
159 Вызывает threshold_binary(src_view, dst_view, threshold_value, max_value, direction)
```

<a id="sym-1658970"></a>

## boost::gil::threshold_truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 174 · function

```
void boost::gil::threshold_truncate(SrcView const & src_view,DstView const & dst_view,typename channel_type<DstView>::type threshold_value,threshold_truncate_mode mode=threshold_truncate_mode::threshold,threshold_direction direction=threshold_direction::regular)
```

AST · строки 174–222

```
183 Операция — using source_channel_t = typename channel_type<SrcView>::type;
184 Операция — using result_channel_t = typename channel_type<DstView>::type;
186 Объявляет — std::function<result_channel_t(source_channel_t)> threshold_logic;
188 Если (mode == threshold_truncate_mode::threshold)
190   Если (direction == threshold_direction::regular)
192     Вызывает detail::threshold_impl<source_channel_t, result_channel_t>(src_view, dst_view, [threshold_value](source_channel_t px) -> result_channel_t { return px > threshold_value ? threshold_value : px; })
197   Иначе
199     Вызывает detail::threshold_impl<source_channel_t, result_channel_t>(src_view, dst_view, [threshold_value](source_channel_t px) -> result_channel_t { return px > threshold_value ? px : threshold_value; })
205 Иначе
207   Если (direction == threshold_direction::regular)
209     Вызывает detail::threshold_impl<source_channel_t, result_channel_t>(src_view, dst_view, [threshold_value](source_channel_t px) -> result_channel_t { return px > threshold_value ? px : 0; })
214   Иначе
216     Вызывает detail::threshold_impl<source_channel_t, result_channel_t>(src_view, dst_view, [threshold_value](source_channel_t px) -> result_channel_t { return px > threshold_value ? 0 : px; })
```

<a id="sym-1658971"></a>

## boost::gil::threshold_truncate::__anon939a63260302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 193 · function

```
result_channel_t boost::gil::threshold_truncate::__anon939a63260302(source_channel_t px)
```

Лямбда AST · строки 193–195

```
193 Захват лямбды — [threshold_value]
194 Возвращает px > threshold_value ? threshold_value : px
```

<a id="sym-1658972"></a>

## boost::gil::threshold_truncate::__anon939a63260402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 200 · function

```
result_channel_t boost::gil::threshold_truncate::__anon939a63260402(source_channel_t px)
```

Лямбда AST · строки 200–202

```
200 Захват лямбды — [threshold_value]
201 Возвращает px > threshold_value ? px : threshold_value
```

<a id="sym-1658973"></a>

## boost::gil::threshold_truncate::__anon939a63260502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 210 · function

```
result_channel_t boost::gil::threshold_truncate::__anon939a63260502(source_channel_t px)
```

Лямбда AST · строки 210–212

```
210 Захват лямбды — [threshold_value]
211 Возвращает px > threshold_value ? px : 0
```

<a id="sym-1658974"></a>

## boost::gil::threshold_truncate::__anon939a63260602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 217 · function

```
result_channel_t boost::gil::threshold_truncate::__anon939a63260602(source_channel_t px)
```

Лямбда AST · строки 217–219

```
217 Захват лямбды — [threshold_value]
218 Возвращает px > threshold_value ? 0 : px
```

<a id="sym-1658975"></a>

## boost::gil::detail::otsu_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 227 · function

```
void boost::gil::detail::otsu_impl(SrcView const & src_view,DstView const & dst_view,threshold_direction direction)
```

AST · строки 227–326

```
230 Операция — using source_channel_t = typename channel_type<SrcView>::type;
232 Объявляет — std::array<std::size_t, 256> histogram{};
235 Объявляет — auto min = (std::numeric_limits<source_channel_t>::max)(), max = (std::numeric_limits<source_channel_t>::min)();
238 Если (sizeof(source_channel_t) > 1 || std::is_signed<source_channel_t>::value)
241   Цикл — for (std::ptrdiff_t y = 0; y < src_view.height(); y++)
243     Объявляет — typename SrcView::x_iterator src_it = src_view.row_begin(y);
244     Цикл — for (std::ptrdiff_t x = 0; x < src_view.width(); x++)
246       Если (src_it[x] < min)
246         Записывает в min значение src_it[x]
247       Если (src_it[x] > min)
247         Записывает в min значение src_it[x]
252   Цикл — for (std::ptrdiff_t y = 0; y < src_view.height(); y++)
254     Объявляет — typename SrcView::x_iterator src_it = src_view.row_begin(y);
256     Цикл — for (std::ptrdiff_t x = 0; x < src_view.width(); x++)
258       Операция — histogram[((src_it[x] - min) * 255) / (max - min)]++
262 Иначе
265   Цикл — for (std::ptrdiff_t y = 0; y < src_view.height(); y++)
267     Объявляет — typename SrcView::x_iterator src_it = src_view.row_begin(y);
269     Цикл — for (std::ptrdiff_t x = 0; x < src_view.width(); x++)
271       Операция — histogram[src_it[x]]++
287 Объявляет — std::ptrdiff_t total_pixel = src_view.height() * src_view.width();
288 Объявляет — std::ptrdiff_t sum_total = 0, sum_back = 0;
289 Объявляет — std::size_t weight_back = 0, weight_fore = 0, threshold = 0;
290 Объявляет — double var_max = 0, mean_back, mean_fore, var_intra_class;
292 Цикл — for (std::size_t t = 0; t < 256; t++)
294   Обновляет sum_total операцией += с t * histogram[t]
297 Цикл — for (int t = 0; t < 256; t++)
299   Обновляет weight_back операцией += с histogram[t]
300   Если (weight_back == 0)
300     Переходит к следующей итерации — continue;
302   Записывает в weight_fore значение total_pixel - weight_back
303   Если (weight_fore == 0)
303     Выходит из ближайшего цикла или switch — break;
305   Обновляет sum_back операцией += с t * histogram[t]
307   Записывает в mean_back значение sum_back / weight_back
308   Записывает в mean_fore значение (sum_total - sum_back) / weight_fore
311   Записывает в var_intra_class значение weight_back * weight_fore * (mean_back - mean_fore) * (mean_back - mean_fore)
314   Если (var_intra_class > var_max)
315     Записывает в var_max значение var_intra_class
316     Записывает в threshold значение t
319 Если (sizeof(source_channel_t) > 1 && std::is_unsigned<source_channel_t>::value)
321   Вызывает threshold_binary(src_view, dst_view, (threshold * (max - min) / 255) + min, direction)
323 Иначе
324   Вызывает threshold_binary(src_view, dst_view, threshold, direction)
```

<a id="sym-1658976"></a>

## boost::gil::threshold_optimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 330 · function

```
void boost::gil::threshold_optimal(SrcView const & src_view,DstView const & dst_view,threshold_optimal_value mode=threshold_optimal_value::otsu,threshold_direction direction=threshold_direction::regular)
```

AST · строки 330–346

```
338 Если (mode == threshold_optimal_value::otsu)
340   Цикл — for (std::size_t i = 0; i < src_view.num_channels(); i++)
342     Вызывает detail::otsu_impl (nth_channel_view(src_view, i), nth_channel_view(dst_view, i), direction)
```

<a id="sym-1658977"></a>

## boost::gil::detail::adaptive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 358 · function

```
void boost::gil::detail::adaptive_impl(SrcView const & src_view,SrcView const & convolved_view,DstView const & dst_view,Operator const & threshold_op)
```

AST · строки 358–388

```
367 Вызывает gil_function_requires<ImageViewConcept<SrcView>>()
368 Вызывает gil_function_requires<MutableImageViewConcept<DstView>>()
370 Операция — static_assert(color_spaces_are_compatible < typename color_space_type<SrcView>::type, typename color_space_type<DstView>::type >::value, "Source and destination views must have pixels with the same color space");
377 Цикл — for (std::ptrdiff_t y = 0; y < src_view.height(); y++)
379   Объявляет — typename SrcView::x_iterator src_it = src_view.row_begin(y);
380   Объявляет — typename SrcView::x_iterator convolved_it = convolved_view.row_begin(y);
381   Объявляет — typename DstView::x_iterator dst_it = dst_view.row_begin(y);
383   Цикл — for (std::ptrdiff_t x = 0; x < src_view.width(); x++)
385     Вызывает static_transform(src_it[x], convolved_it[x], dst_it[x], threshold_op)
```

<a id="sym-1658978"></a>

## boost::gil::threshold_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 392 · function

```
void boost::gil::threshold_adaptive(SrcView const & src_view,DstView const & dst_view,typename channel_type<DstView>::type max_value,std::size_t kernel_size,threshold_adaptive_method method=threshold_adaptive_method::mean,threshold_direction direction=threshold_direction::regular,typename channel_type<DstView>::type constant=0)
```

AST · строки 392–440

```
403 Вызывает BOOST_ASSERT_MSG((kernel_size % 2 != 0), "Kernel size must be an odd number")
405 Операция — typedef typename channel_type<SrcView>::type source_channel_t;
406 Операция — typedef typename channel_type<DstView>::type result_channel_t;
408 Объявляет — image<typename SrcView::value_type> temp_img(src_view.width(), src_view.height());
409 Объявляет — typename image<typename SrcView::value_type>::view_t temp_view = view(temp_img);
410 Объявляет — SrcView temp_conv(temp_view);
412 Если (method == threshold_adaptive_method::mean)
414   Объявляет — std::vector<float> mean_kernel_values(kernel_size, 1.0f/kernel_size);
415   Объявляет — kernel_1d<float> kernel(mean_kernel_values.begin(), kernel_size, kernel_size/2);
417   Вызывает detail::convolve_1d < pixel<float, typename SrcView::value_type::layout_t> >(src_view, kernel, temp_view)
422 Иначе
422   Если (method == threshold_adaptive_method::gaussian)
424     Объявляет — detail::kernel_2d<float> kernel = generate_gaussian_kernel(kernel_size, 1.0);
425     Вызывает convolve_2d(src_view, kernel, temp_view)
428 Если (direction == threshold_direction::regular)
430   Вызывает detail::adaptive_impl<source_channel_t, result_channel_t>(src_view, temp_conv, dst_view, [max_value, constant](source_channel_t px, source_channel_t threshold) -> result_channel_t { return px > (threshold - constant) ? max_value : 0; })
434 Иначе
436   Вызывает detail::adaptive_impl<source_channel_t, result_channel_t>(src_view, temp_conv, dst_view, [max_value, constant](source_channel_t px, source_channel_t threshold) -> result_channel_t { return px > (threshold - constant) ? 0 : max_value; })
```

<a id="sym-1658979"></a>

## boost::gil::threshold_adaptive::__anon939a63260702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 432 · function

```
result_channel_t boost::gil::threshold_adaptive::__anon939a63260702(source_channel_t px, source_channel_t threshold)
```

Лямбда AST · строки 432–432

```
431 Захват лямбды — [max_value, constant]
432 Возвращает px > (threshold - constant) ? max_value : 0
```

<a id="sym-1658980"></a>

## boost::gil::threshold_adaptive::__anon939a63260802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 438 · function

```
result_channel_t boost::gil::threshold_adaptive::__anon939a63260802(source_channel_t px, source_channel_t threshold)
```

Лямбда AST · строки 438–438

```
437 Захват лямбды — [max_value, constant]
438 Возвращает px > (threshold - constant) ? 0 : max_value
```

<a id="sym-1658981"></a>

## boost::gil::threshold_adaptive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_processing/threshold.hpp, строка 443 · function

```
void boost::gil::threshold_adaptive(SrcView const & src_view,DstView const & dst_view,std::size_t kernel_size,threshold_adaptive_method method=threshold_adaptive_method::mean,threshold_direction direction=threshold_direction::regular,int constant=0)
```

AST · строки 443–459

```
454 Операция — typedef typename channel_type<DstView>::type result_channel_t;
456 Объявляет — result_channel_t max_value = (std::numeric_limits<result_channel_t>::max)();
458 Вызывает threshold_adaptive(src_view, dst_view, max_value, kernel_size, method, direction, constant)
```

<a id="sym-1658982"></a>

## boost::gil::image_view::add_deref::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 88 · function

```
type boost::gil::image_view::add_deref::make(image_view<Loc> const & view,Deref const & d)
```

AST · строки 88–91

```
90 Возвращает type(view.dimensions(), Loc::template add_deref<Deref>::make(view.pixels(), d))
```

<a id="sym-1658983"></a>

## boost::gil::image_view::image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 94 · function

```
boost::gil::image_view::image_view()
```

AST · строки 94–94

```
94 Инициализирует — : _dimensions(0,0)
94 Пустое тело функции.
```

<a id="sym-1658984"></a>

## boost::gil::image_view::image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 95 · function

```
boost::gil::image_view::image_view(image_view const & img_view)
```

AST · строки 95–97

```
96 Инициализирует — : _dimensions(img_view.dimensions()), _pixels(img_view.pixels())
97 Пустое тело функции.
```

<a id="sym-1658985"></a>

## boost::gil::image_view::image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 100 · function

```
boost::gil::image_view::image_view(View const & view)
```

AST · строки 100–100

```
100 Инициализирует — : _dimensions(view.dimensions()), _pixels(view.pixels())
100 Пустое тело функции.
```

<a id="sym-1658986"></a>

## boost::gil::image_view::image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 103 · function

```
boost::gil::image_view::image_view(point_t const & dims,L2 const & loc)
```

AST · строки 103–103

```
103 Инициализирует — : _dimensions(dims), _pixels(loc)
103 Пустое тело функции.
```

<a id="sym-1658987"></a>

## boost::gil::image_view::image_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 106 · function

```
boost::gil::image_view::image_view(coord_t width,coord_t height,L2 const & loc)
```

AST · строки 106–108

```
107 Инициализирует — : _dimensions(x_coord_t(width), y_coord_t(height)), _pixels(loc)
108 Пустое тело функции.
```

<a id="sym-1658988"></a>

## boost::gil::image_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 111 · function

```
image_view & boost::gil::image_view::operator =(View const & view)
```

Границы Ctags · строки 111–116

```
113 Записывает в _pixels значение view.pixels()
114 Записывает в _dimensions значение view.dimensions()
115 Возвращает *this
```

<a id="sym-1658989"></a>

## boost::gil::image_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 118 · function

```
image_view & boost::gil::image_view::operator =(image_view const & view)
```

Границы Ctags · строки 118–124

```
121 Записывает в _pixels значение view.pixels()
122 Записывает в _dimensions значение view.dimensions()
123 Возвращает *this
```

<a id="sym-1658990"></a>

## boost::gil::image_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 127 · function

```
bool boost::gil::image_view::operator ==(View const & view) const
```

AST · строки 127–130

```
129 Возвращает pixels() == view.pixels() && dimensions() == view.dimensions()
```

<a id="sym-1658991"></a>

## boost::gil::image_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 133 · function

```
bool boost::gil::image_view::operator !=(View const & view) const
```

AST · строки 133–136

```
135 Возвращает !(*this == view)
```

<a id="sym-1658992"></a>

## boost::gil::image_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 146 · function

```
void boost::gil::image_view::swap(image_view<Loc> & other)
```

AST · строки 146–150

```
148 Объявляет — using boost::gil::swap;
149 Вызывает swap(*this, other)
```

<a id="sym-1658993"></a>

## boost::gil::image_view::dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 152 · function

```
point_t const & boost::gil::image_view::dimensions() const
```

AST · строки 152–155

```
154 Возвращает _dimensions
```

<a id="sym-1658994"></a>

## boost::gil::image_view::pixels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 157 · function

```
locator const & boost::gil::image_view::pixels() const
```

AST · строки 157–160

```
159 Возвращает _pixels
```

<a id="sym-1658995"></a>

## boost::gil::image_view::width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 162 · function

```
x_coord_t boost::gil::image_view::width() const
```

AST · строки 162–165

```
164 Возвращает dimensions().x
```

<a id="sym-1658996"></a>

## boost::gil::image_view::height

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 167 · function

```
y_coord_t boost::gil::image_view::height() const
```

AST · строки 167–170

```
169 Возвращает dimensions().y
```

<a id="sym-1658997"></a>

## boost::gil::image_view::num_channels

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 172 · function

```
std::size_t boost::gil::image_view::num_channels() const
```

AST · строки 172–175

```
174 Возвращает gil::num_channels<value_type>::value
```

<a id="sym-1658998"></a>

## boost::gil::image_view::is_1d_traversable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 177 · function

```
bool boost::gil::image_view::is_1d_traversable() const
```

AST · строки 177–180

```
179 Возвращает _pixels.is_1d_traversable(width())
```

<a id="sym-1658999"></a>

## boost::gil::image_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 186 · function

```
bool boost::gil::image_view::empty() const
```

AST · строки 186–189

```
188 Возвращает !(width() > 0 && height() > 0)
```

<a id="sym-1659000"></a>

## boost::gil::image_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/gil/image_view.hpp, строка 195 · function

```
reference boost::gil::image_view::front() const
```

AST · строки 195–199

```
197 Вызывает BOOST_ASSERT(!empty())
198 Возвращает *begin()
```

