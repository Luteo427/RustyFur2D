# Записи 1708001–1709000

[По модулям](README.md) · [Предыдущий том](symbols-1708.md) · [Следующий том](symbols-1710.md)

<a id="sym-1708001"></a>

## boost::numeric::ublas::banded_matrix::banded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 145 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::banded_matrix(size_type size1,size_type size2,size_type lower,size_type upper,const array_type & data)
```

AST · строки 145–148

```
145 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), lower_ (lower), upper_ (upper), data_ (data)
148 Пустое тело функции.
```

<a id="sym-1708002"></a>

## boost::numeric::ublas::banded_matrix::banded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 150 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::banded_matrix(const banded_matrix & m)
```

AST · строки 150–153

```
150 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), lower_ (m.lower_), upper_ (m.upper_), data_ (m.data_)
153 Пустое тело функции.
```

<a id="sym-1708003"></a>

## boost::numeric::ublas::banded_matrix::banded_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 156 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::banded_matrix(const matrix_expression<AE> & ae,size_type lower=0,size_type upper=0)
```

AST · строки 156–167

```
156 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), lower_ (lower), upper_ (upper), #if defined(BOOST_UBLAS_OWN_BANDED) || (BOOST_UBLAS_LEGACY_BANDED) data_ ((std::max) (size1_, size2_) * (lower_ + 1 + upper_)) #else data_ ( hidden::banded_indexing<orientation_category>::size(size1_, size2_) * (lower_ + 1 + upper_))
166 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1708004"></a>

## boost::numeric::ublas::banded_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 171 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::size1() const
```

AST · строки 171–173

```
172 Возвращает size1_
```

<a id="sym-1708005"></a>

## boost::numeric::ublas::banded_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 175 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::size2() const
```

AST · строки 175–177

```
176 Возвращает size2_
```

<a id="sym-1708006"></a>

## boost::numeric::ublas::banded_matrix::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 179 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::lower() const
```

AST · строки 179–181

```
180 Возвращает lower_
```

<a id="sym-1708007"></a>

## boost::numeric::ublas::banded_matrix::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 183 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::upper() const
```

AST · строки 183–185

```
184 Возвращает upper_
```

<a id="sym-1708008"></a>

## boost::numeric::ublas::banded_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 189 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::banded_matrix::data() const
```

Границы Ctags · строки 189–191

```
190 Возвращает data_
```

<a id="sym-1708009"></a>

## boost::numeric::ublas::banded_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 193 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::banded_matrix::data()
```

Границы Ctags · строки 193–195

```
194 Возвращает data_
```

<a id="sym-1708010"></a>

## boost::numeric::ublas::banded_matrix::is_element_in_band

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 199 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::is_element_in_band(size_type i,size_type j) const
```

AST · строки 199–202

```
201 Возвращает (upper_+i >= j) && i <= ( j + lower_)
```

<a id="sym-1708011"></a>

## boost::numeric::ublas::banded_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 206 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::banded_matrix::resize(size_type size1,size_type size2,size_type lower=0,size_type upper=0,bool preserve=true)
```

AST · строки 206–218

```
207 Если (preserve)
208   Объявляет — self_type temporary (size1, size2, lower, upper);
209   Вызывает detail::matrix_resize_preserve<layout_type> (*this, temporary)
211 Иначе
212   Вызывает data ().resize ((std::max) (size1, size2) * (lower + 1 + upper))
213   Записывает в size1_ значение size1
214   Записывает в size2_ значение size2
215   Записывает в lower_ значение lower
216   Записывает в upper_ значение upper
```

<a id="sym-1708012"></a>

## boost::numeric::ublas::banded_matrix::resize_packed_preserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 221 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::banded_matrix::resize_packed_preserve(size_type size1,size_type size2,size_type lower=0,size_type upper=0)
```

AST · строки 221–227

```
222 Записывает в size1_ значение size1
223 Записывает в size2_ значение size2
224 Записывает в lower_ значение lower
225 Записывает в upper_ значение upper
226 Вызывает data ().resize ((std::max) (size1, size2) * (lower + 1 + upper), value_type ())
```

<a id="sym-1708013"></a>

## boost::numeric::ublas::banded_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 231 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_matrix::operator () (size_type i,size_type j) const
```

AST · строки 231–255

```
232 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
233 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
234 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
235   Объявляет — const size_type k = (std::max) (i, j);
236   Объявляет — const size_type l = lower_ + j - i;
237   Если (k < (std::max) (size1_, size2_) && // TODO: probably use BOOST_UBLAS_CHECK here instead of if l < lower_ + 1 + upper_)
239     Возвращает data () [layout_type::element (k, (std::max) (size1_, size2_), l, lower_ + 1 + upper_)]
241   Ветка препроцессора — #elif BOOST_UBLAS_LEGACY_BANDED // Prior to version: TODO: add version this is actually incorporated in
242     Объявляет — const size_type k = j;
243     Объявляет — const size_type l = upper_ + i - j;
244     Если (k < size2_ && l < lower_ + 1 + upper_)
246       Возвращает data () [layout_type::element (k, size2_, l, lower_ + 1 + upper_)]
248     Ветка препроцессора — #else // New default
250       Если ( is_element_in_band( i, j) )
251         Возвращает data () [hidden::banded_indexing<orientation_category>::get_index(size1_, size2_, lower_, upper_, i, j)]
254 Возвращает zero_
```

<a id="sym-1708014"></a>

## boost::numeric::ublas::banded_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 258 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::at_element(size_type i,size_type j)
```

AST · строки 258–281

```
259 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
260 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
261 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
262   Объявляет — const size_type k = (std::max) (i, j);
263   Объявляет — const size_type l = lower_ + j - i;
264   Возвращает data () [layout_type::element (k, (std::max) (size1_, size2_), l, lower_ + 1 + upper_)]
266   Ветка препроцессора — #elif BOOST_UBLAS_LEGACY_BANDED // Prior to version: TODO: add version this is actually incorporated in
267     Объявляет — const size_type k = j;
268     Объявляет — const size_type l = upper_ + i - j;
269     Если (! (k < size2_ && l < lower_ + 1 + upper_) )
271       Вызывает bad_index ().raise ()
274     Возвращает data () [layout_type::element (k, size2_, l, lower_ + 1 + upper_)]
276     Ветка препроцессора — #else
278       Вызывает BOOST_UBLAS_CHECK(is_element_in_band( i, j) , bad_index())
279       Возвращает data () [hidden::banded_indexing<orientation_category>::get_index(size1_, size2_, lower_, upper_, i, j)]
```

<a id="sym-1708015"></a>

## boost::numeric::ublas::banded_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 283 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::operator () (size_type i,size_type j)
```

AST · строки 283–312

```
284 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
285 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
286 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
287   Объявляет — const size_type k = (std::max) (i, j);
288   Объявляет — const size_type l = lower_ + j - i;
289   Если (! (k < (std::max) (size1_, size2_) && // TODO: probably use BOOST_UBLAS_CHECK here instead of if l < lower_ + 1 + upper_) )
291     Вызывает bad_index ().raise ()
294   Возвращает data () [layout_type::element (k, (std::max) (size1_, size2_), l, lower_ + 1 + upper_)]
296   Ветка препроцессора — #elif BOOST_UBLAS_LEGACY_BANDED // Prior to version: TODO: add version this is actually incorporated in
297     Объявляет — const size_type k = j;
298     Объявляет — const size_type l = upper_ + i - j;
299     Если (! (k < size2_ && l < lower_ + 1 + upper_) )
301       Вызывает bad_index ().raise ()
304     Возвращает data () [layout_type::element (k, size2_, l, lower_ + 1 + upper_)]
306     Ветка препроцессора — #else
308       Вызывает BOOST_UBLAS_CHECK( is_element_in_band( i, j) , bad_index())
309       Возвращает data () [hidden::banded_indexing<orientation_category>::get_index(size1_, size2_, lower_, upper_, i, j)]
```

<a id="sym-1708016"></a>

## boost::numeric::ublas::banded_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 316 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 316–318

```
317 Возвращает (operator () (i, j) = t)
```

<a id="sym-1708017"></a>

## boost::numeric::ublas::banded_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 320 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::banded_matrix::erase_element(size_type i,size_type j)
```

AST с фрагментами · строки 320–322

```
321 Фрагмент с неоднозначным синтаксисом — operator () (i, j) =
321 Вызывает value_type/*zero*/()
```

<a id="sym-1708018"></a>

## boost::numeric::ublas::banded_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 326 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::banded_matrix::clear()
```

AST · строки 326–328

```
327 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1708019"></a>

## boost::numeric::ublas::banded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 332 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::operator =(const banded_matrix & m)
```

Границы Ctags · строки 332–339

```
333 Записывает в size1_ значение m.size1_
334 Записывает в size2_ значение m.size2_
335 Записывает в lower_ значение m.lower_
336 Записывает в upper_ значение m.upper_
337 Записывает в data () значение m.data ()
338 Возвращает *this
```

<a id="sym-1708020"></a>

## boost::numeric::ublas::banded_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::assign_temporary(banded_matrix & m)
```

Границы Ctags · строки 341–344

```
342 Вызывает swap (m)
343 Возвращает *this
```

<a id="sym-1708021"></a>

## boost::numeric::ublas::banded_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 347 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 347–350

```
348 Объявляет — self_type temporary (ae, lower_, upper_);
349 Возвращает assign_temporary (temporary)
```

<a id="sym-1708022"></a>

## boost::numeric::ublas::banded_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 353 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 353–356

```
354 Вызывает matrix_assign<scalar_assign> (*this, ae)
355 Возвращает *this
```

<a id="sym-1708023"></a>

## boost::numeric::ublas::banded_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 359 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 359–362

```
360 Объявляет — self_type temporary (*this + ae, lower_, upper_);
361 Возвращает assign_temporary (temporary)
```

<a id="sym-1708024"></a>

## boost::numeric::ublas::banded_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 365 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 365–368

```
366 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
367 Возвращает *this
```

<a id="sym-1708025"></a>

## boost::numeric::ublas::banded_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 371 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 371–374

```
372 Объявляет — self_type temporary (*this - ae, lower_, upper_);
373 Возвращает assign_temporary (temporary)
```

<a id="sym-1708026"></a>

## boost::numeric::ublas::banded_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 377 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 377–380

```
378 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
379 Возвращает *this
```

<a id="sym-1708027"></a>

## boost::numeric::ublas::banded_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 383 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 383–386

```
384 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
385 Возвращает *this
```

<a id="sym-1708028"></a>

## boost::numeric::ublas::banded_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 389 · function

```
BOOST_UBLAS_INLINE banded_matrix & boost::numeric::ublas::banded_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 389–392

```
390 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
391 Возвращает *this
```

<a id="sym-1708029"></a>

## boost::numeric::ublas::banded_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 396 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::banded_matrix::swap(banded_matrix & m)
```

AST · строки 396–404

```
397 Если (this != &m)
398   Вызывает std::swap (size1_, m.size1_)
399   Вызывает std::swap (size2_, m.size2_)
400   Вызывает std::swap (lower_, m.lower_)
401   Вызывает std::swap (upper_, m.upper_)
402   Вызывает data ().swap (m.data ())
```

<a id="sym-1708030"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 406 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(banded_matrix & m1,banded_matrix & m2)
```

AST · строки 406–408

```
407 Вызывает m1.swap (m2)
```

<a id="sym-1708031"></a>

## boost::numeric::ublas::banded_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 429 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_matrix::find1(int rank,size_type i,size_type j) const
```

AST · строки 429–437

```
430 Если (rank == 1)
431   Объявляет — size_type lower_i = (std::max) (difference_type (j - upper_), difference_type (0));
432   Записывает в i значение (std::max) (i, lower_i)
433   Объявляет — size_type upper_i = (std::min) (j + 1 + lower_, size1_);
434   Записывает в i значение (std::min) (i, upper_i)
436 Возвращает const_iterator1 (*this, i, j)
```

<a id="sym-1708032"></a>

## boost::numeric::ublas::banded_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 439 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::banded_matrix::find1(int rank,size_type i,size_type j)
```

AST · строки 439–447

```
440 Если (rank == 1)
441   Объявляет — size_type lower_i = (std::max) (difference_type (j - upper_), difference_type (0));
442   Записывает в i значение (std::max) (i, lower_i)
443   Объявляет — size_type upper_i = (std::min) (j + 1 + lower_, size1_);
444   Записывает в i значение (std::min) (i, upper_i)
446 Возвращает iterator1 (*this, i, j)
```

<a id="sym-1708033"></a>

## boost::numeric::ublas::banded_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 449 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_matrix::find2(int rank,size_type i,size_type j) const
```

AST · строки 449–457

```
450 Если (rank == 1)
451   Объявляет — size_type lower_j = (std::max) (difference_type (i - lower_), difference_type (0));
452   Записывает в j значение (std::max) (j, lower_j)
453   Объявляет — size_type upper_j = (std::min) (i + 1 + upper_, size2_);
454   Записывает в j значение (std::min) (j, upper_j)
456 Возвращает const_iterator2 (*this, i, j)
```

<a id="sym-1708034"></a>

## boost::numeric::ublas::banded_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 459 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::banded_matrix::find2(int rank,size_type i,size_type j)
```

AST · строки 459–467

```
460 Если (rank == 1)
461   Объявляет — size_type lower_j = (std::max) (difference_type (i - lower_), difference_type (0));
462   Записывает в j значение (std::max) (j, lower_j)
463   Объявляет — size_type upper_j = (std::min) (i + 1 + upper_, size2_);
464   Записывает в j значение (std::min) (j, upper_j)
466 Возвращает iterator2 (*this, i, j)
```

<a id="sym-1708035"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 487 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::const_iterator1::const_iterator1()
```

AST · строки 487–488

```
487 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
488 Пустое тело функции.
```

<a id="sym-1708036"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 490 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::const_iterator1::const_iterator1(const self_type & m,size_type it1,size_type it2)
```

AST · строки 490–491

```
490 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
491 Пустое тело функции.
```

<a id="sym-1708037"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 493 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 493–494

```
493 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
494 Пустое тело функции.
```

<a id="sym-1708038"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 498 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 498–501

```
499 Операция — ++ it1_
500 Возвращает *this
```

<a id="sym-1708039"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 503 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 503–506

```
504 Операция — -- it1_
505 Возвращает *this
```

<a id="sym-1708040"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 508 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 508–511

```
509 Обновляет it1_ операцией += с n
510 Возвращает *this
```

<a id="sym-1708041"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 513 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 513–516

```
514 Обновляет it1_ операцией -= с n
515 Возвращает *this
```

<a id="sym-1708042"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 518 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 518–522

```
519 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
520 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
521 Возвращает it1_ - it.it1_
```

<a id="sym-1708043"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 526 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_matrix::const_iterator1::operator *() const
```

AST · строки 526–528

```
527 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1708044"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 530 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 530–532

```
531 Возвращает *(*this + n)
```

<a id="sym-1708045"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 539 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::begin() const
```

AST · строки 539–541

```
540 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1708046"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 546 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::cbegin() const
```

AST · строки 546–548

```
547 Возвращает begin ()
```

<a id="sym-1708047"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 553 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::end() const
```

AST · строки 553–555

```
554 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1708048"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 560 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::cend() const
```

AST · строки 560–562

```
561 Возвращает end ()
```

<a id="sym-1708049"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 567 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::rbegin() const
```

AST · строки 567–569

```
568 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1708050"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 574 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::crbegin() const
```

AST · строки 574–576

```
575 Возвращает rbegin ()
```

<a id="sym-1708051"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 581 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::rend() const
```

AST · строки 581–583

```
582 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1708052"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 588 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_matrix::const_iterator1::crend() const
```

AST · строки 588–590

```
589 Возвращает rend ()
```

<a id="sym-1708053"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 595 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::const_iterator1::index1() const
```

AST · строки 595–597

```
596 Возвращает it1_
```

<a id="sym-1708054"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 599 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::const_iterator1::index2() const
```

AST · строки 599–601

```
600 Возвращает it2_
```

<a id="sym-1708055"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 605 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 605–610

```
606 Вызывает container_const_reference<self_type>::assign (&it ())
607 Записывает в it1_ значение it.it1_
608 Записывает в it2_ значение it.it2_
609 Возвращает *this
```

<a id="sym-1708056"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 614 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 614–618

```
615 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
616 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
617 Возвращает it1_ == it.it1_
```

<a id="sym-1708057"></a>

## boost::numeric::ublas::banded_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 620 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 620–624

```
621 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
622 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
623 Возвращает it1_ < it.it1_
```

<a id="sym-1708058"></a>

## boost::numeric::ublas::banded_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 633 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_matrix::begin1() const
```

AST · строки 633–635

```
634 Возвращает find1 (0, 0, 0)
```

<a id="sym-1708059"></a>

## boost::numeric::ublas::banded_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 637 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_matrix::cbegin1() const
```

AST · строки 637–639

```
638 Возвращает begin1 ()
```

<a id="sym-1708060"></a>

## boost::numeric::ublas::banded_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 641 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_matrix::end1() const
```

AST · строки 641–643

```
642 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1708061"></a>

## boost::numeric::ublas::banded_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 645 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_matrix::cend1() const
```

AST · строки 645–647

```
646 Возвращает end1 ()
```

<a id="sym-1708062"></a>

## boost::numeric::ublas::banded_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 665 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::iterator1::iterator1()
```

AST · строки 665–666

```
665 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
666 Пустое тело функции.
```

<a id="sym-1708063"></a>

## boost::numeric::ublas::banded_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 668 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::iterator1::iterator1(self_type & m,size_type it1,size_type it2)
```

AST · строки 668–669

```
668 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
669 Пустое тело функции.
```

<a id="sym-1708064"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 673 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_matrix::iterator1::operator ++()
```

Границы Ctags · строки 673–676

```
674 Операция — ++ it1_
675 Возвращает *this
```

<a id="sym-1708065"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 678 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_matrix::iterator1::operator --()
```

Границы Ctags · строки 678–681

```
679 Операция — -- it1_
680 Возвращает *this
```

<a id="sym-1708066"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 683 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 683–686

```
684 Обновляет it1_ операцией += с n
685 Возвращает *this
```

<a id="sym-1708067"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 688 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 688–691

```
689 Обновляет it1_ операцией -= с n
690 Возвращает *this
```

<a id="sym-1708068"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 693 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 693–697

```
694 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
695 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
696 Возвращает it1_ - it.it1_
```

<a id="sym-1708069"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 701 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::iterator1::operator *() const
```

AST · строки 701–703

```
702 Возвращает (*this) ().at_element (it1_, it2_)
```

<a id="sym-1708070"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 705 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 705–707

```
706 Возвращает *(*this + n)
```

<a id="sym-1708071"></a>

## boost::numeric::ublas::banded_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 714 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::banded_matrix::iterator1::begin() const
```

AST · строки 714–716

```
715 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1708072"></a>

## boost::numeric::ublas::banded_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 721 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::banded_matrix::iterator1::end() const
```

AST · строки 721–723

```
722 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1708073"></a>

## boost::numeric::ublas::banded_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 729 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::banded_matrix::iterator1::rbegin() const
```

AST · строки 729–731

```
730 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1708074"></a>

## boost::numeric::ublas::banded_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 736 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::banded_matrix::iterator1::rend() const
```

AST · строки 736–738

```
737 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1708075"></a>

## boost::numeric::ublas::banded_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 743 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::iterator1::index1() const
```

AST · строки 743–745

```
744 Возвращает it1_
```

<a id="sym-1708076"></a>

## boost::numeric::ublas::banded_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 747 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::iterator1::index2() const
```

AST · строки 747–749

```
748 Возвращает it2_
```

<a id="sym-1708077"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 753 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 753–758

```
754 Вызывает container_reference<self_type>::assign (&it ())
755 Записывает в it1_ значение it.it1_
756 Записывает в it2_ значение it.it2_
757 Возвращает *this
```

<a id="sym-1708078"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 762 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 762–766

```
763 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
764 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
765 Возвращает it1_ == it.it1_
```

<a id="sym-1708079"></a>

## boost::numeric::ublas::banded_matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 768 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 768–772

```
769 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
770 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
771 Возвращает it1_ < it.it1_
```

<a id="sym-1708080"></a>

## boost::numeric::ublas::banded_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 783 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::banded_matrix::begin1()
```

AST · строки 783–785

```
784 Возвращает find1 (0, 0, 0)
```

<a id="sym-1708081"></a>

## boost::numeric::ublas::banded_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 787 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::banded_matrix::end1()
```

AST · строки 787–789

```
788 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1708082"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 807 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::const_iterator2::const_iterator2()
```

AST · строки 807–808

```
807 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
808 Пустое тело функции.
```

<a id="sym-1708083"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 810 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::const_iterator2::const_iterator2(const self_type & m,size_type it1,size_type it2)
```

AST · строки 810–811

```
810 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
811 Пустое тело функции.
```

<a id="sym-1708084"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 813 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 813–814

```
813 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
814 Пустое тело функции.
```

<a id="sym-1708085"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 818 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 818–821

```
819 Операция — ++ it2_
820 Возвращает *this
```

<a id="sym-1708086"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 823 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 823–826

```
824 Операция — -- it2_
825 Возвращает *this
```

<a id="sym-1708087"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 828 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 828–831

```
829 Обновляет it2_ операцией += с n
830 Возвращает *this
```

<a id="sym-1708088"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 833 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 833–836

```
834 Обновляет it2_ операцией -= с n
835 Возвращает *this
```

<a id="sym-1708089"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 838 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 838–842

```
839 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
840 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
841 Возвращает it2_ - it.it2_
```

<a id="sym-1708090"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 846 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_matrix::const_iterator2::operator *() const
```

AST · строки 846–848

```
847 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1708091"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 850 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 850–852

```
851 Возвращает *(*this + n)
```

<a id="sym-1708092"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 859 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::begin() const
```

AST · строки 859–861

```
860 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1708093"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 866 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::cbegin() const
```

AST · строки 866–868

```
867 Возвращает begin ()
```

<a id="sym-1708094"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 873 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::end() const
```

AST · строки 873–875

```
874 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1708095"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 880 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–882

```
881 Возвращает end()
```

<a id="sym-1708096"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 888 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::rbegin() const
```

AST · строки 888–890

```
889 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1708097"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 895 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::crbegin() const
```

AST · строки 895–897

```
896 Возвращает rbegin ()
```

<a id="sym-1708098"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 902 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::rend() const
```

AST · строки 902–904

```
903 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1708099"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 909 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_matrix::const_iterator2::crend() const
```

AST · строки 909–911

```
910 Возвращает rend ()
```

<a id="sym-1708100"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 916 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::const_iterator2::index1() const
```

AST · строки 916–918

```
917 Возвращает it1_
```

<a id="sym-1708101"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 920 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::const_iterator2::index2() const
```

AST · строки 920–922

```
921 Возвращает it2_
```

<a id="sym-1708102"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 926 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 926–931

```
927 Вызывает container_const_reference<self_type>::assign (&it ())
928 Записывает в it1_ значение it.it1_
929 Записывает в it2_ значение it.it2_
930 Возвращает *this
```

<a id="sym-1708103"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 935 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 935–939

```
936 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
937 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
938 Возвращает it2_ == it.it2_
```

<a id="sym-1708104"></a>

## boost::numeric::ublas::banded_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 941 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 941–945

```
942 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
943 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
944 Возвращает it2_ < it.it2_
```

<a id="sym-1708105"></a>

## boost::numeric::ublas::banded_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 954 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_matrix::begin2() const
```

AST · строки 954–956

```
955 Возвращает find2 (0, 0, 0)
```

<a id="sym-1708106"></a>

## boost::numeric::ublas::banded_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 958 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_matrix::cbegin2() const
```

AST · строки 958–960

```
959 Возвращает begin2 ()
```

<a id="sym-1708107"></a>

## boost::numeric::ublas::banded_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 962 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_matrix::end2() const
```

AST · строки 962–964

```
963 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1708108"></a>

## boost::numeric::ublas::banded_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 966 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_matrix::cend2() const
```

AST · строки 966–968

```
967 Возвращает end2 ()
```

<a id="sym-1708109"></a>

## boost::numeric::ublas::banded_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 986 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::iterator2::iterator2()
```

AST · строки 986–987

```
986 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
987 Пустое тело функции.
```

<a id="sym-1708110"></a>

## boost::numeric::ublas::banded_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 989 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_matrix::iterator2::iterator2(self_type & m,size_type it1,size_type it2)
```

AST · строки 989–990

```
989 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
990 Пустое тело функции.
```

<a id="sym-1708111"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 994 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_matrix::iterator2::operator ++()
```

Границы Ctags · строки 994–997

```
995 Операция — ++ it2_
996 Возвращает *this
```

<a id="sym-1708112"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 999 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_matrix::iterator2::operator --()
```

Границы Ctags · строки 999–1002

```
1000 Операция — -- it2_
1001 Возвращает *this
```

<a id="sym-1708113"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1004 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1004–1007

```
1005 Обновляет it2_ операцией += с n
1006 Возвращает *this
```

<a id="sym-1708114"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1009 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1009–1012

```
1010 Обновляет it2_ операцией -= с n
1011 Возвращает *this
```

<a id="sym-1708115"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1014 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 1014–1018

```
1015 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1016 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1017 Возвращает it2_ - it.it2_
```

<a id="sym-1708116"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1022 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::iterator2::operator *() const
```

AST · строки 1022–1024

```
1023 Возвращает (*this) ().at_element (it1_, it2_)
```

<a id="sym-1708117"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1026 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 1026–1028

```
1027 Возвращает *(*this + n)
```

<a id="sym-1708118"></a>

## boost::numeric::ublas::banded_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1035 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::banded_matrix::iterator2::begin() const
```

AST · строки 1035–1037

```
1036 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1708119"></a>

## boost::numeric::ublas::banded_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1042 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::banded_matrix::iterator2::end() const
```

AST · строки 1042–1044

```
1043 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1708120"></a>

## boost::numeric::ublas::banded_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1049 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::banded_matrix::iterator2::rbegin() const
```

AST · строки 1049–1051

```
1050 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1708121"></a>

## boost::numeric::ublas::banded_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1056 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::banded_matrix::iterator2::rend() const
```

AST · строки 1056–1058

```
1057 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1708122"></a>

## boost::numeric::ublas::banded_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1063 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::iterator2::index1() const
```

AST · строки 1063–1065

```
1064 Возвращает it1_
```

<a id="sym-1708123"></a>

## boost::numeric::ublas::banded_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1067 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_matrix::iterator2::index2() const
```

AST · строки 1067–1069

```
1068 Возвращает it2_
```

<a id="sym-1708124"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1073 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 1073–1078

```
1074 Вызывает container_reference<self_type>::assign (&it ())
1075 Записывает в it1_ значение it.it1_
1076 Записывает в it2_ значение it.it2_
1077 Возвращает *this
```

<a id="sym-1708125"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1082 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 1082–1086

```
1083 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1084 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1085 Возвращает it2_ == it.it2_
```

<a id="sym-1708126"></a>

## boost::numeric::ublas::banded_matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1088 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 1088–1092

```
1089 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1090 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1091 Возвращает it2_ < it.it2_
```

<a id="sym-1708127"></a>

## boost::numeric::ublas::banded_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1103 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::banded_matrix::begin2()
```

AST · строки 1103–1105

```
1104 Возвращает find2 (0, 0, 0)
```

<a id="sym-1708128"></a>

## boost::numeric::ublas::banded_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1107 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::banded_matrix::end2()
```

AST · строки 1107–1109

```
1108 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1708129"></a>

## boost::numeric::ublas::banded_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1114 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_matrix::rbegin1() const
```

AST · строки 1114–1116

```
1115 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1708130"></a>

## boost::numeric::ublas::banded_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1118 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_matrix::crbegin1() const
```

AST · строки 1118–1120

```
1119 Возвращает rbegin1 ()
```

<a id="sym-1708131"></a>

## boost::numeric::ublas::banded_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1122 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_matrix::rend1() const
```

AST · строки 1122–1124

```
1123 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1708132"></a>

## boost::numeric::ublas::banded_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1126 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_matrix::crend1() const
```

AST · строки 1126–1128

```
1127 Возвращает rend1 ()
```

<a id="sym-1708133"></a>

## boost::numeric::ublas::banded_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1131 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::banded_matrix::rbegin1()
```

AST · строки 1131–1133

```
1132 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1708134"></a>

## boost::numeric::ublas::banded_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1135 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::banded_matrix::rend1()
```

AST · строки 1135–1137

```
1136 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1708135"></a>

## boost::numeric::ublas::banded_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1140 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_matrix::rbegin2() const
```

AST · строки 1140–1142

```
1141 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1708136"></a>

## boost::numeric::ublas::banded_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1144 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_matrix::crbegin2() const
```

AST · строки 1144–1146

```
1145 Возвращает rbegin2 ()
```

<a id="sym-1708137"></a>

## boost::numeric::ublas::banded_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1148 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_matrix::rend2() const
```

AST · строки 1148–1150

```
1149 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1708138"></a>

## boost::numeric::ublas::banded_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1152 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_matrix::crend2() const
```

AST · строки 1152–1154

```
1153 Возвращает rend2 ()
```

<a id="sym-1708139"></a>

## boost::numeric::ublas::banded_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1157 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::banded_matrix::rbegin2()
```

AST · строки 1157–1159

```
1158 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1708140"></a>

## boost::numeric::ublas::banded_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1161 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::banded_matrix::rend2()
```

AST · строки 1161–1163

```
1162 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1708141"></a>

## boost::numeric::ublas::diagonal_matrix::diagonal_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1204 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_matrix::diagonal_matrix()
```

AST · строки 1204–1205

```
1204 Инициализирует — : matrix_type ()
1205 Пустое тело функции.
```

<a id="sym-1708142"></a>

## boost::numeric::ublas::diagonal_matrix::diagonal_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1207 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_matrix::diagonal_matrix(size_type size)
```

AST · строки 1207–1208

```
1207 Инициализирует — : matrix_type (size, size)
1208 Пустое тело функции.
```

<a id="sym-1708143"></a>

## boost::numeric::ublas::diagonal_matrix::diagonal_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1210 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_matrix::diagonal_matrix(size_type size,const array_type & data)
```

AST · строки 1210–1211

```
1210 Инициализирует — : matrix_type (size, size, 0, 0, data)
1211 Пустое тело функции.
```

<a id="sym-1708144"></a>

## boost::numeric::ublas::diagonal_matrix::diagonal_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1213 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_matrix::diagonal_matrix(size_type size1,size_type size2)
```

AST · строки 1213–1214

```
1213 Инициализирует — : matrix_type (size1, size2)
1214 Пустое тело функции.
```

<a id="sym-1708145"></a>

## boost::numeric::ublas::diagonal_matrix::diagonal_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1217 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_matrix::diagonal_matrix(const matrix_expression<AE> & ae)
```

AST · строки 1217–1218

```
1217 Инициализирует — : matrix_type (ae)
1218 Пустое тело функции.
```

<a id="sym-1708146"></a>

## boost::numeric::ublas::diagonal_matrix::~diagonal_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1220 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_matrix::~diagonal_matrix()
```

AST · строки 1220–1220

```
1220 Пустое тело функции.
```

<a id="sym-1708147"></a>

## boost::numeric::ublas::diagonal_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1224 · function

```
BOOST_UBLAS_INLINE diagonal_matrix & boost::numeric::ublas::diagonal_matrix::operator =(const diagonal_matrix & m)
```

Границы Ctags · строки 1224–1227

```
1225 Вызывает matrix_type::operator = (m)
1226 Возвращает *this
```

<a id="sym-1708148"></a>

## boost::numeric::ublas::diagonal_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1230 · function

```
BOOST_UBLAS_INLINE diagonal_matrix & boost::numeric::ublas::diagonal_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1230–1233

```
1231 Вызывает matrix_type::operator = (ae)
1232 Возвращает *this
```

<a id="sym-1708149"></a>

## boost::numeric::ublas::banded_adaptor::banded_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1281 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::banded_adaptor(matrix_type & data,size_type lower=0,size_type upper=0)
```

AST · строки 1281–1283

```
1281 Инициализирует — : matrix_expression<self_type> (), data_ (data), lower_ (lower), upper_ (upper)
1283 Пустое тело функции.
```

<a id="sym-1708150"></a>

## boost::numeric::ublas::banded_adaptor::banded_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1285 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::banded_adaptor(const banded_adaptor & m)
```

AST · строки 1285–1287

```
1285 Инициализирует — : matrix_expression<self_type> (), data_ (m.data_), lower_ (m.lower_), upper_ (m.upper_)
1287 Пустое тело функции.
```

<a id="sym-1708151"></a>

## boost::numeric::ublas::banded_adaptor::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1291 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::size1() const
```

AST · строки 1291–1293

```
1292 Возвращает data_.size1 ()
```

<a id="sym-1708152"></a>

## boost::numeric::ublas::banded_adaptor::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1295 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::size2() const
```

AST · строки 1295–1297

```
1296 Возвращает data_.size2 ()
```

<a id="sym-1708153"></a>

## boost::numeric::ublas::banded_adaptor::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1299 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::lower() const
```

AST · строки 1299–1301

```
1300 Возвращает lower_
```

<a id="sym-1708154"></a>

## boost::numeric::ublas::banded_adaptor::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1303 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::upper() const
```

AST · строки 1303–1305

```
1304 Возвращает upper_
```

<a id="sym-1708155"></a>

## boost::numeric::ublas::banded_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1309 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::banded_adaptor::data() const
```

Границы Ctags · строки 1309–1311

```
1310 Возвращает data_
```

<a id="sym-1708156"></a>

## boost::numeric::ublas::banded_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1313 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::banded_adaptor::data()
```

Границы Ctags · строки 1313–1315

```
1314 Возвращает data_
```

<a id="sym-1708157"></a>

## boost::numeric::ublas::banded_adaptor::is_element_in_band

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1319 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::is_element_in_band(size_type i,size_type j) const
```

AST · строки 1319–1322

```
1321 Возвращает (upper_+i >= j) && i <= ( j + lower_)
```

<a id="sym-1708158"></a>

## boost::numeric::ublas::banded_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1328 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1328–1348

```
1329 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1330 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1331 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
1332   Объявляет — size_type k = (std::max) (i, j);
1333   Объявляет — size_type l = lower_ + j - i;
1334   Если (k < (std::max) (size1 (), size2 ()) && l < lower_ + 1 + upper_)
1336     Возвращает data () (i, j)
1337   Ветка препроцессора — #elif BOOST_UBLAS_LEGACY_BANDED
1338     Объявляет — size_type k = j;
1339     Объявляет — size_type l = upper_ + i - j;
1340     Если (k < size2 () && l < lower_ + 1 + upper_)
1342       Возвращает data () (i, j)
1343     Ветка препроцессора — #else
1344       Если (is_element_in_band( i, j))
1345         Возвращает data () (i, j)
1347 Возвращает zero_
```

<a id="sym-1708159"></a>

## boost::numeric::ublas::banded_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1350 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_adaptor::operator () (size_type i,size_type j)
```

AST · строки 1350–1373

```
1351 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1352 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1353 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
1354   Объявляет — size_type k = (std::max) (i, j);
1355   Объявляет — size_type l = lower_ + j - i;
1356   Если (k < (std::max) (size1 (), size2 ()) && l < lower_ + 1 + upper_)
1358     Возвращает data () (i, j)
1359   Ветка препроцессора — #elif BOOST_UBLAS_LEGACY_BANDED
1360     Объявляет — size_type k = j;
1361     Объявляет — size_type l = upper_ + i - j;
1362     Если (k < size2 () && l < lower_ + 1 + upper_)
1364       Возвращает data () (i, j)
1365     Ветка препроцессора — #else
1366       Если (is_element_in_band( i, j))
1367         Возвращает data () (i, j)
1369 Ветка препроцессора — #ifndef BOOST_UBLAS_REFERENCE_CONST_MEMBER
1370   Вызывает bad_index ().raise ()
1372 Возвращает const_cast<reference>(zero_)
```

<a id="sym-1708160"></a>

## boost::numeric::ublas::banded_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1376 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1376–1399

```
1377 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1378 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1379 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
1380   Объявляет — size_type k = (std::max) (i, j);
1381   Объявляет — size_type l = lower_ + j - i;
1382   Если (k < (std::max) (size1 (), size2 ()) && l < lower_ + 1 + upper_)
1384     Возвращает data () (i, j)
1385   Ветка препроцессора — #elif BOOST_UBLAS_LEGACY_BANDED
1386     Объявляет — size_type k = j;
1387     Объявляет — size_type l = upper_ + i - j;
1388     Если (k < size2 () && l < lower_ + 1 + upper_)
1390       Возвращает data () (i, j)
1391     Ветка препроцессора — #else
1392       Если (is_element_in_band( i, j))
1393         Возвращает data () (i, j)
1395 Ветка препроцессора — #ifndef BOOST_UBLAS_REFERENCE_CONST_MEMBER
1396   Вызывает bad_index ().raise ()
1398 Возвращает const_cast<reference>(zero_)
```

<a id="sym-1708161"></a>

## boost::numeric::ublas::banded_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1404 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::operator =(const banded_adaptor & m)
```

Границы Ctags · строки 1404–1407

```
1405 Вызывает matrix_assign<scalar_assign> (*this, m)
1406 Возвращает *this
```

<a id="sym-1708162"></a>

## boost::numeric::ublas::banded_adaptor::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1409 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::assign_temporary(banded_adaptor & m)
```

Границы Ctags · строки 1409–1412

```
1410 Записывает в *this значение m
1411 Возвращает *this
```

<a id="sym-1708163"></a>

## boost::numeric::ublas::banded_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1415 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1415–1418

```
1416 Вызывает matrix_assign<scalar_assign> (*this, matrix<value_type> (ae))
1417 Возвращает *this
```

<a id="sym-1708164"></a>

## boost::numeric::ublas::banded_adaptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1421 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1421–1424

```
1422 Вызывает matrix_assign<scalar_assign> (*this, ae)
1423 Возвращает *this
```

<a id="sym-1708165"></a>

## boost::numeric::ublas::banded_adaptor::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1427 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1427–1430

```
1428 Вызывает matrix_assign<scalar_assign> (*this, matrix<value_type> (*this + ae))
1429 Возвращает *this
```

<a id="sym-1708166"></a>

## boost::numeric::ublas::banded_adaptor::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1433 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1433–1436

```
1434 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
1435 Возвращает *this
```

<a id="sym-1708167"></a>

## boost::numeric::ublas::banded_adaptor::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1439 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1439–1442

```
1440 Вызывает matrix_assign<scalar_assign> (*this, matrix<value_type> (*this - ae))
1441 Возвращает *this
```

<a id="sym-1708168"></a>

## boost::numeric::ublas::banded_adaptor::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1445 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1445–1448

```
1446 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
1447 Возвращает *this
```

<a id="sym-1708169"></a>

## boost::numeric::ublas::banded_adaptor::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1451 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::operator *=(const AT & at)
```

Границы Ctags · строки 1451–1454

```
1452 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
1453 Возвращает *this
```

<a id="sym-1708170"></a>

## boost::numeric::ublas::banded_adaptor::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1457 · function

```
BOOST_UBLAS_INLINE banded_adaptor & boost::numeric::ublas::banded_adaptor::operator /=(const AT & at)
```

Границы Ctags · строки 1457–1460

```
1458 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
1459 Возвращает *this
```

<a id="sym-1708171"></a>

## boost::numeric::ublas::banded_adaptor::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1464 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::same_closure(const banded_adaptor & ba) const
```

AST · строки 1464–1466

```
1465 Возвращает (*this).data ().same_closure (ba.data ())
```

<a id="sym-1708172"></a>

## boost::numeric::ublas::banded_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1470 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::banded_adaptor::swap(banded_adaptor & m)
```

AST · строки 1470–1476

```
1471 Если (this != &m)
1472   Вызывает BOOST_UBLAS_CHECK (lower_ == m.lower_, bad_size ())
1473   Вызывает BOOST_UBLAS_CHECK (upper_ == m.upper_, bad_size ())
1474   Вызывает matrix_swap<scalar_swap> (*this, m)
```

<a id="sym-1708173"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1478 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(banded_adaptor & m1,banded_adaptor & m2)
```

AST · строки 1478–1480

```
1479 Вызывает m1.swap (m2)
```

<a id="sym-1708174"></a>

## boost::numeric::ublas::banded_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1513 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_adaptor::find1(int rank,size_type i,size_type j) const
```

AST · строки 1513–1521

```
1514 Если (rank == 1)
1515   Объявляет — size_type lower_i = (std::max) (difference_type (j - upper_), difference_type (0));
1516   Записывает в i значение (std::max) (i, lower_i)
1517   Объявляет — size_type upper_i = (std::min) (j + 1 + lower_, size1 ());
1518   Записывает в i значение (std::min) (i, upper_i)
1520 Возвращает const_iterator1 (*this, data ().find1 (rank, i, j))
```

<a id="sym-1708175"></a>

## boost::numeric::ublas::banded_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1523 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::banded_adaptor::find1(int rank,size_type i,size_type j)
```

AST · строки 1523–1531

```
1524 Если (rank == 1)
1525   Объявляет — size_type lower_i = (std::max) (difference_type (j - upper_), difference_type (0));
1526   Записывает в i значение (std::max) (i, lower_i)
1527   Объявляет — size_type upper_i = (std::min) (j + 1 + lower_, size1 ());
1528   Записывает в i значение (std::min) (i, upper_i)
1530 Возвращает iterator1 (*this, data ().find1 (rank, i, j))
```

<a id="sym-1708176"></a>

## boost::numeric::ublas::banded_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1533 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_adaptor::find2(int rank,size_type i,size_type j) const
```

AST · строки 1533–1541

```
1534 Если (rank == 1)
1535   Объявляет — size_type lower_j = (std::max) (difference_type (i - lower_), difference_type (0));
1536   Записывает в j значение (std::max) (j, lower_j)
1537   Объявляет — size_type upper_j = (std::min) (i + 1 + upper_, size2 ());
1538   Записывает в j значение (std::min) (j, upper_j)
1540 Возвращает const_iterator2 (*this, data ().find2 (rank, i, j))
```

<a id="sym-1708177"></a>

## boost::numeric::ublas::banded_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1543 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::banded_adaptor::find2(int rank,size_type i,size_type j)
```

AST · строки 1543–1551

```
1544 Если (rank == 1)
1545   Объявляет — size_type lower_j = (std::max) (difference_type (i - lower_), difference_type (0));
1546   Записывает в j значение (std::max) (j, lower_j)
1547   Объявляет — size_type upper_j = (std::min) (i + 1 + upper_, size2 ());
1548   Записывает в j значение (std::min) (j, upper_j)
1550 Возвращает iterator2 (*this, data ().find2 (rank, i, j))
```

<a id="sym-1708178"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1572 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::const_iterator1::const_iterator1()
```

AST · строки 1572–1573

```
1572 Инициализирует — : container_const_reference<self_type> (), it1_ ()
1573 Пустое тело функции.
```

<a id="sym-1708179"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1575 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::const_iterator1::const_iterator1(const self_type & m,const const_subiterator1_type & it1)
```

AST · строки 1575–1576

```
1575 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1)
1576 Пустое тело функции.
```

<a id="sym-1708180"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1578 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 1578–1579

```
1578 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_)
1579 Пустое тело функции.
```

<a id="sym-1708181"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1583 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_adaptor::const_iterator1::operator ++()
```

Границы Ctags · строки 1583–1586

```
1584 Операция — ++ it1_
1585 Возвращает *this
```

<a id="sym-1708182"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1588 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_adaptor::const_iterator1::operator --()
```

Границы Ctags · строки 1588–1591

```
1589 Операция — -- it1_
1590 Возвращает *this
```

<a id="sym-1708183"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1593 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_adaptor::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1593–1596

```
1594 Обновляет it1_ операцией += с n
1595 Возвращает *this
```

<a id="sym-1708184"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1598 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_adaptor::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1598–1601

```
1599 Обновляет it1_ операцией -= с n
1600 Возвращает *this
```

<a id="sym-1708185"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1603 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_adaptor::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1603–1606

```
1604 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1605 Возвращает it1_ - it.it1_
```

<a id="sym-1708186"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1610 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_adaptor::const_iterator1::operator *() const
```

AST · строки 1610–1629

```
1611 Объявляет — size_type i = index1 ();
1612 Объявляет — size_type j = index2 ();
1613 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1614 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1615 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
1616   Объявляет — size_type k = (std::max) (i, j);
1617   Объявляет — size_type l = (*this) ().lower () + j - i;
1618   Если (k < (std::max) ((*this) ().size1 (), (*this) ().size2 ()) && l < (*this) ().lower () + 1 + (*this) ().upper ())
1620     Возвращает *it1_
1621   Ветка препроцессора — #else
1622     Объявляет — size_type k = j;
1623     Объявляет — size_type l = (*this) ().upper () + i - j;
1624     Если (k < (*this) ().size2 () && l < (*this) ().lower () + 1 + (*this) ().upper ())
1626       Возвращает *it1_
1628 Возвращает (*this) () (i, j)
```

<a id="sym-1708187"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1631 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_adaptor::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1631–1633

```
1632 Возвращает *(*this + n)
```

<a id="sym-1708188"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1640 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::begin() const
```

AST · строки 1640–1642

```
1641 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1708189"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1647 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::cbegin() const
```

AST · строки 1647–1649

```
1648 Возвращает begin ()
```

<a id="sym-1708190"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1654 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::end() const
```

AST · строки 1654–1656

```
1655 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1708191"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1661 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::cend() const
```

AST · строки 1661–1663

```
1662 Возвращает end ()
```

<a id="sym-1708192"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1668 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::rbegin() const
```

AST · строки 1668–1670

```
1669 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1708193"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1675 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::crbegin() const
```

AST · строки 1675–1677

```
1676 Возвращает rbegin ()
```

<a id="sym-1708194"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1682 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::rend() const
```

AST · строки 1682–1684

```
1683 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1708195"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1689 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::const_iterator1::crend() const
```

AST · строки 1689–1691

```
1690 Возвращает rend ()
```

<a id="sym-1708196"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1696 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::const_iterator1::index1() const
```

AST · строки 1696–1698

```
1697 Возвращает it1_.index1 ()
```

<a id="sym-1708197"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1700 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::const_iterator1::index2() const
```

AST · строки 1700–1702

```
1701 Возвращает it1_.index2 ()
```

<a id="sym-1708198"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1706 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::banded_adaptor::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1706–1710

```
1707 Вызывает container_const_reference<self_type>::assign (&it ())
1708 Записывает в it1_ значение it.it1_
1709 Возвращает *this
```

<a id="sym-1708199"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1714 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1714–1717

```
1715 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1716 Возвращает it1_ == it.it1_
```

<a id="sym-1708200"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1719 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1719–1722

```
1720 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1721 Возвращает it1_ < it.it1_
```

<a id="sym-1708201"></a>

## boost::numeric::ublas::banded_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1730 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_adaptor::begin1() const
```

AST · строки 1730–1732

```
1731 Возвращает find1 (0, 0, 0)
```

<a id="sym-1708202"></a>

## boost::numeric::ublas::banded_adaptor::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1734 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_adaptor::cbegin1() const
```

AST · строки 1734–1736

```
1735 Возвращает begin1 ()
```

<a id="sym-1708203"></a>

## boost::numeric::ublas::banded_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1738 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_adaptor::end1() const
```

AST · строки 1738–1740

```
1739 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1708204"></a>

## boost::numeric::ublas::banded_adaptor::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1742 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::banded_adaptor::cend1() const
```

AST · строки 1742–1744

```
1743 Возвращает end1 ()
```

<a id="sym-1708205"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1763 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::iterator1::iterator1()
```

AST · строки 1763–1764

```
1763 Инициализирует — : container_reference<self_type> (), it1_ ()
1764 Пустое тело функции.
```

<a id="sym-1708206"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1766 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::iterator1::iterator1(self_type & m,const subiterator1_type & it1)
```

AST · строки 1766–1767

```
1766 Инициализирует — : container_reference<self_type> (m), it1_ (it1)
1767 Пустое тело функции.
```

<a id="sym-1708207"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1771 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_adaptor::iterator1::operator ++()
```

Границы Ctags · строки 1771–1774

```
1772 Операция — ++ it1_
1773 Возвращает *this
```

<a id="sym-1708208"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1776 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_adaptor::iterator1::operator --()
```

Границы Ctags · строки 1776–1779

```
1777 Операция — -- it1_
1778 Возвращает *this
```

<a id="sym-1708209"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1781 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_adaptor::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1781–1784

```
1782 Обновляет it1_ операцией += с n
1783 Возвращает *this
```

<a id="sym-1708210"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1786 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_adaptor::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1786–1789

```
1787 Обновляет it1_ операцией -= с n
1788 Возвращает *this
```

<a id="sym-1708211"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1791 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_adaptor::iterator1::operator -(const iterator1 & it) const
```

AST · строки 1791–1794

```
1792 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1793 Возвращает it1_ - it.it1_
```

<a id="sym-1708212"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1798 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_adaptor::iterator1::operator *() const
```

AST · строки 1798–1817

```
1799 Объявляет — size_type i = index1 ();
1800 Объявляет — size_type j = index2 ();
1801 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1802 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1803 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
1804   Объявляет — size_type k = (std::max) (i, j);
1805   Объявляет — size_type l = (*this) ().lower () + j - i;
1806   Если (k < (std::max) ((*this) ().size1 (), (*this) ().size2 ()) && l < (*this) ().lower () + 1 + (*this) ().upper ())
1808     Возвращает *it1_
1809   Ветка препроцессора — #else
1810     Объявляет — size_type k = j;
1811     Объявляет — size_type l = (*this) ().upper () + i - j;
1812     Если (k < (*this) ().size2 () && l < (*this) ().lower () + 1 + (*this) ().upper ())
1814       Возвращает *it1_
1816 Возвращает (*this) () (i, j)
```

<a id="sym-1708213"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1819 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_adaptor::iterator1::operator [] (difference_type n) const
```

AST · строки 1819–1821

```
1820 Возвращает *(*this + n)
```

<a id="sym-1708214"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1828 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::banded_adaptor::iterator1::begin() const
```

AST · строки 1828–1830

```
1829 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1708215"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1835 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::banded_adaptor::iterator1::end() const
```

AST · строки 1835–1837

```
1836 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1708216"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1842 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::banded_adaptor::iterator1::rbegin() const
```

AST · строки 1842–1844

```
1843 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1708217"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1849 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::banded_adaptor::iterator1::rend() const
```

AST · строки 1849–1851

```
1850 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1708218"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1856 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::iterator1::index1() const
```

AST · строки 1856–1858

```
1857 Возвращает it1_.index1 ()
```

<a id="sym-1708219"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1860 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::iterator1::index2() const
```

AST · строки 1860–1862

```
1861 Возвращает it1_.index2 ()
```

<a id="sym-1708220"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1866 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::banded_adaptor::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 1866–1870

```
1867 Вызывает container_reference<self_type>::assign (&it ())
1868 Записывает в it1_ значение it.it1_
1869 Возвращает *this
```

<a id="sym-1708221"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1874 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 1874–1877

```
1875 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1876 Возвращает it1_ == it.it1_
```

<a id="sym-1708222"></a>

## boost::numeric::ublas::banded_adaptor::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1879 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::iterator1::operator <(const iterator1 & it) const
```

AST · строки 1879–1882

```
1880 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1881 Возвращает it1_ < it.it1_
```

<a id="sym-1708223"></a>

## boost::numeric::ublas::banded_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1892 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::banded_adaptor::begin1()
```

AST · строки 1892–1894

```
1893 Возвращает find1 (0, 0, 0)
```

<a id="sym-1708224"></a>

## boost::numeric::ublas::banded_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1896 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::banded_adaptor::end1()
```

AST · строки 1896–1898

```
1897 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1708225"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1918 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::const_iterator2::const_iterator2()
```

AST · строки 1918–1919

```
1918 Инициализирует — : container_const_reference<self_type> (), it2_ ()
1919 Пустое тело функции.
```

<a id="sym-1708226"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1921 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::const_iterator2::const_iterator2(const self_type & m,const const_subiterator2_type & it2)
```

AST · строки 1921–1922

```
1921 Инициализирует — : container_const_reference<self_type> (m), it2_ (it2)
1922 Пустое тело функции.
```

<a id="sym-1708227"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1924 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 1924–1925

```
1924 Инициализирует — : container_const_reference<self_type> (it ()), it2_ (it.it2_)
1925 Пустое тело функции.
```

<a id="sym-1708228"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1929 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_adaptor::const_iterator2::operator ++()
```

Границы Ctags · строки 1929–1932

```
1930 Операция — ++ it2_
1931 Возвращает *this
```

<a id="sym-1708229"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1934 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_adaptor::const_iterator2::operator --()
```

Границы Ctags · строки 1934–1937

```
1935 Операция — -- it2_
1936 Возвращает *this
```

<a id="sym-1708230"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1939 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_adaptor::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1939–1942

```
1940 Обновляет it2_ операцией += с n
1941 Возвращает *this
```

<a id="sym-1708231"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1944 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_adaptor::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1944–1947

```
1945 Обновляет it2_ операцией -= с n
1946 Возвращает *this
```

<a id="sym-1708232"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1949 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_adaptor::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 1949–1952

```
1950 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1951 Возвращает it2_ - it.it2_
```

<a id="sym-1708233"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1956 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_adaptor::const_iterator2::operator *() const
```

AST · строки 1956–1975

```
1957 Объявляет — size_type i = index1 ();
1958 Объявляет — size_type j = index2 ();
1959 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
1960 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
1961 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
1962   Объявляет — size_type k = (std::max) (i, j);
1963   Объявляет — size_type l = (*this) ().lower () + j - i;
1964   Если (k < (std::max) ((*this) ().size1 (), (*this) ().size2 ()) && l < (*this) ().lower () + 1 + (*this) ().upper ())
1966     Возвращает *it2_
1967   Ветка препроцессора — #else
1968     Объявляет — size_type k = j;
1969     Объявляет — size_type l = (*this) ().upper () + i - j;
1970     Если (k < (*this) ().size2 () && l < (*this) ().lower () + 1 + (*this) ().upper ())
1972       Возвращает *it2_
1974 Возвращает (*this) () (i, j)
```

<a id="sym-1708234"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1977 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::banded_adaptor::const_iterator2::operator [] (difference_type n) const
```

AST · строки 1977–1979

```
1978 Возвращает *(*this + n)
```

<a id="sym-1708235"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1986 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::begin() const
```

AST · строки 1986–1988

```
1987 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1708236"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 1993 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::cbegin() const
```

AST · строки 1993–1995

```
1994 Возвращает begin ()
```

<a id="sym-1708237"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2000 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::end() const
```

AST · строки 2000–2002

```
2001 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1708238"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2007 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::cend() const
```

AST · строки 2007–2009

```
2008 Возвращает end ()
```

<a id="sym-1708239"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2014 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::rbegin() const
```

AST · строки 2014–2016

```
2015 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1708240"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2021 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::crbegin() const
```

AST · строки 2021–2023

```
2022 Возвращает rbegin ()
```

<a id="sym-1708241"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2028 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::rend() const
```

AST · строки 2028–2030

```
2029 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1708242"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2035 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::const_iterator2::crend() const
```

AST · строки 2035–2037

```
2036 Возвращает rend ()
```

<a id="sym-1708243"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2042 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::const_iterator2::index1() const
```

AST · строки 2042–2044

```
2043 Возвращает it2_.index1 ()
```

<a id="sym-1708244"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2046 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::const_iterator2::index2() const
```

AST · строки 2046–2048

```
2047 Возвращает it2_.index2 ()
```

<a id="sym-1708245"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2052 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::banded_adaptor::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 2052–2056

```
2053 Вызывает container_const_reference<self_type>::assign (&it ())
2054 Записывает в it2_ значение it.it2_
2055 Возвращает *this
```

<a id="sym-1708246"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2060 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 2060–2063

```
2061 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2062 Возвращает it2_ == it.it2_
```

<a id="sym-1708247"></a>

## boost::numeric::ublas::banded_adaptor::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2065 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 2065–2068

```
2066 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2067 Возвращает it2_ < it.it2_
```

<a id="sym-1708248"></a>

## boost::numeric::ublas::banded_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2076 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_adaptor::begin2() const
```

AST · строки 2076–2078

```
2077 Возвращает find2 (0, 0, 0)
```

<a id="sym-1708249"></a>

## boost::numeric::ublas::banded_adaptor::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2080 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_adaptor::cbegin2() const
```

AST · строки 2080–2082

```
2081 Возвращает begin2 ()
```

<a id="sym-1708250"></a>

## boost::numeric::ublas::banded_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2084 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_adaptor::end2() const
```

AST · строки 2084–2086

```
2085 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1708251"></a>

## boost::numeric::ublas::banded_adaptor::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2088 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::banded_adaptor::cend2() const
```

AST · строки 2088–2090

```
2089 Возвращает end2 ()
```

<a id="sym-1708252"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2109 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::iterator2::iterator2()
```

AST · строки 2109–2110

```
2109 Инициализирует — : container_reference<self_type> (), it2_ ()
2110 Пустое тело функции.
```

<a id="sym-1708253"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2112 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::banded_adaptor::iterator2::iterator2(self_type & m,const subiterator2_type & it2)
```

AST · строки 2112–2113

```
2112 Инициализирует — : container_reference<self_type> (m), it2_ (it2)
2113 Пустое тело функции.
```

<a id="sym-1708254"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2117 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_adaptor::iterator2::operator ++()
```

Границы Ctags · строки 2117–2120

```
2118 Операция — ++ it2_
2119 Возвращает *this
```

<a id="sym-1708255"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2122 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_adaptor::iterator2::operator --()
```

Границы Ctags · строки 2122–2125

```
2123 Операция — -- it2_
2124 Возвращает *this
```

<a id="sym-1708256"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2127 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_adaptor::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 2127–2130

```
2128 Обновляет it2_ операцией += с n
2129 Возвращает *this
```

<a id="sym-1708257"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2132 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_adaptor::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 2132–2135

```
2133 Обновляет it2_ операцией -= с n
2134 Возвращает *this
```

<a id="sym-1708258"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2137 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::banded_adaptor::iterator2::operator -(const iterator2 & it) const
```

AST · строки 2137–2140

```
2138 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2139 Возвращает it2_ - it.it2_
```

<a id="sym-1708259"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2144 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_adaptor::iterator2::operator *() const
```

AST · строки 2144–2163

```
2145 Объявляет — size_type i = index1 ();
2146 Объявляет — size_type j = index2 ();
2147 Вызывает BOOST_UBLAS_CHECK (i < (*this) ().size1 (), bad_index ())
2148 Вызывает BOOST_UBLAS_CHECK (j < (*this) ().size2 (), bad_index ())
2149 Ветка препроцессора — #ifdef BOOST_UBLAS_OWN_BANDED
2150   Объявляет — size_type k = (std::max) (i, j);
2151   Объявляет — size_type l = (*this) ().lower () + j - i;
2152   Если (k < (std::max) ((*this) ().size1 (), (*this) ().size2 ()) && l < (*this) ().lower () + 1 + (*this) ().upper ())
2154     Возвращает *it2_
2155   Ветка препроцессора — #else
2156     Объявляет — size_type k = j;
2157     Объявляет — size_type l = (*this) ().upper () + i - j;
2158     Если (k < (*this) ().size2 () && l < (*this) ().lower () + 1 + (*this) ().upper ())
2160       Возвращает *it2_
2162 Возвращает (*this) () (i, j)
```

<a id="sym-1708260"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2165 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::banded_adaptor::iterator2::operator [] (difference_type n) const
```

AST · строки 2165–2167

```
2166 Возвращает *(*this + n)
```

<a id="sym-1708261"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2174 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::banded_adaptor::iterator2::begin() const
```

AST · строки 2174–2176

```
2175 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1708262"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2181 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::banded_adaptor::iterator2::end() const
```

AST · строки 2181–2183

```
2182 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1708263"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2188 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::banded_adaptor::iterator2::rbegin() const
```

AST · строки 2188–2190

```
2189 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1708264"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2195 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::banded_adaptor::iterator2::rend() const
```

AST · строки 2195–2197

```
2196 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1708265"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2202 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::iterator2::index1() const
```

AST · строки 2202–2204

```
2203 Возвращает it2_.index1 ()
```

<a id="sym-1708266"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2206 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::banded_adaptor::iterator2::index2() const
```

AST · строки 2206–2208

```
2207 Возвращает it2_.index2 ()
```

<a id="sym-1708267"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2212 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::banded_adaptor::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 2212–2216

```
2213 Вызывает container_reference<self_type>::assign (&it ())
2214 Записывает в it2_ значение it.it2_
2215 Возвращает *this
```

<a id="sym-1708268"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2220 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 2220–2223

```
2221 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2222 Возвращает it2_ == it.it2_
```

<a id="sym-1708269"></a>

## boost::numeric::ublas::banded_adaptor::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2225 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::banded_adaptor::iterator2::operator <(const iterator2 & it) const
```

AST · строки 2225–2228

```
2226 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2227 Возвращает it2_ < it.it2_
```

<a id="sym-1708270"></a>

## boost::numeric::ublas::banded_adaptor::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2238 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::banded_adaptor::begin2()
```

AST · строки 2238–2240

```
2239 Возвращает find2 (0, 0, 0)
```

<a id="sym-1708271"></a>

## boost::numeric::ublas::banded_adaptor::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2242 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::banded_adaptor::end2()
```

AST · строки 2242–2244

```
2243 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1708272"></a>

## boost::numeric::ublas::banded_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2249 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::rbegin1() const
```

AST · строки 2249–2251

```
2250 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1708273"></a>

## boost::numeric::ublas::banded_adaptor::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2253 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::crbegin1() const
```

AST · строки 2253–2255

```
2254 Возвращает rbegin1 ()
```

<a id="sym-1708274"></a>

## boost::numeric::ublas::banded_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2257 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::rend1() const
```

AST · строки 2257–2259

```
2258 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1708275"></a>

## boost::numeric::ublas::banded_adaptor::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2261 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::banded_adaptor::crend1() const
```

AST · строки 2261–2263

```
2262 Возвращает rend1 ()
```

<a id="sym-1708276"></a>

## boost::numeric::ublas::banded_adaptor::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2266 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::banded_adaptor::rbegin1()
```

AST · строки 2266–2268

```
2267 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1708277"></a>

## boost::numeric::ublas::banded_adaptor::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2270 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::banded_adaptor::rend1()
```

AST · строки 2270–2272

```
2271 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1708278"></a>

## boost::numeric::ublas::banded_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2275 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::rbegin2() const
```

AST · строки 2275–2277

```
2276 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1708279"></a>

## boost::numeric::ublas::banded_adaptor::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2279 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::crbegin2() const
```

AST · строки 2279–2281

```
2280 Возвращает rbegin2 ()
```

<a id="sym-1708280"></a>

## boost::numeric::ublas::banded_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2283 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::rend2() const
```

AST · строки 2283–2285

```
2284 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1708281"></a>

## boost::numeric::ublas::banded_adaptor::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2287 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::banded_adaptor::crend2() const
```

AST · строки 2287–2289

```
2288 Возвращает rend2 ()
```

<a id="sym-1708282"></a>

## boost::numeric::ublas::banded_adaptor::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2292 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::banded_adaptor::rbegin2()
```

AST · строки 2292–2294

```
2293 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1708283"></a>

## boost::numeric::ublas::banded_adaptor::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2296 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::banded_adaptor::rend2()
```

AST · строки 2296–2298

```
2297 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1708284"></a>

## boost::numeric::ublas::diagonal_adaptor::diagonal_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2348 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_adaptor::diagonal_adaptor()
```

AST · строки 2348–2349

```
2348 Инициализирует — : adaptor_type ()
2349 Пустое тело функции.
```

<a id="sym-1708285"></a>

## boost::numeric::ublas::diagonal_adaptor::diagonal_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2351 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_adaptor::diagonal_adaptor(matrix_type & data)
```

AST · строки 2351–2352

```
2351 Инициализирует — : adaptor_type (data)
2352 Пустое тело функции.
```

<a id="sym-1708286"></a>

## boost::numeric::ublas::diagonal_adaptor::~diagonal_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2354 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::diagonal_adaptor::~diagonal_adaptor()
```

AST · строки 2354–2354

```
2354 Пустое тело функции.
```

<a id="sym-1708287"></a>

## boost::numeric::ublas::diagonal_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2358 · function

```
BOOST_UBLAS_INLINE diagonal_adaptor & boost::numeric::ublas::diagonal_adaptor::operator =(const diagonal_adaptor & m)
```

Границы Ctags · строки 2358–2361

```
2359 Вызывает adaptor_type::operator = (m)
2360 Возвращает *this
```

<a id="sym-1708288"></a>

## boost::numeric::ublas::diagonal_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/banded.hpp, строка 2364 · function

```
BOOST_UBLAS_INLINE diagonal_adaptor & boost::numeric::ublas::diagonal_adaptor::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2364–2367

```
2365 Вызывает adaptor_type::operator = (ae)
2366 Возвращает *this
```

<a id="sym-1708289"></a>

## boost::numeric::ublas::blas_1::asum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 34 · function

```
type_traits<typename V::value_type>::real_type boost::numeric::ublas::blas_1::asum(const V & v)
```

AST · строки 34–36

```
35 Возвращает norm_1 (v)
```

<a id="sym-1708290"></a>

## boost::numeric::ublas::blas_1::nrm2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 47 · function

```
type_traits<typename V::value_type>::real_type boost::numeric::ublas::blas_1::nrm2(const V & v)
```

AST · строки 47–49

```
48 Возвращает norm_2 (v)
```

<a id="sym-1708291"></a>

## boost::numeric::ublas::blas_1::amax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 60 · function

```
type_traits<typename V::value_type>::real_type boost::numeric::ublas::blas_1::amax(const V & v)
```

AST · строки 60–62

```
61 Возвращает norm_inf (v)
```

<a id="sym-1708292"></a>

## boost::numeric::ublas::blas_1::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 75 · function

```
promote_traits<typename V1::value_type,typename V2::value_type>::promote_type boost::numeric::ublas::blas_1::dot(const V1 & v1,const V2 & v2)
```

AST · строки 75–77

```
76 Возвращает inner_prod (v1, v2)
```

<a id="sym-1708293"></a>

## boost::numeric::ublas::blas_1::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 89 · function

```
V1 & boost::numeric::ublas::blas_1::copy(V1 & v1,const V2 & v2)
```

Границы Ctags · строки 89–92

```
91 Возвращает v1.assign (v2)
```

<a id="sym-1708294"></a>

## boost::numeric::ublas::blas_1::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 103 · function

```
void boost::numeric::ublas::blas_1::swap(V1 & v1,V2 & v2)
```

AST · строки 103–106

```
105 Вызывает v1.swap (v2)
```

<a id="sym-1708295"></a>

## boost::numeric::ublas::blas_1::scal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 118 · function

```
V & boost::numeric::ublas::blas_1::scal(V & v,const T & t)
```

Границы Ctags · строки 118–121

```
120 Возвращает v *= t
```

<a id="sym-1708296"></a>

## boost::numeric::ublas::blas_1::axpy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 135 · function

```
V1 & boost::numeric::ublas::blas_1::axpy(V1 & v1,const T & t,const V2 & v2)
```

Границы Ctags · строки 135–138

```
137 Возвращает v1.plus_assign (t * v2)
```

<a id="sym-1708297"></a>

## boost::numeric::ublas::blas_1::rot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 158 · function

```
void boost::numeric::ublas::blas_1::rot(const T1 & t1,V1 & v1,const T2 & t2,V2 & v2)
```

AST · строки 158–164

```
160 Операция — typedef typename promote_traits<typename V1::value_type, typename V2::value_type>::promote_type promote_type;
161 Объявляет — vector<promote_type> vt (t1 * v1 + t2 * v2);
162 Вызывает v2.assign (- t2 * v1 + t1 * v2)
163 Вызывает v1.assign (vt)
```

<a id="sym-1708298"></a>

## boost::numeric::ublas::blas_2::tmv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 185 · function

```
V & boost::numeric::ublas::blas_2::tmv(V & v,const M & m)
```

Границы Ctags · строки 185–188

```
187 Возвращает v = prod (m, v)
```

<a id="sym-1708299"></a>

## boost::numeric::ublas::blas_2::tsv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 202 · function

```
V & boost::numeric::ublas::blas_2::tsv(V & v,const M & m,C)
```

Границы Ctags · строки 202–205

```
204 Возвращает v = solve (m, v, C ())
```

<a id="sym-1708300"></a>

## boost::numeric::ublas::blas_2::gmv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 223 · function

```
V1 & boost::numeric::ublas::blas_2::gmv(V1 & v1,const T1 & t1,const T2 & t2,const M & m,const V2 & v2)
```

Границы Ctags · строки 223–226

```
225 Возвращает v1 = t1 * v1 + t2 * prod (m, v2)
```

<a id="sym-1708301"></a>

## boost::numeric::ublas::blas_2::gr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 242 · function

```
M & boost::numeric::ublas::blas_2::gr(M & m,const T & t,const V1 & v1,const V2 & v2)
```

Границы Ctags · строки 242–249

```
244 Ветка препроцессора — #ifndef BOOST_UBLAS_SIMPLE_ET_DEBUG
245   Возвращает m += t * outer_prod (v1, v2)
246   Ветка препроцессора — #else
247     Возвращает m = m + t * outer_prod (v1, v2)
```

<a id="sym-1708302"></a>

## boost::numeric::ublas::blas_2::sr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 263 · function

```
M & boost::numeric::ublas::blas_2::sr(M & m,const T & t,const V & v)
```

Границы Ctags · строки 263–270

```
265 Ветка препроцессора — #ifndef BOOST_UBLAS_SIMPLE_ET_DEBUG
266   Возвращает m += t * outer_prod (v, v)
267   Ветка препроцессора — #else
268     Возвращает m = m + t * outer_prod (v, v)
```

<a id="sym-1708303"></a>

## boost::numeric::ublas::blas_2::hr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 284 · function

```
M & boost::numeric::ublas::blas_2::hr(M & m,const T & t,const V & v)
```

Границы Ctags · строки 284–291

```
286 Ветка препроцессора — #ifndef BOOST_UBLAS_SIMPLE_ET_DEBUG
287   Возвращает m += t * outer_prod (v, conj (v))
288   Ветка препроцессора — #else
289     Возвращает m = m + t * outer_prod (v, conj (v))
```

<a id="sym-1708304"></a>

## boost::numeric::ublas::blas_2::sr2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 307 · function

```
M & boost::numeric::ublas::blas_2::sr2(M & m,const T & t,const V1 & v1,const V2 & v2)
```

Границы Ctags · строки 307–314

```
309 Ветка препроцессора — #ifndef BOOST_UBLAS_SIMPLE_ET_DEBUG
310   Возвращает m += t * (outer_prod (v1, v2) + outer_prod (v2, v1))
311   Ветка препроцессора — #else
312     Возвращает m = m + t * (outer_prod (v1, v2) + outer_prod (v2, v1))
```

<a id="sym-1708305"></a>

## boost::numeric::ublas::blas_2::hr2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 330 · function

```
M & boost::numeric::ublas::blas_2::hr2(M & m,const T & t,const V1 & v1,const V2 & v2)
```

Границы Ctags · строки 330–337

```
332 Ветка препроцессора — #ifndef BOOST_UBLAS_SIMPLE_ET_DEBUG
333   Возвращает m += t * outer_prod (v1, conj (v2)) + type_traits<T>::conj (t) * outer_prod (v2, conj (v1))
334   Ветка препроцессора — #else
335     Возвращает m = m + t * outer_prod (v1, conj (v2)) + type_traits<T>::conj (t) * outer_prod (v2, conj (v1))
```

<a id="sym-1708306"></a>

## boost::numeric::ublas::blas_3::tmm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 363 · function

```
M1 & boost::numeric::ublas::blas_3::tmm(M1 & m1,const T & t,const M2 & m2,const M3 & m3)
```

Границы Ctags · строки 363–366

```
365 Возвращает m1 = t * prod (m2, m3)
```

<a id="sym-1708307"></a>

## boost::numeric::ublas::blas_3::tsm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 382 · function

```
M1 & boost::numeric::ublas::blas_3::tsm(M1 & m1,const T & t,const M2 & m2,C)
```

Границы Ctags · строки 382–385

```
384 Возвращает m1 = solve (m2, t * m1, C ())
```

<a id="sym-1708308"></a>

## boost::numeric::ublas::blas_3::gmm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 403 · function

```
M1 & boost::numeric::ublas::blas_3::gmm(M1 & m1,const T1 & t1,const T2 & t2,const M2 & m2,const M3 & m3)
```

Границы Ctags · строки 403–406

```
405 Возвращает m1 = t1 * m1 + t2 * prod (m2, m3)
```

<a id="sym-1708309"></a>

## boost::numeric::ublas::blas_3::srk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 423 · function

```
M1 & boost::numeric::ublas::blas_3::srk(M1 & m1,const T1 & t1,const T2 & t2,const M2 & m2)
```

Границы Ctags · строки 423–426

```
425 Возвращает m1 = t1 * m1 + t2 * prod (m2, trans (m2))
```

<a id="sym-1708310"></a>

## boost::numeric::ublas::blas_3::hrk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 443 · function

```
M1 & boost::numeric::ublas::blas_3::hrk(M1 & m1,const T1 & t1,const T2 & t2,const M2 & m2)
```

Границы Ctags · строки 443–446

```
445 Возвращает m1 = t1 * m1 + t2 * prod (m2, herm (m2))
```

<a id="sym-1708311"></a>

## boost::numeric::ublas::blas_3::sr2k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 465 · function

```
M1 & boost::numeric::ublas::blas_3::sr2k(M1 & m1,const T1 & t1,const T2 & t2,const M2 & m2,const M3 & m3)
```

Границы Ctags · строки 465–468

```
467 Возвращает m1 = t1 * m1 + t2 * (prod (m2, trans (m3)) + prod (m3, trans (m2)))
```

<a id="sym-1708312"></a>

## boost::numeric::ublas::blas_3::hr2k

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/blas.hpp, строка 487 · function

```
M1 & boost::numeric::ublas::blas_3::hr2k(M1 & m1,const T1 & t1,const T2 & t2,const M2 & m2,const M3 & m3)
```

Границы Ctags · строки 487–493

```
489 Возвращает m1 = t1 * m1 + t2 * prod (m2, herm (m3)) + type_traits<T2>::conj (t2) * prod (m3, herm (m2))
```

<a id="sym-1708313"></a>

## boost::numeric::ublas::Indexed1DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 27 · function

```
void boost::numeric::ublas::Indexed1DIteratorConcept::constraints()
```

AST · строки 27–31

```
28 Объявляет — iterator_type it = iterator_type ();
30 Вызывает it.index ()
```

<a id="sym-1708314"></a>

## boost::numeric::ublas::IndexedBidirectional1DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 38 · function

```
void boost::numeric::ublas::IndexedBidirectional1DIteratorConcept::constraints()
```

AST · строки 38–41

```
39 Вызывает function_requires< BidirectionalIteratorConcept<iterator_type> >()
40 Вызывает function_requires< Indexed1DIteratorConcept<iterator_type> >()
```

<a id="sym-1708315"></a>

## boost::numeric::ublas::Mutable_IndexedBidirectional1DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 48 · function

```
void boost::numeric::ublas::Mutable_IndexedBidirectional1DIteratorConcept::constraints()
```

AST · строки 48–51

```
49 Вызывает function_requires< Mutable_BidirectionalIteratorConcept<iterator_type> >()
50 Вызывает function_requires< Indexed1DIteratorConcept<iterator_type> >()
```

<a id="sym-1708316"></a>

## boost::numeric::ublas::IndexedRandomAccess1DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 58 · function

```
void boost::numeric::ublas::IndexedRandomAccess1DIteratorConcept::constraints()
```

AST · строки 58–61

```
59 Вызывает function_requires< RandomAccessIteratorConcept<iterator_type> >()
60 Вызывает function_requires< Indexed1DIteratorConcept<iterator_type> >()
```

<a id="sym-1708317"></a>

## boost::numeric::ublas::Mutable_IndexedRandomAccess1DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 68 · function

```
void boost::numeric::ublas::Mutable_IndexedRandomAccess1DIteratorConcept::constraints()
```

AST · строки 68–71

```
69 Вызывает function_requires< Mutable_RandomAccessIteratorConcept<iterator_type> >()
70 Вызывает function_requires< Indexed1DIteratorConcept<iterator_type> >()
```

<a id="sym-1708318"></a>

## boost::numeric::ublas::Indexed2DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 80 · function

```
void boost::numeric::ublas::Indexed2DIteratorConcept::constraints()
```

AST · строки 80–95

```
81 Объявляет — iterator_type it = iterator_type ();
83 Вызывает it.index1 ()
84 Вызывает it.index2 ()
86 Объявляет — dual_iterator_type it_begin (it.begin ());
87 Объявляет — dual_iterator_type it_end (it.end ());
89 Объявляет — dual_reverse_iterator_type it_rbegin (it.rbegin ());
90 Объявляет — dual_reverse_iterator_type it_rend (it.rend ());
91 Вызывает ignore_unused_variable_warning (it_begin)
92 Вызывает ignore_unused_variable_warning (it_end)
93 Вызывает ignore_unused_variable_warning (it_rbegin)
94 Вызывает ignore_unused_variable_warning (it_rend)
```

<a id="sym-1708319"></a>

## boost::numeric::ublas::IndexedBidirectional2DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 103 · function

```
void boost::numeric::ublas::IndexedBidirectional2DIteratorConcept::constraints()
```

AST · строки 103–108

```
104 Вызывает function_requires< BidirectionalIteratorConcept<subiterator1_type> >()
105 Вызывает function_requires< BidirectionalIteratorConcept<subiterator2_type> >()
106 Вызывает function_requires< Indexed2DIteratorConcept<subiterator1_type> >()
107 Вызывает function_requires< Indexed2DIteratorConcept<subiterator2_type> >()
```

<a id="sym-1708320"></a>

## boost::numeric::ublas::Mutable_IndexedBidirectional2DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 116 · function

```
void boost::numeric::ublas::Mutable_IndexedBidirectional2DIteratorConcept::constraints()
```

AST · строки 116–121

```
117 Вызывает function_requires< Mutable_BidirectionalIteratorConcept<subiterator1_type> >()
118 Вызывает function_requires< Mutable_BidirectionalIteratorConcept<subiterator2_type> >()
119 Вызывает function_requires< Indexed2DIteratorConcept<subiterator1_type> >()
120 Вызывает function_requires< Indexed2DIteratorConcept<subiterator2_type> >()
```

<a id="sym-1708321"></a>

## boost::numeric::ublas::IndexedRandomAccess2DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 129 · function

```
void boost::numeric::ublas::IndexedRandomAccess2DIteratorConcept::constraints()
```

AST · строки 129–134

```
130 Вызывает function_requires< RandomAccessIteratorConcept<subiterator1_type> >()
131 Вызывает function_requires< RandomAccessIteratorConcept<subiterator2_type> >()
132 Вызывает function_requires< Indexed2DIteratorConcept<subiterator1_type> >()
133 Вызывает function_requires< Indexed2DIteratorConcept<subiterator2_type> >()
```

<a id="sym-1708322"></a>

## boost::numeric::ublas::Mutable_IndexedRandomAccess2DIteratorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 142 · function

```
void boost::numeric::ublas::Mutable_IndexedRandomAccess2DIteratorConcept::constraints()
```

AST · строки 142–147

```
143 Вызывает function_requires< Mutable_RandomAccessIteratorConcept<subiterator1_type> >()
144 Вызывает function_requires< Mutable_RandomAccessIteratorConcept<subiterator2_type> >()
145 Вызывает function_requires< Indexed2DIteratorConcept<subiterator1_type> >()
146 Вызывает function_requires< Indexed2DIteratorConcept<subiterator2_type> >()
```

<a id="sym-1708323"></a>

## boost::numeric::ublas::StorageArrayConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 156 · function

```
void boost::numeric::ublas::StorageArrayConcept::constraints()
```

AST · строки 156–164

```
157 Вызывает function_requires< RandomAccessContainerConcept<container_type> >()
158 Объявляет — size_type n (0);
160 Объявляет — container_type c = container_type (n);
162 Вызывает container_type (n, value_type (5))
163 Вызывает ignore_unused_variable_warning (c)
```

<a id="sym-1708324"></a>

## boost::numeric::ublas::Mutable_StorageArrayConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 174 · function

```
void boost::numeric::ublas::Mutable_StorageArrayConcept::constraints()
```

AST · строки 174–185

```
175 Вызывает function_requires< Mutable_RandomAccessContainerConcept<container_type> > ()
176 Объявляет — size_type n (0);
178 Объявляет — container_type c = container_type (n);
180 Записывает в c значение container_type (n, value_type (3))
182 Вызывает c.resize (n, value_type (5))
184 Вызывает c.resize (n)
```

<a id="sym-1708325"></a>

## boost::numeric::ublas::StorageSparseConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 193 · function

```
void boost::numeric::ublas::StorageSparseConcept::constraints()
```

AST · строки 193–195

```
194 Вызывает function_requires< ReversibleContainerConcept<container_type> > ()
```

<a id="sym-1708326"></a>

## boost::numeric::ublas::Mutable_StorageSparseConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 205 · function

```
void boost::numeric::ublas::Mutable_StorageSparseConcept::constraints()
```

AST · строки 205–219

```
207 Вызывает function_requires< ReversibleContainerConcept<container_type> >()
208 Объявляет — container_type c = container_type ();
209 Объявляет — value_type t = value_type ();
210 Объявляет — iterator_type it = iterator_type (), it1 = iterator_type (), it2 = iterator_type ();
212 Вызывает c.insert (it, t)
214 Вызывает c.erase (it)
216 Вызывает c.erase (it1, it2)
218 Вызывает c.clear ()
```

<a id="sym-1708327"></a>

## boost::numeric::ublas::IndexSetConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 228 · function

```
void boost::numeric::ublas::IndexSetConcept::constraints()
```

AST · строки 228–237

```
229 Вызывает function_requires< AssignableConcept<generator_type> >()
230 Вызывает function_requires< ReversibleContainerConcept<generator_type> >()
231 Объявляет — generator_type g = generator_type ();
232 Объявляет — size_type n (0);
233 Объявляет — value_type t;
235 Записывает в t значение g (n)
236 Вызывает ignore_unused_variable_warning (t)
```

<a id="sym-1708328"></a>

## boost::numeric::ublas::ScalarExpressionConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 256 · function

```
void boost::numeric::ublas::ScalarExpressionConcept::constraints()
```

AST · строки 256–263

```
257 Объявляет — scalar_expression_type *sp;
258 Объявляет — scalar_expression_type s = *sp;
259 Объявляет — value_type t;
261 Записывает в t значение s
262 Вызывает ignore_unused_variable_warning (t)
```

<a id="sym-1708329"></a>

## boost::numeric::ublas::VectorExpressionConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 291 · function

```
void boost::numeric::ublas::VectorExpressionConcept::constraints()
```

AST · строки 291–319

```
292 Объявляет — vector_expression_type *vp;
293 Объявляет — const vector_expression_type *cvp;
294 Объявляет — vector_expression_type v = *vp;
295 Объявляет — const vector_expression_type cv = *cvp;
296 Объявляет — size_type n (0), i (0);
297 Объявляет — value_type t;
299 Объявляет — const_iterator_type cit (v.find (i));
301 Объявляет — const_iterator_type cit_begin (v.begin ());
303 Объявляет — const_iterator_type cit_end (v.end ());
305 Записывает в n значение v.size ()
307 Объявляет — const_reverse_iterator_type crit_begin (cv.rbegin ());
309 Объявляет — const_reverse_iterator_type crit_end (cv.rend ());
311 Записывает в t значение v (i)
312 Вызывает ignore_unused_variable_warning (n)
313 Вызывает ignore_unused_variable_warning (cit)
314 Вызывает ignore_unused_variable_warning (cit_begin)
315 Вызывает ignore_unused_variable_warning (cit_end)
316 Вызывает ignore_unused_variable_warning (crit_begin)
317 Вызывает ignore_unused_variable_warning (crit_end)
318 Вызывает ignore_unused_variable_warning (t)
```

<a id="sym-1708330"></a>

## boost::numeric::ublas::Mutable_VectorExpressionConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 330 · function

```
void boost::numeric::ublas::Mutable_VectorExpressionConcept::constraints()
```

AST · строки 330–362

```
331 Вызывает function_requires< AssignableConcept<vector_expression_type> >()
332 Вызывает function_requires< VectorExpressionConcept<vector_expression_type> >()
333 Объявляет — vector_expression_type *vp;
334 Объявляет — vector_expression_type v = *vp, v1 = *vp, v2 = *vp;
335 Объявляет — size_type i (0);
336 Объявляет — value_type t = value_type ();
338 Объявляет — iterator_type it (v.find (i));
340 Объявляет — iterator_type it_begin (v.begin ());
342 Объявляет — iterator_type it_end (v.end ());
344 Вызывает v1.swap (v2)
346 Объявляет — reverse_iterator_type rit_begin (v.rbegin ());
348 Объявляет — reverse_iterator_type rit_end (v.rend ());
350 Записывает в v2 значение v1
351 Вызывает v2.assign (v1)
352 Обновляет v2 операцией += с v1
353 Вызывает v2.plus_assign (v1)
354 Обновляет v2 операцией -= с v1
355 Вызывает v2.minus_assign (v1)
356 Обновляет v операцией *= с t
357 Вызывает ignore_unused_variable_warning (it)
358 Вызывает ignore_unused_variable_warning (it_begin)
359 Вызывает ignore_unused_variable_warning (it_end)
360 Вызывает ignore_unused_variable_warning (rit_begin)
361 Вызывает ignore_unused_variable_warning (rit_end)
```

<a id="sym-1708331"></a>

## boost::numeric::ublas::MatrixExpressionConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 376 · function

```
void boost::numeric::ublas::MatrixExpressionConcept::constraints()
```

AST · строки 376–415

```
377 Объявляет — matrix_expression_type *mp;
378 Объявляет — const matrix_expression_type *cmp;
379 Объявляет — matrix_expression_type m = *mp;
380 Объявляет — const matrix_expression_type cm = *cmp;
381 Объявляет — size_type n (0), i (0), j (0);
382 Объявляет — value_type t;
384 Объявляет — const_subiterator1_type cit1 (m.find1 (0, i, j));
385 Объявляет — const_subiterator2_type cit2 (m.find2 (0, i, j));
387 Объявляет — const_subiterator1_type cit1_begin (m.begin1 ());
388 Объявляет — const_subiterator2_type cit2_begin (m.begin2 ());
390 Объявляет — const_subiterator1_type cit1_end (m.end1 ());
391 Объявляет — const_subiterator2_type cit2_end (m.end2 ());
393 Записывает в n значение m.size1 ()
394 Записывает в n значение m.size2 ()
396 Объявляет — const_reverse_subiterator1_type crit1_begin (cm.rbegin1 ());
397 Объявляет — const_reverse_subiterator2_type crit2_begin (cm.rbegin2 ());
399 Объявляет — const_reverse_subiterator1_type crit1_end (cm.rend1 ());
400 Объявляет — const_reverse_subiterator2_type crit2_end (cm.rend2 ());
402 Записывает в t значение m (i, j)
403 Вызывает ignore_unused_variable_warning (n)
404 Вызывает ignore_unused_variable_warning (cit1)
405 Вызывает ignore_unused_variable_warning (cit2)
406 Вызывает ignore_unused_variable_warning (cit1_begin)
407 Вызывает ignore_unused_variable_warning (cit2_begin)
408 Вызывает ignore_unused_variable_warning (cit1_end)
409 Вызывает ignore_unused_variable_warning (cit2_end)
410 Вызывает ignore_unused_variable_warning (crit1_begin)
411 Вызывает ignore_unused_variable_warning (crit2_begin)
412 Вызывает ignore_unused_variable_warning (crit1_end)
413 Вызывает ignore_unused_variable_warning (crit2_end)
414 Вызывает ignore_unused_variable_warning (t)
```

<a id="sym-1708332"></a>

## boost::numeric::ublas::Mutable_MatrixExpressionConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 428 · function

```
void boost::numeric::ublas::Mutable_MatrixExpressionConcept::constraints()
```

AST · строки 428–470

```
429 Вызывает function_requires< AssignableConcept<matrix_expression_type> >()
430 Вызывает function_requires< MatrixExpressionConcept<matrix_expression_type> >()
431 Объявляет — matrix_expression_type *mp;
432 Объявляет — matrix_expression_type m = *mp, m1 = *mp, m2 = *mp;
433 Объявляет — size_type i (0), j (0);
434 Объявляет — value_type t = value_type ();
436 Объявляет — subiterator1_type it1 (m.find1 (0, i, j));
437 Объявляет — subiterator2_type it2 (m.find2 (0, i, j));
439 Объявляет — subiterator1_type it1_begin (m.begin1 ());
440 Объявляет — subiterator2_type it2_begin (m.begin2 ());
442 Объявляет — subiterator1_type it1_end (m.end1 ());
443 Объявляет — subiterator2_type it2_end (m.end2 ());
445 Вызывает m1.swap (m2)
447 Объявляет — reverse_subiterator1_type rit1_begin (m.rbegin1 ());
448 Объявляет — reverse_subiterator2_type rit2_begin (m.rbegin2 ());
450 Объявляет — reverse_subiterator1_type rit1_end (m.rend1 ());
451 Объявляет — reverse_subiterator2_type rit2_end (m.rend2 ());
453 Записывает в m2 значение m1
454 Вызывает m2.assign (m1)
455 Обновляет m2 операцией += с m1
456 Вызывает m2.plus_assign (m1)
457 Обновляет m2 операцией -= с m1
458 Вызывает m2.minus_assign (m1)
459 Обновляет m операцией *= с t
460 Вызывает ignore_unused_variable_warning (it1)
461 Вызывает ignore_unused_variable_warning (it2)
462 Вызывает ignore_unused_variable_warning (it1_begin)
463 Вызывает ignore_unused_variable_warning (it2_begin)
464 Вызывает ignore_unused_variable_warning (it1_end)
465 Вызывает ignore_unused_variable_warning (it2_end)
466 Вызывает ignore_unused_variable_warning (rit1_begin)
467 Вызывает ignore_unused_variable_warning (rit2_begin)
468 Вызывает ignore_unused_variable_warning (rit1_end)
469 Вызывает ignore_unused_variable_warning (rit2_end)
```

<a id="sym-1708333"></a>

## boost::numeric::ublas::VectorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 480 · function

```
void boost::numeric::ublas::VectorConcept::constraints()
```

AST · строки 480–490

```
481 Вызывает function_requires< VectorExpressionConcept<vector_type> >()
482 Объявляет — size_type n (0);
483 Объявляет — size_type i (0);
485 Объявляет — vector_type v (n);
487 Объявляет — const_pointer p = v.find_element (i);
489 Вызывает ignore_unused_variable_warning (p)
```

<a id="sym-1708334"></a>

## boost::numeric::ublas::Mutable_VectorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 500 · function

```
void boost::numeric::ublas::Mutable_VectorConcept::constraints()
```

AST · строки 500–520

```
501 Вызывает function_requires< VectorConcept<vector_type> >()
502 Вызывает function_requires< DefaultConstructible<vector_type> >()
503 Вызывает function_requires< Mutable_VectorExpressionConcept<vector_type> >()
504 Объявляет — size_type n (0);
505 Объявляет — value_type t = value_type ();
506 Объявляет — size_type i (0);
507 Объявляет — vector_type v;
509 Объявляет — pointer p = v.find_element (i);
511 Объявляет — value_type r = v.insert_element (i, t);
512 Записывает в v.insert_element (i, t) значение r
514 Вызывает v.clear ()
516 Вызывает v.resize (n)
518 Вызывает ignore_unused_variable_warning (p)
519 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708335"></a>

## boost::numeric::ublas::SparseVectorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 528 · function

```
void boost::numeric::ublas::SparseVectorConcept::constraints()
```

AST · строки 528–530

```
529 Вызывает function_requires< VectorConcept<vector_type> >()
```

<a id="sym-1708336"></a>

## boost::numeric::ublas::Mutable_SparseVectorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 539 · function

```
void boost::numeric::ublas::Mutable_SparseVectorConcept::constraints()
```

AST · строки 539–546

```
540 Вызывает function_requires< SparseVectorConcept<vector_type> >()
541 Вызывает function_requires< Mutable_VectorConcept<vector_type> >()
542 Объявляет — size_type i (0);
543 Объявляет — vector_type v;
545 Вызывает v.erase_element (i)
```

<a id="sym-1708337"></a>

## boost::numeric::ublas::MatrixConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 556 · function

```
void boost::numeric::ublas::MatrixConcept::constraints()
```

AST · строки 556–571

```
557 Вызывает function_requires< MatrixExpressionConcept<matrix_type> >()
558 Объявляет — size_type n (0);
559 Объявляет — size_type i (0), j (0);
561 Объявляет — matrix_type m (n, n);
563 Ветка препроцессора — #ifndef SKIP_BAD
564   Объявляет — const_pointer p = m.find_element (i, j);
565   Ветка препроцессора — #else
566     Объявляет — const_pointer p;
567     Вызывает ignore_unused_variable_warning (i)
568     Вызывает ignore_unused_variable_warning (j)
570 Вызывает ignore_unused_variable_warning (p)
```

<a id="sym-1708338"></a>

## boost::numeric::ublas::Mutable_MatrixConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 581 · function

```
void boost::numeric::ublas::Mutable_MatrixConcept::constraints()
```

AST · строки 581–608

```
582 Вызывает function_requires< MatrixConcept<matrix_type> >()
583 Вызывает function_requires< DefaultConstructible<matrix_type> >()
584 Вызывает function_requires< Mutable_MatrixExpressionConcept<matrix_type> >()
585 Объявляет — size_type n (0);
586 Объявляет — value_type t = value_type ();
587 Объявляет — size_type i (0), j (0);
588 Объявляет — matrix_type m;
590 Ветка препроцессора — #ifndef SKIP_BAD
591   Объявляет — pointer p = m.find_element (i, j);
592   Вызывает ignore_unused_variable_warning (i)
593   Вызывает ignore_unused_variable_warning (j)
594   Ветка препроцессора — #else
595     Объявляет — pointer p;
598 Объявляет — value_type r = m.insert_element (i, j, t);
599 Записывает в m.insert_element (i, j, t) значение r
601 Вызывает m.clear ()
603 Вызывает m.resize (n, n)
604 Вызывает m.resize (n, n, false)
606 Вызывает ignore_unused_variable_warning (p)
607 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708339"></a>

## boost::numeric::ublas::SparseMatrixConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 616 · function

```
void boost::numeric::ublas::SparseMatrixConcept::constraints()
```

AST · строки 616–618

```
617 Вызывает function_requires< MatrixConcept<matrix_type> >()
```

<a id="sym-1708340"></a>

## boost::numeric::ublas::Mutable_SparseMatrixConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 627 · function

```
void boost::numeric::ublas::Mutable_SparseMatrixConcept::constraints()
```

AST · строки 627–634

```
628 Вызывает function_requires< SparseMatrixConcept<matrix_type> >()
629 Вызывает function_requires< Mutable_MatrixConcept<matrix_type> >()
630 Объявляет — size_type i (0), j (0);
631 Объявляет — matrix_type m;
633 Вызывает m.erase_element (i, j)
```

<a id="sym-1708341"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::ZeroElement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 646 · function

```
T boost::numeric::ublas::__anonfb8fc7a90111::ZeroElement(T)
```

AST · строки 646–648

```
647 Возвращает static_cast<T> (0)
```

<a id="sym-1708342"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::ZeroElement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 652 · function

```
vector<T> boost::numeric::ublas::__anonfb8fc7a90111::ZeroElement(vector<T>)
```

AST · строки 652–654

```
653 Возвращает zero_vector<T> ()
```

<a id="sym-1708343"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::ZeroElement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 658 · function

```
matrix<T> boost::numeric::ublas::__anonfb8fc7a90111::ZeroElement(matrix<T>)
```

AST · строки 658–660

```
659 Возвращает zero_matrix<T> ()
```

<a id="sym-1708344"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::OneElement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 664 · function

```
T boost::numeric::ublas::__anonfb8fc7a90111::OneElement(T)
```

AST · строки 664–666

```
665 Возвращает static_cast<T> (1)
```

<a id="sym-1708345"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::OneElement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 670 · function

```
matrix<T> boost::numeric::ublas::__anonfb8fc7a90111::OneElement(matrix<T>)
```

AST · строки 670–672

```
671 Возвращает identity_matrix<T> ()
```

<a id="sym-1708346"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 677 · function

```
bool boost::numeric::ublas::__anonfb8fc7a90111::operator ==(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 677–682

```
678 Операция — typedef typename promote_traits<typename E1::value_type, typename E2::value_type>::promote_type value_type;
680 Операция — typedef typename type_traits<value_type>::real_type real_type;
681 Возвращает norm_inf (e1 - e2) == real_type/*zero*/()
```

<a id="sym-1708347"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 685 · function

```
bool boost::numeric::ublas::__anonfb8fc7a90111::operator ==(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 685–690

```
686 Операция — typedef typename promote_traits<typename E1::value_type, typename E2::value_type>::promote_type value_type;
688 Операция — typedef typename type_traits<value_type>::real_type real_type;
689 Возвращает norm_inf (e1 - e2) == real_type/*zero*/()
```

<a id="sym-1708348"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::AdditiveAbelianGroupConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 696 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::AdditiveAbelianGroupConcept::constraints()
```

AST · строки 696–706

```
697 Объявляет — bool r;
698 Объявляет — value_type a = value_type (), b = value_type (), c = value_type ();
699 Записывает в r значение (a + b) + c == a + (b + c)
700 Записывает в r значение ZeroElement (value_type ()) + a == a
701 Записывает в r значение a + ZeroElement (value_type ()) == a
702 Записывает в r значение a + (- a) == ZeroElement (value_type ())
703 Записывает в r значение (- a) + a == ZeroElement (value_type ())
704 Записывает в r значение a + b == b + a
705 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708349"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::MultiplicativeAbelianGroupConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 713 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::MultiplicativeAbelianGroupConcept::constraints()
```

AST · строки 713–723

```
714 Объявляет — bool r;
715 Объявляет — value_type a = value_type (), b = value_type (), c = value_type ();
716 Записывает в r значение (a * b) * c == a * (b * c)
717 Записывает в r значение OneElement (value_type ()) * a == a
718 Записывает в r значение a * OneElement (value_type ()) == a
719 Записывает в r значение a * (OneElement (value_type ()) / a) == a
720 Записывает в r значение (OneElement (value_type ()) / a) * a == a
721 Записывает в r значение a * b == b * a
722 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708350"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::RingWithIdentityConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 730 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::RingWithIdentityConcept::constraints()
```

AST · строки 730–739

```
731 Вызывает function_requires< AdditiveAbelianGroupConcept<value_type> >()
732 Объявляет — bool r;
733 Объявляет — value_type a = value_type (), b = value_type (), c = value_type ();
734 Записывает в r значение (a * b) * c == a * (b * c)
735 Записывает в r значение (a + b) * c == a * c + b * c
736 Записывает в r значение OneElement (value_type ()) * a == a
737 Записывает в r значение a * OneElement (value_type ()) == a
738 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708351"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::Prod_RingWithIdentityConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 746 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::Prod_RingWithIdentityConcept::constraints()
```

AST · строки 746–755

```
747 Вызывает function_requires< AdditiveAbelianGroupConcept<value_type> >()
748 Объявляет — bool r;
749 Объявляет — value_type a = value_type (), b = value_type (), c = value_type ();
750 Записывает в r значение prod (T (prod (a, b)), c) == prod (a, T (prod (b, c)))
751 Записывает в r значение prod (a + b, c) == prod (a, c) + prod (b, c)
752 Записывает в r значение prod (OneElement (value_type ()), a) == a
753 Записывает в r значение prod (a, OneElement (value_type ())) == a
754 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708352"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::CommutativeRingWithIdentityConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 762 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::CommutativeRingWithIdentityConcept::constraints()
```

AST · строки 762–768

```
763 Вызывает function_requires< RingWithIdentityConcept<value_type> >()
764 Объявляет — bool r;
765 Объявляет — value_type a = value_type (), b = value_type ();
766 Записывает в r значение a * b == b * a
767 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708353"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::FieldConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 775 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::FieldConcept::constraints()
```

AST · строки 775–782

```
776 Вызывает function_requires< CommutativeRingWithIdentityConcept<value_type> >()
777 Объявляет — bool r;
778 Объявляет — value_type a = value_type ();
779 Записывает в r значение a == ZeroElement (value_type ()) || a * (OneElement (value_type ()) / a) == a
780 Записывает в r значение a == ZeroElement (value_type ()) || (OneElement (value_type ()) / a) * a == a
781 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708354"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::VectorSpaceConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 790 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::VectorSpaceConcept::constraints()
```

AST · строки 790–801

```
791 Вызывает function_requires< FieldConcept<value_type> >()
792 Вызывает function_requires< AdditiveAbelianGroupConcept<vector_type> >()
793 Объявляет — bool r;
794 Объявляет — value_type alpha = value_type (), beta = value_type ();
795 Объявляет — vector_type a = vector_type (), b = vector_type ();
796 Записывает в r значение alpha * (a + b) == alpha * a + alpha * b
797 Записывает в r значение (alpha + beta) * a == alpha * a + beta * a
798 Записывает в r значение (alpha * beta) * a == alpha * (beta * a)
799 Записывает в r значение OneElement (value_type ()) * a == a
800 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708355"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::LinearOperatorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 810 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::LinearOperatorConcept::constraints()
```

AST · строки 810–818

```
811 Вызывает function_requires< VectorSpaceConcept<value_type, vector_type> >()
812 Объявляет — bool r;
813 Объявляет — value_type alpha = value_type (), beta = value_type ();
814 Объявляет — vector_type a = vector_type (), b = vector_type ();
815 Объявляет — matrix_type A = matrix_type ();
816 Записывает в r значение prod (A, alpha * a + beta * b) == alpha * prod (A, a) + beta * prod (A, b)
817 Вызывает ignore_unused_variable_warning (r)
```

<a id="sym-1708356"></a>

## boost::numeric::ublas::__anonfb8fc7a90111::concept_checks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/concepts.hpp, строка 821 · function

```
void boost::numeric::ublas::__anonfb8fc7a90111::concept_checks()
```

AST с фрагментами · строки 821–1459

```
824 Ветка препроцессора — #ifdef INTERAL
825   Операция — #define INTERNAL_STORAGE
826   Операция — #define INTERNAL_VECTOR
827   Операция — #define INTERNAL_MATRIX
828   Операция — #define INTERNAL_SPECIAL
829   Операция — #define INTERNAL_SPARSE
830   Операция — #define INTERNAL_EXPRESSION
837 Операция — typedef float T;
840 Ветка препроцессора — #if defined (INTERNAL_STORAGE) || defined (INTERNAL_STORAGE_DENSE)
842   Операция — typedef std::vector<T> container_model;
843   Вызывает function_requires< Mutable_StorageArrayConcept<container_model> >()
844   Вызывает function_requires< RandomAccessIteratorConcept<container_model::const_iterator> >()
845   Вызывает function_requires< Mutable_RandomAccessIteratorConcept<container_model::iterator> >()
849   Операция — typedef bounded_array<T, 1> container_model;
850   Вызывает function_requires< Mutable_StorageArrayConcept<container_model> >()
851   Вызывает function_requires< RandomAccessIteratorConcept<container_model::const_iterator> >()
852   Вызывает function_requires< Mutable_RandomAccessIteratorConcept<container_model::iterator> >()
856   Операция — typedef unbounded_array<T> container_model;
857   Вызывает function_requires< Mutable_StorageArrayConcept<container_model> >()
858   Вызывает function_requires< RandomAccessIteratorConcept<container_model::const_iterator> >()
859   Вызывает function_requires< Mutable_RandomAccessIteratorConcept<container_model::iterator> >()
872   Операция — typedef range container_model;
873   Вызывает function_requires< IndexSetConcept<range> >()
874   Вызывает function_requires< RandomAccessIteratorConcept<range::const_iterator> >()
878   Операция — typedef slice container_model;
879   Вызывает function_requires< IndexSetConcept<range> >()
880   Вызывает function_requires< RandomAccessIteratorConcept<range::const_iterator> >()
884   Операция — typedef indirect_array<> container_model;
885   Вызывает function_requires< IndexSetConcept<range> >()
886   Вызывает function_requires< RandomAccessIteratorConcept<range::const_iterator> >()
891 Ветка препроцессора — #if defined (INTERNAL_STORAGE) || defined (INTERNAL_STORAGE_SPARSE)
893   Операция — typedef map_array<std::size_t, T> container_model;
894   Вызывает function_requires< Mutable_StorageSparseConcept<container_model> >()
895   Вызывает function_requires< RandomAccessIteratorConcept<container_model::const_iterator> >()
896   Вызывает function_requires< RandomAccessIteratorConcept<container_model::iterator> >()
900   Операция — typedef std::map<std::size_t, T> container_model;
901   Вызывает function_requires< Mutable_StorageSparseConcept<container_model > >()
902   Вызывает function_requires< BidirectionalIteratorConcept<container_model::const_iterator> >()
903   Вызывает function_requires< BidirectionalIteratorConcept<container_model::iterator> >()
907 Ветка препроцессора — #ifdef VIEW_CONCEPTS
910   Операция — typedef vector_view<T> container_model;
911   Вызывает function_requires< RandomAccessContainerConcept<container_model> >()
912   Вызывает function_requires< VectorConcept<container_model> >()
913   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
914   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
919 Ветка препроцессора — #if defined (INTERNAL_VECTOR) || defined (INTERNAL_VECTOR_DENSE)
921   Операция — typedef vector<T> container_model;
922   Вызывает function_requires< RandomAccessContainerConcept<container_model> >()
923   Вызывает function_requires< Mutable_VectorConcept<container_model> >()
924   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
925   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
926   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
927   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
931   Операция — typedef zero_vector<T> container_model;
932   Вызывает function_requires< VectorConcept<container_model> >()
933   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_iterator> >()
934   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_reverse_iterator> >()
938   Операция — typedef unit_vector<T> container_model;
939   Вызывает function_requires< VectorConcept<container_model> >()
940   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_iterator> >()
941   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_reverse_iterator> >()
945   Операция — typedef scalar_vector<T> container_model;
946   Вызывает function_requires< VectorConcept<container_model> >()
947   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
948   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
952   Операция — typedef c_vector<T, 1> container_model;
953   Вызывает function_requires< Mutable_VectorConcept<container_model> >()
954   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
955   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
956   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
957   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
962 Ветка препроцессора — #if defined (INTERNAL_VECTOR) || defined (INTERNAL_VECTOR_PROXY)
964   Операция — typedef vector_range<vector<T> > container_model;
965   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
966   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
967   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
968   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
969   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
973   Операция — typedef vector_slice<vector<T> > container_model;
974   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
975   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
976   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
977   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
978   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
982   Операция — typedef vector_indirect<vector<T> > container_model;
983   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
984   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
985   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
986   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
987   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
992 Ветка препроцессора — #if defined (INTERNAL_SPARSE) || defined (INTERNAL_VECTOR_SPARSE)
994   Операция — typedef mapped_vector<T> container_model;
995   Вызывает function_requires< Mutable_SparseVectorConcept<container_model> >()
996   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_iterator> >()
997   Вызывает function_requires< Mutable_IndexedBidirectional1DIteratorConcept<container_model::iterator> >()
998   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_reverse_iterator> >()
999   Вызывает function_requires< Mutable_IndexedBidirectional1DIteratorConcept<container_model::reverse_iterator> >()
1003   Операция — typedef compressed_vector<T> container_model;
1004   Вызывает function_requires< Mutable_SparseVectorConcept<container_model> >()
1005   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_iterator> >()
1006   Вызывает function_requires< Mutable_IndexedBidirectional1DIteratorConcept<container_model::iterator> >()
1007   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_reverse_iterator> >()
1008   Вызывает function_requires< Mutable_IndexedBidirectional1DIteratorConcept<container_model::reverse_iterator> >()
1012   Операция — typedef coordinate_vector<T> container_model;
1013   Вызывает function_requires< Mutable_SparseVectorConcept<container_model> >()
1014   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_iterator> >()
1015   Вызывает function_requires< Mutable_IndexedBidirectional1DIteratorConcept<container_model::iterator> >()
1016   Вызывает function_requires< IndexedBidirectional1DIteratorConcept<container_model::const_reverse_iterator> >()
1017   Вызывает function_requires< Mutable_IndexedBidirectional1DIteratorConcept<container_model::reverse_iterator> >()
1022 Ветка препроцессора — #if defined (INTERNAL_MATRIX) || defined (INTERNAL_MATRIX_DENSE)
1024   Операция — typedef matrix<T> container_model;
1025   Вызывает function_requires< Mutable_MatrixConcept<matrix<T> > >()
1026   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1027   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1028   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1029   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1033   Операция — typedef vector_of_vector<T> container_model;
1034   Вызывает function_requires< Mutable_MatrixConcept<matrix<T> > >()
1035   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1036   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1037   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1038   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1042   Операция — typedef zero_matrix<T> container_model;
1043   Вызывает function_requires< Mutable_MatrixConcept<matrix<T> > >()
1044   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1045   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1049   Операция — typedef identity_matrix<T> container_model;
1050   Вызывает function_requires< Mutable_MatrixConcept<matrix<T> > >()
1051   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1052   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1056   Операция — typedef scalar_matrix<T> container_model;
1057   Вызывает function_requires< Mutable_MatrixConcept<matrix<T> > >()
1058   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1059   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1063   Операция — typedef c_matrix<T, 1, 1> container_model;
1064   Вызывает function_requires< Mutable_MatrixConcept<matrix<T> > >()
1065   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1066   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1067   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1068   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1073 Ветка препроцессора — #if defined (INTERNAL_MATRIX) || defined (INTERNAL_MATRIX_PROXY)
1075   Операция — typedef matrix_row<matrix<T> > container_model;
1076   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
1077   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
1078   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
1079   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
1080   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
1084   Операция — typedef matrix_column<matrix<T> > container_model;
1085   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
1086   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
1087   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
1088   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
1089   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
1093   Операция — typedef matrix_vector_range<matrix<T> > container_model;
1094   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
1095   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
1096   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
1097   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
1098   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
1102   Операция — typedef matrix_vector_slice<matrix<T> > container_model;
1103   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
1104   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
1105   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
1106   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
1107   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
1111   Операция — typedef matrix_vector_indirect<matrix<T> > container_model;
1112   Вызывает function_requires< Mutable_VectorExpressionConcept<container_model> >()
1113   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_iterator> >()
1114   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::iterator> >()
1115   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<container_model::const_reverse_iterator> >()
1116   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<container_model::reverse_iterator> >()
1120   Операция — typedef matrix_range<matrix<T> > container_model;
1121   Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1122   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1123   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1124   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1125   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1129   Операция — typedef matrix_slice<matrix<T> > container_model;
1130   Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1131   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1132   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1133   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1134   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1138   Операция — typedef matrix_indirect<matrix<T> > container_model;
1139   Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1140   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1141   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1142   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1143   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1148 Ветка препроцессора — #if defined (INTERNAL_SPECIAL) || defined (INTERNAL_BANDED)
1150   Операция — typedef banded_matrix<T> container_model;
1151   Вызывает function_requires< Mutable_MatrixConcept<container_model> >()
1152   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1153   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1154   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1155   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1159   Операция — typedef banded_adaptor<matrix<T> > container_model;
1160   Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1161   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1162   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1163   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1164   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1169 Ветка препроцессора — #if defined (INTERNAL_SPECIAL) || defined (INTERNAL_TRIANGULAR)
1171   Операция — typedef triangular_matrix<T> container_model;
1172   Вызывает function_requires< Mutable_MatrixConcept<container_model> >()
1173   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1174   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1175   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1176   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1180   Операция — typedef triangular_adaptor<matrix<T> > container_model;
1181   Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1182   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1183   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1184   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1185   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1190 Ветка препроцессора — #if defined (INTERNA_SPECIAL) || defined (INTERNAL_SYMMETRIC)
1192   Операция — typedef symmetric_matrix<T> container_model;
1193   Вызывает function_requires< Mutable_MatrixConcept<container_model> >()
1194   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1195   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1196   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1197   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1201   Операция — typedef banded_adaptor<matrix<T> > container_model;
1202   Ветка препроцессора — #ifndef SKIP_BAD
1204     Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1206   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1207   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1208   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1209   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1214 Ветка препроцессора — #if defined (INTERNAL_SPECIAL) || defined (INTERNAL_HERMITIAN)
1216   Операция — typedef hermitian_matrix<T> container_model;
1217   Вызывает function_requires< Mutable_MatrixConcept<container_model> >()
1218   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1219   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1220   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1221   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1225   Операция — typedef hermitian_adaptor<matrix<T> > container_model;
1226   Ветка препроцессора — #ifndef SKIP_BAD
1228     Вызывает function_requires< Mutable_MatrixExpressionConcept<container_model> >()
1230   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1231   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1232   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1233   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1238 Ветка препроцессора — #if defined (INTERNAL_SPARSE) || defined (INTERNAL_MATRIX_SPARSE)
1240   Операция — typedef mapped_matrix<T> container_model;
1241   Вызывает function_requires< Mutable_SparseMatrixConcept<container_model> >()
1242   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1243   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1244   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1245   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1248   Операция — typedef mapped_vector_of_mapped_vector<T> container_model;
1249   Вызывает function_requires< Mutable_SparseMatrixConcept<container_model> >()
1250   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1251   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1252   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1253   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1256   Операция — typedef compressed_matrix<T> container_model;
1257   Вызывает function_requires< Mutable_SparseMatrixConcept<container_model> >()
1258   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1259   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1260   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1261   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1264   Операция — typedef coordinate_matrix<T> container_model;
1265   Вызывает function_requires< Mutable_SparseMatrixConcept<container_model> >()
1266   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1267   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1268   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1269   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1272   Операция — typedef generalized_vector_of_vector<T, row_major, vector< coordinate_vector<T> > > container_model;
1273   Вызывает function_requires< Mutable_SparseMatrixConcept<container_model> >()
1274   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_iterator1, container_model::const_iterator2> >()
1275   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::iterator1, container_model::iterator2> >()
1276   Вызывает function_requires< IndexedBidirectional2DIteratorConcept<container_model::const_reverse_iterator1, container_model::const_reverse_iterator2> >()
1277   Вызывает function_requires< Mutable_IndexedBidirectional2DIteratorConcept<container_model::reverse_iterator1, container_model::reverse_iterator2> >()
1283 Ветка препроцессора — #if defined (INTERNAL_EXPRESSION) || defined (INTERNAL_VECTOR_EXPRESSION)
1284   Вызывает function_requires< ScalarExpressionConcept<scalar_value<T> > >()
1285   Вызывает function_requires< ScalarExpressionConcept<scalar_reference<T> > >()
1289   Операция — typedef vector_reference<vector<T> > expression_model;
1290   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1291   Вызывает function_requires< Mutable_VectorExpressionConcept<expression_model> >()
1292   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1293   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<expression_model::iterator> >()
1294   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1295   Вызывает function_requires< Mutable_IndexedRandomAccess1DIteratorConcept<expression_model::reverse_iterator> >()
1299   Операция — typedef vector_unary<vector<T>, scalar_identity<T> > expression_model;
1300   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1301   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1302   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1306   Операция — typedef vector_binary<vector<T>, vector<T>, scalar_plus<T, T> > expression_model;
1307   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1308   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1309   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1313   Операция — typedef vector_binary_scalar1<T, vector<T>, scalar_multiplies<T, T> > expression_model;
1314   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1315   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1316   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1320   Операция — typedef vector_binary_scalar2<vector<T>, scalar_value<T>, scalar_multiplies<T, T> > expression_model;
1321   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1322   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1323   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1327   Операция — typedef vector_binary_scalar1<scalar_value<T>, vector<T>, scalar_multiplies<T, T> > expression_model;
1328   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1329   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1330   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1334   Операция — typedef vector_binary_scalar2<vector<T>, scalar_value<T>, scalar_multiplies<T, T> > expression_model;
1335   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1336   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1337   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1340   Вызывает function_requires< ScalarExpressionConcept<vector_scalar_unary<vector<T>, vector_sum<vector<T> > > > >()
1341   Вызывает function_requires< ScalarExpressionConcept<vector_scalar_unary<vector<T>, vector_norm_1<vector<T> > > > >()
1342   Вызывает function_requires< ScalarExpressionConcept<vector_scalar_unary<vector<T>, vector_norm_2<vector<T> > > > >()
1343   Вызывает function_requires< ScalarExpressionConcept<vector_scalar_unary<vector<T>, vector_norm_inf<vector<T> > > > >()
1345   Операция — function_requires< ScalarExpressionConcept<vector_scalar_binary<vector<T>, vector<T>, vector_inner_prod<vector<T>, vector<T>, T> > > >()
1349 Ветка препроцессора — #if defined (INTERNAL_EXPRESSION) || defined (INTERNAL_MATRIX_EXPRESSION)
1351   Операция — typedef matrix_reference<matrix<T> > expression_model;
1352   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1353   Вызывает function_requires< Mutable_MatrixExpressionConcept<expression_model> >()
1354   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1355   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<expression_model::iterator1, expression_model::iterator2> >()
1356   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1357   Вызывает function_requires< Mutable_IndexedRandomAccess2DIteratorConcept<expression_model::reverse_iterator1, expression_model::reverse_iterator2> >()
1361   Операция — typedef vector_matrix_binary<vector<T>, vector<T>, scalar_multiplies<T, T> > expression_model;
1362   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1363   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1364   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1368   Операция — typedef matrix_unary1<matrix<T>, scalar_identity<T> > expression_model;
1369   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1370   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1371   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1375   Операция — typedef matrix_unary2<matrix<T>, scalar_identity<T> > expression_model;
1376   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1377   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1378   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1382   Операция — typedef matrix_binary<matrix<T>, matrix<T>, scalar_plus<T, T> > expression_model;
1383   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1384   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1385   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1389   Операция — typedef matrix_binary_scalar1<T, matrix<T>, scalar_multiplies<T, T> > expression_model;
1390   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1391   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1392   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1396   Операция — typedef matrix_binary_scalar2<matrix<T>, T, scalar_multiplies<T, T> > expression_model;
1397   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1398   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1399   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1403   Операция — typedef matrix_binary_scalar1<scalar_value<T>, matrix<T>, scalar_multiplies<T, T> > expression_model;
1404   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1405   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1406   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1410   Операция — typedef matrix_binary_scalar2<matrix<T>, scalar_value<T>, scalar_multiplies<T, T> > expression_model;
1411   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1412   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1413   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1417   Операция — typedef matrix_vector_binary1<matrix<T>, vector<T>, matrix_vector_prod1<matrix<T>, vector<T>, T> > expression_model;
1418   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1419   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1420   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1424   Операция — typedef matrix_vector_binary2<vector<T>, matrix<T>, matrix_vector_prod2<matrix<T>, vector<T>, T > > expression_model;
1425   Вызывает function_requires< VectorExpressionConcept<expression_model> >()
1426   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_iterator> >()
1427   Вызывает function_requires< IndexedRandomAccess1DIteratorConcept<expression_model::const_reverse_iterator> >()
1431   Операция — typedef matrix_matrix_binary<matrix<T>, matrix<T>, matrix_matrix_prod<matrix<T>, matrix<T>, T > > expression_model;
1432   Вызывает function_requires< MatrixExpressionConcept<expression_model> >()
1433   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_iterator1, expression_model::const_iterator2> >()
1434   Вызывает function_requires< IndexedRandomAccess2DIteratorConcept<expression_model::const_reverse_iterator1, expression_model::const_reverse_iterator2> >()
1437   Вызывает function_requires< ScalarExpressionConcept<matrix_scalar_unary<matrix<T>, matrix_norm_1<vector<T> > > > >()
1438   Вызывает function_requires< ScalarExpressionConcept<matrix_scalar_unary<matrix<T>, matrix_norm_frobenius<vector<T> > > > >()
1439   Вызывает function_requires< ScalarExpressionConcept<matrix_scalar_unary<matrix<T>, matrix_norm_inf<vector<T> > > > >()
1442 Ветка препроцессора — #ifdef EXTERNAL
1443   Вызывает function_requires< AdditiveAbelianGroupConcept<T> >()
1444   Вызывает function_requires< CommutativeRingWithIdentityConcept<T> >()
1445   Вызывает function_requires< FieldConcept<T> >()
1446   Вызывает function_requires< VectorSpaceConcept<T, vector<T> > >()
1447   Вызывает function_requires< Prod_RingWithIdentityConcept<matrix<T> > >()
1448   Вызывает function_requires< VectorSpaceConcept<T, matrix<T> > >()
1449   Вызывает function_requires< LinearOperatorConcept<T, vector<T>, matrix<T> > >()
1451   Вызывает function_requires< AdditiveAbelianGroupConcept<std::complex<T> > >()
1452   Вызывает function_requires< CommutativeRingWithIdentityConcept<std::complex<T> > >()
1453   Вызывает function_requires< FieldConcept<std::complex<T> > >()
1454   Вызывает function_requires< VectorSpaceConcept<std::complex<T>, vector<std::complex<T> > > >()
1455   Вызывает function_requires< Prod_RingWithIdentityConcept<matrix<std::complex<T> > > >()
1456   Вызывает function_requires< VectorSpaceConcept<std::complex<T>, matrix<std::complex<T> > > >()
1457   Вызывает function_requires< LinearOperatorConcept<std::complex<T>, vector<std::complex<T> >, matrix<std::complex<T> > > >()
```

<a id="sym-1708357"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/config.hpp, строка 104 · function

```
void std::swap(boost::numeric::ublas::index_pair<V> i1,boost::numeric::ublas::index_pair<V> i2)
```

AST · строки 104–106

```
105 Вызывает i1.swap (i2)
```

<a id="sym-1708358"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/config.hpp, строка 109 · function

```
void std::swap(boost::numeric::ublas::index_triple<M> i1,boost::numeric::ublas::index_triple<M> i2)
```

AST · строки 109–111

```
110 Вызывает i1.swap (i2)
```

<a id="sym-1708359"></a>

## std::iter_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/config.hpp, строка 115 · function

```
void std::iter_swap(boost::numeric::ublas::indexed_iterator<C,IC> it1,boost::numeric::ublas::indexed_iterator<C,IC> it2)
```

AST · строки 115–118

```
117 Вызывает swap (*it1, *it2)
```

<a id="sym-1708360"></a>

## boost::numeric::ublas::detail::ignore_unused_variable_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 25 · function

```
void boost::numeric::ublas::detail::ignore_unused_variable_warning(const T &)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1708361"></a>

## boost::numeric::ublas::nonassignable_::nonassignable::nonassignable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 34 · function

```
boost::numeric::ublas::nonassignable_::nonassignable::nonassignable()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1708362"></a>

## boost::numeric::ublas::nonassignable_::nonassignable::~nonassignable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 35 · function

```
boost::numeric::ublas::nonassignable_::nonassignable::~nonassignable()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1708363"></a>

## boost::numeric::ublas::nonassignable_::nonassignable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 37 · prototype

```
const nonassignable & boost::numeric::ublas::nonassignable_::nonassignable::operator =(const nonassignable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708364"></a>

## boost::numeric::ublas::noalias_proxy::noalias_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 52 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::noalias_proxy::noalias_proxy(C & lval)
```

AST · строки 52–53

```
52 Инициализирует — : nonassignable (), lval_ (lval)
53 Пустое тело функции.
```

<a id="sym-1708365"></a>

## boost::numeric::ublas::noalias_proxy::noalias_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 55 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::noalias_proxy::noalias_proxy(const noalias_proxy & p)
```

AST · строки 55–56

```
55 Инициализирует — : nonassignable (), lval_ (p.lval_)
56 Пустое тело функции.
```

<a id="sym-1708366"></a>

## boost::numeric::ublas::noalias_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 60 · function

```
BOOST_UBLAS_INLINE closure_type & boost::numeric::ublas::noalias_proxy::operator =(const E & e)
```

Границы Ctags · строки 60–63

```
61 Вызывает lval_.assign (e)
62 Возвращает lval_
```

<a id="sym-1708367"></a>

## boost::numeric::ublas::noalias_proxy::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 67 · function

```
BOOST_UBLAS_INLINE closure_type & boost::numeric::ublas::noalias_proxy::operator +=(const E & e)
```

Границы Ctags · строки 67–70

```
68 Вызывает lval_.plus_assign (e)
69 Возвращает lval_
```

<a id="sym-1708368"></a>

## boost::numeric::ublas::noalias_proxy::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 74 · function

```
BOOST_UBLAS_INLINE closure_type & boost::numeric::ublas::noalias_proxy::operator -=(const E & e)
```

Границы Ctags · строки 74–77

```
75 Вызывает lval_.minus_assign (e)
76 Возвращает lval_
```

<a id="sym-1708369"></a>

## boost::numeric::ublas::noalias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 87 · function

```
BOOST_UBLAS_INLINE noalias_proxy<C> boost::numeric::ublas::noalias(C & lvalue)
```

AST · строки 87–89

```
88 Возвращает noalias_proxy<C> (lvalue)
```

<a id="sym-1708370"></a>

## boost::numeric::ublas::noalias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE noalias_proxy<const C> boost::numeric::ublas::noalias(const C & lvalue)
```

AST · строки 92–94

```
93 Возвращает noalias_proxy<const C> (lvalue)
```

<a id="sym-1708371"></a>

## boost::numeric::ublas::safe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 100 · function

```
BOOST_UBLAS_INLINE C & boost::numeric::ublas::safe(C & lvalue)
```

Границы Ctags · строки 100–102

```
101 Возвращает lvalue
```

<a id="sym-1708372"></a>

## boost::numeric::ublas::safe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 105 · function

```
BOOST_UBLAS_INLINE const C & boost::numeric::ublas::safe(const C & lvalue)
```

Границы Ctags · строки 105–107

```
106 Возвращает lvalue
```

<a id="sym-1708373"></a>

## boost::numeric::ublas::dimension::dimension_properties::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 121 · function

```
BOOST_UBLAS_INLINE typename E::size_type boost::numeric::ublas::dimension::dimension_properties::size(const vector_expression<E> & e)
```

AST · строки 121–123

```
122 Возвращает e ().size ()
```

<a id="sym-1708374"></a>

## boost::numeric::ublas::dimension::dimension_properties::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 126 · function

```
BOOST_UBLAS_INLINE typename E::size_type boost::numeric::ublas::dimension::dimension_properties::size(const matrix_expression<E> & e)
```

AST · строки 126–128

```
127 Возвращает e ().size1 ()
```

<a id="sym-1708375"></a>

## boost::numeric::ublas::dimension::dimension_properties::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 132 · function

```
BOOST_UBLAS_INLINE typename V::size_type boost::numeric::ublas::dimension::dimension_properties::index(const typename V::iterator & i)
```

AST · строки 132–134

```
133 Возвращает i.index ()
```

<a id="sym-1708376"></a>

## boost::numeric::ublas::dimension::dimension_properties::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 137 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::dimension::dimension_properties::index(const typename M::iterator1 & i)
```

AST · строки 137–139

```
138 Возвращает i.index1 ()
```

<a id="sym-1708377"></a>

## boost::numeric::ublas::dimension::dimension_properties::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 142 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::dimension::dimension_properties::index(const typename M::iterator2 & i)
```

AST · строки 142–144

```
143 Возвращает i.index1 ()
```

<a id="sym-1708378"></a>

## boost::numeric::ublas::dimension::dimension_properties::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 150 · function

```
BOOST_UBLAS_INLINE typename E::size_type boost::numeric::ublas::dimension::dimension_properties::size(const vector_expression<E> &)
```

AST · строки 150–152

```
151 Возвращает 1
```

<a id="sym-1708379"></a>

## boost::numeric::ublas::dimension::dimension_properties::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 155 · function

```
BOOST_UBLAS_INLINE typename E::size_type boost::numeric::ublas::dimension::dimension_properties::size(const matrix_expression<E> & e)
```

AST · строки 155–157

```
156 Возвращает e ().size2 ()
```

<a id="sym-1708380"></a>

## boost::numeric::ublas::dimension::dimension_properties::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 160 · function

```
BOOST_UBLAS_INLINE typename V::size_type boost::numeric::ublas::dimension::dimension_properties::index(const typename V::iterator &)
```

AST · строки 160–162

```
161 Возвращает 1
```

<a id="sym-1708381"></a>

## boost::numeric::ublas::dimension::dimension_properties::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 165 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::dimension::dimension_properties::index(const typename M::iterator1 & i)
```

AST · строки 165–167

```
166 Возвращает i.index2 ()
```

<a id="sym-1708382"></a>

## boost::numeric::ublas::dimension::dimension_properties::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 170 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::dimension::dimension_properties::index(const typename M::iterator2 & i)
```

AST · строки 170–172

```
171 Возвращает i.index2 ()
```

<a id="sym-1708383"></a>

## boost::numeric::ublas::dimension::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 177 · function

```
BOOST_UBLAS_INLINE typename E::size_type boost::numeric::ublas::dimension::size(const E & e)
```

AST · строки 177–179

```
178 Возвращает dimension_properties<dimension>::size (e)
```

<a id="sym-1708384"></a>

## boost::numeric::ublas::dimension::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 184 · function

```
BOOST_UBLAS_INLINE typename I::container_type::size_type boost::numeric::ublas::dimension::index(const I & i)
```

AST · строки 184–187

```
185 Операция — typedef typename I::container_type container_type;
186 Возвращает dimension_properties<dimension>::template index<container_type> (i)
```

<a id="sym-1708385"></a>

## boost::numeric::ublas::dimension::num_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 192 · function

```
V::size_type boost::numeric::ublas::dimension::num_elements(const V & v)
```

AST · строки 192–194

```
193 Возвращает v.size ()
```

<a id="sym-1708386"></a>

## boost::numeric::ublas::dimension::num_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 196 · function

```
M::size_type boost::numeric::ublas::dimension::num_rows(const M & m)
```

AST · строки 196–198

```
197 Возвращает m.size1 ()
```

<a id="sym-1708387"></a>

## boost::numeric::ublas::dimension::num_columns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 200 · function

```
M::size_type boost::numeric::ublas::dimension::num_columns(const M & m)
```

AST · строки 200–202

```
201 Возвращает m.size2 ()
```

<a id="sym-1708388"></a>

## boost::numeric::ublas::dimension::num_non_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/definitions.hpp, строка 204 · function

```
MV::size_type boost::numeric::ublas::dimension::num_non_zeros(const MV & mv)
```

AST · строки 204–206

```
205 Возвращает mv.non_zeros ()
```

<a id="sym-1708389"></a>

## boost::numeric::ublas::container_const_reference::container_const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 34 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::container_const_reference::container_const_reference()
```

AST · строки 34–35

```
34 Инициализирует — : c_ (0)
35 Пустое тело функции.
```

<a id="sym-1708390"></a>

## boost::numeric::ublas::container_const_reference::container_const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 37 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::container_const_reference::container_const_reference(const container_type & c)
```

AST · строки 37–38

```
37 Инициализирует — : c_ (&c)
38 Пустое тело функции.
```

<a id="sym-1708391"></a>

## boost::numeric::ublas::container_const_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 41 · function

```
BOOST_UBLAS_INLINE const container_type & boost::numeric::ublas::container_const_reference::operator () () const
```

Границы Ctags · строки 41–43

```
42 Возвращает *c_
```

<a id="sym-1708392"></a>

## boost::numeric::ublas::container_const_reference::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 46 · function

```
BOOST_UBLAS_INLINE container_const_reference & boost::numeric::ublas::container_const_reference::assign(const container_type * c)
```

Границы Ctags · строки 46–49

```
47 Записывает в c_ значение c
48 Возвращает *this
```

<a id="sym-1708393"></a>

## boost::numeric::ublas::container_const_reference::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 53 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::container_const_reference::same_closure(const container_const_reference & cr) const
```

Результат определяет оператор == для левого операнда c_ и правого операнда cr.c_.

AST · строки 53–55

```
54 Возвращает c_ == cr.c_
```

<a id="sym-1708394"></a>

## boost::numeric::ublas::container_reference::container_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 73 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::container_reference::container_reference()
```

AST · строки 73–74

```
73 Инициализирует — : c_ (0)
74 Пустое тело функции.
```

<a id="sym-1708395"></a>

## boost::numeric::ublas::container_reference::container_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 76 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::container_reference::container_reference(container_type & c)
```

AST · строки 76–77

```
76 Инициализирует — : c_ (&c)
77 Пустое тело функции.
```

<a id="sym-1708396"></a>

## boost::numeric::ublas::container_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 80 · function

```
BOOST_UBLAS_INLINE container_type & boost::numeric::ublas::container_reference::operator () () const
```

Границы Ctags · строки 80–82

```
81 Возвращает *c_
```

<a id="sym-1708397"></a>

## boost::numeric::ublas::container_reference::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 85 · function

```
BOOST_UBLAS_INLINE container_reference & boost::numeric::ublas::container_reference::assign(container_type * c)
```

Границы Ctags · строки 85–88

```
86 Записывает в c_ значение c
87 Возвращает *this
```

<a id="sym-1708398"></a>

## boost::numeric::ublas::container_reference::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::container_reference::same_closure(const container_reference & cr) const
```

Результат определяет оператор == для левого операнда c_ и правого операнда cr.c_.

AST · строки 92–94

```
93 Возвращает c_ == cr.c_
```

<a id="sym-1708399"></a>

## boost::numeric::ublas::forward_iterator_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 121 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::forward_iterator_base::operator ++(int)
```

AST · строки 121–126

```
122 Операция — derived_iterator_type &d (*static_cast<const derived_iterator_type *> (this))
123 Объявляет — derived_iterator_type tmp (d);
124 Операция — ++ d
125 Возвращает tmp
```

<a id="sym-1708400"></a>

## boost::numeric::ublas::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator ++(derived_iterator_type & d,int)
```

AST · строки 128–132

```
129 Объявляет — derived_iterator_type tmp (d);
130 Операция — ++ d
131 Возвращает tmp
```

<a id="sym-1708401"></a>

## boost::numeric::ublas::forward_iterator_base::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 136 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::forward_iterator_base::operator !=(const derived_iterator_type & it) const
```

AST · строки 136–139

```
137 Объявляет — const derived_iterator_type *d = static_cast<const derived_iterator_type *> (this);
138 Возвращает ! (*d == it)
```

<a id="sym-1708402"></a>

## boost::numeric::ublas::bidirectional_iterator_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 163 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::bidirectional_iterator_base::operator ++(int)
```

AST · строки 163–168

```
164 Операция — derived_iterator_type &d (*static_cast<const derived_iterator_type *> (this))
165 Объявляет — derived_iterator_type tmp (d);
166 Операция — ++ d
167 Возвращает tmp
```

<a id="sym-1708403"></a>

## boost::numeric::ublas::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 170 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator ++(derived_iterator_type & d,int)
```

AST · строки 170–174

```
171 Объявляет — derived_iterator_type tmp (d);
172 Операция — ++ d
173 Возвращает tmp
```

<a id="sym-1708404"></a>

## boost::numeric::ublas::bidirectional_iterator_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 176 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::bidirectional_iterator_base::operator --(int)
```

AST · строки 176–181

```
177 Операция — derived_iterator_type &d (*static_cast<const derived_iterator_type *> (this))
178 Объявляет — derived_iterator_type tmp (d);
179 Операция — -- d
180 Возвращает tmp
```

<a id="sym-1708405"></a>

## boost::numeric::ublas::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 183 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator --(derived_iterator_type & d,int)
```

AST · строки 183–187

```
184 Объявляет — derived_iterator_type tmp (d);
185 Операция — -- d
186 Возвращает tmp
```

<a id="sym-1708406"></a>

## boost::numeric::ublas::bidirectional_iterator_base::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 191 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::bidirectional_iterator_base::operator !=(const derived_iterator_type & it) const
```

AST · строки 191–194

```
192 Объявляет — const derived_iterator_type *d = static_cast<const derived_iterator_type *> (this);
193 Возвращает ! (*d == it)
```

<a id="sym-1708407"></a>

## boost::numeric::ublas::random_access_iterator_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 232 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::random_access_iterator_base::operator ++(int)
```

AST · строки 232–237

```
233 Операция — derived_iterator_type &d (*static_cast<derived_iterator_type *> (this))
234 Объявляет — derived_iterator_type tmp (d);
235 Операция — ++ d
236 Возвращает tmp
```

<a id="sym-1708408"></a>

## boost::numeric::ublas::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 239 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator ++(derived_iterator_type & d,int)
```

AST · строки 239–243

```
240 Объявляет — derived_iterator_type tmp (d);
241 Операция — ++ d
242 Возвращает tmp
```

<a id="sym-1708409"></a>

## boost::numeric::ublas::random_access_iterator_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 245 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::random_access_iterator_base::operator --(int)
```

AST · строки 245–250

```
246 Операция — derived_iterator_type &d (*static_cast<derived_iterator_type *> (this))
247 Объявляет — derived_iterator_type tmp (d);
248 Операция — -- d
249 Возвращает tmp
```

<a id="sym-1708410"></a>

## boost::numeric::ublas::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 252 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator --(derived_iterator_type & d,int)
```

AST · строки 252–256

```
253 Объявляет — derived_iterator_type tmp (d);
254 Операция — -- d
255 Возвращает tmp
```

<a id="sym-1708411"></a>

## boost::numeric::ublas::random_access_iterator_base::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 258 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::random_access_iterator_base::operator +(derived_difference_type n) const
```

AST · строки 258–261

```
259 Объявляет — derived_iterator_type tmp (*static_cast<const derived_iterator_type *> (this));
260 Возвращает tmp += n
```

<a id="sym-1708412"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 263 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator +(const derived_iterator_type & d,derived_difference_type n)
```

AST · строки 263–266

```
264 Объявляет — derived_iterator_type tmp (d);
265 Возвращает tmp += n
```

<a id="sym-1708413"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 268 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator +(derived_difference_type n,const derived_iterator_type & d)
```

AST · строки 268–271

```
269 Объявляет — derived_iterator_type tmp (d);
270 Возвращает tmp += n
```

<a id="sym-1708414"></a>

## boost::numeric::ublas::random_access_iterator_base::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 273 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::random_access_iterator_base::operator -(derived_difference_type n) const
```

AST · строки 273–276

```
274 Объявляет — derived_iterator_type tmp (*static_cast<const derived_iterator_type *> (this));
275 Возвращает tmp -= n
```

<a id="sym-1708415"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 278 · function

```
BOOST_UBLAS_INLINE derived_iterator_type boost::numeric::ublas::operator -(const derived_iterator_type & d,derived_difference_type n)
```

AST · строки 278–281

```
279 Объявляет — derived_iterator_type tmp (d);
280 Возвращает tmp -= n
```

<a id="sym-1708416"></a>

## boost::numeric::ublas::random_access_iterator_base::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 285 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::random_access_iterator_base::operator !=(const derived_iterator_type & it) const
```

AST · строки 285–288

```
286 Объявляет — const derived_iterator_type *d = static_cast<const derived_iterator_type *> (this);
287 Возвращает ! (*d == it)
```

<a id="sym-1708417"></a>

## boost::numeric::ublas::random_access_iterator_base::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 290 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::random_access_iterator_base::operator <=(const derived_iterator_type & it) const
```

AST · строки 290–293

```
291 Объявляет — const derived_iterator_type *d = static_cast<const derived_iterator_type *> (this);
292 Возвращает ! (it < *d)
```

<a id="sym-1708418"></a>

## boost::numeric::ublas::random_access_iterator_base::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 295 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::random_access_iterator_base::operator >=(const derived_iterator_type & it) const
```

AST · строки 295–298

```
296 Объявляет — const derived_iterator_type *d = static_cast<const derived_iterator_type *> (this);
297 Возвращает ! (*d < it)
```

<a id="sym-1708419"></a>

## boost::numeric::ublas::random_access_iterator_base::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 300 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::random_access_iterator_base::operator >(const derived_iterator_type & it) const
```

AST · строки 300–303

```
301 Объявляет — const derived_iterator_type *d = static_cast<const derived_iterator_type *> (this);
302 Возвращает it < *d
```

<a id="sym-1708420"></a>

## boost::numeric::ublas::reverse_iterator_base::reverse_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 333 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::reverse_iterator_base::reverse_iterator_base()
```

AST · строки 333–334

```
333 Инициализирует — : std::reverse_iterator<iterator_type> ()
334 Пустое тело функции.
```

<a id="sym-1708421"></a>

## boost::numeric::ublas::reverse_iterator_base::reverse_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 336 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::reverse_iterator_base::reverse_iterator_base(const iterator_type & it)
```

AST · строки 336–337

```
336 Инициализирует — : std::reverse_iterator<iterator_type> (it)
337 Пустое тело функции.
```

<a id="sym-1708422"></a>

## boost::numeric::ublas::reverse_iterator_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base & boost::numeric::ublas::reverse_iterator_base::operator ++()
```

Границы Ctags · строки 341–343

```
342 Возвращает *this = -- this->base ()
```

<a id="sym-1708423"></a>

## boost::numeric::ublas::reverse_iterator_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 345 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base boost::numeric::ublas::reverse_iterator_base::operator ++(int)
```

AST · строки 345–349

```
346 Объявляет — reverse_iterator_base tmp (*this);
347 Записывает в *this значение -- this->base ()
348 Возвращает tmp
```

<a id="sym-1708424"></a>

## boost::numeric::ublas::reverse_iterator_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 351 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base & boost::numeric::ublas::reverse_iterator_base::operator --()
```

Границы Ctags · строки 351–353

```
352 Возвращает *this = ++ this->base ()
```

<a id="sym-1708425"></a>

## boost::numeric::ublas::reverse_iterator_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 355 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base boost::numeric::ublas::reverse_iterator_base::operator --(int)
```

AST · строки 355–359

```
356 Объявляет — reverse_iterator_base tmp (*this);
357 Записывает в *this значение ++ this->base ()
358 Возвращает tmp
```

<a id="sym-1708426"></a>

## boost::numeric::ublas::reverse_iterator_base::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 361 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base & boost::numeric::ublas::reverse_iterator_base::operator +=(difference_type n)
```

Границы Ctags · строки 361–363

```
362 Возвращает *this = this->base () - n
```

<a id="sym-1708427"></a>

## boost::numeric::ublas::reverse_iterator_base::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 365 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base & boost::numeric::ublas::reverse_iterator_base::operator -=(difference_type n)
```

Границы Ctags · строки 365–367

```
366 Возвращает *this = this->base () + n
```

<a id="sym-1708428"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 370 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base boost::numeric::ublas::operator +(const reverse_iterator_base & it,difference_type n)
```

AST · строки 370–373

```
371 Объявляет — reverse_iterator_base tmp (it);
372 Возвращает tmp += n
```

<a id="sym-1708429"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 375 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base boost::numeric::ublas::operator +(difference_type n,const reverse_iterator_base & it)
```

AST · строки 375–378

```
376 Объявляет — reverse_iterator_base tmp (it);
377 Возвращает tmp += n
```

<a id="sym-1708430"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 380 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base boost::numeric::ublas::operator -(const reverse_iterator_base & it,difference_type n)
```

AST · строки 380–383

```
381 Объявляет — reverse_iterator_base tmp (it);
382 Возвращает tmp -= n
```

<a id="sym-1708431"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 385 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::operator -(const reverse_iterator_base & it1,const reverse_iterator_base & it2)
```

AST · строки 385–387

```
386 Возвращает it2.base () - it1.base ()
```

<a id="sym-1708432"></a>

## boost::numeric::ublas::reverse_iterator_base::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 390 · function

```
BOOST_UBLAS_INLINE const container_type & boost::numeric::ublas::reverse_iterator_base::operator () () const
```

Границы Ctags · строки 390–392

```
391 Возвращает this->base () ()
```

<a id="sym-1708433"></a>

## boost::numeric::ublas::reverse_iterator_base::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 395 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::reverse_iterator_base::index() const
```

AST · строки 395–398

```
396 Объявляет — iterator_type tmp (this->base ());
397 Возвращает (-- tmp).index ()
```

<a id="sym-1708434"></a>

## boost::numeric::ublas::reverse_iterator_base1::reverse_iterator_base1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 429 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::reverse_iterator_base1::reverse_iterator_base1()
```

AST · строки 429–430

```
429 Инициализирует — : std::reverse_iterator<iterator_type> ()
430 Пустое тело функции.
```

<a id="sym-1708435"></a>

## boost::numeric::ublas::reverse_iterator_base1::reverse_iterator_base1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 432 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::reverse_iterator_base1::reverse_iterator_base1(const iterator_type & it)
```

AST · строки 432–433

```
432 Инициализирует — : std::reverse_iterator<iterator_type> (it)
433 Пустое тело функции.
```

<a id="sym-1708436"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 437 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 & boost::numeric::ublas::reverse_iterator_base1::operator ++()
```

Границы Ctags · строки 437–439

```
438 Возвращает *this = -- this->base ()
```

<a id="sym-1708437"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 441 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 boost::numeric::ublas::reverse_iterator_base1::operator ++(int)
```

AST · строки 441–445

```
442 Объявляет — reverse_iterator_base1 tmp (*this);
443 Записывает в *this значение -- this->base ()
444 Возвращает tmp
```

<a id="sym-1708438"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 447 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 & boost::numeric::ublas::reverse_iterator_base1::operator --()
```

Границы Ctags · строки 447–449

```
448 Возвращает *this = ++ this->base ()
```

<a id="sym-1708439"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 451 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 boost::numeric::ublas::reverse_iterator_base1::operator --(int)
```

AST · строки 451–455

```
452 Объявляет — reverse_iterator_base1 tmp (*this);
453 Записывает в *this значение ++ this->base ()
454 Возвращает tmp
```

<a id="sym-1708440"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 457 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 & boost::numeric::ublas::reverse_iterator_base1::operator +=(difference_type n)
```

Границы Ctags · строки 457–459

```
458 Возвращает *this = this->base () - n
```

<a id="sym-1708441"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 461 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 & boost::numeric::ublas::reverse_iterator_base1::operator -=(difference_type n)
```

Границы Ctags · строки 461–463

```
462 Возвращает *this = this->base () + n
```

<a id="sym-1708442"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 boost::numeric::ublas::operator +(const reverse_iterator_base1 & it,difference_type n)
```

AST · строки 466–469

```
467 Объявляет — reverse_iterator_base1 tmp (it);
468 Возвращает tmp += n
```

<a id="sym-1708443"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 471 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 boost::numeric::ublas::operator +(difference_type n,const reverse_iterator_base1 & it)
```

AST · строки 471–474

```
472 Объявляет — reverse_iterator_base1 tmp (it);
473 Возвращает tmp += n
```

<a id="sym-1708444"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 476 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base1 boost::numeric::ublas::operator -(const reverse_iterator_base1 & it,difference_type n)
```

AST · строки 476–479

```
477 Объявляет — reverse_iterator_base1 tmp (it);
478 Возвращает tmp -= n
```

<a id="sym-1708445"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 481 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::operator -(const reverse_iterator_base1 & it1,const reverse_iterator_base1 & it2)
```

AST · строки 481–483

```
482 Возвращает it2.base () - it1.base ()
```

<a id="sym-1708446"></a>

## boost::numeric::ublas::reverse_iterator_base1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 486 · function

```
BOOST_UBLAS_INLINE const container_type & boost::numeric::ublas::reverse_iterator_base1::operator () () const
```

Границы Ctags · строки 486–488

```
487 Возвращает this->base () ()
```

<a id="sym-1708447"></a>

## boost::numeric::ublas::reverse_iterator_base1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 491 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::reverse_iterator_base1::index1() const
```

AST · строки 491–494

```
492 Объявляет — iterator_type tmp (this->base ());
493 Возвращает (-- tmp).index1 ()
```

<a id="sym-1708448"></a>

## boost::numeric::ublas::reverse_iterator_base1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 496 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::reverse_iterator_base1::index2() const
```

AST · строки 496–499

```
497 Объявляет — iterator_type tmp (this->base ());
498 Возвращает (-- tmp).index2 ()
```

<a id="sym-1708449"></a>

## boost::numeric::ublas::reverse_iterator_base1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 502 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::reverse_iterator_base1::begin() const
```

AST · строки 502–505

```
503 Объявляет — iterator_type tmp (this->base ());
504 Возвращает (-- tmp).begin ()
```

<a id="sym-1708450"></a>

## boost::numeric::ublas::reverse_iterator_base1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 507 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::reverse_iterator_base1::end() const
```

AST · строки 507–510

```
508 Объявляет — iterator_type tmp (this->base ());
509 Возвращает (-- tmp).end ()
```

<a id="sym-1708451"></a>

## boost::numeric::ublas::reverse_iterator_base1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 512 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::reverse_iterator_base1::rbegin() const
```

AST · строки 512–514

```
513 Возвращает dual_reverse_iterator_type (end ())
```

<a id="sym-1708452"></a>

## boost::numeric::ublas::reverse_iterator_base1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 516 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::reverse_iterator_base1::rend() const
```

AST · строки 516–518

```
517 Возвращает dual_reverse_iterator_type (begin ())
```

<a id="sym-1708453"></a>

## boost::numeric::ublas::reverse_iterator_base2::reverse_iterator_base2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 551 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::reverse_iterator_base2::reverse_iterator_base2()
```

AST · строки 551–552

```
551 Инициализирует — : std::reverse_iterator<iterator_type> ()
552 Пустое тело функции.
```

<a id="sym-1708454"></a>

## boost::numeric::ublas::reverse_iterator_base2::reverse_iterator_base2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 554 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::reverse_iterator_base2::reverse_iterator_base2(const iterator_type & it)
```

AST · строки 554–555

```
554 Инициализирует — : std::reverse_iterator<iterator_type> (it)
555 Пустое тело функции.
```

<a id="sym-1708455"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 559 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 & boost::numeric::ublas::reverse_iterator_base2::operator ++()
```

Границы Ctags · строки 559–561

```
560 Возвращает *this = -- this->base ()
```

<a id="sym-1708456"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 563 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 boost::numeric::ublas::reverse_iterator_base2::operator ++(int)
```

AST · строки 563–567

```
564 Объявляет — reverse_iterator_base2 tmp (*this);
565 Записывает в *this значение -- this->base ()
566 Возвращает tmp
```

<a id="sym-1708457"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 569 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 & boost::numeric::ublas::reverse_iterator_base2::operator --()
```

Границы Ctags · строки 569–571

```
570 Возвращает *this = ++ this->base ()
```

<a id="sym-1708458"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 573 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 boost::numeric::ublas::reverse_iterator_base2::operator --(int)
```

AST · строки 573–577

```
574 Объявляет — reverse_iterator_base2 tmp (*this);
575 Записывает в *this значение ++ this->base ()
576 Возвращает tmp
```

<a id="sym-1708459"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 579 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 & boost::numeric::ublas::reverse_iterator_base2::operator +=(difference_type n)
```

Границы Ctags · строки 579–581

```
580 Возвращает *this = this->base () - n
```

<a id="sym-1708460"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 583 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 & boost::numeric::ublas::reverse_iterator_base2::operator -=(difference_type n)
```

Границы Ctags · строки 583–585

```
584 Возвращает *this = this->base () + n
```

<a id="sym-1708461"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 588 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 boost::numeric::ublas::operator +(const reverse_iterator_base2 & it,difference_type n)
```

AST · строки 588–591

```
589 Объявляет — reverse_iterator_base2 tmp (it);
590 Возвращает tmp += n
```

<a id="sym-1708462"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 593 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 boost::numeric::ublas::operator +(difference_type n,const reverse_iterator_base2 & it)
```

AST · строки 593–596

```
594 Объявляет — reverse_iterator_base2 tmp (it);
595 Возвращает tmp += n
```

<a id="sym-1708463"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 598 · function

```
BOOST_UBLAS_INLINE reverse_iterator_base2 boost::numeric::ublas::operator -(const reverse_iterator_base2 & it,difference_type n)
```

AST · строки 598–601

```
599 Объявляет — reverse_iterator_base2 tmp (it);
600 Возвращает tmp -= n
```

<a id="sym-1708464"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 603 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::operator -(const reverse_iterator_base2 & it1,const reverse_iterator_base2 & it2)
```

AST · строки 603–605

```
604 Возвращает it2.base () - it1.base ()
```

<a id="sym-1708465"></a>

## boost::numeric::ublas::reverse_iterator_base2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 608 · function

```
BOOST_UBLAS_INLINE const container_type & boost::numeric::ublas::reverse_iterator_base2::operator () () const
```

Границы Ctags · строки 608–610

```
609 Возвращает this->base () ()
```

<a id="sym-1708466"></a>

## boost::numeric::ublas::reverse_iterator_base2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 613 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::reverse_iterator_base2::index1() const
```

AST · строки 613–616

```
614 Объявляет — iterator_type tmp (this->base ());
615 Возвращает (-- tmp).index1 ()
```

<a id="sym-1708467"></a>

## boost::numeric::ublas::reverse_iterator_base2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 618 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::reverse_iterator_base2::index2() const
```

AST · строки 618–621

```
619 Объявляет — iterator_type tmp (this->base ());
620 Возвращает (-- tmp).index2 ()
```

<a id="sym-1708468"></a>

## boost::numeric::ublas::reverse_iterator_base2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 624 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::reverse_iterator_base2::begin() const
```

AST · строки 624–627

```
625 Объявляет — iterator_type tmp (this->base ());
626 Возвращает (-- tmp).begin ()
```

<a id="sym-1708469"></a>

## boost::numeric::ublas::reverse_iterator_base2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 629 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::reverse_iterator_base2::end() const
```

AST · строки 629–632

```
630 Объявляет — iterator_type tmp (this->base ());
631 Возвращает (-- tmp).end ()
```

<a id="sym-1708470"></a>

## boost::numeric::ublas::reverse_iterator_base2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 634 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::reverse_iterator_base2::rbegin() const
```

AST · строки 634–636

```
635 Возвращает dual_reverse_iterator_type (end ())
```

<a id="sym-1708471"></a>

## boost::numeric::ublas::reverse_iterator_base2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 638 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::reverse_iterator_base2::rend() const
```

AST · строки 638–640

```
639 Возвращает dual_reverse_iterator_type (begin ())
```

<a id="sym-1708472"></a>

## boost::numeric::ublas::indexed_iterator::indexed_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 672 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_iterator::indexed_iterator()
```

AST · строки 672–673

```
672 Инициализирует — : container_reference<container_type> (), it_ ()
673 Пустое тело функции.
```

<a id="sym-1708473"></a>

## boost::numeric::ublas::indexed_iterator::indexed_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 675 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_iterator::indexed_iterator(container_type & c,size_type it)
```

AST · строки 675–676

```
675 Инициализирует — : container_reference<container_type> (c), it_ (it)
676 Пустое тело функции.
```

<a id="sym-1708474"></a>

## boost::numeric::ublas::indexed_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 680 · function

```
BOOST_UBLAS_INLINE indexed_iterator & boost::numeric::ublas::indexed_iterator::operator ++()
```

Границы Ctags · строки 680–683

```
681 Операция — ++ it_
682 Возвращает *this
```

<a id="sym-1708475"></a>

## boost::numeric::ublas::indexed_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 685 · function

```
BOOST_UBLAS_INLINE indexed_iterator & boost::numeric::ublas::indexed_iterator::operator --()
```

Границы Ctags · строки 685–688

```
686 Операция — -- it_
687 Возвращает *this
```

<a id="sym-1708476"></a>

## boost::numeric::ublas::indexed_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 690 · function

```
BOOST_UBLAS_INLINE indexed_iterator & boost::numeric::ublas::indexed_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 690–693

```
691 Обновляет it_ операцией += с n
692 Возвращает *this
```

<a id="sym-1708477"></a>

## boost::numeric::ublas::indexed_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 695 · function

```
BOOST_UBLAS_INLINE indexed_iterator & boost::numeric::ublas::indexed_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 695–698

```
696 Обновляет it_ операцией -= с n
697 Возвращает *this
```

<a id="sym-1708478"></a>

## boost::numeric::ublas::indexed_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 700 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::indexed_iterator::operator -(const indexed_iterator & it) const
```

AST · строки 700–703

```
701 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
702 Возвращает it_ - it.it_
```

<a id="sym-1708479"></a>

## boost::numeric::ublas::indexed_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 707 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_iterator::operator *() const
```

AST · строки 707–710

```
708 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
709 Возвращает (*this) () (it_)
```

<a id="sym-1708480"></a>

## boost::numeric::ublas::indexed_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 712 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_iterator::operator [] (difference_type n) const
```

AST · строки 712–714

```
713 Возвращает *((*this) + n)
```

<a id="sym-1708481"></a>

## boost::numeric::ublas::indexed_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 718 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_iterator::index() const
```

AST · строки 718–720

```
719 Возвращает it_
```

<a id="sym-1708482"></a>

## boost::numeric::ublas::indexed_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 724 · function

```
BOOST_UBLAS_INLINE indexed_iterator & boost::numeric::ublas::indexed_iterator::operator =(const indexed_iterator & it)
```

Границы Ctags · строки 724–730

```
727 Вызывает container_reference<C>::assign (&it ())
728 Записывает в it_ значение it.it_
729 Возвращает *this
```

<a id="sym-1708483"></a>

## boost::numeric::ublas::indexed_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 734 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_iterator::operator ==(const indexed_iterator & it) const
```

AST · строки 734–737

```
735 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
736 Возвращает it_ == it.it_
```

<a id="sym-1708484"></a>

## boost::numeric::ublas::indexed_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 739 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_iterator::operator <(const indexed_iterator & it) const
```

AST · строки 739–742

```
740 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
741 Возвращает it_ < it.it_
```

<a id="sym-1708485"></a>

## boost::numeric::ublas::indexed_const_iterator::indexed_const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 781 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator::indexed_const_iterator()
```

AST · строки 781–782

```
781 Инициализирует — : container_const_reference<container_type> (), it_ ()
782 Пустое тело функции.
```

<a id="sym-1708486"></a>

## boost::numeric::ublas::indexed_const_iterator::indexed_const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 784 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator::indexed_const_iterator(const container_type & c,size_type it)
```

AST · строки 784–785

```
784 Инициализирует — : container_const_reference<container_type> (c), it_ (it)
785 Пустое тело функции.
```

<a id="sym-1708487"></a>

## boost::numeric::ublas::indexed_const_iterator::indexed_const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 787 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator::indexed_const_iterator(const iterator_type & it)
```

AST · строки 787–788

```
787 Инициализирует — : container_const_reference<container_type> (it ()), it_ (it.index ())
788 Пустое тело функции.
```

<a id="sym-1708488"></a>

## boost::numeric::ublas::indexed_const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 792 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator & boost::numeric::ublas::indexed_const_iterator::operator ++()
```

Границы Ctags · строки 792–795

```
793 Операция — ++ it_
794 Возвращает *this
```

<a id="sym-1708489"></a>

## boost::numeric::ublas::indexed_const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 797 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator & boost::numeric::ublas::indexed_const_iterator::operator --()
```

Границы Ctags · строки 797–800

```
798 Операция — -- it_
799 Возвращает *this
```

<a id="sym-1708490"></a>

## boost::numeric::ublas::indexed_const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 802 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator & boost::numeric::ublas::indexed_const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 802–805

```
803 Обновляет it_ операцией += с n
804 Возвращает *this
```

<a id="sym-1708491"></a>

## boost::numeric::ublas::indexed_const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 807 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator & boost::numeric::ublas::indexed_const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 807–810

```
808 Обновляет it_ операцией -= с n
809 Возвращает *this
```

<a id="sym-1708492"></a>

## boost::numeric::ublas::indexed_const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 812 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::indexed_const_iterator::operator -(const indexed_const_iterator & it) const
```

AST · строки 812–815

```
813 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
814 Возвращает it_ - it.it_
```

<a id="sym-1708493"></a>

## boost::numeric::ublas::indexed_const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 819 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_const_iterator::operator *() const
```

AST · строки 819–822

```
820 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
821 Возвращает (*this) () (it_)
```

<a id="sym-1708494"></a>

## boost::numeric::ublas::indexed_const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 824 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_const_iterator::operator [] (difference_type n) const
```

AST · строки 824–826

```
825 Возвращает *((*this) + n)
```

<a id="sym-1708495"></a>

## boost::numeric::ublas::indexed_const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 830 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_const_iterator::index() const
```

AST · строки 830–832

```
831 Возвращает it_
```

<a id="sym-1708496"></a>

## boost::numeric::ublas::indexed_const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 836 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator & boost::numeric::ublas::indexed_const_iterator::operator =(const indexed_const_iterator & it)
```

Границы Ctags · строки 836–842

```
839 Вызывает container_const_reference<C>::assign (&it ())
840 Записывает в it_ значение it.it_
841 Возвращает *this
```

<a id="sym-1708497"></a>

## boost::numeric::ublas::indexed_const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 846 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_const_iterator::operator ==(const indexed_const_iterator & it) const
```

AST · строки 846–849

```
847 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
848 Возвращает it_ == it.it_
```

<a id="sym-1708498"></a>

## boost::numeric::ublas::indexed_const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 851 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_const_iterator::operator <(const indexed_const_iterator & it) const
```

AST · строки 851–854

```
852 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
853 Возвращает it_ < it.it_
```

<a id="sym-1708499"></a>

## boost::numeric::ublas::indexed_iterator1::indexed_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 903 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_iterator1::indexed_iterator1()
```

AST · строки 903–904

```
903 Инициализирует — : container_reference<container_type> (), it1_ (), it2_ ()
904 Пустое тело функции.
```

<a id="sym-1708500"></a>

## boost::numeric::ublas::indexed_iterator1::indexed_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 906 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_iterator1::indexed_iterator1(container_type & c,size_type it1,size_type it2)
```

AST · строки 906–907

```
906 Инициализирует — : container_reference<container_type> (c), it1_ (it1), it2_ (it2)
907 Пустое тело функции.
```

<a id="sym-1708501"></a>

## boost::numeric::ublas::indexed_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 911 · function

```
BOOST_UBLAS_INLINE indexed_iterator1 & boost::numeric::ublas::indexed_iterator1::operator ++()
```

Границы Ctags · строки 911–914

```
912 Операция — ++ it1_
913 Возвращает *this
```

<a id="sym-1708502"></a>

## boost::numeric::ublas::indexed_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 916 · function

```
BOOST_UBLAS_INLINE indexed_iterator1 & boost::numeric::ublas::indexed_iterator1::operator --()
```

Границы Ctags · строки 916–919

```
917 Операция — -- it1_
918 Возвращает *this
```

<a id="sym-1708503"></a>

## boost::numeric::ublas::indexed_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 921 · function

```
BOOST_UBLAS_INLINE indexed_iterator1 & boost::numeric::ublas::indexed_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 921–924

```
922 Обновляет it1_ операцией += с n
923 Возвращает *this
```

<a id="sym-1708504"></a>

## boost::numeric::ublas::indexed_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 926 · function

```
BOOST_UBLAS_INLINE indexed_iterator1 & boost::numeric::ublas::indexed_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 926–929

```
927 Обновляет it1_ операцией -= с n
928 Возвращает *this
```

<a id="sym-1708505"></a>

## boost::numeric::ublas::indexed_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 931 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::indexed_iterator1::operator -(const indexed_iterator1 & it) const
```

AST · строки 931–935

```
932 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
933 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
934 Возвращает it1_ - it.it1_
```

<a id="sym-1708506"></a>

## boost::numeric::ublas::indexed_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 939 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_iterator1::operator *() const
```

AST · строки 939–943

```
940 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
941 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
942 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1708507"></a>

## boost::numeric::ublas::indexed_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 945 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_iterator1::operator [] (difference_type n) const
```

AST · строки 945–947

```
946 Возвращает *((*this) + n)
```

<a id="sym-1708508"></a>

## boost::numeric::ublas::indexed_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 951 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_iterator1::index1() const
```

AST · строки 951–953

```
952 Возвращает it1_
```

<a id="sym-1708509"></a>

## boost::numeric::ublas::indexed_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 955 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_iterator1::index2() const
```

AST · строки 955–957

```
956 Возвращает it2_
```

<a id="sym-1708510"></a>

## boost::numeric::ublas::indexed_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 960 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_iterator1::begin() const
```

AST · строки 960–962

```
961 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1708511"></a>

## boost::numeric::ublas::indexed_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 964 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_iterator1::end() const
```

AST · строки 964–966

```
965 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1708512"></a>

## boost::numeric::ublas::indexed_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 968 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_iterator1::rbegin() const
```

AST · строки 968–970

```
969 Возвращает dual_reverse_iterator_type (end ())
```

<a id="sym-1708513"></a>

## boost::numeric::ublas::indexed_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 972 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_iterator1::rend() const
```

AST · строки 972–974

```
973 Возвращает dual_reverse_iterator_type (begin ())
```

<a id="sym-1708514"></a>

## boost::numeric::ublas::indexed_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 978 · function

```
BOOST_UBLAS_INLINE indexed_iterator1 & boost::numeric::ublas::indexed_iterator1::operator =(const indexed_iterator1 & it)
```

Границы Ctags · строки 978–985

```
981 Вызывает container_reference<C>::assign (&it ())
982 Записывает в it1_ значение it.it1_
983 Записывает в it2_ значение it.it2_
984 Возвращает *this
```

<a id="sym-1708515"></a>

## boost::numeric::ublas::indexed_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 989 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_iterator1::operator ==(const indexed_iterator1 & it) const
```

AST · строки 989–993

```
990 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
991 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
992 Возвращает it1_ == it.it1_
```

<a id="sym-1708516"></a>

## boost::numeric::ublas::indexed_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 995 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_iterator1::operator <(const indexed_iterator1 & it) const
```

AST · строки 995–999

```
996 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
997 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
998 Возвращает it1_ < it.it1_
```

<a id="sym-1708517"></a>

## boost::numeric::ublas::indexed_const_iterator1::indexed_const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1050 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator1::indexed_const_iterator1()
```

AST · строки 1050–1051

```
1050 Инициализирует — : container_const_reference<container_type> (), it1_ (), it2_ ()
1051 Пустое тело функции.
```

<a id="sym-1708518"></a>

## boost::numeric::ublas::indexed_const_iterator1::indexed_const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1053 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator1::indexed_const_iterator1(const container_type & c,size_type it1,size_type it2)
```

AST · строки 1053–1054

```
1053 Инициализирует — : container_const_reference<container_type> (c), it1_ (it1), it2_ (it2)
1054 Пустое тело функции.
```

<a id="sym-1708519"></a>

## boost::numeric::ublas::indexed_const_iterator1::indexed_const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1056 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator1::indexed_const_iterator1(const iterator_type & it)
```

AST · строки 1056–1057

```
1056 Инициализирует — : container_const_reference<container_type> (it ()), it1_ (it.index1 ()), it2_ (it.index2 ())
1057 Пустое тело функции.
```

<a id="sym-1708520"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1061 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator1 & boost::numeric::ublas::indexed_const_iterator1::operator ++()
```

Границы Ctags · строки 1061–1064

```
1062 Операция — ++ it1_
1063 Возвращает *this
```

<a id="sym-1708521"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1066 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator1 & boost::numeric::ublas::indexed_const_iterator1::operator --()
```

Границы Ctags · строки 1066–1069

```
1067 Операция — -- it1_
1068 Возвращает *this
```

<a id="sym-1708522"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1071 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator1 & boost::numeric::ublas::indexed_const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1071–1074

```
1072 Обновляет it1_ операцией += с n
1073 Возвращает *this
```

<a id="sym-1708523"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1076 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator1 & boost::numeric::ublas::indexed_const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1076–1079

```
1077 Обновляет it1_ операцией -= с n
1078 Возвращает *this
```

<a id="sym-1708524"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1081 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::indexed_const_iterator1::operator -(const indexed_const_iterator1 & it) const
```

AST · строки 1081–1085

```
1082 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1083 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
1084 Возвращает it1_ - it.it1_
```

<a id="sym-1708525"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1089 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_const_iterator1::operator *() const
```

AST · строки 1089–1093

```
1090 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1091 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1092 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1708526"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1095 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_const_iterator1::operator [] (difference_type n) const
```

AST · строки 1095–1097

```
1096 Возвращает *((*this) + n)
```

<a id="sym-1708527"></a>

## boost::numeric::ublas::indexed_const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1101 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_const_iterator1::index1() const
```

AST · строки 1101–1103

```
1102 Возвращает it1_
```

<a id="sym-1708528"></a>

## boost::numeric::ublas::indexed_const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1105 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_const_iterator1::index2() const
```

AST · строки 1105–1107

```
1106 Возвращает it2_
```

<a id="sym-1708529"></a>

## boost::numeric::ublas::indexed_const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1110 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_const_iterator1::begin() const
```

AST · строки 1110–1112

```
1111 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1708530"></a>

## boost::numeric::ublas::indexed_const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1114 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_const_iterator1::end() const
```

AST · строки 1114–1116

```
1115 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1708531"></a>

## boost::numeric::ublas::indexed_const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1118 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_const_iterator1::rbegin() const
```

AST · строки 1118–1120

```
1119 Возвращает dual_reverse_iterator_type (end ())
```

<a id="sym-1708532"></a>

## boost::numeric::ublas::indexed_const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1122 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_const_iterator1::rend() const
```

AST · строки 1122–1124

```
1123 Возвращает dual_reverse_iterator_type (begin ())
```

<a id="sym-1708533"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1128 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator1 & boost::numeric::ublas::indexed_const_iterator1::operator =(const indexed_const_iterator1 & it)
```

Границы Ctags · строки 1128–1135

```
1131 Вызывает container_const_reference<C>::assign (&it ())
1132 Записывает в it1_ значение it.it1_
1133 Записывает в it2_ значение it.it2_
1134 Возвращает *this
```

<a id="sym-1708534"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1139 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_const_iterator1::operator ==(const indexed_const_iterator1 & it) const
```

AST · строки 1139–1143

```
1140 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1141 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
1142 Возвращает it1_ == it.it1_
```

<a id="sym-1708535"></a>

## boost::numeric::ublas::indexed_const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1145 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_const_iterator1::operator <(const indexed_const_iterator1 & it) const
```

AST · строки 1145–1149

```
1146 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1147 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
1148 Возвращает it1_ < it.it1_
```

<a id="sym-1708536"></a>

## boost::numeric::ublas::indexed_iterator2::indexed_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1194 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_iterator2::indexed_iterator2()
```

AST · строки 1194–1195

```
1194 Инициализирует — : container_reference<container_type> (), it1_ (), it2_ ()
1195 Пустое тело функции.
```

<a id="sym-1708537"></a>

## boost::numeric::ublas::indexed_iterator2::indexed_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1197 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_iterator2::indexed_iterator2(container_type & c,size_type it1,size_type it2)
```

AST · строки 1197–1198

```
1197 Инициализирует — : container_reference<container_type> (c), it1_ (it1), it2_ (it2)
1198 Пустое тело функции.
```

<a id="sym-1708538"></a>

## boost::numeric::ublas::indexed_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1202 · function

```
BOOST_UBLAS_INLINE indexed_iterator2 & boost::numeric::ublas::indexed_iterator2::operator ++()
```

Границы Ctags · строки 1202–1205

```
1203 Операция — ++ it2_
1204 Возвращает *this
```

<a id="sym-1708539"></a>

## boost::numeric::ublas::indexed_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1207 · function

```
BOOST_UBLAS_INLINE indexed_iterator2 & boost::numeric::ublas::indexed_iterator2::operator --()
```

Границы Ctags · строки 1207–1210

```
1208 Операция — -- it2_
1209 Возвращает *this
```

<a id="sym-1708540"></a>

## boost::numeric::ublas::indexed_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1212 · function

```
BOOST_UBLAS_INLINE indexed_iterator2 & boost::numeric::ublas::indexed_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1212–1215

```
1213 Обновляет it2_ операцией += с n
1214 Возвращает *this
```

<a id="sym-1708541"></a>

## boost::numeric::ublas::indexed_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1217 · function

```
BOOST_UBLAS_INLINE indexed_iterator2 & boost::numeric::ublas::indexed_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1217–1220

```
1218 Обновляет it2_ операцией -= с n
1219 Возвращает *this
```

<a id="sym-1708542"></a>

## boost::numeric::ublas::indexed_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1222 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::indexed_iterator2::operator -(const indexed_iterator2 & it) const
```

AST · строки 1222–1226

```
1223 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1224 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1225 Возвращает it2_ - it.it2_
```

<a id="sym-1708543"></a>

## boost::numeric::ublas::indexed_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1230 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_iterator2::operator *() const
```

AST · строки 1230–1234

```
1231 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1232 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1233 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1708544"></a>

## boost::numeric::ublas::indexed_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1236 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_iterator2::operator [] (difference_type n) const
```

AST · строки 1236–1238

```
1237 Возвращает *((*this) + n)
```

<a id="sym-1708545"></a>

## boost::numeric::ublas::indexed_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1242 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_iterator2::index1() const
```

AST · строки 1242–1244

```
1243 Возвращает it1_
```

<a id="sym-1708546"></a>

## boost::numeric::ublas::indexed_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1246 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_iterator2::index2() const
```

AST · строки 1246–1248

```
1247 Возвращает it2_
```

<a id="sym-1708547"></a>

## boost::numeric::ublas::indexed_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1251 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_iterator2::begin() const
```

AST · строки 1251–1253

```
1252 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1708548"></a>

## boost::numeric::ublas::indexed_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1255 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_iterator2::end() const
```

AST · строки 1255–1257

```
1256 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1708549"></a>

## boost::numeric::ublas::indexed_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1259 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_iterator2::rbegin() const
```

AST · строки 1259–1261

```
1260 Возвращает dual_reverse_iterator_type (end ())
```

<a id="sym-1708550"></a>

## boost::numeric::ublas::indexed_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1263 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_iterator2::rend() const
```

AST · строки 1263–1265

```
1264 Возвращает dual_reverse_iterator_type (begin ())
```

<a id="sym-1708551"></a>

## boost::numeric::ublas::indexed_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1269 · function

```
BOOST_UBLAS_INLINE indexed_iterator2 & boost::numeric::ublas::indexed_iterator2::operator =(const indexed_iterator2 & it)
```

Границы Ctags · строки 1269–1276

```
1272 Вызывает container_reference<C>::assign (&it ())
1273 Записывает в it1_ значение it.it1_
1274 Записывает в it2_ значение it.it2_
1275 Возвращает *this
```

<a id="sym-1708552"></a>

## boost::numeric::ublas::indexed_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1280 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_iterator2::operator ==(const indexed_iterator2 & it) const
```

AST · строки 1280–1284

```
1281 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1282 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1283 Возвращает it2_ == it.it2_
```

<a id="sym-1708553"></a>

## boost::numeric::ublas::indexed_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1286 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_iterator2::operator <(const indexed_iterator2 & it) const
```

AST · строки 1286–1290

```
1287 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1288 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1289 Возвращает it2_ < it.it2_
```

<a id="sym-1708554"></a>

## boost::numeric::ublas::indexed_const_iterator2::indexed_const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1338 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator2::indexed_const_iterator2()
```

AST · строки 1338–1339

```
1338 Инициализирует — : container_const_reference<container_type> (), it1_ (), it2_ ()
1339 Пустое тело функции.
```

<a id="sym-1708555"></a>

## boost::numeric::ublas::indexed_const_iterator2::indexed_const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1341 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator2::indexed_const_iterator2(const container_type & c,size_type it1,size_type it2)
```

AST · строки 1341–1342

```
1341 Инициализирует — : container_const_reference<container_type> (c), it1_ (it1), it2_ (it2)
1342 Пустое тело функции.
```

<a id="sym-1708556"></a>

## boost::numeric::ublas::indexed_const_iterator2::indexed_const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1344 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indexed_const_iterator2::indexed_const_iterator2(const iterator_type & it)
```

AST · строки 1344–1345

```
1344 Инициализирует — : container_const_reference<container_type> (it ()), it1_ (it.index1 ()), it2_ (it.index2 ())
1345 Пустое тело функции.
```

<a id="sym-1708557"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1349 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator2 & boost::numeric::ublas::indexed_const_iterator2::operator ++()
```

Границы Ctags · строки 1349–1352

```
1350 Операция — ++ it2_
1351 Возвращает *this
```

<a id="sym-1708558"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1354 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator2 & boost::numeric::ublas::indexed_const_iterator2::operator --()
```

Границы Ctags · строки 1354–1357

```
1355 Операция — -- it2_
1356 Возвращает *this
```

<a id="sym-1708559"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1359 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator2 & boost::numeric::ublas::indexed_const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1359–1362

```
1360 Обновляет it2_ операцией += с n
1361 Возвращает *this
```

<a id="sym-1708560"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1364 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator2 & boost::numeric::ublas::indexed_const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1364–1367

```
1365 Обновляет it2_ операцией -= с n
1366 Возвращает *this
```

<a id="sym-1708561"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1369 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::indexed_const_iterator2::operator -(const indexed_const_iterator2 & it) const
```

AST · строки 1369–1373

```
1370 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1371 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1372 Возвращает it2_ - it.it2_
```

<a id="sym-1708562"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1377 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_const_iterator2::operator *() const
```

AST · строки 1377–1381

```
1378 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1379 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1380 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1708563"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1383 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indexed_const_iterator2::operator [] (difference_type n) const
```

AST · строки 1383–1385

```
1384 Возвращает *((*this) + n)
```

<a id="sym-1708564"></a>

## boost::numeric::ublas::indexed_const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1389 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_const_iterator2::index1() const
```

AST · строки 1389–1391

```
1390 Возвращает it1_
```

<a id="sym-1708565"></a>

## boost::numeric::ublas::indexed_const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1393 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indexed_const_iterator2::index2() const
```

AST · строки 1393–1395

```
1394 Возвращает it2_
```

<a id="sym-1708566"></a>

## boost::numeric::ublas::indexed_const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1398 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_const_iterator2::begin() const
```

AST · строки 1398–1400

```
1399 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1708567"></a>

## boost::numeric::ublas::indexed_const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1402 · function

```
BOOST_UBLAS_INLINE dual_iterator_type boost::numeric::ublas::indexed_const_iterator2::end() const
```

AST · строки 1402–1404

```
1403 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1708568"></a>

## boost::numeric::ublas::indexed_const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1406 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_const_iterator2::rbegin() const
```

AST · строки 1406–1408

```
1407 Возвращает dual_reverse_iterator_type (end ())
```

<a id="sym-1708569"></a>

## boost::numeric::ublas::indexed_const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1410 · function

```
BOOST_UBLAS_INLINE dual_reverse_iterator_type boost::numeric::ublas::indexed_const_iterator2::rend() const
```

AST · строки 1410–1412

```
1411 Возвращает dual_reverse_iterator_type (begin ())
```

<a id="sym-1708570"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1416 · function

```
BOOST_UBLAS_INLINE indexed_const_iterator2 & boost::numeric::ublas::indexed_const_iterator2::operator =(const indexed_const_iterator2 & it)
```

Границы Ctags · строки 1416–1423

```
1419 Вызывает container_const_reference<C>::assign (&it ())
1420 Записывает в it1_ значение it.it1_
1421 Записывает в it2_ значение it.it2_
1422 Возвращает *this
```

<a id="sym-1708571"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1427 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_const_iterator2::operator ==(const indexed_const_iterator2 & it) const
```

AST · строки 1427–1431

```
1428 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1429 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1430 Возвращает it2_ == it.it2_
```

<a id="sym-1708572"></a>

## boost::numeric::ublas::indexed_const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/iterator.hpp, строка 1433 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indexed_const_iterator2::operator <(const indexed_const_iterator2 & it) const
```

AST · строки 1433–1437

```
1434 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1435 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
1436 Возвращает it2_ < it.it2_
```

<a id="sym-1708573"></a>

## boost::numeric::ublas::detail::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 32 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::equals(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,S epsilon,S min_norm)
```

AST · строки 32–35

```
33 Возвращает norm_inf (e1 - e2) <= epsilon * std::max<S> (std::max<S> (norm_inf (e1), norm_inf (e2)), min_norm)
```

<a id="sym-1708574"></a>

## boost::numeric::ublas::detail::expression_type_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 39 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::expression_type_check(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 39–43

```
40 Операция — typedef typename type_traits<typename promote_traits<typename E1::value_type, typename E2::value_type>::promote_type>::real_type real_type;
42 Возвращает equals (e1, e2, BOOST_UBLAS_TYPE_CHECK_EPSILON, BOOST_UBLAS_TYPE_CHECK_MIN)
```

<a id="sym-1708575"></a>

## boost::numeric::ublas::detail::make_conformant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 48 · function

```
void boost::numeric::ublas::detail::make_conformant(M & m,const matrix_expression<E> & e,row_major_tag,R)
```

AST · строки 48–149

```
49 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
50 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
51 Операция — typedef R conformant_restrict_type;
52 Операция — typedef typename M::size_type size_type;
53 Операция — typedef typename M::difference_type difference_type;
54 Операция — typedef typename M::value_type value_type;
56 Объявляет — std::vector<std::pair<size_type, size_type> > index;
57 Объявляет — typename M::iterator1 it1 (m.begin1 ());
58 Объявляет — typename M::iterator1 it1_end (m.end1 ());
59 Объявляет — typename E::const_iterator1 it1e (e ().begin1 ());
60 Объявляет — typename E::const_iterator1 it1e_end (e ().end1 ());
61 Цикл с условием — while (it1 != it1_end && it1e != it1e_end)
62   Объявляет — difference_type compare = it1.index1 () - it1e.index1 ();
63   Если (compare == 0)
64     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
65       Объявляет — typename M::iterator2 it2 (it1.begin ());
66       Объявляет — typename M::iterator2 it2_end (it1.end ());
67       Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
68       Объявляет — typename E::const_iterator2 it2e_end (it1e.end ());
69       Ветка препроцессора — #else
70         Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
71         Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
72         Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
73         Объявляет — typename E::const_iterator2 it2e_end (end (it1e, iterator1_tag ()));
75     Если (it2 != it2_end && it2e != it2e_end)
76       Объявляет — size_type it2_index = it2.index2 (), it2e_index = it2e.index2 ();
77       Цикл — for (;;)
78         Объявляет — difference_type compare2 = it2_index - it2e_index;
79         Если (compare2 == 0)
80           Операция — ++ it2, ++ it2e
81           Если (it2 != it2_end && it2e != it2e_end)
82             Записывает в it2_index значение it2.index2 ()
83             Записывает в it2e_index значение it2e.index2 ()
84           Иначе
85             Выходит из ближайшего цикла или switch — break;
86         Иначе
86           Если (compare2 < 0)
87             Вызывает increment (it2, it2_end, - compare2)
88             Если (it2 != it2_end)
89               Записывает в it2_index значение it2.index2 ()
90             Иначе
91               Выходит из ближайшего цикла или switch — break;
92           Иначе
92             Если (compare2 > 0)
93               Если (conformant_restrict_type::other (it2e.index1 (), it2e.index2 ()))
94                 Если (static_cast<value_type>(*it2e) != value_type/*zero*/())
95                   Вызывает index.push_back (std::pair<size_type, size_type> (it2e.index1 (), it2e.index2 ()))
96               Операция — ++ it2e
97               Если (it2e != it2e_end)
98                 Записывает в it2e_index значение it2e.index2 ()
99               Иначе
100                 Выходит из ближайшего цикла или switch — break;
104     Цикл с условием — while (it2e != it2e_end)
105       Если (conformant_restrict_type::other (it2e.index1 (), it2e.index2 ()))
106         Если (static_cast<value_type>(*it2e) != value_type/*zero*/())
107           Вызывает index.push_back (std::pair<size_type, size_type> (it2e.index1 (), it2e.index2 ()))
108       Операция — ++ it2e
110     Операция — ++ it1, ++ it1e
111   Иначе
111     Если (compare < 0)
112       Вызывает increment (it1, it1_end, - compare)
113     Иначе
113       Если (compare > 0)
114         Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
115           Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
116           Объявляет — typename E::const_iterator2 it2e_end (it1e.end ());
117           Ветка препроцессора — #else
118             Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
119             Объявляет — typename E::const_iterator2 it2e_end (end (it1e, iterator1_tag ()));
121         Цикл с условием — while (it2e != it2e_end)
122           Если (conformant_restrict_type::other (it2e.index1 (), it2e.index2 ()))
123             Если (static_cast<value_type>(*it2e) != value_type/*zero*/())
124               Вызывает index.push_back (std::pair<size_type, size_type> (it2e.index1 (), it2e.index2 ()))
125           Операция — ++ it2e
127         Операция — ++ it1e
130 Цикл с условием — while (it1e != it1e_end)
131   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
132     Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
133     Объявляет — typename E::const_iterator2 it2e_end (it1e.end ());
134     Ветка препроцессора — #else
135       Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
136       Объявляет — typename E::const_iterator2 it2e_end (end (it1e, iterator1_tag ()));
138   Цикл с условием — while (it2e != it2e_end)
139     Если (conformant_restrict_type::other (it2e.index1 (), it2e.index2 ()))
140       Если (static_cast<value_type>(*it2e) != value_type/*zero*/())
141         Вызывает index.push_back (std::pair<size_type, size_type> (it2e.index1 (), it2e.index2 ()))
142     Операция — ++ it2e
144   Операция — ++ it1e
147 Цикл — for (size_type k = 0; k < index.size (); ++ k)
148   Записывает в m (index [k].first, index [k].second) значение value_type/*zero*/()
```

<a id="sym-1708576"></a>

## boost::numeric::ublas::detail::make_conformant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 152 · function

```
void boost::numeric::ublas::detail::make_conformant(M & m,const matrix_expression<E> & e,column_major_tag,R)
```

AST · строки 152–252

```
153 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
154 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
155 Операция — typedef R conformant_restrict_type;
156 Операция — typedef typename M::size_type size_type;
157 Операция — typedef typename M::difference_type difference_type;
158 Операция — typedef typename M::value_type value_type;
159 Объявляет — std::vector<std::pair<size_type, size_type> > index;
160 Объявляет — typename M::iterator2 it2 (m.begin2 ());
161 Объявляет — typename M::iterator2 it2_end (m.end2 ());
162 Объявляет — typename E::const_iterator2 it2e (e ().begin2 ());
163 Объявляет — typename E::const_iterator2 it2e_end (e ().end2 ());
164 Цикл с условием — while (it2 != it2_end && it2e != it2e_end)
165   Объявляет — difference_type compare = it2.index2 () - it2e.index2 ();
166   Если (compare == 0)
167     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
168       Объявляет — typename M::iterator1 it1 (it2.begin ());
169       Объявляет — typename M::iterator1 it1_end (it2.end ());
170       Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
171       Объявляет — typename E::const_iterator1 it1e_end (it2e.end ());
172       Ветка препроцессора — #else
173         Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
174         Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
175         Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
176         Объявляет — typename E::const_iterator1 it1e_end (end (it2e, iterator2_tag ()));
178     Если (it1 != it1_end && it1e != it1e_end)
179       Объявляет — size_type it1_index = it1.index1 (), it1e_index = it1e.index1 ();
180       Цикл — for (;;)
181         Объявляет — difference_type compare2 = it1_index - it1e_index;
182         Если (compare2 == 0)
183           Операция — ++ it1, ++ it1e
184           Если (it1 != it1_end && it1e != it1e_end)
185             Записывает в it1_index значение it1.index1 ()
186             Записывает в it1e_index значение it1e.index1 ()
187           Иначе
188             Выходит из ближайшего цикла или switch — break;
189         Иначе
189           Если (compare2 < 0)
190             Вызывает increment (it1, it1_end, - compare2)
191             Если (it1 != it1_end)
192               Записывает в it1_index значение it1.index1 ()
193             Иначе
194               Выходит из ближайшего цикла или switch — break;
195           Иначе
195             Если (compare2 > 0)
196               Если (conformant_restrict_type::other (it1e.index1 (), it1e.index2 ()))
197                 Если (static_cast<value_type>(*it1e) != value_type/*zero*/())
198                   Вызывает index.push_back (std::pair<size_type, size_type> (it1e.index1 (), it1e.index2 ()))
199               Операция — ++ it1e
200               Если (it1e != it1e_end)
201                 Записывает в it1e_index значение it1e.index1 ()
202               Иначе
203                 Выходит из ближайшего цикла или switch — break;
207     Цикл с условием — while (it1e != it1e_end)
208       Если (conformant_restrict_type::other (it1e.index1 (), it1e.index2 ()))
209         Если (static_cast<value_type>(*it1e) != value_type/*zero*/())
210           Вызывает index.push_back (std::pair<size_type, size_type> (it1e.index1 (), it1e.index2 ()))
211       Операция — ++ it1e
213     Операция — ++ it2, ++ it2e
214   Иначе
214     Если (compare < 0)
215       Вызывает increment (it2, it2_end, - compare)
216     Иначе
216       Если (compare > 0)
217         Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
218           Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
219           Объявляет — typename E::const_iterator1 it1e_end (it2e.end ());
220           Ветка препроцессора — #else
221             Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
222             Объявляет — typename E::const_iterator1 it1e_end (end (it2e, iterator2_tag ()));
224         Цикл с условием — while (it1e != it1e_end)
225           Если (conformant_restrict_type::other (it1e.index1 (), it1e.index2 ()))
226             Если (static_cast<value_type>(*it1e) != value_type/*zero*/())
227               Вызывает index.push_back (std::pair<size_type, size_type> (it1e.index1 (), it1e.index2 ()))
228           Операция — ++ it1e
230         Операция — ++ it2e
233 Цикл с условием — while (it2e != it2e_end)
234   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
235     Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
236     Объявляет — typename E::const_iterator1 it1e_end (it2e.end ());
237     Ветка препроцессора — #else
238       Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
239       Объявляет — typename E::const_iterator1 it1e_end (end (it2e, iterator2_tag ()));
241   Цикл с условием — while (it1e != it1e_end)
242     Если (conformant_restrict_type::other (it1e.index1 (), it1e.index2 ()))
243       Если (static_cast<value_type>(*it1e) != value_type/*zero*/())
244         Вызывает index.push_back (std::pair<size_type, size_type> (it1e.index1 (), it1e.index2 ()))
245     Операция — ++ it1e
247   Операция — ++ it2e
250 Цикл — for (size_type k = 0; k < index.size (); ++ k)
251   Записывает в m (index [k].first, index [k].second) значение value_type/*zero*/()
```

<a id="sym-1708577"></a>

## boost::numeric::ublas::iterating_matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 260 · function

```
void boost::numeric::ublas::iterating_matrix_assign_scalar(M & m,const T & t,row_major_tag)
```

AST · строки 260–283

```
261 Операция — typedef F<typename M::iterator2::reference, T> functor_type;
262 Операция — typedef typename M::difference_type difference_type;
263 Объявляет — difference_type size1 (m.size1 ());
264 Объявляет — difference_type size2 (m.size2 ());
265 Объявляет — typename M::iterator1 it1 (m.begin1 ());
266 Вызывает BOOST_UBLAS_CHECK (size2 == 0 || m.end1 () - it1 == size1, bad_size ())
267 Цикл с условием — while (-- size1 >= 0)
268   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
269     Объявляет — typename M::iterator2 it2 (it1.begin ());
270     Ветка препроцессора — #else
271       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
273   Вызывает BOOST_UBLAS_CHECK (it1.end () - it2 == size2, bad_size ())
274   Объявляет — difference_type temp_size2 (size2);
275   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
276     Цикл с условием — while (-- temp_size2 >= 0)
277       Операция — functor_type::apply (*it2, t), ++ it2
278     Ветка препроцессора — #else
279       Вызывает DD (temp_size2, 4, r, (functor_type::apply (*it2, t), ++ it2))
281   Операция — ++ it1
```

<a id="sym-1708578"></a>

## boost::numeric::ublas::iterating_matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 287 · function

```
void boost::numeric::ublas::iterating_matrix_assign_scalar(M & m,const T & t,column_major_tag)
```

AST · строки 287–310

```
288 Операция — typedef F<typename M::iterator1::reference, T> functor_type;
289 Операция — typedef typename M::difference_type difference_type;
290 Объявляет — difference_type size2 (m.size2 ());
291 Объявляет — difference_type size1 (m.size1 ());
292 Объявляет — typename M::iterator2 it2 (m.begin2 ());
293 Вызывает BOOST_UBLAS_CHECK (size1 == 0 || m.end2 () - it2 == size2, bad_size ())
294 Цикл с условием — while (-- size2 >= 0)
295   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
296     Объявляет — typename M::iterator1 it1 (it2.begin ());
297     Ветка препроцессора — #else
298       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
300   Вызывает BOOST_UBLAS_CHECK (it2.end () - it1 == size1, bad_size ())
301   Объявляет — difference_type temp_size1 (size1);
302   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
303     Цикл с условием — while (-- temp_size1 >= 0)
304       Операция — functor_type::apply (*it1, t), ++ it1
305     Ветка препроцессора — #else
306       Вызывает DD (temp_size1, 4, r, (functor_type::apply (*it1, t), ++ it1))
308   Операция — ++ it2
```

<a id="sym-1708579"></a>

## boost::numeric::ublas::indexing_matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 314 · function

```
void boost::numeric::ublas::indexing_matrix_assign_scalar(M & m,const T & t,row_major_tag)
```

AST · строки 314–328

```
315 Операция — typedef F<typename M::reference, T> functor_type;
316 Операция — typedef typename M::size_type size_type;
317 Объявляет — size_type size1 (m.size1 ());
318 Объявляет — size_type size2 (m.size2 ());
319 Цикл — for (size_type i = 0; i < size1; ++ i)
320   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
321     Цикл — for (size_type j = 0; j < size2; ++ j)
322       Вызывает functor_type::apply (m (i, j), t)
323     Ветка препроцессора — #else
324       Объявляет — size_type j (0);
325       Вызывает DD (size2, 4, r, (functor_type::apply (m (i, j), t), ++ j))
```

<a id="sym-1708580"></a>

## boost::numeric::ublas::indexing_matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 332 · function

```
void boost::numeric::ublas::indexing_matrix_assign_scalar(M & m,const T & t,column_major_tag)
```

AST · строки 332–346

```
333 Операция — typedef F<typename M::reference, T> functor_type;
334 Операция — typedef typename M::size_type size_type;
335 Объявляет — size_type size2 (m.size2 ());
336 Объявляет — size_type size1 (m.size1 ());
337 Цикл — for (size_type j = 0; j < size2; ++ j)
338   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
339     Цикл — for (size_type i = 0; i < size1; ++ i)
340       Вызывает functor_type::apply (m (i, j), t)
341     Ветка препроцессора — #else
342       Объявляет — size_type i (0);
343       Вызывает DD (size1, 4, r, (functor_type::apply (m (i, j), t), ++ i))
```

<a id="sym-1708581"></a>

## boost::numeric::ublas::matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 351 · function

```
void boost::numeric::ublas::matrix_assign_scalar(M & m,const T & t,dense_proxy_tag,C)
```

AST · строки 351–367

```
352 Операция — typedef C orientation_category;
353 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
354   Вызывает indexing_matrix_assign_scalar<F> (m, t, orientation_category ())
355   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
356     Вызывает iterating_matrix_assign_scalar<F> (m, t, orientation_category ())
357     Ветка препроцессора — #else
358       Операция — typedef typename M::size_type size_type;
359       Объявляет — size_type size1 (m.size1 ());
360       Объявляет — size_type size2 (m.size2 ());
361       Если (size1 >= BOOST_UBLAS_ITERATOR_THRESHOLD && size2 >= BOOST_UBLAS_ITERATOR_THRESHOLD)
363         Вызывает iterating_matrix_assign_scalar<F> (m, t, orientation_category ())
364       Иначе
365         Вызывает indexing_matrix_assign_scalar<F> (m, t, orientation_category ())
```

<a id="sym-1708582"></a>

## boost::numeric::ublas::matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 371 · function

```
void boost::numeric::ublas::matrix_assign_scalar(M & m,const T & t,packed_proxy_tag,row_major_tag)
```

AST · строки 371–388

```
372 Операция — typedef F<typename M::iterator2::reference, T> functor_type;
373 Операция — typedef typename M::difference_type difference_type;
374 Объявляет — typename M::iterator1 it1 (m.begin1 ());
375 Объявляет — difference_type size1 (m.end1 () - it1);
376 Цикл с условием — while (-- size1 >= 0)
377   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
378     Объявляет — typename M::iterator2 it2 (it1.begin ());
379     Объявляет — difference_type size2 (it1.end () - it2);
380     Ветка препроцессора — #else
381       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
382       Объявляет — difference_type size2 (end (it1, iterator1_tag ()) - it2);
384   Цикл с условием — while (-- size2 >= 0)
385     Операция — functor_type::apply (*it2, t), ++ it2
386   Операция — ++ it1
```

<a id="sym-1708583"></a>

## boost::numeric::ublas::matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 392 · function

```
void boost::numeric::ublas::matrix_assign_scalar(M & m,const T & t,packed_proxy_tag,column_major_tag)
```

AST · строки 392–409

```
393 Операция — typedef F<typename M::iterator1::reference, T> functor_type;
394 Операция — typedef typename M::difference_type difference_type;
395 Объявляет — typename M::iterator2 it2 (m.begin2 ());
396 Объявляет — difference_type size2 (m.end2 () - it2);
397 Цикл с условием — while (-- size2 >= 0)
398   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
399     Объявляет — typename M::iterator1 it1 (it2.begin ());
400     Объявляет — difference_type size1 (it2.end () - it1);
401     Ветка препроцессора — #else
402       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
403       Объявляет — difference_type size1 (end (it2, iterator2_tag ()) - it1);
405   Цикл с условием — while (-- size1 >= 0)
406     Операция — functor_type::apply (*it1, t), ++ it1
407   Операция — ++ it2
```

<a id="sym-1708584"></a>

## boost::numeric::ublas::matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 413 · function

```
void boost::numeric::ublas::matrix_assign_scalar(M & m,const T & t,sparse_proxy_tag,row_major_tag)
```

AST · строки 413–429

```
414 Операция — typedef F<typename M::iterator2::reference, T> functor_type;
415 Объявляет — typename M::iterator1 it1 (m.begin1 ());
416 Объявляет — typename M::iterator1 it1_end (m.end1 ());
417 Цикл с условием — while (it1 != it1_end)
418   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
419     Объявляет — typename M::iterator2 it2 (it1.begin ());
420     Объявляет — typename M::iterator2 it2_end (it1.end ());
421     Ветка препроцессора — #else
422       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
423       Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
425   Цикл с условием — while (it2 != it2_end)
426     Операция — functor_type::apply (*it2, t), ++ it2
427   Операция — ++ it1
```

<a id="sym-1708585"></a>

## boost::numeric::ublas::matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 433 · function

```
void boost::numeric::ublas::matrix_assign_scalar(M & m,const T & t,sparse_proxy_tag,column_major_tag)
```

AST · строки 433–449

```
434 Операция — typedef F<typename M::iterator1::reference, T> functor_type;
435 Объявляет — typename M::iterator2 it2 (m.begin2 ());
436 Объявляет — typename M::iterator2 it2_end (m.end2 ());
437 Цикл с условием — while (it2 != it2_end)
438   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
439     Объявляет — typename M::iterator1 it1 (it2.begin ());
440     Объявляет — typename M::iterator1 it1_end (it2.end ());
441     Ветка препроцессора — #else
442       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
443       Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
445   Цикл с условием — while (it1 != it1_end)
446     Операция — functor_type::apply (*it1, t), ++ it1
447   Операция — ++ it2
```

<a id="sym-1708586"></a>

## boost::numeric::ublas::matrix_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 454 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_assign_scalar(M & m,const T & t)
```

AST · строки 454–458

```
455 Операция — typedef typename M::storage_category storage_category;
456 Операция — typedef typename M::orientation_category orientation_category;
457 Вызывает matrix_assign_scalar<F> (m, t, storage_category (), orientation_category ())
```

<a id="sym-1708587"></a>

## boost::numeric::ublas::iterating_matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 517 · function

```
void boost::numeric::ublas::iterating_matrix_assign(M & m,const matrix_expression<E> & e,row_major_tag)
```

AST · строки 517–545

```
518 Операция — typedef F<typename M::iterator2::reference, typename E::value_type> functor_type;
519 Операция — typedef typename M::difference_type difference_type;
520 Объявляет — difference_type size1 (BOOST_UBLAS_SAME (m.size1 (), e ().size1 ()));
521 Объявляет — difference_type size2 (BOOST_UBLAS_SAME (m.size2 (), e ().size2 ()));
522 Объявляет — typename M::iterator1 it1 (m.begin1 ());
523 Вызывает BOOST_UBLAS_CHECK (size2 == 0 || m.end1 () - it1 == size1, bad_size ())
524 Объявляет — typename E::const_iterator1 it1e (e ().begin1 ());
525 Вызывает BOOST_UBLAS_CHECK (size2 == 0 || e ().end1 () - it1e == size1, bad_size ())
526 Цикл с условием — while (-- size1 >= 0)
527   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
528     Объявляет — typename M::iterator2 it2 (it1.begin ());
529     Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
530     Ветка препроцессора — #else
531       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
532       Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
534   Вызывает BOOST_UBLAS_CHECK (it1.end () - it2 == size2, bad_size ())
535   Вызывает BOOST_UBLAS_CHECK (it1e.end () - it2e == size2, bad_size ())
536   Объявляет — difference_type temp_size2 (size2);
537   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
538     Цикл с условием — while (-- temp_size2 >= 0)
539       Операция — functor_type::apply (*it2, *it2e), ++ it2, ++ it2e
540     Ветка препроцессора — #else
541       Вызывает DD (temp_size2, 2, r, (functor_type::apply (*it2, *it2e), ++ it2, ++ it2e))
543   Операция — ++ it1, ++ it1e
```

<a id="sym-1708588"></a>

## boost::numeric::ublas::iterating_matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 549 · function

```
void boost::numeric::ublas::iterating_matrix_assign(M & m,const matrix_expression<E> & e,column_major_tag)
```

AST · строки 549–577

```
550 Операция — typedef F<typename M::iterator1::reference, typename E::value_type> functor_type;
551 Операция — typedef typename M::difference_type difference_type;
552 Объявляет — difference_type size2 (BOOST_UBLAS_SAME (m.size2 (), e ().size2 ()));
553 Объявляет — difference_type size1 (BOOST_UBLAS_SAME (m.size1 (), e ().size1 ()));
554 Объявляет — typename M::iterator2 it2 (m.begin2 ());
555 Вызывает BOOST_UBLAS_CHECK (size1 == 0 || m.end2 () - it2 == size2, bad_size ())
556 Объявляет — typename E::const_iterator2 it2e (e ().begin2 ());
557 Вызывает BOOST_UBLAS_CHECK (size1 == 0 || e ().end2 () - it2e == size2, bad_size ())
558 Цикл с условием — while (-- size2 >= 0)
559   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
560     Объявляет — typename M::iterator1 it1 (it2.begin ());
561     Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
562     Ветка препроцессора — #else
563       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
564       Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
566   Вызывает BOOST_UBLAS_CHECK (it2.end () - it1 == size1, bad_size ())
567   Вызывает BOOST_UBLAS_CHECK (it2e.end () - it1e == size1, bad_size ())
568   Объявляет — difference_type temp_size1 (size1);
569   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
570     Цикл с условием — while (-- temp_size1 >= 0)
571       Операция — functor_type::apply (*it1, *it1e), ++ it1, ++ it1e
572     Ветка препроцессора — #else
573       Вызывает DD (temp_size1, 2, r, (functor_type::apply (*it1, *it1e), ++ it1, ++ it1e))
575   Операция — ++ it2, ++ it2e
```

<a id="sym-1708589"></a>

## boost::numeric::ublas::indexing_matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 581 · function

```
void boost::numeric::ublas::indexing_matrix_assign(M & m,const matrix_expression<E> & e,row_major_tag)
```

AST · строки 581–595

```
582 Операция — typedef F<typename M::reference, typename E::value_type> functor_type;
583 Операция — typedef typename M::size_type size_type;
584 Объявляет — size_type size1 (BOOST_UBLAS_SAME (m.size1 (), e ().size1 ()));
585 Объявляет — size_type size2 (BOOST_UBLAS_SAME (m.size2 (), e ().size2 ()));
586 Цикл — for (size_type i = 0; i < size1; ++ i)
587   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
588     Цикл — for (size_type j = 0; j < size2; ++ j)
589       Вызывает functor_type::apply (m (i, j), e () (i, j))
590     Ветка препроцессора — #else
591       Объявляет — size_type j (0);
592       Вызывает DD (size2, 2, r, (functor_type::apply (m (i, j), e () (i, j)), ++ j))
```

<a id="sym-1708590"></a>

## boost::numeric::ublas::indexing_matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 599 · function

```
void boost::numeric::ublas::indexing_matrix_assign(M & m,const matrix_expression<E> & e,column_major_tag)
```

AST · строки 599–613

```
600 Операция — typedef F<typename M::reference, typename E::value_type> functor_type;
601 Операция — typedef typename M::size_type size_type;
602 Объявляет — size_type size2 (BOOST_UBLAS_SAME (m.size2 (), e ().size2 ()));
603 Объявляет — size_type size1 (BOOST_UBLAS_SAME (m.size1 (), e ().size1 ()));
604 Цикл — for (size_type j = 0; j < size2; ++ j)
605   Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
606     Цикл — for (size_type i = 0; i < size1; ++ i)
607       Вызывает functor_type::apply (m (i, j), e () (i, j))
608     Ветка препроцессора — #else
609       Объявляет — size_type i (0);
610       Вызывает DD (size1, 2, r, (functor_type::apply (m (i, j), e () (i, j)), ++ i))
```

<a id="sym-1708591"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 618 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,dense_proxy_tag,C)
```

AST · строки 618–635

```
620 Операция — typedef C orientation_category;
621 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
622   Вызывает indexing_matrix_assign<F> (m, e, orientation_category ())
623   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
624     Вызывает iterating_matrix_assign<F> (m, e, orientation_category ())
625     Ветка препроцессора — #else
626       Операция — typedef typename M::difference_type difference_type;
627       Объявляет — size_type size1 (BOOST_UBLAS_SAME (m.size1 (), e ().size1 ()));
628       Объявляет — size_type size2 (BOOST_UBLAS_SAME (m.size2 (), e ().size2 ()));
629       Если (size1 >= BOOST_UBLAS_ITERATOR_THRESHOLD && size2 >= BOOST_UBLAS_ITERATOR_THRESHOLD)
631         Вызывает iterating_matrix_assign<F> (m, e, orientation_category ())
632       Иначе
633         Вызывает indexing_matrix_assign<F> (m, e, orientation_category ())
```

<a id="sym-1708592"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 639 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,packed_proxy_tag,row_major_tag)
```

AST · строки 639–799

```
640 Операция — typedef typename matrix_traits<E>::value_type expr_value_type;
641 Операция — typedef F<typename M::iterator2::reference, expr_value_type> functor_type;
643 Операция — typedef typename M::difference_type difference_type;
645 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
646 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
648 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
649   Операция — typedef typename M::value_type value_type;
650   Объявляет — matrix<value_type, row_major> cm (m.size1 (), m.size2 ());
651   Вызывает indexing_matrix_assign<scalar_assign> (cm, m, row_major_tag ())
652   Вызывает indexing_matrix_assign<F> (cm, e, row_major_tag ())
654 Объявляет — typename M::iterator1 it1 (m.begin1 ());
655 Объявляет — typename M::iterator1 it1_end (m.end1 ());
656 Объявляет — typename E::const_iterator1 it1e (e ().begin1 ());
657 Объявляет — typename E::const_iterator1 it1e_end (e ().end1 ());
658 Объявляет — difference_type it1_size (it1_end - it1);
659 Объявляет — difference_type it1e_size (it1e_end - it1e);
660 Объявляет — difference_type diff1 (0);
661 Если (it1_size > 0 && it1e_size > 0)
662   Записывает в diff1 значение it1.index1 () - it1e.index1 ()
663 Если (diff1 != 0)
664   Объявляет — difference_type size1 = (std::min) (diff1, it1e_size);
665   Если (size1 > 0)
666     Обновляет it1e операцией += с size1
667     Обновляет it1e_size операцией -= с size1
668     Обновляет diff1 операцией -= с size1
670   Записывает в size1 значение (std::min) (- diff1, it1_size)
671   Если (size1 > 0)
672     Обновляет it1_size операцией -= с size1
674     Ветка препроцессора — #ifdef _MSC_VER
675       Операция — #pragma warning(push)
676       Операция — #pragma warning(disable: 4127)
678     Если (!functor_type::computed)
679       Ветка препроцессора — #ifdef _MSC_VER
680         Операция — #pragma warning(pop)
682       Цикл с условием — while (-- size1 >= 0)
683         Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
684           Объявляет — typename M::iterator2 it2 (it1.begin ());
685           Объявляет — typename M::iterator2 it2_end (it1.end ());
686           Ветка препроцессора — #else
687             Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
688             Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
690         Объявляет — difference_type size2 (it2_end - it2);
691         Цикл с условием — while (-- size2 >= 0)
692           Операция — functor_type::apply (*it2, expr_value_type/*zero*/()), ++ it2
693         Операция — ++ it1
695     Иначе
696       Обновляет it1 операцией += с size1
698     Обновляет diff1 операцией += с size1
701 Объявляет — difference_type size1 ((std::min) (it1_size, it1e_size));
702 Обновляет it1_size операцией -= с size1
703 Обновляет it1e_size операцией -= с size1
704 Цикл с условием — while (-- size1 >= 0)
705   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
706     Объявляет — typename M::iterator2 it2 (it1.begin ());
707     Объявляет — typename M::iterator2 it2_end (it1.end ());
708     Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
709     Объявляет — typename E::const_iterator2 it2e_end (it1e.end ());
710     Ветка препроцессора — #else
711       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
712       Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
713       Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
714       Объявляет — typename E::const_iterator2 it2e_end (end (it1e, iterator1_tag ()));
716   Объявляет — difference_type it2_size (it2_end - it2);
717   Объявляет — difference_type it2e_size (it2e_end - it2e);
718   Объявляет — difference_type diff2 (0);
719   Если (it2_size > 0 && it2e_size > 0)
720     Записывает в diff2 значение it2.index2 () - it2e.index2 ()
721     Объявляет — difference_type size2 = (std::min) (diff2, it2e_size);
722     Если (size2 > 0)
723       Обновляет it2e операцией += с size2
724       Обновляет it2e_size операцией -= с size2
725       Обновляет diff2 операцией -= с size2
727     Записывает в size2 значение (std::min) (- diff2, it2_size)
728     Если (size2 > 0)
729       Обновляет it2_size операцией -= с size2
731       Ветка препроцессора — #ifdef _MSC_VER
732         Операция — #pragma warning(push)
733         Операция — #pragma warning(disable: 4127)
735       Если (!functor_type::computed)
736         Ветка препроцессора — #ifdef _MSC_VER
737           Операция — #pragma warning(pop)
739         Цикл с условием — while (-- size2 >= 0) // zeroing
740           Операция — functor_type::apply (*it2, expr_value_type/*zero*/()), ++ it2
741       Иначе
742         Обновляет it2 операцией += с size2
744       Обновляет diff2 операцией += с size2
747   Объявляет — difference_type size2 ((std::min) (it2_size, it2e_size));
748   Обновляет it2_size операцией -= с size2
749   Обновляет it2e_size операцией -= с size2
750   Цикл с условием — while (-- size2 >= 0)
751     Операция — functor_type::apply (*it2, *it2e), ++ it2, ++ it2e
752   Записывает в size2 значение it2_size
754   Ветка препроцессора — #ifdef _MSC_VER
755     Операция — #pragma warning(push)
756     Операция — #pragma warning(disable: 4127)
758   Если (!functor_type::computed)
759     Ветка препроцессора — #ifdef _MSC_VER
760       Операция — #pragma warning(pop)
762     Цикл с условием — while (-- size2 >= 0) // zeroing
763       Операция — functor_type::apply (*it2, expr_value_type/*zero*/()), ++ it2
764   Иначе
765     Обновляет it2 операцией += с size2
767   Операция — ++ it1, ++ it1e
769 Записывает в size1 значение it1_size
771 Ветка препроцессора — #ifdef _MSC_VER
772   Операция — #pragma warning(push)
773   Операция — #pragma warning(disable: 4127)
775 Если (!functor_type::computed)
776   Ветка препроцессора — #ifdef _MSC_VER
777     Операция — #pragma warning(pop)
779   Цикл с условием — while (-- size1 >= 0)
780     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
781       Объявляет — typename M::iterator2 it2 (it1.begin ());
782       Объявляет — typename M::iterator2 it2_end (it1.end ());
783       Ветка препроцессора — #else
784         Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
785         Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
787     Объявляет — difference_type size2 (it2_end - it2);
788     Цикл с условием — while (-- size2 >= 0)
789       Операция — functor_type::apply (*it2, expr_value_type/*zero*/()), ++ it2
790     Операция — ++ it1
792 Иначе
793   Обновляет it1 операцией += с size1
795 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
796   Если (! disable_type_check<bool>::value)
797     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (m, cm), external_logic ())
```

<a id="sym-1708593"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 803 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,packed_proxy_tag,column_major_tag)
```

AST · строки 803–964

```
804 Операция — typedef typename matrix_traits<E>::value_type expr_value_type;
805 Операция — typedef F<typename M::iterator1::reference, expr_value_type> functor_type;
807 Операция — typedef typename M::difference_type difference_type;
809 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
810 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
812 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
813   Операция — typedef typename M::value_type value_type;
814   Объявляет — matrix<value_type, column_major> cm (m.size1 (), m.size2 ());
815   Вызывает indexing_matrix_assign<scalar_assign> (cm, m, column_major_tag ())
816   Вызывает indexing_matrix_assign<F> (cm, e, column_major_tag ())
818 Объявляет — typename M::iterator2 it2 (m.begin2 ());
819 Объявляет — typename M::iterator2 it2_end (m.end2 ());
820 Объявляет — typename E::const_iterator2 it2e (e ().begin2 ());
821 Объявляет — typename E::const_iterator2 it2e_end (e ().end2 ());
822 Объявляет — difference_type it2_size (it2_end - it2);
823 Объявляет — difference_type it2e_size (it2e_end - it2e);
824 Объявляет — difference_type diff2 (0);
825 Если (it2_size > 0 && it2e_size > 0)
826   Записывает в diff2 значение it2.index2 () - it2e.index2 ()
827 Если (diff2 != 0)
828   Объявляет — difference_type size2 = (std::min) (diff2, it2e_size);
829   Если (size2 > 0)
830     Обновляет it2e операцией += с size2
831     Обновляет it2e_size операцией -= с size2
832     Обновляет diff2 операцией -= с size2
834   Записывает в size2 значение (std::min) (- diff2, it2_size)
835   Если (size2 > 0)
836     Обновляет it2_size операцией -= с size2
838     Ветка препроцессора — #ifdef _MSC_VER
839       Операция — #pragma warning(push)
840       Операция — #pragma warning(disable: 4127)
842     Если (!functor_type::computed)
843       Ветка препроцессора — #ifdef _MSC_VER
844         Операция — #pragma warning(pop)
846       Цикл с условием — while (-- size2 >= 0)
847         Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
848           Объявляет — typename M::iterator1 it1 (it2.begin ());
849           Объявляет — typename M::iterator1 it1_end (it2.end ());
850           Ветка препроцессора — #else
851             Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
852             Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
854         Объявляет — difference_type size1 (it1_end - it1);
855         Цикл с условием — while (-- size1 >= 0)
856           Операция — functor_type::apply (*it1, expr_value_type/*zero*/()), ++ it1
857         Операция — ++ it2
859     Иначе
860       Обновляет it2 операцией += с size2
862     Обновляет diff2 операцией += с size2
865 Объявляет — difference_type size2 ((std::min) (it2_size, it2e_size));
866 Обновляет it2_size операцией -= с size2
867 Обновляет it2e_size операцией -= с size2
868 Цикл с условием — while (-- size2 >= 0)
869   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
870     Объявляет — typename M::iterator1 it1 (it2.begin ());
871     Объявляет — typename M::iterator1 it1_end (it2.end ());
872     Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
873     Объявляет — typename E::const_iterator1 it1e_end (it2e.end ());
874     Ветка препроцессора — #else
875       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
876       Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
877       Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
878       Объявляет — typename E::const_iterator1 it1e_end (end (it2e, iterator2_tag ()));
880   Объявляет — difference_type it1_size (it1_end - it1);
881   Объявляет — difference_type it1e_size (it1e_end - it1e);
882   Объявляет — difference_type diff1 (0);
883   Если (it1_size > 0 && it1e_size > 0)
884     Записывает в diff1 значение it1.index1 () - it1e.index1 ()
885     Объявляет — difference_type size1 = (std::min) (diff1, it1e_size);
886     Если (size1 > 0)
887       Обновляет it1e операцией += с size1
888       Обновляет it1e_size операцией -= с size1
889       Обновляет diff1 операцией -= с size1
891     Записывает в size1 значение (std::min) (- diff1, it1_size)
892     Если (size1 > 0)
893       Обновляет it1_size операцией -= с size1
895       Ветка препроцессора — #ifdef _MSC_VER
896         Операция — #pragma warning(push)
897         Операция — #pragma warning(disable: 4127)
899       Если (!functor_type::computed)
900         Ветка препроцессора — #ifdef _MSC_VER
901           Операция — #pragma warning(pop)
903         Цикл с условием — while (-- size1 >= 0) // zeroing
904           Операция — functor_type::apply (*it1, expr_value_type/*zero*/()), ++ it1
905       Иначе
906         Обновляет it1 операцией += с size1
908       Обновляет diff1 операцией += с size1
911   Объявляет — difference_type size1 ((std::min) (it1_size, it1e_size));
912   Обновляет it1_size операцией -= с size1
913   Обновляет it1e_size операцией -= с size1
914   Цикл с условием — while (-- size1 >= 0)
915     Операция — functor_type::apply (*it1, *it1e), ++ it1, ++ it1e
916   Записывает в size1 значение it1_size
918   Ветка препроцессора — #ifdef _MSC_VER
919     Операция — #pragma warning(push)
920     Операция — #pragma warning(disable: 4127)
922   Если (!functor_type::computed)
924     Ветка препроцессора — #ifdef _MSC_VER
925       Операция — #pragma warning(pop)
927     Цикл с условием — while (-- size1 >= 0) // zeroing
928       Операция — functor_type::apply (*it1, expr_value_type/*zero*/()), ++ it1
929   Иначе
930     Обновляет it1 операцией += с size1
932   Операция — ++ it2, ++ it2e
934 Записывает в size2 значение it2_size
936 Ветка препроцессора — #ifdef _MSC_VER
937   Операция — #pragma warning(push)
938   Операция — #pragma warning(disable: 4127)
940 Если (!functor_type::computed)
941   Ветка препроцессора — #ifdef _MSC_VER
942     Операция — #pragma warning(pop)
944   Цикл с условием — while (-- size2 >= 0)
945     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
946       Объявляет — typename M::iterator1 it1 (it2.begin ());
947       Объявляет — typename M::iterator1 it1_end (it2.end ());
948       Ветка препроцессора — #else
949         Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
950         Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
952     Объявляет — difference_type size1 (it1_end - it1);
953     Цикл с условием — while (-- size1 >= 0)
954       Операция — functor_type::apply (*it1, expr_value_type/*zero*/()), ++ it1
955     Операция — ++ it2
957 Иначе
958   Обновляет it2 операцией += с size2
960 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
961   Если (! disable_type_check<bool>::value)
962     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (m, cm), external_logic ())
```

<a id="sym-1708594"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 968 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,sparse_tag,row_major_tag)
```

AST · строки 968–1005

```
969 Операция — typedef F<typename M::iterator2::reference, typename E::value_type> functor_type;
973 Ветка препроцессора — #ifdef _MSC_VER
974   Операция — #pragma warning(push)
975   Операция — #pragma warning(disable: 4127)
977 Вызывает BOOST_STATIC_ASSERT ((!functor_type::computed))
978 Ветка препроцессора — #ifdef _MSC_VER
979   Операция — #pragma warning(pop)
981 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
982 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
983 Операция — typedef typename M::value_type value_type;
986 Вызывает m.clear ()
987 Объявляет — typename E::const_iterator1 it1e (e ().begin1 ());
988 Объявляет — typename E::const_iterator1 it1e_end (e ().end1 ());
989 Цикл с условием — while (it1e != it1e_end)
990   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
991     Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
992     Объявляет — typename E::const_iterator2 it2e_end (it1e.end ());
993     Ветка препроцессора — #else
994       Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
995       Объявляет — typename E::const_iterator2 it2e_end (end (it1e, iterator1_tag ()));
997   Цикл с условием — while (it2e != it2e_end)
998     Объявляет — value_type t (*it2e);
999     Если (t != value_type/*zero*/())
1000       Вызывает m.insert_element (it2e.index1 (), it2e.index2 (), t)
1001     Операция — ++ it2e
1003   Операция — ++ it1e
```

<a id="sym-1708595"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1009 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,sparse_tag,column_major_tag)
```

AST · строки 1009–1046

```
1010 Операция — typedef F<typename M::iterator1::reference, typename E::value_type> functor_type;
1014 Ветка препроцессора — #ifdef _MSC_VER
1015   Операция — #pragma warning(push)
1016   Операция — #pragma warning(disable: 4127)
1018 Вызывает BOOST_STATIC_ASSERT ((!functor_type::computed))
1019 Ветка препроцессора — #ifdef _MSC_VER
1020   Операция — #pragma warning(pop)
1022 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
1023 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
1024 Операция — typedef typename M::value_type value_type;
1027 Вызывает m.clear ()
1028 Объявляет — typename E::const_iterator2 it2e (e ().begin2 ());
1029 Объявляет — typename E::const_iterator2 it2e_end (e ().end2 ());
1030 Цикл с условием — while (it2e != it2e_end)
1031   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1032     Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
1033     Объявляет — typename E::const_iterator1 it1e_end (it2e.end ());
1034     Ветка препроцессора — #else
1035       Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
1036       Объявляет — typename E::const_iterator1 it1e_end (end (it2e, iterator2_tag ()));
1038   Цикл с условием — while (it1e != it1e_end)
1039     Объявляет — value_type t (*it1e);
1040     Если (t != value_type/*zero*/())
1041       Вызывает m.insert_element (it1e.index1 (), it1e.index2 (), t)
1042     Операция — ++ it1e
1044   Операция — ++ it2e
```

<a id="sym-1708596"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1050 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,sparse_proxy_tag,row_major_tag)
```

AST · строки 1050–1201

```
1051 Операция — typedef typename matrix_traits<E>::value_type expr_value_type;
1052 Операция — typedef F<typename M::iterator2::reference, expr_value_type> functor_type;
1053 Операция — typedef R conformant_restrict_type;
1054 Операция — typedef typename M::size_type size_type;
1055 Операция — typedef typename M::difference_type difference_type;
1057 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
1058 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
1060 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1061   Операция — typedef typename M::value_type value_type;
1062   Объявляет — matrix<value_type, row_major> cm (m.size1 (), m.size2 ());
1063   Вызывает indexing_matrix_assign<scalar_assign> (cm, m, row_major_tag ())
1064   Вызывает indexing_matrix_assign<F> (cm, e, row_major_tag ())
1066 Вызывает detail::make_conformant (m, e, row_major_tag (), conformant_restrict_type ())
1068 Объявляет — typename M::iterator1 it1 (m.begin1 ());
1069 Объявляет — typename M::iterator1 it1_end (m.end1 ());
1070 Объявляет — typename E::const_iterator1 it1e (e ().begin1 ());
1071 Объявляет — typename E::const_iterator1 it1e_end (e ().end1 ());
1072 Цикл с условием — while (it1 != it1_end && it1e != it1e_end)
1073   Объявляет — difference_type compare = it1.index1 () - it1e.index1 ();
1074   Если (compare == 0)
1075     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1076       Объявляет — typename M::iterator2 it2 (it1.begin ());
1077       Объявляет — typename M::iterator2 it2_end (it1.end ());
1078       Объявляет — typename E::const_iterator2 it2e (it1e.begin ());
1079       Объявляет — typename E::const_iterator2 it2e_end (it1e.end ());
1080       Ветка препроцессора — #else
1081         Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1082         Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
1083         Объявляет — typename E::const_iterator2 it2e (begin (it1e, iterator1_tag ()));
1084         Объявляет — typename E::const_iterator2 it2e_end (end (it1e, iterator1_tag ()));
1086     Если (it2 != it2_end && it2e != it2e_end)
1087       Объявляет — size_type it2_index = it2.index2 (), it2e_index = it2e.index2 ();
1088       Цикл — for (;;)
1089         Объявляет — difference_type compare2 = it2_index - it2e_index;
1090         Если (compare2 == 0)
1091           Вызывает functor_type::apply (*it2, *it2e)
1092           Операция — ++ it2, ++ it2e
1093           Если (it2 != it2_end && it2e != it2e_end)
1094             Записывает в it2_index значение it2.index2 ()
1095             Записывает в it2e_index значение it2e.index2 ()
1096           Иначе
1097             Выходит из ближайшего цикла или switch — break;
1098         Иначе
1098           Если (compare2 < 0)
1100             Ветка препроцессора — #ifdef _MSC_VER
1101               Операция — #pragma warning(push)
1102               Операция — #pragma warning(disable: 4127)
1104             Если (!functor_type::computed)
1105               Ветка препроцессора — #ifdef _MSC_VER
1106                 Операция — #pragma warning(pop)
1108               Вызывает functor_type::apply (*it2, expr_value_type/*zero*/())
1109               Операция — ++ it2
1110             Иначе
1111               Вызывает increment (it2, it2_end, - compare2)
1112             Если (it2 != it2_end)
1113               Записывает в it2_index значение it2.index2 ()
1114             Иначе
1115               Выходит из ближайшего цикла или switch — break;
1116           Иначе
1116             Если (compare2 > 0)
1117               Вызывает increment (it2e, it2e_end, compare2)
1118               Если (it2e != it2e_end)
1119                 Записывает в it2e_index значение it2e.index2 ()
1120               Иначе
1121                 Выходит из ближайшего цикла или switch — break;
1126     Ветка препроцессора — #ifdef _MSC_VER
1127       Операция — #pragma warning(push)
1128       Операция — #pragma warning(disable: 4127)
1130     Если (!functor_type::computed)
1131       Ветка препроцессора — #ifdef _MSC_VER
1132         Операция — #pragma warning(pop)
1134       Цикл с условием — while (it2 != it2_end)
1135         Вызывает functor_type::apply (*it2, expr_value_type/*zero*/())
1136         Операция — ++ it2
1138     Иначе
1139       Записывает в it2 значение it2_end
1141     Операция — ++ it1, ++ it1e
1142   Иначе
1142     Если (compare < 0)
1144       Ветка препроцессора — #ifdef _MSC_VER
1145         Операция — #pragma warning(push)
1146         Операция — #pragma warning(disable: 4127)
1148       Если (!functor_type::computed)
1149         Ветка препроцессора — #ifdef _MSC_VER
1150           Операция — #pragma warning(pop)
1152         Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1153           Объявляет — typename M::iterator2 it2 (it1.begin ());
1154           Объявляет — typename M::iterator2 it2_end (it1.end ());
1155           Ветка препроцессора — #else
1156             Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1157             Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
1159         Цикл с условием — while (it2 != it2_end)
1160           Вызывает functor_type::apply (*it2, expr_value_type/*zero*/())
1161           Операция — ++ it2
1163         Операция — ++ it1
1164       Иначе
1165         Вызывает increment (it1, it1_end, - compare)
1167     Иначе
1167       Если (compare > 0)
1168         Вызывает increment (it1e, it1e_end, compare)
1172 Ветка препроцессора — #ifdef _MSC_VER
1173   Операция — #pragma warning(push)
1174   Операция — #pragma warning(disable: 4127)
1176 Если (!functor_type::computed)
1177   Ветка препроцессора — #ifdef _MSC_VER
1178     Операция — #pragma warning(pop)
1180   Цикл с условием — while (it1 != it1_end)
1181     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1182       Объявляет — typename M::iterator2 it2 (it1.begin ());
1183       Объявляет — typename M::iterator2 it2_end (it1.end ());
1184       Ветка препроцессора — #else
1185         Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1186         Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
1188     Цикл с условием — while (it2 != it2_end)
1189       Вызывает functor_type::apply (*it2, expr_value_type/*zero*/())
1190       Операция — ++ it2
1192     Операция — ++ it1
1194 Иначе
1195   Записывает в it1 значение it1_end
1197 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1198   Если (! disable_type_check<bool>::value)
1199     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (m, cm), external_logic ())
```

<a id="sym-1708597"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1205 · function

```
void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e,sparse_proxy_tag,column_major_tag)
```

AST · строки 1205–1356

```
1206 Операция — typedef typename matrix_traits<E>::value_type expr_value_type;
1207 Операция — typedef F<typename M::iterator1::reference, expr_value_type> functor_type;
1208 Операция — typedef R conformant_restrict_type;
1209 Операция — typedef typename M::size_type size_type;
1210 Операция — typedef typename M::difference_type difference_type;
1212 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
1213 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
1215 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1216   Операция — typedef typename M::value_type value_type;
1217   Объявляет — matrix<value_type, column_major> cm (m.size1 (), m.size2 ());
1218   Вызывает indexing_matrix_assign<scalar_assign> (cm, m, column_major_tag ())
1219   Вызывает indexing_matrix_assign<F> (cm, e, column_major_tag ())
1221 Вызывает detail::make_conformant (m, e, column_major_tag (), conformant_restrict_type ())
1223 Объявляет — typename M::iterator2 it2 (m.begin2 ());
1224 Объявляет — typename M::iterator2 it2_end (m.end2 ());
1225 Объявляет — typename E::const_iterator2 it2e (e ().begin2 ());
1226 Объявляет — typename E::const_iterator2 it2e_end (e ().end2 ());
1227 Цикл с условием — while (it2 != it2_end && it2e != it2e_end)
1228   Объявляет — difference_type compare = it2.index2 () - it2e.index2 ();
1229   Если (compare == 0)
1230     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1231       Объявляет — typename M::iterator1 it1 (it2.begin ());
1232       Объявляет — typename M::iterator1 it1_end (it2.end ());
1233       Объявляет — typename E::const_iterator1 it1e (it2e.begin ());
1234       Объявляет — typename E::const_iterator1 it1e_end (it2e.end ());
1235       Ветка препроцессора — #else
1236         Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1237         Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
1238         Объявляет — typename E::const_iterator1 it1e (begin (it2e, iterator2_tag ()));
1239         Объявляет — typename E::const_iterator1 it1e_end (end (it2e, iterator2_tag ()));
1241     Если (it1 != it1_end && it1e != it1e_end)
1242       Объявляет — size_type it1_index = it1.index1 (), it1e_index = it1e.index1 ();
1243       Цикл — for (;;)
1244         Объявляет — difference_type compare2 = it1_index - it1e_index;
1245         Если (compare2 == 0)
1246           Вызывает functor_type::apply (*it1, *it1e)
1247           Операция — ++ it1, ++ it1e
1248           Если (it1 != it1_end && it1e != it1e_end)
1249             Записывает в it1_index значение it1.index1 ()
1250             Записывает в it1e_index значение it1e.index1 ()
1251           Иначе
1252             Выходит из ближайшего цикла или switch — break;
1253         Иначе
1253           Если (compare2 < 0)
1255             Ветка препроцессора — #ifdef _MSC_VER
1256               Операция — #pragma warning(push)
1257               Операция — #pragma warning(disable: 4127)
1259             Если (!functor_type::computed)
1260               Ветка препроцессора — #ifdef _MSC_VER
1261                 Операция — #pragma warning(pop)
1263               Вызывает functor_type::apply (*it1, expr_value_type/*zero*/())
1264               Операция — ++ it1
1265             Иначе
1266               Вызывает increment (it1, it1_end, - compare2)
1267             Если (it1 != it1_end)
1268               Записывает в it1_index значение it1.index1 ()
1269             Иначе
1270               Выходит из ближайшего цикла или switch — break;
1271           Иначе
1271             Если (compare2 > 0)
1272               Вызывает increment (it1e, it1e_end, compare2)
1273               Если (it1e != it1e_end)
1274                 Записывает в it1e_index значение it1e.index1 ()
1275               Иначе
1276                 Выходит из ближайшего цикла или switch — break;
1281     Ветка препроцессора — #ifdef _MSC_VER
1282       Операция — #pragma warning(push)
1283       Операция — #pragma warning(disable: 4127)
1285     Если (!functor_type::computed)
1286       Ветка препроцессора — #ifdef _MSC_VER
1287         Операция — #pragma warning(pop)
1289       Цикл с условием — while (it1 != it1_end)
1290         Вызывает functor_type::apply (*it1, expr_value_type/*zero*/())
1291         Операция — ++ it1
1293     Иначе
1294       Записывает в it1 значение it1_end
1296     Операция — ++ it2, ++ it2e
1297   Иначе
1297     Если (compare < 0)
1299       Ветка препроцессора — #ifdef _MSC_VER
1300         Операция — #pragma warning(push)
1301         Операция — #pragma warning(disable: 4127)
1303       Если (!functor_type::computed)
1304         Ветка препроцессора — #ifdef _MSC_VER
1305           Операция — #pragma warning(pop)
1307         Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1308           Объявляет — typename M::iterator1 it1 (it2.begin ());
1309           Объявляет — typename M::iterator1 it1_end (it2.end ());
1310           Ветка препроцессора — #else
1311             Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1312             Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
1314         Цикл с условием — while (it1 != it1_end)
1315           Вызывает functor_type::apply (*it1, expr_value_type/*zero*/())
1316           Операция — ++ it1
1318         Операция — ++ it2
1319       Иначе
1320         Вызывает increment (it2, it2_end, - compare)
1322     Иначе
1322       Если (compare > 0)
1323         Вызывает increment (it2e, it2e_end, compare)
1327 Ветка препроцессора — #ifdef _MSC_VER
1328   Операция — #pragma warning(push)
1329   Операция — #pragma warning(disable: 4127)
1331 Если (!functor_type::computed)
1332   Ветка препроцессора — #ifdef _MSC_VER
1333     Операция — #pragma warning(pop)
1335   Цикл с условием — while (it2 != it2_end)
1336     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1337       Объявляет — typename M::iterator1 it1 (it2.begin ());
1338       Объявляет — typename M::iterator1 it1_end (it2.end ());
1339       Ветка препроцессора — #else
1340         Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1341         Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
1343     Цикл с условием — while (it1 != it1_end)
1344       Вызывает functor_type::apply (*it1, expr_value_type/*zero*/())
1345       Операция — ++ it1
1347     Операция — ++ it2
1349 Иначе
1350   Записывает в it2 значение it2_end
1352 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1353   Если (! disable_type_check<bool>::value)
1354     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (m, cm), external_logic ())
```

<a id="sym-1708598"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1361 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e)
```

AST · строки 1361–1372

```
1362 Операция — typedef typename matrix_assign_traits<typename M::storage_category, F<typename M::reference, typename E::value_type>::computed, typename E::const_iterator1::iterator_category, typename E::const_iterator2::iterator_category>::storage_category storage_category;
1367 Операция — typedef typename boost::mpl::if_<boost::is_same<typename M::orientation_category, unknown_orientation_tag>, typename E::orientation_category , typename M::orientation_category >::type orientation_category;
1370 Операция — typedef basic_full<typename M::size_type> unrestricted;
1371 Вызывает matrix_assign<F, unrestricted> (m, e, storage_category (), orientation_category ())
```

<a id="sym-1708599"></a>

## boost::numeric::ublas::matrix_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1375 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_assign(M & m,const matrix_expression<E> & e)
```

AST · строки 1375–1386

```
1376 Операция — typedef R conformant_restrict_type;
1377 Операция — typedef typename matrix_assign_traits<typename M::storage_category, F<typename M::reference, typename E::value_type>::computed, typename E::const_iterator1::iterator_category, typename E::const_iterator2::iterator_category>::storage_category storage_category;
1382 Операция — typedef typename boost::mpl::if_<boost::is_same<typename M::orientation_category, unknown_orientation_tag>, typename E::orientation_category , typename M::orientation_category >::type orientation_category;
1385 Вызывает matrix_assign<F, conformant_restrict_type> (m, e, storage_category (), orientation_category ())
```

<a id="sym-1708600"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1406 · function

```
void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e,dense_proxy_tag,row_major_tag)
```

AST с фрагментами · строки 1406–1428

```
1407 Операция — typedef F<typename M::iterator2::reference, typename E::reference> functor_type;
1410 Операция — typedef typename M::difference_type difference_type;
1411 Объявляет — typename M::iterator1 it1 (m.begin1 ());
1412 Объявляет — typename E::iterator1 it1e (e ().begin1 ());
1413 Объявляет — difference_type size1 (BOOST_UBLAS_SAME (m.size1 (), typename M::size_type (e ().end1 () - it1e)));
1414 Цикл с условием — while (-- size1 >= 0)
1415   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1416     Объявляет — typename M::iterator2 it2 (it1.begin ());
1417     Объявляет — typename E::iterator2 it2e (it1e.begin ());
1418     Объявляет — difference_type size2 (BOOST_UBLAS_SAME (m.size2 (), typename M::size_type (it1e.end () - it2e)));
1419     Ветка препроцессора — #else
1420       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1421       Объявляет — typename E::iterator2 it2e (begin (it1e, iterator1_tag ()));
1422       Объявляет — difference_type size2 (BOOST_UBLAS_SAME (m.size2 (), typename M::size_type (end (it1e, iterator1_tag ()) - it2e)));
1424   Цикл с условием — while (-- size2 >= 0)
1425     Операция — functor_type::apply (*it2, *it2e), ++ it2, ++ it2e
1426   Операция — ++ it1, ++ it1e
```

<a id="sym-1708601"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1432 · function

```
void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e,dense_proxy_tag,column_major_tag)
```

AST с фрагментами · строки 1432–1454

```
1433 Операция — typedef F<typename M::iterator1::reference, typename E::reference> functor_type;
1436 Операция — typedef typename M::difference_type difference_type;
1437 Объявляет — typename M::iterator2 it2 (m.begin2 ());
1438 Объявляет — typename E::iterator2 it2e (e ().begin2 ());
1439 Объявляет — difference_type size2 (BOOST_UBLAS_SAME (m.size2 (), typename M::size_type (e ().end2 () - it2e)));
1440 Цикл с условием — while (-- size2 >= 0)
1441   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1442     Объявляет — typename M::iterator1 it1 (it2.begin ());
1443     Объявляет — typename E::iterator1 it1e (it2e.begin ());
1444     Объявляет — difference_type size1 (BOOST_UBLAS_SAME (m.size1 (), typename M::size_type (it2e.end () - it1e)));
1445     Ветка препроцессора — #else
1446       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1447       Объявляет — typename E::iterator1 it1e (begin (it2e, iterator2_tag ()));
1448       Объявляет — difference_type size1 (BOOST_UBLAS_SAME (m.size1 (), typename M::size_type (end (it2e, iterator2_tag ()) - it1e)));
1450   Цикл с условием — while (-- size1 >= 0)
1451     Операция — functor_type::apply (*it1, *it1e), ++ it1, ++ it1e
1452   Операция — ++ it2, ++ it2e
```

<a id="sym-1708602"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1458 · function

```
void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e,packed_proxy_tag,row_major_tag)
```

AST · строки 1458–1479

```
1459 Операция — typedef F<typename M::iterator2::reference, typename E::reference> functor_type;
1461 Операция — typedef typename M::difference_type difference_type;
1462 Объявляет — typename M::iterator1 it1 (m.begin1 ());
1463 Объявляет — typename E::iterator1 it1e (e ().begin1 ());
1464 Объявляет — difference_type size1 (BOOST_UBLAS_SAME (m.end1 () - it1, e ().end1 () - it1e));
1465 Цикл с условием — while (-- size1 >= 0)
1466   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1467     Объявляет — typename M::iterator2 it2 (it1.begin ());
1468     Объявляет — typename E::iterator2 it2e (it1e.begin ());
1469     Объявляет — difference_type size2 (BOOST_UBLAS_SAME (it1.end () - it2, it1e.end () - it2e));
1470     Ветка препроцессора — #else
1471       Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1472       Объявляет — typename E::iterator2 it2e (begin (it1e, iterator1_tag ()));
1473       Объявляет — difference_type size2 (BOOST_UBLAS_SAME (end (it1, iterator1_tag ()) - it2, end (it1e, iterator1_tag ()) - it2e));
1475   Цикл с условием — while (-- size2 >= 0)
1476     Операция — functor_type::apply (*it2, *it2e), ++ it2, ++ it2e
1477   Операция — ++ it1, ++ it1e
```

<a id="sym-1708603"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1483 · function

```
void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e,packed_proxy_tag,column_major_tag)
```

AST · строки 1483–1504

```
1484 Операция — typedef F<typename M::iterator1::reference, typename E::reference> functor_type;
1486 Операция — typedef typename M::difference_type difference_type;
1487 Объявляет — typename M::iterator2 it2 (m.begin2 ());
1488 Объявляет — typename E::iterator2 it2e (e ().begin2 ());
1489 Объявляет — difference_type size2 (BOOST_UBLAS_SAME (m.end2 () - it2, e ().end2 () - it2e));
1490 Цикл с условием — while (-- size2 >= 0)
1491   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1492     Объявляет — typename M::iterator1 it1 (it2.begin ());
1493     Объявляет — typename E::iterator1 it1e (it2e.begin ());
1494     Объявляет — difference_type size1 (BOOST_UBLAS_SAME (it2.end () - it1, it2e.end () - it1e));
1495     Ветка препроцессора — #else
1496       Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1497       Объявляет — typename E::iterator1 it1e (begin (it2e, iterator2_tag ()));
1498       Объявляет — difference_type size1 (BOOST_UBLAS_SAME (end (it2, iterator2_tag ()) - it1, end (it2e, iterator2_tag ()) - it1e));
1500   Цикл с условием — while (-- size1 >= 0)
1501     Операция — functor_type::apply (*it1, *it1e), ++ it1, ++ it1e
1502   Операция — ++ it2, ++ it2e
```

<a id="sym-1708604"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1508 · function

```
void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e,sparse_proxy_tag,row_major_tag)
```

AST · строки 1508–1628

```
1509 Операция — typedef F<typename M::iterator2::reference, typename E::reference> functor_type;
1510 Операция — typedef R conformant_restrict_type;
1511 Операция — typedef typename M::size_type size_type;
1512 Операция — typedef typename M::difference_type difference_type;
1513 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
1514 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
1516 Вызывает detail::make_conformant (m, e, row_major_tag (), conformant_restrict_type ())
1518 Вызывает detail::make_conformant (e (), m, row_major_tag (), conformant_restrict_type ())
1520 Объявляет — typename M::iterator1 it1 (m.begin1 ());
1521 Объявляет — typename M::iterator1 it1_end (m.end1 ());
1522 Объявляет — typename E::iterator1 it1e (e ().begin1 ());
1523 Объявляет — typename E::iterator1 it1e_end (e ().end1 ());
1524 Цикл с условием — while (it1 != it1_end && it1e != it1e_end)
1525   Объявляет — difference_type compare = it1.index1 () - it1e.index1 ();
1526   Если (compare == 0)
1527     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1528       Объявляет — typename M::iterator2 it2 (it1.begin ());
1529       Объявляет — typename M::iterator2 it2_end (it1.end ());
1530       Объявляет — typename E::iterator2 it2e (it1e.begin ());
1531       Объявляет — typename E::iterator2 it2e_end (it1e.end ());
1532       Ветка препроцессора — #else
1533         Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1534         Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
1535         Объявляет — typename E::iterator2 it2e (begin (it1e, iterator1_tag ()));
1536         Объявляет — typename E::iterator2 it2e_end (end (it1e, iterator1_tag ()));
1538     Если (it2 != it2_end && it2e != it2e_end)
1539       Объявляет — size_type it2_index = it2.index2 (), it2e_index = it2e.index2 ();
1540       Цикл — for (;;)
1541         Объявляет — difference_type compare2 = it2_index - it2e_index;
1542         Если (compare2 == 0)
1543           Вызывает functor_type::apply (*it2, *it2e)
1544           Операция — ++ it2, ++ it2e
1545           Если (it2 != it2_end && it2e != it2e_end)
1546             Записывает в it2_index значение it2.index2 ()
1547             Записывает в it2e_index значение it2e.index2 ()
1548           Иначе
1549             Выходит из ближайшего цикла или switch — break;
1550         Иначе
1550           Если (compare2 < 0)
1551             Вызывает increment (it2, it2_end, - compare2)
1552             Если (it2 != it2_end)
1553               Записывает в it2_index значение it2.index2 ()
1554             Иначе
1555               Выходит из ближайшего цикла или switch — break;
1556           Иначе
1556             Если (compare2 > 0)
1557               Вызывает increment (it2e, it2e_end, compare2)
1558               Если (it2e != it2e_end)
1559                 Записывает в it2e_index значение it2e.index2 ()
1560               Иначе
1561                 Выходит из ближайшего цикла или switch — break;
1565     Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1566       Вызывает increment (it2e, it2e_end)
1567       Вызывает increment (it2, it2_end)
1569     Операция — ++ it1, ++ it1e
1570   Иначе
1570     Если (compare < 0)
1571       Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1572         Цикл с условием — while (it1.index1 () < it1e.index1 ())
1573           Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1574             Объявляет — typename M::iterator2 it2 (it1.begin ());
1575             Объявляет — typename M::iterator2 it2_end (it1.end ());
1576             Ветка препроцессора — #else
1577               Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1578               Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
1580           Вызывает increment (it2, it2_end)
1581           Операция — ++ it1
1583         Ветка препроцессора — #else
1584           Вызывает increment (it1, it1_end, - compare)
1586     Иначе
1586       Если (compare > 0)
1587         Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1588           Цикл с условием — while (it1e.index1 () < it1.index1 ())
1589             Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1590               Объявляет — typename E::iterator2 it2e (it1e.begin ());
1591               Объявляет — typename E::iterator2 it2e_end (it1e.end ());
1592               Ветка препроцессора — #else
1593                 Объявляет — typename E::iterator2 it2e (begin (it1e, iterator1_tag ()));
1594                 Объявляет — typename E::iterator2 it2e_end (end (it1e, iterator1_tag ()));
1596             Вызывает increment (it2e, it2e_end)
1597             Операция — ++ it1e
1599           Ветка препроцессора — #else
1600             Вызывает increment (it1e, it1e_end, compare)
1604 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1605   Цикл с условием — while (it1e != it1e_end)
1606     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1607       Объявляет — typename E::iterator2 it2e (it1e.begin ());
1608       Объявляет — typename E::iterator2 it2e_end (it1e.end ());
1609       Ветка препроцессора — #else
1610         Объявляет — typename E::iterator2 it2e (begin (it1e, iterator1_tag ()));
1611         Объявляет — typename E::iterator2 it2e_end (end (it1e, iterator1_tag ()));
1613     Вызывает increment (it2e, it2e_end)
1614     Операция — ++ it1e
1616   Цикл с условием — while (it1 != it1_end)
1617     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1618       Объявляет — typename M::iterator2 it2 (it1.begin ());
1619       Объявляет — typename M::iterator2 it2_end (it1.end ());
1620       Ветка препроцессора — #else
1621         Объявляет — typename M::iterator2 it2 (begin (it1, iterator1_tag ()));
1622         Объявляет — typename M::iterator2 it2_end (end (it1, iterator1_tag ()));
1624     Вызывает increment (it2, it2_end)
1625     Операция — ++ it1
```

<a id="sym-1708605"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1632 · function

```
void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e,sparse_proxy_tag,column_major_tag)
```

AST · строки 1632–1753

```
1633 Операция — typedef F<typename M::iterator1::reference, typename E::reference> functor_type;
1634 Операция — typedef R conformant_restrict_type;
1635 Операция — typedef typename M::size_type size_type;
1636 Операция — typedef typename M::difference_type difference_type;
1638 Вызывает BOOST_UBLAS_CHECK (m.size1 () == e ().size1 (), bad_size ())
1639 Вызывает BOOST_UBLAS_CHECK (m.size2 () == e ().size2 (), bad_size ())
1641 Вызывает detail::make_conformant (m, e, column_major_tag (), conformant_restrict_type ())
1643 Вызывает detail::make_conformant (e (), m, column_major_tag (), conformant_restrict_type ())
1645 Объявляет — typename M::iterator2 it2 (m.begin2 ());
1646 Объявляет — typename M::iterator2 it2_end (m.end2 ());
1647 Объявляет — typename E::iterator2 it2e (e ().begin2 ());
1648 Объявляет — typename E::iterator2 it2e_end (e ().end2 ());
1649 Цикл с условием — while (it2 != it2_end && it2e != it2e_end)
1650   Объявляет — difference_type compare = it2.index2 () - it2e.index2 ();
1651   Если (compare == 0)
1652     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1653       Объявляет — typename M::iterator1 it1 (it2.begin ());
1654       Объявляет — typename M::iterator1 it1_end (it2.end ());
1655       Объявляет — typename E::iterator1 it1e (it2e.begin ());
1656       Объявляет — typename E::iterator1 it1e_end (it2e.end ());
1657       Ветка препроцессора — #else
1658         Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1659         Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
1660         Объявляет — typename E::iterator1 it1e (begin (it2e, iterator2_tag ()));
1661         Объявляет — typename E::iterator1 it1e_end (end (it2e, iterator2_tag ()));
1663     Если (it1 != it1_end && it1e != it1e_end)
1664       Объявляет — size_type it1_index = it1.index1 (), it1e_index = it1e.index1 ();
1665       Цикл — for (;;)
1666         Объявляет — difference_type compare2 = it1_index - it1e_index;
1667         Если (compare2 == 0)
1668           Вызывает functor_type::apply (*it1, *it1e)
1669           Операция — ++ it1, ++ it1e
1670           Если (it1 != it1_end && it1e != it1e_end)
1671             Записывает в it1_index значение it1.index1 ()
1672             Записывает в it1e_index значение it1e.index1 ()
1673           Иначе
1674             Выходит из ближайшего цикла или switch — break;
1675         Иначе
1675           Если (compare2 < 0)
1676             Вызывает increment (it1, it1_end, - compare2)
1677             Если (it1 != it1_end)
1678               Записывает в it1_index значение it1.index1 ()
1679             Иначе
1680               Выходит из ближайшего цикла или switch — break;
1681           Иначе
1681             Если (compare2 > 0)
1682               Вызывает increment (it1e, it1e_end, compare2)
1683               Если (it1e != it1e_end)
1684                 Записывает в it1e_index значение it1e.index1 ()
1685               Иначе
1686                 Выходит из ближайшего цикла или switch — break;
1690     Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1691       Вызывает increment (it1e, it1e_end)
1692       Вызывает increment (it1, it1_end)
1694     Операция — ++ it2, ++ it2e
1695   Иначе
1695     Если (compare < 0)
1696       Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1697         Цикл с условием — while (it2.index2 () < it2e.index2 ())
1698           Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1699             Объявляет — typename M::iterator1 it1 (it2.begin ());
1700             Объявляет — typename M::iterator1 it1_end (it2.end ());
1701             Ветка препроцессора — #else
1702               Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1703               Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
1705           Вызывает increment (it1, it1_end)
1706           Операция — ++ it2
1708         Ветка препроцессора — #else
1709           Вызывает increment (it2, it2_end, - compare)
1711     Иначе
1711       Если (compare > 0)
1712         Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1713           Цикл с условием — while (it2e.index2 () < it2.index2 ())
1714             Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1715               Объявляет — typename E::iterator1 it1e (it2e.begin ());
1716               Объявляет — typename E::iterator1 it1e_end (it2e.end ());
1717               Ветка препроцессора — #else
1718                 Объявляет — typename E::iterator1 it1e (begin (it2e, iterator2_tag ()));
1719                 Объявляет — typename E::iterator1 it1e_end (end (it2e, iterator2_tag ()));
1721             Вызывает increment (it1e, it1e_end)
1722             Операция — ++ it2e
1724           Ветка препроцессора — #else
1725             Вызывает increment (it2e, it2e_end, compare)
1729 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
1730   Цикл с условием — while (it2e != it2e_end)
1731     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1732       Объявляет — typename E::iterator1 it1e (it2e.begin ());
1733       Объявляет — typename E::iterator1 it1e_end (it2e.end ());
1734       Ветка препроцессора — #else
1735         Объявляет — typename E::iterator1 it1e (begin (it2e, iterator2_tag ()));
1736         Объявляет — typename E::iterator1 it1e_end (end (it2e, iterator2_tag ()));
1738     Вызывает increment (it1e, it1e_end)
1739     Операция — ++ it2e
1741   Цикл с условием — while (it2 != it2_end)
1742     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
1743       Объявляет — typename M::iterator1 it1 (it2.begin ());
1744       Объявляет — typename M::iterator1 it1_end (it2.end ());
1745       Ветка препроцессора — #else
1746         Объявляет — typename M::iterator1 it1 (begin (it2, iterator2_tag ()));
1747         Объявляет — typename M::iterator1 it1_end (end (it2, iterator2_tag ()));
1749     Вызывает increment (it1, it1_end)
1750     Операция — ++ it2
```

<a id="sym-1708606"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1758 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e)
```

AST · строки 1758–1768

```
1759 Операция — typedef typename matrix_swap_traits<typename M::storage_category, typename E::const_iterator1::iterator_category, typename E::const_iterator2::iterator_category>::storage_category storage_category;
1763 Операция — typedef typename boost::mpl::if_<boost::is_same<typename M::orientation_category, unknown_orientation_tag>, typename E::orientation_category , typename M::orientation_category >::type orientation_category;
1766 Операция — typedef basic_full<typename M::size_type> unrestricted;
1767 Вызывает matrix_swap<F, unrestricted> (m, e, storage_category (), orientation_category ())
```

<a id="sym-1708607"></a>

## boost::numeric::ublas::matrix_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/matrix_assign.hpp, строка 1771 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_swap(M & m,matrix_expression<E> & e)
```

AST · строки 1771–1781

```
1772 Операция — typedef R conformant_restrict_type;
1773 Операция — typedef typename matrix_swap_traits<typename M::storage_category, typename E::const_iterator1::iterator_category, typename E::const_iterator2::iterator_category>::storage_category storage_category;
1777 Операция — typedef typename boost::mpl::if_<boost::is_same<typename M::orientation_category, unknown_orientation_tag>, typename E::orientation_category , typename M::orientation_category >::type orientation_category;
1780 Вызывает matrix_swap<F, conformant_restrict_type> (m, e, storage_category (), orientation_category ())
```

<a id="sym-1708608"></a>

## boost::numeric::ublas::raw::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 21 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size(const V & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708706)

<a id="sym-1708609"></a>

## boost::numeric::ublas::raw::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 25 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size(const vector_reference<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708707)

<a id="sym-1708610"></a>

## boost::numeric::ublas::raw::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 29 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size1(const M & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708708)

<a id="sym-1708611"></a>

## boost::numeric::ublas::raw::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 32 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size2(const M & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708709)

<a id="sym-1708612"></a>

## boost::numeric::ublas::raw::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 36 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size1(const matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708710)

<a id="sym-1708613"></a>

## boost::numeric::ublas::raw::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 39 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size2(const matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708711)

<a id="sym-1708614"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 43 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const M & m,row_major_tag)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708712)

<a id="sym-1708615"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 46 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const M & m,column_major_tag)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708713)

<a id="sym-1708616"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 49 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const M & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708714)

<a id="sym-1708617"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 53 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708715)

<a id="sym-1708618"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 57 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const V & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708716)

<a id="sym-1708619"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 61 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const vector_range<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708717)

<a id="sym-1708620"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 64 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const vector_slice<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708718)

<a id="sym-1708621"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 68 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const matrix_row<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708719)

<a id="sym-1708622"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 71 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const matrix_column<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708720)

<a id="sym-1708623"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 75 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const M & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708721)

<a id="sym-1708624"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 78 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const M & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708722)

<a id="sym-1708625"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 82 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708723)

<a id="sym-1708626"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 85 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708724)

<a id="sym-1708627"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 89 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const c_matrix<T,M,N> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708725)

<a id="sym-1708628"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 92 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const c_matrix<T,M,N> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708726)

<a id="sym-1708629"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 96 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const matrix_range<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708727)

<a id="sym-1708630"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 99 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const matrix_slice<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708728)

<a id="sym-1708631"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 102 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const matrix_range<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708729)

<a id="sym-1708632"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 105 · prototype

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const matrix_slice<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708730)

<a id="sym-1708633"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 109 · prototype

```
BOOST_UBLAS_INLINE typename MV::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const MV & mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708634"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 112 · prototype

```
BOOST_UBLAS_INLINE typename MV::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const MV & mv)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708732)

<a id="sym-1708635"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 115 · prototype

```
BOOST_UBLAS_INLINE typename MV::array_type::pointer boost::numeric::ublas::raw::data(MV & mv)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708733)

<a id="sym-1708636"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 119 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const vector_reference<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708734)

<a id="sym-1708637"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 122 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const vector_reference<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708735)

<a id="sym-1708638"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 125 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::data(vector_reference<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708736)

<a id="sym-1708639"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 129 · prototype

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const c_vector<T,N> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708737)

<a id="sym-1708640"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 132 · prototype

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const c_vector<T,N> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708738)

<a id="sym-1708641"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 135 · prototype

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::pointer boost::numeric::ublas::raw::data(c_vector<T,N> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708739)

<a id="sym-1708642"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 139 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const vector_range<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708740)

<a id="sym-1708643"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 142 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const vector_slice<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708741)

<a id="sym-1708644"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 145 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const vector_range<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708742)

<a id="sym-1708645"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 148 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const vector_slice<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708646"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 151 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::data(vector_range<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708744)

<a id="sym-1708647"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 154 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::data(vector_slice<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708745)

<a id="sym-1708648"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 158 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_reference<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708649"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 161 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_reference<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708650"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 164 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708748)

<a id="sym-1708651"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 168 · prototype

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const c_matrix<T,M,N> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708652"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 171 · prototype

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const c_matrix<T,M,N> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708653"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 174 · prototype

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::pointer boost::numeric::ublas::raw::data(c_matrix<T,M,N> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708751)

<a id="sym-1708654"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 178 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_row<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708655"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 181 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_column<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708656"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 184 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_row<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708657"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 187 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_column<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708658"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 190 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_row<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708756)

<a id="sym-1708659"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 193 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_column<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708757)

<a id="sym-1708660"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 197 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_range<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708661"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 200 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_slice<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708662"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 203 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_range<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708663"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 206 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_slice<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708664"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 209 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_range<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708762)

<a id="sym-1708665"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 212 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_slice<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708763)

<a id="sym-1708666"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 216 · prototype

```
BOOST_UBLAS_INLINE typename MV::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const MV & mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708667"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 220 · prototype

```
BOOST_UBLAS_INLINE typename MV::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const MV & mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708668"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 223 · prototype

```
BOOST_UBLAS_INLINE typename MV::array_type::pointer boost::numeric::ublas::raw::base(MV & mv)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708766)

<a id="sym-1708669"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 227 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const vector_reference<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708670"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 230 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const vector_reference<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708671"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 233 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::base(vector_reference<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708769)

<a id="sym-1708672"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 237 · prototype

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const c_vector<T,N> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708673"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 240 · prototype

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const c_vector<T,N> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708674"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 243 · prototype

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::pointer boost::numeric::ublas::raw::base(c_vector<T,N> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708772)

<a id="sym-1708675"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 247 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const vector_range<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708676"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 250 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const vector_slice<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708677"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 253 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const vector_range<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708678"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 256 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const vector_slice<V> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708679"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 259 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::base(vector_range<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708777)

<a id="sym-1708680"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 262 · prototype

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::base(vector_slice<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708778)

<a id="sym-1708681"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 266 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_reference<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708682"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 269 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_reference<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708683"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 272 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_reference<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708781)

<a id="sym-1708684"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 276 · prototype

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const c_matrix<T,M,N> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708685"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 279 · prototype

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const c_matrix<T,M,N> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708686"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 282 · prototype

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::pointer boost::numeric::ublas::raw::base(c_matrix<T,M,N> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708784)

<a id="sym-1708687"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 286 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_row<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708688"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 289 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_column<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708689"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 292 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_row<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708690"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 295 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_column<M> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708691"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 298 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_row<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708789)

<a id="sym-1708692"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 301 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_column<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708790)

<a id="sym-1708693"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 305 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_range<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708694"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 308 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_slice<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708695"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 311 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_range<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708696"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 314 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_slice<M> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708697"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 317 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_range<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708795)

<a id="sym-1708698"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 320 · prototype

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_slice<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708796)

<a id="sym-1708699"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 324 · prototype

```
BOOST_UBLAS_INLINE typename MV::size_type boost::numeric::ublas::raw::start(const MV & mv)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708797)

<a id="sym-1708700"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 328 · prototype

```
BOOST_UBLAS_INLINE typename V::size_type boost::numeric::ublas::raw::start(const vector_range<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708798)

<a id="sym-1708701"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 331 · prototype

```
BOOST_UBLAS_INLINE typename V::size_type boost::numeric::ublas::raw::start(const vector_slice<V> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708799)

<a id="sym-1708702"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 335 · prototype

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_row<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708800)

<a id="sym-1708703"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 338 · prototype

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_column<M> & v)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708801)

<a id="sym-1708704"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 342 · prototype

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_range<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708802)

<a id="sym-1708705"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 345 · prototype

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_slice<M> & m)
```

[Разбор связанной реализации](symbols-1709.md#sym-1708803)

<a id="sym-1708706"></a>

## boost::numeric::ublas::raw::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 351 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size(const V & v)
```

Возвращает результат v.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–353

```
352 Возвращает v.size()
```

<a id="sym-1708707"></a>

## boost::numeric::ublas::raw::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 357 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size(const vector_reference<V> & v)
```

Возвращает результат size с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–359

```
358 Возвращает size( v )
```

<a id="sym-1708708"></a>

## boost::numeric::ublas::raw::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 363 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size1(const M & m)
```

Возвращает результат m.size1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает m.size1()
```

<a id="sym-1708709"></a>

## boost::numeric::ublas::raw::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 368 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size2(const M & m)
```

Возвращает результат m.size2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–370

```
369 Возвращает m.size2()
```

<a id="sym-1708710"></a>

## boost::numeric::ublas::raw::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 374 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size1(const matrix_reference<M> & m)
```

AST · строки 374–376

```
375 Возвращает size1( m.expression() )
```

<a id="sym-1708711"></a>

## boost::numeric::ublas::raw::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 379 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::size2(const matrix_reference<M> & m)
```

AST · строки 379–381

```
380 Возвращает size2( m.expression() )
```

<a id="sym-1708712"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 385 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const M & m,row_major_tag)
```

Возвращает результат m.size2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–387

```
386 Возвращает m.size2()
```

<a id="sym-1708713"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 390 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const M & m,column_major_tag)
```

Возвращает результат m.size1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–392

```
391 Возвращает m.size1()
```

<a id="sym-1708714"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 395 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const M & m)
```

AST с фрагментами · строки 395–397

```
396 Возвращает leading_dimension( m, typename M::orientation_category() )
```

<a id="sym-1708715"></a>

## boost::numeric::ublas::raw::leading_dimension

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 401 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::leading_dimension(const matrix_reference<M> & m)
```

AST · строки 401–403

```
402 Возвращает leading_dimension( m.expression() )
```

<a id="sym-1708716"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 407 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const V & v)
```

AST · строки 407–409

```
408 Возвращает 1
```

<a id="sym-1708717"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 413 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const vector_range<V> & v)
```

AST · строки 413–415

```
414 Возвращает stride( v.data() )
```

<a id="sym-1708718"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 418 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const vector_slice<V> & v)
```

AST · строки 418–420

```
419 Возвращает v.stride() * stride( v.data() )
```

<a id="sym-1708719"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 424 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const matrix_row<M> & v)
```

AST · строки 424–426

```
425 Возвращает stride2( v.data() )
```

<a id="sym-1708720"></a>

## boost::numeric::ublas::raw::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 429 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride(const matrix_column<M> & v)
```

AST · строки 429–431

```
430 Возвращает stride1( v.data() )
```

<a id="sym-1708721"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 435 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const M & m)
```

AST · строки 435–438

```
436 Операция — typedef typename M::functor_type functor_type;
437 Возвращает functor_type::one1( m.size1(), m.size2() )
```

<a id="sym-1708722"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 441 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const M & m)
```

AST · строки 441–444

```
442 Операция — typedef typename M::functor_type functor_type;
443 Возвращает functor_type::one2( m.size1(), m.size2() )
```

<a id="sym-1708723"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 448 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const matrix_reference<M> & m)
```

AST · строки 448–450

```
449 Возвращает stride1( m.expression() )
```

<a id="sym-1708724"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 453 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const matrix_reference<M> & m)
```

AST · строки 453–455

```
454 Возвращает stride2( m.expression() )
```

<a id="sym-1708725"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 459 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const c_matrix<T,M,N> & m)
```

AST · строки 459–461

```
460 Возвращает N
```

<a id="sym-1708726"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 464 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const c_matrix<T,M,N> & m)
```

AST · строки 464–466

```
465 Возвращает 1
```

<a id="sym-1708727"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const matrix_range<M> & m)
```

AST · строки 470–472

```
471 Возвращает stride1( m.data() )
```

<a id="sym-1708728"></a>

## boost::numeric::ublas::raw::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 475 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride1(const matrix_slice<M> & m)
```

AST · строки 475–477

```
476 Возвращает m.stride1() * stride1( m.data() )
```

<a id="sym-1708729"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 480 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const matrix_range<M> & m)
```

AST · строки 480–482

```
481 Возвращает stride2( m.data() )
```

<a id="sym-1708730"></a>

## boost::numeric::ublas::raw::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 485 · function

```
BOOST_UBLAS_INLINE int boost::numeric::ublas::raw::stride2(const matrix_slice<M> & m)
```

AST · строки 485–487

```
486 Возвращает m.stride2() * stride2( m.data() )
```

<a id="sym-1708731"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 491 · function

```
BOOST_UBLAS_INLINE typename MV::array_type::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const MV & mv)
```

AST · строки 491–493

```
492 Возвращает &mv.data().begin()[0]
```

<a id="sym-1708732"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 496 · function

```
BOOST_UBLAS_INLINE typename MV::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const MV & mv)
```

AST · строки 496–498

```
497 Возвращает &mv.data().begin()[0]
```

<a id="sym-1708733"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 501 · function

```
BOOST_UBLAS_INLINE typename MV::array_type::pointer boost::numeric::ublas::raw::data(MV & mv)
```

AST · строки 501–503

```
502 Возвращает &mv.data().begin()[0]
```

<a id="sym-1708734"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 508 · function

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const vector_reference<V> & v)
```

AST · строки 508–510

```
509 Возвращает data( v.expression () )
```

<a id="sym-1708735"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 513 · function

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const vector_reference<V> & v)
```

AST · строки 513–515

```
514 Возвращает data_const( v.expression () )
```

<a id="sym-1708736"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 518 · function

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::data(vector_reference<V> & v)
```

AST · строки 518–520

```
519 Возвращает data( v.expression () )
```

<a id="sym-1708737"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 524 · function

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const c_vector<T,N> & v)
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–526

```
525 Возвращает v.data()
```

<a id="sym-1708738"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 529 · function

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const c_vector<T,N> & v)
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–531

```
530 Возвращает v.data()
```

<a id="sym-1708739"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 534 · function

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::pointer boost::numeric::ublas::raw::data(c_vector<T,N> & v)
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–536

```
535 Возвращает v.data()
```

<a id="sym-1708740"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 540 · function

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const vector_range<V> & v)
```

AST · строки 540–542

```
541 Возвращает data( v.data() ) + v.start() * stride (v.data() )
```

<a id="sym-1708741"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 545 · function

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data(const vector_slice<V> & v)
```

AST · строки 545–547

```
546 Возвращает data( v.data() ) + v.start() * stride (v.data() )
```

<a id="sym-1708742"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 550 · function

```
BOOST_UBLAS_INLINE typename V::array_type::array_type::const_pointer boost::numeric::ublas::raw::data_const(const vector_range<V> & v)
```

AST · строки 550–552

```
551 Возвращает data_const( v.data() ) + v.start() * stride (v.data() )
```

<a id="sym-1708743"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 555 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::data_const(const vector_slice<V> & v)
```

AST · строки 555–557

```
556 Возвращает data_const( v.data() ) + v.start() * stride (v.data() )
```

<a id="sym-1708744"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 560 · function

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::data(vector_range<V> & v)
```

AST · строки 560–562

```
561 Возвращает data( v.data() ) + v.start() * stride (v.data() )
```

<a id="sym-1708745"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 565 · function

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::data(vector_slice<V> & v)
```

AST · строки 565–567

```
566 Возвращает data( v.data() ) + v.start() * stride (v.data() )
```

<a id="sym-1708746"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 571 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_reference<M> & m)
```

AST · строки 571–573

```
572 Возвращает data( m.expression () )
```

<a id="sym-1708747"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 576 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_reference<M> & m)
```

AST · строки 576–578

```
577 Возвращает data_const( m.expression () )
```

<a id="sym-1708748"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 581 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_reference<M> & m)
```

AST · строки 581–583

```
582 Возвращает data( m.expression () )
```

<a id="sym-1708749"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 587 · function

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::const_pointer boost::numeric::ublas::raw::data(const c_matrix<T,M,N> & m)
```

Возвращает результат m.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–589

```
588 Возвращает m.data()
```

<a id="sym-1708750"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 592 · function

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::const_pointer boost::numeric::ublas::raw::data_const(const c_matrix<T,M,N> & m)
```

Возвращает результат m.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–594

```
593 Возвращает m.data()
```

<a id="sym-1708751"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 597 · function

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::pointer boost::numeric::ublas::raw::data(c_matrix<T,M,N> & m)
```

Возвращает результат m.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–599

```
598 Возвращает m.data()
```

<a id="sym-1708752"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 603 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_row<M> & v)
```

AST · строки 603–605

```
604 Возвращает data( v.data() ) + v.index() * stride1( v.data() )
```

<a id="sym-1708753"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 608 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_column<M> & v)
```

AST · строки 608–610

```
609 Возвращает data( v.data() ) + v.index() * stride2( v.data() )
```

<a id="sym-1708754"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 613 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_row<M> & v)
```

AST · строки 613–615

```
614 Возвращает data_const( v.data() ) + v.index() * stride1( v.data() )
```

<a id="sym-1708755"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 618 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_column<M> & v)
```

AST · строки 618–620

```
619 Возвращает data_const( v.data() ) + v.index() * stride2( v.data() )
```

<a id="sym-1708756"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 623 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_row<M> & v)
```

AST · строки 623–625

```
624 Возвращает data( v.data() ) + v.index() * stride1( v.data() )
```

<a id="sym-1708757"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 628 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_column<M> & v)
```

AST · строки 628–630

```
629 Возвращает data( v.data() ) + v.index() * stride2( v.data() )
```

<a id="sym-1708758"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 634 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_range<M> & m)
```

AST · строки 634–636

```
635 Возвращает data( m.data() ) + m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708759"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 639 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data(const matrix_slice<M> & m)
```

AST · строки 639–641

```
640 Возвращает data( m.data() ) + m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708760"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 644 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_range<M> & m)
```

AST · строки 644–646

```
645 Возвращает data_const( m.data() ) + m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708761"></a>

## boost::numeric::ublas::raw::data_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 649 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::data_const(const matrix_slice<M> & m)
```

AST · строки 649–651

```
650 Возвращает data_const( m.data() ) + m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708762"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_range<M> & m)
```

AST · строки 654–656

```
655 Возвращает data( m.data() ) + m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708763"></a>

## boost::numeric::ublas::raw::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 659 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::data(matrix_slice<M> & m)
```

AST · строки 659–661

```
660 Возвращает data( m.data() ) + m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708764"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 666 · function

```
BOOST_UBLAS_INLINE typename MV::array_type::const_pointer boost::numeric::ublas::raw::base(const MV & mv)
```

AST · строки 666–668

```
667 Возвращает &mv.data().begin()[0]
```

<a id="sym-1708765"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 671 · function

```
BOOST_UBLAS_INLINE typename MV::array_type::const_pointer boost::numeric::ublas::raw::base_const(const MV & mv)
```

AST · строки 671–673

```
672 Возвращает &mv.data().begin()[0]
```

<a id="sym-1708766"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 676 · function

```
BOOST_UBLAS_INLINE typename MV::array_type::pointer boost::numeric::ublas::raw::base(MV & mv)
```

AST · строки 676–678

```
677 Возвращает &mv.data().begin()[0]
```

<a id="sym-1708767"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 682 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::base(const vector_reference<V> & v)
```

AST · строки 682–684

```
683 Возвращает base( v.expression () )
```

<a id="sym-1708768"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 687 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::base_const(const vector_reference<V> & v)
```

AST · строки 687–689

```
688 Возвращает base_const( v.expression () )
```

<a id="sym-1708769"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 692 · function

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::base(vector_reference<V> & v)
```

AST · строки 692–694

```
693 Возвращает base( v.expression () )
```

<a id="sym-1708770"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 698 · function

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::const_pointer boost::numeric::ublas::raw::base(const c_vector<T,N> & v)
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–700

```
699 Возвращает v.data()
```

<a id="sym-1708771"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 703 · function

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::array_type::const_pointer boost::numeric::ublas::raw::base_const(const c_vector<T,N> & v)
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–705

```
704 Возвращает v.data()
```

<a id="sym-1708772"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 708 · function

```
BOOST_UBLAS_INLINE typename c_vector<T,N>::pointer boost::numeric::ublas::raw::base(c_vector<T,N> & v)
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–710

```
709 Возвращает v.data()
```

<a id="sym-1708773"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 714 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::base(const vector_range<V> & v)
```

AST · строки 714–716

```
715 Возвращает base( v.data() )
```

<a id="sym-1708774"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 719 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::base(const vector_slice<V> & v)
```

AST · строки 719–721

```
720 Возвращает base( v.data() )
```

<a id="sym-1708775"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 724 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::base_const(const vector_range<V> & v)
```

AST · строки 724–726

```
725 Возвращает base_const( v.data() )
```

<a id="sym-1708776"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 729 · function

```
BOOST_UBLAS_INLINE typename V::array_type::const_pointer boost::numeric::ublas::raw::base_const(const vector_slice<V> & v)
```

AST · строки 729–731

```
730 Возвращает base_const( v.data() )
```

<a id="sym-1708777"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 734 · function

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::base(vector_range<V> & v)
```

AST · строки 734–736

```
735 Возвращает base( v.data() )
```

<a id="sym-1708778"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 739 · function

```
BOOST_UBLAS_INLINE typename V::array_type::pointer boost::numeric::ublas::raw::base(vector_slice<V> & v)
```

AST · строки 739–741

```
740 Возвращает base( v.data() )
```

<a id="sym-1708779"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 745 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_reference<M> & m)
```

AST · строки 745–747

```
746 Возвращает base( m.expression () )
```

<a id="sym-1708780"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 750 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_reference<M> & m)
```

AST · строки 750–752

```
751 Возвращает base_const( m.expression () )
```

<a id="sym-1708781"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 755 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_reference<M> & m)
```

AST · строки 755–757

```
756 Возвращает base( m.expression () )
```

<a id="sym-1708782"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 761 · function

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::const_pointer boost::numeric::ublas::raw::base(const c_matrix<T,M,N> & m)
```

Возвращает результат m.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–763

```
762 Возвращает m.data()
```

<a id="sym-1708783"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 766 · function

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::array_type::const_pointer boost::numeric::ublas::raw::base_const(const c_matrix<T,M,N> & m)
```

Возвращает результат m.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–768

```
767 Возвращает m.data()
```

<a id="sym-1708784"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 771 · function

```
BOOST_UBLAS_INLINE typename c_matrix<T,M,N>::pointer boost::numeric::ublas::raw::base(c_matrix<T,M,N> & m)
```

Возвращает результат m.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–773

```
772 Возвращает m.data()
```

<a id="sym-1708785"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 777 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_row<M> & v)
```

AST · строки 777–779

```
778 Возвращает base( v.data() )
```

<a id="sym-1708786"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 782 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_column<M> & v)
```

AST · строки 782–784

```
783 Возвращает base( v.data() )
```

<a id="sym-1708787"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 787 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_row<M> & v)
```

AST · строки 787–789

```
788 Возвращает base_const( v.data() )
```

<a id="sym-1708788"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 792 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_column<M> & v)
```

AST · строки 792–794

```
793 Возвращает base_const( v.data() )
```

<a id="sym-1708789"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 797 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_row<M> & v)
```

AST · строки 797–799

```
798 Возвращает base( v.data() )
```

<a id="sym-1708790"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 802 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_column<M> & v)
```

AST · строки 802–804

```
803 Возвращает base( v.data() )
```

<a id="sym-1708791"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 808 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_range<M> & m)
```

AST · строки 808–810

```
809 Возвращает base( m.data() )
```

<a id="sym-1708792"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 813 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base(const matrix_slice<M> & m)
```

AST · строки 813–815

```
814 Возвращает base( m.data() )
```

<a id="sym-1708793"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 818 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_range<M> & m)
```

AST · строки 818–820

```
819 Возвращает base_const( m.data() )
```

<a id="sym-1708794"></a>

## boost::numeric::ublas::raw::base_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 823 · function

```
BOOST_UBLAS_INLINE typename M::array_type::const_pointer boost::numeric::ublas::raw::base_const(const matrix_slice<M> & m)
```

AST · строки 823–825

```
824 Возвращает base_const( m.data() )
```

<a id="sym-1708795"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 828 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_range<M> & m)
```

AST · строки 828–830

```
829 Возвращает base( m.data() )
```

<a id="sym-1708796"></a>

## boost::numeric::ublas::raw::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 833 · function

```
BOOST_UBLAS_INLINE typename M::array_type::pointer boost::numeric::ublas::raw::base(matrix_slice<M> & m)
```

AST · строки 833–835

```
834 Возвращает base( m.data() )
```

<a id="sym-1708797"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 839 · function

```
BOOST_UBLAS_INLINE typename MV::size_type boost::numeric::ublas::raw::start(const MV & mv)
```

AST · строки 839–841

```
840 Возвращает 0
```

<a id="sym-1708798"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 845 · function

```
BOOST_UBLAS_INLINE typename V::size_type boost::numeric::ublas::raw::start(const vector_range<V> & v)
```

AST · строки 845–847

```
846 Возвращает v.start() * stride (v.data() )
```

<a id="sym-1708799"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 850 · function

```
BOOST_UBLAS_INLINE typename V::size_type boost::numeric::ublas::raw::start(const vector_slice<V> & v)
```

AST · строки 850–852

```
851 Возвращает v.start() * stride (v.data() )
```

<a id="sym-1708800"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 856 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_row<M> & v)
```

AST · строки 856–858

```
857 Возвращает v.index() * stride1( v.data() )
```

<a id="sym-1708801"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 861 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_column<M> & v)
```

AST · строки 861–863

```
862 Возвращает v.index() * stride2( v.data() )
```

<a id="sym-1708802"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 867 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_range<M> & m)
```

AST · строки 867–869

```
868 Возвращает m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708803"></a>

## boost::numeric::ublas::raw::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/raw.hpp, строка 872 · function

```
BOOST_UBLAS_INLINE typename M::size_type boost::numeric::ublas::raw::start(const matrix_slice<M> & m)
```

AST · строки 872–874

```
873 Возвращает m.start1() * stride1( m.data () ) + m.start2() * stride2( m.data () )
```

<a id="sym-1708804"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 74 · prototype

```
cant_deduce_type boost::numeric::ublas::type_deduction_detail::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708805"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 78 · prototype

```
bool_value_type boost::numeric::ublas::type_deduction_detail::test(bool const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708806"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 82 · prototype

```
float_value_type boost::numeric::ublas::type_deduction_detail::test(float const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708807"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 86 · prototype

```
double_value_type boost::numeric::ublas::type_deduction_detail::test(double const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708808"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 90 · prototype

```
long_double_value_type boost::numeric::ublas::type_deduction_detail::test(long double const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708809"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 94 · prototype

```
char_value_type boost::numeric::ublas::type_deduction_detail::test(char const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708810"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 98 · prototype

```
schar_value_type boost::numeric::ublas::type_deduction_detail::test(signed char const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708811"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 102 · prototype

```
uchar_value_type boost::numeric::ublas::type_deduction_detail::test(unsigned char const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708812"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 106 · prototype

```
short_value_type boost::numeric::ublas::type_deduction_detail::test(short const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708813"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 110 · prototype

```
ushort_value_type boost::numeric::ublas::type_deduction_detail::test(unsigned short const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708814"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 114 · prototype

```
int_value_type boost::numeric::ublas::type_deduction_detail::test(int const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708815"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 118 · prototype

```
uint_value_type boost::numeric::ublas::type_deduction_detail::test(unsigned int const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708816"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 122 · prototype

```
long_value_type boost::numeric::ublas::type_deduction_detail::test(long const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708817"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 126 · prototype

```
ulong_value_type boost::numeric::ublas::type_deduction_detail::test(unsigned long const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708818"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 132 · prototype

```
boost::disable_if<is_basic<X>,x_value_type>::type boost::numeric::ublas::type_deduction_detail::test(X const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708819"></a>

## boost::numeric::ublas::type_deduction_detail::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/returntype_deduction.hpp, строка 143 · prototype

```
boost::numeric::ublas::type_deduction_detail::test(Y const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708820"></a>

## boost::numeric::ublas::detail::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 32 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::equals(const vector_expression<E1> & e1,const vector_expression<E2> & e2,S epsilon,S min_norm)
```

AST · строки 32–35

```
33 Возвращает norm_inf (e1 - e2) <= epsilon * std::max<S> (std::max<S> (norm_inf (e1), norm_inf (e2)), min_norm)
```

<a id="sym-1708821"></a>

## boost::numeric::ublas::detail::expression_type_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 39 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::expression_type_check(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 39–43

```
40 Операция — typedef typename type_traits<typename promote_traits<typename E1::value_type, typename E2::value_type>::promote_type>::real_type real_type;
42 Возвращает equals (e1, e2, BOOST_UBLAS_TYPE_CHECK_EPSILON, BOOST_UBLAS_TYPE_CHECK_MIN)
```

<a id="sym-1708822"></a>

## boost::numeric::ublas::detail::make_conformant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 49 · function

```
void boost::numeric::ublas::detail::make_conformant(V & v,const vector_expression<E> & e)
```

AST · строки 49–96

```
50 Вызывает BOOST_UBLAS_CHECK (v.size () == e ().size (), bad_size ())
51 Операция — typedef typename V::size_type size_type;
52 Операция — typedef typename V::difference_type difference_type;
53 Операция — typedef typename V::value_type value_type;
55 Объявляет — std::vector<size_type> index;
56 Объявляет — typename V::iterator it (v.begin ());
57 Объявляет — typename V::iterator it_end (v.end ());
58 Объявляет — typename E::const_iterator ite (e ().begin ());
59 Объявляет — typename E::const_iterator ite_end (e ().end ());
60 Если (it != it_end && ite != ite_end)
61   Объявляет — size_type it_index = it.index (), ite_index = ite.index ();
62   Цикл — for (;;)
63     Объявляет — difference_type compare = it_index - ite_index;
64     Если (compare == 0)
65       Операция — ++ it, ++ ite
66       Если (it != it_end && ite != ite_end)
67         Записывает в it_index значение it.index ()
68         Записывает в ite_index значение ite.index ()
69       Иначе
70         Выходит из ближайшего цикла или switch — break;
71     Иначе
71       Если (compare < 0)
72         Вызывает increment (it, it_end, - compare)
73         Если (it != it_end)
74           Записывает в it_index значение it.index ()
75         Иначе
76           Выходит из ближайшего цикла или switch — break;
77       Иначе
77         Если (compare > 0)
78           Если (*ite != value_type/*zero*/())
79             Вызывает index.push_back (ite.index ())
80           Операция — ++ ite
81           Если (ite != ite_end)
82             Записывает в ite_index значение ite.index ()
83           Иначе
84             Выходит из ближайшего цикла или switch — break;
89 Цикл с условием — while (ite != ite_end)
90   Если (*ite != value_type/*zero*/())
91     Вызывает index.push_back (ite.index ())
92   Операция — ++ ite
94 Цикл — for (size_type k = 0; k < index.size (); ++ k)
95   Записывает в v (index [k]) значение value_type/*zero*/()
```

<a id="sym-1708823"></a>

## boost::numeric::ublas::iterating_vector_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 104 · function

```
void boost::numeric::ublas::iterating_vector_assign_scalar(V & v,const T & t)
```

AST · строки 104–116

```
105 Операция — typedef F<typename V::iterator::reference, T> functor_type;
106 Операция — typedef typename V::difference_type difference_type;
107 Объявляет — difference_type size (v.size ());
108 Объявляет — typename V::iterator it (v.begin ());
109 Вызывает BOOST_UBLAS_CHECK (v.end () - it == size, bad_size ())
110 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
111   Цикл с условием — while (-- size >= 0)
112     Операция — functor_type::apply (*it, t), ++ it
113   Ветка препроцессора — #else
114     Вызывает DD (size, 4, r, (functor_type::apply (*it, t), ++ it))
```

<a id="sym-1708824"></a>

## boost::numeric::ublas::indexing_vector_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 120 · function

```
void boost::numeric::ublas::indexing_vector_assign_scalar(V & v,const T & t)
```

AST · строки 120–131

```
121 Операция — typedef F<typename V::reference, T> functor_type;
122 Операция — typedef typename V::size_type size_type;
123 Объявляет — size_type size (v.size ());
124 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
125   Цикл — for (size_type i = 0; i < size; ++ i)
126     Вызывает functor_type::apply (v (i), t)
127   Ветка препроцессора — #else
128     Объявляет — size_type i (0);
129     Вызывает DD (size, 4, r, (functor_type::apply (v (i), t), ++ i))
```

<a id="sym-1708825"></a>

## boost::numeric::ublas::vector_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 136 · function

```
void boost::numeric::ublas::vector_assign_scalar(V & v,const T & t,dense_proxy_tag)
```

AST · строки 136–149

```
137 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
138   Вызывает indexing_vector_assign_scalar<F> (v, t)
139   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
140     Вызывает iterating_vector_assign_scalar<F> (v, t)
141     Ветка препроцессора — #else
142       Операция — typedef typename V::size_type size_type;
143       Объявляет — size_type size (v.size ());
144       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
145         Вызывает iterating_vector_assign_scalar<F> (v, t)
146       Иначе
147         Вызывает indexing_vector_assign_scalar<F> (v, t)
```

<a id="sym-1708826"></a>

## boost::numeric::ublas::vector_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 153 · function

```
void boost::numeric::ublas::vector_assign_scalar(V & v,const T & t,packed_proxy_tag)
```

AST · строки 153–160

```
154 Операция — typedef F<typename V::iterator::reference, T> functor_type;
155 Операция — typedef typename V::difference_type difference_type;
156 Объявляет — typename V::iterator it (v.begin ());
157 Объявляет — difference_type size (v.end () - it);
158 Цикл с условием — while (-- size >= 0)
159   Операция — functor_type::apply (*it, t), ++ it
```

<a id="sym-1708827"></a>

## boost::numeric::ublas::vector_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 164 · function

```
void boost::numeric::ublas::vector_assign_scalar(V & v,const T & t,sparse_proxy_tag)
```

AST · строки 164–170

```
165 Операция — typedef F<typename V::iterator::reference, T> functor_type;
166 Объявляет — typename V::iterator it (v.begin ());
167 Объявляет — typename V::iterator it_end (v.end ());
168 Цикл с условием — while (it != it_end)
169   Операция — functor_type::apply (*it, t), ++ it
```

<a id="sym-1708828"></a>

## boost::numeric::ublas::vector_assign_scalar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 175 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_assign_scalar(V & v,const T & t)
```

AST · строки 175–178

```
176 Операция — typedef typename V::storage_category storage_category;
177 Вызывает vector_assign_scalar<F> (v, t, storage_category ())
```

<a id="sym-1708829"></a>

## boost::numeric::ublas::iterating_vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 241 · function

```
void boost::numeric::ublas::iterating_vector_assign(V & v,const vector_expression<E> & e)
```

AST · строки 241–255

```
242 Операция — typedef F<typename V::iterator::reference, typename E::value_type> functor_type;
243 Операция — typedef typename V::difference_type difference_type;
244 Объявляет — difference_type size (BOOST_UBLAS_SAME (v.size (), e ().size ()));
245 Объявляет — typename V::iterator it (v.begin ());
246 Вызывает BOOST_UBLAS_CHECK (v.end () - it == size, bad_size ())
247 Объявляет — typename E::const_iterator ite (e ().begin ());
248 Вызывает BOOST_UBLAS_CHECK (e ().end () - ite == size, bad_size ())
249 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
250   Цикл с условием — while (-- size >= 0)
251     Операция — functor_type::apply (*it, *ite), ++ it, ++ ite
252   Ветка препроцессора — #else
253     Вызывает DD (size, 2, r, (functor_type::apply (*it, *ite), ++ it, ++ ite))
```

<a id="sym-1708830"></a>

## boost::numeric::ublas::indexing_vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 259 · function

```
void boost::numeric::ublas::indexing_vector_assign(V & v,const vector_expression<E> & e)
```

AST · строки 259–270

```
260 Операция — typedef F<typename V::reference, typename E::value_type> functor_type;
261 Операция — typedef typename V::size_type size_type;
262 Объявляет — size_type size (BOOST_UBLAS_SAME (v.size (), e ().size ()));
263 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
264   Цикл — for (size_type i = 0; i < size; ++ i)
265     Вызывает functor_type::apply (v (i), e () (i))
266   Ветка препроцессора — #else
267     Объявляет — size_type i (0);
268     Вызывает DD (size, 2, r, (functor_type::apply (v (i), e () (i)), ++ i))
```

<a id="sym-1708831"></a>

## boost::numeric::ublas::vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 275 · function

```
void boost::numeric::ublas::vector_assign(V & v,const vector_expression<E> & e,dense_proxy_tag)
```

AST · строки 275–288

```
276 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
277   Вызывает indexing_vector_assign<F> (v, e)
278   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
279     Вызывает iterating_vector_assign<F> (v, e)
280     Ветка препроцессора — #else
281       Операция — typedef typename V::size_type size_type;
282       Объявляет — size_type size (BOOST_UBLAS_SAME (v.size (), e ().size ()));
283       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
284         Вызывает iterating_vector_assign<F> (v, e)
285       Иначе
286         Вызывает indexing_vector_assign<F> (v, e)
```

<a id="sym-1708832"></a>

## boost::numeric::ublas::vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 292 · function

```
void boost::numeric::ublas::vector_assign(V & v,const vector_expression<E> & e,packed_proxy_tag)
```

AST · строки 292–360

```
293 Вызывает BOOST_UBLAS_CHECK (v.size () == e ().size (), bad_size ())
294 Операция — typedef F<typename V::iterator::reference, typename E::value_type> functor_type;
295 Операция — typedef typename V::difference_type difference_type;
296 Операция — typedef typename V::value_type value_type;
297 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
298   Объявляет — vector<value_type> cv (v.size ());
299   Вызывает indexing_vector_assign<scalar_assign> (cv, v)
300   Вызывает indexing_vector_assign<F> (cv, e)
302 Объявляет — typename V::iterator it (v.begin ());
303 Объявляет — typename V::iterator it_end (v.end ());
304 Объявляет — typename E::const_iterator ite (e ().begin ());
305 Объявляет — typename E::const_iterator ite_end (e ().end ());
306 Объявляет — difference_type it_size (it_end - it);
307 Объявляет — difference_type ite_size (ite_end - ite);
308 Если (it_size > 0 && ite_size > 0)
309   Объявляет — difference_type size ((std::min) (difference_type (it.index () - ite.index ()), ite_size));
310   Если (size > 0)
311     Обновляет ite операцией += с size
312     Обновляет ite_size операцией -= с size
315 Если (it_size > 0 && ite_size > 0)
316   Объявляет — difference_type size ((std::min) (difference_type (ite.index () - it.index ()), it_size));
317   Если (size > 0)
318     Обновляет it_size операцией -= с size
320     Ветка препроцессора — #ifdef _MSC_VER
321       Операция — #pragma warning(push)
322       Операция — #pragma warning(disable: 4127)
324     Если (!functor_type::computed)
325       Ветка препроцессора — #ifdef _MSC_VER
326         Операция — #pragma warning(pop)
328       Цикл с условием — while (-- size >= 0) // zeroing
329         Операция — functor_type::apply (*it, value_type/*zero*/()), ++ it
330     Иначе
331       Обновляет it операцией += с size
335 Объявляет — difference_type size ((std::min) (it_size, ite_size));
336 Обновляет it_size операцией -= с size
337 Обновляет ite_size операцией -= с size
338 Цикл с условием — while (-- size >= 0)
339   Операция — functor_type::apply (*it, *ite), ++ it, ++ ite
340 Записывает в size значение it_size
342 Ветка препроцессора — #ifdef _MSC_VER
343   Операция — #pragma warning(push)
344   Операция — #pragma warning(disable: 4127)
346 Если (!functor_type::computed)
347   Ветка препроцессора — #ifdef _MSC_VER
348     Операция — #pragma warning(pop)
350   Цикл с условием — while (-- size >= 0) // zeroing
351     Операция — functor_type::apply (*it, value_type/*zero*/()), ++ it
352 Иначе
353   Обновляет it операцией += с size
355 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
356   Если (! disable_type_check<bool>::value)
357     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (v, cv), external_logic ("external logic or bad condition of inputs"))
```

<a id="sym-1708833"></a>

## boost::numeric::ublas::vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 364 · function

```
void boost::numeric::ublas::vector_assign(V & v,const vector_expression<E> & e,sparse_tag)
```

AST · строки 364–396

```
365 Вызывает BOOST_UBLAS_CHECK (v.size () == e ().size (), bad_size ())
366 Операция — typedef F<typename V::iterator::reference, typename E::value_type> functor_type;
368 Ветка препроцессора — #ifdef _MSC_VER
369   Операция — #pragma warning(push)
370   Операция — #pragma warning(disable: 4127)
372 Вызывает BOOST_STATIC_ASSERT ((!functor_type::computed))
373 Ветка препроцессора — #ifdef _MSC_VER
374   Операция — #pragma warning(pop)
376 Операция — typedef typename V::value_type value_type;
377 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
378   Объявляет — vector<value_type> cv (v.size ());
379   Вызывает indexing_vector_assign<scalar_assign> (cv, v)
380   Вызывает indexing_vector_assign<F> (cv, e)
382 Вызывает v.clear ()
383 Объявляет — typename E::const_iterator ite (e ().begin ());
384 Объявляет — typename E::const_iterator ite_end (e ().end ());
385 Цикл с условием — while (ite != ite_end)
386   Объявляет — value_type t (*ite);
387   Если (t != value_type/*zero*/())
388     Вызывает v.insert_element (ite.index (), t)
389   Операция — ++ ite
391 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
392   Если (! disable_type_check<bool>::value)
393     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (v, cv), external_logic ("external logic or bad condition of inputs"))
```

<a id="sym-1708834"></a>

## boost::numeric::ublas::vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 400 · function

```
void boost::numeric::ublas::vector_assign(V & v,const vector_expression<E> & e,sparse_proxy_tag)
```

AST · строки 400–478

```
401 Вызывает BOOST_UBLAS_CHECK (v.size () == e ().size (), bad_size ())
402 Операция — typedef F<typename V::iterator::reference, typename E::value_type> functor_type;
403 Операция — typedef typename V::size_type size_type;
404 Операция — typedef typename V::difference_type difference_type;
405 Операция — typedef typename V::value_type value_type;
407 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
408   Объявляет — vector<value_type> cv (v.size ());
409   Вызывает indexing_vector_assign<scalar_assign> (cv, v)
410   Вызывает indexing_vector_assign<F> (cv, e)
412 Вызывает detail::make_conformant (v, e)
414 Объявляет — typename V::iterator it (v.begin ());
415 Объявляет — typename V::iterator it_end (v.end ());
416 Объявляет — typename E::const_iterator ite (e ().begin ());
417 Объявляет — typename E::const_iterator ite_end (e ().end ());
418 Если (it != it_end && ite != ite_end)
419   Объявляет — size_type it_index = it.index (), ite_index = ite.index ();
420   Цикл — for (;;)
421     Объявляет — difference_type compare = it_index - ite_index;
422     Если (compare == 0)
423       Вызывает functor_type::apply (*it, *ite)
424       Операция — ++ it, ++ ite
425       Если (it != it_end && ite != ite_end)
426         Записывает в it_index значение it.index ()
427         Записывает в ite_index значение ite.index ()
428       Иначе
429         Выходит из ближайшего цикла или switch — break;
430     Иначе
430       Если (compare < 0)
432         Ветка препроцессора — #ifdef _MSC_VER
433           Операция — #pragma warning(push)
434           Операция — #pragma warning(disable: 4127)
436         Если (!functor_type::computed)
437           Ветка препроцессора — #ifdef _MSC_VER
438             Операция — #pragma warning(pop)
440           Вызывает functor_type::apply (*it, value_type/*zero*/())
441           Операция — ++ it
442         Иначе
443           Вызывает increment (it, it_end, - compare)
444         Если (it != it_end)
445           Записывает в it_index значение it.index ()
446         Иначе
447           Выходит из ближайшего цикла или switch — break;
448       Иначе
448         Если (compare > 0)
449           Вызывает increment (ite, ite_end, compare)
450           Если (ite != ite_end)
451             Записывает в ite_index значение ite.index ()
452           Иначе
453             Выходит из ближайшего цикла или switch — break;
458 Ветка препроцессора — #ifdef _MSC_VER
459   Операция — #pragma warning(push)
460   Операция — #pragma warning(disable: 4127)
462 Если (!functor_type::computed)
463   Ветка препроцессора — #ifdef _MSC_VER
464     Операция — #pragma warning(pop)
466   Цикл с условием — while (it != it_end)
467     Вызывает functor_type::apply (*it, value_type/*zero*/())
468     Операция — ++ it
470 Иначе
471   Записывает в it значение it_end
473 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
474   Если (! disable_type_check<bool>::value)
475     Вызывает BOOST_UBLAS_CHECK (detail::expression_type_check (v, cv), external_logic ("external logic or bad condition of inputs"))
```

<a id="sym-1708835"></a>

## boost::numeric::ublas::vector_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 483 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_assign(V & v,const vector_expression<E> & e)
```

AST · строки 483–488

```
484 Операция — typedef typename vector_assign_traits<typename V::storage_category, F<typename V::reference, typename E::value_type>::computed, typename E::const_iterator::iterator_category>::storage_category storage_category;
487 Вызывает vector_assign<F> (v, e, storage_category ())
```

<a id="sym-1708836"></a>

## boost::numeric::ublas::vector_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 508 · function

```
void boost::numeric::ublas::vector_swap(V & v,vector_expression<E> & e,dense_proxy_tag)
```

AST · строки 508–516

```
509 Операция — typedef F<typename V::iterator::reference, typename E::iterator::reference> functor_type;
510 Операция — typedef typename V::difference_type difference_type;
511 Объявляет — difference_type size (BOOST_UBLAS_SAME (v.size (), e ().size ()));
512 Объявляет — typename V::iterator it (v.begin ());
513 Объявляет — typename E::iterator ite (e ().begin ());
514 Цикл с условием — while (-- size >= 0)
515   Операция — functor_type::apply (*it, *ite), ++ it, ++ ite
```

<a id="sym-1708837"></a>

## boost::numeric::ublas::vector_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 520 · function

```
void boost::numeric::ublas::vector_swap(V & v,vector_expression<E> & e,packed_proxy_tag)
```

AST · строки 520–546

```
521 Операция — typedef F<typename V::iterator::reference, typename E::iterator::reference> functor_type;
522 Операция — typedef typename V::difference_type difference_type;
523 Объявляет — typename V::iterator it (v.begin ());
524 Объявляет — typename V::iterator it_end (v.end ());
525 Объявляет — typename E::iterator ite (e ().begin ());
526 Объявляет — typename E::iterator ite_end (e ().end ());
527 Объявляет — difference_type it_size (it_end - it);
528 Объявляет — difference_type ite_size (ite_end - ite);
529 Если (it_size > 0 && ite_size > 0)
530   Объявляет — difference_type size ((std::min) (difference_type (it.index () - ite.index ()), ite_size));
531   Если (size > 0)
532     Обновляет ite операцией += с size
533     Обновляет ite_size операцией -= с size
536 Если (it_size > 0 && ite_size > 0)
537   Объявляет — difference_type size ((std::min) (difference_type (ite.index () - it.index ()), it_size));
538   Если (size > 0)
539     Обновляет it_size операцией -= с size
541 Объявляет — difference_type size ((std::min) (it_size, ite_size));
542 Обновляет it_size операцией -= с size
543 Обновляет ite_size операцией -= с size
544 Цикл с условием — while (-- size >= 0)
545   Операция — functor_type::apply (*it, *ite), ++ it, ++ ite
```

<a id="sym-1708838"></a>

## boost::numeric::ublas::vector_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 550 · function

```
void boost::numeric::ublas::vector_swap(V & v,vector_expression<E> & e,sparse_proxy_tag)
```

AST · строки 550–596

```
551 Вызывает BOOST_UBLAS_CHECK (v.size () == e ().size (), bad_size ())
552 Операция — typedef F<typename V::iterator::reference, typename E::iterator::reference> functor_type;
553 Операция — typedef typename V::size_type size_type;
554 Операция — typedef typename V::difference_type difference_type;
556 Вызывает detail::make_conformant (v, e)
558 Вызывает detail::make_conformant (e (), v)
560 Объявляет — typename V::iterator it (v.begin ());
561 Объявляет — typename V::iterator it_end (v.end ());
562 Объявляет — typename E::iterator ite (e ().begin ());
563 Объявляет — typename E::iterator ite_end (e ().end ());
564 Если (it != it_end && ite != ite_end)
565   Объявляет — size_type it_index = it.index (), ite_index = ite.index ();
566   Цикл — for (;;)
567     Объявляет — difference_type compare = it_index - ite_index;
568     Если (compare == 0)
569       Вызывает functor_type::apply (*it, *ite)
570       Операция — ++ it, ++ ite
571       Если (it != it_end && ite != ite_end)
572         Записывает в it_index значение it.index ()
573         Записывает в ite_index значение ite.index ()
574       Иначе
575         Выходит из ближайшего цикла или switch — break;
576     Иначе
576       Если (compare < 0)
577         Вызывает increment (it, it_end, - compare)
578         Если (it != it_end)
579           Записывает в it_index значение it.index ()
580         Иначе
581           Выходит из ближайшего цикла или switch — break;
582       Иначе
582         Если (compare > 0)
583           Вызывает increment (ite, ite_end, compare)
584           Если (ite != ite_end)
585             Записывает в ite_index значение ite.index ()
586           Иначе
587             Выходит из ближайшего цикла или switch — break;
592 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
593   Вызывает increment (ite, ite_end)
594   Вызывает increment (it, it_end)
```

<a id="sym-1708839"></a>

## boost::numeric::ublas::vector_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/detail/vector_assign.hpp, строка 601 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_swap(V & v,vector_expression<E> & e)
```

AST · строки 601–605

```
602 Операция — typedef typename vector_swap_traits<typename V::storage_category, typename E::const_iterator::iterator_category>::storage_category storage_category;
604 Вызывает vector_swap<F> (v, e, storage_category ())
```

<a id="sym-1708840"></a>

## boost::numeric::ublas::divide_by_zero::divide_by_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 30 · function

```
boost::numeric::ublas::divide_by_zero::divide_by_zero(const char * s="divide by zero")
```

AST · строки 30–31

```
30 Инициализирует — : std::runtime_error (s)
31 Пустое тело функции.
```

<a id="sym-1708841"></a>

## boost::numeric::ublas::divide_by_zero::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 32 · function

```
void boost::numeric::ublas::divide_by_zero::raise()
```

AST · строки 32–34

```
33 Выбрасывает исключение — throw *this;
```

<a id="sym-1708842"></a>

## boost::numeric::ublas::internal_logic::internal_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 53 · function

```
boost::numeric::ublas::internal_logic::internal_logic(const char * s="internal logic")
```

AST · строки 53–54

```
53 Инициализирует — : std::logic_error (s)
54 Пустое тело функции.
```

<a id="sym-1708843"></a>

## boost::numeric::ublas::internal_logic::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 55 · function

```
void boost::numeric::ublas::internal_logic::raise()
```

AST · строки 55–57

```
56 Выбрасывает исключение — throw *this;
```

<a id="sym-1708844"></a>

## boost::numeric::ublas::external_logic::external_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 74 · function

```
boost::numeric::ublas::external_logic::external_logic(const char * s="external logic")
```

AST · строки 74–75

```
74 Инициализирует — : std::logic_error (s)
75 Пустое тело функции.
```

<a id="sym-1708845"></a>

## boost::numeric::ublas::external_logic::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 79 · function

```
void boost::numeric::ublas::external_logic::raise()
```

AST · строки 79–81

```
80 Выбрасывает исключение — throw *this;
```

<a id="sym-1708846"></a>

## boost::numeric::ublas::bad_argument::bad_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 98 · function

```
boost::numeric::ublas::bad_argument::bad_argument(const char * s="bad argument")
```

AST · строки 98–99

```
98 Инициализирует — : std::invalid_argument (s)
99 Пустое тело функции.
```

<a id="sym-1708847"></a>

## boost::numeric::ublas::bad_argument::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 100 · function

```
void boost::numeric::ublas::bad_argument::raise()
```

AST · строки 100–102

```
101 Выбрасывает исключение — throw *this;
```

<a id="sym-1708848"></a>

## boost::numeric::ublas::bad_size::bad_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 121 · function

```
boost::numeric::ublas::bad_size::bad_size(const char * s="bad size")
```

AST · строки 121–122

```
121 Инициализирует — : std::domain_error (s)
122 Пустое тело функции.
```

<a id="sym-1708849"></a>

## boost::numeric::ublas::bad_size::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 123 · function

```
void boost::numeric::ublas::bad_size::raise()
```

AST · строки 123–125

```
124 Выбрасывает исключение — throw *this;
```

<a id="sym-1708850"></a>

## boost::numeric::ublas::bad_index::bad_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 142 · function

```
boost::numeric::ublas::bad_index::bad_index(const char * s="bad index")
```

AST · строки 142–143

```
142 Инициализирует — : std::out_of_range (s)
143 Пустое тело функции.
```

<a id="sym-1708851"></a>

## boost::numeric::ublas::bad_index::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 144 · function

```
void boost::numeric::ublas::bad_index::raise()
```

AST · строки 144–146

```
145 Выбрасывает исключение — throw *this;
```

<a id="sym-1708852"></a>

## boost::numeric::ublas::singular::singular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 163 · function

```
boost::numeric::ublas::singular::singular(const char * s="singular")
```

AST · строки 163–164

```
163 Инициализирует — : std::runtime_error (s)
164 Пустое тело функции.
```

<a id="sym-1708853"></a>

## boost::numeric::ublas::singular::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 165 · function

```
void boost::numeric::ublas::singular::raise()
```

AST · строки 165–167

```
166 Выбрасывает исключение — throw *this;
```

<a id="sym-1708854"></a>

## boost::numeric::ublas::non_real::non_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 184 · function

```
boost::numeric::ublas::non_real::non_real(const char * s="exception: non real")
```

AST · строки 184–185

```
184 Инициализирует — : std::domain_error (s)
185 Пустое тело функции.
```

<a id="sym-1708855"></a>

## boost::numeric::ublas::non_real::raise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 186 · function

```
void boost::numeric::ublas::non_real::raise()
```

AST · строки 186–188

```
187 Выбрасывает исключение — throw *this;
```

<a id="sym-1708856"></a>

## boost::numeric::ublas::same_impl_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 273 · function

```
BOOST_UBLAS_INLINE T1 boost::numeric::ublas::same_impl_ex(const T1 & size1,const T2 & size2,const char * file,int line)
```

AST · строки 273–276

```
274 Вызывает BOOST_UBLAS_CHECK_EX (size1 == size2, file, line, bad_argument ())
275 Возвращает (size1 < size2)?(size1):(size2)
```

<a id="sym-1708857"></a>

## boost::numeric::ublas::same_impl_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/exception.hpp, строка 279 · function

```
BOOST_UBLAS_INLINE T boost::numeric::ublas::same_impl_ex(const T & size1,const T & size2,const char * file,int line)
```

AST · строки 279–282

```
280 Вызывает BOOST_UBLAS_CHECK_EX (size1 == size2, file, line, bad_argument ())
281 Возвращает (std::min) (size1, size2)
```

<a id="sym-1708858"></a>

## boost::numeric::ublas::c_array_view::c_array_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 56 · function

```
boost::numeric::ublas::c_array_view::c_array_view(size_type size,array_type data)
```

AST · строки 56–58

```
56 Инициализирует — : size_(size), data_(data)
58 Пустое тело функции.
```

<a id="sym-1708859"></a>

## boost::numeric::ublas::c_array_view::~c_array_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 60 · function

```
boost::numeric::ublas::c_array_view::~c_array_view()
```

AST · строки 60–61

```
61 Пустое тело функции.
```

<a id="sym-1708860"></a>

## boost::numeric::ublas::c_array_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 68 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_array_view::size() const
```

AST · строки 68–70

```
69 Возвращает size_
```

<a id="sym-1708861"></a>

## boost::numeric::ublas::c_array_view::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 73 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_array_view::operator [] (size_type i) const
```

AST · строки 73–76

```
74 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
75 Возвращает data_ [i]
```

<a id="sym-1708862"></a>

## boost::numeric::ublas::c_array_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 79 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_array_view::begin() const
```

AST · строки 79–81

```
80 Возвращает data_
```

<a id="sym-1708863"></a>

## boost::numeric::ublas::c_array_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 83 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_array_view::end() const
```

AST · строки 83–85

```
84 Возвращает data_ + size_
```

<a id="sym-1708864"></a>

## boost::numeric::ublas::c_array_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::c_array_view::rbegin() const
```

AST · строки 88–90

```
89 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1708865"></a>

## boost::numeric::ublas::c_array_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::c_array_view::rend() const
```

AST · строки 92–94

```
93 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1708866"></a>

## boost::numeric::ublas::compressed_matrix_view::compressed_matrix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 175 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix_view::compressed_matrix_view()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1708867"></a>

## boost::numeric::ublas::compressed_matrix_view::compressed_matrix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 179 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix_view::compressed_matrix_view(index_type n_rows,index_type n_cols,array_size_type nnz,const rowptr_array_type & iptr,const index_array_type & jptr,const value_array_type & values)
```

AST · строки 179–190

```
182 Инициализирует — : matrix_expression<self_type> (), size1_ (n_rows), size2_ (n_cols), nnz_ (nnz), index1_data_ (iptr), index2_data_ (jptr), value_data_ (values)
189 Вызывает storage_invariants ()
```

<a id="sym-1708868"></a>

## boost::numeric::ublas::compressed_matrix_view::compressed_matrix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 193 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix_view::compressed_matrix_view(const compressed_matrix_view & o)
```

AST · строки 193–199

```
193 Инициализирует — : size1_(o.size1_), size2_(o.size2_), nnz_(o.nnz_), index1_data_(o.index1_data_), index2_data_(o.index2_data_), value_data_(o.value_data_)
199 Пустое тело функции.
```

<a id="sym-1708869"></a>

## boost::numeric::ublas::compressed_matrix_view::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 216 · function

```
index_type boost::numeric::ublas::compressed_matrix_view::size1() const
```

AST · строки 216–218

```
217 Возвращает size1_
```

<a id="sym-1708870"></a>

## boost::numeric::ublas::compressed_matrix_view::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 221 · function

```
index_type boost::numeric::ublas::compressed_matrix_view::size2() const
```

AST · строки 221–223

```
222 Возвращает size2_
```

<a id="sym-1708871"></a>

## boost::numeric::ublas::compressed_matrix_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 226 · function

```
value_type boost::numeric::ublas::compressed_matrix_view::operator ()(index_type i,index_type j) const
```

AST · строки 226–233

```
227 Объявляет — const_pointer p = find_element(i,j);
228 Если (!p)
229   Возвращает zero_
230 Иначе
231   Возвращает *p
```

<a id="sym-1708872"></a>

## boost::numeric::ublas::compressed_matrix_view::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 241 · function

```
const_pointer boost::numeric::ublas::compressed_matrix_view::find_element(index_type i,index_type j) const
```

AST · строки 241–255

```
242 Объявляет — index_type element1 (layout_type::index_M (i, j));
243 Объявляет — index_type element2 (layout_type::index_m (i, j));
245 Объявляет — const array_size_type itv = zero_based( index1_data_[element1] );
246 Объявляет — const array_size_type itv_next = zero_based( index1_data_[element1+1] );
248 Объявляет — const_subiterator_type it_start = boost::next(vector_view_traits<index_array_type>::begin(index2_data_),itv);
249 Объявляет — const_subiterator_type it_end = boost::next(vector_view_traits<index_array_type>::begin(index2_data_),itv_next);
250 Объявляет — const_subiterator_type it = find_index_in_row(it_start, it_end, element2) ;
252 Если (it == it_end || *it != k_based (element2))
253   Возвращает 0
254 Возвращает &value_data_ [it - vector_view_traits<index_array_type>::begin(index2_data_)]
```

<a id="sym-1708873"></a>

## boost::numeric::ublas::compressed_matrix_view::find_index_in_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 257 · function

```
const_subiterator_type boost::numeric::ublas::compressed_matrix_view::find_index_in_row(const_subiterator_type it_start,const_subiterator_type it_end,index_type index) const
```

AST · строки 257–263

```
260 Возвращает std::lower_bound( it_start , it_end , k_based (index) )
```

<a id="sym-1708874"></a>

## boost::numeric::ublas::compressed_matrix_view::storage_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 267 · function

```
void boost::numeric::ublas::compressed_matrix_view::storage_invariants() const
```

AST · строки 267–269

```
268 Вызывает BOOST_UBLAS_CHECK (index1_data_ [layout_type::size_M (size1_, size2_)] == k_based (nnz_), external_logic ())
```

<a id="sym-1708875"></a>

## boost::numeric::ublas::compressed_matrix_view::zero_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 283 · function

```
BOOST_UBLAS_INLINE index_type boost::numeric::ublas::compressed_matrix_view::zero_based(index_type k_based_index)
```

AST · строки 283–285

```
284 Возвращает k_based_index - IB
```

<a id="sym-1708876"></a>

## boost::numeric::ublas::compressed_matrix_view::k_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 287 · function

```
BOOST_UBLAS_INLINE index_type boost::numeric::ublas::compressed_matrix_view::k_based(index_type zero_based_index)
```

AST · строки 287–289

```
288 Возвращает zero_based_index + IB
```

<a id="sym-1708877"></a>

## boost::numeric::ublas::make_compressed_matrix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/experimental/sparse_view.hpp, строка 304 · function

```
compressed_matrix_view<L,IB,IA,JA,TA> boost::numeric::ublas::make_compressed_matrix_view(typename vector_view_traits<JA>::value_type n_rows,typename vector_view_traits<JA>::value_type n_cols,typename vector_view_traits<JA>::size_type nnz,const IA & ia,const JA & ja,const TA & ta)
```

AST · строки 304–313

```
311 Возвращает compressed_matrix_view<L,IB,IA,JA,TA>(n_rows, n_cols, nnz, ia, ja, ta)
```

<a id="sym-1708878"></a>

## boost::numeric::ublas::ublas_expression::ublas_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 41 · function

```
boost::numeric::ublas::ublas_expression::ublas_expression()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1708879"></a>

## boost::numeric::ublas::ublas_expression::~ublas_expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 42 · function

```
boost::numeric::ublas::ublas_expression::~ublas_expression()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1708880"></a>

## boost::numeric::ublas::ublas_expression::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 44 · prototype

```
const ublas_expression & boost::numeric::ublas::ublas_expression::operator =(const ublas_expression &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1708881"></a>

## boost::numeric::ublas::scalar_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 66 · function

```
BOOST_UBLAS_INLINE const expression_type & boost::numeric::ublas::scalar_expression::operator () () const
```

Границы Ctags · строки 66–68

```
67 Возвращает *static_cast<const expression_type *> (this)
```

<a id="sym-1708882"></a>

## boost::numeric::ublas::scalar_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 70 · function

```
BOOST_UBLAS_INLINE expression_type & boost::numeric::ublas::scalar_expression::operator () ()
```

Границы Ctags · строки 70–72

```
71 Возвращает *static_cast<expression_type *> (this)
```

<a id="sym-1708883"></a>

## boost::numeric::ublas::scalar_reference::scalar_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 91 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_reference::scalar_reference(reference t)
```

AST · строки 91–92

```
91 Инициализирует — : t_ (t)
92 Пустое тело функции.
```

<a id="sym-1708884"></a>

## boost::numeric::ublas::scalar_reference::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 96 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_reference::operator value_type() const
```

Границы Ctags · строки 96–98

```
97 Возвращает t_
```

<a id="sym-1708885"></a>

## boost::numeric::ublas::scalar_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 102 · function

```
BOOST_UBLAS_INLINE scalar_reference & boost::numeric::ublas::scalar_reference::operator =(const scalar_reference & s)
```

Границы Ctags · строки 102–105

```
103 Записывает в t_ значение s.t_
104 Возвращает *this
```

<a id="sym-1708886"></a>

## boost::numeric::ublas::scalar_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 108 · function

```
BOOST_UBLAS_INLINE scalar_reference & boost::numeric::ublas::scalar_reference::operator =(const scalar_expression<AE> & ae)
```

Границы Ctags · строки 108–111

```
109 Записывает в t_ значение ae
110 Возвращает *this
```

<a id="sym-1708887"></a>

## boost::numeric::ublas::scalar_reference::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 115 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_reference::same_closure(const scalar_reference & sr) const
```

AST · строки 115–117

```
116 Возвращает &t_ == &sr.t_
```

<a id="sym-1708888"></a>

## boost::numeric::ublas::scalar_value::scalar_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 139 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_value::scalar_value()
```

AST · строки 139–140

```
139 Инициализирует — : t_ ()
140 Пустое тело функции.
```

<a id="sym-1708889"></a>

## boost::numeric::ublas::scalar_value::scalar_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 142 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_value::scalar_value(const value_type & t)
```

AST · строки 142–143

```
142 Инициализирует — : t_ (t)
143 Пустое тело функции.
```

<a id="sym-1708890"></a>

## boost::numeric::ublas::scalar_value::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 146 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_value::operator value_type() const
```

Границы Ctags · строки 146–148

```
147 Возвращает t_
```

<a id="sym-1708891"></a>

## boost::numeric::ublas::scalar_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 152 · function

```
BOOST_UBLAS_INLINE scalar_value & boost::numeric::ublas::scalar_value::operator =(const scalar_value & s)
```

Границы Ctags · строки 152–155

```
153 Записывает в t_ значение s.t_
154 Возвращает *this
```

<a id="sym-1708892"></a>

## boost::numeric::ublas::scalar_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 158 · function

```
BOOST_UBLAS_INLINE scalar_value & boost::numeric::ublas::scalar_value::operator =(const scalar_expression<AE> & ae)
```

Границы Ctags · строки 158–161

```
159 Записывает в t_ значение ae
160 Возвращает *this
```

<a id="sym-1708893"></a>

## boost::numeric::ublas::scalar_value::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 165 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_value::same_closure(const scalar_value & sv) const
```

AST · строки 165–167

```
166 Возвращает this == &sv
```

<a id="sym-1708894"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 193 · function

```
BOOST_UBLAS_INLINE const expression_type & boost::numeric::ublas::vector_expression::operator () () const
```

Границы Ctags · строки 193–195

```
194 Возвращает *static_cast<const expression_type *> (this)
```

<a id="sym-1708895"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 197 · function

```
BOOST_UBLAS_INLINE expression_type & boost::numeric::ublas::vector_expression::operator () ()
```

Границы Ctags · строки 197–199

```
198 Возвращает *static_cast<expression_type *> (this)
```

<a id="sym-1708896"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 213 · function

```
BOOST_UBLAS_INLINE const_vector_range_type boost::numeric::ublas::vector_expression::operator () (const default_range & r) const
```

AST · строки 213–215

```
214 Возвращает const_vector_range_type (operator () (), r)
```

<a id="sym-1708897"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 217 · function

```
BOOST_UBLAS_INLINE vector_range_type boost::numeric::ublas::vector_expression::operator () (const default_range & r)
```

AST · строки 217–219

```
218 Возвращает vector_range_type (operator () (), r)
```

<a id="sym-1708898"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 221 · function

```
BOOST_UBLAS_INLINE const_vector_slice_type boost::numeric::ublas::vector_expression::operator () (const default_slice & s) const
```

AST · строки 221–223

```
222 Возвращает const_vector_slice_type (operator () (), s)
```

<a id="sym-1708899"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 225 · function

```
BOOST_UBLAS_INLINE vector_slice_type boost::numeric::ublas::vector_expression::operator () (const default_slice & s)
```

AST · строки 225–227

```
226 Возвращает vector_slice_type (operator () (), s)
```

<a id="sym-1708900"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 230 · function

```
BOOST_UBLAS_INLINE const vector_indirect<const E,indirect_array<A>> boost::numeric::ublas::vector_expression::operator () (const indirect_array<A> & ia) const
```

AST · строки 230–232

```
231 Возвращает vector_indirect<const E, indirect_array<A> > (operator () (), ia)
```

<a id="sym-1708901"></a>

## boost::numeric::ublas::vector_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 235 · function

```
BOOST_UBLAS_INLINE vector_indirect<E,indirect_array<A>> boost::numeric::ublas::vector_expression::operator () (const indirect_array<A> & ia)
```

AST · строки 235–237

```
236 Возвращает vector_indirect<E, indirect_array<A> > (operator () (), ia)
```

<a id="sym-1708902"></a>

## boost::numeric::ublas::vector_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 240 · function

```
BOOST_UBLAS_INLINE const_vector_range_type boost::numeric::ublas::vector_expression::project(const default_range & r) const
```

AST · строки 240–242

```
241 Возвращает const_vector_range_type (operator () (), r)
```

<a id="sym-1708903"></a>

## boost::numeric::ublas::vector_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE vector_range_type boost::numeric::ublas::vector_expression::project(const default_range & r)
```

AST · строки 244–246

```
245 Возвращает vector_range_type (operator () (), r)
```

<a id="sym-1708904"></a>

## boost::numeric::ublas::vector_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 248 · function

```
BOOST_UBLAS_INLINE const_vector_slice_type boost::numeric::ublas::vector_expression::project(const default_slice & s) const
```

AST · строки 248–250

```
249 Возвращает const_vector_slice_type (operator () (), s)
```

<a id="sym-1708905"></a>

## boost::numeric::ublas::vector_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 252 · function

```
BOOST_UBLAS_INLINE vector_slice_type boost::numeric::ublas::vector_expression::project(const default_slice & s)
```

AST · строки 252–254

```
253 Возвращает vector_slice_type (operator () (), s)
```

<a id="sym-1708906"></a>

## boost::numeric::ublas::vector_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 257 · function

```
BOOST_UBLAS_INLINE const vector_indirect<const E,indirect_array<A>> boost::numeric::ublas::vector_expression::project(const indirect_array<A> & ia) const
```

AST · строки 257–259

```
258 Возвращает vector_indirect<const E, indirect_array<A> > (operator () (), ia)
```

<a id="sym-1708907"></a>

## boost::numeric::ublas::vector_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 262 · function

```
BOOST_UBLAS_INLINE vector_indirect<E,indirect_array<A>> boost::numeric::ublas::vector_expression::project(const indirect_array<A> & ia)
```

AST · строки 262–264

```
263 Возвращает vector_indirect<E, indirect_array<A> > (operator () (), ia)
```

<a id="sym-1708908"></a>

## boost::numeric::ublas::vector_container::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 284 · function

```
BOOST_UBLAS_INLINE const container_type & boost::numeric::ublas::vector_container::operator () () const
```

Границы Ctags · строки 284–286

```
285 Возвращает *static_cast<const container_type *> (this)
```

<a id="sym-1708909"></a>

## boost::numeric::ublas::vector_container::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 288 · function

```
BOOST_UBLAS_INLINE container_type & boost::numeric::ublas::vector_container::operator () ()
```

Границы Ctags · строки 288–290

```
289 Возвращает *static_cast<container_type *> (this)
```

<a id="sym-1708910"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 319 · function

```
BOOST_UBLAS_INLINE const expression_type & boost::numeric::ublas::matrix_expression::operator () () const
```

Границы Ctags · строки 319–321

```
320 Возвращает *static_cast<const expression_type *> (this)
```

<a id="sym-1708911"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 323 · function

```
BOOST_UBLAS_INLINE expression_type & boost::numeric::ublas::matrix_expression::operator () ()
```

Границы Ctags · строки 323–325

```
324 Возвращает *static_cast<expression_type *> (this)
```

<a id="sym-1708912"></a>

## boost::numeric::ublas::matrix_expression::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 348 · function

```
BOOST_UBLAS_INLINE const_matrix_row_type boost::numeric::ublas::matrix_expression::operator [] (std::size_t i) const
```

AST · строки 348–350

```
349 Возвращает const_matrix_row_type (operator () (), i)
```

<a id="sym-1708913"></a>

## boost::numeric::ublas::matrix_expression::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 352 · function

```
BOOST_UBLAS_INLINE matrix_row_type boost::numeric::ublas::matrix_expression::operator [] (std::size_t i)
```

AST · строки 352–354

```
353 Возвращает matrix_row_type (operator () (), i)
```

<a id="sym-1708914"></a>

## boost::numeric::ublas::matrix_expression::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 356 · function

```
BOOST_UBLAS_INLINE const_matrix_row_type boost::numeric::ublas::matrix_expression::row(std::size_t i) const
```

AST · строки 356–358

```
357 Возвращает const_matrix_row_type (operator () (), i)
```

<a id="sym-1708915"></a>

## boost::numeric::ublas::matrix_expression::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 360 · function

```
BOOST_UBLAS_INLINE matrix_row_type boost::numeric::ublas::matrix_expression::row(std::size_t i)
```

AST · строки 360–362

```
361 Возвращает matrix_row_type (operator () (), i)
```

<a id="sym-1708916"></a>

## boost::numeric::ublas::matrix_expression::column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 364 · function

```
BOOST_UBLAS_INLINE const_matrix_column_type boost::numeric::ublas::matrix_expression::column(std::size_t j) const
```

AST · строки 364–366

```
365 Возвращает const_matrix_column_type (operator () (), j)
```

<a id="sym-1708917"></a>

## boost::numeric::ublas::matrix_expression::column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 368 · function

```
BOOST_UBLAS_INLINE matrix_column_type boost::numeric::ublas::matrix_expression::column(std::size_t j)
```

AST · строки 368–370

```
369 Возвращает matrix_column_type (operator () (), j)
```

<a id="sym-1708918"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 373 · function

```
BOOST_UBLAS_INLINE const_matrix_range_type boost::numeric::ublas::matrix_expression::operator () (const default_range & r1,const default_range & r2) const
```

AST · строки 373–375

```
374 Возвращает const_matrix_range_type (operator () (), r1, r2)
```

<a id="sym-1708919"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 377 · function

```
BOOST_UBLAS_INLINE matrix_range_type boost::numeric::ublas::matrix_expression::operator () (const default_range & r1,const default_range & r2)
```

AST · строки 377–379

```
378 Возвращает matrix_range_type (operator () (), r1, r2)
```

<a id="sym-1708920"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 381 · function

```
BOOST_UBLAS_INLINE const_matrix_slice_type boost::numeric::ublas::matrix_expression::operator () (const default_slice & s1,const default_slice & s2) const
```

AST · строки 381–383

```
382 Возвращает const_matrix_slice_type (operator () (), s1, s2)
```

<a id="sym-1708921"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 385 · function

```
BOOST_UBLAS_INLINE matrix_slice_type boost::numeric::ublas::matrix_expression::operator () (const default_slice & s1,const default_slice & s2)
```

AST · строки 385–387

```
386 Возвращает matrix_slice_type (operator () (), s1, s2)
```

<a id="sym-1708922"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 390 · function

```
BOOST_UBLAS_INLINE const matrix_indirect<const E,indirect_array<A>> boost::numeric::ublas::matrix_expression::operator () (const indirect_array<A> & ia1,const indirect_array<A> & ia2) const
```

AST · строки 390–392

```
391 Возвращает matrix_indirect<const E, indirect_array<A> > (operator () (), ia1, ia2)
```

<a id="sym-1708923"></a>

## boost::numeric::ublas::matrix_expression::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 395 · function

```
BOOST_UBLAS_INLINE matrix_indirect<E,indirect_array<A>> boost::numeric::ublas::matrix_expression::operator () (const indirect_array<A> & ia1,const indirect_array<A> & ia2)
```

AST · строки 395–397

```
396 Возвращает matrix_indirect<E, indirect_array<A> > (operator () (), ia1, ia2)
```

<a id="sym-1708924"></a>

## boost::numeric::ublas::matrix_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 400 · function

```
BOOST_UBLAS_INLINE const_matrix_range_type boost::numeric::ublas::matrix_expression::project(const default_range & r1,const default_range & r2) const
```

AST · строки 400–402

```
401 Возвращает const_matrix_range_type (operator () (), r1, r2)
```

<a id="sym-1708925"></a>

## boost::numeric::ublas::matrix_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 404 · function

```
BOOST_UBLAS_INLINE matrix_range_type boost::numeric::ublas::matrix_expression::project(const default_range & r1,const default_range & r2)
```

AST · строки 404–406

```
405 Возвращает matrix_range_type (operator () (), r1, r2)
```

<a id="sym-1708926"></a>

## boost::numeric::ublas::matrix_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 408 · function

```
BOOST_UBLAS_INLINE const_matrix_slice_type boost::numeric::ublas::matrix_expression::project(const default_slice & s1,const default_slice & s2) const
```

AST · строки 408–410

```
409 Возвращает const_matrix_slice_type (operator () (), s1, s2)
```

<a id="sym-1708927"></a>

## boost::numeric::ublas::matrix_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 412 · function

```
BOOST_UBLAS_INLINE matrix_slice_type boost::numeric::ublas::matrix_expression::project(const default_slice & s1,const default_slice & s2)
```

AST · строки 412–414

```
413 Возвращает matrix_slice_type (operator () (), s1, s2)
```

<a id="sym-1708928"></a>

## boost::numeric::ublas::matrix_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 417 · function

```
BOOST_UBLAS_INLINE const matrix_indirect<const E,indirect_array<A>> boost::numeric::ublas::matrix_expression::project(const indirect_array<A> & ia1,const indirect_array<A> & ia2) const
```

AST · строки 417–419

```
418 Возвращает matrix_indirect<const E, indirect_array<A> > (operator () (), ia1, ia2)
```

<a id="sym-1708929"></a>

## boost::numeric::ublas::matrix_expression::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 422 · function

```
BOOST_UBLAS_INLINE matrix_indirect<E,indirect_array<A>> boost::numeric::ublas::matrix_expression::project(const indirect_array<A> & ia1,const indirect_array<A> & ia2)
```

AST · строки 422–424

```
423 Возвращает matrix_indirect<E, indirect_array<A> > (operator () (), ia1, ia2)
```

<a id="sym-1708930"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 434 · function

```
BOOST_UBLAS_INLINE typename I::dual_iterator_type boost::numeric::ublas::begin(const I & it,iterator1_tag)
```

AST · строки 434–436

```
435 Возвращает it ().find2 (1, it.index1 (), 0)
```

<a id="sym-1708931"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 439 · function

```
BOOST_UBLAS_INLINE typename I::dual_iterator_type boost::numeric::ublas::end(const I & it,iterator1_tag)
```

AST · строки 439–441

```
440 Возвращает it ().find2 (1, it.index1 (), it ().size2 ())
```

<a id="sym-1708932"></a>

## boost::numeric::ublas::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 444 · function

```
BOOST_UBLAS_INLINE typename I::dual_reverse_iterator_type boost::numeric::ublas::rbegin(const I & it,iterator1_tag)
```

AST с фрагментами · строки 444–446

```
445 Возвращает typename I::dual_reverse_iterator_type (end (it, iterator1_tag ()))
```

<a id="sym-1708933"></a>

## boost::numeric::ublas::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 449 · function

```
BOOST_UBLAS_INLINE typename I::dual_reverse_iterator_type boost::numeric::ublas::rend(const I & it,iterator1_tag)
```

AST с фрагментами · строки 449–451

```
450 Возвращает typename I::dual_reverse_iterator_type (begin (it, iterator1_tag ()))
```

<a id="sym-1708934"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 455 · function

```
BOOST_UBLAS_INLINE typename I::dual_iterator_type boost::numeric::ublas::begin(const I & it,iterator2_tag)
```

AST · строки 455–457

```
456 Возвращает it ().find1 (1, 0, it.index2 ())
```

<a id="sym-1708935"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 460 · function

```
BOOST_UBLAS_INLINE typename I::dual_iterator_type boost::numeric::ublas::end(const I & it,iterator2_tag)
```

AST · строки 460–462

```
461 Возвращает it ().find1 (1, it ().size1 (), it.index2 ())
```

<a id="sym-1708936"></a>

## boost::numeric::ublas::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 465 · function

```
BOOST_UBLAS_INLINE typename I::dual_reverse_iterator_type boost::numeric::ublas::rbegin(const I & it,iterator2_tag)
```

AST с фрагментами · строки 465–467

```
466 Возвращает typename I::dual_reverse_iterator_type (end (it, iterator2_tag ()))
```

<a id="sym-1708937"></a>

## boost::numeric::ublas::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE typename I::dual_reverse_iterator_type boost::numeric::ublas::rend(const I & it,iterator2_tag)
```

AST с фрагментами · строки 470–472

```
471 Возвращает typename I::dual_reverse_iterator_type (begin (it, iterator2_tag ()))
```

<a id="sym-1708938"></a>

## boost::numeric::ublas::matrix_container::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 491 · function

```
BOOST_UBLAS_INLINE const container_type & boost::numeric::ublas::matrix_container::operator () () const
```

Границы Ctags · строки 491–493

```
492 Возвращает *static_cast<const container_type *> (this)
```

<a id="sym-1708939"></a>

## boost::numeric::ublas::matrix_container::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/expression_types.hpp, строка 495 · function

```
BOOST_UBLAS_INLINE container_type & boost::numeric::ublas::matrix_container::operator () ()
```

Границы Ctags · строки 495–497

```
496 Возвращает *static_cast<container_type *> (this)
```

<a id="sym-1708940"></a>

## boost::numeric::ublas::scalar_identity::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 60 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_identity::apply(argument_type t)
```

AST · строки 60–62

```
61 Возвращает t
```

<a id="sym-1708941"></a>

## boost::numeric::ublas::scalar_negate::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 71 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_negate::apply(argument_type t)
```

AST · строки 71–73

```
72 Возвращает - t
```

<a id="sym-1708942"></a>

## boost::numeric::ublas::scalar_conj::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 83 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_conj::apply(argument_type t)
```

AST · строки 83–85

```
84 Возвращает type_traits<value_type>::conj (t)
```

<a id="sym-1708943"></a>

## boost::numeric::ublas::scalar_real::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 104 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_real::apply(argument_type t)
```

AST · строки 104–106

```
105 Возвращает type_traits<value_type>::real (t)
```

<a id="sym-1708944"></a>

## boost::numeric::ublas::scalar_imag::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 116 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_imag::apply(argument_type t)
```

AST · строки 116–118

```
117 Возвращает type_traits<value_type>::imag (t)
```

<a id="sym-1708945"></a>

## boost::numeric::ublas::scalar_plus::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 137 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_plus::apply(argument1_type t1,argument2_type t2)
```

AST · строки 137–139

```
138 Возвращает t1 + t2
```

<a id="sym-1708946"></a>

## boost::numeric::ublas::scalar_minus::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 149 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_minus::apply(argument1_type t1,argument2_type t2)
```

AST · строки 149–151

```
150 Возвращает t1 - t2
```

<a id="sym-1708947"></a>

## boost::numeric::ublas::scalar_multiplies::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 161 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_multiplies::apply(argument1_type t1,argument2_type t2)
```

AST · строки 161–163

```
162 Возвращает t1 * t2
```

<a id="sym-1708948"></a>

## boost::numeric::ublas::scalar_divides::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 173 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::scalar_divides::apply(argument1_type t1,argument2_type t2)
```

AST · строки 173–175

```
174 Возвращает t1 / t2
```

<a id="sym-1708949"></a>

## boost::numeric::ublas::scalar_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 200 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_assign::apply(argument1_type t1,argument2_type t2)
```

Выполняет присваивание t1 из t2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–202

```
201 Записывает в t1 значение t2
```

<a id="sym-1708950"></a>

## boost::numeric::ublas::scalar_plus_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 227 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_plus_assign::apply(argument1_type t1,argument2_type t2)
```

AST · строки 227–229

```
228 Обновляет t1 операцией += с t2
```

<a id="sym-1708951"></a>

## boost::numeric::ublas::scalar_minus_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 254 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_minus_assign::apply(argument1_type t1,argument2_type t2)
```

AST · строки 254–256

```
255 Обновляет t1 операцией -= с t2
```

<a id="sym-1708952"></a>

## boost::numeric::ublas::scalar_multiplies_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 277 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_multiplies_assign::apply(argument1_type t1,argument2_type t2)
```

AST · строки 277–279

```
278 Обновляет t1 операцией *= с t2
```

<a id="sym-1708953"></a>

## boost::numeric::ublas::scalar_divides_assign::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_divides_assign::apply(argument1_type t1,argument2_type t2)
```

AST · строки 294–296

```
295 Обновляет t1 операцией /= с t2
```

<a id="sym-1708954"></a>

## boost::numeric::ublas::scalar_swap::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 319 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_swap::apply(argument1_type t1,argument2_type t2)
```

AST · строки 319–321

```
320 Вызывает std::swap (t1, t2)
```

<a id="sym-1708955"></a>

## boost::numeric::ublas::vector_sum::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 346 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_sum::apply(const vector_expression<E> & e)
```

AST · строки 346–353

```
347 Объявляет — result_type t = result_type (0);
348 Операция — typedef typename E::size_type vector_size_type;
349 Объявляет — vector_size_type size (e ().size ());
350 Цикл — for (vector_size_type i = 0; i < size; ++ i)
351   Обновляет t операцией += с e () (i)
352 Возвращает t
```

<a id="sym-1708956"></a>

## boost::numeric::ublas::vector_sum::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 357 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_sum::apply(D size,I it)
```

AST · строки 357–362

```
358 Объявляет — result_type t = result_type (0);
359 Цикл с условием — while (-- size >= 0)
360   Операция — t += *it, ++ it
361 Возвращает t
```

<a id="sym-1708957"></a>

## boost::numeric::ublas::vector_sum::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 366 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_sum::apply(I it,const I & it_end)
```

AST · строки 366–371

```
367 Объявляет — result_type t = result_type (0);
368 Цикл с условием — while (it != it_end)
369   Операция — t += *it, ++ it
370 Возвращает t
```

<a id="sym-1708958"></a>

## boost::numeric::ublas::vector_norm_1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 391 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_1::apply(const vector_expression<E> & e)
```

AST · строки 391–400

```
392 Объявляет — real_type t = real_type ();
393 Операция — typedef typename E::size_type vector_size_type;
394 Объявляет — vector_size_type size (e ().size ());
395 Цикл — for (vector_size_type i = 0; i < size; ++ i)
396   Объявляет — real_type u (type_traits<value_type>::type_abs (e () (i)));
397   Обновляет t операцией += с u
399 Возвращает t
```

<a id="sym-1708959"></a>

## boost::numeric::ublas::vector_norm_1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 404 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_1::apply(D size,I it)
```

AST · строки 404–412

```
405 Объявляет — real_type t = real_type ();
406 Цикл с условием — while (-- size >= 0)
407   Объявляет — real_type u (type_traits<value_type>::norm_1 (*it));
408   Обновляет t операцией += с u
409   Операция — ++ it
411 Возвращает t
```

<a id="sym-1708960"></a>

## boost::numeric::ublas::vector_norm_1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 416 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_1::apply(I it,const I & it_end)
```

AST · строки 416–424

```
417 Объявляет — real_type t = real_type ();
418 Цикл с условием — while (it != it_end)
419   Объявляет — real_type u (type_traits<value_type>::norm_1 (*it));
420   Обновляет t операцией += с u
421   Операция — ++ it
423 Возвращает t
```

<a id="sym-1708961"></a>

## boost::numeric::ublas::vector_norm_2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 435 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_2::apply(const vector_expression<E> & e)
```

AST · строки 435–462

```
436 Операция — typedef typename E::size_type vector_size_type;
437 Объявляет — vector_size_type size (e ().size ());
438 Ветка препроцессора — #ifndef BOOST_UBLAS_SCALED_NORM
439   Объявляет — real_type t = real_type ();
440   Цикл — for (vector_size_type i = 0; i < size; ++ i)
441     Объявляет — real_type u (type_traits<value_type>::norm_2 (e () (i)));
442     Обновляет t операцией += с u * u
444   Возвращает static_cast<result_type>(type_traits<real_type>::type_sqrt (t))
445   Ветка препроцессора — #else
446     Объявляет — real_type scale = real_type ();
447     Объявляет — real_type sum_squares (1);
448     Цикл — for (vector_size_type i = 0; i < size; ++ i)
449       Объявляет — real_type u (type_traits<value_type>::norm_2 (e () (i)));
450       Если ( real_type () /* zero */ == u )
450         Переходит к следующей итерации — continue;
451       Если (scale < u)
452         Объявляет — real_type v (scale / u);
453         Записывает в sum_squares значение sum_squares * v * v + real_type (1)
454         Записывает в scale значение u
455       Иначе
456         Объявляет — real_type v (u / scale);
457         Обновляет sum_squares операцией += с v * v
460     Возвращает static_cast<result_type>(scale * type_traits<real_type>::type_sqrt (sum_squares))
```

<a id="sym-1708962"></a>

## boost::numeric::ublas::vector_norm_2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_2::apply(D size,I it)
```

AST · строки 466–492

```
467 Ветка препроцессора — #ifndef BOOST_UBLAS_SCALED_NORM
468   Объявляет — real_type t = real_type ();
469   Цикл с условием — while (-- size >= 0)
470     Объявляет — real_type u (type_traits<value_type>::norm_2 (*it));
471     Обновляет t операцией += с u * u
472     Операция — ++ it
474   Возвращает static_cast<result_type>(type_traits<real_type>::type_sqrt (t))
475   Ветка препроцессора — #else
476     Объявляет — real_type scale = real_type ();
477     Объявляет — real_type sum_squares (1);
478     Цикл с условием — while (-- size >= 0)
479       Объявляет — real_type u (type_traits<value_type>::norm_2 (*it));
480       Если (scale < u)
481         Объявляет — real_type v (scale / u);
482         Записывает в sum_squares значение sum_squares * v * v + real_type (1)
483         Записывает в scale значение u
484       Иначе
485         Объявляет — real_type v (u / scale);
486         Обновляет sum_squares операцией += с v * v
488       Операция — ++ it
490     Возвращает static_cast<result_type>(scale * type_traits<real_type>::type_sqrt (sum_squares))
```

<a id="sym-1708963"></a>

## boost::numeric::ublas::vector_norm_2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 496 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_2::apply(I it,const I & it_end)
```

AST · строки 496–522

```
497 Ветка препроцессора — #ifndef BOOST_UBLAS_SCALED_NORM
498   Объявляет — real_type t = real_type ();
499   Цикл с условием — while (it != it_end)
500     Объявляет — real_type u (type_traits<value_type>::norm_2 (*it));
501     Обновляет t операцией += с u * u
502     Операция — ++ it
504   Возвращает static_cast<result_type>(type_traits<real_type>::type_sqrt (t))
505   Ветка препроцессора — #else
506     Объявляет — real_type scale = real_type ();
507     Объявляет — real_type sum_squares (1);
508     Цикл с условием — while (it != it_end)
509       Объявляет — real_type u (type_traits<value_type>::norm_2 (*it));
510       Если (scale < u)
511         Объявляет — real_type v (scale / u);
512         Записывает в sum_squares значение sum_squares * v * v + real_type (1)
513         Записывает в scale значение u
514       Иначе
515         Объявляет — real_type v (u / scale);
516         Обновляет sum_squares операцией += с v * v
518       Операция — ++ it
520     Возвращает static_cast<result_type>(scale * type_traits<real_type>::type_sqrt (sum_squares))
```

<a id="sym-1708964"></a>

## boost::numeric::ublas::vector_norm_2_square::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 534 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_2_square::apply(const vector_expression<E> & e)
```

AST · строки 534–543

```
535 Объявляет — real_type t = real_type ();
536 Операция — typedef typename E::size_type vector_size_type;
537 Объявляет — vector_size_type size (e ().size ());
538 Цикл — for (vector_size_type i = 0; i < size; ++ i)
539   Объявляет — real_type u (type_traits<value_type>::norm_2 (e () (i)));
540   Обновляет t операцией += с u * u
542 Возвращает t
```

<a id="sym-1708965"></a>

## boost::numeric::ublas::vector_norm_2_square::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 547 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_2_square::apply(D size,I it)
```

AST · строки 547–555

```
548 Объявляет — real_type t = real_type ();
549 Цикл с условием — while (-- size >= 0)
550   Объявляет — real_type u (type_traits<value_type>::norm_2 (*it));
551   Обновляет t операцией += с u * u
552   Операция — ++ it
554 Возвращает t
```

<a id="sym-1708966"></a>

## boost::numeric::ublas::vector_norm_2_square::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 559 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_2_square::apply(I it,const I & it_end)
```

AST · строки 559–567

```
560 Объявляет — real_type t = real_type ();
561 Цикл с условием — while (it != it_end)
562   Объявляет — real_type u (type_traits<value_type>::norm_2 (*it));
563   Обновляет t операцией += с u * u
564   Операция — ++ it
566 Возвращает t
```

<a id="sym-1708967"></a>

## boost::numeric::ublas::vector_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 579 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_inf::apply(const vector_expression<E> & e)
```

AST · строки 579–589

```
580 Объявляет — real_type t = real_type ();
581 Операция — typedef typename E::size_type vector_size_type;
582 Объявляет — vector_size_type size (e ().size ());
583 Цикл — for (vector_size_type i = 0; i < size; ++ i)
584   Объявляет — real_type u (type_traits<value_type>::norm_inf (e () (i)));
585   Если (u > t)
586     Записывает в t значение u
588 Возвращает t
```

<a id="sym-1708968"></a>

## boost::numeric::ublas::vector_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 593 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_inf::apply(D size,I it)
```

AST · строки 593–602

```
594 Объявляет — real_type t = real_type ();
595 Цикл с условием — while (-- size >= 0)
596   Объявляет — real_type u (type_traits<value_type>::norm_inf (*it));
597   Если (u > t)
598     Записывает в t значение u
599   Операция — ++ it
601 Возвращает t
```

<a id="sym-1708969"></a>

## boost::numeric::ublas::vector_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 606 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_norm_inf::apply(I it,const I & it_end)
```

AST · строки 606–615

```
607 Объявляет — real_type t = real_type ();
608 Цикл с условием — while (it != it_end)
609   Объявляет — real_type u (type_traits<value_type>::norm_inf (*it));
610   Если (u > t)
611     Записывает в t значение u
612   Операция — ++ it
614 Возвращает t
```

<a id="sym-1708970"></a>

## boost::numeric::ublas::vector_index_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 635 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_index_norm_inf::apply(const vector_expression<E> & e)
```

AST · строки 635–649

```
637 Объявляет — result_type i_norm_inf (0);
638 Объявляет — real_type t = real_type ();
639 Операция — typedef typename E::size_type vector_size_type;
640 Объявляет — vector_size_type size (e ().size ());
641 Цикл — for (vector_size_type i = 0; i < size; ++ i)
642   Объявляет — real_type u (type_traits<value_type>::norm_inf (e () (i)));
643   Если (u > t)
644     Записывает в i_norm_inf значение i
645     Записывает в t значение u
648 Возвращает i_norm_inf
```

<a id="sym-1708971"></a>

## boost::numeric::ublas::vector_index_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 653 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_index_norm_inf::apply(D size,I it)
```

AST · строки 653–666

```
655 Объявляет — result_type i_norm_inf (0);
656 Объявляет — real_type t = real_type ();
657 Цикл с условием — while (-- size >= 0)
658   Объявляет — real_type u (type_traits<value_type>::norm_inf (*it));
659   Если (u > t)
660     Записывает в i_norm_inf значение it.index ()
661     Записывает в t значение u
663   Операция — ++ it
665 Возвращает i_norm_inf
```

<a id="sym-1708972"></a>

## boost::numeric::ublas::vector_index_norm_inf::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 670 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_index_norm_inf::apply(I it,const I & it_end)
```

AST · строки 670–683

```
672 Объявляет — result_type i_norm_inf (0);
673 Объявляет — real_type t = real_type ();
674 Цикл с условием — while (it != it_end)
675   Объявляет — real_type u (type_traits<value_type>::norm_inf (*it));
676   Если (u > t)
677     Записывает в i_norm_inf значение it.index ()
678     Записывает в t значение u
680   Операция — ++ it
682 Возвращает i_norm_inf
```

<a id="sym-1708973"></a>

## boost::numeric::ublas::vector_inner_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 701 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_inner_prod::apply(const vector_container<C1> & c1,const vector_container<C2> & c2)
```

AST · строки 701–731

```
703 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_SIMD
704   Объявляет — using namespace raw;
705   Операция — typedef typename C1::size_type vector_size_type;
706   Объявляет — vector_size_type size (BOOST_UBLAS_SAME (c1 ().size (), c2 ().size ()));
707   Объявляет — const typename V1::value_type *data1 = data_const (c1 ());
708   Объявляет — const typename V1::value_type *data2 = data_const (c2 ());
709   Объявляет — vector_size_type s1 = stride (c1 ());
710   Объявляет — vector_size_type s2 = stride (c2 ());
711   Объявляет — result_type t = result_type (0);
712   Если (s1 == 1 && s2 == 1)
713     Цикл — for (vector_size_type i = 0; i < size; ++ i)
714       Обновляет t операцией += с data1 [i] * data2 [i]
715   Иначе
715     Если (s2 == 1)
716       Цикл — for (vector_size_type i = 0, i1 = 0; i < size; ++ i, i1 += s1)
717         Обновляет t операцией += с data1 [i1] * data2 [i]
718     Иначе
718       Если (s1 == 1)
719         Цикл — for (vector_size_type i = 0, i2 = 0; i < size; ++ i, i2 += s2)
720           Обновляет t операцией += с data1 [i] * data2 [i2]
721       Иначе
722         Цикл — for (vector_size_type i = 0, i1 = 0, i2 = 0; i < size; ++ i, i1 += s1, i2 += s2)
723           Обновляет t операцией += с data1 [i1] * data2 [i2]
725   Возвращает t
726   Ветка препроцессора — #elif defined(BOOST_UBLAS_HAVE_BINDINGS)
727     Возвращает boost::numeric::bindings::atlas::dot (c1 (), c2 ())
728     Ветка препроцессора — #else
729       Возвращает apply (static_cast<const vector_expression<C1> > (c1), static_cast<const vector_expression<C2> > (c2))
```

<a id="sym-1708974"></a>

## boost::numeric::ublas::vector_inner_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 734 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_inner_prod::apply(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST с фрагментами · строки 734–747

```
736 Операция — typedef typename E1::size_type vector_size_type;
737 Объявляет — vector_size_type size (BOOST_UBLAS_SAME (e1 ().size (), e2 ().size ()));
738 Объявляет — result_type t = result_type (0);
739 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
740   Цикл — for (vector_size_type i = 0; i < size; ++ i)
741     Обновляет t операцией += с e1 () (i) * e2 () (i)
742   Ветка препроцессора — #else
743     Объявляет — vector_size_type i (0);
744     Вызывает DD (size, 4, r, (t += e1 () (i) * e2 () (i), ++ i))
746 Возвращает t
```

<a id="sym-1708975"></a>

## boost::numeric::ublas::vector_inner_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 751 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_inner_prod::apply(D size,I1 it1,I2 it2)
```

AST с фрагментами · строки 751–760

```
752 Объявляет — result_type t = result_type (0);
753 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
754   Цикл с условием — while (-- size >= 0)
755     Операция — t += *it1 * *it2, ++ it1, ++ it2
756   Ветка препроцессора — #else
757     Вызывает DD (size, 4, r, (t += *it1 * *it2, ++ it1, ++ it2))
759 Возвращает t
```

<a id="sym-1708976"></a>

## boost::numeric::ublas::vector_inner_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 764 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_inner_prod::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end)
```

AST · строки 764–790

```
765 Объявляет — result_type t = result_type (0);
766 Операция — typedef typename I1::difference_type vector_difference_type;
767 Объявляет — vector_difference_type it1_size (it1_end - it1);
768 Объявляет — vector_difference_type it2_size (it2_end - it2);
769 Объявляет — vector_difference_type diff (0);
770 Если (it1_size > 0 && it2_size > 0)
771   Записывает в diff значение it2.index () - it1.index ()
772 Если (diff != 0)
773   Объявляет — vector_difference_type size = (std::min) (diff, it1_size);
774   Если (size > 0)
775     Обновляет it1 операцией += с size
776     Обновляет it1_size операцией -= с size
777     Обновляет diff операцией -= с size
779   Записывает в size значение (std::min) (- diff, it2_size)
780   Если (size > 0)
781     Обновляет it2 операцией += с size
782     Обновляет it2_size операцией -= с size
783     Обновляет diff операцией += с size
786 Объявляет — vector_difference_type size ((std::min) (it1_size, it2_size));
787 Цикл с условием — while (-- size >= 0)
788   Операция — t += *it1 * *it2, ++ it1, ++ it2
789 Возвращает t
```

<a id="sym-1708977"></a>

## boost::numeric::ublas::vector_inner_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 794 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::vector_inner_prod::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,sparse_bidirectional_iterator_tag)
```

AST · строки 794–814

```
795 Объявляет — result_type t = result_type (0);
796 Если (it1 != it1_end && it2 != it2_end)
797   Цикл — for (;;)
798     Если (it1.index () == it2.index ())
799       Операция — t += *it1 * *it2, ++ it1, ++ it2
800       Если (it1 == it1_end || it2 == it2_end)
801         Выходит из ближайшего цикла или switch — break;
802     Иначе
802       Если (it1.index () < it2.index ())
803         Вызывает increment (it1, it1_end, it2.index () - it1.index ())
804         Если (it1 == it1_end)
805           Выходит из ближайшего цикла или switch — break;
806       Иначе
806         Если (it1.index () > it2.index ())
807           Вызывает increment (it2, it2_end, it1.index () - it2.index ())
808           Если (it2 == it2_end)
809             Выходит из ближайшего цикла или switch — break;
813 Возвращает t
```

<a id="sym-1708978"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 838 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(const matrix_container<C1> & c1,const vector_container<C2> & c2,size_type i)
```

AST · строки 838–868

```
841 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_SIMD
842   Объявляет — using namespace raw;
843   Объявляет — size_type size = BOOST_UBLAS_SAME (c1 ().size2 (), c2 ().size ());
844   Объявляет — const typename M1::value_type *data1 = data_const (c1 ()) + i * stride1 (c1 ());
845   Объявляет — const typename M2::value_type *data2 = data_const (c2 ());
846   Объявляет — size_type s1 = stride2 (c1 ());
847   Объявляет — size_type s2 = stride (c2 ());
848   Объявляет — result_type t = result_type (0);
849   Если (s1 == 1 && s2 == 1)
850     Цикл — for (size_type j = 0; j < size; ++ j)
851       Обновляет t операцией += с data1 [j] * data2 [j]
852   Иначе
852     Если (s2 == 1)
853       Цикл — for (size_type j = 0, j1 = 0; j < size; ++ j, j1 += s1)
854         Обновляет t операцией += с data1 [j1] * data2 [j]
855     Иначе
855       Если (s1 == 1)
856         Цикл — for (size_type j = 0, j2 = 0; j < size; ++ j, j2 += s2)
857           Обновляет t операцией += с data1 [j] * data2 [j2]
858       Иначе
859         Цикл — for (size_type j = 0, j1 = 0, j2 = 0; j < size; ++ j, j1 += s1, j2 += s2)
860           Обновляет t операцией += с data1 [j1] * data2 [j2]
862   Возвращает t
863   Ветка препроцессора — #elif defined(BOOST_UBLAS_HAVE_BINDINGS)
864     Возвращает boost::numeric::bindings::atlas::dot (c1 ().row (i), c2 ())
865     Ветка препроцессора — #else
866       Возвращает apply (static_cast<const matrix_expression<C1> > (c1), static_cast<const vector_expression<C2> > (c2, i))
```

<a id="sym-1708979"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 871 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,size_type i)
```

AST с фрагментами · строки 871–884

```
874 Объявляет — size_type size = BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size ());
875 Объявляет — result_type t = result_type (0);
876 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
877   Цикл — for (size_type j = 0; j < size; ++ j)
878     Обновляет t операцией += с e1 () (i, j) * e2 () (j)
879   Ветка препроцессора — #else
880     Объявляет — size_type j (0);
881     Вызывает DD (size, 4, r, (t += e1 () (i, j) * e2 () (j), ++ j))
883 Возвращает t
```

<a id="sym-1708980"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 888 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(difference_type size,I1 it1,I2 it2)
```

AST с фрагментами · строки 888–897

```
889 Объявляет — result_type t = result_type (0);
890 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
891   Цикл с условием — while (-- size >= 0)
892     Операция — t += *it1 * *it2, ++ it1, ++ it2
893   Ветка препроцессора — #else
894     Вызывает DD (size, 4, r, (t += *it1 * *it2, ++ it1, ++ it2))
896 Возвращает t
```

<a id="sym-1708981"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 901 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end)
```

AST · строки 901–926

```
902 Объявляет — result_type t = result_type (0);
903 Объявляет — difference_type it1_size (it1_end - it1);
904 Объявляет — difference_type it2_size (it2_end - it2);
905 Объявляет — difference_type diff (0);
906 Если (it1_size > 0 && it2_size > 0)
907   Записывает в diff значение it2.index () - it1.index2 ()
908 Если (diff != 0)
909   Объявляет — difference_type size = (std::min) (diff, it1_size);
910   Если (size > 0)
911     Обновляет it1 операцией += с size
912     Обновляет it1_size операцией -= с size
913     Обновляет diff операцией -= с size
915   Записывает в size значение (std::min) (- diff, it2_size)
916   Если (size > 0)
917     Обновляет it2 операцией += с size
918     Обновляет it2_size операцией -= с size
919     Обновляет diff операцией += с size
922 Объявляет — difference_type size ((std::min) (it1_size, it2_size));
923 Цикл с условием — while (-- size >= 0)
924   Операция — t += *it1 * *it2, ++ it1, ++ it2
925 Возвращает t
```

<a id="sym-1708982"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 930 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,sparse_bidirectional_iterator_tag,sparse_bidirectional_iterator_tag)
```

AST · строки 930–960

```
932 Объявляет — result_type t = result_type (0);
933 Если (it1 != it1_end && it2 != it2_end)
934   Объявляет — size_type it1_index = it1.index2 (), it2_index = it2.index ();
935   Цикл — for (;;)
936     Объявляет — difference_type compare = it1_index - it2_index;
937     Если (compare == 0)
938       Операция — t += *it1 * *it2, ++ it1, ++ it2
939       Если (it1 != it1_end && it2 != it2_end)
940         Записывает в it1_index значение it1.index2 ()
941         Записывает в it2_index значение it2.index ()
942       Иначе
943         Выходит из ближайшего цикла или switch — break;
944     Иначе
944       Если (compare < 0)
945         Вызывает increment (it1, it1_end, - compare)
946         Если (it1 != it1_end)
947           Записывает в it1_index значение it1.index2 ()
948         Иначе
949           Выходит из ближайшего цикла или switch — break;
950       Иначе
950         Если (compare > 0)
951           Вызывает increment (it2, it2_end, compare)
952           Если (it2 != it2_end)
953             Записывает в it2_index значение it2.index ()
954           Иначе
955             Выходит из ближайшего цикла или switch — break;
959 Возвращает t
```

<a id="sym-1708983"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 964 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 &,sparse_bidirectional_iterator_tag,packed_random_access_iterator_tag)
```

AST · строки 964–972

```
966 Объявляет — result_type t = result_type (0);
967 Цикл с условием — while (it1 != it1_end)
968   Обновляет t операцией += с *it1 * it2 () (it1.index2 ())
969   Операция — ++ it1
971 Возвращает t
```

<a id="sym-1708984"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 976 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(I1 it1,const I1 &,I2 it2,const I2 & it2_end,packed_random_access_iterator_tag,sparse_bidirectional_iterator_tag)
```

AST · строки 976–984

```
978 Объявляет — result_type t = result_type (0);
979 Цикл с условием — while (it2 != it2_end)
980   Обновляет t операцией += с it1 () (it1.index1 (), it2.index ()) * *it2
981   Операция — ++ it2
983 Возвращает t
```

<a id="sym-1708985"></a>

## boost::numeric::ublas::matrix_vector_prod1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 988 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod1::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,sparse_bidirectional_iterator_tag)
```

AST · строки 988–993

```
990 Операция — typedef typename I1::iterator_category iterator1_category;
991 Операция — typedef typename I2::iterator_category iterator2_category;
992 Возвращает apply (it1, it1_end, it2, it2_end, iterator1_category (), iterator2_category ())
```

<a id="sym-1708986"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1006 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(const vector_container<C1> & c1,const matrix_container<C2> & c2,size_type i)
```

AST · строки 1006–1036

```
1009 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_SIMD
1010   Объявляет — using namespace raw;
1011   Объявляет — size_type size = BOOST_UBLAS_SAME (c1 ().size (), c2 ().size1 ());
1012   Объявляет — const typename M1::value_type *data1 = data_const (c1 ());
1013   Объявляет — const typename M2::value_type *data2 = data_const (c2 ()) + i * stride2 (c2 ());
1014   Объявляет — size_type s1 = stride (c1 ());
1015   Объявляет — size_type s2 = stride1 (c2 ());
1016   Объявляет — result_type t = result_type (0);
1017   Если (s1 == 1 && s2 == 1)
1018     Цикл — for (size_type j = 0; j < size; ++ j)
1019       Обновляет t операцией += с data1 [j] * data2 [j]
1020   Иначе
1020     Если (s2 == 1)
1021       Цикл — for (size_type j = 0, j1 = 0; j < size; ++ j, j1 += s1)
1022         Обновляет t операцией += с data1 [j1] * data2 [j]
1023     Иначе
1023       Если (s1 == 1)
1024         Цикл — for (size_type j = 0, j2 = 0; j < size; ++ j, j2 += s2)
1025           Обновляет t операцией += с data1 [j] * data2 [j2]
1026       Иначе
1027         Цикл — for (size_type j = 0, j1 = 0, j2 = 0; j < size; ++ j, j1 += s1, j2 += s2)
1028           Обновляет t операцией += с data1 [j1] * data2 [j2]
1030   Возвращает t
1031   Ветка препроцессора — #elif defined(BOOST_UBLAS_HAVE_BINDINGS)
1032     Возвращает boost::numeric::bindings::atlas::dot (c1 (), c2 ().column (i))
1033     Ветка препроцессора — #else
1034       Возвращает apply (static_cast<const vector_expression<C1> > (c1), static_cast<const matrix_expression<C2> > (c2, i))
```

<a id="sym-1708987"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1039 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,size_type i)
```

AST с фрагментами · строки 1039–1052

```
1042 Объявляет — size_type size = BOOST_UBLAS_SAME (e1 ().size (), e2 ().size1 ());
1043 Объявляет — result_type t = result_type (0);
1044 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
1045   Цикл — for (size_type j = 0; j < size; ++ j)
1046     Обновляет t операцией += с e1 () (j) * e2 () (j, i)
1047   Ветка препроцессора — #else
1048     Объявляет — size_type j (0);
1049     Вызывает DD (size, 4, r, (t += e1 () (j) * e2 () (j, i), ++ j))
1051 Возвращает t
```

<a id="sym-1708988"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1056 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(difference_type size,I1 it1,I2 it2)
```

AST с фрагментами · строки 1056–1065

```
1057 Объявляет — result_type t = result_type (0);
1058 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
1059   Цикл с условием — while (-- size >= 0)
1060     Операция — t += *it1 * *it2, ++ it1, ++ it2
1061   Ветка препроцессора — #else
1062     Вызывает DD (size, 4, r, (t += *it1 * *it2, ++ it1, ++ it2))
1064 Возвращает t
```

<a id="sym-1708989"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1069 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end)
```

AST · строки 1069–1094

```
1070 Объявляет — result_type t = result_type (0);
1071 Объявляет — difference_type it1_size (it1_end - it1);
1072 Объявляет — difference_type it2_size (it2_end - it2);
1073 Объявляет — difference_type diff (0);
1074 Если (it1_size > 0 && it2_size > 0)
1075   Записывает в diff значение it2.index1 () - it1.index ()
1076 Если (diff != 0)
1077   Объявляет — difference_type size = (std::min) (diff, it1_size);
1078   Если (size > 0)
1079     Обновляет it1 операцией += с size
1080     Обновляет it1_size операцией -= с size
1081     Обновляет diff операцией -= с size
1083   Записывает в size значение (std::min) (- diff, it2_size)
1084   Если (size > 0)
1085     Обновляет it2 операцией += с size
1086     Обновляет it2_size операцией -= с size
1087     Обновляет diff операцией += с size
1090 Объявляет — difference_type size ((std::min) (it1_size, it2_size));
1091 Цикл с условием — while (-- size >= 0)
1092   Операция — t += *it1 * *it2, ++ it1, ++ it2
1093 Возвращает t
```

<a id="sym-1708990"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1098 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,sparse_bidirectional_iterator_tag,sparse_bidirectional_iterator_tag)
```

AST · строки 1098–1128

```
1100 Объявляет — result_type t = result_type (0);
1101 Если (it1 != it1_end && it2 != it2_end)
1102   Объявляет — size_type it1_index = it1.index (), it2_index = it2.index1 ();
1103   Цикл — for (;;)
1104     Объявляет — difference_type compare = it1_index - it2_index;
1105     Если (compare == 0)
1106       Операция — t += *it1 * *it2, ++ it1, ++ it2
1107       Если (it1 != it1_end && it2 != it2_end)
1108         Записывает в it1_index значение it1.index ()
1109         Записывает в it2_index значение it2.index1 ()
1110       Иначе
1111         Выходит из ближайшего цикла или switch — break;
1112     Иначе
1112       Если (compare < 0)
1113         Вызывает increment (it1, it1_end, - compare)
1114         Если (it1 != it1_end)
1115           Записывает в it1_index значение it1.index ()
1116         Иначе
1117           Выходит из ближайшего цикла или switch — break;
1118       Иначе
1118         Если (compare > 0)
1119           Вызывает increment (it2, it2_end, compare)
1120           Если (it2 != it2_end)
1121             Записывает в it2_index значение it2.index1 ()
1122           Иначе
1123             Выходит из ближайшего цикла или switch — break;
1127 Возвращает t
```

<a id="sym-1708991"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1132 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(I1 it1,const I1 &,I2 it2,const I2 & it2_end,packed_random_access_iterator_tag,sparse_bidirectional_iterator_tag)
```

AST · строки 1132–1140

```
1134 Объявляет — result_type t = result_type (0);
1135 Цикл с условием — while (it2 != it2_end)
1136   Обновляет t операцией += с it1 () (it2.index1 ()) * *it2
1137   Операция — ++ it2
1139 Возвращает t
```

<a id="sym-1708992"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1144 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 &,sparse_bidirectional_iterator_tag,packed_random_access_iterator_tag)
```

AST · строки 1144–1152

```
1146 Объявляет — result_type t = result_type (0);
1147 Цикл с условием — while (it1 != it1_end)
1148   Обновляет t операцией += с *it1 * it2 () (it1.index (), it2.index2 ())
1149   Операция — ++ it1
1151 Возвращает t
```

<a id="sym-1708993"></a>

## boost::numeric::ublas::matrix_vector_prod2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1156 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_vector_prod2::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,sparse_bidirectional_iterator_tag)
```

AST · строки 1156–1161

```
1158 Операция — typedef typename I1::iterator_category iterator1_category;
1159 Операция — typedef typename I2::iterator_category iterator2_category;
1160 Возвращает apply (it1, it1_end, it2, it2_end, iterator1_category (), iterator2_category ())
```

<a id="sym-1708994"></a>

## boost::numeric::ublas::matrix_matrix_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1183 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_matrix_prod::apply(const matrix_container<C1> & c1,const matrix_container<C2> & c2,size_type i,size_type j)
```

AST · строки 1183–1214

```
1186 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_SIMD
1187   Объявляет — using namespace raw;
1188   Объявляет — size_type size = BOOST_UBLAS_SAME (c1 ().size2 (), c2 ().sizc1 ());
1189   Объявляет — const typename M1::value_type *data1 = data_const (c1 ()) + i * stride1 (c1 ());
1190   Объявляет — const typename M2::value_type *data2 = data_const (c2 ()) + j * stride2 (c2 ());
1191   Объявляет — size_type s1 = stride2 (c1 ());
1192   Объявляет — size_type s2 = stride1 (c2 ());
1193   Объявляет — result_type t = result_type (0);
1194   Если (s1 == 1 && s2 == 1)
1195     Цикл — for (size_type k = 0; k < size; ++ k)
1196       Обновляет t операцией += с data1 [k] * data2 [k]
1197   Иначе
1197     Если (s2 == 1)
1198       Цикл — for (size_type k = 0, k1 = 0; k < size; ++ k, k1 += s1)
1199         Обновляет t операцией += с data1 [k1] * data2 [k]
1200     Иначе
1200       Если (s1 == 1)
1201         Цикл — for (size_type k = 0, k2 = 0; k < size; ++ k, k2 += s2)
1202           Обновляет t операцией += с data1 [k] * data2 [k2]
1203       Иначе
1204         Цикл — for (size_type k = 0, k1 = 0, k2 = 0; k < size; ++ k, k1 += s1, k2 += s2)
1205           Обновляет t операцией += с data1 [k1] * data2 [k2]
1207   Возвращает t
1208   Ветка препроцессора — #elif defined(BOOST_UBLAS_HAVE_BINDINGS)
1209     Возвращает boost::numeric::bindings::atlas::dot (c1 ().row (i), c2 ().column (j))
1210     Ветка препроцессора — #else
1211       Вызывает boost::ignore_unused(j)
1212       Возвращает apply (static_cast<const matrix_expression<C1> > (c1), static_cast<const matrix_expression<C2> > (c2, i))
```

<a id="sym-1708995"></a>

## boost::numeric::ublas::matrix_matrix_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1217 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_matrix_prod::apply(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,size_type i,size_type j)
```

AST с фрагментами · строки 1217–1230

```
1220 Объявляет — size_type size = BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size1 ());
1221 Объявляет — result_type t = result_type (0);
1222 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
1223   Цикл — for (size_type k = 0; k < size; ++ k)
1224     Обновляет t операцией += с e1 () (i, k) * e2 () (k, j)
1225   Ветка препроцессора — #else
1226     Объявляет — size_type k (0);
1227     Вызывает DD (size, 4, r, (t += e1 () (i, k) * e2 () (k, j), ++ k))
1229 Возвращает t
```

<a id="sym-1708996"></a>

## boost::numeric::ublas::matrix_matrix_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1234 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_matrix_prod::apply(difference_type size,I1 it1,I2 it2)
```

AST с фрагментами · строки 1234–1243

```
1235 Объявляет — result_type t = result_type (0);
1236 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_DUFF_DEVICE
1237   Цикл с условием — while (-- size >= 0)
1238     Операция — t += *it1 * *it2, ++ it1, ++ it2
1239   Ветка препроцессора — #else
1240     Вызывает DD (size, 4, r, (t += *it1 * *it2, ++ it1, ++ it2))
1242 Возвращает t
```

<a id="sym-1708997"></a>

## boost::numeric::ublas::matrix_matrix_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1247 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_matrix_prod::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,packed_random_access_iterator_tag)
```

AST · строки 1247–1272

```
1248 Объявляет — result_type t = result_type (0);
1249 Объявляет — difference_type it1_size (it1_end - it1);
1250 Объявляет — difference_type it2_size (it2_end - it2);
1251 Объявляет — difference_type diff (0);
1252 Если (it1_size > 0 && it2_size > 0)
1253   Записывает в diff значение it2.index1 () - it1.index2 ()
1254 Если (diff != 0)
1255   Объявляет — difference_type size = (std::min) (diff, it1_size);
1256   Если (size > 0)
1257     Обновляет it1 операцией += с size
1258     Обновляет it1_size операцией -= с size
1259     Обновляет diff операцией -= с size
1261   Записывает в size значение (std::min) (- diff, it2_size)
1262   Если (size > 0)
1263     Обновляет it2 операцией += с size
1264     Обновляет it2_size операцией -= с size
1265     Обновляет diff операцией += с size
1268 Объявляет — difference_type size ((std::min) (it1_size, it2_size));
1269 Цикл с условием — while (-- size >= 0)
1270   Операция — t += *it1 * *it2, ++ it1, ++ it2
1271 Возвращает t
```

<a id="sym-1708998"></a>

## boost::numeric::ublas::matrix_matrix_prod::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1276 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_matrix_prod::apply(I1 it1,const I1 & it1_end,I2 it2,const I2 & it2_end,sparse_bidirectional_iterator_tag)
```

AST · строки 1276–1305

```
1277 Объявляет — result_type t = result_type (0);
1278 Если (it1 != it1_end && it2 != it2_end)
1279   Объявляет — size_type it1_index = it1.index2 (), it2_index = it2.index1 ();
1280   Цикл — for (;;)
1281     Объявляет — difference_type compare = difference_type (it1_index - it2_index);
1282     Если (compare == 0)
1283       Операция — t += *it1 * *it2, ++ it1, ++ it2
1284       Если (it1 != it1_end && it2 != it2_end)
1285         Записывает в it1_index значение it1.index2 ()
1286         Записывает в it2_index значение it2.index1 ()
1287       Иначе
1288         Выходит из ближайшего цикла или switch — break;
1289     Иначе
1289       Если (compare < 0)
1290         Вызывает increment (it1, it1_end, - compare)
1291         Если (it1 != it1_end)
1292           Записывает в it1_index значение it1.index2 ()
1293         Иначе
1294           Выходит из ближайшего цикла или switch — break;
1295       Иначе
1295         Если (compare > 0)
1296           Вызывает increment (it2, it2_end, compare)
1297           Если (it2 != it2_end)
1298             Записывает в it2_index значение it2.index1 ()
1299           Иначе
1300             Выходит из ближайшего цикла или switch — break;
1304 Возвращает t
```

<a id="sym-1708999"></a>

## boost::numeric::ublas::matrix_norm_1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1325 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_norm_1::apply(const matrix_expression<E> & e)
```

AST · строки 1325–1340

```
1326 Объявляет — real_type t = real_type ();
1327 Операция — typedef typename E::size_type matrix_size_type;
1328 Объявляет — matrix_size_type size2 (e ().size2 ());
1329 Цикл — for (matrix_size_type j = 0; j < size2; ++ j)
1330   Объявляет — real_type u = real_type ();
1331   Объявляет — matrix_size_type size1 (e ().size1 ());
1332   Цикл — for (matrix_size_type i = 0; i < size1; ++ i)
1333     Объявляет — real_type v (type_traits<value_type>::norm_1 (e () (i, j)));
1334     Обновляет u операцией += с v
1336   Если (u > t)
1337     Записывает в t значение u
1339 Возвращает t
```

<a id="sym-1709000"></a>

## boost::numeric::ublas::matrix_norm_frobenius::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/functional.hpp, строка 1352 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::matrix_norm_frobenius::apply(const matrix_expression<E> & e)
```

AST · строки 1352–1364

```
1353 Объявляет — real_type t = real_type ();
1354 Операция — typedef typename E::size_type matrix_size_type;
1355 Объявляет — matrix_size_type size1 (e ().size1 ());
1356 Цикл — for (matrix_size_type i = 0; i < size1; ++ i)
1357   Объявляет — matrix_size_type size2 (e ().size2 ());
1358   Цикл — for (matrix_size_type j = 0; j < size2; ++ j)
1359     Объявляет — real_type u (type_traits<value_type>::norm_2 (e () (i, j)));
1360     Обновляет t операцией += с u * u
1363 Возвращает type_traits<real_type>::type_sqrt (t)
```

