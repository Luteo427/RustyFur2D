# Записи 1712001–1713000

[По модулям](README.md) · [Предыдущий том](symbols-1712.md) · [Следующий том](symbols-1714.md)

<a id="sym-1712001"></a>

## boost::numeric::ublas::compressed_matrix::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3263 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::pop_back()
```

AST · строки 3263–3272

```
3264 Вызывает BOOST_UBLAS_CHECK (filled1_ > 0 && filled2_ > 0, external_logic ())
3265 Операция — -- filled2_
3266 Цикл с условием — while (index1_data_ [filled1_ - 2] > k_based (filled2_))
3267   Записывает в index1_data_ [filled1_ - 1] значение 0
3268   Операция — -- filled1_
3270 Операция — -- index1_data_ [filled1_ - 1]
3271 Вызывает storage_invariants ()
```

<a id="sym-1712002"></a>

## boost::numeric::ublas::compressed_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3283 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::compressed_matrix::at_element(size_type i,size_type j)
```

AST · строки 3283–3287

```
3284 Объявляет — pointer p = find_element (i, j);
3285 Вызывает BOOST_UBLAS_CHECK (p, bad_index ())
3286 Возвращает *p
```

<a id="sym-1712003"></a>

## boost::numeric::ublas::compressed_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3301 · function

```
const_iterator1 boost::numeric::ublas::compressed_matrix::find1(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 3301–3339

```
3302 Цикл — for (;;)
3303   Объявляет — array_size_type address1 (layout_type::index_M (i, j));
3304   Объявляет — array_size_type address2 (layout_type::index_m (i, j));
3305   Объявляет — vector_const_subiterator_type itv (index1_data_.begin () + (std::min) (filled1_ - 1, address1));
3306   Если (filled1_ <= address1 + 1)
3307     Возвращает const_iterator1 (*this, rank, i, j, itv, index2_data_.begin () + filled2_)
3309   Объявляет — const_subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3310   Объявляет — const_subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3312   Объявляет — const_subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
3313   Если (rank == 0)
3314     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
3315   Если (it != it_end && zero_based (*it) == address2)
3316     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
3317   Если (direction > 0)
3318     Если (layout_type::fast_i ())
3319       Если (it == it_end)
3320         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
3321       Записывает в i значение zero_based (*it)
3322     Иначе
3323       Если (i >= size1_)
3324         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
3325       Операция — ++ i
3327   Иначе
3328     Если (layout_type::fast_i ())
3329       Если (it == index2_data_.begin () + zero_based (*itv))
3330         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
3331       Записывает в i значение zero_based (*(it - 1))
3332     Иначе
3333       Если (i == 0)
3334         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
3335       Операция — -- i
```

<a id="sym-1712004"></a>

## boost::numeric::ublas::compressed_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3341 · function

```
iterator1 boost::numeric::ublas::compressed_matrix::find1(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 3341–3379

```
3342 Цикл — for (;;)
3343   Объявляет — array_size_type address1 (layout_type::index_M (i, j));
3344   Объявляет — array_size_type address2 (layout_type::index_m (i, j));
3345   Объявляет — vector_subiterator_type itv (index1_data_.begin () + (std::min) (filled1_ - 1, address1));
3346   Если (filled1_ <= address1 + 1)
3347     Возвращает iterator1 (*this, rank, i, j, itv, index2_data_.begin () + filled2_)
3349   Объявляет — subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3350   Объявляет — subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3352   Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
3353   Если (rank == 0)
3354     Возвращает iterator1 (*this, rank, i, j, itv, it)
3355   Если (it != it_end && zero_based (*it) == address2)
3356     Возвращает iterator1 (*this, rank, i, j, itv, it)
3357   Если (direction > 0)
3358     Если (layout_type::fast_i ())
3359       Если (it == it_end)
3360         Возвращает iterator1 (*this, rank, i, j, itv, it)
3361       Записывает в i значение zero_based (*it)
3362     Иначе
3363       Если (i >= size1_)
3364         Возвращает iterator1 (*this, rank, i, j, itv, it)
3365       Операция — ++ i
3367   Иначе
3368     Если (layout_type::fast_i ())
3369       Если (it == index2_data_.begin () + zero_based (*itv))
3370         Возвращает iterator1 (*this, rank, i, j, itv, it)
3371       Записывает в i значение zero_based (*(it - 1))
3372     Иначе
3373       Если (i == 0)
3374         Возвращает iterator1 (*this, rank, i, j, itv, it)
3375       Операция — -- i
```

<a id="sym-1712005"></a>

## boost::numeric::ublas::compressed_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3381 · function

```
const_iterator2 boost::numeric::ublas::compressed_matrix::find2(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 3381–3419

```
3382 Цикл — for (;;)
3383   Объявляет — array_size_type address1 (layout_type::index_M (i, j));
3384   Объявляет — array_size_type address2 (layout_type::index_m (i, j));
3385   Объявляет — vector_const_subiterator_type itv (index1_data_.begin () + (std::min) (filled1_ - 1, address1));
3386   Если (filled1_ <= address1 + 1)
3387     Возвращает const_iterator2 (*this, rank, i, j, itv, index2_data_.begin () + filled2_)
3389   Объявляет — const_subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3390   Объявляет — const_subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3392   Объявляет — const_subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
3393   Если (rank == 0)
3394     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
3395   Если (it != it_end && zero_based (*it) == address2)
3396     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
3397   Если (direction > 0)
3398     Если (layout_type::fast_j ())
3399       Если (it == it_end)
3400         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
3401       Записывает в j значение zero_based (*it)
3402     Иначе
3403       Если (j >= size2_)
3404         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
3405       Операция — ++ j
3407   Иначе
3408     Если (layout_type::fast_j ())
3409       Если (it == index2_data_.begin () + zero_based (*itv))
3410         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
3411       Записывает в j значение zero_based (*(it - 1))
3412     Иначе
3413       Если (j == 0)
3414         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
3415       Операция — -- j
```

<a id="sym-1712006"></a>

## boost::numeric::ublas::compressed_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3421 · function

```
iterator2 boost::numeric::ublas::compressed_matrix::find2(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 3421–3459

```
3422 Цикл — for (;;)
3423   Объявляет — array_size_type address1 (layout_type::index_M (i, j));
3424   Объявляет — array_size_type address2 (layout_type::index_m (i, j));
3425   Объявляет — vector_subiterator_type itv (index1_data_.begin () + (std::min) (filled1_ - 1, address1));
3426   Если (filled1_ <= address1 + 1)
3427     Возвращает iterator2 (*this, rank, i, j, itv, index2_data_.begin () + filled2_)
3429   Объявляет — subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3430   Объявляет — subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3432   Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
3433   Если (rank == 0)
3434     Возвращает iterator2 (*this, rank, i, j, itv, it)
3435   Если (it != it_end && zero_based (*it) == address2)
3436     Возвращает iterator2 (*this, rank, i, j, itv, it)
3437   Если (direction > 0)
3438     Если (layout_type::fast_j ())
3439       Если (it == it_end)
3440         Возвращает iterator2 (*this, rank, i, j, itv, it)
3441       Записывает в j значение zero_based (*it)
3442     Иначе
3443       Если (j >= size2_)
3444         Возвращает iterator2 (*this, rank, i, j, itv, it)
3445       Операция — ++ j
3447   Иначе
3448     Если (layout_type::fast_j ())
3449       Если (it == index2_data_.begin () + zero_based (*itv))
3450         Возвращает iterator2 (*this, rank, i, j, itv, it)
3451       Записывает в j значение zero_based (*(it - 1))
3452     Иначе
3453       Если (j == 0)
3454         Возвращает iterator2 (*this, rank, i, j, itv, it)
3455       Операция — -- j
```

<a id="sym-1712007"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3477 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::const_iterator1::const_iterator1()
```

AST · строки 3477–3478

```
3477 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
3478 Пустое тело функции.
```

<a id="sym-1712008"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3480 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::const_iterator1::const_iterator1(const self_type & m,int rank,size_type i,size_type j,const vector_const_subiterator_type & itv,const const_subiterator_type & it)
```

AST · строки 3480–3481

```
3480 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
3481 Пустое тело функции.
```

<a id="sym-1712009"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3483 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 3483–3484

```
3483 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
3484 Пустое тело функции.
```

<a id="sym-1712010"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3488 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::compressed_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 3488–3497

```
3489 Если (rank_ == 1 && layout_type::fast_i ())
3490   Операция — ++ it_
3491 Иначе
3492   Записывает в i_ значение index1 () + 1
3493   Если (rank_ == 1)
3494     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, 1)
3496 Возвращает *this
```

<a id="sym-1712011"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3499 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::compressed_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 3499–3508

```
3500 Если (rank_ == 1 && layout_type::fast_i ())
3501   Операция — -- it_
3502 Иначе
3503   Операция — --i_
3504   Если (rank_ == 1)
3505     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, -1)
3507 Возвращает *this
```

<a id="sym-1712012"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3512 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::compressed_matrix::const_iterator1::operator *() const
```

AST · строки 3512–3520

```
3513 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
3514 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
3515 Если (rank_ == 1)
3516   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
3517 Иначе
3518   Возвращает (*this) () (i_, j_)
```

<a id="sym-1712013"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3527 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::begin() const
```

AST · строки 3527–3530

```
3528 Объявляет — const self_type &m = (*this) ();
3529 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1712014"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3535 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::cbegin() const
```

AST · строки 3535–3537

```
3536 Возвращает begin ()
```

<a id="sym-1712015"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3542 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::end() const
```

AST · строки 3542–3545

```
3543 Объявляет — const self_type &m = (*this) ();
3544 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1712016"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3550 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::cend() const
```

AST · строки 3550–3552

```
3551 Возвращает end ()
```

<a id="sym-1712017"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3557 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::rbegin() const
```

AST · строки 3557–3559

```
3558 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1712018"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3564 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::crbegin() const
```

AST · строки 3564–3566

```
3565 Возвращает rbegin ()
```

<a id="sym-1712019"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3571 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::rend() const
```

AST · строки 3571–3573

```
3572 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1712020"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3578 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::const_iterator1::crend() const
```

AST · строки 3578–3580

```
3579 Возвращает rend ()
```

<a id="sym-1712021"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3585 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::const_iterator1::index1() const
```

AST · строки 3585–3593

```
3586 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
3587 Если (rank_ == 1)
3588   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
3589   Возвращает layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
3590 Иначе
3591   Возвращает i_
```

<a id="sym-1712022"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3595 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::const_iterator1::index2() const
```

AST · строки 3595–3602

```
3596 Если (rank_ == 1)
3597   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
3598   Возвращает layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
3599 Иначе
3600   Возвращает j_
```

<a id="sym-1712023"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3606 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::compressed_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 3606–3614

```
3607 Вызывает container_const_reference<self_type>::assign (&it ())
3608 Записывает в rank_ значение it.rank_
3609 Записывает в i_ значение it.i_
3610 Записывает в j_ значение it.j_
3611 Записывает в itv_ значение it.itv_
3612 Записывает в it_ значение it.it_
3613 Возвращает *this
```

<a id="sym-1712024"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3618 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::compressed_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 3618–3626

```
3619 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3621 Если (rank_ == 1 || it.rank_ == 1)
3622   Возвращает it_ == it.it_
3623 Иначе
3624   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712025"></a>

## boost::numeric::ublas::compressed_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3637 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::compressed_matrix::begin1() const
```

AST · строки 3637–3639

```
3638 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712026"></a>

## boost::numeric::ublas::compressed_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3641 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::compressed_matrix::cbegin1() const
```

AST · строки 3641–3643

```
3642 Возвращает begin1 ()
```

<a id="sym-1712027"></a>

## boost::numeric::ublas::compressed_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3645 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::compressed_matrix::end1() const
```

AST · строки 3645–3647

```
3646 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1712028"></a>

## boost::numeric::ublas::compressed_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3649 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::compressed_matrix::cend1() const
```

AST · строки 3649–3651

```
3650 Возвращает end1 ()
```

<a id="sym-1712029"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3668 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::iterator1::iterator1()
```

AST · строки 3668–3669

```
3668 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
3669 Пустое тело функции.
```

<a id="sym-1712030"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3671 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::iterator1::iterator1(self_type & m,int rank,size_type i,size_type j,const vector_subiterator_type & itv,const subiterator_type & it)
```

AST · строки 3671–3672

```
3671 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
3672 Пустое тело функции.
```

<a id="sym-1712031"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3676 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::compressed_matrix::iterator1::operator ++()
```

Границы Ctags · строки 3676–3685

```
3677 Если (rank_ == 1 && layout_type::fast_i ())
3678   Операция — ++ it_
3679 Иначе
3680   Записывает в i_ значение index1 () + 1
3681   Если (rank_ == 1)
3682     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, 1)
3684 Возвращает *this
```

<a id="sym-1712032"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3687 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::compressed_matrix::iterator1::operator --()
```

Границы Ctags · строки 3687–3696

```
3688 Если (rank_ == 1 && layout_type::fast_i ())
3689   Операция — -- it_
3690 Иначе
3691   Операция — --i_
3692   Если (rank_ == 1)
3693     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, -1)
3695 Возвращает *this
```

<a id="sym-1712033"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3700 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::compressed_matrix::iterator1::operator *() const
```

AST · строки 3700–3708

```
3701 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
3702 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
3703 Если (rank_ == 1)
3704   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
3705 Иначе
3706   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1712034"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3715 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::compressed_matrix::iterator1::begin() const
```

AST · строки 3715–3718

```
3716 Объявляет — self_type &m = (*this) ();
3717 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1712035"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3723 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::compressed_matrix::iterator1::end() const
```

AST · строки 3723–3726

```
3724 Объявляет — self_type &m = (*this) ();
3725 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1712036"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3731 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::compressed_matrix::iterator1::rbegin() const
```

AST · строки 3731–3733

```
3732 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1712037"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3738 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::compressed_matrix::iterator1::rend() const
```

AST · строки 3738–3740

```
3739 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1712038"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3745 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::iterator1::index1() const
```

AST · строки 3745–3753

```
3746 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
3747 Если (rank_ == 1)
3748   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
3749   Возвращает layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
3750 Иначе
3751   Возвращает i_
```

<a id="sym-1712039"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3755 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::iterator1::index2() const
```

AST · строки 3755–3762

```
3756 Если (rank_ == 1)
3757   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
3758   Возвращает layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
3759 Иначе
3760   Возвращает j_
```

<a id="sym-1712040"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3766 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::compressed_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 3766–3774

```
3767 Вызывает container_reference<self_type>::assign (&it ())
3768 Записывает в rank_ значение it.rank_
3769 Записывает в i_ значение it.i_
3770 Записывает в j_ значение it.j_
3771 Записывает в itv_ значение it.itv_
3772 Записывает в it_ значение it.it_
3773 Возвращает *this
```

<a id="sym-1712041"></a>

## boost::numeric::ublas::compressed_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3778 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::compressed_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 3778–3786

```
3779 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3781 Если (rank_ == 1 || it.rank_ == 1)
3782   Возвращает it_ == it.it_
3783 Иначе
3784   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712042"></a>

## boost::numeric::ublas::compressed_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3799 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::compressed_matrix::begin1()
```

AST · строки 3799–3801

```
3800 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712043"></a>

## boost::numeric::ublas::compressed_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3803 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::compressed_matrix::end1()
```

AST · строки 3803–3805

```
3804 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1712044"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3822 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::const_iterator2::const_iterator2()
```

AST · строки 3822–3823

```
3822 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
3823 Пустое тело функции.
```

<a id="sym-1712045"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3825 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::const_iterator2::const_iterator2(const self_type & m,int rank,size_type i,size_type j,const vector_const_subiterator_type itv,const const_subiterator_type & it)
```

AST · строки 3825–3826

```
3825 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
3826 Пустое тело функции.
```

<a id="sym-1712046"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3828 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 3828–3829

```
3828 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
3829 Пустое тело функции.
```

<a id="sym-1712047"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3833 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::compressed_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 3833–3842

```
3834 Если (rank_ == 1 && layout_type::fast_j ())
3835   Операция — ++ it_
3836 Иначе
3837   Записывает в j_ значение index2 () + 1
3838   Если (rank_ == 1)
3839     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, 1)
3841 Возвращает *this
```

<a id="sym-1712048"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3844 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::compressed_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 3844–3853

```
3845 Если (rank_ == 1 && layout_type::fast_j ())
3846   Операция — -- it_
3847 Иначе
3848   Операция — --j_
3849   Если (rank_ == 1)
3850     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, -1)
3852 Возвращает *this
```

<a id="sym-1712049"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3857 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::compressed_matrix::const_iterator2::operator *() const
```

AST · строки 3857–3865

```
3858 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
3859 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
3860 Если (rank_ == 1)
3861   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
3862 Иначе
3863   Возвращает (*this) () (i_, j_)
```

<a id="sym-1712050"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3872 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::begin() const
```

AST · строки 3872–3875

```
3873 Объявляет — const self_type &m = (*this) ();
3874 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1712051"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3880 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::cbegin() const
```

AST · строки 3880–3882

```
3881 Возвращает begin ()
```

<a id="sym-1712052"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3887 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::end() const
```

AST · строки 3887–3890

```
3888 Объявляет — const self_type &m = (*this) ();
3889 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1712053"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3895 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::cend() const
```

AST · строки 3895–3897

```
3896 Возвращает end ()
```

<a id="sym-1712054"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3902 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::rbegin() const
```

AST · строки 3902–3904

```
3903 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1712055"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3909 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::crbegin() const
```

AST · строки 3909–3911

```
3910 Возвращает rbegin ()
```

<a id="sym-1712056"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3916 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::rend() const
```

AST · строки 3916–3918

```
3917 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1712057"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3923 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::const_iterator2::crend() const
```

AST · строки 3923–3925

```
3924 Возвращает rend ()
```

<a id="sym-1712058"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3930 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::const_iterator2::index1() const
```

AST · строки 3930–3937

```
3931 Если (rank_ == 1)
3932   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
3933   Возвращает layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
3934 Иначе
3935   Возвращает i_
```

<a id="sym-1712059"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3939 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::const_iterator2::index2() const
```

AST · строки 3939–3947

```
3940 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
3941 Если (rank_ == 1)
3942   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
3943   Возвращает layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
3944 Иначе
3945   Возвращает j_
```

<a id="sym-1712060"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3951 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::compressed_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 3951–3959

```
3952 Вызывает container_const_reference<self_type>::assign (&it ())
3953 Записывает в rank_ значение it.rank_
3954 Записывает в i_ значение it.i_
3955 Записывает в j_ значение it.j_
3956 Записывает в itv_ значение it.itv_
3957 Записывает в it_ значение it.it_
3958 Возвращает *this
```

<a id="sym-1712061"></a>

## boost::numeric::ublas::compressed_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3963 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::compressed_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 3963–3971

```
3964 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
3966 Если (rank_ == 1 || it.rank_ == 1)
3967   Возвращает it_ == it.it_
3968 Иначе
3969   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712062"></a>

## boost::numeric::ublas::compressed_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3982 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::compressed_matrix::begin2() const
```

AST · строки 3982–3984

```
3983 Возвращает find2 (0, 0, 0)
```

<a id="sym-1712063"></a>

## boost::numeric::ublas::compressed_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3986 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::compressed_matrix::cbegin2() const
```

AST · строки 3986–3988

```
3987 Возвращает begin2 ()
```

<a id="sym-1712064"></a>

## boost::numeric::ublas::compressed_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3990 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::compressed_matrix::end2() const
```

AST · строки 3990–3992

```
3991 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1712065"></a>

## boost::numeric::ublas::compressed_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3994 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::compressed_matrix::cend2() const
```

AST · строки 3994–3996

```
3995 Возвращает end2 ()
```

<a id="sym-1712066"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4013 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::iterator2::iterator2()
```

AST · строки 4013–4014

```
4013 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
4014 Пустое тело функции.
```

<a id="sym-1712067"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4016 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::iterator2::iterator2(self_type & m,int rank,size_type i,size_type j,const vector_subiterator_type & itv,const subiterator_type & it)
```

AST · строки 4016–4017

```
4016 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
4017 Пустое тело функции.
```

<a id="sym-1712068"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4021 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::compressed_matrix::iterator2::operator ++()
```

Границы Ctags · строки 4021–4030

```
4022 Если (rank_ == 1 && layout_type::fast_j ())
4023   Операция — ++ it_
4024 Иначе
4025   Записывает в j_ значение index2 () + 1
4026   Если (rank_ == 1)
4027     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, 1)
4029 Возвращает *this
```

<a id="sym-1712069"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4032 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::compressed_matrix::iterator2::operator --()
```

Границы Ctags · строки 4032–4041

```
4033 Если (rank_ == 1 && layout_type::fast_j ())
4034   Операция — -- it_
4035 Иначе
4036   Операция — --j_
4037   Если (rank_ == 1)
4038     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, -1)
4040 Возвращает *this
```

<a id="sym-1712070"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4045 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::compressed_matrix::iterator2::operator *() const
```

AST · строки 4045–4053

```
4046 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
4047 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
4048 Если (rank_ == 1)
4049   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
4050 Иначе
4051   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1712071"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4060 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::compressed_matrix::iterator2::begin() const
```

AST · строки 4060–4063

```
4061 Объявляет — self_type &m = (*this) ();
4062 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1712072"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4068 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::compressed_matrix::iterator2::end() const
```

AST · строки 4068–4071

```
4069 Объявляет — self_type &m = (*this) ();
4070 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1712073"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4076 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::compressed_matrix::iterator2::rbegin() const
```

AST · строки 4076–4078

```
4077 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1712074"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4083 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::compressed_matrix::iterator2::rend() const
```

AST · строки 4083–4085

```
4084 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1712075"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4090 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::iterator2::index1() const
```

AST · строки 4090–4097

```
4091 Если (rank_ == 1)
4092   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
4093   Возвращает layout_type::index_M (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
4094 Иначе
4095   Возвращает i_
```

<a id="sym-1712076"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4099 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::iterator2::index2() const
```

AST · строки 4099–4107

```
4100 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
4101 Если (rank_ == 1)
4102   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
4103   Возвращает layout_type::index_m (itv_ - (*this) ().index1_data_.begin (), (*this) ().zero_based (*it_))
4104 Иначе
4105   Возвращает j_
```

<a id="sym-1712077"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4111 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::compressed_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 4111–4119

```
4112 Вызывает container_reference<self_type>::assign (&it ())
4113 Записывает в rank_ значение it.rank_
4114 Записывает в i_ значение it.i_
4115 Записывает в j_ значение it.j_
4116 Записывает в itv_ значение it.itv_
4117 Записывает в it_ значение it.it_
4118 Возвращает *this
```

<a id="sym-1712078"></a>

## boost::numeric::ublas::compressed_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4123 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::compressed_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 4123–4131

```
4124 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4126 Если (rank_ == 1 || it.rank_ == 1)
4127   Возвращает it_ == it.it_
4128 Иначе
4129   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712079"></a>

## boost::numeric::ublas::compressed_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4144 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::compressed_matrix::begin2()
```

AST · строки 4144–4146

```
4145 Возвращает find2 (0, 0, 0)
```

<a id="sym-1712080"></a>

## boost::numeric::ublas::compressed_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4148 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::compressed_matrix::end2()
```

AST · строки 4148–4150

```
4149 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1712081"></a>

## boost::numeric::ublas::compressed_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4155 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::rbegin1() const
```

AST · строки 4155–4157

```
4156 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1712082"></a>

## boost::numeric::ublas::compressed_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4159 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::crbegin1() const
```

AST · строки 4159–4161

```
4160 Возвращает rbegin1 ()
```

<a id="sym-1712083"></a>

## boost::numeric::ublas::compressed_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4163 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::rend1() const
```

AST · строки 4163–4165

```
4164 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1712084"></a>

## boost::numeric::ublas::compressed_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4167 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::compressed_matrix::crend1() const
```

AST · строки 4167–4169

```
4168 Возвращает rend1 ()
```

<a id="sym-1712085"></a>

## boost::numeric::ublas::compressed_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4172 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::compressed_matrix::rbegin1()
```

AST · строки 4172–4174

```
4173 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1712086"></a>

## boost::numeric::ublas::compressed_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4176 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::compressed_matrix::rend1()
```

AST · строки 4176–4178

```
4177 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1712087"></a>

## boost::numeric::ublas::compressed_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4181 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::rbegin2() const
```

AST · строки 4181–4183

```
4182 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1712088"></a>

## boost::numeric::ublas::compressed_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4185 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::crbegin2() const
```

AST · строки 4185–4187

```
4186 Возвращает rbegin2 ()
```

<a id="sym-1712089"></a>

## boost::numeric::ublas::compressed_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4189 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::rend2() const
```

AST · строки 4189–4191

```
4190 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1712090"></a>

## boost::numeric::ublas::compressed_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4193 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::compressed_matrix::crend2() const
```

AST · строки 4193–4195

```
4194 Возвращает rend2 ()
```

<a id="sym-1712091"></a>

## boost::numeric::ublas::compressed_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4198 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::compressed_matrix::rbegin2()
```

AST · строки 4198–4200

```
4199 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1712092"></a>

## boost::numeric::ublas::compressed_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4202 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::compressed_matrix::rend2()
```

AST · строки 4202–4204

```
4203 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1712093"></a>

## boost::numeric::ublas::compressed_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4208 · function

```
void boost::numeric::ublas::compressed_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 4208–4224

```
4209 Объявляет — serialization::collection_size_type s1 (size1_);
4210 Объявляет — serialization::collection_size_type s2 (size2_);
4211 Операция — ar & serialization::make_nvp("size1",s1)
4212 Операция — ar & serialization::make_nvp("size2",s2)
4213 Если (Archive::is_loading::value)
4214   Записывает в size1_ значение s1
4215   Записывает в size2_ значение s2
4217 Операция — ar & serialization::make_nvp("capacity", capacity_)
4218 Операция — ar & serialization::make_nvp("filled1", filled1_)
4219 Операция — ar & serialization::make_nvp("filled2", filled2_)
4220 Операция — ar & serialization::make_nvp("index1_data", index1_data_)
4221 Операция — ar & serialization::make_nvp("index2_data", index2_data_)
4222 Операция — ar & serialization::make_nvp("value_data", value_data_)
4223 Вызывает storage_invariants()
```

<a id="sym-1712094"></a>

## boost::numeric::ublas::compressed_matrix::storage_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4227 · function

```
void boost::numeric::ublas::compressed_matrix::storage_invariants() const
```

AST · строки 4227–4234

```
4228 Вызывает BOOST_UBLAS_CHECK (layout_type::size_M (size1_, size2_) + 1 == index1_data_.size (), internal_logic ())
4229 Вызывает BOOST_UBLAS_CHECK (capacity_ == index2_data_.size (), internal_logic ())
4230 Вызывает BOOST_UBLAS_CHECK (capacity_ == value_data_.size (), internal_logic ())
4231 Вызывает BOOST_UBLAS_CHECK (filled1_ > 0 && filled1_ <= layout_type::size_M (size1_, size2_) + 1, internal_logic ())
4232 Вызывает BOOST_UBLAS_CHECK (filled2_ <= capacity_, internal_logic ())
4233 Вызывает BOOST_UBLAS_CHECK (index1_data_ [filled1_ - 1] == k_based (filled2_), internal_logic ())
```

<a id="sym-1712095"></a>

## boost::numeric::ublas::compressed_matrix::zero_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4247 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::zero_based(size_type k_based_index)
```

AST · строки 4247–4249

```
4248 Возвращает k_based_index - IB
```

<a id="sym-1712096"></a>

## boost::numeric::ublas::compressed_matrix::k_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4251 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::k_based(size_type zero_based_index)
```

AST · строки 4251–4253

```
4252 Возвращает zero_based_index + IB
```

<a id="sym-1712097"></a>

## boost::numeric::ublas::coordinate_matrix::coordinate_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4304 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::coordinate_matrix()
```

AST · строки 4304–4310

```
4304 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), capacity_ (restrict_capacity (0)), filled_ (0), sorted_filled_ (filled_), sorted_ (true), index1_data_ (capacity_), index2_data_ (capacity_), value_data_ (capacity_)
4309 Вызывает storage_invariants ()
```

<a id="sym-1712098"></a>

## boost::numeric::ublas::coordinate_matrix::coordinate_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4312 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::coordinate_matrix(size_type size1,size_type size2,array_size_type non_zeros=0)
```

AST · строки 4312–4318

```
4312 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), capacity_ (restrict_capacity (non_zeros)), filled_ (0), sorted_filled_ (filled_), sorted_ (true), index1_data_ (capacity_), index2_data_ (capacity_), value_data_ (capacity_)
4317 Вызывает storage_invariants ()
```

<a id="sym-1712099"></a>

## boost::numeric::ublas::coordinate_matrix::coordinate_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4320 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::coordinate_matrix(const coordinate_matrix & m)
```

AST · строки 4320–4326

```
4320 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), capacity_ (m.capacity_), filled_ (m.filled_), sorted_filled_ (m.sorted_filled_), sorted_ (m.sorted_), index1_data_ (m.index1_data_), index2_data_ (m.index2_data_), value_data_ (m.value_data_)
4325 Вызывает storage_invariants ()
```

<a id="sym-1712100"></a>

## boost::numeric::ublas::coordinate_matrix::coordinate_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4329 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::coordinate_matrix(const matrix_expression<AE> & ae,array_size_type non_zeros=0)
```

AST · строки 4329–4336

```
4329 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), capacity_ (restrict_capacity (non_zeros)), filled_ (0), sorted_filled_ (filled_), sorted_ (true), index1_data_ (capacity_), index2_data_ (capacity_), value_data_ (capacity_)
4334 Вызывает storage_invariants ()
4335 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1712101"></a>

## boost::numeric::ublas::coordinate_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4340 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::size1() const
```

AST · строки 4340–4342

```
4341 Возвращает size1_
```

<a id="sym-1712102"></a>

## boost::numeric::ublas::coordinate_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4344 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::size2() const
```

AST · строки 4344–4346

```
4345 Возвращает size2_
```

<a id="sym-1712103"></a>

## boost::numeric::ublas::coordinate_matrix::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4348 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::nnz_capacity() const
```

AST · строки 4348–4350

```
4349 Возвращает capacity_
```

<a id="sym-1712104"></a>

## boost::numeric::ublas::coordinate_matrix::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4352 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::nnz() const
```

AST · строки 4352–4354

```
4353 Возвращает filled_
```

<a id="sym-1712105"></a>

## boost::numeric::ublas::coordinate_matrix::index_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4358 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::index_base()
```

AST · строки 4358–4360

```
4359 Возвращает IB
```

<a id="sym-1712106"></a>

## boost::numeric::ublas::coordinate_matrix::filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4362 · function

```
BOOST_UBLAS_INLINE array_size_type boost::numeric::ublas::coordinate_matrix::filled() const
```

AST · строки 4362–4364

```
4363 Возвращает filled_
```

<a id="sym-1712107"></a>

## boost::numeric::ublas::coordinate_matrix::index1_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4366 · function

```
BOOST_UBLAS_INLINE const index_array_type & boost::numeric::ublas::coordinate_matrix::index1_data() const
```

Границы Ctags · строки 4366–4368

```
4367 Возвращает index1_data_
```

<a id="sym-1712108"></a>

## boost::numeric::ublas::coordinate_matrix::index2_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4370 · function

```
BOOST_UBLAS_INLINE const index_array_type & boost::numeric::ublas::coordinate_matrix::index2_data() const
```

Границы Ctags · строки 4370–4372

```
4371 Возвращает index2_data_
```

<a id="sym-1712109"></a>

## boost::numeric::ublas::coordinate_matrix::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4374 · function

```
BOOST_UBLAS_INLINE const value_array_type & boost::numeric::ublas::coordinate_matrix::value_data() const
```

Границы Ctags · строки 4374–4376

```
4375 Возвращает value_data_
```

<a id="sym-1712110"></a>

## boost::numeric::ublas::coordinate_matrix::set_filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4378 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::set_filled(const array_size_type & filled)
```

AST · строки 4378–4386

```
4380 Если (sorted_ && filled < filled_)
4381   Записывает в sorted_filled_ значение filled
4382 Иначе
4383   Записывает в sorted_ значение (sorted_filled_ == filled)
4384 Записывает в filled_ значение filled
4385 Вызывает storage_invariants ()
```

<a id="sym-1712111"></a>

## boost::numeric::ublas::coordinate_matrix::index1_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4388 · function

```
BOOST_UBLAS_INLINE index_array_type & boost::numeric::ublas::coordinate_matrix::index1_data()
```

Границы Ctags · строки 4388–4390

```
4389 Возвращает index1_data_
```

<a id="sym-1712112"></a>

## boost::numeric::ublas::coordinate_matrix::index2_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4392 · function

```
BOOST_UBLAS_INLINE index_array_type & boost::numeric::ublas::coordinate_matrix::index2_data()
```

Границы Ctags · строки 4392–4394

```
4393 Возвращает index2_data_
```

<a id="sym-1712113"></a>

## boost::numeric::ublas::coordinate_matrix::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4396 · function

```
BOOST_UBLAS_INLINE value_array_type & boost::numeric::ublas::coordinate_matrix::value_data()
```

Границы Ctags · строки 4396–4398

```
4397 Возвращает value_data_
```

<a id="sym-1712114"></a>

## boost::numeric::ublas::coordinate_matrix::restrict_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4403 · function

```
BOOST_UBLAS_INLINE array_size_type boost::numeric::ublas::coordinate_matrix::restrict_capacity(array_size_type non_zeros) const
```

AST · строки 4403–4408

```
4405 Записывает в non_zeros значение (std::max) (non_zeros, array_size_type((std::min) (size1_, size2_)))
4407 Возвращает non_zeros
```

<a id="sym-1712115"></a>

## boost::numeric::ublas::coordinate_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4411 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 4411–4424

```
4413 Вызывает BOOST_UBLAS_CHECK (!preserve, internal_logic ())
4414 Записывает в size1_ значение size1
4415 Записывает в size2_ значение size2
4416 Записывает в capacity_ значение restrict_capacity (capacity_)
4417 Вызывает index1_data_.resize (capacity_)
4418 Вызывает index2_data_.resize (capacity_)
4419 Вызывает value_data_.resize (capacity_)
4420 Записывает в filled_ значение 0
4421 Записывает в sorted_filled_ значение filled_
4422 Записывает в sorted_ значение true
4423 Вызывает storage_invariants ()
```

<a id="sym-1712116"></a>

## boost::numeric::ublas::coordinate_matrix::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4428 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::reserve(array_size_type non_zeros,bool preserve=true)
```

AST · строки 4428–4445

```
4429 Вызывает sort ()
4430 Записывает в capacity_ значение restrict_capacity (non_zeros)
4431 Если (preserve)
4432   Вызывает index1_data_.resize (capacity_, size_type ())
4433   Вызывает index2_data_.resize (capacity_, size_type ())
4434   Вызывает value_data_.resize (capacity_, value_type ())
4435   Записывает в filled_ значение (std::min) (capacity_, filled_)
4437 Иначе
4438   Вызывает index1_data_.resize (capacity_)
4439   Вызывает index2_data_.resize (capacity_)
4440   Вызывает value_data_.resize (capacity_)
4441   Записывает в filled_ значение 0
4443 Записывает в sorted_filled_ значение filled_
4444 Вызывает storage_invariants ()
```

<a id="sym-1712117"></a>

## boost::numeric::ublas::coordinate_matrix::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4449 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::coordinate_matrix::find_element(size_type i,size_type j)
```

AST · строки 4449–4451

```
4450 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i, j))
```

<a id="sym-1712118"></a>

## boost::numeric::ublas::coordinate_matrix::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4453 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::coordinate_matrix::find_element(size_type i,size_type j) const
```

AST · строки 4453–4467

```
4454 Вызывает sort ()
4455 Объявляет — size_type element1 (layout_type::index_M (i, j));
4456 Объявляет — size_type element2 (layout_type::index_m (i, j));
4457 Объявляет — vector_const_subiterator_type itv_begin (detail::lower_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (element1), std::less<size_type> ()));
4458 Объявляет — vector_const_subiterator_type itv_end (detail::upper_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (element1), std::less<size_type> ()));
4459 Если (itv_begin == itv_end)
4460   Возвращает 0
4461 Объявляет — const_subiterator_type it_begin (index2_data_.begin () + (itv_begin - index1_data_.begin ()));
4462 Объявляет — const_subiterator_type it_end (index2_data_.begin () + (itv_end - index1_data_.begin ()));
4463 Объявляет — const_subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (element2), std::less<size_type> ()));
4464 Если (it == it_end || *it != k_based (element2))
4465   Возвращает 0
4466 Возвращает &value_data_ [it - index2_data_.begin ()]
```

<a id="sym-1712119"></a>

## boost::numeric::ublas::coordinate_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4471 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::coordinate_matrix::operator () (size_type i,size_type j) const
```

AST · строки 4471–4477

```
4472 Объявляет — const_pointer p = find_element (i, j);
4473 Если (p)
4474   Возвращает *p
4475 Иначе
4476   Возвращает zero_
```

<a id="sym-1712120"></a>

## boost::numeric::ublas::coordinate_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4479 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::coordinate_matrix::operator () (size_type i,size_type j)
```

AST · строки 4479–4489

```
4480 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_MATRIX_SPARSE
4481   Объявляет — pointer p = find_element (i, j);
4482   Если (p)
4483     Возвращает *p
4484   Иначе
4485     Возвращает insert_element (i, j, value_type/*zero*/())
4486   Ветка препроцессора — #else
4487     Возвращает reference (*this, i, j)
```

<a id="sym-1712121"></a>

## boost::numeric::ublas::coordinate_matrix::append_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4493 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::append_element(size_type i,size_type j,const_reference t)
```

AST · строки 4493–4505

```
4494 Если (filled_ >= capacity_)
4495   Вызывает reserve (2 * filled_, true)
4496 Вызывает BOOST_UBLAS_CHECK (filled_ < capacity_, internal_logic ())
4497 Объявляет — size_type element1 = layout_type::index_M (i, j);
4498 Объявляет — size_type element2 = layout_type::index_m (i, j);
4499 Записывает в index1_data_ [filled_] значение k_based (element1)
4500 Записывает в index2_data_ [filled_] значение k_based (element2)
4501 Записывает в value_data_ [filled_] значение t
4502 Операция — ++ filled_
4503 Записывает в sorted_ значение false
4504 Вызывает storage_invariants ()
```

<a id="sym-1712122"></a>

## boost::numeric::ublas::coordinate_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4507 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::coordinate_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 4507–4511

```
4508 Вызывает BOOST_UBLAS_CHECK (!find_element (i, j), bad_index ())
4509 Вызывает append_element (i, j, t)
4510 Возвращает value_data_ [filled_ - 1]
```

<a id="sym-1712123"></a>

## boost::numeric::ublas::coordinate_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4513 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::erase_element(size_type i,size_type j)
```

AST · строки 4513–4533

```
4514 Объявляет — size_type element1 = layout_type::index_M (i, j);
4515 Объявляет — size_type element2 = layout_type::index_m (i, j);
4516 Вызывает sort ()
4517 Объявляет — vector_subiterator_type itv_begin (detail::lower_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (element1), std::less<size_type> ()));
4518 Объявляет — vector_subiterator_type itv_end (detail::upper_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (element1), std::less<size_type> ()));
4519 Объявляет — subiterator_type it_begin (index2_data_.begin () + (itv_begin - index1_data_.begin ()));
4520 Объявляет — subiterator_type it_end (index2_data_.begin () + (itv_end - index1_data_.begin ()));
4521 Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (element2), std::less<size_type> ()));
4522 Если (it != it_end && *it == k_based (element2))
4523   Объявляет — typename std::iterator_traits<subiterator_type>::difference_type n = it - index2_data_.begin ();
4524   Объявляет — vector_subiterator_type itv (index1_data_.begin () + n);
4525   Вызывает std::copy (itv + 1, index1_data_.begin () + filled_, itv)
4526   Вызывает std::copy (it + 1, index2_data_.begin () + filled_, it)
4527   Объявляет — typename value_array_type::iterator itt (value_data_.begin () + n);
4528   Вызывает std::copy (itt + 1, value_data_.begin () + filled_, itt)
4529   Операция — -- filled_
4530   Записывает в sorted_filled_ значение filled_
4532 Вызывает storage_invariants ()
```

<a id="sym-1712124"></a>

## boost::numeric::ublas::coordinate_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4537 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::clear()
```

AST · строки 4537–4542

```
4538 Записывает в filled_ значение 0
4539 Записывает в sorted_filled_ значение filled_
4540 Записывает в sorted_ значение true
4541 Вызывает storage_invariants ()
```

<a id="sym-1712125"></a>

## boost::numeric::ublas::coordinate_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4546 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator =(const coordinate_matrix & m)
```

Границы Ctags · строки 4546–4563

```
4547 Если (this != &m)
4548   Записывает в size1_ значение m.size1_
4549   Записывает в size2_ значение m.size2_
4550   Записывает в capacity_ значение m.capacity_
4551   Записывает в filled_ значение m.filled_
4552   Записывает в sorted_filled_ значение m.sorted_filled_
4553   Записывает в sorted_ значение m.sorted_
4554   Записывает в index1_data_ значение m.index1_data_
4555   Записывает в index2_data_ значение m.index2_data_
4556   Записывает в value_data_ значение m.value_data_
4557   Вызывает BOOST_UBLAS_CHECK (capacity_ == index1_data_.size (), internal_logic ())
4558   Вызывает BOOST_UBLAS_CHECK (capacity_ == index2_data_.size (), internal_logic ())
4559   Вызывает BOOST_UBLAS_CHECK (capacity_ == value_data_.size (), internal_logic ())
4561 Вызывает storage_invariants ()
4562 Возвращает *this
```

<a id="sym-1712126"></a>

## boost::numeric::ublas::coordinate_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4566 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 4566–4570

```
4567 Вызывает resize (m ().size1 (), m ().size2 (), false)
4568 Вызывает assign (m)
4569 Возвращает *this
```

<a id="sym-1712127"></a>

## boost::numeric::ublas::coordinate_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4572 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::assign_temporary(coordinate_matrix & m)
```

Границы Ctags · строки 4572–4575

```
4573 Вызывает swap (m)
4574 Возвращает *this
```

<a id="sym-1712128"></a>

## boost::numeric::ublas::coordinate_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4578 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4578–4581

```
4579 Объявляет — self_type temporary (ae, capacity_);
4580 Возвращает assign_temporary (temporary)
```

<a id="sym-1712129"></a>

## boost::numeric::ublas::coordinate_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4584 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4584–4587

```
4585 Вызывает matrix_assign<scalar_assign> (*this, ae)
4586 Возвращает *this
```

<a id="sym-1712130"></a>

## boost::numeric::ublas::coordinate_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4590 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4590–4593

```
4591 Объявляет — self_type temporary (*this + ae, capacity_);
4592 Возвращает assign_temporary (temporary)
```

<a id="sym-1712131"></a>

## boost::numeric::ublas::coordinate_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4596 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 4596–4599

```
4597 Вызывает plus_assign (m)
4598 Возвращает *this
```

<a id="sym-1712132"></a>

## boost::numeric::ublas::coordinate_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4602 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4602–4605

```
4603 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
4604 Возвращает *this
```

<a id="sym-1712133"></a>

## boost::numeric::ublas::coordinate_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4608 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4608–4611

```
4609 Объявляет — self_type temporary (*this - ae, capacity_);
4610 Возвращает assign_temporary (temporary)
```

<a id="sym-1712134"></a>

## boost::numeric::ublas::coordinate_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4614 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 4614–4617

```
4615 Вызывает minus_assign (m)
4616 Возвращает *this
```

<a id="sym-1712135"></a>

## boost::numeric::ublas::coordinate_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4620 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4620–4623

```
4621 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
4622 Возвращает *this
```

<a id="sym-1712136"></a>

## boost::numeric::ublas::coordinate_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4626 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 4626–4629

```
4627 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
4628 Возвращает *this
```

<a id="sym-1712137"></a>

## boost::numeric::ublas::coordinate_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4632 · function

```
BOOST_UBLAS_INLINE coordinate_matrix & boost::numeric::ublas::coordinate_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 4632–4635

```
4633 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
4634 Возвращает *this
```

<a id="sym-1712138"></a>

## boost::numeric::ublas::coordinate_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4639 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::swap(coordinate_matrix & m)
```

AST · строки 4639–4652

```
4640 Если (this != &m)
4641   Вызывает std::swap (size1_, m.size1_)
4642   Вызывает std::swap (size2_, m.size2_)
4643   Вызывает std::swap (capacity_, m.capacity_)
4644   Вызывает std::swap (filled_, m.filled_)
4645   Вызывает std::swap (sorted_filled_, m.sorted_filled_)
4646   Вызывает std::swap (sorted_, m.sorted_)
4647   Вызывает index1_data_.swap (m.index1_data_)
4648   Вызывает index2_data_.swap (m.index2_data_)
4649   Вызывает value_data_.swap (m.value_data_)
4651 Вызывает storage_invariants ()
```

<a id="sym-1712139"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4654 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(coordinate_matrix & m1,coordinate_matrix & m2)
```

AST · строки 4654–4656

```
4655 Вызывает m1.swap (m2)
```

<a id="sym-1712140"></a>

## boost::numeric::ublas::coordinate_matrix::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4659 · function

```
array_size_type boost::numeric::ublas::coordinate_matrix::lower_bound(array_size_type beg,array_size_type end,array_size_type target) const
```

AST · строки 4659–4671

```
4660 Цикл с условием — while (end > beg)
4661   Объявляет — array_size_type mid = (beg + end) / 2;
4662   Если (((index1_data_[mid] < index1_data_[target]) || ((index1_data_[mid] == index1_data_[target]) && (index2_data_[mid] < index2_data_[target]))))
4665     Записывает в beg значение mid + 1
4666   Иначе
4667     Записывает в end значение mid
4670 Возвращает beg
```

<a id="sym-1712141"></a>

## boost::numeric::ublas::coordinate_matrix::inplace_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4675 · function

```
void boost::numeric::ublas::coordinate_matrix::inplace_merge(array_size_type beg,array_size_type mid,array_size_type end) const
```

AST · строки 4675–4704

```
4676 Объявляет — array_size_type len_lef = mid - beg;
4677 Объявляет — array_size_type len_rig = end - mid;
4679 Если (len_lef == 1 && len_rig == 1)
4680   Если ((index1_data_[mid] < index1_data_[beg]) || ((index1_data_[mid] == index1_data_[beg]) && (index2_data_[mid] < index2_data_[beg])))
4683     Вызывает std::swap(index1_data_[beg], index1_data_[mid])
4684     Вызывает std::swap(index2_data_[beg], index2_data_[mid])
4685     Вызывает std::swap(value_data_[beg], value_data_[mid])
4687 Иначе
4687   Если (len_lef > 0 && len_rig > 0)
4688     Объявляет — array_size_type lef_mid, rig_mid;
4689     Если (len_lef >= len_rig)
4690       Записывает в lef_mid значение (beg + mid) / 2
4691       Записывает в rig_mid значение lower_bound(mid, end, lef_mid)
4692     Иначе
4693       Записывает в rig_mid значение (mid + end) / 2
4694       Записывает в lef_mid значение lower_bound(beg, mid, rig_mid)
4696     Вызывает std::rotate(&index1_data_[0] + lef_mid, &index1_data_[0] + mid, &index1_data_[0] + rig_mid)
4697     Вызывает std::rotate(&index2_data_[0] + lef_mid, &index2_data_[0] + mid, &index2_data_[0] + rig_mid)
4698     Вызывает std::rotate(&value_data_[0] + lef_mid, &value_data_[0] + mid, &value_data_[0] + rig_mid)
4700     Объявляет — array_size_type new_mid = lef_mid + rig_mid - mid;
4701     Вызывает inplace_merge(beg, lef_mid, new_mid)
4702     Вызывает inplace_merge(new_mid, rig_mid, end)
```

<a id="sym-1712142"></a>

## boost::numeric::ublas::coordinate_matrix::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4708 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::sort() const
```

AST · строки 4708–4741

```
4709 Если (! sorted_ && filled_ > 0)
4710   Операция — typedef index_triple_array<index_array_type, index_array_type, value_array_type> array_triple;
4711   Объявляет — array_triple ita (filled_, index1_data_, index2_data_, value_data_);
4712   Ветка препроцессора — #ifndef BOOST_UBLAS_COO_ALWAYS_DO_FULL_SORT
4713     Объявляет — const typename array_triple::iterator iunsorted = ita.begin () + sorted_filled_;
4715     Вызывает std::sort (iunsorted, ita.end ())
4716     Вызывает inplace_merge(0, sorted_filled_, filled_)
4717     Ветка препроцессора — #else
4718       Объявляет — const typename array_triple::iterator iunsorted = ita.begin ();
4719       Вызывает std::sort (iunsorted, ita.end ())
4722   Объявляет — array_size_type filled = 0;
4723   Цикл — for (array_size_type i = 1; i < filled_; ++ i)
4724     Если (index1_data_ [filled] != index1_data_ [i] || index2_data_ [filled] != index2_data_ [i])
4726       Операция — ++ filled
4727       Если (filled != i)
4728         Записывает в index1_data_ [filled] значение index1_data_ [i]
4729         Записывает в index2_data_ [filled] значение index2_data_ [i]
4730         Записывает в value_data_ [filled] значение value_data_ [i]
4732     Иначе
4733       Обновляет value_data_ [filled] операцией += с value_data_ [i]
4736   Записывает в filled_ значение filled + 1
4737   Записывает в sorted_filled_ значение filled_
4738   Записывает в sorted_ значение true
4739   Вызывает storage_invariants ()
```

<a id="sym-1712143"></a>

## boost::numeric::ublas::coordinate_matrix::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4745 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::push_back(size_type i,size_type j,const_reference t)
```

AST · строки 4745–4763

```
4746 Объявляет — size_type element1 = layout_type::index_M (i, j);
4747 Объявляет — size_type element2 = layout_type::index_m (i, j);
4749 Вызывает BOOST_UBLAS_CHECK (sorted_ && (filled_ == 0 || index1_data_ [filled_ - 1] < k_based (element1) || (index1_data_ [filled_ - 1] == k_based (element1) && index2_data_ [filled_ - 1] < k_based (element2))) , external_logic ())
4754 Если (filled_ >= capacity_)
4755   Вызывает reserve (2 * filled_, true)
4756 Вызывает BOOST_UBLAS_CHECK (filled_ < capacity_, internal_logic ())
4757 Записывает в index1_data_ [filled_] значение k_based (element1)
4758 Записывает в index2_data_ [filled_] значение k_based (element2)
4759 Записывает в value_data_ [filled_] значение t
4760 Операция — ++ filled_
4761 Записывает в sorted_filled_ значение filled_
4762 Вызывает storage_invariants ()
```

<a id="sym-1712144"></a>

## boost::numeric::ublas::coordinate_matrix::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4765 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_matrix::pop_back()
```

AST · строки 4765–4772

```
4767 Вызывает BOOST_UBLAS_CHECK (filled_ > 0, external_logic ())
4768 Операция — -- filled_
4769 Записывает в sorted_filled_ значение (std::min) (sorted_filled_, filled_)
4770 Записывает в sorted_ значение sorted_filled_ = filled_
4771 Вызывает storage_invariants ()
```

<a id="sym-1712145"></a>

## boost::numeric::ublas::coordinate_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4783 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::coordinate_matrix::at_element(size_type i,size_type j)
```

AST · строки 4783–4787

```
4784 Объявляет — pointer p = find_element (i, j);
4785 Вызывает BOOST_UBLAS_CHECK (p, bad_index ())
4786 Возвращает *p
```

<a id="sym-1712146"></a>

## boost::numeric::ublas::coordinate_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4801 · function

```
const_iterator1 boost::numeric::ublas::coordinate_matrix::find1(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 4801–4840

```
4802 Вызывает sort ()
4803 Цикл — for (;;)
4804   Объявляет — size_type address1 (layout_type::index_M (i, j));
4805   Объявляет — size_type address2 (layout_type::index_m (i, j));
4806   Объявляет — vector_const_subiterator_type itv_begin (detail::lower_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4807   Объявляет — vector_const_subiterator_type itv_end (detail::upper_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4809   Объявляет — const_subiterator_type it_begin (index2_data_.begin () + (itv_begin - index1_data_.begin ()));
4810   Объявляет — const_subiterator_type it_end (index2_data_.begin () + (itv_end - index1_data_.begin ()));
4812   Объявляет — const_subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
4813   Объявляет — vector_const_subiterator_type itv (index1_data_.begin () + (it - index2_data_.begin ()));
4814   Если (rank == 0)
4815     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
4816   Если (it != it_end && zero_based (*it) == address2)
4817     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
4818   Если (direction > 0)
4819     Если (layout_type::fast_i ())
4820       Если (it == it_end)
4821         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
4822       Записывает в i значение zero_based (*it)
4823     Иначе
4824       Если (i >= size1_)
4825         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
4826       Операция — ++ i
4828   Иначе
4829     Если (layout_type::fast_i ())
4830       Если (it == index2_data_.begin () + array_size_type (zero_based (*itv)))
4831         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
4832       Записывает в i значение zero_based (*(it - 1))
4833     Иначе
4834       Если (i == 0)
4835         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
4836       Операция — -- i
```

<a id="sym-1712147"></a>

## boost::numeric::ublas::coordinate_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4842 · function

```
iterator1 boost::numeric::ublas::coordinate_matrix::find1(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 4842–4881

```
4843 Вызывает sort ()
4844 Цикл — for (;;)
4845   Объявляет — size_type address1 (layout_type::index_M (i, j));
4846   Объявляет — size_type address2 (layout_type::index_m (i, j));
4847   Объявляет — vector_subiterator_type itv_begin (detail::lower_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4848   Объявляет — vector_subiterator_type itv_end (detail::upper_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4850   Объявляет — subiterator_type it_begin (index2_data_.begin () + (itv_begin - index1_data_.begin ()));
4851   Объявляет — subiterator_type it_end (index2_data_.begin () + (itv_end - index1_data_.begin ()));
4853   Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
4854   Объявляет — vector_subiterator_type itv (index1_data_.begin () + (it - index2_data_.begin ()));
4855   Если (rank == 0)
4856     Возвращает iterator1 (*this, rank, i, j, itv, it)
4857   Если (it != it_end && zero_based (*it) == address2)
4858     Возвращает iterator1 (*this, rank, i, j, itv, it)
4859   Если (direction > 0)
4860     Если (layout_type::fast_i ())
4861       Если (it == it_end)
4862         Возвращает iterator1 (*this, rank, i, j, itv, it)
4863       Записывает в i значение zero_based (*it)
4864     Иначе
4865       Если (i >= size1_)
4866         Возвращает iterator1 (*this, rank, i, j, itv, it)
4867       Операция — ++ i
4869   Иначе
4870     Если (layout_type::fast_i ())
4871       Если (it == index2_data_.begin () + array_size_type (zero_based (*itv)))
4872         Возвращает iterator1 (*this, rank, i, j, itv, it)
4873       Записывает в i значение zero_based (*(it - 1))
4874     Иначе
4875       Если (i == 0)
4876         Возвращает iterator1 (*this, rank, i, j, itv, it)
4877       Операция — -- i
```

<a id="sym-1712148"></a>

## boost::numeric::ublas::coordinate_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4883 · function

```
const_iterator2 boost::numeric::ublas::coordinate_matrix::find2(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 4883–4922

```
4884 Вызывает sort ()
4885 Цикл — for (;;)
4886   Объявляет — size_type address1 (layout_type::index_M (i, j));
4887   Объявляет — size_type address2 (layout_type::index_m (i, j));
4888   Объявляет — vector_const_subiterator_type itv_begin (detail::lower_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4889   Объявляет — vector_const_subiterator_type itv_end (detail::upper_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4891   Объявляет — const_subiterator_type it_begin (index2_data_.begin () + (itv_begin - index1_data_.begin ()));
4892   Объявляет — const_subiterator_type it_end (index2_data_.begin () + (itv_end - index1_data_.begin ()));
4894   Объявляет — const_subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
4895   Объявляет — vector_const_subiterator_type itv (index1_data_.begin () + (it - index2_data_.begin ()));
4896   Если (rank == 0)
4897     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
4898   Если (it != it_end && zero_based (*it) == address2)
4899     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
4900   Если (direction > 0)
4901     Если (layout_type::fast_j ())
4902       Если (it == it_end)
4903         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
4904       Записывает в j значение zero_based (*it)
4905     Иначе
4906       Если (j >= size2_)
4907         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
4908       Операция — ++ j
4910   Иначе
4911     Если (layout_type::fast_j ())
4912       Если (it == index2_data_.begin () + array_size_type (zero_based (*itv)))
4913         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
4914       Записывает в j значение zero_based (*(it - 1))
4915     Иначе
4916       Если (j == 0)
4917         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
4918       Операция — -- j
```

<a id="sym-1712149"></a>

## boost::numeric::ublas::coordinate_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4924 · function

```
iterator2 boost::numeric::ublas::coordinate_matrix::find2(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 4924–4963

```
4925 Вызывает sort ()
4926 Цикл — for (;;)
4927   Объявляет — size_type address1 (layout_type::index_M (i, j));
4928   Объявляет — size_type address2 (layout_type::index_m (i, j));
4929   Объявляет — vector_subiterator_type itv_begin (detail::lower_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4930   Объявляет — vector_subiterator_type itv_end (detail::upper_bound (index1_data_.begin (), index1_data_.begin () + filled_, k_based (address1), std::less<size_type> ()));
4932   Объявляет — subiterator_type it_begin (index2_data_.begin () + (itv_begin - index1_data_.begin ()));
4933   Объявляет — subiterator_type it_end (index2_data_.begin () + (itv_end - index1_data_.begin ()));
4935   Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (address2), std::less<size_type> ()));
4936   Объявляет — vector_subiterator_type itv (index1_data_.begin () + (it - index2_data_.begin ()));
4937   Если (rank == 0)
4938     Возвращает iterator2 (*this, rank, i, j, itv, it)
4939   Если (it != it_end && zero_based (*it) == address2)
4940     Возвращает iterator2 (*this, rank, i, j, itv, it)
4941   Если (direction > 0)
4942     Если (layout_type::fast_j ())
4943       Если (it == it_end)
4944         Возвращает iterator2 (*this, rank, i, j, itv, it)
4945       Записывает в j значение zero_based (*it)
4946     Иначе
4947       Если (j >= size2_)
4948         Возвращает iterator2 (*this, rank, i, j, itv, it)
4949       Операция — ++ j
4951   Иначе
4952     Если (layout_type::fast_j ())
4953       Если (it == index2_data_.begin () + array_size_type (zero_based (*itv)))
4954         Возвращает iterator2 (*this, rank, i, j, itv, it)
4955       Записывает в j значение zero_based (*(it - 1))
4956     Иначе
4957       Если (j == 0)
4958         Возвращает iterator2 (*this, rank, i, j, itv, it)
4959       Операция — -- j
```

<a id="sym-1712150"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4981 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::const_iterator1::const_iterator1()
```

AST · строки 4981–4982

```
4981 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
4982 Пустое тело функции.
```

<a id="sym-1712151"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4984 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::const_iterator1::const_iterator1(const self_type & m,int rank,size_type i,size_type j,const vector_const_subiterator_type & itv,const const_subiterator_type & it)
```

AST · строки 4984–4985

```
4984 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
4985 Пустое тело функции.
```

<a id="sym-1712152"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4987 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 4987–4988

```
4987 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
4988 Пустое тело функции.
```

<a id="sym-1712153"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 4992 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::coordinate_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 4992–5001

```
4993 Если (rank_ == 1 && layout_type::fast_i ())
4994   Операция — ++ it_
4995 Иначе
4996   Записывает в i_ значение index1 () + 1
4997   Если (rank_ == 1)
4998     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, 1)
5000 Возвращает *this
```

<a id="sym-1712154"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5003 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::coordinate_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 5003–5012

```
5004 Если (rank_ == 1 && layout_type::fast_i ())
5005   Операция — -- it_
5006 Иначе
5007   Записывает в i_ значение index1 () - 1
5008   Если (rank_ == 1)
5009     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, -1)
5011 Возвращает *this
```

<a id="sym-1712155"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5016 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::coordinate_matrix::const_iterator1::operator *() const
```

AST · строки 5016–5024

```
5017 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5018 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5019 Если (rank_ == 1)
5020   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
5021 Иначе
5022   Возвращает (*this) () (i_, j_)
```

<a id="sym-1712156"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5031 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::begin() const
```

AST · строки 5031–5034

```
5032 Объявляет — const self_type &m = (*this) ();
5033 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1712157"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5039 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::cbegin() const
```

AST · строки 5039–5041

```
5040 Возвращает begin ()
```

<a id="sym-1712158"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5046 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::end() const
```

AST · строки 5046–5049

```
5047 Объявляет — const self_type &m = (*this) ();
5048 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1712159"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5054 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::cend() const
```

AST · строки 5054–5056

```
5055 Возвращает end ()
```

<a id="sym-1712160"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5061 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::rbegin() const
```

AST · строки 5061–5063

```
5062 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1712161"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5068 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::crbegin() const
```

AST · строки 5068–5070

```
5069 Возвращает rbegin ()
```

<a id="sym-1712162"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5075 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::rend() const
```

AST · строки 5075–5077

```
5076 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1712163"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5082 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::const_iterator1::crend() const
```

AST · строки 5082–5084

```
5083 Возвращает rend ()
```

<a id="sym-1712164"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5089 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::const_iterator1::index1() const
```

AST · строки 5089–5097

```
5090 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
5091 Если (rank_ == 1)
5092   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
5093   Возвращает layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5094 Иначе
5095   Возвращает i_
```

<a id="sym-1712165"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5099 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::const_iterator1::index2() const
```

AST · строки 5099–5106

```
5100 Если (rank_ == 1)
5101   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
5102   Возвращает layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5103 Иначе
5104   Возвращает j_
```

<a id="sym-1712166"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5110 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::coordinate_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 5110–5118

```
5111 Вызывает container_const_reference<self_type>::assign (&it ())
5112 Записывает в rank_ значение it.rank_
5113 Записывает в i_ значение it.i_
5114 Записывает в j_ значение it.j_
5115 Записывает в itv_ значение it.itv_
5116 Записывает в it_ значение it.it_
5117 Возвращает *this
```

<a id="sym-1712167"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5122 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::coordinate_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 5122–5130

```
5123 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5125 Если (rank_ == 1 || it.rank_ == 1)
5126   Возвращает it_ == it.it_
5127 Иначе
5128   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712168"></a>

## boost::numeric::ublas::coordinate_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5141 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::coordinate_matrix::begin1() const
```

AST · строки 5141–5143

```
5142 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712169"></a>

## boost::numeric::ublas::coordinate_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5145 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::coordinate_matrix::cbegin1() const
```

AST · строки 5145–5147

```
5146 Возвращает begin1 ()
```

<a id="sym-1712170"></a>

## boost::numeric::ublas::coordinate_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5149 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::coordinate_matrix::end1() const
```

AST · строки 5149–5151

```
5150 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1712171"></a>

## boost::numeric::ublas::coordinate_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5153 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::coordinate_matrix::cend1() const
```

AST · строки 5153–5155

```
5154 Возвращает end1 ()
```

<a id="sym-1712172"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5172 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::iterator1::iterator1()
```

AST · строки 5172–5173

```
5172 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
5173 Пустое тело функции.
```

<a id="sym-1712173"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5175 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::iterator1::iterator1(self_type & m,int rank,size_type i,size_type j,const vector_subiterator_type & itv,const subiterator_type & it)
```

AST · строки 5175–5176

```
5175 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
5176 Пустое тело функции.
```

<a id="sym-1712174"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5180 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::coordinate_matrix::iterator1::operator ++()
```

Границы Ctags · строки 5180–5189

```
5181 Если (rank_ == 1 && layout_type::fast_i ())
5182   Операция — ++ it_
5183 Иначе
5184   Записывает в i_ значение index1 () + 1
5185   Если (rank_ == 1)
5186     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, 1)
5188 Возвращает *this
```

<a id="sym-1712175"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5191 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::coordinate_matrix::iterator1::operator --()
```

Границы Ctags · строки 5191–5200

```
5192 Если (rank_ == 1 && layout_type::fast_i ())
5193   Операция — -- it_
5194 Иначе
5195   Записывает в i_ значение index1 () - 1
5196   Если (rank_ == 1)
5197     Записывает в *this значение (*this) ().find1 (rank_, i_, j_, -1)
5199 Возвращает *this
```

<a id="sym-1712176"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5204 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::coordinate_matrix::iterator1::operator *() const
```

AST · строки 5204–5212

```
5205 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5206 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5207 Если (rank_ == 1)
5208   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
5209 Иначе
5210   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1712177"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5219 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::coordinate_matrix::iterator1::begin() const
```

AST · строки 5219–5222

```
5220 Объявляет — self_type &m = (*this) ();
5221 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1712178"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5227 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::coordinate_matrix::iterator1::end() const
```

AST · строки 5227–5230

```
5228 Объявляет — self_type &m = (*this) ();
5229 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1712179"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5235 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::coordinate_matrix::iterator1::rbegin() const
```

AST · строки 5235–5237

```
5236 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1712180"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5242 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::coordinate_matrix::iterator1::rend() const
```

AST · строки 5242–5244

```
5243 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1712181"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5249 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::iterator1::index1() const
```

AST · строки 5249–5257

```
5250 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
5251 Если (rank_ == 1)
5252   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
5253   Возвращает layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5254 Иначе
5255   Возвращает i_
```

<a id="sym-1712182"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5259 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::iterator1::index2() const
```

AST · строки 5259–5266

```
5260 Если (rank_ == 1)
5261   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
5262   Возвращает layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5263 Иначе
5264   Возвращает j_
```

<a id="sym-1712183"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5270 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::coordinate_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 5270–5278

```
5271 Вызывает container_reference<self_type>::assign (&it ())
5272 Записывает в rank_ значение it.rank_
5273 Записывает в i_ значение it.i_
5274 Записывает в j_ значение it.j_
5275 Записывает в itv_ значение it.itv_
5276 Записывает в it_ значение it.it_
5277 Возвращает *this
```

<a id="sym-1712184"></a>

## boost::numeric::ublas::coordinate_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5282 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::coordinate_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 5282–5290

```
5283 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5285 Если (rank_ == 1 || it.rank_ == 1)
5286   Возвращает it_ == it.it_
5287 Иначе
5288   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712185"></a>

## boost::numeric::ublas::coordinate_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5303 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::coordinate_matrix::begin1()
```

AST · строки 5303–5305

```
5304 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712186"></a>

## boost::numeric::ublas::coordinate_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5307 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::coordinate_matrix::end1()
```

AST · строки 5307–5309

```
5308 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1712187"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5326 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::const_iterator2::const_iterator2()
```

AST · строки 5326–5327

```
5326 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
5327 Пустое тело функции.
```

<a id="sym-1712188"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5329 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::const_iterator2::const_iterator2(const self_type & m,int rank,size_type i,size_type j,const vector_const_subiterator_type itv,const const_subiterator_type & it)
```

AST · строки 5329–5330

```
5329 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
5330 Пустое тело функции.
```

<a id="sym-1712189"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5332 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 5332–5333

```
5332 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
5333 Пустое тело функции.
```

<a id="sym-1712190"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5337 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::coordinate_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 5337–5346

```
5338 Если (rank_ == 1 && layout_type::fast_j ())
5339   Операция — ++ it_
5340 Иначе
5341   Записывает в j_ значение index2 () + 1
5342   Если (rank_ == 1)
5343     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, 1)
5345 Возвращает *this
```

<a id="sym-1712191"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5348 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::coordinate_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 5348–5357

```
5349 Если (rank_ == 1 && layout_type::fast_j ())
5350   Операция — -- it_
5351 Иначе
5352   Записывает в j_ значение index2 () - 1
5353   Если (rank_ == 1)
5354     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, -1)
5356 Возвращает *this
```

<a id="sym-1712192"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5361 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::coordinate_matrix::const_iterator2::operator *() const
```

AST · строки 5361–5369

```
5362 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5363 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5364 Если (rank_ == 1)
5365   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
5366 Иначе
5367   Возвращает (*this) () (i_, j_)
```

<a id="sym-1712193"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5376 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::begin() const
```

AST · строки 5376–5379

```
5377 Объявляет — const self_type &m = (*this) ();
5378 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1712194"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5384 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::cbegin() const
```

AST · строки 5384–5386

```
5385 Возвращает begin ()
```

<a id="sym-1712195"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5391 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::end() const
```

AST · строки 5391–5394

```
5392 Объявляет — const self_type &m = (*this) ();
5393 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1712196"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5399 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::cend() const
```

AST · строки 5399–5401

```
5400 Возвращает end ()
```

<a id="sym-1712197"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5406 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::rbegin() const
```

AST · строки 5406–5408

```
5407 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1712198"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5413 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::crbegin() const
```

AST · строки 5413–5415

```
5414 Возвращает rbegin ()
```

<a id="sym-1712199"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5420 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::rend() const
```

AST · строки 5420–5422

```
5421 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1712200"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5427 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::const_iterator2::crend() const
```

AST · строки 5427–5429

```
5428 Возвращает rend ()
```

<a id="sym-1712201"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5434 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::const_iterator2::index1() const
```

AST · строки 5434–5441

```
5435 Если (rank_ == 1)
5436   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
5437   Возвращает layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5438 Иначе
5439   Возвращает i_
```

<a id="sym-1712202"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5443 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::const_iterator2::index2() const
```

AST · строки 5443–5451

```
5444 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
5445 Если (rank_ == 1)
5446   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
5447   Возвращает layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5448 Иначе
5449   Возвращает j_
```

<a id="sym-1712203"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5455 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::coordinate_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 5455–5463

```
5456 Вызывает container_const_reference<self_type>::assign (&it ())
5457 Записывает в rank_ значение it.rank_
5458 Записывает в i_ значение it.i_
5459 Записывает в j_ значение it.j_
5460 Записывает в itv_ значение it.itv_
5461 Записывает в it_ значение it.it_
5462 Возвращает *this
```

<a id="sym-1712204"></a>

## boost::numeric::ublas::coordinate_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5467 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::coordinate_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 5467–5475

```
5468 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5470 Если (rank_ == 1 || it.rank_ == 1)
5471   Возвращает it_ == it.it_
5472 Иначе
5473   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712205"></a>

## boost::numeric::ublas::coordinate_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5486 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::coordinate_matrix::begin2() const
```

AST · строки 5486–5488

```
5487 Возвращает find2 (0, 0, 0)
```

<a id="sym-1712206"></a>

## boost::numeric::ublas::coordinate_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5490 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::coordinate_matrix::cbegin2() const
```

AST · строки 5490–5492

```
5491 Возвращает begin2 ()
```

<a id="sym-1712207"></a>

## boost::numeric::ublas::coordinate_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5494 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::coordinate_matrix::end2() const
```

AST · строки 5494–5496

```
5495 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1712208"></a>

## boost::numeric::ublas::coordinate_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5498 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::coordinate_matrix::cend2() const
```

AST · строки 5498–5500

```
5499 Возвращает end2 ()
```

<a id="sym-1712209"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5517 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::iterator2::iterator2()
```

AST · строки 5517–5518

```
5517 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
5518 Пустое тело функции.
```

<a id="sym-1712210"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5520 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_matrix::iterator2::iterator2(self_type & m,int rank,size_type i,size_type j,const vector_subiterator_type & itv,const subiterator_type & it)
```

AST · строки 5520–5521

```
5520 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
5521 Пустое тело функции.
```

<a id="sym-1712211"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5525 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::coordinate_matrix::iterator2::operator ++()
```

Границы Ctags · строки 5525–5534

```
5526 Если (rank_ == 1 && layout_type::fast_j ())
5527   Операция — ++ it_
5528 Иначе
5529   Записывает в j_ значение index2 () + 1
5530   Если (rank_ == 1)
5531     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, 1)
5533 Возвращает *this
```

<a id="sym-1712212"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5536 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::coordinate_matrix::iterator2::operator --()
```

Границы Ctags · строки 5536–5545

```
5537 Если (rank_ == 1 && layout_type::fast_j ())
5538   Операция — -- it_
5539 Иначе
5540   Записывает в j_ значение index2 ()
5541   Если (rank_ == 1)
5542     Записывает в *this значение (*this) ().find2 (rank_, i_, j_, -1)
5544 Возвращает *this
```

<a id="sym-1712213"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5549 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::coordinate_matrix::iterator2::operator *() const
```

AST · строки 5549–5557

```
5550 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5551 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5552 Если (rank_ == 1)
5553   Возвращает (*this) ().value_data_ [it_ - (*this) ().index2_data_.begin ()]
5554 Иначе
5555   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1712214"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5564 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::coordinate_matrix::iterator2::begin() const
```

AST · строки 5564–5567

```
5565 Объявляет — self_type &m = (*this) ();
5566 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1712215"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5572 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::coordinate_matrix::iterator2::end() const
```

AST · строки 5572–5575

```
5573 Объявляет — self_type &m = (*this) ();
5574 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1712216"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5580 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::coordinate_matrix::iterator2::rbegin() const
```

AST · строки 5580–5582

```
5581 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1712217"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5587 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::coordinate_matrix::iterator2::rend() const
```

AST · строки 5587–5589

```
5588 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1712218"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5594 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::iterator2::index1() const
```

AST · строки 5594–5601

```
5595 Если (rank_ == 1)
5596   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size1 (), bad_index ())
5597   Возвращает layout_type::index_M ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5598 Иначе
5599   Возвращает i_
```

<a id="sym-1712219"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5603 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::iterator2::index2() const
```

AST · строки 5603–5611

```
5604 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
5605 Если (rank_ == 1)
5606   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_)) < (*this) ().size2 (), bad_index ())
5607   Возвращает layout_type::index_m ((*this) ().zero_based (*itv_), (*this) ().zero_based (*it_))
5608 Иначе
5609   Возвращает j_
```

<a id="sym-1712220"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5615 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::coordinate_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 5615–5623

```
5616 Вызывает container_reference<self_type>::assign (&it ())
5617 Записывает в rank_ значение it.rank_
5618 Записывает в i_ значение it.i_
5619 Записывает в j_ значение it.j_
5620 Записывает в itv_ значение it.itv_
5621 Записывает в it_ значение it.it_
5622 Возвращает *this
```

<a id="sym-1712221"></a>

## boost::numeric::ublas::coordinate_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5627 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::coordinate_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 5627–5635

```
5628 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5630 Если (rank_ == 1 || it.rank_ == 1)
5631   Возвращает it_ == it.it_
5632 Иначе
5633   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1712222"></a>

## boost::numeric::ublas::coordinate_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5648 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::coordinate_matrix::begin2()
```

AST · строки 5648–5650

```
5649 Возвращает find2 (0, 0, 0)
```

<a id="sym-1712223"></a>

## boost::numeric::ublas::coordinate_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5652 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::coordinate_matrix::end2()
```

AST · строки 5652–5654

```
5653 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1712224"></a>

## boost::numeric::ublas::coordinate_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5659 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::rbegin1() const
```

AST · строки 5659–5661

```
5660 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1712225"></a>

## boost::numeric::ublas::coordinate_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5663 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::crbegin1() const
```

AST · строки 5663–5665

```
5664 Возвращает rbegin1 ()
```

<a id="sym-1712226"></a>

## boost::numeric::ublas::coordinate_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5667 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::rend1() const
```

AST · строки 5667–5669

```
5668 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1712227"></a>

## boost::numeric::ublas::coordinate_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5671 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::coordinate_matrix::crend1() const
```

AST · строки 5671–5673

```
5672 Возвращает rend1 ()
```

<a id="sym-1712228"></a>

## boost::numeric::ublas::coordinate_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5676 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::coordinate_matrix::rbegin1()
```

AST · строки 5676–5678

```
5677 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1712229"></a>

## boost::numeric::ublas::coordinate_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5680 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::coordinate_matrix::rend1()
```

AST · строки 5680–5682

```
5681 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1712230"></a>

## boost::numeric::ublas::coordinate_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5685 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::rbegin2() const
```

AST · строки 5685–5687

```
5686 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1712231"></a>

## boost::numeric::ublas::coordinate_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5689 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::crbegin2() const
```

AST · строки 5689–5691

```
5690 Возвращает rbegin2 ()
```

<a id="sym-1712232"></a>

## boost::numeric::ublas::coordinate_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5693 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::rend2() const
```

AST · строки 5693–5695

```
5694 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1712233"></a>

## boost::numeric::ublas::coordinate_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5697 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::coordinate_matrix::crend2() const
```

AST · строки 5697–5699

```
5698 Возвращает rend2 ()
```

<a id="sym-1712234"></a>

## boost::numeric::ublas::coordinate_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5702 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::coordinate_matrix::rbegin2()
```

AST · строки 5702–5704

```
5703 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1712235"></a>

## boost::numeric::ublas::coordinate_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5706 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::coordinate_matrix::rend2()
```

AST · строки 5706–5708

```
5707 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1712236"></a>

## boost::numeric::ublas::coordinate_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5712 · function

```
void boost::numeric::ublas::coordinate_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 5712–5729

```
5713 Объявляет — serialization::collection_size_type s1 (size1_);
5714 Объявляет — serialization::collection_size_type s2 (size2_);
5715 Операция — ar & serialization::make_nvp("size1",s1)
5716 Операция — ar & serialization::make_nvp("size2",s2)
5717 Если (Archive::is_loading::value)
5718   Записывает в size1_ значение s1
5719   Записывает в size2_ значение s2
5721 Операция — ar & serialization::make_nvp("capacity", capacity_)
5722 Операция — ar & serialization::make_nvp("filled", filled_)
5723 Операция — ar & serialization::make_nvp("sorted_filled", sorted_filled_)
5724 Операция — ar & serialization::make_nvp("sorted", sorted_)
5725 Операция — ar & serialization::make_nvp("index1_data", index1_data_)
5726 Операция — ar & serialization::make_nvp("index2_data", index2_data_)
5727 Операция — ar & serialization::make_nvp("value_data", value_data_)
5728 Вызывает storage_invariants()
```

<a id="sym-1712237"></a>

## boost::numeric::ublas::coordinate_matrix::storage_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5732 · function

```
void boost::numeric::ublas::coordinate_matrix::storage_invariants() const
```

AST · строки 5732–5740

```
5734 Вызывает BOOST_UBLAS_CHECK (capacity_ == index1_data_.size (), internal_logic ())
5735 Вызывает BOOST_UBLAS_CHECK (capacity_ == index2_data_.size (), internal_logic ())
5736 Вызывает BOOST_UBLAS_CHECK (capacity_ == value_data_.size (), internal_logic ())
5737 Вызывает BOOST_UBLAS_CHECK (filled_ <= capacity_, internal_logic ())
5738 Вызывает BOOST_UBLAS_CHECK (sorted_filled_ <= filled_, internal_logic ())
5739 Вызывает BOOST_UBLAS_CHECK (sorted_ == (sorted_filled_ == filled_), internal_logic ())
```

<a id="sym-1712238"></a>

## boost::numeric::ublas::coordinate_matrix::zero_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5754 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::zero_based(size_type k_based_index)
```

AST · строки 5754–5756

```
5755 Возвращает k_based_index - IB
```

<a id="sym-1712239"></a>

## boost::numeric::ublas::coordinate_matrix::k_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 5758 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_matrix::k_based(size_type zero_based_index)
```

AST · строки 5758–5760

```
5759 Возвращает zero_based_index + IB
```

<a id="sym-1712240"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::matrix_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 43 · function

```
boost::numeric::ublas::detail::matrix_vector_iterator::matrix_vector_iterator()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1712241"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::matrix_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 47 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::detail::matrix_vector_iterator::matrix_vector_iterator(Matrix & matrix,std::size_t position)
```

AST · строки 47–48

```
48 Инициализирует — : matrix_(&matrix),position_(position)
48 Пустое тело функции.
```

<a id="sym-1712242"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::matrix_vector_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 52 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::detail::matrix_vector_iterator::matrix_vector_iterator(matrix_vector_iterator<M,R> const & other)
```

AST · строки 52–53

```
53 Инициализирует — : matrix_(other.matrix_),position_(other.position_)
53 Пустое тело функции.
```

<a id="sym-1712243"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 60 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::matrix_vector_iterator::increment()
```

AST · строки 60–62

```
61 Операция — ++position_
```

<a id="sym-1712244"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 65 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::matrix_vector_iterator::decrement()
```

AST · строки 65–67

```
66 Операция — --position_
```

<a id="sym-1712245"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 70 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::matrix_vector_iterator::advance(std::ptrdiff_t n)
```

AST · строки 70–72

```
71 Обновляет position_ операцией += с n
```

<a id="sym-1712246"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 76 · function

```
BOOST_UBLAS_INLINE std::ptrdiff_t boost::numeric::ublas::detail::matrix_vector_iterator::distance_to(matrix_vector_iterator<M,R> const & other) const
```

AST · строки 76–79

```
77 Вызывает BOOST_UBLAS_CHECK (matrix_ == other.matrix_, external_logic ())
78 Возвращает (std::ptrdiff_t)other.position_ - (std::ptrdiff_t)position_
```

<a id="sym-1712247"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 83 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::matrix_vector_iterator::equal(matrix_vector_iterator<M,R> const & other) const
```

AST · строки 83–86

```
84 Вызывает BOOST_UBLAS_CHECK (matrix_ == other.matrix_, external_logic ())
85 Возвращает (position_ == other.position_)
```

<a id="sym-1712248"></a>

## boost::numeric::ublas::detail::matrix_vector_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 89 · function

```
BOOST_UBLAS_INLINE Reference boost::numeric::ublas::detail::matrix_vector_iterator::dereference() const
```

Возвращает результат Reference с аргументами *matrix_,position_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает Reference(*matrix_,position_)
```

<a id="sym-1712249"></a>

## boost::numeric::ublas::matrix_row_vector::matrix_row_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 123 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row_vector::matrix_row_vector(Matrix & matrix)
```

AST · строки 123–125

```
123 Инициализирует — : matrix_(&matrix)
124 Пустое тело функции.
```

<a id="sym-1712250"></a>

## boost::numeric::ublas::matrix_row_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_row_vector::begin()
```

Возвращает результат iterator с аргументами *matrix_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает iterator(*matrix_, 0)
```

<a id="sym-1712251"></a>

## boost::numeric::ublas::matrix_row_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 133 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row_vector::begin() const
```

Возвращает результат const_iterator с аргументами *matrix_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает const_iterator(*matrix_, 0)
```

<a id="sym-1712252"></a>

## boost::numeric::ublas::matrix_row_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 138 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row_vector::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает begin()
```

<a id="sym-1712253"></a>

## boost::numeric::ublas::matrix_row_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 143 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_row_vector::end()
```

AST · строки 143–145

```
144 Возвращает iterator(*matrix_, matrix_->size1())
```

<a id="sym-1712254"></a>

## boost::numeric::ublas::matrix_row_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 148 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row_vector::end() const
```

AST · строки 148–150

```
149 Возвращает const_iterator(*matrix_, matrix_->size1())
```

<a id="sym-1712255"></a>

## boost::numeric::ublas::matrix_row_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 153 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row_vector::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает end()
```

<a id="sym-1712256"></a>

## boost::numeric::ublas::matrix_row_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 158 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_row_vector::rbegin()
```

AST · строки 158–160

```
159 Возвращает reverse_iterator(end())
```

<a id="sym-1712257"></a>

## boost::numeric::ublas::matrix_row_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 163 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row_vector::rbegin() const
```

AST · строки 163–165

```
164 Возвращает const_reverse_iterator(end())
```

<a id="sym-1712258"></a>

## boost::numeric::ublas::matrix_row_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 168 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row_vector::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–170

```
169 Возвращает rbegin()
```

<a id="sym-1712259"></a>

## boost::numeric::ublas::matrix_row_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 173 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_row_vector::rend()
```

AST · строки 173–175

```
174 Возвращает reverse_iterator(begin())
```

<a id="sym-1712260"></a>

## boost::numeric::ublas::matrix_row_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 178 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row_vector::rend() const
```

AST · строки 178–180

```
179 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1712261"></a>

## boost::numeric::ublas::matrix_row_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 183 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row_vector::crend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает end()
```

<a id="sym-1712262"></a>

## boost::numeric::ublas::matrix_row_vector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 188 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_row_vector::operator ()(size_type index)
```

Возвращает результат value_type с аргументами *matrix_, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает value_type(*matrix_, index)
```

<a id="sym-1712263"></a>

## boost::numeric::ublas::matrix_row_vector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 193 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_row_vector::operator ()(size_type index) const
```

Возвращает результат value_type с аргументами *matrix_, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает value_type(*matrix_, index)
```

<a id="sym-1712264"></a>

## boost::numeric::ublas::matrix_row_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 198 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row_vector::operator [](size_type index)
```

AST · строки 198–200

```
199 Возвращает (*this) (index)
```

<a id="sym-1712265"></a>

## boost::numeric::ublas::matrix_row_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 203 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_row_vector::operator [](size_type index) const
```

AST · строки 203–205

```
204 Возвращает (*this) (index)
```

<a id="sym-1712266"></a>

## boost::numeric::ublas::matrix_row_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 208 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_row_vector::size() const
```

Возвращает результат matrix_->size1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает matrix_->size1()
```

<a id="sym-1712267"></a>

## boost::numeric::ublas::matrix_row_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 213 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_row_vector::resize(size_type size,bool preserve=true)
```

AST · строки 213–215

```
214 Вызывает matrix_->resize(size, matrix_->size2(), preserve)
```

<a id="sym-1712268"></a>

## boost::numeric::ublas::make_row_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 232 · function

```
BOOST_UBLAS_INLINE matrix_row_vector<Matrix> boost::numeric::ublas::make_row_vector(matrix_expression<Matrix> & matrix)
```

AST · строки 232–234

```
233 Возвращает matrix_row_vector<Matrix>(matrix())
```

<a id="sym-1712269"></a>

## boost::numeric::ublas::make_row_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 247 · function

```
BOOST_UBLAS_INLINE matrix_row_vector<Matrix const> boost::numeric::ublas::make_row_vector(matrix_expression<Matrix> const & matrix)
```

AST · строки 247–249

```
248 Возвращает matrix_row_vector<Matrix const>(matrix())
```

<a id="sym-1712270"></a>

## boost::numeric::ublas::matrix_column_vector::matrix_column_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 276 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column_vector::matrix_column_vector(Matrix & matrix)
```

AST · строки 276–278

```
276 Инициализирует — : matrix_(&matrix)
277 Пустое тело функции.
```

<a id="sym-1712271"></a>

## boost::numeric::ublas::matrix_column_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 281 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_column_vector::begin()
```

Возвращает результат iterator с аргументами *matrix_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает iterator(*matrix_, 0)
```

<a id="sym-1712272"></a>

## boost::numeric::ublas::matrix_column_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 286 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column_vector::begin() const
```

Возвращает результат const_iterator с аргументами *matrix_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–288

```
287 Возвращает const_iterator(*matrix_, 0)
```

<a id="sym-1712273"></a>

## boost::numeric::ublas::matrix_column_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 291 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column_vector::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–293

```
292 Возвращает begin()
```

<a id="sym-1712274"></a>

## boost::numeric::ublas::matrix_column_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 296 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_column_vector::end()
```

AST · строки 296–298

```
297 Возвращает iterator(*matrix_, matrix_->size2())
```

<a id="sym-1712275"></a>

## boost::numeric::ublas::matrix_column_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 301 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column_vector::end() const
```

AST · строки 301–303

```
302 Возвращает const_iterator(*matrix_, matrix_->size2())
```

<a id="sym-1712276"></a>

## boost::numeric::ublas::matrix_column_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 306 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column_vector::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–308

```
307 Возвращает end()
```

<a id="sym-1712277"></a>

## boost::numeric::ublas::matrix_column_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 311 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_column_vector::rbegin()
```

AST · строки 311–313

```
312 Возвращает reverse_iterator(end())
```

<a id="sym-1712278"></a>

## boost::numeric::ublas::matrix_column_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 316 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column_vector::rbegin() const
```

AST · строки 316–318

```
317 Возвращает const_reverse_iterator(end())
```

<a id="sym-1712279"></a>

## boost::numeric::ublas::matrix_column_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 321 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column_vector::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–323

```
322 Возвращает rbegin()
```

<a id="sym-1712280"></a>

## boost::numeric::ublas::matrix_column_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 326 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_column_vector::rend()
```

AST · строки 326–328

```
327 Возвращает reverse_iterator(begin())
```

<a id="sym-1712281"></a>

## boost::numeric::ublas::matrix_column_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 331 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column_vector::rend() const
```

AST · строки 331–333

```
332 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1712282"></a>

## boost::numeric::ublas::matrix_column_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 336 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column_vector::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–338

```
337 Возвращает rend()
```

<a id="sym-1712283"></a>

## boost::numeric::ublas::matrix_column_vector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_column_vector::operator ()(size_type index)
```

Возвращает результат value_type с аргументами *matrix_, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–343

```
342 Возвращает value_type(*matrix_, index)
```

<a id="sym-1712284"></a>

## boost::numeric::ublas::matrix_column_vector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 346 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_column_vector::operator ()(size_type index) const
```

Возвращает результат value_type с аргументами *matrix_, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–348

```
347 Возвращает value_type(*matrix_, index)
```

<a id="sym-1712285"></a>

## boost::numeric::ublas::matrix_column_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 351 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column_vector::operator [](size_type index)
```

AST · строки 351–353

```
352 Возвращает (*this) (index)
```

<a id="sym-1712286"></a>

## boost::numeric::ublas::matrix_column_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 356 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_column_vector::operator [](size_type index) const
```

AST · строки 356–358

```
357 Возвращает (*this) (index)
```

<a id="sym-1712287"></a>

## boost::numeric::ublas::matrix_column_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 361 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_column_vector::size() const
```

Возвращает результат matrix_->size2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–363

```
362 Возвращает matrix_->size2()
```

<a id="sym-1712288"></a>

## boost::numeric::ublas::matrix_column_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 366 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_column_vector::resize(size_type size,bool preserve=true)
```

AST · строки 366–368

```
367 Вызывает matrix_->resize(matrix_->size1(), size, preserve)
```

<a id="sym-1712289"></a>

## boost::numeric::ublas::make_column_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 385 · function

```
BOOST_UBLAS_INLINE matrix_column_vector<Matrix> boost::numeric::ublas::make_column_vector(matrix_expression<Matrix> & matrix)
```

AST · строки 385–387

```
386 Возвращает matrix_column_vector<Matrix>(matrix())
```

<a id="sym-1712290"></a>

## boost::numeric::ublas::make_column_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_vector.hpp, строка 400 · function

```
BOOST_UBLAS_INLINE matrix_column_vector<Matrix const> boost::numeric::ublas::make_column_vector(matrix_expression<Matrix> const & matrix)
```

AST · строки 400–402

```
401 Возвращает matrix_column_vector<Matrix const>(matrix())
```

<a id="sym-1712291"></a>

## boost::numeric::ublas::opencl::element_wise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 23 · function

```
void boost::numeric::ublas::opencl::element_wise(ublas::matrix<T,L1,opencl::storage> const & a,ublas::matrix<T,L2,opencl::storage> const & b,ublas::matrix<T,L3,opencl::storage> & result,O op,compute::command_queue & queue)
```

AST · строки 23–40

```
28 Вызывает assert(a.device() == b.device() && a.device() == result.device() && a.device() == queue.get_device())
31 Вызывает assert(a.size1() == b.size1() && a.size2() == b.size2())
33 Вызывает compute::transform(a.begin(), a.end(), b.begin(), result.begin(), op, queue)
39 Вызывает queue.finish()
```

<a id="sym-1712292"></a>

## boost::numeric::ublas::opencl::element_wise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 43 · function

```
void boost::numeric::ublas::opencl::element_wise(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,ublas::matrix<T,L3,A> & result,O op,compute::command_queue & queue)
```

AST · строки 43–54

```
49 Объявляет — ublas::matrix<T, L1, opencl::storage> adev(a, queue);
50 Объявляет — ublas::matrix<T, L2, opencl::storage> bdev(b, queue);
51 Объявляет — ublas::matrix<T, L3, opencl::storage> rdev(a.size1(), b.size2(), queue.get_context());
52 Вызывает element_wise(adev, bdev, rdev, op, queue)
53 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712293"></a>

## boost::numeric::ublas::opencl::element_wise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 57 · function

```
ublas::matrix<T,L1,A> boost::numeric::ublas::opencl::element_wise(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,O op,compute::command_queue & queue)
```

AST · строки 57–65

```
62 Объявляет — ublas::matrix<T, L1, A> result(a.size1(), b.size2());
63 Вызывает element_wise(a, b, result, op, queue)
64 Возвращает result
```

<a id="sym-1712294"></a>

## boost::numeric::ublas::opencl::element_wise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 68 · function

```
void boost::numeric::ublas::opencl::element_wise(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,O op,compute::command_queue & queue)
```

AST · строки 68–85

```
74 Вызывает assert(a.device() == b.device() && a.device() == result.device() && a.device() == queue.get_device())
77 Вызывает assert(a.size() == b.size())
78 Вызывает compute::transform(a.begin(), a.end(), b.begin(), result.begin(), op, queue)
84 Вызывает queue.finish()
```

<a id="sym-1712295"></a>

## boost::numeric::ublas::opencl::element_wise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 88 · function

```
void boost::numeric::ublas::opencl::element_wise(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,ublas::vector<T,A> & result,O op,compute::command_queue & queue)
```

AST · строки 88–99

```
94 Объявляет — ublas::vector<T, opencl::storage> adev(a, queue);
95 Объявляет — ublas::vector<T, opencl::storage> bdev(b, queue);
96 Объявляет — ublas::vector<T, opencl::storage> rdev(a.size(), queue.get_context());
97 Вызывает element_wise(adev, bdev, rdev, op, queue)
98 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712296"></a>

## boost::numeric::ublas::opencl::element_wise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 102 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_wise(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,O op,compute::command_queue & queue)
```

AST · строки 102–110

```
107 Объявляет — ublas::vector<T, A> result(a.size());
108 Вызывает element_wise(a, b, result, op, queue)
109 Возвращает result
```

<a id="sym-1712297"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 113 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::matrix<T,L1,opencl::storage> const & a,ublas::matrix<T,L2,opencl::storage> const & b,ublas::matrix<T,L3,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 113–119

```
118 Вызывает element_wise(a, b, result, compute::plus<T>(), queue)
```

<a id="sym-1712298"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 122 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,ublas::matrix<T,L3,A> & result,compute::command_queue & queue)
```

AST · строки 122–128

```
127 Вызывает element_wise(a, b, result, compute::plus<T>(), queue)
```

<a id="sym-1712299"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 131 · function

```
ublas::matrix<T,L1,A> boost::numeric::ublas::opencl::element_add(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,compute::command_queue & queue)
```

AST · строки 131–136

```
135 Возвращает element_wise(a, b, compute::plus<T>(), queue)
```

<a id="sym-1712300"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 139 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 139–145

```
144 Вызывает element_wise(a, b, result, compute::plus<T>(), queue)
```

<a id="sym-1712301"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 148 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 148–154

```
153 Вызывает element_wise(a, b, result, compute::plus<T>(), queue)
```

<a id="sym-1712302"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 157 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_add(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 157–162

```
161 Возвращает element_wise(a, b, compute::plus<T>(), queue)
```

<a id="sym-1712303"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 165 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::matrix<T,L,opencl::storage> const & m,T value,ublas::matrix<T,L,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 165–173

```
169 Вызывает assert(m.device() == result.device() && m.device() == queue.get_device())
170 Вызывает assert(m.size1() == result.size1() && m.size2() == result.size2())
171 Вызывает compute::transform(m.begin(), m.end(), result.begin(), lambda::_1 + value, queue)
172 Вызывает queue.finish()
```

<a id="sym-1712304"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 176 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::matrix<T,L,A> const & m,T value,ublas::matrix<T,L,A> & result,compute::command_queue & queue)
```

AST · строки 176–184

```
180 Объявляет — ublas::matrix<T, L, opencl::storage> mdev(m, queue);
181 Объявляет — ublas::matrix<T, L, opencl::storage> rdev(result.size1(), result.size2(), queue.get_context());
182 Вызывает element_add(mdev, value, rdev, queue)
183 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712305"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 187 · function

```
ublas::matrix<T,L,A> boost::numeric::ublas::opencl::element_add(ublas::matrix<T,L,A> const & m,T value,compute::command_queue & queue)
```

AST · строки 187–193

```
190 Объявляет — ublas::matrix<T, L, A> result(m.size1(), m.size2());
191 Вызывает element_add(m, value, result, queue)
192 Возвращает result
```

<a id="sym-1712306"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 196 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::vector<T,opencl::storage> const & v,T value,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 196–204

```
200 Вызывает assert(v.device() == result.device() && v.device() == queue.get_device())
201 Вызывает assert(v.size() == result.size())
202 Вызывает compute::transform(v.begin(), v.end(), result.begin(), lambda::_1 + value, queue)
203 Вызывает queue.finish()
```

<a id="sym-1712307"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 207 · function

```
void boost::numeric::ublas::opencl::element_add(ublas::vector<T,A> const & v,T value,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 207–215

```
211 Объявляет — ublas::vector<T, opencl::storage> vdev(v, queue);
212 Объявляет — ublas::vector<T, opencl::storage> rdev(v.size(), queue.get_context());
213 Вызывает element_add(vdev, value, rdev, queue)
214 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712308"></a>

## boost::numeric::ublas::opencl::element_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 218 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_add(ublas::vector<T,A> const & v,T value,compute::command_queue & queue)
```

AST · строки 218–224

```
221 Объявляет — ublas::vector<T, A> result(v.size());
222 Вызывает element_add(v, value, result, queue)
223 Возвращает result
```

<a id="sym-1712309"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 227 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::matrix<T,L1,opencl::storage> const & a,ublas::matrix<T,L2,opencl::storage> const & b,ublas::matrix<T,L3,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 227–233

```
232 Вызывает element_wise(a, b, compute::minus<T>(), result, queue)
```

<a id="sym-1712310"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 236 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,ublas::matrix<T,L3,A> & result,compute::command_queue & queue)
```

AST · строки 236–242

```
241 Вызывает element_wise(a, b, result, compute::minus<T>(), queue)
```

<a id="sym-1712311"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 245 · function

```
ublas::matrix<T,L1,A> boost::numeric::ublas::opencl::element_sub(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,compute::command_queue & queue)
```

AST · строки 245–250

```
249 Возвращает element_wise(a, b, compute::minus<T>(), queue)
```

<a id="sym-1712312"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 253 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 253–259

```
258 Вызывает element_wise(a, b, result, compute::minus<T>(), queue)
```

<a id="sym-1712313"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 262 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 262–268

```
267 Вызывает element_wise(a, b, result, compute::minus<T>(), queue)
```

<a id="sym-1712314"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 271 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_sub(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 271–276

```
275 Возвращает element_wise(a, b, compute::minus<T>(), queue)
```

<a id="sym-1712315"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 279 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::matrix<T,L,opencl::storage> const & m,T value,ublas::matrix<T,L,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 279–287

```
283 Вызывает assert(m.device() == result.device() && m.device() == queue.get_device())
284 Вызывает assert(m.size1() == result.size1() && m.size2() == result.size2())
285 Вызывает compute::transform(m.begin(), m.end(), result.begin(), lambda::_1 - value, queue)
286 Вызывает queue.finish()
```

<a id="sym-1712316"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 290 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::matrix<T,L,A> const & m,T value,ublas::matrix<T,L,A> & result,compute::command_queue & queue)
```

AST · строки 290–298

```
294 Объявляет — ublas::matrix<T, L, opencl::storage> mdev(m, queue);
295 Объявляет — ublas::matrix<T, L, opencl::storage> rdev(result.size1(), result.size2(), queue.get_context());
296 Вызывает element_sub(mdev, value, rdev, queue)
297 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712317"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 301 · function

```
ublas::matrix<T,L,A> boost::numeric::ublas::opencl::element_sub(ublas::matrix<T,L,A> const & m,T value,compute::command_queue & queue)
```

AST · строки 301–307

```
304 Объявляет — ublas::matrix<T, L, A> result(m.size1(), m.size2());
305 Вызывает element_sub(m, value, result, queue)
306 Возвращает result
```

<a id="sym-1712318"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 310 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::vector<T,opencl::storage> const & v,T value,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 310–318

```
314 Вызывает assert(v.device() == result.device() && v.device() == queue.get_device())
315 Вызывает assert(v.size() == result.size())
316 Вызывает compute::transform(v.begin(), v.end(), result.begin(), lambda::_1 - value, queue)
317 Вызывает queue.finish()
```

<a id="sym-1712319"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 321 · function

```
void boost::numeric::ublas::opencl::element_sub(ublas::vector<T,A> const & v,T value,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 321–329

```
325 Объявляет — ublas::vector<T, opencl::storage> vdev(v, queue);
326 Объявляет — ublas::vector<T, opencl::storage> rdev(v.size(), queue.get_context());
327 Вызывает element_sub(vdev, value, rdev, queue)
328 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712320"></a>

## boost::numeric::ublas::opencl::element_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 332 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_sub(ublas::vector<T,A> const & v,T value,compute::command_queue & queue)
```

AST · строки 332–338

```
335 Объявляет — ublas::vector<T, A> result(v.size());
336 Вызывает element_sub(v, value, result, queue)
337 Возвращает result
```

<a id="sym-1712321"></a>

## boost::numeric::ublas::opencl::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 341 · function

```
void boost::numeric::ublas::opencl::element_prod(ublas::matrix<T,L1,opencl::storage> const & a,ublas::matrix<T,L2,opencl::storage> const & b,ublas::matrix<T,L3,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 341–347

```
346 Вызывает element_wise(a, b, result, compute::multiplies<T>(), queue)
```

<a id="sym-1712322"></a>

## boost::numeric::ublas::opencl::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 350 · function

```
void boost::numeric::ublas::opencl::element_prod(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,ublas::matrix<T,L3,A> & result,compute::command_queue & queue)
```

AST · строки 350–356

```
355 Вызывает element_wise(a, b, result, compute::multiplies<T>(), queue)
```

<a id="sym-1712323"></a>

## boost::numeric::ublas::opencl::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 359 · function

```
ublas::matrix<T,L1,A> boost::numeric::ublas::opencl::element_prod(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,compute::command_queue & queue)
```

AST · строки 359–364

```
363 Возвращает element_wise(a, b, compute::multiplies<T>(), queue)
```

<a id="sym-1712324"></a>

## boost::numeric::ublas::opencl::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 367 · function

```
void boost::numeric::ublas::opencl::element_prod(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 367–373

```
372 Вызывает element_wise(a, b, result, compute::multiplies<T>(), queue)
```

<a id="sym-1712325"></a>

## boost::numeric::ublas::opencl::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 376 · function

```
void boost::numeric::ublas::opencl::element_prod(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 376–382

```
381 Вызывает element_wise(a, b, result, compute::multiplies<T>(), queue)
```

<a id="sym-1712326"></a>

## boost::numeric::ublas::opencl::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 385 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_prod(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 385–390

```
389 Возвращает element_wise(a, b, compute::multiplies<T>(), queue)
```

<a id="sym-1712327"></a>

## boost::numeric::ublas::opencl::element_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 393 · function

```
void boost::numeric::ublas::opencl::element_scale(ublas::matrix<T,L,opencl::storage> const & m,T value,ublas::matrix<T,L,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 393–401

```
397 Вызывает assert(m.device() == result.device() && m.device() == queue.get_device())
398 Вызывает assert(m.size1() == result.size1() && m.size2() == result.size2())
399 Вызывает compute::transform(m.begin(), m.end(), result.begin(), lambda::_1 * value, queue)
400 Вызывает queue.finish()
```

<a id="sym-1712328"></a>

## boost::numeric::ublas::opencl::element_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 404 · function

```
void boost::numeric::ublas::opencl::element_scale(ublas::matrix<T,L,A> const & m,T value,ublas::matrix<T,L,A> & result,compute::command_queue & queue)
```

AST · строки 404–412

```
408 Объявляет — ublas::matrix<T, L, opencl::storage> mdev(m, queue);
409 Объявляет — ublas::matrix<T, L, opencl::storage> rdev(result.size1(), result.size2(), queue.get_context());
410 Вызывает element_scale(mdev, value, rdev, queue)
411 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712329"></a>

## boost::numeric::ublas::opencl::element_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 415 · function

```
ublas::matrix<T,L,A> boost::numeric::ublas::opencl::element_scale(ublas::matrix<T,L,A> const & m,T value,compute::command_queue & queue)
```

AST · строки 415–421

```
418 Объявляет — ublas::matrix<T, L, A> result(m.size1(), m.size2());
419 Вызывает element_scale(m, value, result, queue)
420 Возвращает result
```

<a id="sym-1712330"></a>

## boost::numeric::ublas::opencl::element_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 424 · function

```
void boost::numeric::ublas::opencl::element_scale(ublas::vector<T,opencl::storage> const & v,T value,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 424–432

```
428 Вызывает assert(v.device() == result.device() && v.device() == queue.get_device())
429 Вызывает assert(v.size() == result.size())
430 Вызывает compute::transform(v.begin(), v.end(), result.begin(), lambda::_1 * value, queue)
431 Вызывает queue.finish()
```

<a id="sym-1712331"></a>

## boost::numeric::ublas::opencl::element_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 435 · function

```
void boost::numeric::ublas::opencl::element_scale(ublas::vector<T,A> const & v,T value,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 435–443

```
439 Объявляет — ublas::vector<T, opencl::storage> vdev(v, queue);
440 Объявляет — ublas::vector<T, opencl::storage> rdev(v.size(), queue.get_context());
441 Вызывает element_scale(vdev, value, rdev, queue)
442 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712332"></a>

## boost::numeric::ublas::opencl::element_scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 446 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_scale(ublas::vector<T,A> const & v,T value,compute::command_queue & queue)
```

AST · строки 446–452

```
449 Объявляет — ublas::vector<T, A> result(v.size());
450 Вызывает element_scale(v, value, result, queue)
451 Возвращает result
```

<a id="sym-1712333"></a>

## boost::numeric::ublas::opencl::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 455 · function

```
void boost::numeric::ublas::opencl::element_div(ublas::matrix<T,L1,opencl::storage> const & a,ublas::matrix<T,L2,opencl::storage> const & b,ublas::matrix<T,L3,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 455–461

```
460 Вызывает element_wise(a, b, result, compute::divides<T>(), queue)
```

<a id="sym-1712334"></a>

## boost::numeric::ublas::opencl::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 464 · function

```
void boost::numeric::ublas::opencl::element_div(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,ublas::matrix<T,L3,A> & result,compute::command_queue & queue)
```

AST · строки 464–470

```
469 Вызывает element_wise(a, b, result, compute::divides<T>(), queue)
```

<a id="sym-1712335"></a>

## boost::numeric::ublas::opencl::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 473 · function

```
ublas::matrix<T,L1,A> boost::numeric::ublas::opencl::element_div(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,compute::command_queue & queue)
```

AST · строки 473–478

```
477 Возвращает element_wise(a, b, compute::divides<T>(), queue)
```

<a id="sym-1712336"></a>

## boost::numeric::ublas::opencl::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 481 · function

```
void boost::numeric::ublas::opencl::element_div(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 481–487

```
486 Вызывает element_wise(a, b, result, compute::divides<T>(), queue)
```

<a id="sym-1712337"></a>

## boost::numeric::ublas::opencl::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 490 · function

```
void boost::numeric::ublas::opencl::element_div(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 490–496

```
495 Вызывает element_wise(a, b, result, compute::divides<T>(), queue)
```

<a id="sym-1712338"></a>

## boost::numeric::ublas::opencl::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/elementwise.hpp, строка 499 · function

```
ublas::vector<T,A> boost::numeric::ublas::opencl::element_div(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 499–504

```
503 Возвращает element_wise(a, b, compute::divides<T>(), queue)
```

<a id="sym-1712339"></a>

## boost::numeric::ublas::opencl::library::library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/library.hpp, строка 22 · function

```
boost::numeric::ublas::opencl::library::library()
```

Передаёт управление clblasSetup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает clblasSetup()
```

<a id="sym-1712340"></a>

## boost::numeric::ublas::opencl::library::~library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/library.hpp, строка 23 · function

```
boost::numeric::ublas::opencl::library::~library()
```

Передаёт управление clblasTeardown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает clblasTeardown()
```

<a id="sym-1712341"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 35 · function

```
boost::numeric::ublas::matrix::matrix()
```

AST · строки 35–38

```
36 Инициализирует — : matrix_container<self_type>(), size1_(0), size2_(0), data_() , device_()
38 Пустое тело функции.
```

<a id="sym-1712342"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 40 · function

```
boost::numeric::ublas::matrix::matrix(size_type size1,size_type size2,compute::context c)
```

AST · строки 40–46

```
41 Инициализирует — : matrix_container<self_type>(), size1_(size1), size2_(size2), device_(c.get_device())
44 Объявляет — compute::buffer_allocator<T> allocator(c);
45 Записывает в data_ значение allocator.allocate(layout_type::storage_size(size1, size2)).get_buffer()
```

<a id="sym-1712343"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 48 · function

```
boost::numeric::ublas::matrix::matrix(size_type size1,size_type size2,T const & value,compute::command_queue & q)
```

AST · строки 48–56

```
49 Инициализирует — : matrix_container<self_type>(), size1_(size1), size2_(size2), device_(q.get_device())
52 Объявляет — compute::buffer_allocator<T> allocator(q.get_context());
53 Записывает в data_ значение allocator.allocate(layout_type::storage_size(size1, size2)).get_buffer()
54 Вызывает compute::fill(this->begin(), this->end(), value, q)
55 Вызывает q.finish()
```

<a id="sym-1712344"></a>

## boost::numeric::ublas::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 59 · function

```
boost::numeric::ublas::matrix::matrix(matrix<T,L,A> const & m,compute::command_queue & queue)
```

AST · строки 59–63

```
60 Инициализирует — : matrix(m.size1(), m.size2(), queue.get_context())
62 Вызывает this->from_host(m, queue)
```

<a id="sym-1712345"></a>

## boost::numeric::ublas::matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 65 · function

```
size_type boost::numeric::ublas::matrix::size1() const
```

AST · строки 65–65

```
65 Возвращает size1_
```

<a id="sym-1712346"></a>

## boost::numeric::ublas::matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 66 · function

```
size_type boost::numeric::ublas::matrix::size2() const
```

AST · строки 66–66

```
66 Возвращает size2_
```

<a id="sym-1712347"></a>

## boost::numeric::ublas::matrix::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 68 · function

```
const compute::buffer_iterator<T> boost::numeric::ublas::matrix::begin() const
```

AST · строки 68–68

```
68 Возвращает compute::make_buffer_iterator<T>(data_)
```

<a id="sym-1712348"></a>

## boost::numeric::ublas::matrix::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 69 · function

```
compute::buffer_iterator<T> boost::numeric::ublas::matrix::begin()
```

AST · строки 69–69

```
69 Возвращает compute::make_buffer_iterator<T>(data_)
```

<a id="sym-1712349"></a>

## boost::numeric::ublas::matrix::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 71 · function

```
compute::buffer_iterator<T> boost::numeric::ublas::matrix::end()
```

AST · строки 71–71

```
71 Возвращает compute::make_buffer_iterator<T>(data_, layout_type::storage_size(size1_, size2_))
```

<a id="sym-1712350"></a>

## boost::numeric::ublas::matrix::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 72 · function

```
const compute::buffer_iterator<T> boost::numeric::ublas::matrix::end() const
```

AST · строки 72–72

```
72 Возвращает compute::make_buffer_iterator<T>(data_, layout_type::storage_size(size1_, size2_))
```

<a id="sym-1712351"></a>

## boost::numeric::ublas::matrix::device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 74 · function

```
const compute::device & boost::numeric::ublas::matrix::device() const
```

Границы Ctags · строки 74–74

```
74 Возвращает device_
```

<a id="sym-1712352"></a>

## boost::numeric::ublas::matrix::device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 75 · function

```
compute::device & boost::numeric::ublas::matrix::device()
```

Границы Ctags · строки 75–75

```
75 Возвращает device_
```

<a id="sym-1712353"></a>

## boost::numeric::ublas::matrix::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 77 · function

```
void boost::numeric::ublas::matrix::fill(T value,compute::command_queue & queue)
```

AST · строки 77–82

```
79 Вызывает assert(device_ == queue.get_device())
80 Вызывает compute::fill(this->begin(), this->end(), value, queue)
81 Вызывает queue.finish()
```

<a id="sym-1712354"></a>

## boost::numeric::ublas::matrix::from_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 89 · function

```
void boost::numeric::ublas::matrix::from_host(ublas::matrix<T,L,A> const & m,compute::command_queue & queue)
```

AST · строки 89–97

```
91 Вызывает assert(device_ == queue.get_device())
92 Вызывает compute::copy(m.data().begin(), m.data().end(), this->begin(), queue)
96 Вызывает queue.finish()
```

<a id="sym-1712355"></a>

## boost::numeric::ublas::matrix::to_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/matrix.hpp, строка 104 · function

```
void boost::numeric::ublas::matrix::to_host(ublas::matrix<T,L,A> & m,compute::command_queue & queue) const
```

AST · строки 104–112

```
106 Вызывает assert(device_ == queue.get_device())
107 Вызывает compute::copy(this->begin(), this->end(), m.data().begin(), queue)
111 Вызывает queue.finish()
```

<a id="sym-1712356"></a>

## boost::numeric::ublas::opencl::a_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/misc.hpp, строка 21 · function

```
std::enable_if<is_numeric<T>::value,T>::type boost::numeric::ublas::opencl::a_sum(ublas::vector<T,opencl::storage> const & v,compute::command_queue & queue)
```

AST · строки 21–80

```
23 Объявляет — compute::vector<T> scratch_buffer(v.size(), queue.get_context());
24 Объявляет — compute::vector<T> result_buffer(1, queue.get_context());
25 Объявляет — cl_event event;
26 Если (std::is_same<T, float>::value)
27   Вызывает clblasSasum(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
39 Иначе
39   Если (std::is_same<T, double>::value)
40     Вызывает clblasDasum(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
52   Иначе
52     Если (std::is_same<T, std::complex<float>>::value)
53       Вызывает clblasScasum(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
65     Иначе
65       Если (std::is_same<T, std::complex<double>>::value)
66         Вызывает clblasDzasum(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
78 Вызывает clWaitForEvents(1, &event)
79 Возвращает result_buffer[0]
```

<a id="sym-1712357"></a>

## boost::numeric::ublas::opencl::a_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/misc.hpp, строка 84 · function

```
std::enable_if<is_numeric<T>::value,T>::type boost::numeric::ublas::opencl::a_sum(ublas::vector<T,A> const & v,compute::command_queue & queue)
```

AST · строки 84–88

```
86 Объявляет — ublas::vector<T, opencl::storage> vdev(v, queue);
87 Возвращает a_sum(vdev, queue)
```

<a id="sym-1712358"></a>

## boost::numeric::ublas::opencl::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/misc.hpp, строка 94 · function

```
std::enable_if<std::is_same<T,float>::value|std::is_same<T,double>::value,T>::type boost::numeric::ublas::opencl::norm_1(ublas::vector<T,opencl::storage> const & v,compute::command_queue & queue)
```

Возвращает результат a_sum с аргументами v, queue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает a_sum(v, queue)
```

<a id="sym-1712359"></a>

## boost::numeric::ublas::opencl::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/misc.hpp, строка 103 · function

```
std::enable_if<std::is_same<T,float>::value|std::is_same<T,double>::value,T>::type boost::numeric::ublas::opencl::norm_1(ublas::vector<T,A> const & v,compute::command_queue & queue)
```

AST · строки 103–107

```
105 Объявляет — ublas::vector<T, opencl::storage> vdev(v, queue);
106 Возвращает norm_1(vdev, queue)
```

<a id="sym-1712360"></a>

## boost::numeric::ublas::opencl::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/misc.hpp, строка 111 · function

```
std::enable_if<is_numeric<T>::value,T>::type boost::numeric::ublas::opencl::norm_2(ublas::vector<T,opencl::storage> const & v,compute::command_queue & queue)
```

AST · строки 111–170

```
113 Объявляет — compute::vector<T> scratch_buffer(2*v.size(), queue.get_context());
114 Объявляет — compute::vector<T> result_buffer(1, queue.get_context());
115 Объявляет — cl_event event;
116 Если (std::is_same<T, float>::value)
117   Вызывает clblasSnrm2(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
129 Иначе
129   Если (std::is_same<T, double>::value)
130     Вызывает clblasDnrm2(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
142   Иначе
142     Если (std::is_same<T, std::complex<float>>::value)
143       Вызывает clblasScnrm2(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
155     Иначе
155       Если (std::is_same<T, std::complex<double>>::value)
156         Вызывает clblasDznrm2(v.size(), result_buffer.begin().get_buffer().get(), //result buffer 0, //offset in result buffer v.begin().get_buffer().get(), //input buffer 0, //offset in input buffer 1, //increment in input buffer scratch_buffer.begin().get_buffer().get(), 1, //number of command queues &(queue.get()), //queue 0, // number of events waiting list NULL, //event waiting list &event)
168 Вызывает clWaitForEvents(1, &event)
169 Возвращает result_buffer[0]
```

<a id="sym-1712361"></a>

## boost::numeric::ublas::opencl::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/misc.hpp, строка 174 · function

```
std::enable_if<is_numeric<T>::value,T>::type boost::numeric::ublas::opencl::norm_2(ublas::vector<T,A> const & v,compute::command_queue & queue)
```

AST · строки 174–178

```
176 Объявляет — ublas::vector<T, opencl::storage> vdev(v, queue);
177 Возвращает norm_2(vdev, queue)
```

<a id="sym-1712362"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 26 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::prod(ublas::matrix<T,L1,opencl::storage> const & a,ublas::matrix<T,L2,opencl::storage> const & b,ublas::matrix<T,L1,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 26–88

```
31 Вызывает assert(a.device() == b.device() && a.device() == result.device() && a.device() == queue.get_device())
34 Вызывает assert(a.size2() == b.size1())
36 Вызывает result.fill(0, queue)
39 Объявляет — std::unique_ptr<ublas::matrix<T, L1, opencl::storage>> bl1;
41 Объявляет — cl_event event = NULL;
43 Объявляет — cl_mem buffer_a = a.begin().get_buffer().get();
44 Объявляет — cl_mem buffer_b = b.begin().get_buffer().get();
45 Объявляет — cl_mem buffer_result = result.begin().get_buffer().get();
47 Если (!(std::is_same<L1, L2>::value))
49   Вызывает bl1.reset(new ublas::matrix<T, L1, opencl::storage>(b.size1(), b.size2(), queue.get_context()))
50   Вызывает change_layout(b, *bl1, queue)
51   Записывает в buffer_b значение bl1->begin().get_buffer().get()
54 Объявляет — clblasOrder Order = std::is_same<L1, ublas::basic_row_major<> >::value ? clblasRowMajor : clblasColumnMajor;
55 Объявляет — size_t lda = Order == clblasRowMajor ? a.size2() : a.size1();
56 Объявляет — size_t ldb = Order == clblasRowMajor ? b.size2() : a.size2();
57 Объявляет — size_t ldc = Order == clblasRowMajor ? b.size2() : a.size1();
59 Если (std::is_same<T, float>::value)
60   Вызывает clblasSgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), b.size2(), a.size2(), 1, buffer_a, 0, lda, buffer_b, 0, ldb, 1, buffer_result, 0, ldc, 1, &(queue.get()), 0, NULL, &event)
66 Иначе
66   Если (std::is_same<T, double>::value)
67     Вызывает clblasDgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), b.size2(), a.size2(), 1, buffer_a, 0, lda, buffer_b, 0, ldb, 1, buffer_result, 0, ldc, 1, &(queue.get()), 0, NULL, &event)
73   Иначе
73     Если (std::is_same<T, std::complex<float>>::value)
74       Вызывает clblasCgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), b.size2(), a.size2(), ONE_FLOAT_COMPLEX, buffer_a, 0, lda, buffer_b, 0, ldb, ONE_FLOAT_COMPLEX, buffer_result, 0, ldc, 1, &(queue.get()), 0, NULL, &event)
80     Иначе
80       Если (std::is_same<T, std::complex<double>>::value)
81         Вызывает clblasZgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), b.size2(), a.size2(), ONE_DOUBLE_COMPLEX, buffer_a, 0, lda, buffer_b, 0, ldb, ONE_DOUBLE_COMPLEX, buffer_result, 0, ldc, 1, &(queue.get()), 0, NULL, &event)
87 Вызывает clWaitForEvents(1, &event)
```

<a id="sym-1712363"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 92 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::prod(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,ublas::matrix<T,L1,A> & result,compute::command_queue & queue)
```

AST · строки 92–102

```
97 Объявляет — ublas::matrix<T, L1, opencl::storage> adev(a, queue);
98 Объявляет — ublas::matrix<T, L2, opencl::storage> bdev(b, queue);
99 Объявляет — ublas::matrix<T, L1, opencl::storage> rdev(a.size1(), b.size2(), queue.get_context());
100 Вызывает prod(adev, bdev, rdev, queue)
101 Вызывает rdev.to_host(result,queue)
```

<a id="sym-1712364"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 106 · function

```
std::enable_if<is_numeric<T>::value,ublas::matrix<T,L1,A>>::type boost::numeric::ublas::opencl::prod(ublas::matrix<T,L1,A> const & a,ublas::matrix<T,L2,A> const & b,compute::command_queue & queue)
```

AST · строки 106–113

```
110 Объявляет — ublas::matrix<T, L1, A> result(a.size1(), b.size2());
111 Вызывает prod(a, b, result, queue)
112 Возвращает result
```

<a id="sym-1712365"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 117 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::prod(ublas::matrix<T,L,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 117–163

```
122 Вызывает assert(a.device() == b.device() && a.device() == result.device() && a.device() == queue.get_device())
125 Вызывает assert(a.size2() == b.size())
126 Вызывает result.fill(0, queue)
128 Объявляет — cl_event event = NULL;
129 Объявляет — clblasOrder Order = std::is_same<L, ublas::basic_row_major<> >::value ? clblasRowMajor : clblasColumnMajor;
130 Объявляет — int lda = Order == clblasRowMajor ? a.size2() : a.size1();
131 Объявляет — int ldb = Order == clblasRowMajor ? 1 : a.size2();
132 Объявляет — int ldc = Order == clblasRowMajor ? 1 : a.size1();
134 Если (std::is_same<T, float>::value)
135   Вызывает clblasSgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), 1, a.size2(), 1, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, 1, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
141 Иначе
141   Если (std::is_same<T, double>::value)
142     Вызывает clblasDgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), 1, a.size2(), 1, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, 1, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
148   Иначе
148     Если (std::is_same<T, std::complex<float>>::value)
149       Вызывает clblasCgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), 1, a.size2(), ONE_FLOAT_COMPLEX, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, ONE_FLOAT_COMPLEX, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
155     Иначе
155       Если (std::is_same<T, std::complex<double>>::value)
156         Вызывает clblasZgemm(Order, clblasNoTrans, clblasNoTrans, a.size1(), 1, a.size2(), ONE_DOUBLE_COMPLEX, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, ONE_DOUBLE_COMPLEX, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
162 Вызывает clWaitForEvents(1, &event)
```

<a id="sym-1712366"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 167 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::prod(ublas::matrix<T,L,A> const & a,ublas::vector<T,A> const & b,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 167–177

```
172 Объявляет — ublas::matrix<T, L, opencl::storage> adev(a, queue);
173 Объявляет — ublas::vector<T, opencl::storage> bdev(b, queue);
174 Объявляет — ublas::vector<T, opencl::storage> rdev(a.size1(), queue.get_context());
175 Вызывает prod(adev, bdev, rdev, queue)
176 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712367"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 181 · function

```
std::enable_if<is_numeric<T>::value,ublas::vector<T,A>>::type boost::numeric::ublas::opencl::prod(ublas::matrix<T,L,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 181–188

```
185 Объявляет — ublas::vector<T, A> result(a.size1());
186 Вызывает prod(a, b, result, queue)
187 Возвращает result
```

<a id="sym-1712368"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 192 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::prod(ublas::vector<T,opencl::storage> const & a,ublas::matrix<T,L,opencl::storage> const & b,ublas::vector<T,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 192–237

```
197 Вызывает assert(a.device() == b.device() && a.device() == result.device() && a.device() == queue.get_device())
200 Вызывает assert(a.size() == b.size1())
201 Вызывает result.fill(0, queue)
202 Объявляет — cl_event event = NULL;
203 Объявляет — clblasOrder Order = std::is_same<L, ublas::basic_row_major<> >::value ? clblasRowMajor : clblasColumnMajor;
204 Объявляет — size_t lda = Order == clblasRowMajor ? a.size() : 1;
205 Объявляет — size_t ldb = Order == clblasRowMajor ? b.size2() : a.size();
206 Объявляет — size_t ldc = Order == clblasRowMajor ? b.size2() : 1;
208 Если (std::is_same<T, float>::value)
209   Вызывает clblasSgemm(Order, clblasNoTrans, clblasNoTrans, 1, b.size2(), a.size(), 1, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, 1, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
215 Иначе
215   Если (std::is_same<T, double>::value)
216     Вызывает clblasDgemm(Order, clblasNoTrans, clblasNoTrans, 1, b.size2(), a.size(), 1, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, 1, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
222   Иначе
222     Если (std::is_same<T, std::complex<float>>::value)
223       Вызывает clblasCgemm(Order, clblasNoTrans, clblasNoTrans, 1, b.size2(), a.size(), ONE_FLOAT_COMPLEX, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, ONE_FLOAT_COMPLEX, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
229     Иначе
229       Если (std::is_same<T, std::complex<double>>::value)
230         Вызывает clblasZgemm(Order, clblasNoTrans, clblasNoTrans, 1, b.size2(), a.size(), ONE_DOUBLE_COMPLEX, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, ONE_DOUBLE_COMPLEX, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
236 Вызывает clWaitForEvents(1, &event)
```

<a id="sym-1712369"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 241 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::prod(ublas::vector<T,A> const & a,ublas::matrix<T,L,A> const & b,ublas::vector<T,A> & result,compute::command_queue & queue)
```

AST · строки 241–251

```
246 Объявляет — ublas::vector<T, opencl::storage> adev(a, queue);
247 Объявляет — ublas::matrix<T, L, opencl::storage> bdev(b, queue);
248 Объявляет — ublas::vector<T, opencl::storage> rdev(b.size2(), queue.get_context());
249 Вызывает prod(adev, bdev, rdev, queue)
250 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712370"></a>

## boost::numeric::ublas::opencl::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 255 · function

```
std::enable_if<is_numeric<T>::value,ublas::vector<T,A>>::type boost::numeric::ublas::opencl::prod(ublas::vector<T,A> const & a,ublas::matrix<T,L,A> const & b,compute::command_queue & queue)
```

AST · строки 255–262

```
259 Объявляет — ublas::vector<T, A> result(b.size2());
260 Вызывает prod(a, b, result, queue)
261 Возвращает result
```

<a id="sym-1712371"></a>

## boost::numeric::ublas::opencl::inner_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 266 · function

```
std::enable_if<std::is_fundamental<T>::value,T>::type boost::numeric::ublas::opencl::inner_prod(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,compute::command_queue & queue)
```

AST · строки 266–273

```
270 Вызывает assert(a.device() == b.device() && a.device() == queue.get_device())
271 Вызывает assert(a.size() == b.size())
272 Возвращает compute::inner_product(a.begin(), a.end(), b.begin(), T(0), queue)
```

<a id="sym-1712372"></a>

## boost::numeric::ublas::opencl::inner_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 277 · function

```
std::enable_if<std::is_fundamental<T>::value,T>::type boost::numeric::ublas::opencl::inner_prod(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 277–284

```
281 Объявляет — ublas::vector<T, opencl::storage> adev(a, queue);
282 Объявляет — ublas::vector<T, opencl::storage> bdev(b, queue);
283 Возвращает inner_prod(adev, bdev, queue)
```

<a id="sym-1712373"></a>

## boost::numeric::ublas::opencl::outer_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 288 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::outer_prod(ublas::vector<T,opencl::storage> const & a,ublas::vector<T,opencl::storage> const & b,ublas::matrix<T,L,opencl::storage> & result,compute::command_queue & queue)
```

AST · строки 288–332

```
293 Вызывает assert(a.device() == b.device() && a.device() == result.device() && a.device() == queue.get_device())
296 Вызывает result.fill(0, queue)
297 Объявляет — cl_event event = NULL;
298 Объявляет — clblasOrder Order = std::is_same<L, ublas::basic_row_major<> >::value ? clblasRowMajor : clblasColumnMajor;
299 Объявляет — size_t lda = Order == clblasRowMajor ? 1 : a.size();
300 Объявляет — size_t ldb = Order == clblasRowMajor ? b.size() : 1;
301 Объявляет — size_t ldc = Order == clblasRowMajor ? b.size() : a.size();
303 Если (std::is_same<T, float>::value)
304   Вызывает clblasSgemm(Order, clblasNoTrans, clblasNoTrans, a.size(), b.size(), 1, 1, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, 1, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
310 Иначе
310   Если (std::is_same<T, double>::value)
311     Вызывает clblasDgemm(Order, clblasNoTrans, clblasNoTrans, a.size(), b.size(), 1, 1, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, 1, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
317   Иначе
317     Если (std::is_same<T, std::complex<float>>::value)
318       Вызывает clblasCgemm(Order, clblasNoTrans, clblasNoTrans, a.size(), b.size(), 1, ONE_FLOAT_COMPLEX, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, ONE_FLOAT_COMPLEX, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
324     Иначе
324       Если (std::is_same<T, std::complex<double>>::value)
325         Вызывает clblasZgemm(Order, clblasNoTrans, clblasNoTrans, a.size(), b.size(), 1, ONE_DOUBLE_COMPLEX, a.begin().get_buffer().get(), 0, lda, b.begin().get_buffer().get(), 0, ldb, ONE_DOUBLE_COMPLEX, result.begin().get_buffer().get(), 0, ldc, 1, &(queue.get()), 0, NULL, &event)
331 Вызывает clWaitForEvents(1, &event)
```

<a id="sym-1712374"></a>

## boost::numeric::ublas::opencl::outer_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 336 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::outer_prod(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,ublas::matrix<T,L,A> & result,compute::command_queue & queue)
```

AST · строки 336–346

```
341 Объявляет — ublas::vector<T, opencl::storage> adev(a, queue);
342 Объявляет — ublas::vector<T, opencl::storage> bdev(b, queue);
343 Объявляет — ublas::matrix<T, L, opencl::storage> rdev(a.size(), b.size(), queue.get_context());
344 Вызывает outer_prod(adev, bdev, rdev, queue)
345 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712375"></a>

## boost::numeric::ublas::opencl::outer_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/prod.hpp, строка 350 · function

```
std::enable_if<is_numeric<T>::value,ublas::matrix<T,L,A>>::type boost::numeric::ublas::opencl::outer_prod(ublas::vector<T,A> const & a,ublas::vector<T,A> const & b,compute::command_queue & queue)
```

AST · строки 350–357

```
354 Объявляет — ublas::matrix<T, L, A> result(a.size(), b.size());
355 Вызывает outer_prod(a, b, result, queue)
356 Возвращает result
```

<a id="sym-1712376"></a>

## boost::numeric::ublas::opencl::change_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/transpose.hpp, строка 36 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::change_layout(ublas::matrix<T,L1,opencl::storage> const & m,ublas::matrix<T,L2,opencl::storage> & result,compute::command_queue & queue)
```

AST с фрагментами · строки 36–69

```
40 Вызывает assert(m.size1() == result.size1() && m.size2() == result.size2())
41 Вызывает assert(m.device() == result.device() && m.device() == queue.get_device())
42 Вызывает assert(!(std::is_same<L1, L2>::value))
43 Объявляет — char const *kernel;
44 Если (std::is_same<T, float>::value)
45   Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(float)
46 Иначе
46   Если (std::is_same<T, double>::value)
47     Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(double)
48   Иначе
48     Если (std::is_same<T, std::complex<float>>::value)
49       Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(float2)
50     Иначе
50       Если (std::is_same<T, std::complex<double>>::value)
51         Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(double2)
52 Объявляет — size_t len = strlen(kernel);
53 Объявляет — cl_int err;
54 Объявляет — cl_context c_context = queue.get_context().get();
55 Объявляет — cl_program program = clCreateProgramWithSource(c_context, 1, &kernel, &len, &err);
56 Вызывает clBuildProgram(program, 1, &queue.get_device().get(), NULL, NULL, NULL)
57 Объявляет — cl_kernel c_kernel = clCreateKernel(program, "transpose", &err);
58 Объявляет — size_t width = std::is_same < L1, ublas::basic_row_major<>>::value ? m.size2() : m.size1();
59 Объявляет — size_t height = std::is_same < L1, ublas::basic_row_major<>>::value ? m.size1() : m.size2();
60 Объявляет — size_t global_size[2] = { width , height };
61 Вызывает clSetKernelArg(c_kernel, 0, sizeof(T*), &m.begin().get_buffer().get())
62 Вызывает clSetKernelArg(c_kernel, 1, sizeof(T*), &result.begin().get_buffer().get())
63 Вызывает clSetKernelArg(c_kernel, 2, sizeof(unsigned int), &width)
64 Вызывает clSetKernelArg(c_kernel, 3, sizeof(unsigned int), &height)
65 Объявляет — cl_command_queue c_queue = queue.get();
66 Объявляет — cl_event event = NULL;
67 Вызывает clEnqueueNDRangeKernel(c_queue, c_kernel, 2, NULL, global_size, NULL, 0, NULL, &event)
68 Вызывает clWaitForEvents(1, &event)
```

<a id="sym-1712377"></a>

## boost::numeric::ublas::opencl::change_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/transpose.hpp, строка 73 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::change_layout(ublas::matrix<T,L1,A> const & m,ublas::matrix<T,L2,A> & result,compute::command_queue & queue)
```

AST · строки 73–81

```
77 Объявляет — ublas::matrix<T, L1, opencl::storage> mdev(m, queue);
78 Объявляет — ublas::matrix<T, L2, opencl::storage> rdev(result.size1(), result.size2(), queue.get_context());
79 Вызывает change_layout(mdev, rdev, queue)
80 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712378"></a>

## boost::numeric::ublas::opencl::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/transpose.hpp, строка 85 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::trans(ublas::matrix<T,L,opencl::storage> const & m,ublas::matrix<T,L,opencl::storage> & result,compute::command_queue & queue)
```

AST с фрагментами · строки 85–117

```
89 Вызывает assert(m.size1() == result.size2() && m.size2() == result.size1())
90 Вызывает assert(m.device() == result.device() && m.device() == queue.get_device())
91 Объявляет — char const *kernel;
92 Если (std::is_same<T, float>::value)
93   Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(float)
94 Иначе
94   Если (std::is_same<T, double>::value)
95     Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(double)
96   Иначе
96     Если (std::is_same<T, std::complex<float>>::value)
97       Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(float2)
98     Иначе
98       Если (std::is_same<T, std::complex<double>>::value)
99         Записывает в kernel значение OPENCL_TRANSPOSITION_KERNEL(double2)
100 Объявляет — size_t len = strlen(kernel);
101 Объявляет — cl_int err;
102 Объявляет — cl_context c_context = queue.get_context().get();
103 Объявляет — cl_program program = clCreateProgramWithSource(c_context, 1, &kernel, &len, &err);
104 Вызывает clBuildProgram(program, 1, &queue.get_device().get(), NULL, NULL, NULL)
105 Объявляет — cl_kernel c_kernel = clCreateKernel(program, "transpose", &err);
106 Объявляет — size_t width = std::is_same <L, ublas::basic_row_major<>>::value ? m.size2() : m.size1();
107 Объявляет — size_t height = std::is_same <L, ublas::basic_row_major<>>::value ? m.size1() : m.size2();
108 Объявляет — size_t global_size[2] = { width , height };
109 Вызывает clSetKernelArg(c_kernel, 0, sizeof(T*), &m.begin().get_buffer().get())
110 Вызывает clSetKernelArg(c_kernel, 1, sizeof(T*), &result.begin().get_buffer().get())
111 Вызывает clSetKernelArg(c_kernel, 2, sizeof(unsigned int), &width)
112 Вызывает clSetKernelArg(c_kernel, 3, sizeof(unsigned int), &height)
113 Объявляет — cl_command_queue c_queue = queue.get();
114 Объявляет — cl_event event = NULL;
115 Вызывает clEnqueueNDRangeKernel(c_queue, c_kernel, 2, NULL, global_size, NULL, 0, NULL, &event)
116 Вызывает clWaitForEvents(1, &event)
```

<a id="sym-1712379"></a>

## boost::numeric::ublas::opencl::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/transpose.hpp, строка 121 · function

```
std::enable_if<is_numeric<T>::value>::type boost::numeric::ublas::opencl::trans(ublas::matrix<T,L,A> const & m,ublas::matrix<T,L,A> & result,compute::command_queue & queue)
```

AST · строки 121–129

```
125 Объявляет — ublas::matrix<T, L, opencl::storage> mdev(m, queue);
126 Объявляет — ublas::matrix<T, L, opencl::storage> rdev(result.size1(), result.size2(), queue.get_context());
127 Вызывает trans(mdev, rdev, queue)
128 Вызывает rdev.to_host(result, queue)
```

<a id="sym-1712380"></a>

## boost::numeric::ublas::opencl::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/transpose.hpp, строка 133 · function

```
std::enable_if<is_numeric<T>::value,ublas::matrix<T,L,A>>::type boost::numeric::ublas::opencl::trans(ublas::matrix<T,L,A> & m,compute::command_queue & queue)
```

AST · строки 133–138

```
135 Объявляет — ublas::matrix<T, L, A> result(m.size2(), m.size1());
136 Вызывает trans(m, result, queue)
137 Возвращает result
```

<a id="sym-1712381"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 33 · function

```
boost::numeric::ublas::vector::vector()
```

AST · строки 33–33

```
33 Инициализирует — : compute::vector<T>()
33 Пустое тело функции.
```

<a id="sym-1712382"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 34 · function

```
boost::numeric::ublas::vector::vector(size_type size,compute::context context)
```

AST · строки 34–36

```
35 Инициализирует — : compute::vector<T>(size, context)
36 Записывает в device_ значение context.get_device()
```

<a id="sym-1712383"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 37 · function

```
boost::numeric::ublas::vector::vector(size_type size,T value,compute::command_queue queue)
```

AST · строки 37–42

```
38 Инициализирует — : compute::vector<T>(size, value, queue.get_context())
40 Вызывает queue.finish()
41 Записывает в device_ значение queue.get_device()
```

<a id="sym-1712384"></a>

## boost::numeric::ublas::vector::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 45 · function

```
boost::numeric::ublas::vector::vector(vector<T,A> const & v,compute::command_queue & queue)
```

AST · строки 45–49

```
46 Инициализирует — : vector(v.size(), queue.get_context())
48 Вызывает this->from_host(v, queue)
```

<a id="sym-1712385"></a>

## boost::numeric::ublas::vector::device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 52 · function

```
const compute::device boost::numeric::ublas::vector::device() const
```

AST · строки 52–52

```
52 Возвращает device_
```

<a id="sym-1712386"></a>

## boost::numeric::ublas::vector::device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 53 · function

```
compute::device boost::numeric::ublas::vector::device()
```

AST · строки 53–53

```
53 Возвращает device_
```

<a id="sym-1712387"></a>

## boost::numeric::ublas::vector::from_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 56 · function

```
void boost::numeric::ublas::vector::from_host(ublas::vector<T,A> const & v,compute::command_queue & queue)
```

AST · строки 56–64

```
58 Вызывает assert(this->device() == queue.get_device())
59 Вызывает compute::copy(v.begin(), v.end(), this->begin(), queue)
63 Вызывает queue.finish()
```

<a id="sym-1712388"></a>

## boost::numeric::ublas::vector::to_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 67 · function

```
void boost::numeric::ublas::vector::to_host(ublas::vector<T,A> & v,compute::command_queue & queue) const
```

AST · строки 67–75

```
69 Вызывает assert(this->device() == queue.get_device())
70 Вызывает compute::copy(this->begin(), this->end(), v.begin(), queue)
74 Вызывает queue.finish()
```

<a id="sym-1712389"></a>

## boost::numeric::ublas::vector::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/opencl/vector.hpp, строка 77 · function

```
void boost::numeric::ublas::vector::fill(T value,compute::command_queue & queue)
```

AST · строки 77–82

```
79 Вызывает assert(this->device() == queue.get_device())
80 Вызывает compute::fill(this->begin(), this->end(), value, queue)
81 Вызывает queue.finish()
```

<a id="sym-1712390"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 31 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const compressed_matrix<T1,L1,0,IA1,TA1> & e1,const vector_expression<E2> & e2,V & v,row_major_tag)
```

AST · строки 31–46

```
34 Операция — typedef typename V::size_type size_type;
35 Операция — typedef typename V::value_type value_type;
37 Цикл — for (size_type i = 0; i < e1.filled1 () -1; ++ i)
38   Объявляет — size_type begin = e1.index1_data () [i];
39   Объявляет — size_type end = e1.index1_data () [i + 1];
40   Объявляет — value_type t (v (i));
41   Цикл — for (size_type j = begin; j < end; ++ j)
42     Обновляет t операцией += с e1.value_data () [j] * e2 () (e1.index2_data () [j])
43   Записывает в v (i) значение t
45 Возвращает v
```

<a id="sym-1712391"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 51 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const compressed_matrix<T1,L1,0,IA1,TA1> & e1,const vector_expression<E2> & e2,V & v,column_major_tag)
```

AST · строки 51–63

```
54 Операция — typedef typename V::size_type size_type;
56 Цикл — for (size_type j = 0; j < e1.filled1 () -1; ++ j)
57   Объявляет — size_type begin = e1.index1_data () [j];
58   Объявляет — size_type end = e1.index1_data () [j + 1];
59   Цикл — for (size_type i = begin; i < end; ++ i)
60     Обновляет v (e1.index2_data () [i]) операцией += с e1.value_data () [i] * e2 () (j)
62 Возвращает v
```

<a id="sym-1712392"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 69 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const compressed_matrix<T1,L1,0,IA1,TA1> & e1,const vector_expression<E2> & e2,V & v,bool init=true)
```

AST · строки 69–88

```
72 Операция — typedef typename V::value_type value_type;
73 Операция — typedef typename L1::orientation_category orientation_category;
75 Если (init)
76   Вызывает v.assign (zero_vector<value_type> (e1.size1 ()))
77 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
78   Объявляет — vector<value_type> cv (v);
79   Операция — typedef typename type_traits<value_type>::real_type real_type;
80   Объявляет — real_type verrorbound (norm_1 (v) + norm_1 (e1) * norm_1 (e2));
81   Вызывает indexing_vector_assign<scalar_plus_assign> (cv, prod (e1, e2))
83 Вызывает axpy_prod (e1, e2, v, orientation_category ())
84 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
85   Вызывает BOOST_UBLAS_CHECK (norm_1 (v - cv) <= 2 * std::numeric_limits<real_type>::epsilon () * verrorbound, internal_logic ())
87 Возвращает v
```

<a id="sym-1712393"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::axpy_prod(const compressed_matrix<T1,L1,0,IA1,TA1> & e1,const vector_expression<E2> & e2)
```

AST · строки 92–98

```
94 Операция — typedef V vector_type;
96 Объявляет — vector_type v (e1.size1 ());
97 Возвращает axpy_prod (e1, e2, v, true)
```

<a id="sym-1712394"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 103 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const coordinate_matrix<T1,L1,0,IA1,TA1> & e1,const vector_expression<E2> & e2,V & v,bool init=true)
```

AST · строки 103–123

```
106 Операция — typedef typename V::size_type size_type;
107 Операция — typedef typename V::value_type value_type;
108 Операция — typedef L1 layout_type;
110 Объявляет — size_type size1 = e1.size1();
111 Объявляет — size_type size2 = e1.size2();
113 Если (init)
114   Записывает в noalias(v) значение zero_vector<value_type>(size1)
117 Цикл — for (size_type i = 0; i < e1.nnz(); ++i)
118   Объявляет — size_type row_index = layout_type::index_M( e1.index1_data () [i], e1.index2_data () [i] );
119   Объявляет — size_type col_index = layout_type::index_m( e1.index1_data () [i], e1.index2_data () [i] );
120   Обновляет v( row_index ) операцией += с e1.value_data () [i] * e2 () (col_index)
122 Возвращает v
```

<a id="sym-1712395"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v,packed_random_access_iterator_tag,row_major_tag)
```

AST · строки 128–152

```
131 Операция — typedef const E1 expression1_type;
132 Операция — typedef typename V::size_type size_type;
134 Объявляет — typename expression1_type::const_iterator1 it1 (e1 ().begin1 ());
135 Объявляет — typename expression1_type::const_iterator1 it1_end (e1 ().end1 ());
136 Цикл с условием — while (it1 != it1_end)
137   Объявляет — size_type index1 (it1.index1 ());
138   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
139     Объявляет — typename expression1_type::const_iterator2 it2 (it1.begin ());
140     Объявляет — typename expression1_type::const_iterator2 it2_end (it1.end ());
141     Ветка препроцессора — #else
142       Объявляет — typename expression1_type::const_iterator2 it2 (boost::numeric::ublas::begin (it1, iterator1_tag ()));
143       Объявляет — typename expression1_type::const_iterator2 it2_end (boost::numeric::ublas::end (it1, iterator1_tag ()));
145   Цикл с условием — while (it2 != it2_end)
146     Обновляет v (index1) операцией += с *it2 * e2 () (it2.index2 ())
147     Операция — ++ it2
149   Операция — ++ it1
151 Возвращает v
```

<a id="sym-1712396"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 157 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v,packed_random_access_iterator_tag,column_major_tag)
```

AST · строки 157–181

```
160 Операция — typedef const E1 expression1_type;
161 Операция — typedef typename V::size_type size_type;
163 Объявляет — typename expression1_type::const_iterator2 it2 (e1 ().begin2 ());
164 Объявляет — typename expression1_type::const_iterator2 it2_end (e1 ().end2 ());
165 Цикл с условием — while (it2 != it2_end)
166   Объявляет — size_type index2 (it2.index2 ());
167   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
168     Объявляет — typename expression1_type::const_iterator1 it1 (it2.begin ());
169     Объявляет — typename expression1_type::const_iterator1 it1_end (it2.end ());
170     Ветка препроцессора — #else
171       Объявляет — typename expression1_type::const_iterator1 it1 (boost::numeric::ublas::begin (it2, iterator2_tag ()));
172       Объявляет — typename expression1_type::const_iterator1 it1_end (boost::numeric::ublas::end (it2, iterator2_tag ()));
174   Цикл с условием — while (it1 != it1_end)
175     Обновляет v (it1.index1 ()) операцией += с *it1 * e2 () (index2)
176     Операция — ++ it1
178   Операция — ++ it2
180 Возвращает v
```

<a id="sym-1712397"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 186 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v,sparse_bidirectional_iterator_tag)
```

AST · строки 186–198

```
189 Операция — typedef const E2 expression2_type;
191 Объявляет — typename expression2_type::const_iterator it (e2 ().begin ());
192 Объявляет — typename expression2_type::const_iterator it_end (e2 ().end ());
193 Цикл с условием — while (it != it_end)
194   Вызывает v.plus_assign (column (e1 (), it.index ()) * *it)
195   Операция — ++ it
197 Возвращает v
```

<a id="sym-1712398"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 204 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v,packed_random_access_iterator_tag)
```

AST · строки 204–209

```
207 Операция — typedef typename E1::orientation_category orientation_category;
208 Возвращает axpy_prod (e1, e2, v, packed_random_access_iterator_tag (), orientation_category ())
```

<a id="sym-1712399"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 240 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v,bool init=true)
```

AST · строки 240–259

```
243 Операция — typedef typename V::value_type value_type;
244 Операция — typedef typename E2::const_iterator::iterator_category iterator_category;
246 Если (init)
247   Вызывает v.assign (zero_vector<value_type> (e1 ().size1 ()))
248 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
249   Объявляет — vector<value_type> cv (v);
250   Операция — typedef typename type_traits<value_type>::real_type real_type;
251   Объявляет — real_type verrorbound (norm_1 (v) + norm_1 (e1) * norm_1 (e2));
252   Вызывает indexing_vector_assign<scalar_plus_assign> (cv, prod (e1, e2))
254 Вызывает axpy_prod (e1, e2, v, iterator_category ())
255 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
256   Вызывает BOOST_UBLAS_CHECK (norm_1 (v - cv) <= 2 * std::numeric_limits<real_type>::epsilon () * verrorbound, internal_logic ())
258 Возвращает v
```

<a id="sym-1712400"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 263 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 263–269

```
265 Операция — typedef V vector_type;
267 Объявляет — vector_type v (e1 ().size1 ());
268 Возвращает axpy_prod (e1, e2, v, true)
```

<a id="sym-1712401"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 274 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const compressed_matrix<T2,column_major,0,IA2,TA2> & e2,V & v,column_major_tag)
```

AST · строки 274–289

```
277 Операция — typedef typename V::size_type size_type;
278 Операция — typedef typename V::value_type value_type;
280 Цикл — for (size_type j = 0; j < e2.filled1 () -1; ++ j)
281   Объявляет — size_type begin = e2.index1_data () [j];
282   Объявляет — size_type end = e2.index1_data () [j + 1];
283   Объявляет — value_type t (v (j));
284   Цикл — for (size_type i = begin; i < end; ++ i)
285     Обновляет t операцией += с e2.value_data () [i] * e1 () (e2.index2_data () [i])
286   Записывает в v (j) значение t
288 Возвращает v
```

<a id="sym-1712402"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const compressed_matrix<T2,row_major,0,IA2,TA2> & e2,V & v,row_major_tag)
```

AST · строки 294–306

```
297 Операция — typedef typename V::size_type size_type;
299 Цикл — for (size_type i = 0; i < e2.filled1 () -1; ++ i)
300   Объявляет — size_type begin = e2.index1_data () [i];
301   Объявляет — size_type end = e2.index1_data () [i + 1];
302   Цикл — for (size_type j = begin; j < end; ++ j)
303     Обновляет v (e2.index2_data () [j]) операцией += с e2.value_data () [j] * e1 () (i)
305 Возвращает v
```

<a id="sym-1712403"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 312 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const compressed_matrix<T2,L2,0,IA2,TA2> & e2,V & v,bool init=true)
```

AST · строки 312–331

```
315 Операция — typedef typename V::value_type value_type;
316 Операция — typedef typename L2::orientation_category orientation_category;
318 Если (init)
319   Вызывает v.assign (zero_vector<value_type> (e2.size2 ()))
320 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
321   Объявляет — vector<value_type> cv (v);
322   Операция — typedef typename type_traits<value_type>::real_type real_type;
323   Объявляет — real_type verrorbound (norm_1 (v) + norm_1 (e1) * norm_1 (e2));
324   Вызывает indexing_vector_assign<scalar_plus_assign> (cv, prod (e1, e2))
326 Вызывает axpy_prod (e1, e2, v, orientation_category ())
327 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
328   Вызывает BOOST_UBLAS_CHECK (norm_1 (v - cv) <= 2 * std::numeric_limits<real_type>::epsilon () * verrorbound, internal_logic ())
330 Возвращает v
```

<a id="sym-1712404"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 335 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const compressed_matrix<T2,L2,0,IA2,TA2> & e2)
```

AST · строки 335–341

```
337 Операция — typedef V vector_type;
339 Объявляет — vector_type v (e2.size2 ());
340 Возвращает axpy_prod (e1, e2, v, true)
```

<a id="sym-1712405"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 346 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v,packed_random_access_iterator_tag,column_major_tag)
```

AST · строки 346–370

```
349 Операция — typedef const E2 expression2_type;
350 Операция — typedef typename V::size_type size_type;
352 Объявляет — typename expression2_type::const_iterator2 it2 (e2 ().begin2 ());
353 Объявляет — typename expression2_type::const_iterator2 it2_end (e2 ().end2 ());
354 Цикл с условием — while (it2 != it2_end)
355   Объявляет — size_type index2 (it2.index2 ());
356   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
357     Объявляет — typename expression2_type::const_iterator1 it1 (it2.begin ());
358     Объявляет — typename expression2_type::const_iterator1 it1_end (it2.end ());
359     Ветка препроцессора — #else
360       Объявляет — typename expression2_type::const_iterator1 it1 (boost::numeric::ublas::begin (it2, iterator2_tag ()));
361       Объявляет — typename expression2_type::const_iterator1 it1_end (boost::numeric::ublas::end (it2, iterator2_tag ()));
363   Цикл с условием — while (it1 != it1_end)
364     Обновляет v (index2) операцией += с *it1 * e1 () (it1.index1 ())
365     Операция — ++ it1
367   Операция — ++ it2
369 Возвращает v
```

<a id="sym-1712406"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 375 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v,packed_random_access_iterator_tag,row_major_tag)
```

AST · строки 375–399

```
378 Операция — typedef const E2 expression2_type;
379 Операция — typedef typename V::size_type size_type;
381 Объявляет — typename expression2_type::const_iterator1 it1 (e2 ().begin1 ());
382 Объявляет — typename expression2_type::const_iterator1 it1_end (e2 ().end1 ());
383 Цикл с условием — while (it1 != it1_end)
384   Объявляет — size_type index1 (it1.index1 ());
385   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
386     Объявляет — typename expression2_type::const_iterator2 it2 (it1.begin ());
387     Объявляет — typename expression2_type::const_iterator2 it2_end (it1.end ());
388     Ветка препроцессора — #else
389       Объявляет — typename expression2_type::const_iterator2 it2 (boost::numeric::ublas::begin (it1, iterator1_tag ()));
390       Объявляет — typename expression2_type::const_iterator2 it2_end (boost::numeric::ublas::end (it1, iterator1_tag ()));
392   Цикл с условием — while (it2 != it2_end)
393     Обновляет v (it2.index2 ()) операцией += с *it2 * e1 () (index1)
394     Операция — ++ it2
396   Операция — ++ it1
398 Возвращает v
```

<a id="sym-1712407"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 404 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v,sparse_bidirectional_iterator_tag)
```

AST · строки 404–416

```
407 Операция — typedef const E1 expression1_type;
409 Объявляет — typename expression1_type::const_iterator it (e1 ().begin ());
410 Объявляет — typename expression1_type::const_iterator it_end (e1 ().end ());
411 Цикл с условием — while (it != it_end)
412   Вызывает v.plus_assign (*it * row (e2 (), it.index ()))
413   Операция — ++ it
415 Возвращает v
```

<a id="sym-1712408"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 422 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v,packed_random_access_iterator_tag)
```

AST · строки 422–427

```
425 Операция — typedef typename E2::orientation_category orientation_category;
426 Возвращает axpy_prod (e1, e2, v, packed_random_access_iterator_tag (), orientation_category ())
```

<a id="sym-1712409"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 458 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v,bool init=true)
```

AST · строки 458–477

```
461 Операция — typedef typename V::value_type value_type;
462 Операция — typedef typename E1::const_iterator::iterator_category iterator_category;
464 Если (init)
465   Вызывает v.assign (zero_vector<value_type> (e2 ().size2 ()))
466 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
467   Объявляет — vector<value_type> cv (v);
468   Операция — typedef typename type_traits<value_type>::real_type real_type;
469   Объявляет — real_type verrorbound (norm_1 (v) + norm_1 (e1) * norm_1 (e2));
470   Вызывает indexing_vector_assign<scalar_plus_assign> (cv, prod (e1, e2))
472 Вызывает axpy_prod (e1, e2, v, iterator_category ())
473 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
474   Вызывает BOOST_UBLAS_CHECK (norm_1 (v - cv) <= 2 * std::numeric_limits<real_type>::epsilon () * verrorbound, internal_logic ())
476 Возвращает v
```

<a id="sym-1712410"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 481 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::axpy_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 481–487

```
483 Операция — typedef V vector_type;
485 Объявляет — vector_type v (e2 ().size2 ());
486 Возвращает axpy_prod (e1, e2, v, true)
```

<a id="sym-1712411"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 492 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,dense_proxy_tag,row_major_tag)
```

AST · строки 492–515

```
497 Операция — typedef typename M::size_type size_type;
499 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
500   Операция — typedef typename M::value_type value_type;
501   Объявляет — matrix<value_type, row_major> cm (m);
502   Операция — typedef typename type_traits<value_type>::real_type real_type;
503   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
504   Вызывает indexing_matrix_assign<scalar_plus_assign> (cm, prod (e1, e2), row_major_tag ())
506 Объявляет — size_type size1 (e1 ().size1 ());
507 Объявляет — size_type size2 (e1 ().size2 ());
508 Цикл — for (size_type i = 0; i < size1; ++ i)
509   Цикл — for (size_type j = 0; j < size2; ++ j)
510     Вызывает row (m, i).plus_assign (e1 () (i, j) * row (e2 (), j))
511 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
512   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
514 Возвращает m
```

<a id="sym-1712412"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 519 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,sparse_proxy_tag,row_major_tag)
```

AST · строки 519–563

```
524 Операция — typedef TRI triangular_restriction;
525 Операция — typedef const E1 expression1_type;
526 Операция — typedef const E2 expression2_type;
528 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
529   Операция — typedef typename M::value_type value_type;
530   Объявляет — matrix<value_type, row_major> cm (m);
531   Операция — typedef typename type_traits<value_type>::real_type real_type;
532   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
533   Вызывает indexing_matrix_assign<scalar_plus_assign> (cm, prod (e1, e2), row_major_tag ())
535 Объявляет — typename expression1_type::const_iterator1 it1 (e1 ().begin1 ());
536 Объявляет — typename expression1_type::const_iterator1 it1_end (e1 ().end1 ());
537 Цикл с условием — while (it1 != it1_end)
538   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
539     Объявляет — typename expression1_type::const_iterator2 it2 (it1.begin ());
540     Объявляет — typename expression1_type::const_iterator2 it2_end (it1.end ());
541     Ветка препроцессора — #else
542       Объявляет — typename expression1_type::const_iterator2 it2 (boost::numeric::ublas::begin (it1, iterator1_tag ()));
543       Объявляет — typename expression1_type::const_iterator2 it2_end (boost::numeric::ublas::end (it1, iterator1_tag ()));
545   Цикл с условием — while (it2 != it2_end)
547     Объявляет — matrix_row<expression2_type> mr (e2 (), it2.index2 ());
548     Объявляет — typename matrix_row<expression2_type>::const_iterator itr (mr.begin ());
549     Объявляет — typename matrix_row<expression2_type>::const_iterator itr_end (mr.end ());
550     Цикл с условием — while (itr != itr_end)
551       Если (triangular_restriction::other (it1.index1 (), itr.index ()))
552         Обновляет m (it1.index1 (), itr.index ()) операцией += с *it2 * *itr
553       Операция — ++ itr
555     Операция — ++ it2
557   Операция — ++ it1
559 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
560   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
562 Возвращает m
```

<a id="sym-1712413"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 568 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,dense_proxy_tag,column_major_tag)
```

AST · строки 568–590

```
572 Операция — typedef typename M::size_type size_type;
574 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
575   Операция — typedef typename M::value_type value_type;
576   Объявляет — matrix<value_type, column_major> cm (m);
577   Операция — typedef typename type_traits<value_type>::real_type real_type;
578   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
579   Вызывает indexing_matrix_assign<scalar_plus_assign> (cm, prod (e1, e2), column_major_tag ())
581 Объявляет — size_type size1 (e2 ().size1 ());
582 Объявляет — size_type size2 (e2 ().size2 ());
583 Цикл — for (size_type j = 0; j < size2; ++ j)
584   Цикл — for (size_type i = 0; i < size1; ++ i)
585     Вызывает column (m, j).plus_assign (e2 () (i, j) * column (e1 (), i))
586 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
587   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
589 Возвращает m
```

<a id="sym-1712414"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 594 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,sparse_proxy_tag,column_major_tag)
```

AST · строки 594–638

```
598 Операция — typedef TRI triangular_restriction;
599 Операция — typedef const E1 expression1_type;
600 Операция — typedef const E2 expression2_type;
603 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
604   Операция — typedef typename M::value_type value_type;
605   Объявляет — matrix<value_type, column_major> cm (m);
606   Операция — typedef typename type_traits<value_type>::real_type real_type;
607   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
608   Вызывает indexing_matrix_assign<scalar_plus_assign> (cm, prod (e1, e2), column_major_tag ())
610 Объявляет — typename expression2_type::const_iterator2 it2 (e2 ().begin2 ());
611 Объявляет — typename expression2_type::const_iterator2 it2_end (e2 ().end2 ());
612 Цикл с условием — while (it2 != it2_end)
613   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
614     Объявляет — typename expression2_type::const_iterator1 it1 (it2.begin ());
615     Объявляет — typename expression2_type::const_iterator1 it1_end (it2.end ());
616     Ветка препроцессора — #else
617       Объявляет — typename expression2_type::const_iterator1 it1 (boost::numeric::ublas::begin (it2, iterator2_tag ()));
618       Объявляет — typename expression2_type::const_iterator1 it1_end (boost::numeric::ublas::end (it2, iterator2_tag ()));
620   Цикл с условием — while (it1 != it1_end)
622     Объявляет — matrix_column<expression1_type> mc (e1 (), it1.index1 ());
623     Объявляет — typename matrix_column<expression1_type>::const_iterator itc (mc.begin ());
624     Объявляет — typename matrix_column<expression1_type>::const_iterator itc_end (mc.end ());
625     Цикл с условием — while (itc != itc_end)
626       Если (triangular_restriction::other (itc.index (), it2.index2 ()))
627         Обновляет m (itc.index (), it2.index2 ()) операцией += с *it1 * *itc
628       Операция — ++ itc
630     Операция — ++ it1
632   Операция — ++ it2
634 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
635   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
637 Возвращает m
```

<a id="sym-1712415"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 644 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,bool init=true)
```

AST · строки 644–655

```
647 Операция — typedef typename M::value_type value_type;
648 Операция — typedef typename M::storage_category storage_category;
649 Операция — typedef typename M::orientation_category orientation_category;
650 Операция — typedef TRI triangular_restriction;
652 Если (init)
653   Вызывает m.assign (zero_matrix<value_type> (e1 ().size1 (), e2 ().size2 ()))
654 Возвращает axpy_prod (e1, e2, m, triangular_restriction (), storage_category (), orientation_category ())
```

<a id="sym-1712416"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 659 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,TRI)
```

AST · строки 659–667

```
662 Операция — typedef M matrix_type;
663 Операция — typedef TRI triangular_restriction;
665 Объявляет — matrix_type m (e1 ().size1 (), e2 ().size2 ());
666 Возвращает axpy_prod (e1, e2, m, triangular_restriction (), true)
```

<a id="sym-1712417"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 696 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,bool init=true)
```

AST · строки 696–706

```
699 Операция — typedef typename M::value_type value_type;
700 Операция — typedef typename M::storage_category storage_category;
701 Операция — typedef typename M::orientation_category orientation_category;
703 Если (init)
704   Вызывает m.assign (zero_matrix<value_type> (e1 ().size1 (), e2 ().size2 ()))
705 Возвращает axpy_prod (e1, e2, m, full (), storage_category (), orientation_category ())
```

<a id="sym-1712418"></a>

## boost::numeric::ublas::axpy_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 710 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::axpy_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 710–716

```
712 Операция — typedef M matrix_type;
714 Объявляет — matrix_type m (e1 ().size1 (), e2 ().size2 ());
715 Возвращает axpy_prod (e1, e2, m, full (), true)
```

<a id="sym-1712419"></a>

## boost::numeric::ublas::opb_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 722 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::opb_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,dense_proxy_tag,row_major_tag)
```

AST · строки 722–745

```
726 Операция — typedef typename M::size_type size_type;
727 Операция — typedef typename M::value_type value_type;
729 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
730   Объявляет — matrix<value_type, row_major> cm (m);
731   Операция — typedef typename type_traits<value_type>::real_type real_type;
732   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
733   Вызывает indexing_matrix_assign<scalar_plus_assign> (cm, prod (e1, e2), row_major_tag ())
735 Объявляет — size_type size (BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size1 ()));
736 Цикл — for (size_type k = 0; k < size; ++ k)
737   Объявляет — vector<value_type> ce1 (column (e1 (), k));
738   Объявляет — vector<value_type> re2 (row (e2 (), k));
739   Вызывает m.plus_assign (outer_prod (ce1, re2))
741 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
742   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
744 Возвращает m
```

<a id="sym-1712420"></a>

## boost::numeric::ublas::opb_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 750 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::opb_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,dense_proxy_tag,column_major_tag)
```

AST · строки 750–773

```
754 Операция — typedef typename M::size_type size_type;
755 Операция — typedef typename M::value_type value_type;
757 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
758   Объявляет — matrix<value_type, column_major> cm (m);
759   Операция — typedef typename type_traits<value_type>::real_type real_type;
760   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
761   Вызывает indexing_matrix_assign<scalar_plus_assign> (cm, prod (e1, e2), column_major_tag ())
763 Объявляет — size_type size (BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size1 ()));
764 Цикл — for (size_type k = 0; k < size; ++ k)
765   Объявляет — vector<value_type> ce1 (column (e1 (), k));
766   Объявляет — vector<value_type> re2 (row (e2 (), k));
767   Вызывает m.plus_assign (outer_prod (ce1, re2))
769 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
770   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
772 Возвращает m
```

<a id="sym-1712421"></a>

## boost::numeric::ublas::opb_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 806 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::opb_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,bool init=true)
```

AST · строки 806–816

```
809 Операция — typedef typename M::value_type value_type;
810 Операция — typedef typename M::storage_category storage_category;
811 Операция — typedef typename M::orientation_category orientation_category;
813 Если (init)
814   Вызывает m.assign (zero_matrix<value_type> (e1 ().size1 (), e2 ().size2 ()))
815 Возвращает opb_prod (e1, e2, m, storage_category (), orientation_category ())
```

<a id="sym-1712422"></a>

## boost::numeric::ublas::opb_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation.hpp, строка 820 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::opb_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 820–826

```
822 Операция — typedef M matrix_type;
824 Объявляет — matrix_type m (e1 ().size1 (), e2 ().size2 ());
825 Возвращает opb_prod (e1, e2, m, true)
```

<a id="sym-1712423"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 53 · function

```
ExprT::iterator boost::numeric::ublas::detail::begin_impl::apply(ExprT & e)
```

Возвращает результат e.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает e.begin()
```

<a id="sym-1712424"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 68 · function

```
ExprT::const_iterator boost::numeric::ublas::detail::begin_impl::apply(ExprT const & e)
```

Возвращает результат e.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает e.begin()
```

<a id="sym-1712425"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 89 · function

```
ExprT::iterator1 boost::numeric::ublas::detail::begin_impl::apply(ExprT & e)
```

Возвращает результат e.begin1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает e.begin1()
```

<a id="sym-1712426"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 104 · function

```
ExprT::const_iterator1 boost::numeric::ublas::detail::begin_impl::apply(ExprT const & e)
```

Возвращает результат e.begin1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает e.begin1()
```

<a id="sym-1712427"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 125 · function

```
ExprT::iterator2 boost::numeric::ublas::detail::begin_impl::apply(ExprT & e)
```

Возвращает результат e.begin2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает e.begin2()
```

<a id="sym-1712428"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 140 · function

```
ExprT::const_iterator2 boost::numeric::ublas::detail::begin_impl::apply(ExprT const & e)
```

Возвращает результат e.begin2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает e.begin2()
```

<a id="sym-1712429"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 161 · function

```
ExprT::iterator2 boost::numeric::ublas::detail::begin_impl::apply(ExprT & e)
```

Возвращает результат e.begin2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает e.begin2()
```

<a id="sym-1712430"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 176 · function

```
ExprT::const_iterator2 boost::numeric::ublas::detail::begin_impl::apply(ExprT const & e)
```

Возвращает результат e.begin2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает e.begin2()
```

<a id="sym-1712431"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 198 · function

```
ExprT::iterator1 boost::numeric::ublas::detail::begin_impl::apply(ExprT & e)
```

Возвращает результат e.begin1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает e.begin1()
```

<a id="sym-1712432"></a>

## boost::numeric::ublas::detail::begin_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 213 · function

```
ExprT::const_iterator1 boost::numeric::ublas::detail::begin_impl::apply(ExprT const & e)
```

Возвращает результат e.begin1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает e.begin1()
```

<a id="sym-1712433"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 230 · function

```
BOOST_UBLAS_INLINE typename ExprT::iterator boost::numeric::ublas::begin(vector_expression<ExprT> & e)
```

AST · строки 230–233

```
232 Возвращает detail::begin_impl<typename ExprT::type_category>::apply(e())
```

<a id="sym-1712434"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE typename ExprT::const_iterator boost::numeric::ublas::begin(vector_expression<ExprT> const & e)
```

AST · строки 244–247

```
246 Возвращает detail::begin_impl<typename ExprT::type_category>::apply(e())
```

<a id="sym-1712435"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 261 · function

```
BOOST_UBLAS_INLINE typename iterator_type<ExprT,TagT>::type boost::numeric::ublas::begin(matrix_expression<ExprT> & e)
```

AST · строки 261–264

```
263 Возвращает detail::begin_impl<typename ExprT::type_category, TagT, typename ExprT::orientation_category>::apply(e())
```

<a id="sym-1712436"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 278 · function

```
BOOST_UBLAS_INLINE typename const_iterator_type<ExprT,TagT>::type boost::numeric::ublas::begin(matrix_expression<ExprT> const & e)
```

AST · строки 278–281

```
280 Возвращает detail::begin_impl<typename ExprT::type_category, TagT, typename ExprT::orientation_category>::apply(e())
```

<a id="sym-1712437"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE typename IteratorT::dual_iterator_type boost::numeric::ublas::begin(IteratorT & it)
```

Возвращает результат it.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает it.begin()
```

<a id="sym-1712438"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/begin.hpp, строка 310 · function

```
BOOST_UBLAS_INLINE typename IteratorT::dual_iterator_type boost::numeric::ublas::begin(IteratorT const & it)
```

Возвращает результат it.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает it.begin()
```

<a id="sym-1712439"></a>

## boost::numeric::ublas::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/c_array.hpp, строка 33 · function

```
BOOST_UBLAS_INLINE typename ExprT::const_iterator boost::numeric::ublas::begin(vector_expression<ExprT> const & e)
```

AST · строки 33–36

```
35 Возвращает detail::begin_impl<typename ExprT::type_category>::apply(e())
```

<a id="sym-1712440"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 54 · function

```
ExprT::iterator boost::numeric::ublas::detail::end_impl::apply(ExprT & e)
```

Возвращает результат e.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает e.end()
```

<a id="sym-1712441"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 69 · function

```
ExprT::const_iterator boost::numeric::ublas::detail::end_impl::apply(ExprT const & e)
```

Возвращает результат e.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает e.end()
```

<a id="sym-1712442"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 90 · function

```
ExprT::iterator1 boost::numeric::ublas::detail::end_impl::apply(ExprT & e)
```

Возвращает результат e.end1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает e.end1()
```

<a id="sym-1712443"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 105 · function

```
ExprT::const_iterator1 boost::numeric::ublas::detail::end_impl::apply(ExprT const & e)
```

Возвращает результат e.end1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает e.end1()
```

<a id="sym-1712444"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 126 · function

```
ExprT::iterator2 boost::numeric::ublas::detail::end_impl::apply(ExprT & e)
```

Возвращает результат e.end2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает e.end2()
```

<a id="sym-1712445"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 141 · function

```
ExprT::const_iterator2 boost::numeric::ublas::detail::end_impl::apply(ExprT const & e)
```

Возвращает результат e.end2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает e.end2()
```

<a id="sym-1712446"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 162 · function

```
ExprT::iterator2 boost::numeric::ublas::detail::end_impl::apply(ExprT & e)
```

Возвращает результат e.end2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает e.end2()
```

<a id="sym-1712447"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 177 · function

```
ExprT::const_iterator2 boost::numeric::ublas::detail::end_impl::apply(ExprT const & e)
```

Возвращает результат e.end2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает e.end2()
```

<a id="sym-1712448"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 198 · function

```
ExprT::iterator1 boost::numeric::ublas::detail::end_impl::apply(ExprT & e)
```

Возвращает результат e.end1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает e.end1()
```

<a id="sym-1712449"></a>

## boost::numeric::ublas::detail::end_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 213 · function

```
ExprT::const_iterator1 boost::numeric::ublas::detail::end_impl::apply(ExprT const & e)
```

Возвращает результат e.end1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает e.end1()
```

<a id="sym-1712450"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 230 · function

```
BOOST_UBLAS_INLINE typename ExprT::iterator boost::numeric::ublas::end(vector_expression<ExprT> & e)
```

AST · строки 230–233

```
232 Возвращает detail::end_impl<typename ExprT::type_category>::apply(e())
```

<a id="sym-1712451"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE typename ExprT::const_iterator boost::numeric::ublas::end(vector_expression<ExprT> const & e)
```

AST · строки 244–247

```
246 Возвращает detail::end_impl<typename ExprT::type_category>::apply(e())
```

<a id="sym-1712452"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 261 · function

```
BOOST_UBLAS_INLINE typename iterator_type<ExprT,TagT>::type boost::numeric::ublas::end(matrix_expression<ExprT> & e)
```

AST · строки 261–264

```
263 Возвращает detail::end_impl<typename ExprT::type_category, TagT, typename ExprT::orientation_category>::apply(e())
```

<a id="sym-1712453"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 278 · function

```
BOOST_UBLAS_INLINE typename const_iterator_type<ExprT,TagT>::type boost::numeric::ublas::end(matrix_expression<ExprT> const & e)
```

AST · строки 278–281

```
280 Возвращает detail::end_impl<typename ExprT::type_category, TagT, typename ExprT::orientation_category>::apply(e())
```

<a id="sym-1712454"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE typename IteratorT::dual_iterator_type boost::numeric::ublas::end(IteratorT & it)
```

Возвращает результат it.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает it.end()
```

<a id="sym-1712455"></a>

## boost::numeric::ublas::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/end.hpp, строка 310 · function

```
BOOST_UBLAS_INLINE typename IteratorT::dual_iterator_type boost::numeric::ublas::end(IteratorT const & it)
```

Возвращает результат it.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает it.end()
```

<a id="sym-1712456"></a>

## boost::numeric::ublas::num_columns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/num_columns.hpp, строка 37 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<MatrixExprT>::size_type boost::numeric::ublas::num_columns(matrix_expression<MatrixExprT> const & me)
```

AST · строки 37–40

```
39 Возвращает me().size2()
```

<a id="sym-1712457"></a>

## boost::numeric::ublas::num_rows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/num_rows.hpp, строка 36 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<MatrixExprT>::size_type boost::numeric::ublas::num_rows(matrix_expression<MatrixExprT> const & me)
```

AST · строки 36–39

```
38 Возвращает me().size1()
```

<a id="sym-1712458"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_dim_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 98 · function

```
BOOST_UBLAS_INLINE typename vector_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_dim_impl::apply(vector_expression<ExprT> const & ve)
```

AST · строки 98–101

```
100 Возвращает ve().size()
```

<a id="sym-1712459"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_dim_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 119 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_dim_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 119–122

```
121 Возвращает me().size1()
```

<a id="sym-1712460"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_dim_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 140 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_dim_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 140–143

```
142 Возвращает me().size2()
```

<a id="sym-1712461"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 161 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 161–164

```
163 Возвращает me().size1()
```

<a id="sym-1712462"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 182 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 182–185

```
184 Возвращает me().size2()
```

<a id="sym-1712463"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 203 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 203–206

```
205 Возвращает me().size2()
```

<a id="sym-1712464"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 222 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 222–225

```
224 Возвращает me().size2()
```

<a id="sym-1712465"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 241 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 241–244

```
243 Возвращает me().size1()
```

<a id="sym-1712466"></a>

## boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 260 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<ExprT>::size_type boost::numeric::ublas::detail::__anon2985d2430111::size_by_tag_impl::apply(matrix_expression<ExprT> const & me)
```

AST · строки 260–263

```
262 Возвращает me().size1()
```

<a id="sym-1712467"></a>

## boost::numeric::ublas::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 289 · function

```
BOOST_UBLAS_INLINE typename::boost::lazy_enable_if_c<detail::has_size_type<VectorExprT>::value,detail::vector_size_type<VectorExprT>>::type boost::numeric::ublas::size(vector_expression<VectorExprT> const & ve)
```

AST · строки 289–292

```
291 Возвращает ve().size()
```

<a id="sym-1712468"></a>

## boost::numeric::ublas::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 305 · function

```
BOOST_UBLAS_INLINE typename vector_traits<VectorExprT>::size_type boost::numeric::ublas::size(vector_expression<VectorExprT> const & ve)
```

AST · строки 305–308

```
307 Возвращает detail::size_by_dim_impl<Dim, vector_tag>::apply(ve)
```

<a id="sym-1712469"></a>

## boost::numeric::ublas::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 322 · function

```
BOOST_UBLAS_INLINE typename matrix_traits<MatrixExprT>::size_type boost::numeric::ublas::size(matrix_expression<MatrixExprT> const & me)
```

AST · строки 322–325

```
324 Возвращает detail::size_by_dim_impl<Dim, matrix_tag>::apply(me)
```

<a id="sym-1712470"></a>

## boost::numeric::ublas::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation/size.hpp, строка 342 · function

```
BOOST_UBLAS_INLINE typename::boost::lazy_enable_if_c<detail::has_size_type<MatrixExprT>::value,detail::matrix_size_type<MatrixExprT>>::type boost::numeric::ublas::size(matrix_expression<MatrixExprT> const & me)
```

AST · строки 342–345

```
344 Возвращает detail::size_by_tag_impl<TagT, matrix_tag, typename matrix_traits<MatrixExprT>::orientation_category>::apply(me)
```

<a id="sym-1712471"></a>

## boost::numeric::ublas::block_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_blocked.hpp, строка 26 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::block_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 26–76

```
28 Операция — typedef V vector_type;
29 Операция — typedef const E1 expression1_type;
30 Операция — typedef const E2 expression2_type;
31 Операция — typedef typename V::size_type size_type;
32 Операция — typedef typename V::value_type value_type;
33 Объявляет — const size_type block_size = BS;
35 Объявляет — V v (e1 ().size1 ());
36 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
37   Объявляет — vector<value_type> cv (v.size ());
38   Операция — typedef typename type_traits<value_type>::real_type real_type;
39   Объявляет — real_type verrorbound (norm_1 (v) + norm_1 (e1) * norm_1 (e2));
40   Вызывает indexing_vector_assign<scalar_assign> (cv, prod (e1, e2))
42 Объявляет — size_type i_size = e1 ().size1 ();
43 Объявляет — size_type j_size = BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size ());
44 Цикл — for (size_type i_begin = 0; i_begin < i_size; i_begin += block_size)
45   Объявляет — size_type i_end = i_begin + (std::min) (i_size - i_begin, block_size);
47   Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
48     Объявляет — vector_range<vector_type> v_range (v, range (i_begin, i_end));
49     Ветка препроцессора — #else
51       Объявляет — vector<value_type> v_range (i_end - i_begin);
53   Вызывает v_range.assign (zero_vector<value_type> (i_end - i_begin))
54   Цикл — for (size_type j_begin = 0; j_begin < j_size; j_begin += block_size)
55     Объявляет — size_type j_end = j_begin + (std::min) (j_size - j_begin, block_size);
56     Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
57       Объявляет — const matrix_range<expression1_type> e1_range (e1 (), range (i_begin, i_end), range (j_begin, j_end));
58       Объявляет — const vector_range<expression2_type> e2_range (e2 (), range (j_begin, j_end));
59       Вызывает v_range.plus_assign (prod (e1_range, e2_range))
60       Ветка препроцессора — #else
63         Объявляет — const matrix<value_type, row_major> e1_range (project (e1 (), range (i_begin, i_end), range (j_begin, j_end)));
64         Объявляет — const vector<value_type> e2_range (project (e2 (), range (j_begin, j_end)));
65         Вызывает v_range.plus_assign (prod (e1_range, e2_range))
68   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_CACHE
69     Вызывает project (v, range (i_begin, i_end)).assign (v_range)
72 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
73   Вызывает BOOST_UBLAS_CHECK (norm_1 (v - cv) <= 2 * std::numeric_limits<real_type>::epsilon () * verrorbound, internal_logic ())
75 Возвращает v
```

<a id="sym-1712472"></a>

## boost::numeric::ublas::block_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_blocked.hpp, строка 81 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::block_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 81–130

```
83 Операция — typedef V vector_type;
84 Операция — typedef const E1 expression1_type;
85 Операция — typedef const E2 expression2_type;
86 Операция — typedef typename V::size_type size_type;
87 Операция — typedef typename V::value_type value_type;
88 Объявляет — const size_type block_size = BS;
90 Объявляет — V v (e2 ().size2 ());
91 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
92   Объявляет — vector<value_type> cv (v.size ());
93   Операция — typedef typename type_traits<value_type>::real_type real_type;
94   Объявляет — real_type verrorbound (norm_1 (v) + norm_1 (e1) * norm_1 (e2));
95   Вызывает indexing_vector_assign<scalar_assign> (cv, prod (e1, e2))
97 Объявляет — size_type i_size = BOOST_UBLAS_SAME (e1 ().size (), e2 ().size1 ());
98 Объявляет — size_type j_size = e2 ().size2 ();
99 Цикл — for (size_type j_begin = 0; j_begin < j_size; j_begin += block_size)
100   Объявляет — size_type j_end = j_begin + (std::min) (j_size - j_begin, block_size);
102   Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
103     Объявляет — vector_range<vector_type> v_range (v, range (j_begin, j_end));
104     Ветка препроцессора — #else
106       Объявляет — vector<value_type> v_range (j_end - j_begin);
108   Вызывает v_range.assign (zero_vector<value_type> (j_end - j_begin))
109   Цикл — for (size_type i_begin = 0; i_begin < i_size; i_begin += block_size)
110     Объявляет — size_type i_end = i_begin + (std::min) (i_size - i_begin, block_size);
111     Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
112       Объявляет — const vector_range<expression1_type> e1_range (e1 (), range (i_begin, i_end));
113       Объявляет — const matrix_range<expression2_type> e2_range (e2 (), range (i_begin, i_end), range (j_begin, j_end));
114       Ветка препроцессора — #else
117         Объявляет — const vector<value_type> e1_range (project (e1 (), range (i_begin, i_end)));
118         Объявляет — const matrix<value_type, column_major> e2_range (project (e2 (), range (i_begin, i_end), range (j_begin, j_end)));
120     Вызывает v_range.plus_assign (prod (e1_range, e2_range))
122   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_CACHE
123     Вызывает project (v, range (j_begin, j_end)).assign (v_range)
126 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
127   Вызывает BOOST_UBLAS_CHECK (norm_1 (v - cv) <= 2 * std::numeric_limits<real_type>::epsilon () * verrorbound, internal_logic ())
129 Возвращает v
```

<a id="sym-1712473"></a>

## boost::numeric::ublas::block_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_blocked.hpp, строка 135 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::block_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,row_major_tag)
```

AST · строки 135–191

```
138 Операция — typedef M matrix_type;
139 Операция — typedef const E1 expression1_type;
140 Операция — typedef const E2 expression2_type;
141 Операция — typedef typename M::size_type size_type;
142 Операция — typedef typename M::value_type value_type;
143 Объявляет — const size_type block_size = BS;
145 Объявляет — M m (e1 ().size1 (), e2 ().size2 ());
146 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
147   Объявляет — matrix<value_type, row_major> cm (m.size1 (), m.size2 ());
148   Операция — typedef typename type_traits<value_type>::real_type real_type;
149   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
150   Вызывает indexing_matrix_assign<scalar_assign> (cm, prod (e1, e2), row_major_tag ())
151   Записывает в disable_type_check<bool>::value значение true
153 Объявляет — size_type i_size = e1 ().size1 ();
154 Объявляет — size_type j_size = e2 ().size2 ();
155 Объявляет — size_type k_size = BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size1 ());
156 Цикл — for (size_type i_begin = 0; i_begin < i_size; i_begin += block_size)
157   Объявляет — size_type i_end = i_begin + (std::min) (i_size - i_begin, block_size);
158   Цикл — for (size_type j_begin = 0; j_begin < j_size; j_begin += block_size)
159     Объявляет — size_type j_end = j_begin + (std::min) (j_size - j_begin, block_size);
161     Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
162       Объявляет — matrix_range<matrix_type> m_range (m, range (i_begin, i_end), range (j_begin, j_end));
163       Ветка препроцессора — #else
165         Объявляет — matrix<value_type, row_major> m_range (i_end - i_begin, j_end - j_begin);
167     Вызывает m_range.assign (zero_matrix<value_type> (i_end - i_begin, j_end - j_begin))
168     Цикл — for (size_type k_begin = 0; k_begin < k_size; k_begin += block_size)
169       Объявляет — size_type k_end = k_begin + (std::min) (k_size - k_begin, block_size);
170       Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
171         Объявляет — const matrix_range<expression1_type> e1_range (e1 (), range (i_begin, i_end), range (k_begin, k_end));
172         Объявляет — const matrix_range<expression2_type> e2_range (e2 (), range (k_begin, k_end), range (j_begin, j_end));
173         Ветка препроцессора — #else
176           Объявляет — const matrix<value_type, row_major> e1_range (project (e1 (), range (i_begin, i_end), range (k_begin, k_end)));
177           Объявляет — const matrix<value_type, column_major> e2_range (project (e2 (), range (k_begin, k_end), range (j_begin, j_end)));
179       Вызывает m_range.plus_assign (prod (e1_range, e2_range))
181     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_CACHE
182       Вызывает project (m, range (i_begin, i_end), range (j_begin, j_end)).assign (m_range)
186 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
187   Записывает в disable_type_check<bool>::value значение false
188   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
190 Возвращает m
```

<a id="sym-1712474"></a>

## boost::numeric::ublas::block_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_blocked.hpp, строка 196 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::block_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,column_major_tag)
```

AST · строки 196–252

```
199 Операция — typedef M matrix_type;
200 Операция — typedef const E1 expression1_type;
201 Операция — typedef const E2 expression2_type;
202 Операция — typedef typename M::size_type size_type;
203 Операция — typedef typename M::value_type value_type;
204 Объявляет — const size_type block_size = BS;
206 Объявляет — M m (e1 ().size1 (), e2 ().size2 ());
207 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
208   Объявляет — matrix<value_type, column_major> cm (m.size1 (), m.size2 ());
209   Операция — typedef typename type_traits<value_type>::real_type real_type;
210   Объявляет — real_type merrorbound (norm_1 (m) + norm_1 (e1) * norm_1 (e2));
211   Вызывает indexing_matrix_assign<scalar_assign> (cm, prod (e1, e2), column_major_tag ())
212   Записывает в disable_type_check<bool>::value значение true
214 Объявляет — size_type i_size = e1 ().size1 ();
215 Объявляет — size_type j_size = e2 ().size2 ();
216 Объявляет — size_type k_size = BOOST_UBLAS_SAME (e1 ().size2 (), e2 ().size1 ());
217 Цикл — for (size_type j_begin = 0; j_begin < j_size; j_begin += block_size)
218   Объявляет — size_type j_end = j_begin + (std::min) (j_size - j_begin, block_size);
219   Цикл — for (size_type i_begin = 0; i_begin < i_size; i_begin += block_size)
220     Объявляет — size_type i_end = i_begin + (std::min) (i_size - i_begin, block_size);
222     Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
223       Объявляет — matrix_range<matrix_type> m_range (m, range (i_begin, i_end), range (j_begin, j_end));
224       Ветка препроцессора — #else
226         Объявляет — matrix<value_type, column_major> m_range (i_end - i_begin, j_end - j_begin);
228     Вызывает m_range.assign (zero_matrix<value_type> (i_end - i_begin, j_end - j_begin))
229     Цикл — for (size_type k_begin = 0; k_begin < k_size; k_begin += block_size)
230       Объявляет — size_type k_end = k_begin + (std::min) (k_size - k_begin, block_size);
231       Ветка препроцессора — #ifdef BOOST_UBLAS_NO_CACHE
232         Объявляет — const matrix_range<expression1_type> e1_range (e1 (), range (i_begin, i_end), range (k_begin, k_end));
233         Объявляет — const matrix_range<expression2_type> e2_range (e2 (), range (k_begin, k_end), range (j_begin, j_end));
234         Ветка препроцессора — #else
237           Объявляет — const matrix<value_type, row_major> e1_range (project (e1 (), range (i_begin, i_end), range (k_begin, k_end)));
238           Объявляет — const matrix<value_type, column_major> e2_range (project (e2 (), range (k_begin, k_end), range (j_begin, j_end)));
240       Вызывает m_range.plus_assign (prod (e1_range, e2_range))
242     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_CACHE
243       Вызывает project (m, range (i_begin, i_end), range (j_begin, j_end)).assign (m_range)
247 Ветка препроцессора — #if BOOST_UBLAS_TYPE_CHECK
248   Записывает в disable_type_check<bool>::value значение false
249   Вызывает BOOST_UBLAS_CHECK (norm_1 (m - cm) <= 2 * std::numeric_limits<real_type>::epsilon () * merrorbound, internal_logic ())
251 Возвращает m
```

<a id="sym-1712475"></a>

## boost::numeric::ublas::block_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_blocked.hpp, строка 258 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::block_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 258–262

```
260 Операция — typedef typename M::orientation_category orientation_category;
261 Возвращает block_prod<M, BS> (e1, e2, orientation_category ())
```

<a id="sym-1712476"></a>

## boost::numeric::ublas::sparse_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_sparse.hpp, строка 26 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::sparse_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,row_major_tag)
```

AST · строки 26–80

```
30 Операция — typedef M matrix_type;
31 Операция — typedef TRI triangular_restriction;
32 Операция — typedef const E1 expression1_type;
33 Операция — typedef const E2 expression2_type;
34 Операция — typedef typename M::size_type size_type;
35 Операция — typedef typename M::value_type value_type;
38 Объявляет — vector<value_type> temporary (e2 ().size2 ());
39 Вызывает temporary.clear ()
40 Объявляет — typename expression1_type::const_iterator1 it1 (e1 ().begin1 ());
41 Объявляет — typename expression1_type::const_iterator1 it1_end (e1 ().end1 ());
42 Цикл с условием — while (it1 != it1_end)
43   Объявляет — size_type jb (temporary.size ());
44   Объявляет — size_type je (0);
45   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
46     Объявляет — typename expression1_type::const_iterator2 it2 (it1.begin ());
47     Объявляет — typename expression1_type::const_iterator2 it2_end (it1.end ());
48     Ветка препроцессора — #else
49       Объявляет — typename expression1_type::const_iterator2 it2 (boost::numeric::ublas::begin (it1, iterator1_tag ()));
50       Объявляет — typename expression1_type::const_iterator2 it2_end (boost::numeric::ublas::end (it1, iterator1_tag ()));
52   Цикл с условием — while (it2 != it2_end)
54     Объявляет — matrix_row<expression2_type> mr (e2 (), it2.index2 ());
55     Объявляет — typename matrix_row<expression2_type>::const_iterator itr (mr.begin ());
56     Объявляет — typename matrix_row<expression2_type>::const_iterator itr_end (mr.end ());
57     Цикл с условием — while (itr != itr_end)
58       Объявляет — size_type j (itr.index ());
59       Обновляет temporary (j) операцией += с *it2 * *itr
60       Записывает в jb значение (std::min) (jb, j)
61       Записывает в je значение (std::max) (je, j)
62       Операция — ++ itr
64     Операция — ++ it2
66   Цикл — for (size_type j = jb; j < je + 1; ++ j)
67     Если (temporary (j) != value_type/*zero*/())
72       Если (triangular_restriction::other (it1.index1 (), j))
73         Записывает в m (it1.index1 (), j) значение temporary (j)
74       Записывает в temporary (j) значение value_type/*zero*/()
77   Операция — ++ it1
79 Возвращает m
```

<a id="sym-1712477"></a>

## boost::numeric::ublas::sparse_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_sparse.hpp, строка 85 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::sparse_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,column_major_tag)
```

AST · строки 85–139

```
89 Операция — typedef M matrix_type;
90 Операция — typedef TRI triangular_restriction;
91 Операция — typedef const E1 expression1_type;
92 Операция — typedef const E2 expression2_type;
93 Операция — typedef typename M::size_type size_type;
94 Операция — typedef typename M::value_type value_type;
97 Объявляет — vector<value_type> temporary (e1 ().size1 ());
98 Вызывает temporary.clear ()
99 Объявляет — typename expression2_type::const_iterator2 it2 (e2 ().begin2 ());
100 Объявляет — typename expression2_type::const_iterator2 it2_end (e2 ().end2 ());
101 Цикл с условием — while (it2 != it2_end)
102   Объявляет — size_type ib (temporary.size ());
103   Объявляет — size_type ie (0);
104   Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
105     Объявляет — typename expression2_type::const_iterator1 it1 (it2.begin ());
106     Объявляет — typename expression2_type::const_iterator1 it1_end (it2.end ());
107     Ветка препроцессора — #else
108       Объявляет — typename expression2_type::const_iterator1 it1 (boost::numeric::ublas::begin (it2, iterator2_tag ()));
109       Объявляет — typename expression2_type::const_iterator1 it1_end (boost::numeric::ublas::end (it2, iterator2_tag ()));
111   Цикл с условием — while (it1 != it1_end)
113     Объявляет — matrix_column<expression1_type> mc (e1 (), it1.index1 ());
114     Объявляет — typename matrix_column<expression1_type>::const_iterator itc (mc.begin ());
115     Объявляет — typename matrix_column<expression1_type>::const_iterator itc_end (mc.end ());
116     Цикл с условием — while (itc != itc_end)
117       Объявляет — size_type i (itc.index ());
118       Обновляет temporary (i) операцией += с *it1 * *itc
119       Записывает в ib значение (std::min) (ib, i)
120       Записывает в ie значение (std::max) (ie, i)
121       Операция — ++ itc
123     Операция — ++ it1
125   Цикл — for (size_type i = ib; i < ie + 1; ++ i)
126     Если (temporary (i) != value_type/*zero*/())
131       Если (triangular_restriction::other (i, it2.index2 ()))
132         Записывает в m (i, it2.index2 ()) значение temporary (i)
133       Записывает в temporary (i) значение value_type/*zero*/()
136   Операция — ++ it2
138 Возвращает m
```

<a id="sym-1712478"></a>

## boost::numeric::ublas::sparse_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_sparse.hpp, строка 145 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::sparse_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,TRI,bool init=true)
```

AST · строки 145–155

```
148 Операция — typedef typename M::value_type value_type;
149 Операция — typedef TRI triangular_restriction;
150 Операция — typedef typename M::orientation_category orientation_category;
152 Если (init)
153   Вызывает m.assign (zero_matrix<value_type> (e1 ().size1 (), e2 ().size2 ()))
154 Возвращает sparse_prod (e1, e2, m, triangular_restriction (), orientation_category ())
```

<a id="sym-1712479"></a>

## boost::numeric::ublas::sparse_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_sparse.hpp, строка 159 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::sparse_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,TRI)
```

AST · строки 159–169

```
162 Операция — typedef M matrix_type;
163 Операция — typedef TRI triangular_restriction;
165 Объявляет — matrix_type m (e1 ().size1 (), e2 ().size2 ());
168 Возвращает sparse_prod (e1, e2, m, triangular_restriction (), true)
```

<a id="sym-1712480"></a>

## boost::numeric::ublas::sparse_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_sparse.hpp, строка 173 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::sparse_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m,bool init=true)
```

AST · строки 173–182

```
176 Операция — typedef typename M::value_type value_type;
177 Операция — typedef typename M::orientation_category orientation_category;
179 Если (init)
180   Вызывает m.assign (zero_matrix<value_type> (e1 ().size1 (), e2 ().size2 ()))
181 Возвращает sparse_prod (e1, e2, m, full (), orientation_category ())
```

<a id="sym-1712481"></a>

## boost::numeric::ublas::sparse_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/operation_sparse.hpp, строка 186 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::sparse_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 186–194

```
188 Операция — typedef M matrix_type;
190 Объявляет — matrix_type m (e1 ().size1 (), e2 ().size2 ());
193 Возвращает sparse_prod (e1, e2, m, full (), true)
```

<a id="sym-1712482"></a>

## boost::numeric::ublas::unbounded_array::unbounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 61 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unbounded_array::unbounded_array(const ALLOC & a=ALLOC ())
```

AST · строки 61–64

```
61 Инициализирует — : alloc_ (a), size_ (0)
63 Записывает в data_ значение 0
```

<a id="sym-1712483"></a>

## boost::numeric::ublas::unbounded_array::unbounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 66 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unbounded_array::unbounded_array(size_type size,const ALLOC & a=ALLOC ())
```

AST · строки 66–85

```
66 Инициализирует — : alloc_(a), size_ (size)
68 Если (size_)
69   Записывает в data_ значение alloc_.allocate (size_)
71   Ветка препроцессора — #ifdef _MSC_VER
72     Операция — #pragma warning(push)
73     Операция — #pragma warning(disable: 4127)
75   Если (! detail::has_trivial_constructor<T>::value)
76     Ветка препроцессора — #ifdef _MSC_VER
77       Операция — #pragma warning(pop)
79     Цикл — for (pointer d = data_; d != data_ + size_; ++d)
80       Вызывает boost::allocator_construct(alloc_, d)
83 Иначе
84   Записывает в data_ значение 0
```

<a id="sym-1712484"></a>

## boost::numeric::ublas::unbounded_array::unbounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unbounded_array::unbounded_array(size_type size,const value_type & init,const ALLOC & a=ALLOC ())
```

AST · строки 88–96

```
88 Инициализирует — : alloc_ (a), size_ (size)
90 Если (size_)
91   Записывает в data_ значение alloc_.allocate (size_)
92   Вызывает std::uninitialized_fill (begin(), end(), init)
94 Иначе
95   Записывает в data_ значение 0
```

<a id="sym-1712485"></a>

## boost::numeric::ublas::unbounded_array::unbounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 98 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unbounded_array::unbounded_array(const unbounded_array & c)
```

AST · строки 98–107

```
98 Инициализирует — : storage_array<unbounded_array<T, ALLOC> >(), alloc_ (c.alloc_), size_ (c.size_)
101 Если (size_)
102   Записывает в data_ значение alloc_.allocate (size_)
103   Вызывает std::uninitialized_copy (c.begin(), c.end(), begin())
105 Иначе
106   Записывает в data_ значение 0
```

<a id="sym-1712486"></a>

## boost::numeric::ublas::unbounded_array::unbounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 110 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unbounded_array::unbounded_array(unbounded_array && c)
```

AST · строки 110–116

```
110 Инициализирует — : storage_array<unbounded_array<T, ALLOC> >(), alloc_ (std::move(c.alloc_)), size_ (c.size_), data_(c.data_)
114 Записывает в c.size_ значение 0
115 Записывает в c.data_ значение nullptr
```

<a id="sym-1712487"></a>

## boost::numeric::ublas::unbounded_array::~unbounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 119 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::unbounded_array::~unbounded_array()
```

AST · строки 119–138

```
120 Если (size_)
122   Ветка препроцессора — #ifdef _MSC_VER
123     Операция — #pragma warning(push)
124     Операция — #pragma warning(disable: 4127)
126   Если (! detail::has_trivial_destructor<T>::value)
127     Ветка препроцессора — #ifdef _MSC_VER
128       Операция — #pragma warning(pop)
131     Объявляет — const iterator i_end = end();
132     Цикл — for (iterator i = begin (); i != i_end; ++i)
133       Вызывает iterator_destroy (i)
136   Вызывает alloc_.deallocate (data_, size_)
```

<a id="sym-1712488"></a>

## boost::numeric::ublas::unbounded_array::resize_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 143 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unbounded_array::resize_internal(const size_type size,const value_type init,const bool preserve)
```

AST · строки 143–203

```
144 Если (size != size_)
145   Объявляет — pointer p_data = data_;
146   Если (size)
147     Записывает в data_ значение alloc_.allocate (size)
148     Если (preserve)
149       Объявляет — pointer si = p_data;
150       Объявляет — pointer di = data_;
151       Если (size < size_)
152         Цикл — for (; di != data_ + size; ++di)
153           Вызывает boost::allocator_construct(alloc_, di, *si)
154           Операция — ++si
157       Иначе
158         Цикл — for (; si != p_data + size_; ++si)
159           Вызывает boost::allocator_construct(alloc_, di, *si)
160           Операция — ++di
162         Цикл — for (; di != data_ + size; ++di)
163           Вызывает boost::allocator_construct(alloc_, di, init)
167     Иначе
169       Ветка препроцессора — #ifdef _MSC_VER
170         Операция — #pragma warning(push)
171         Операция — #pragma warning(disable: 4127)
173       Если (! detail::has_trivial_constructor<T>::value)
174         Ветка препроцессора — #ifdef _MSC_VER
175           Операция — #pragma warning(pop)
177         Цикл — for (pointer di = data_; di != data_ + size; ++di)
178           Вызывает boost::allocator_construct(alloc_, di)
183   Если (size_)
185     Ветка препроцессора — #ifdef _MSC_VER
186       Операция — #pragma warning(push)
187       Операция — #pragma warning(disable: 4127)
189     Если (! detail::has_trivial_destructor<T>::value)
190       Ветка препроцессора — #ifdef _MSC_VER
191         Операция — #pragma warning(pop)
193       Цикл — for (pointer si = p_data; si != p_data + size_; ++si)
194         Вызывает boost::allocator_destroy(alloc_, si)
196     Вызывает alloc_.deallocate (p_data, size_)
199   Если (!size)
200     Записывает в data_ значение 0
201   Записывает в size_ значение size
```

<a id="sym-1712489"></a>

## boost::numeric::ublas::unbounded_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 206 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unbounded_array::resize(size_type size)
```

AST · строки 206–208

```
207 Вызывает resize_internal (size, value_type (), false)
```

<a id="sym-1712490"></a>

## boost::numeric::ublas::unbounded_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 210 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unbounded_array::resize(size_type size,value_type init)
```

AST · строки 210–212

```
211 Вызывает resize_internal (size, init, true)
```

<a id="sym-1712491"></a>

## boost::numeric::ublas::unbounded_array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 216 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::unbounded_array::max_size() const
```

Возвращает результат boost::allocator_max_size с аргументами alloc_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает boost::allocator_max_size(alloc_)
```

<a id="sym-1712492"></a>

## boost::numeric::ublas::unbounded_array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 221 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::unbounded_array::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 221–223

```
222 Возвращает size_ == 0
```

<a id="sym-1712493"></a>

## boost::numeric::ublas::unbounded_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 226 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::unbounded_array::size() const
```

AST · строки 226–228

```
227 Возвращает size_
```

<a id="sym-1712494"></a>

## boost::numeric::ublas::unbounded_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 232 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::unbounded_array::operator [] (size_type i) const
```

AST · строки 232–235

```
233 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
234 Возвращает data_ [i]
```

<a id="sym-1712495"></a>

## boost::numeric::ublas::unbounded_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 237 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::unbounded_array::operator [] (size_type i)
```

AST · строки 237–240

```
238 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
239 Возвращает data_ [i]
```

<a id="sym-1712496"></a>

## boost::numeric::ublas::unbounded_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE unbounded_array & boost::numeric::ublas::unbounded_array::operator =(const unbounded_array & a)
```

Границы Ctags · строки 244–250

```
245 Если (this != &a)
246   Вызывает resize (a.size_)
247   Вызывает std::copy (a.data_, a.data_ + a.size_, data_)
249 Возвращает *this
```

<a id="sym-1712497"></a>

## boost::numeric::ublas::unbounded_array::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 252 · function

```
BOOST_UBLAS_INLINE unbounded_array & boost::numeric::ublas::unbounded_array::assign_temporary(unbounded_array & a)
```

Границы Ctags · строки 252–255

```
253 Вызывает swap (a)
254 Возвращает *this
```

<a id="sym-1712498"></a>

## boost::numeric::ublas::unbounded_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 259 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unbounded_array::swap(unbounded_array & a)
```

AST · строки 259–264

```
260 Если (this != &a)
261   Вызывает std::swap (size_, a.size_)
262   Вызывает std::swap (data_, a.data_)
```

<a id="sym-1712499"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 266 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(unbounded_array & a1,unbounded_array & a2)
```

AST · строки 266–268

```
267 Вызывает a1.swap (a2)
```

<a id="sym-1712500"></a>

## boost::numeric::ublas::unbounded_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 271 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unbounded_array::begin() const
```

AST · строки 271–273

```
272 Возвращает data_
```

<a id="sym-1712501"></a>

## boost::numeric::ublas::unbounded_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 275 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unbounded_array::cbegin() const
```

AST · строки 275–277

```
276 Возвращает begin ()
```

<a id="sym-1712502"></a>

## boost::numeric::ublas::unbounded_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 279 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unbounded_array::end() const
```

AST · строки 279–281

```
280 Возвращает data_ + size_
```

<a id="sym-1712503"></a>

## boost::numeric::ublas::unbounded_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 283 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::unbounded_array::cend() const
```

AST · строки 283–285

```
284 Возвращает end ()
```

<a id="sym-1712504"></a>

## boost::numeric::ublas::unbounded_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 288 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::unbounded_array::begin()
```

AST · строки 288–290

```
289 Возвращает data_
```

<a id="sym-1712505"></a>

## boost::numeric::ublas::unbounded_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 292 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::unbounded_array::end()
```

AST · строки 292–294

```
293 Возвращает data_ + size_
```

<a id="sym-1712506"></a>

## boost::numeric::ublas::unbounded_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 301 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unbounded_array::rbegin() const
```

AST · строки 301–303

```
302 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712507"></a>

## boost::numeric::ublas::unbounded_array::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 305 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unbounded_array::crbegin() const
```

AST · строки 305–307

```
306 Возвращает rbegin ()
```

<a id="sym-1712508"></a>

## boost::numeric::ublas::unbounded_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 309 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unbounded_array::rend() const
```

AST · строки 309–311

```
310 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712509"></a>

## boost::numeric::ublas::unbounded_array::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 313 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::unbounded_array::crend() const
```

AST · строки 313–315

```
314 Возвращает rend ()
```

<a id="sym-1712510"></a>

## boost::numeric::ublas::unbounded_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 317 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::unbounded_array::rbegin()
```

AST · строки 317–319

```
318 Возвращает reverse_iterator (end ())
```

<a id="sym-1712511"></a>

## boost::numeric::ublas::unbounded_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 321 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::unbounded_array::rend()
```

AST · строки 321–323

```
322 Возвращает reverse_iterator (begin ())
```

<a id="sym-1712512"></a>

## boost::numeric::ublas::unbounded_array::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 326 · function

```
allocator_type boost::numeric::ublas::unbounded_array::get_allocator()
```

AST · строки 326–328

```
327 Возвращает alloc_
```

<a id="sym-1712513"></a>

## boost::numeric::ublas::unbounded_array::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 335 · function

```
void boost::numeric::ublas::unbounded_array::serialize(Archive & ar,const unsigned int)
```

AST · строки 335–343

```
337 Объявляет — serialization::collection_size_type s(size_);
338 Операция — ar & serialization::make_nvp("size",s)
339 Если ( Archive::is_loading::value )
340   Вызывает resize(s)
342 Объявляет — ar & serialization::make_array(data_, s);
```

<a id="sym-1712514"></a>

## boost::numeric::ublas::unbounded_array::iterator_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 348 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::unbounded_array::iterator_destroy(iterator & i)
```

AST · строки 348–351

```
349 Операция — (void)(i)
350 Вызывает (&(*i)) -> ~value_type ()
```

<a id="sym-1712515"></a>

## boost::numeric::ublas::bounded_array::bounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 377 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_array::bounded_array()
```

AST · строки 377–379

```
377 Инициализирует — : size_ (0)
378 Пустое тело функции.
```

<a id="sym-1712516"></a>

## boost::numeric::ublas::bounded_array::bounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 381 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_array::bounded_array(size_type size)
```

AST · строки 381–385

```
381 Инициализирует — : size_ (size)
383 Вызывает BOOST_UBLAS_CHECK (size_ <= N, bad_size ())
```

<a id="sym-1712517"></a>

## boost::numeric::ublas::bounded_array::bounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 387 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_array::bounded_array(size_type size,const value_type & init)
```

AST · строки 387–392

```
387 Инициализирует — : size_ (size)
389 Вызывает BOOST_UBLAS_CHECK (size_ <= N, bad_size ())
391 Вызывает std::fill (begin(), end(), init)
```

<a id="sym-1712518"></a>

## boost::numeric::ublas::bounded_array::bounded_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 394 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::bounded_array::bounded_array(const bounded_array & c)
```

AST · строки 394–398

```
394 Инициализирует — : size_ (c.size_)
397 Вызывает std::copy (c.begin(), c.end(), begin())
```

<a id="sym-1712519"></a>

## boost::numeric::ublas::bounded_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 402 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::bounded_array::resize(size_type size)
```

AST · строки 402–405

```
403 Вызывает BOOST_UBLAS_CHECK (size <= N, bad_size ())
404 Записывает в size_ значение size
```

<a id="sym-1712520"></a>

## boost::numeric::ublas::bounded_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 407 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::bounded_array::resize(size_type size,value_type init)
```

AST · строки 407–412

```
408 Вызывает BOOST_UBLAS_CHECK (size <= N, bad_size ())
409 Если (size > size_)
410   Вызывает std::fill (data_ + size_, data_ + size, init)
411 Записывает в size_ значение size
```

<a id="sym-1712521"></a>

## boost::numeric::ublas::bounded_array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 416 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::bounded_array::max_size() const
```

AST · строки 416–418

```
417 Возвращает N
```

<a id="sym-1712522"></a>

## boost::numeric::ublas::bounded_array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 421 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::bounded_array::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 421–423

```
422 Возвращает size_ == 0
```

<a id="sym-1712523"></a>

## boost::numeric::ublas::bounded_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 426 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::bounded_array::size() const
```

AST · строки 426–428

```
427 Возвращает size_
```

<a id="sym-1712524"></a>

## boost::numeric::ublas::bounded_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 432 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::bounded_array::operator [] (size_type i) const
```

AST · строки 432–435

```
433 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
434 Возвращает data_ [i]
```

<a id="sym-1712525"></a>

## boost::numeric::ublas::bounded_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 437 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::bounded_array::operator [] (size_type i)
```

AST · строки 437–440

```
438 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
439 Возвращает data_ [i]
```

<a id="sym-1712526"></a>

## boost::numeric::ublas::bounded_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 444 · function

```
BOOST_UBLAS_INLINE bounded_array & boost::numeric::ublas::bounded_array::operator =(const bounded_array & a)
```

Границы Ctags · строки 444–450

```
445 Если (this != &a)
446   Вызывает resize (a.size_)
447   Вызывает std::copy (a.data_, a.data_ + a.size_, data_)
449 Возвращает *this
```

<a id="sym-1712527"></a>

## boost::numeric::ublas::bounded_array::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 452 · function

```
BOOST_UBLAS_INLINE bounded_array & boost::numeric::ublas::bounded_array::assign_temporary(bounded_array & a)
```

Границы Ctags · строки 452–455

```
453 Записывает в *this значение a
454 Возвращает *this
```

<a id="sym-1712528"></a>

## boost::numeric::ublas::bounded_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 459 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::bounded_array::swap(bounded_array & a)
```

AST · строки 459–464

```
460 Если (this != &a)
461   Вызывает std::swap (size_, a.size_)
462   Вызывает std::swap_ranges (data_, data_ + (std::max) (size_, a.size_), a.data_)
```

<a id="sym-1712529"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(bounded_array & a1,bounded_array & a2)
```

AST · строки 466–468

```
467 Вызывает a1.swap (a2)
```

<a id="sym-1712530"></a>

## boost::numeric::ublas::bounded_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 471 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::bounded_array::begin() const
```

AST · строки 471–473

```
472 Возвращает data_
```

<a id="sym-1712531"></a>

## boost::numeric::ublas::bounded_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 475 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::bounded_array::cbegin() const
```

AST · строки 475–477

```
476 Возвращает begin ()
```

<a id="sym-1712532"></a>

## boost::numeric::ublas::bounded_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 479 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::bounded_array::end() const
```

AST · строки 479–481

```
480 Возвращает data_ + size_
```

<a id="sym-1712533"></a>

## boost::numeric::ublas::bounded_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 483 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::bounded_array::cend() const
```

AST · строки 483–485

```
484 Возвращает end ()
```

<a id="sym-1712534"></a>

## boost::numeric::ublas::bounded_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 488 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::bounded_array::begin()
```

AST · строки 488–490

```
489 Возвращает data_
```

<a id="sym-1712535"></a>

## boost::numeric::ublas::bounded_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 492 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::bounded_array::end()
```

AST · строки 492–494

```
493 Возвращает data_ + size_
```

<a id="sym-1712536"></a>

## boost::numeric::ublas::bounded_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 501 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::bounded_array::rbegin() const
```

AST · строки 501–503

```
502 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712537"></a>

## boost::numeric::ublas::bounded_array::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 505 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::bounded_array::crbegin() const
```

AST · строки 505–507

```
506 Возвращает rbegin ()
```

<a id="sym-1712538"></a>

## boost::numeric::ublas::bounded_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 509 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::bounded_array::rend() const
```

AST · строки 509–511

```
510 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712539"></a>

## boost::numeric::ublas::bounded_array::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 513 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::bounded_array::crend() const
```

AST · строки 513–515

```
514 Возвращает rend ()
```

<a id="sym-1712540"></a>

## boost::numeric::ublas::bounded_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 517 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::bounded_array::rbegin()
```

AST · строки 517–519

```
518 Возвращает reverse_iterator (end ())
```

<a id="sym-1712541"></a>

## boost::numeric::ublas::bounded_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 521 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::bounded_array::rend()
```

AST · строки 521–523

```
522 Возвращает reverse_iterator (begin ())
```

<a id="sym-1712542"></a>

## boost::numeric::ublas::bounded_array::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 530 · function

```
void boost::numeric::ublas::bounded_array::serialize(Archive & ar,const unsigned int)
```

AST · строки 530–539

```
532 Объявляет — serialization::collection_size_type s(size_);
533 Операция — ar & serialization::make_nvp("size", s)
534 Если ( Archive::is_loading::value )
535   Если (s > N)
535     Вызывает bad_size("too large size in bounded_array::load()\n").raise()
536   Вызывает resize(s)
538 Объявляет — ar & serialization::make_array(data_, s);
```

<a id="sym-1712543"></a>

## boost::numeric::ublas::array_adaptor::array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 569 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::array_adaptor()
```

AST · строки 569–571

```
569 Инициализирует — : size_ (0), own_ (true), data_ (new value_type [0])
570 Пустое тело функции.
```

<a id="sym-1712544"></a>

## boost::numeric::ublas::array_adaptor::array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 573 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::array_adaptor(size_type size)
```

AST · строки 573–575

```
573 Инициализирует — : size_ (size), own_ (true), data_ (new value_type [size])
574 Пустое тело функции.
```

<a id="sym-1712545"></a>

## boost::numeric::ublas::array_adaptor::array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 577 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::array_adaptor(size_type size,const value_type & init)
```

AST · строки 577–580

```
577 Инициализирует — : size_ (size), own_ (true), data_ (new value_type [size])
579 Вызывает std::fill (data_, data_ + size_, init)
```

<a id="sym-1712546"></a>

## boost::numeric::ublas::array_adaptor::array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 582 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::array_adaptor(size_type size,pointer data)
```

AST · строки 582–583

```
582 Инициализирует — : size_ (size), own_ (false), data_ (data)
583 Пустое тело функции.
```

<a id="sym-1712547"></a>

## boost::numeric::ublas::array_adaptor::array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 586 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::array_adaptor(T (& data)[N])
```

Границы Ctags · строки 586–587

```
587 Пустое тело функции.
```

<a id="sym-1712548"></a>

## boost::numeric::ublas::array_adaptor::array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 589 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::array_adaptor(const array_adaptor & a)
```

AST · строки 589–593

```
589 Инициализирует — : storage_array<self_type> (), size_ (a.size_), own_ (true), data_ (new value_type [a.size_])
592 Записывает в *this значение a
```

<a id="sym-1712549"></a>

## boost::numeric::ublas::array_adaptor::~array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 595 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::array_adaptor::~array_adaptor()
```

AST · строки 595–599

```
596 Если (own_)
597   Операция — delete [] data_
```

<a id="sym-1712550"></a>

## boost::numeric::ublas::array_adaptor::resize_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 604 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize_internal(size_type size,value_type init,bool preserve=true)
```

AST · строки 604–617

```
605 Если (size != size_)
606   Объявляет — pointer data = new value_type [size];
607   Если (preserve)
608     Вызывает std::copy (data_, data_ + (std::min) (size, size_), data)
609     Вызывает std::fill (data + (std::min) (size, size_), data + size, init)
611   Если (own_)
612     Операция — delete [] data_
613   Записывает в size_ значение size
614   Записывает в own_ значение true
615   Записывает в data_ значение data
```

<a id="sym-1712551"></a>

## boost::numeric::ublas::array_adaptor::resize_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 619 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize_internal(size_type size,pointer data,value_type init,bool preserve=true)
```

AST · строки 619–634

```
620 Если (data != data_)
621   Если (preserve)
622     Вызывает std::copy (data_, data_ + (std::min) (size, size_), data)
623     Вызывает std::fill (data + (std::min) (size, size_), data + size, init)
625   Если (own_)
626     Операция — delete [] data_
627   Записывает в own_ значение false
628   Записывает в data_ значение data
630 Иначе
631   Вызывает std::fill (data + (std::min) (size, size_), data + size, init)
633 Записывает в size_ значение size
```

<a id="sym-1712552"></a>

## boost::numeric::ublas::array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 637 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize(size_type size)
```

AST · строки 637–639

```
638 Вызывает resize_internal (size, value_type (), false)
```

<a id="sym-1712553"></a>

## boost::numeric::ublas::array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 641 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize(size_type size,value_type init)
```

AST · строки 641–643

```
642 Вызывает resize_internal (size, init, true)
```

<a id="sym-1712554"></a>

## boost::numeric::ublas::array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 645 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize(size_type size,pointer data)
```

AST · строки 645–647

```
646 Вызывает resize_internal (size, data, value_type (), false)
```

<a id="sym-1712555"></a>

## boost::numeric::ublas::array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 649 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize(size_type size,pointer data,value_type init)
```

AST · строки 649–651

```
650 Вызывает resize_internal (size, data, init, true)
```

<a id="sym-1712556"></a>

## boost::numeric::ublas::array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize(T (& data)[N])
```

AST · строки 654–656

```
655 Вызывает resize_internal (N, data, value_type (), false)
```

<a id="sym-1712557"></a>

## boost::numeric::ublas::array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 659 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::resize(T (& data)[N],value_type init)
```

AST · строки 659–661

```
660 Вызывает resize_internal (N, data, init, true)
```

<a id="sym-1712558"></a>

## boost::numeric::ublas::array_adaptor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 664 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::array_adaptor::size() const
```

AST · строки 664–666

```
665 Возвращает size_
```

<a id="sym-1712559"></a>

## boost::numeric::ublas::array_adaptor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 670 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::array_adaptor::operator [] (size_type i) const
```

AST · строки 670–673

```
671 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
672 Возвращает data_ [i]
```

<a id="sym-1712560"></a>

## boost::numeric::ublas::array_adaptor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 675 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::array_adaptor::operator [] (size_type i)
```

AST · строки 675–678

```
676 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
677 Возвращает data_ [i]
```

<a id="sym-1712561"></a>

## boost::numeric::ublas::array_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 682 · function

```
BOOST_UBLAS_INLINE array_adaptor & boost::numeric::ublas::array_adaptor::operator =(const array_adaptor & a)
```

Границы Ctags · строки 682–688

```
683 Если (this != &a)
684   Вызывает resize (a.size_)
685   Вызывает std::copy (a.data_, a.data_ + a.size_, data_)
687 Возвращает *this
```

<a id="sym-1712562"></a>

## boost::numeric::ublas::array_adaptor::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 690 · function

```
BOOST_UBLAS_INLINE array_adaptor & boost::numeric::ublas::array_adaptor::assign_temporary(array_adaptor & a)
```

Границы Ctags · строки 690–696

```
691 Если (own_ && a.own_)
692   Вызывает swap (a)
693 Иначе
694   Записывает в *this значение a
695 Возвращает *this
```

<a id="sym-1712563"></a>

## boost::numeric::ublas::array_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 700 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::array_adaptor::swap(array_adaptor & a)
```

AST · строки 700–706

```
701 Если (this != &a)
702   Вызывает std::swap (size_, a.size_)
703   Вызывает std::swap (own_, a.own_)
704   Вызывает std::swap (data_, a.data_)
```

<a id="sym-1712564"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 708 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(array_adaptor & a1,array_adaptor & a2)
```

AST · строки 708–710

```
709 Вызывает a1.swap (a2)
```

<a id="sym-1712565"></a>

## boost::numeric::ublas::array_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 717 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::array_adaptor::begin() const
```

AST · строки 717–719

```
718 Возвращает data_
```

<a id="sym-1712566"></a>

## boost::numeric::ublas::array_adaptor::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 721 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::array_adaptor::cbegin() const
```

AST · строки 721–723

```
722 Возвращает begin ()
```

<a id="sym-1712567"></a>

## boost::numeric::ublas::array_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 725 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::array_adaptor::end() const
```

AST · строки 725–727

```
726 Возвращает data_ + size_
```

<a id="sym-1712568"></a>

## boost::numeric::ublas::array_adaptor::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 729 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::array_adaptor::cend() const
```

AST · строки 729–731

```
730 Возвращает end ()
```

<a id="sym-1712569"></a>

## boost::numeric::ublas::array_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 736 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::array_adaptor::begin()
```

AST · строки 736–738

```
737 Возвращает data_
```

<a id="sym-1712570"></a>

## boost::numeric::ublas::array_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 740 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::array_adaptor::end()
```

AST · строки 740–742

```
741 Возвращает data_ + size_
```

<a id="sym-1712571"></a>

## boost::numeric::ublas::array_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 749 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::array_adaptor::rbegin() const
```

AST · строки 749–751

```
750 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712572"></a>

## boost::numeric::ublas::array_adaptor::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 753 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::array_adaptor::crbegin() const
```

AST · строки 753–755

```
754 Возвращает rbegin ()
```

<a id="sym-1712573"></a>

## boost::numeric::ublas::array_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 757 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::array_adaptor::rend() const
```

AST · строки 757–759

```
758 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712574"></a>

## boost::numeric::ublas::array_adaptor::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 761 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::array_adaptor::crend() const
```

AST · строки 761–763

```
762 Возвращает rend ()
```

<a id="sym-1712575"></a>

## boost::numeric::ublas::array_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 765 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::array_adaptor::rbegin()
```

AST · строки 765–767

```
766 Возвращает reverse_iterator (end ())
```

<a id="sym-1712576"></a>

## boost::numeric::ublas::array_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 769 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::array_adaptor::rend()
```

AST · строки 769–771

```
770 Возвращает reverse_iterator (begin ())
```

<a id="sym-1712577"></a>

## boost::numeric::ublas::shallow_array_adaptor::leaker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 795 · function

```
BOOST_UBLAS_INLINE result_type boost::numeric::ublas::shallow_array_adaptor::leaker::operator () (argument_type)
```

AST · строки 795–795

```
795 Пустое тело функции.
```

<a id="sym-1712578"></a>

## boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 809 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor()
```

AST · строки 809–811

```
809 Инициализирует — : size_ (0), own_ (true), data_ (new value_type [0])
810 Пустое тело функции.
```

<a id="sym-1712579"></a>

## boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 813 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor(size_type size)
```

AST · строки 813–815

```
813 Инициализирует — : size_ (size), own_ (true), data_ (new value_type [size])
814 Пустое тело функции.
```

<a id="sym-1712580"></a>

## boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 817 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor(size_type size,const value_type & init)
```

AST · строки 817–820

```
817 Инициализирует — : size_ (size), own_ (true), data_ (new value_type [size])
819 Вызывает std::fill (data_.get (), data_.get () + size_, init)
```

<a id="sym-1712581"></a>

## boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 822 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor(size_type size,pointer data)
```

AST · строки 822–823

```
822 Инициализирует — : size_ (size), own_ (false), data_ (data, leaker<value_type> ())
823 Пустое тело функции.
```

<a id="sym-1712582"></a>

## boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 826 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor(T (& data)[N])
```

AST · строки 826–827

```
826 Инициализирует — : size_ (N), own_ (false), data_ (data, leaker<value_type> ())
827 Пустое тело функции.
```

<a id="sym-1712583"></a>

## boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 830 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::shallow_array_adaptor(const shallow_array_adaptor & a)
```

AST · строки 830–832

```
830 Инициализирует — : storage_array<self_type> (), size_ (a.size_), own_ (a.own_), data_ (a.data_)
832 Пустое тело функции.
```

<a id="sym-1712584"></a>

## boost::numeric::ublas::shallow_array_adaptor::~shallow_array_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 835 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::shallow_array_adaptor::~shallow_array_adaptor()
```

AST · строки 835–836

```
835 Пустое тело функции.
```

<a id="sym-1712585"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 841 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize_internal(size_type size,value_type init,bool preserve=true)
```

AST · строки 841–852

```
842 Если (size != size_)
843   Объявляет — shared_array<value_type> data (new value_type [size]);
844   Если (preserve)
845     Вызывает std::copy (data_.get (), data_.get () + (std::min) (size, size_), data.get ())
846     Вызывает std::fill (data.get () + (std::min) (size, size_), data.get () + size, init)
848   Записывает в size_ значение size
849   Записывает в own_ значение true
850   Записывает в data_ значение data
```

<a id="sym-1712586"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 854 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize_internal(size_type size,pointer data,value_type init,bool preserve=true)
```

AST · строки 854–862

```
855 Если (preserve)
856   Вызывает std::copy (data_.get (), data_.get () + (std::min) (size, size_), data)
857   Вызывает std::fill (data + (std::min) (size, size_), data + size, init)
859 Записывает в size_ значение size
860 Записывает в own_ значение false
861 Вызывает data_.reset(data, leaker<value_type> ())
```

<a id="sym-1712587"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 865 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize(size_type size)
```

AST · строки 865–867

```
866 Вызывает resize_internal (size, value_type (), false)
```

<a id="sym-1712588"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 869 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize(size_type size,value_type init)
```

AST · строки 869–871

```
870 Вызывает resize_internal (size, init, true)
```

<a id="sym-1712589"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 873 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize(size_type size,pointer data)
```

AST · строки 873–875

```
874 Вызывает resize_internal (size, data, value_type (), false)
```

<a id="sym-1712590"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 877 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize(size_type size,pointer data,value_type init)
```

AST · строки 877–879

```
878 Вызывает resize_internal (size, data, init, true)
```

<a id="sym-1712591"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 882 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize(T (& data)[N])
```

AST · строки 882–884

```
883 Вызывает resize_internal (N, data, value_type (), false)
```

<a id="sym-1712592"></a>

## boost::numeric::ublas::shallow_array_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 887 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::resize(T (& data)[N],value_type init)
```

AST · строки 887–889

```
888 Вызывает resize_internal (N, data, init, true)
```

<a id="sym-1712593"></a>

## boost::numeric::ublas::shallow_array_adaptor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 892 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::shallow_array_adaptor::size() const
```

AST · строки 892–894

```
893 Возвращает size_
```

<a id="sym-1712594"></a>

## boost::numeric::ublas::shallow_array_adaptor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 898 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::shallow_array_adaptor::operator [] (size_type i) const
```

AST · строки 898–901

```
899 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
900 Возвращает data_ [i]
```

<a id="sym-1712595"></a>

## boost::numeric::ublas::shallow_array_adaptor::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 903 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::shallow_array_adaptor::operator [] (size_type i)
```

AST · строки 903–906

```
904 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
905 Возвращает data_ [i]
```

<a id="sym-1712596"></a>

## boost::numeric::ublas::shallow_array_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 910 · function

```
BOOST_UBLAS_INLINE shallow_array_adaptor & boost::numeric::ublas::shallow_array_adaptor::operator =(const shallow_array_adaptor & a)
```

Границы Ctags · строки 910–916

```
911 Если (this != &a)
912   Вызывает resize (a.size_)
913   Вызывает std::copy (a.data_.get (), a.data_.get () + a.size_, data_.get ())
915 Возвращает *this
```

<a id="sym-1712597"></a>

## boost::numeric::ublas::shallow_array_adaptor::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 918 · function

```
BOOST_UBLAS_INLINE shallow_array_adaptor & boost::numeric::ublas::shallow_array_adaptor::assign_temporary(shallow_array_adaptor & a)
```

Границы Ctags · строки 918–924

```
919 Если (own_ && a.own_)
920   Вызывает swap (a)
921 Иначе
922   Записывает в *this значение a
923 Возвращает *this
```

<a id="sym-1712598"></a>

## boost::numeric::ublas::shallow_array_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 928 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::shallow_array_adaptor::swap(shallow_array_adaptor & a)
```

AST · строки 928–934

```
929 Если (this != &a)
930   Вызывает std::swap (size_, a.size_)
931   Вызывает std::swap (own_, a.own_)
932   Вызывает std::swap (data_, a.data_)
```

<a id="sym-1712599"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 936 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(shallow_array_adaptor & a1,shallow_array_adaptor & a2)
```

AST · строки 936–938

```
937 Вызывает a1.swap (a2)
```

<a id="sym-1712600"></a>

## boost::numeric::ublas::shallow_array_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 945 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::shallow_array_adaptor::begin() const
```

AST · строки 945–947

```
946 Возвращает data_.get ()
```

<a id="sym-1712601"></a>

## boost::numeric::ublas::shallow_array_adaptor::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 949 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::shallow_array_adaptor::cbegin() const
```

AST · строки 949–951

```
950 Возвращает begin ()
```

<a id="sym-1712602"></a>

## boost::numeric::ublas::shallow_array_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 953 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::shallow_array_adaptor::end() const
```

AST · строки 953–955

```
954 Возвращает data_.get () + size_
```

<a id="sym-1712603"></a>

## boost::numeric::ublas::shallow_array_adaptor::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 957 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::shallow_array_adaptor::cend() const
```

AST · строки 957–959

```
958 Возвращает end ()
```

<a id="sym-1712604"></a>

## boost::numeric::ublas::shallow_array_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 964 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::shallow_array_adaptor::begin()
```

AST · строки 964–966

```
965 Возвращает data_.get ()
```

<a id="sym-1712605"></a>

## boost::numeric::ublas::shallow_array_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 968 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::shallow_array_adaptor::end()
```

AST · строки 968–970

```
969 Возвращает data_.get () + size_
```

<a id="sym-1712606"></a>

## boost::numeric::ublas::shallow_array_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 977 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::shallow_array_adaptor::rbegin() const
```

AST · строки 977–979

```
978 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712607"></a>

## boost::numeric::ublas::shallow_array_adaptor::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 981 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::shallow_array_adaptor::crbegin() const
```

AST · строки 981–983

```
982 Возвращает rbegin ()
```

<a id="sym-1712608"></a>

## boost::numeric::ublas::shallow_array_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 985 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::shallow_array_adaptor::rend() const
```

AST · строки 985–987

```
986 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712609"></a>

## boost::numeric::ublas::shallow_array_adaptor::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 989 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::shallow_array_adaptor::crend() const
```

AST · строки 989–991

```
990 Возвращает rend ()
```

<a id="sym-1712610"></a>

## boost::numeric::ublas::shallow_array_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 993 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::shallow_array_adaptor::rbegin()
```

AST · строки 993–995

```
994 Возвращает reverse_iterator (end ())
```

<a id="sym-1712611"></a>

## boost::numeric::ublas::shallow_array_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 997 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::shallow_array_adaptor::rend()
```

AST · строки 997–999

```
998 Возвращает reverse_iterator (begin ())
```

<a id="sym-1712612"></a>

## boost::numeric::ublas::basic_range::basic_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1025 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::basic_range::basic_range()
```

AST · строки 1025–1026

```
1025 Инициализирует — : start_ (0), size_ (0)
1026 Пустое тело функции.
```

<a id="sym-1712613"></a>

## boost::numeric::ublas::basic_range::basic_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1028 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::basic_range::basic_range(size_type start,size_type stop)
```

AST · строки 1028–1031

```
1028 Инициализирует — : start_ (start), size_ (stop - start)
1030 Вызывает BOOST_UBLAS_CHECK (start_ <= stop, bad_index ())
```

<a id="sym-1712614"></a>

## boost::numeric::ublas::basic_range::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1034 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_range::start() const
```

AST · строки 1034–1036

```
1035 Возвращает start_
```

<a id="sym-1712615"></a>

## boost::numeric::ublas::basic_range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1038 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_range::size() const
```

AST · строки 1038–1040

```
1039 Возвращает size_
```

<a id="sym-1712616"></a>

## boost::numeric::ublas::basic_range::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1044 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_range::max_size() const
```

AST · строки 1044–1046

```
1045 Возвращает size_
```

<a id="sym-1712617"></a>

## boost::numeric::ublas::basic_range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1049 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_range::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 1049–1051

```
1050 Возвращает size_ == 0
```

<a id="sym-1712618"></a>

## boost::numeric::ublas::basic_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1055 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::basic_range::operator () (size_type i) const
```

AST · строки 1055–1058

```
1056 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1057 Возвращает start_ + i
```

<a id="sym-1712619"></a>

## boost::numeric::ublas::basic_range::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1062 · function

```
BOOST_UBLAS_INLINE basic_range boost::numeric::ublas::basic_range::compose(const basic_range & r) const
```

AST · строки 1062–1064

```
1063 Возвращает basic_range (start_ + r.start_, start_ + r.start_ + r.size_)
```

<a id="sym-1712620"></a>

## boost::numeric::ublas::basic_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1068 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_range::operator ==(const basic_range & r) const
```

AST · строки 1068–1070

```
1069 Возвращает start_ == r.start_ && size_ == r.size_
```

<a id="sym-1712621"></a>

## boost::numeric::ublas::basic_range::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1072 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_range::operator !=(const basic_range & r) const
```

AST · строки 1072–1074

```
1073 Возвращает ! (*this == r)
```

<a id="sym-1712622"></a>

## boost::numeric::ublas::basic_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1180 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_range::begin() const
```

AST · строки 1180–1182

```
1181 Возвращает const_iterator (*this, start_)
```

<a id="sym-1712623"></a>

## boost::numeric::ublas::basic_range::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1184 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_range::cbegin() const
```

AST · строки 1184–1186

```
1185 Возвращает begin ()
```

<a id="sym-1712624"></a>

## boost::numeric::ublas::basic_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1188 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_range::end() const
```

AST · строки 1188–1190

```
1189 Возвращает const_iterator (*this, start_ + size_)
```

<a id="sym-1712625"></a>

## boost::numeric::ublas::basic_range::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1192 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_range::cend() const
```

AST · строки 1192–1194

```
1193 Возвращает end ()
```

<a id="sym-1712626"></a>

## boost::numeric::ublas::basic_range::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1200 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_range::rbegin() const
```

AST · строки 1200–1202

```
1201 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712627"></a>

## boost::numeric::ublas::basic_range::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1204 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_range::crbegin() const
```

AST · строки 1204–1206

```
1205 Возвращает rbegin ()
```

<a id="sym-1712628"></a>

## boost::numeric::ublas::basic_range::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1208 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_range::rend() const
```

AST · строки 1208–1210

```
1209 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712629"></a>

## boost::numeric::ublas::basic_range::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1212 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_range::crend() const
```

AST · строки 1212–1214

```
1213 Возвращает rend ()
```

<a id="sym-1712630"></a>

## boost::numeric::ublas::basic_range::preprocess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1217 · function

```
BOOST_UBLAS_INLINE basic_range boost::numeric::ublas::basic_range::preprocess(size_type size) const
```

AST · строки 1217–1221

```
1218 Если (this != &all_)
1219   Возвращает *this
1220 Возвращает basic_range (0, size)
```

<a id="sym-1712631"></a>

## boost::numeric::ublas::basic_range::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1224 · function

```
BOOST_UBLAS_INLINE const basic_range & boost::numeric::ublas::basic_range::all()
```

Границы Ctags · строки 1224–1226

```
1225 Возвращает all_
```

<a id="sym-1712632"></a>

## boost::numeric::ublas::basic_slice::basic_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1253 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::basic_slice::basic_slice()
```

AST · строки 1253–1254

```
1253 Инициализирует — : start_ (0), stride_ (0), size_ (0)
1254 Пустое тело функции.
```

<a id="sym-1712633"></a>

## boost::numeric::ublas::basic_slice::basic_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1256 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::basic_slice::basic_slice(size_type start,difference_type stride,size_type size)
```

AST · строки 1256–1257

```
1256 Инициализирует — : start_ (start), stride_ (stride), size_ (size)
1257 Пустое тело функции.
```

<a id="sym-1712634"></a>

## boost::numeric::ublas::basic_slice::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1260 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_slice::start() const
```

AST · строки 1260–1262

```
1261 Возвращает start_
```

<a id="sym-1712635"></a>

## boost::numeric::ublas::basic_slice::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1264 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::basic_slice::stride() const
```

AST · строки 1264–1266

```
1265 Возвращает stride_
```

<a id="sym-1712636"></a>

## boost::numeric::ublas::basic_slice::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1268 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_slice::size() const
```

AST · строки 1268–1270

```
1269 Возвращает size_
```

<a id="sym-1712637"></a>

## boost::numeric::ublas::basic_slice::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1274 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::basic_slice::max_size() const
```

AST · строки 1274–1276

```
1275 Возвращает size_
```

<a id="sym-1712638"></a>

## boost::numeric::ublas::basic_slice::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1279 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_slice::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 1279–1281

```
1280 Возвращает size_ == 0
```

<a id="sym-1712639"></a>

## boost::numeric::ublas::basic_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1285 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::basic_slice::operator () (size_type i) const
```

AST · строки 1285–1289

```
1286 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1287 Вызывает BOOST_UBLAS_CHECK (stride_ >= 0 || start_ >= i * -stride_, bad_index ())
1288 Возвращает start_ + i * stride_
```

<a id="sym-1712640"></a>

## boost::numeric::ublas::basic_slice::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1293 · function

```
BOOST_UBLAS_INLINE basic_slice boost::numeric::ublas::basic_slice::compose(const basic_range<size_type,difference_type> & r) const
```

AST · строки 1293–1296

```
1294 Вызывает BOOST_UBLAS_CHECK (stride_ >=0 || start_ >= -stride_ * r.start(), bad_index ())
1295 Возвращает basic_slice (start_ + stride_ * r.start (), stride_, r.size ())
```

<a id="sym-1712641"></a>

## boost::numeric::ublas::basic_slice::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1298 · function

```
BOOST_UBLAS_INLINE basic_slice boost::numeric::ublas::basic_slice::compose(const basic_slice & s) const
```

AST · строки 1298–1301

```
1299 Вызывает BOOST_UBLAS_CHECK (stride_ >=0 || start_ >= -stride_ * s.start_, bad_index ())
1300 Возвращает basic_slice (start_ + stride_ * s.start_, stride_ * s.stride_, s.size_)
```

<a id="sym-1712642"></a>

## boost::numeric::ublas::basic_slice::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1305 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_slice::operator ==(const basic_slice & s) const
```

AST · строки 1305–1307

```
1306 Возвращает start_ == s.start_ && stride_ == s.stride_ && size_ == s.size_
```

<a id="sym-1712643"></a>

## boost::numeric::ublas::basic_slice::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1309 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::basic_slice::operator !=(const basic_slice & s) const
```

AST · строки 1309–1311

```
1310 Возвращает ! (*this == s)
```

<a id="sym-1712644"></a>

## boost::numeric::ublas::basic_slice::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1415 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_slice::begin() const
```

AST · строки 1415–1417

```
1416 Возвращает const_iterator (*this, 0)
```

<a id="sym-1712645"></a>

## boost::numeric::ublas::basic_slice::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1419 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_slice::cbegin() const
```

AST · строки 1419–1421

```
1420 Возвращает begin ()
```

<a id="sym-1712646"></a>

## boost::numeric::ublas::basic_slice::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1423 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_slice::end() const
```

AST · строки 1423–1425

```
1424 Возвращает const_iterator (*this, size_)
```

<a id="sym-1712647"></a>

## boost::numeric::ublas::basic_slice::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1427 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::basic_slice::cend() const
```

AST · строки 1427–1429

```
1428 Возвращает end ()
```

<a id="sym-1712648"></a>

## boost::numeric::ublas::basic_slice::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1435 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_slice::rbegin() const
```

AST · строки 1435–1437

```
1436 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712649"></a>

## boost::numeric::ublas::basic_slice::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1439 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_slice::crbegin() const
```

AST · строки 1439–1441

```
1440 Возвращает rbegin ()
```

<a id="sym-1712650"></a>

## boost::numeric::ublas::basic_slice::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1443 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_slice::rend() const
```

AST · строки 1443–1445

```
1444 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712651"></a>

## boost::numeric::ublas::basic_slice::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1447 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::basic_slice::crend() const
```

AST · строки 1447–1449

```
1448 Возвращает rend ()
```

<a id="sym-1712652"></a>

## boost::numeric::ublas::basic_slice::preprocess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1452 · function

```
BOOST_UBLAS_INLINE basic_slice boost::numeric::ublas::basic_slice::preprocess(size_type size) const
```

AST · строки 1452–1456

```
1453 Если (this != &all_)
1454   Возвращает *this
1455 Возвращает basic_slice (0, 1, size)
```

<a id="sym-1712653"></a>

## boost::numeric::ublas::basic_slice::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1459 · function

```
BOOST_UBLAS_INLINE const basic_slice & boost::numeric::ublas::basic_slice::all()
```

Границы Ctags · строки 1459–1461

```
1460 Возвращает all_
```

<a id="sym-1712654"></a>

## boost::numeric::ublas::indirect_array::indirect_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1491 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indirect_array::indirect_array()
```

AST · строки 1491–1492

```
1491 Инициализирует — : size_ (), data_ ()
1492 Пустое тело функции.
```

<a id="sym-1712655"></a>

## boost::numeric::ublas::indirect_array::indirect_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1494 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indirect_array::indirect_array(size_type size)
```

AST · строки 1494–1495

```
1494 Инициализирует — : size_ (size), data_ (size)
1495 Пустое тело функции.
```

<a id="sym-1712656"></a>

## boost::numeric::ublas::indirect_array::indirect_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1497 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indirect_array::indirect_array(size_type size,const array_type & data)
```

AST · строки 1497–1498

```
1497 Инициализирует — : size_ (size), data_ (data)
1498 Пустое тело функции.
```

<a id="sym-1712657"></a>

## boost::numeric::ublas::indirect_array::indirect_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1500 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::indirect_array::indirect_array(pointer start,pointer stop)
```

AST · строки 1500–1503

```
1500 Инициализирует — : size_ (stop - start), data_ (stop - start)
1502 Вызывает std::copy (start, stop, data_.begin ())
```

<a id="sym-1712658"></a>

## boost::numeric::ublas::indirect_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1506 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indirect_array::size() const
```

AST · строки 1506–1508

```
1507 Возвращает size_
```

<a id="sym-1712659"></a>

## boost::numeric::ublas::indirect_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1510 · function

```
BOOST_UBLAS_INLINE const_array_type boost::numeric::ublas::indirect_array::data() const
```

AST · строки 1510–1512

```
1511 Возвращает data_
```

<a id="sym-1712660"></a>

## boost::numeric::ublas::indirect_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1514 · function

```
BOOST_UBLAS_INLINE array_type boost::numeric::ublas::indirect_array::data()
```

AST · строки 1514–1516

```
1515 Возвращает data_
```

<a id="sym-1712661"></a>

## boost::numeric::ublas::indirect_array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1520 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::indirect_array::max_size() const
```

AST · строки 1520–1522

```
1521 Возвращает size_
```

<a id="sym-1712662"></a>

## boost::numeric::ublas::indirect_array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1525 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indirect_array::empty() const
```

AST · строки 1525–1527

```
1526 Возвращает data_.size () == 0
```

<a id="sym-1712663"></a>

## boost::numeric::ublas::indirect_array::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1531 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::indirect_array::operator () (size_type i) const
```

AST · строки 1531–1534

```
1532 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1533 Возвращает data_ [i]
```

<a id="sym-1712664"></a>

## boost::numeric::ublas::indirect_array::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1536 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indirect_array::operator () (size_type i)
```

AST · строки 1536–1539

```
1537 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1538 Возвращает data_ [i]
```

<a id="sym-1712665"></a>

## boost::numeric::ublas::indirect_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1542 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::indirect_array::operator [] (size_type i) const
```

AST · строки 1542–1544

```
1543 Возвращает (*this) (i)
```

<a id="sym-1712666"></a>

## boost::numeric::ublas::indirect_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1546 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::indirect_array::operator [] (size_type i)
```

AST · строки 1546–1548

```
1547 Возвращает (*this) (i)
```

<a id="sym-1712667"></a>

## boost::numeric::ublas::indirect_array::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1552 · function

```
BOOST_UBLAS_INLINE indirect_array boost::numeric::ublas::indirect_array::compose(const basic_range<size_type,difference_type> & r) const
```

AST · строки 1552–1558

```
1553 Вызывает BOOST_UBLAS_CHECK (r.start () + r.size () <= size_, bad_size ())
1554 Объявляет — array_type data (r.size ());
1555 Цикл — for (size_type i = 0; i < r.size (); ++ i)
1556   Записывает в data [i] значение data_ [r.start () + i]
1557 Возвращает indirect_array (r.size (), data)
```

<a id="sym-1712668"></a>

## boost::numeric::ublas::indirect_array::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1560 · function

```
BOOST_UBLAS_INLINE indirect_array boost::numeric::ublas::indirect_array::compose(const basic_slice<size_type,difference_type> & s) const
```

AST · строки 1560–1566

```
1561 Вызывает BOOST_UBLAS_CHECK (s.start () + s.stride () * (s.size () - (s.size () > 0)) <= size (), bad_size ())
1562 Объявляет — array_type data (s.size ());
1563 Цикл — for (size_type i = 0; i < s.size (); ++ i)
1564   Записывает в data [i] значение data_ [s.start () + s.stride () * i]
1565 Возвращает indirect_array (s.size (), data)
```

<a id="sym-1712669"></a>

## boost::numeric::ublas::indirect_array::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1568 · function

```
BOOST_UBLAS_INLINE indirect_array boost::numeric::ublas::indirect_array::compose(const indirect_array & ia) const
```

AST · строки 1568–1575

```
1569 Объявляет — array_type data (ia.size_);
1570 Цикл — for (size_type i = 0; i < ia.size_; ++ i)
1571   Вызывает BOOST_UBLAS_CHECK (ia.data_ [i] <= size_, bad_size ())
1572   Записывает в data [i] значение data_ [ia.data_ [i]]
1574 Возвращает indirect_array (ia.size_, data)
```

<a id="sym-1712670"></a>

## boost::numeric::ublas::indirect_array::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1580 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indirect_array::operator ==(const indirect_array<OA> & ia) const
```

AST · строки 1580–1587

```
1581 Если (size_ != ia.size_)
1582   Возвращает false
1583 Цикл — for (size_type i = 0; i < BOOST_UBLAS_SAME (size_, ia.size_); ++ i)
1584   Если (data_ [i] != ia.data_ [i])
1585     Возвращает false
1586 Возвращает true
```

<a id="sym-1712671"></a>

## boost::numeric::ublas::indirect_array::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1590 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::indirect_array::operator !=(const indirect_array<OA> & ia) const
```

AST · строки 1590–1592

```
1591 Возвращает ! (*this == ia)
```

<a id="sym-1712672"></a>

## boost::numeric::ublas::indirect_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1691 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::indirect_array::begin() const
```

AST · строки 1691–1693

```
1692 Возвращает const_iterator (*this, 0)
```

<a id="sym-1712673"></a>

## boost::numeric::ublas::indirect_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1695 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::indirect_array::cbegin() const
```

AST · строки 1695–1697

```
1696 Возвращает begin ()
```

<a id="sym-1712674"></a>

## boost::numeric::ublas::indirect_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1699 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::indirect_array::end() const
```

AST · строки 1699–1701

```
1700 Возвращает const_iterator (*this, size_)
```

<a id="sym-1712675"></a>

## boost::numeric::ublas::indirect_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1703 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::indirect_array::cend() const
```

AST · строки 1703–1705

```
1704 Возвращает end ()
```

<a id="sym-1712676"></a>

## boost::numeric::ublas::indirect_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1711 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::indirect_array::rbegin() const
```

AST · строки 1711–1713

```
1712 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712677"></a>

## boost::numeric::ublas::indirect_array::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1715 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::indirect_array::crbegin() const
```

AST · строки 1715–1717

```
1716 Возвращает rbegin ()
```

<a id="sym-1712678"></a>

## boost::numeric::ublas::indirect_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1719 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::indirect_array::rend() const
```

AST · строки 1719–1721

```
1720 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712679"></a>

## boost::numeric::ublas::indirect_array::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1723 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::indirect_array::crend() const
```

AST · строки 1723–1725

```
1724 Возвращает rend ()
```

<a id="sym-1712680"></a>

## boost::numeric::ublas::indirect_array::preprocess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1728 · function

```
BOOST_UBLAS_INLINE indirect_array boost::numeric::ublas::indirect_array::preprocess(size_type size) const
```

AST · строки 1728–1735

```
1729 Если (this != &all_)
1730   Возвращает *this
1731 Объявляет — indirect_array ia (size);
1732 Цикл — for (size_type i = 0; i < size; ++ i)
1733   Записывает в ia (i) значение i
1734 Возвращает ia
```

<a id="sym-1712681"></a>

## boost::numeric::ublas::indirect_array::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1738 · function

```
BOOST_UBLAS_INLINE const indirect_array & boost::numeric::ublas::indirect_array::all()
```

Границы Ctags · строки 1738–1740

```
1739 Возвращает all_
```

<a id="sym-1712682"></a>

## boost::numeric::ublas::index_pair::index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1765 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_pair::index_pair(V & v,size_type i)
```

AST · строки 1765–1768

```
1765 Инициализирует — : container_reference<V>(v), i_(i), v1_(v.data1_[i]), v2_(v.data2_[i]), dirty_(false), is_copy_(false)
1768 Пустое тело функции.
```

<a id="sym-1712683"></a>

## boost::numeric::ublas::index_pair::index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1770 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_pair::index_pair(const self_type & rhs)
```

AST · строки 1770–1773

```
1770 Инициализирует — : container_reference<V>(rhs()), i_(0), v1_(rhs.v1_), v2_(rhs.v2_), dirty_(false), is_copy_(true)
1773 Пустое тело функции.
```

<a id="sym-1712684"></a>

## boost::numeric::ublas::index_pair::~index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1775 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_pair::~index_pair()
```

AST · строки 1775–1780

```
1776 Если (dirty_ && (!is_copy_) )
1777   Записывает в (*this)().data1_[i_] значение v1_
1778   Записывает в (*this)().data2_[i_] значение v2_
```

<a id="sym-1712685"></a>

## boost::numeric::ublas::index_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1783 · function

```
BOOST_UBLAS_INLINE self_type & boost::numeric::ublas::index_pair::operator =(const self_type & rhs)
```

Границы Ctags · строки 1783–1788

```
1784 Записывает в v1_ значение rhs.v1_
1785 Записывает в v2_ значение rhs.v2_
1786 Записывает в dirty_ значение true
1787 Возвращает *this
```

<a id="sym-1712686"></a>

## boost::numeric::ublas::index_pair::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1791 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::index_pair::swap(self_type & rhs)
```

AST · строки 1791–1795

```
1792 Объявляет — self_type tmp(rhs);
1793 Записывает в rhs значение *this
1794 Записывает в *this значение tmp
```

<a id="sym-1712687"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1798 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(self_type & lhs,self_type & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1800

```
1799 Вызывает lhs.swap(rhs)
```

<a id="sym-1712688"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1802 · function

```
void boost::numeric::ublas::swap(self_type lhs,self_type rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1802–1804

```
1803 Вызывает lhs.swap(rhs)
```

<a id="sym-1712689"></a>

## boost::numeric::ublas::index_pair::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1808 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_pair::equal(const self_type & rhs) const
```

AST · строки 1808–1810

```
1809 Возвращает (v1_ == rhs.v1_)
```

<a id="sym-1712690"></a>

## boost::numeric::ublas::index_pair::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1812 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_pair::less(const self_type & rhs) const
```

AST · строки 1812–1814

```
1813 Возвращает (v1_ < rhs.v1_)
```

<a id="sym-1712691"></a>

## boost::numeric::ublas::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1816 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator ==(const self_type & lhs,const self_type & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1816–1818

```
1817 Возвращает lhs.equal(rhs)
```

<a id="sym-1712692"></a>

## boost::numeric::ublas::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1820 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator !=(const self_type & lhs,const self_type & rhs)
```

AST · строки 1820–1822

```
1821 Возвращает !lhs.equal(rhs)
```

<a id="sym-1712693"></a>

## boost::numeric::ublas::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1824 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator <(const self_type & lhs,const self_type & rhs)
```

Возвращает результат lhs.less с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1826

```
1825 Возвращает lhs.less(rhs)
```

<a id="sym-1712694"></a>

## boost::numeric::ublas::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1828 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator >=(const self_type & lhs,const self_type & rhs)
```

AST · строки 1828–1830

```
1829 Возвращает !lhs.less(rhs)
```

<a id="sym-1712695"></a>

## boost::numeric::ublas::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1832 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator >(const self_type & lhs,const self_type & rhs)
```

Возвращает результат rhs.less с аргументами lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1832–1834

```
1833 Возвращает rhs.less(lhs)
```

<a id="sym-1712696"></a>

## boost::numeric::ublas::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1836 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator <=(const self_type & lhs,const self_type & rhs)
```

AST · строки 1836–1838

```
1837 Возвращает !rhs.less(lhs)
```

<a id="sym-1712697"></a>

## boost::numeric::ublas::index_pair_array::index_pair_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1865 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_pair_array::index_pair_array(size_type size,V1 & data1,V2 & data2)
```

AST · строки 1865–1866

```
1865 Инициализирует — : size_(size),data1_(data1),data2_(data2)
1866 Пустое тело функции.
```

<a id="sym-1712698"></a>

## boost::numeric::ublas::index_pair_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1869 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::index_pair_array::size() const
```

AST · строки 1869–1871

```
1870 Возвращает size_
```

<a id="sym-1712699"></a>

## boost::numeric::ublas::index_pair_array::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1874 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::index_pair_array::operator () (size_type i) const
```

AST · строки 1874–1876

```
1875 Возвращает value_type((*this), i)
```

<a id="sym-1712700"></a>

## boost::numeric::ublas::index_pair_array::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1878 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::index_pair_array::operator () (size_type i)
```

AST · строки 1878–1880

```
1879 Возвращает value_type((*this), i)
```

<a id="sym-1712701"></a>

## boost::numeric::ublas::index_pair_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1886 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::index_pair_array::begin()
```

AST · строки 1886–1888

```
1887 Возвращает iterator( (*this), 0)
```

<a id="sym-1712702"></a>

## boost::numeric::ublas::index_pair_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1890 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::index_pair_array::end()
```

AST · строки 1890–1892

```
1891 Возвращает iterator( (*this), size())
```

<a id="sym-1712703"></a>

## boost::numeric::ublas::index_pair_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1895 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_pair_array::begin() const
```

AST · строки 1895–1897

```
1896 Возвращает const_iterator( (*this), 0)
```

<a id="sym-1712704"></a>

## boost::numeric::ublas::index_pair_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1899 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_pair_array::cbegin() const
```

AST · строки 1899–1901

```
1900 Возвращает begin ()
```

<a id="sym-1712705"></a>

## boost::numeric::ublas::index_pair_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1903 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_pair_array::end() const
```

AST · строки 1903–1905

```
1904 Возвращает const_iterator( (*this), size())
```

<a id="sym-1712706"></a>

## boost::numeric::ublas::index_pair_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1907 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_pair_array::cend() const
```

AST · строки 1907–1909

```
1908 Возвращает end ()
```

<a id="sym-1712707"></a>

## boost::numeric::ublas::index_pair_array::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1913 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_pair_array::equal(size_type i1,size_type i2) const
```

AST · строки 1913–1915

```
1914 Возвращает data1_[i1] == data1_[i2]
```

<a id="sym-1712708"></a>

## boost::numeric::ublas::index_pair_array::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1917 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_pair_array::less(size_type i1,size_type i2) const
```

AST · строки 1917–1919

```
1918 Возвращает data1_[i1] < data1_[i2]
```

<a id="sym-1712709"></a>

## boost::numeric::ublas::iter_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1923 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::iter_swap(const iterator & lhs,const iterator & rhs)
```

AST · строки 1923–1928

```
1924 Объявляет — const size_type i1 = lhs.index();
1925 Объявляет — const size_type i2 = rhs.index();
1926 Вызывает std::swap(lhs().data1_[i1], rhs().data1_[i2])
1927 Вызывает std::swap(lhs().data2_[i1], rhs().data2_[i2])
```

<a id="sym-1712710"></a>

## boost::numeric::ublas::index_triple::index_triple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1948 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_triple::index_triple(M & m,size_type i)
```

AST · строки 1948–1951

```
1948 Инициализирует — : container_reference<M>(m), i_(i), v1_(m.data1_[i]), v2_(m.data2_[i]), v3_(m.data3_[i]), dirty_(false), is_copy_(false)
1951 Пустое тело функции.
```

<a id="sym-1712711"></a>

## boost::numeric::ublas::index_triple::index_triple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1953 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_triple::index_triple(const self_type & rhs)
```

AST · строки 1953–1956

```
1953 Инициализирует — : container_reference<M>(rhs()), i_(0), v1_(rhs.v1_), v2_(rhs.v2_), v3_(rhs.v3_), dirty_(false), is_copy_(true)
1956 Пустое тело функции.
```

<a id="sym-1712712"></a>

## boost::numeric::ublas::index_triple::~index_triple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1958 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_triple::~index_triple()
```

AST · строки 1958–1964

```
1959 Если (dirty_ && (!is_copy_) )
1960   Записывает в (*this)().data1_[i_] значение v1_
1961   Записывает в (*this)().data2_[i_] значение v2_
1962   Записывает в (*this)().data3_[i_] значение v3_
```

<a id="sym-1712713"></a>

## boost::numeric::ublas::index_triple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1967 · function

```
BOOST_UBLAS_INLINE self_type & boost::numeric::ublas::index_triple::operator =(const self_type & rhs)
```

Границы Ctags · строки 1967–1973

```
1968 Записывает в v1_ значение rhs.v1_
1969 Записывает в v2_ значение rhs.v2_
1970 Записывает в v3_ значение rhs.v3_
1971 Записывает в dirty_ значение true
1972 Возвращает *this
```

<a id="sym-1712714"></a>

## boost::numeric::ublas::index_triple::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1976 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::index_triple::swap(self_type & rhs)
```

AST · строки 1976–1980

```
1977 Объявляет — self_type tmp(rhs);
1978 Записывает в rhs значение *this
1979 Записывает в *this значение tmp
```

<a id="sym-1712715"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1983 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(self_type & lhs,self_type & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1983–1985

```
1984 Вызывает lhs.swap(rhs)
```

<a id="sym-1712716"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1987 · function

```
void boost::numeric::ublas::swap(self_type lhs,self_type rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1987–1989

```
1988 Вызывает lhs.swap(rhs)
```

<a id="sym-1712717"></a>

## boost::numeric::ublas::index_triple::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1992 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_triple::equal(const self_type & rhs) const
```

AST · строки 1992–1994

```
1993 Возвращает ((v1_ == rhs.v1_) && (v2_ == rhs.v2_))
```

<a id="sym-1712718"></a>

## boost::numeric::ublas::index_triple::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 1996 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_triple::less(const self_type & rhs) const
```

AST · строки 1996–1999

```
1997 Возвращает ((v1_ < rhs.v1_) || (v1_ == rhs.v1_ && v2_ < rhs.v2_))
```

<a id="sym-1712719"></a>

## boost::numeric::ublas::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2001 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator ==(const self_type & lhs,const self_type & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2001–2003

```
2002 Возвращает lhs.equal(rhs)
```

<a id="sym-1712720"></a>

## boost::numeric::ublas::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2005 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator !=(const self_type & lhs,const self_type & rhs)
```

AST · строки 2005–2007

```
2006 Возвращает !lhs.equal(rhs)
```

<a id="sym-1712721"></a>

## boost::numeric::ublas::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2009 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator <(const self_type & lhs,const self_type & rhs)
```

Возвращает результат lhs.less с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2009–2011

```
2010 Возвращает lhs.less(rhs)
```

<a id="sym-1712722"></a>

## boost::numeric::ublas::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2013 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator >=(const self_type & lhs,const self_type & rhs)
```

AST · строки 2013–2015

```
2014 Возвращает !lhs.less(rhs)
```

<a id="sym-1712723"></a>

## boost::numeric::ublas::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2017 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator >(const self_type & lhs,const self_type & rhs)
```

Возвращает результат rhs.less с аргументами lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2017–2019

```
2018 Возвращает rhs.less(lhs)
```

<a id="sym-1712724"></a>

## boost::numeric::ublas::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2021 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::operator <=(const self_type & lhs,const self_type & rhs)
```

AST · строки 2021–2023

```
2022 Возвращает !rhs.less(lhs)
```

<a id="sym-1712725"></a>

## boost::numeric::ublas::index_triple_array::index_triple_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2052 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::index_triple_array::index_triple_array(size_type size,V1 & data1,V2 & data2,V3 & data3)
```

AST · строки 2052–2053

```
2052 Инициализирует — : size_(size),data1_(data1),data2_(data2),data3_(data3)
2053 Пустое тело функции.
```

<a id="sym-1712726"></a>

## boost::numeric::ublas::index_triple_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2056 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::index_triple_array::size() const
```

AST · строки 2056–2058

```
2057 Возвращает size_
```

<a id="sym-1712727"></a>

## boost::numeric::ublas::index_triple_array::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2061 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::index_triple_array::operator () (size_type i) const
```

AST · строки 2061–2063

```
2062 Возвращает value_type((*this), i)
```

<a id="sym-1712728"></a>

## boost::numeric::ublas::index_triple_array::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2065 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::index_triple_array::operator () (size_type i)
```

AST · строки 2065–2067

```
2066 Возвращает value_type((*this), i)
```

<a id="sym-1712729"></a>

## boost::numeric::ublas::index_triple_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2073 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::index_triple_array::begin()
```

AST · строки 2073–2075

```
2074 Возвращает iterator( (*this), 0)
```

<a id="sym-1712730"></a>

## boost::numeric::ublas::index_triple_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2077 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::index_triple_array::end()
```

AST · строки 2077–2079

```
2078 Возвращает iterator( (*this), size())
```

<a id="sym-1712731"></a>

## boost::numeric::ublas::index_triple_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2082 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_triple_array::begin() const
```

AST · строки 2082–2084

```
2083 Возвращает const_iterator( (*this), 0)
```

<a id="sym-1712732"></a>

## boost::numeric::ublas::index_triple_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2086 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_triple_array::cbegin() const
```

AST · строки 2086–2088

```
2087 Возвращает begin ()
```

<a id="sym-1712733"></a>

## boost::numeric::ublas::index_triple_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2090 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_triple_array::end() const
```

AST · строки 2090–2092

```
2091 Возвращает const_iterator( (*this), size())
```

<a id="sym-1712734"></a>

## boost::numeric::ublas::index_triple_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2094 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::index_triple_array::cend() const
```

AST · строки 2094–2096

```
2095 Возвращает end ()
```

<a id="sym-1712735"></a>

## boost::numeric::ublas::index_triple_array::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2100 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_triple_array::equal(size_type i1,size_type i2) const
```

AST · строки 2100–2102

```
2101 Возвращает ((data1_[i1] == data1_[i2]) && (data2_[i1] == data2_[i2]))
```

<a id="sym-1712736"></a>

## boost::numeric::ublas::index_triple_array::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2104 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::index_triple_array::less(size_type i1,size_type i2) const
```

AST · строки 2104–2107

```
2105 Возвращает ((data1_[i1] < data1_[i2]) || (data1_[i1] == data1_[i2] && data2_[i1] < data2_[i2]))
```

<a id="sym-1712737"></a>

## boost::numeric::ublas::iter_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage.hpp, строка 2111 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::iter_swap(const iterator & lhs,const iterator & rhs)
```

AST · строки 2111–2117

```
2112 Объявляет — const size_type i1 = lhs.index();
2113 Объявляет — const size_type i2 = rhs.index();
2114 Вызывает std::swap(lhs().data1_[i1], rhs().data1_[i2])
2115 Вызывает std::swap(lhs().data2_[i1], rhs().data2_[i2])
2116 Вызывает std::swap(lhs().data3_[i1], rhs().data3_[i2])
```

<a id="sym-1712738"></a>

## boost::numeric::ublas::detail::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 32 · function

```
BOOST_UBLAS_INLINE I boost::numeric::ublas::detail::lower_bound(const I & begin,const I & end,const T & t,C compare)
```

AST · строки 32–39

```
34 Если (begin == end || ! compare (*begin, t))
35   Возвращает begin
36 Если (compare (*(end - 1), t))
37   Возвращает end
38 Возвращает std::lower_bound (begin, end, t, compare)
```

<a id="sym-1712739"></a>

## boost::numeric::ublas::detail::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 42 · function

```
BOOST_UBLAS_INLINE I boost::numeric::ublas::detail::upper_bound(const I & begin,const I & end,const T & t,C compare)
```

AST · строки 42–49

```
43 Если (begin == end || compare (t, *begin))
44   Возвращает begin
46 Если (! compare (t, *(end - 1)))
47   Возвращает end
48 Возвращает std::upper_bound (begin, end, t, compare)
```

<a id="sym-1712740"></a>

## boost::numeric::ublas::detail::less_pair::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 54 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::less_pair::operator () (const P & p1,const P & p2)
```

Результат определяет оператор < для левого операнда p1.first и правого операнда p2.first.

AST · строки 54–56

```
55 Возвращает p1.first < p2.first
```

<a id="sym-1712741"></a>

## boost::numeric::ublas::detail::less_triple::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 61 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::detail::less_triple::operator () (const T & t1,const T & t2)
```

AST · строки 61–64

```
62 Возвращает t1.first.first < t2.first.first || (t1.first.first == t2.first.first && t1.first.second < t2.first.second)
```

<a id="sym-1712742"></a>

## boost::numeric::ublas::sparse_storage_element::sparse_storage_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 85 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_storage_element::sparse_storage_element(array_type & a,pointer it)
```

AST · строки 85–86

```
85 Инициализирует — : container_reference<array_type> (a), it_ (it), i_ (it->first), d_ (it->second), dirty_ (false)
86 Пустое тело функции.
```

<a id="sym-1712743"></a>

## boost::numeric::ublas::sparse_storage_element::sparse_storage_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_storage_element::sparse_storage_element(array_type & a,index_type i)
```

AST · строки 88–94

```
88 Инициализирует — : container_reference<array_type> (a), it_ (), i_ (i), d_ (), dirty_ (false)
90 Объявляет — pointer it = (*this) ().find (i_);
91 Если (it == (*this) ().end ())
92   Записывает в it значение (*this) ().insert ((*this) ().end (), value_type (i_, d_))
93 Записывает в d_ значение it->second
```

<a id="sym-1712744"></a>

## boost::numeric::ublas::sparse_storage_element::~sparse_storage_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 96 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_storage_element::~sparse_storage_element()
```

AST · строки 96–103

```
97 Если (dirty_)
98   Если (! it_)
99     Записывает в it_ значение (*this) ().find (i_)
100   Вызывает BOOST_UBLAS_CHECK (it_ != (*this) ().end (), internal_logic ())
101   Записывает в it_->second значение d_
```

<a id="sym-1712745"></a>

## boost::numeric::ublas::sparse_storage_element::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 108 · function

```
BOOST_UBLAS_INLINE typename data_value_type::data_const_reference boost::numeric::ublas::sparse_storage_element::operator [] (index_type i) const
```

AST · строки 108–110

```
109 Возвращает d_ [i]
```

<a id="sym-1712746"></a>

## boost::numeric::ublas::sparse_storage_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 114 · function

```
BOOST_UBLAS_INLINE sparse_storage_element & boost::numeric::ublas::sparse_storage_element::operator =(const sparse_storage_element & p)
```

Границы Ctags · строки 114–119

```
116 Записывает в d_ значение p.d_
117 Записывает в dirty_ значение true
118 Возвращает *this
```

<a id="sym-1712747"></a>

## boost::numeric::ublas::sparse_storage_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 122 · function

```
BOOST_UBLAS_INLINE sparse_storage_element & boost::numeric::ublas::sparse_storage_element::operator =(const D & d)
```

Границы Ctags · строки 122–126

```
123 Записывает в d_ значение d
124 Записывает в dirty_ значение true
125 Возвращает *this
```

<a id="sym-1712748"></a>

## boost::numeric::ublas::sparse_storage_element::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 129 · function

```
BOOST_UBLAS_INLINE sparse_storage_element & boost::numeric::ublas::sparse_storage_element::operator +=(const D & d)
```

Границы Ctags · строки 129–133

```
130 Обновляет d_ операцией += с d
131 Записывает в dirty_ значение true
132 Возвращает *this
```

<a id="sym-1712749"></a>

## boost::numeric::ublas::sparse_storage_element::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 136 · function

```
BOOST_UBLAS_INLINE sparse_storage_element & boost::numeric::ublas::sparse_storage_element::operator -=(const D & d)
```

Границы Ctags · строки 136–140

```
137 Обновляет d_ операцией -= с d
138 Записывает в dirty_ значение true
139 Возвращает *this
```

<a id="sym-1712750"></a>

## boost::numeric::ublas::sparse_storage_element::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 143 · function

```
BOOST_UBLAS_INLINE sparse_storage_element & boost::numeric::ublas::sparse_storage_element::operator *=(const D & d)
```

Границы Ctags · строки 143–147

```
144 Обновляет d_ операцией *= с d
145 Записывает в dirty_ значение true
146 Возвращает *this
```

<a id="sym-1712751"></a>

## boost::numeric::ublas::sparse_storage_element::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 150 · function

```
BOOST_UBLAS_INLINE sparse_storage_element & boost::numeric::ublas::sparse_storage_element::operator /=(const D & d)
```

Границы Ctags · строки 150–154

```
151 Обновляет d_ операцией /= с d
152 Записывает в dirty_ значение true
153 Возвращает *this
```

<a id="sym-1712752"></a>

## boost::numeric::ublas::sparse_storage_element::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 159 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::sparse_storage_element::operator ==(const D & d) const
```

Результат определяет оператор == для левого операнда d_ и правого операнда d.

AST · строки 159–161

```
160 Возвращает d_ == d
```

<a id="sym-1712753"></a>

## boost::numeric::ublas::sparse_storage_element::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 164 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::sparse_storage_element::operator !=(const D & d) const
```

Результат определяет оператор != для левого операнда d_ и правого операнда d.

AST · строки 164–166

```
165 Возвращает d_ != d
```

<a id="sym-1712754"></a>

## boost::numeric::ublas::sparse_storage_element::operator data_const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 170 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_storage_element::operator data_const_reference() const
```

Границы Ctags · строки 170–172

```
171 Возвращает d_
```

<a id="sym-1712755"></a>

## boost::numeric::ublas::sparse_storage_element::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 176 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::sparse_storage_element::swap(sparse_storage_element p)
```

AST · строки 176–182

```
177 Если (this != &p)
178   Записывает в dirty_ значение true
179   Записывает в p.dirty_ значение true
180   Вызывает std::swap (d_, p.d_)
```

<a id="sym-1712756"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 184 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(sparse_storage_element p1,sparse_storage_element p2)
```

AST · строки 184–186

```
185 Вызывает p1.swap (p2)
```

<a id="sym-1712757"></a>

## boost::numeric::ublas::map_std::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 203 · function

```
void boost::numeric::ublas::map_std::serialize(Archive & ar,const unsigned int)
```

AST · строки 203–205

```
204 Операция — ar & serialization::make_nvp("base", boost::serialization::base_object< std::map<I, T, std::less<I>, ALLOC> >(*this))
```

<a id="sym-1712758"></a>

## boost::numeric::ublas::map_array::map_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 239 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::map_array::map_array(const ALLOC & a=ALLOC ())
```

AST · строки 239–242

```
239 Инициализирует — : alloc_(a), capacity_ (0), size_ (0)
241 Записывает в data_ значение 0
```

<a id="sym-1712759"></a>

## boost::numeric::ublas::map_array::map_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::map_array::map_array(const map_array & c)
```

AST · строки 244–253

```
244 Инициализирует — : alloc_ (c.alloc_), capacity_ (c.size_), size_ (c.size_)
246 Если (capacity_)
247   Записывает в data_ значение alloc_.allocate (capacity_)
248   Вызывает std::uninitialized_copy (data_, data_ + capacity_, c.data_)
251 Иначе
252   Записывает в data_ значение 0
```

<a id="sym-1712760"></a>

## boost::numeric::ublas::map_array::~map_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 255 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::map_array::~map_array()
```

AST · строки 255–260

```
256 Если (capacity_)
257   Вызывает std::for_each (data_, data_ + capacity_, static_destroy)
258   Вызывает alloc_.deallocate (data_, capacity_)
```

<a id="sym-1712761"></a>

## boost::numeric::ublas::map_array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 265 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::map_array::resize(size_type size)
```

AST · строки 265–283

```
266 Вызывает BOOST_UBLAS_CHECK (size_ <= capacity_, internal_logic ())
267 Если (size > capacity_)
268   Объявляет — const size_type capacity = size << 1;
269   Вызывает BOOST_UBLAS_CHECK (capacity, internal_logic ())
270   Объявляет — pointer data = alloc_.allocate (capacity);
271   Вызывает std::uninitialized_copy (data_, data_ + (std::min) (size, size_), data)
272   Вызывает std::uninitialized_fill (data + (std::min) (size, size_), data + capacity, value_type ())
274   Если (capacity_)
275     Вызывает std::for_each (data_, data_ + capacity_, static_destroy)
276     Вызывает alloc_.deallocate (data_, capacity_)
278   Записывает в capacity_ значение capacity
279   Записывает в data_ значение data
281 Записывает в size_ значение size
282 Вызывает BOOST_UBLAS_CHECK (size_ <= capacity_, internal_logic ())
```

<a id="sym-1712762"></a>

## boost::numeric::ublas::map_array::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 288 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::map_array::reserve(size_type capacity)
```

AST · строки 288–308

```
289 Вызывает BOOST_UBLAS_CHECK (size_ <= capacity_, internal_logic ())
291 Вызывает BOOST_UBLAS_CHECK (capacity >= size_, bad_size ())
292 Объявляет — pointer data;
293 Если (capacity)
294   Записывает в data значение alloc_.allocate (capacity)
295   Вызывает std::uninitialized_copy (data_, data_ + size_, data)
296   Вызывает std::uninitialized_fill (data + size_, data + capacity, value_type ())
298 Иначе
299   Записывает в data значение 0
301 Если (capacity_)
302   Вызывает std::for_each (data_, data_ + capacity_, static_destroy)
303   Вызывает alloc_.deallocate (data_, capacity_)
305 Записывает в capacity_ значение capacity
306 Записывает в data_ значение data
307 Вызывает BOOST_UBLAS_CHECK (size_ <= capacity_, internal_logic ())
```

<a id="sym-1712763"></a>

## boost::numeric::ublas::map_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 312 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::map_array::size() const
```

AST · строки 312–314

```
313 Возвращает size_
```

<a id="sym-1712764"></a>

## boost::numeric::ublas::map_array::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 316 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::map_array::capacity() const
```

AST · строки 316–318

```
317 Возвращает capacity_
```

<a id="sym-1712765"></a>

## boost::numeric::ublas::map_array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 320 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::map_array::max_size() const
```

AST · строки 320–322

```
321 Возвращает 0
```

<a id="sym-1712766"></a>

## boost::numeric::ublas::map_array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 325 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::map_array::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 325–327

```
326 Возвращает size_ == 0
```

<a id="sym-1712767"></a>

## boost::numeric::ublas::map_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 331 · function

```
BOOST_UBLAS_INLINE data_reference boost::numeric::ublas::map_array::operator [] (key_type i)
```

AST · строки 331–341

```
332 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_MAP_ARRAY
333   Объявляет — pointer it = find (i);
334   Если (it == end ())
335     Записывает в it значение insert (end (), value_type (i, mapped_type (0)))
336   Вызывает BOOST_UBLAS_CHECK (it != end (), internal_logic ())
337   Возвращает it->second
338   Ветка препроцессора — #else
339     Возвращает data_reference (*this, i)
```

<a id="sym-1712768"></a>

## boost::numeric::ublas::map_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 345 · function

```
BOOST_UBLAS_INLINE map_array & boost::numeric::ublas::map_array::operator =(const map_array & a)
```

Границы Ctags · строки 345–351

```
346 Если (this != &a)
347   Вызывает resize (a.size_)
348   Вызывает std::copy (a.data_, a.data_ + a.size_, data_)
350 Возвращает *this
```

<a id="sym-1712769"></a>

## boost::numeric::ublas::map_array::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 353 · function

```
BOOST_UBLAS_INLINE map_array & boost::numeric::ublas::map_array::assign_temporary(map_array & a)
```

Границы Ctags · строки 353–356

```
354 Вызывает swap (a)
355 Возвращает *this
```

<a id="sym-1712770"></a>

## boost::numeric::ublas::map_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 360 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::map_array::swap(map_array & a)
```

AST · строки 360–366

```
361 Если (this != &a)
362   Вызывает std::swap (capacity_, a.capacity_)
363   Вызывает std::swap (data_, a.data_)
364   Вызывает std::swap (size_, a.size_)
```

<a id="sym-1712771"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 368 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(map_array & a1,map_array & a2)
```

AST · строки 368–370

```
369 Вызывает a1.swap (a2)
```

<a id="sym-1712772"></a>

## boost::numeric::ublas::map_array::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 376 · function

```
iterator boost::numeric::ublas::map_array::push_back(iterator it,const value_type & p)
```

AST · строки 376–384

```
377 Если (size () == 0 || (it = end () - 1)->first < p.first)
378   Вызывает resize (size () + 1)
379   Записывает в *(it = end () - 1) значение p
380   Возвращает it
382 Вызывает external_logic ().raise ()
383 Возвращает it
```

<a id="sym-1712773"></a>

## boost::numeric::ublas::map_array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 387 · function

```
std::pair<iterator,bool> boost::numeric::ublas::map_array::insert(const value_type & p)
```

AST · строки 387–397

```
388 Объявляет — iterator it = detail::lower_bound (begin (), end (), p, detail::less_pair<value_type> ());
389 Если (it != end () && it->first == p.first)
390   Возвращает std::make_pair (it, false)
391 Объявляет — difference_type n = it - begin ();
392 Вызывает resize (size () + 1)
393 Записывает в it значение begin () + n
394 Вызывает std::copy_backward (it, end () - 1, end ())
395 Записывает в *it значение p
396 Возвращает std::make_pair (it, true)
```

<a id="sym-1712774"></a>

## boost::numeric::ublas::map_array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 400 · function

```
iterator boost::numeric::ublas::map_array::insert(iterator,const value_type & p)
```

AST · строки 400–402

```
401 Возвращает insert (p).first
```

<a id="sym-1712775"></a>

## boost::numeric::ublas::map_array::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 404 · function

```
void boost::numeric::ublas::map_array::erase(iterator it)
```

AST · строки 404–408

```
405 Вызывает BOOST_UBLAS_CHECK (begin () <= it && it < end (), bad_index ())
406 Вызывает std::copy (it + 1, end (), it)
407 Вызывает resize (size () - 1)
```

<a id="sym-1712776"></a>

## boost::numeric::ublas::map_array::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 410 · function

```
void boost::numeric::ublas::map_array::erase(iterator it1,iterator it2)
```

AST · строки 410–415

```
411 Если (it1 == it2)
411   Возвращает /* nothing to erase */
412 Вызывает BOOST_UBLAS_CHECK (begin () <= it1 && it1 < it2 && it2 <= end (), bad_index ())
413 Вызывает std::copy (it2, end (), it1)
414 Вызывает resize (size () - (it2 - it1))
```

<a id="sym-1712777"></a>

## boost::numeric::ublas::map_array::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 417 · function

```
void boost::numeric::ublas::map_array::clear()
```

AST · строки 417–419

```
418 Вызывает resize (0)
```

<a id="sym-1712778"></a>

## boost::numeric::ublas::map_array::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 423 · function

```
const_iterator boost::numeric::ublas::map_array::find(key_type i) const
```

AST · строки 423–428

```
424 Объявляет — const_iterator it (detail::lower_bound (begin (), end (), value_type (i, mapped_type (0)), detail::less_pair<value_type> ()));
425 Если (it == end () || it->first != i)
426   Записывает в it значение end ()
427 Возвращает it
```

<a id="sym-1712779"></a>

## boost::numeric::ublas::map_array::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 430 · function

```
iterator boost::numeric::ublas::map_array::find(key_type i)
```

AST · строки 430–435

```
431 Объявляет — iterator it (detail::lower_bound (begin (), end (), value_type (i, mapped_type (0)), detail::less_pair<value_type> ()));
432 Если (it == end () || it->first != i)
433   Записывает в it значение end ()
434 Возвращает it
```

<a id="sym-1712780"></a>

## boost::numeric::ublas::map_array::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 437 · function

```
const_iterator boost::numeric::ublas::map_array::lower_bound(key_type i) const
```

AST · строки 437–439

```
438 Возвращает detail::lower_bound (begin (), end (), value_type (i, mapped_type (0)), detail::less_pair<value_type> ())
```

<a id="sym-1712781"></a>

## boost::numeric::ublas::map_array::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 441 · function

```
iterator boost::numeric::ublas::map_array::lower_bound(key_type i)
```

AST · строки 441–443

```
442 Возвращает detail::lower_bound (begin (), end (), value_type (i, mapped_type (0)), detail::less_pair<value_type> ())
```

<a id="sym-1712782"></a>

## boost::numeric::ublas::map_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 446 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::map_array::begin() const
```

AST · строки 446–448

```
447 Возвращает data_
```

<a id="sym-1712783"></a>

## boost::numeric::ublas::map_array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 450 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::map_array::cbegin() const
```

AST · строки 450–452

```
451 Возвращает begin ()
```

<a id="sym-1712784"></a>

## boost::numeric::ublas::map_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 454 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::map_array::end() const
```

AST · строки 454–456

```
455 Возвращает data_ + size_
```

<a id="sym-1712785"></a>

## boost::numeric::ublas::map_array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 458 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::map_array::cend() const
```

AST · строки 458–460

```
459 Возвращает end ()
```

<a id="sym-1712786"></a>

## boost::numeric::ublas::map_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 463 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::map_array::begin()
```

AST · строки 463–465

```
464 Возвращает data_
```

<a id="sym-1712787"></a>

## boost::numeric::ublas::map_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 467 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::map_array::end()
```

AST · строки 467–469

```
468 Возвращает data_ + size_
```

<a id="sym-1712788"></a>

## boost::numeric::ublas::map_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 476 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::map_array::rbegin() const
```

AST · строки 476–478

```
477 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1712789"></a>

## boost::numeric::ublas::map_array::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 480 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::map_array::crbegin() const
```

AST · строки 480–482

```
481 Возвращает rbegin ()
```

<a id="sym-1712790"></a>

## boost::numeric::ublas::map_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 484 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::map_array::rend() const
```

AST · строки 484–486

```
485 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1712791"></a>

## boost::numeric::ublas::map_array::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 488 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::map_array::crend() const
```

AST · строки 488–490

```
489 Возвращает rend ()
```

<a id="sym-1712792"></a>

## boost::numeric::ublas::map_array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 493 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::map_array::rbegin()
```

AST · строки 493–495

```
494 Возвращает reverse_iterator (end ())
```

<a id="sym-1712793"></a>

## boost::numeric::ublas::map_array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 497 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::map_array::rend()
```

AST · строки 497–499

```
498 Возвращает reverse_iterator (begin ())
```

<a id="sym-1712794"></a>

## boost::numeric::ublas::map_array::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 502 · function

```
allocator_type boost::numeric::ublas::map_array::get_allocator()
```

AST · строки 502–504

```
503 Возвращает alloc_
```

<a id="sym-1712795"></a>

## boost::numeric::ublas::map_array::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 508 · function

```
void boost::numeric::ublas::map_array::serialize(Archive & ar,const unsigned int)
```

AST · строки 508–515

```
509 Объявляет — serialization::collection_size_type s (size_);
510 Операция — ar & serialization::make_nvp("size",s)
511 Если (Archive::is_loading::value)
512   Вызывает resize(s)
514 Объявляет — ar & serialization::make_array(data_, s);
```

<a id="sym-1712796"></a>

## boost::numeric::ublas::map_array::static_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 520 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::map_array::static_destroy(reference p)
```

AST · строки 520–522

```
521 Вызывает (&p) -> ~value_type ()
```

<a id="sym-1712797"></a>

## boost::numeric::ublas::detail::map_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 545 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::map_reserve(M &,typename M::size_type)
```

AST · строки 545–546

```
545 Пустое тело функции.
```

<a id="sym-1712798"></a>

## boost::numeric::ublas::detail::map_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 549 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::detail::map_reserve(map_array<I,T,ALLOC> & m,typename map_array<I,T,ALLOC>::size_type capacity)
```

AST · строки 549–551

```
550 Вызывает m.reserve (capacity)
```

<a id="sym-1712799"></a>

## boost::numeric::ublas::detail::map_capacity_traits::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 556 · function

```
type boost::numeric::ublas::detail::map_capacity_traits::operator () (M const & m) const
```

AST · строки 556–558

```
557 Возвращает m.size ()
```

<a id="sym-1712800"></a>

## boost::numeric::ublas::detail::map_capacity_traits::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 564 · function

```
type boost::numeric::ublas::detail::map_capacity_traits::operator () (map_array<I,T,ALLOC> const & m) const
```

AST · строки 564–566

```
565 Возвращает m.capacity ()
```

<a id="sym-1712801"></a>

## boost::numeric::ublas::detail::map_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/storage_sparse.hpp, строка 571 · function

```
BOOST_UBLAS_INLINE typename map_capacity_traits<M>::type boost::numeric::ublas::detail::map_capacity(M const & m)
```

AST · строки 571–573

```
572 Возвращает map_capacity_traits<M>() ( m )
```

<a id="sym-1712802"></a>

## boost::numeric::ublas::is_symmetric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 26 · function

```
bool boost::numeric::ublas::is_symmetric(const M & m)
```

AST · строки 26–39

```
27 Операция — typedef typename M::size_type size_type;
29 Если (m.size1 () != m.size2 ())
30   Возвращает false
31 Объявляет — size_type size = BOOST_UBLAS_SAME (m.size1 (), m.size2 ());
32 Цикл — for (size_type i = 0; i < size; ++ i)
33   Цикл — for (size_type j = i; j < size; ++ j)
34     Если (m (i, j) != m (j, i))
35       Возвращает false
38 Возвращает true
```

<a id="sym-1712803"></a>

## boost::numeric::ublas::symmetric_matrix::symmetric_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 70 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::symmetric_matrix()
```

AST · строки 70–72

```
70 Инициализирует — : matrix_container<self_type> (), size_ (0), data_ (0)
72 Пустое тело функции.
```

<a id="sym-1712804"></a>

## boost::numeric::ublas::symmetric_matrix::symmetric_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 74 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::symmetric_matrix(size_type size)
```

AST · строки 74–77

```
74 Инициализирует — : matrix_container<self_type> (), size_ (BOOST_UBLAS_SAME (size, size)), data_ (triangular_type::packed_size (layout_type (), size, size))
76 Пустое тело функции.
```

<a id="sym-1712805"></a>

## boost::numeric::ublas::symmetric_matrix::symmetric_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 79 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::symmetric_matrix(size_type size1,size_type size2)
```

AST · строки 79–82

```
79 Инициализирует — : matrix_container<self_type> (), size_ (BOOST_UBLAS_SAME (size1, size2)), data_ (triangular_type::packed_size (layout_type (), size1, size2))
81 Пустое тело функции.
```

<a id="sym-1712806"></a>

## boost::numeric::ublas::symmetric_matrix::symmetric_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 84 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::symmetric_matrix(size_type size,const array_type & data)
```

AST · строки 84–86

```
84 Инициализирует — : matrix_container<self_type> (), size_ (size), data_ (data)
86 Пустое тело функции.
```

<a id="sym-1712807"></a>

## boost::numeric::ublas::symmetric_matrix::symmetric_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::symmetric_matrix(const symmetric_matrix & m)
```

AST · строки 88–90

```
88 Инициализирует — : matrix_container<self_type> (), size_ (m.size_), data_ (m.data_)
90 Пустое тело функции.
```

<a id="sym-1712808"></a>

## boost::numeric::ublas::symmetric_matrix::symmetric_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 93 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::symmetric_matrix(const matrix_expression<AE> & ae)
```

AST · строки 93–98

```
93 Инициализирует — : matrix_container<self_type> (), size_ (BOOST_UBLAS_SAME (ae ().size1 (), ae ().size2 ())), data_ (triangular_type::packed_size (layout_type (), size_, size_))
97 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1712809"></a>

## boost::numeric::ublas::symmetric_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 102 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::size1() const
```

AST · строки 102–104

```
103 Возвращает size_
```

<a id="sym-1712810"></a>

## boost::numeric::ublas::symmetric_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 106 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::size2() const
```

AST · строки 106–108

```
107 Возвращает size_
```

<a id="sym-1712811"></a>

## boost::numeric::ublas::symmetric_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 112 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::symmetric_matrix::data() const
```

Границы Ctags · строки 112–114

```
113 Возвращает data_
```

<a id="sym-1712812"></a>

## boost::numeric::ublas::symmetric_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 116 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::symmetric_matrix::data()
```

Границы Ctags · строки 116–118

```
117 Возвращает data_
```

<a id="sym-1712813"></a>

## boost::numeric::ublas::symmetric_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 122 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_matrix::resize(size_type size,bool preserve=true)
```

AST · строки 122–131

```
123 Если (preserve)
124   Объявляет — self_type temporary (size, size);
125   Вызывает detail::matrix_resize_preserve<layout_type, triangular_type> (*this, temporary)
127 Иначе
128   Вызывает data ().resize (triangular_type::packed_size (layout_type (), size, size))
129   Записывает в size_ значение size
```

<a id="sym-1712814"></a>

## boost::numeric::ublas::symmetric_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 133 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 133–135

```
134 Вызывает resize (BOOST_UBLAS_SAME (size1, size2), preserve)
```

<a id="sym-1712815"></a>

## boost::numeric::ublas::symmetric_matrix::resize_packed_preserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 137 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_matrix::resize_packed_preserve(size_type size)
```

AST · строки 137–140

```
138 Записывает в size_ значение BOOST_UBLAS_SAME (size, size)
139 Вызывает data ().resize (triangular_type::packed_size (layout_type (), size_, size_), value_type ())
```

<a id="sym-1712816"></a>

## boost::numeric::ublas::symmetric_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 144 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_matrix::operator () (size_type i,size_type j) const
```

AST · строки 144–151

```
145 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
146 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
147 Если (triangular_type::other (i, j))
148   Возвращает data () [triangular_type::element (layout_type (), i, size_, j, size_)]
149 Иначе
150   Возвращает data () [triangular_type::element (layout_type (), j, size_, i, size_)]
```

<a id="sym-1712817"></a>

## boost::numeric::ublas::symmetric_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 153 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::at_element(size_type i,size_type j)
```

AST · строки 153–157

```
154 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
155 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
156 Возвращает data () [triangular_type::element (layout_type (), i, size_, j, size_)]
```

<a id="sym-1712818"></a>

## boost::numeric::ublas::symmetric_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 159 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::operator () (size_type i,size_type j)
```

AST · строки 159–166

```
160 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
161 Вызывает BOOST_UBLAS_CHECK (j < size_, bad_index ())
162 Если (triangular_type::other (i, j))
163   Возвращает data () [triangular_type::element (layout_type (), i, size_, j, size_)]
164 Иначе
165   Возвращает data () [triangular_type::element (layout_type (), j, size_, i, size_)]
```

<a id="sym-1712819"></a>

## boost::numeric::ublas::symmetric_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 170 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 170–172

```
171 Возвращает (operator () (i, j) = t)
```

<a id="sym-1712820"></a>

## boost::numeric::ublas::symmetric_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 174 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_matrix::erase_element(size_type i,size_type j)
```

AST с фрагментами · строки 174–176

```
175 Фрагмент с неоднозначным синтаксисом — operator () (i, j) =
175 Вызывает value_type/*zero*/()
```

<a id="sym-1712821"></a>

## boost::numeric::ublas::symmetric_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 180 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_matrix::clear()
```

AST · строки 180–183

```
182 Вызывает std::fill (data ().begin (), data ().end (), value_type/*zero*/())
```

<a id="sym-1712822"></a>

## boost::numeric::ublas::symmetric_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 187 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::operator =(const symmetric_matrix & m)
```

Границы Ctags · строки 187–191

```
188 Записывает в size_ значение m.size_
189 Записывает в data () значение m.data ()
190 Возвращает *this
```

<a id="sym-1712823"></a>

## boost::numeric::ublas::symmetric_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 193 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::assign_temporary(symmetric_matrix & m)
```

Границы Ctags · строки 193–196

```
194 Вызывает swap (m)
195 Возвращает *this
```

<a id="sym-1712824"></a>

## boost::numeric::ublas::symmetric_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 199 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 199–202

```
200 Объявляет — self_type temporary (ae);
201 Возвращает assign_temporary (temporary)
```

<a id="sym-1712825"></a>

## boost::numeric::ublas::symmetric_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 205 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 205–208

```
206 Вызывает matrix_assign<scalar_assign> (*this, ae)
207 Возвращает *this
```

<a id="sym-1712826"></a>

## boost::numeric::ublas::symmetric_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 211 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 211–214

```
212 Объявляет — self_type temporary (*this + ae);
213 Возвращает assign_temporary (temporary)
```

<a id="sym-1712827"></a>

## boost::numeric::ublas::symmetric_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 217 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 217–220

```
218 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
219 Возвращает *this
```

<a id="sym-1712828"></a>

## boost::numeric::ublas::symmetric_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 223 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 223–226

```
224 Объявляет — self_type temporary (*this - ae);
225 Возвращает assign_temporary (temporary)
```

<a id="sym-1712829"></a>

## boost::numeric::ublas::symmetric_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 229 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 229–232

```
230 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
231 Возвращает *this
```

<a id="sym-1712830"></a>

## boost::numeric::ublas::symmetric_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 235 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 235–238

```
236 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
237 Возвращает *this
```

<a id="sym-1712831"></a>

## boost::numeric::ublas::symmetric_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 241 · function

```
BOOST_UBLAS_INLINE symmetric_matrix & boost::numeric::ublas::symmetric_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 241–244

```
242 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
243 Возвращает *this
```

<a id="sym-1712832"></a>

## boost::numeric::ublas::symmetric_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 248 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_matrix::swap(symmetric_matrix & m)
```

AST · строки 248–253

```
249 Если (this != &m)
250   Вызывает std::swap (size_, m.size_)
251   Вызывает data ().swap (m.data ())
```

<a id="sym-1712833"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 255 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(symmetric_matrix & m1,symmetric_matrix & m2)
```

AST · строки 255–257

```
256 Вызывает m1.swap (m2)
```

<a id="sym-1712834"></a>

## boost::numeric::ublas::symmetric_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 278 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_matrix::find1(int,size_type i,size_type j) const
```

AST · строки 278–280

```
279 Возвращает const_iterator1 (*this, i, j)
```

<a id="sym-1712835"></a>

## boost::numeric::ublas::symmetric_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 282 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::symmetric_matrix::find1(int rank,size_type i,size_type j)
```

AST · строки 282–288

```
283 Если (rank == 1)
284   Записывает в i значение triangular_type::mutable_restrict1 (i, j, size1(), size2())
285 Если (rank == 0)
286   Записывает в i значение triangular_type::global_mutable_restrict1 (i, size1(), j, size2())
287 Возвращает iterator1 (*this, i, j)
```

<a id="sym-1712836"></a>

## boost::numeric::ublas::symmetric_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 290 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_matrix::find2(int,size_type i,size_type j) const
```

AST · строки 290–292

```
291 Возвращает const_iterator2 (*this, i, j)
```

<a id="sym-1712837"></a>

## boost::numeric::ublas::symmetric_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::symmetric_matrix::find2(int rank,size_type i,size_type j)
```

AST · строки 294–300

```
295 Если (rank == 1)
296   Записывает в j значение triangular_type::mutable_restrict2 (i, j, size1(), size2())
297 Если (rank == 0)
298   Записывает в j значение triangular_type::global_mutable_restrict2 (i, size1(), j, size2())
299 Возвращает iterator2 (*this, i, j)
```

<a id="sym-1712838"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 320 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::const_iterator1::const_iterator1()
```

AST · строки 320–321

```
320 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
321 Пустое тело функции.
```

<a id="sym-1712839"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 323 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::const_iterator1::const_iterator1(const self_type & m,size_type it1,size_type it2)
```

AST · строки 323–324

```
323 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
324 Пустое тело функции.
```

<a id="sym-1712840"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 326 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 326–327

```
326 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
327 Пустое тело функции.
```

<a id="sym-1712841"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 331 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 331–334

```
332 Операция — ++ it1_
333 Возвращает *this
```

<a id="sym-1712842"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 336 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 336–339

```
337 Операция — -- it1_
338 Возвращает *this
```

<a id="sym-1712843"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 341–344

```
342 Обновляет it1_ операцией += с n
343 Возвращает *this
```

<a id="sym-1712844"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 346 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 346–349

```
347 Обновляет it1_ операцией -= с n
348 Возвращает *this
```

<a id="sym-1712845"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 351 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 351–355

```
352 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
353 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
354 Возвращает it1_ - it.it1_
```

<a id="sym-1712846"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 359 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_matrix::const_iterator1::operator *() const
```

AST · строки 359–361

```
360 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1712847"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 363 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 363–365

```
364 Возвращает *(*this + n)
```

<a id="sym-1712848"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 372 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::begin() const
```

AST · строки 372–374

```
373 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1712849"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 379 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::cbegin() const
```

AST · строки 379–381

```
380 Возвращает begin ()
```

<a id="sym-1712850"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 386 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::end() const
```

AST · строки 386–388

```
387 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1712851"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 393 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::cend() const
```

AST · строки 393–395

```
394 Возвращает end ()
```

<a id="sym-1712852"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 400 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::rbegin() const
```

AST · строки 400–402

```
401 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1712853"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 407 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::crbegin() const
```

AST · строки 407–409

```
408 Возвращает rbegin ()
```

<a id="sym-1712854"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 414 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::rend() const
```

AST · строки 414–416

```
415 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1712855"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 421 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::const_iterator1::crend() const
```

AST · строки 421–423

```
422 Возвращает rend ()
```

<a id="sym-1712856"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 428 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::const_iterator1::index1() const
```

AST · строки 428–430

```
429 Возвращает it1_
```

<a id="sym-1712857"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 432 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::const_iterator1::index2() const
```

AST · строки 432–434

```
433 Возвращает it2_
```

<a id="sym-1712858"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 438 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 438–443

```
439 Вызывает container_const_reference<self_type>::assign (&it ())
440 Записывает в it1_ значение it.it1_
441 Записывает в it2_ значение it.it2_
442 Возвращает *this
```

<a id="sym-1712859"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 447 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 447–451

```
448 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
449 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
450 Возвращает it1_ == it.it1_
```

<a id="sym-1712860"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 453 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 453–457

```
454 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
455 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
456 Возвращает it1_ < it.it1_
```

<a id="sym-1712861"></a>

## boost::numeric::ublas::symmetric_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_matrix::begin1() const
```

AST · строки 466–468

```
467 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712862"></a>

## boost::numeric::ublas::symmetric_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_matrix::cbegin1() const
```

AST · строки 470–472

```
471 Возвращает begin1 ()
```

<a id="sym-1712863"></a>

## boost::numeric::ublas::symmetric_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 474 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_matrix::end1() const
```

AST · строки 474–476

```
475 Возвращает find1 (0, size_, 0)
```

<a id="sym-1712864"></a>

## boost::numeric::ublas::symmetric_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 478 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_matrix::cend1() const
```

AST · строки 478–480

```
479 Возвращает end1 ()
```

<a id="sym-1712865"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 497 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::iterator1::iterator1()
```

AST · строки 497–498

```
497 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
498 Пустое тело функции.
```

<a id="sym-1712866"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 500 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::iterator1::iterator1(self_type & m,size_type it1,size_type it2)
```

AST · строки 500–501

```
500 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
501 Пустое тело функции.
```

<a id="sym-1712867"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 505 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_matrix::iterator1::operator ++()
```

Границы Ctags · строки 505–508

```
506 Операция — ++ it1_
507 Возвращает *this
```

<a id="sym-1712868"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 510 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_matrix::iterator1::operator --()
```

Границы Ctags · строки 510–513

```
511 Операция — -- it1_
512 Возвращает *this
```

<a id="sym-1712869"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 515 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 515–518

```
516 Обновляет it1_ операцией += с n
517 Возвращает *this
```

<a id="sym-1712870"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 520 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 520–523

```
521 Обновляет it1_ операцией -= с n
522 Возвращает *this
```

<a id="sym-1712871"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 525 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 525–529

```
526 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
527 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
528 Возвращает it1_ - it.it1_
```

<a id="sym-1712872"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 533 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::iterator1::operator *() const
```

AST · строки 533–535

```
534 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1712873"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 537 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 537–539

```
538 Возвращает *(*this + n)
```

<a id="sym-1712874"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 546 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::symmetric_matrix::iterator1::begin() const
```

AST · строки 546–548

```
547 Возвращает (*this) ().find2 (1, it1_, 0)
```

<a id="sym-1712875"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 553 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::symmetric_matrix::iterator1::end() const
```

AST · строки 553–555

```
554 Возвращает (*this) ().find2 (1, it1_, (*this) ().size2 ())
```

<a id="sym-1712876"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 560 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::symmetric_matrix::iterator1::rbegin() const
```

AST · строки 560–562

```
561 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1712877"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 567 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::symmetric_matrix::iterator1::rend() const
```

AST · строки 567–569

```
568 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1712878"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 574 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::iterator1::index1() const
```

AST · строки 574–576

```
575 Возвращает it1_
```

<a id="sym-1712879"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 578 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::iterator1::index2() const
```

AST · строки 578–580

```
579 Возвращает it2_
```

<a id="sym-1712880"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 584 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 584–589

```
585 Вызывает container_reference<self_type>::assign (&it ())
586 Записывает в it1_ значение it.it1_
587 Записывает в it2_ значение it.it2_
588 Возвращает *this
```

<a id="sym-1712881"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 593 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 593–597

```
594 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
595 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
596 Возвращает it1_ == it.it1_
```

<a id="sym-1712882"></a>

## boost::numeric::ublas::symmetric_matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 599 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 599–603

```
600 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
601 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
602 Возвращает it1_ < it.it1_
```

<a id="sym-1712883"></a>

## boost::numeric::ublas::symmetric_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 614 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::symmetric_matrix::begin1()
```

AST · строки 614–616

```
615 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712884"></a>

## boost::numeric::ublas::symmetric_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 618 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::symmetric_matrix::end1()
```

AST · строки 618–620

```
619 Возвращает find1 (0, size_, 0)
```

<a id="sym-1712885"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 638 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::const_iterator2::const_iterator2()
```

AST · строки 638–639

```
638 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
639 Пустое тело функции.
```

<a id="sym-1712886"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 641 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::const_iterator2::const_iterator2(const self_type & m,size_type it1,size_type it2)
```

AST · строки 641–642

```
641 Инициализирует — : container_const_reference<self_type> (m), it1_ (it1), it2_ (it2)
642 Пустое тело функции.
```

<a id="sym-1712887"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 644 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 644–645

```
644 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
645 Пустое тело функции.
```

<a id="sym-1712888"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 649 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 649–652

```
650 Операция — ++ it2_
651 Возвращает *this
```

<a id="sym-1712889"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 654–657

```
655 Операция — -- it2_
656 Возвращает *this
```

<a id="sym-1712890"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 659 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 659–662

```
660 Обновляет it2_ операцией += с n
661 Возвращает *this
```

<a id="sym-1712891"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 664 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 664–667

```
665 Обновляет it2_ операцией -= с n
666 Возвращает *this
```

<a id="sym-1712892"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 669 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 669–673

```
670 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
671 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
672 Возвращает it2_ - it.it2_
```

<a id="sym-1712893"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 677 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_matrix::const_iterator2::operator *() const
```

AST · строки 677–679

```
678 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1712894"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 681 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 681–683

```
682 Возвращает *(*this + n)
```

<a id="sym-1712895"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 690 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::begin() const
```

AST · строки 690–692

```
691 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1712896"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 697 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::cbegin() const
```

AST · строки 697–699

```
698 Возвращает begin ()
```

<a id="sym-1712897"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 704 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::end() const
```

AST · строки 704–706

```
705 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1712898"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 711 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::cend() const
```

AST · строки 711–713

```
712 Возвращает end ()
```

<a id="sym-1712899"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 718 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::rbegin() const
```

AST · строки 718–720

```
719 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1712900"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 725 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::crbegin() const
```

AST · строки 725–727

```
726 Возвращает rbegin ()
```

<a id="sym-1712901"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 732 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::rend() const
```

AST · строки 732–734

```
733 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1712902"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 739 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::const_iterator2::crend() const
```

AST · строки 739–741

```
740 Возвращает rend ()
```

<a id="sym-1712903"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 746 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::const_iterator2::index1() const
```

AST · строки 746–748

```
747 Возвращает it1_
```

<a id="sym-1712904"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 750 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::const_iterator2::index2() const
```

AST · строки 750–752

```
751 Возвращает it2_
```

<a id="sym-1712905"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 756 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::symmetric_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 756–761

```
757 Вызывает container_const_reference<self_type>::assign (&it ())
758 Записывает в it1_ значение it.it1_
759 Записывает в it2_ значение it.it2_
760 Возвращает *this
```

<a id="sym-1712906"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 765 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 765–769

```
766 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
767 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
768 Возвращает it2_ == it.it2_
```

<a id="sym-1712907"></a>

## boost::numeric::ublas::symmetric_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 771 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 771–775

```
772 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
773 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
774 Возвращает it2_ < it.it2_
```

<a id="sym-1712908"></a>

## boost::numeric::ublas::symmetric_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 784 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_matrix::begin2() const
```

AST · строки 784–786

```
785 Возвращает find2 (0, 0, 0)
```

<a id="sym-1712909"></a>

## boost::numeric::ublas::symmetric_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 788 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_matrix::cbegin2() const
```

AST · строки 788–790

```
789 Возвращает begin2 ()
```

<a id="sym-1712910"></a>

## boost::numeric::ublas::symmetric_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 792 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_matrix::end2() const
```

AST · строки 792–794

```
793 Возвращает find2 (0, 0, size_)
```

<a id="sym-1712911"></a>

## boost::numeric::ublas::symmetric_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 796 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_matrix::cend2() const
```

AST · строки 796–798

```
797 Возвращает end2 ()
```

<a id="sym-1712912"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 816 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::iterator2::iterator2()
```

AST · строки 816–817

```
816 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
817 Пустое тело функции.
```

<a id="sym-1712913"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 819 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_matrix::iterator2::iterator2(self_type & m,size_type it1,size_type it2)
```

AST · строки 819–820

```
819 Инициализирует — : container_reference<self_type> (m), it1_ (it1), it2_ (it2)
820 Пустое тело функции.
```

<a id="sym-1712914"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 824 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_matrix::iterator2::operator ++()
```

Границы Ctags · строки 824–827

```
825 Операция — ++ it2_
826 Возвращает *this
```

<a id="sym-1712915"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 829 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_matrix::iterator2::operator --()
```

Границы Ctags · строки 829–832

```
830 Операция — -- it2_
831 Возвращает *this
```

<a id="sym-1712916"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 834 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 834–837

```
835 Обновляет it2_ операцией += с n
836 Возвращает *this
```

<a id="sym-1712917"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 839 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 839–842

```
840 Обновляет it2_ операцией -= с n
841 Возвращает *this
```

<a id="sym-1712918"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 844 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 844–848

```
845 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
846 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
847 Возвращает it2_ - it.it2_
```

<a id="sym-1712919"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 852 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::iterator2::operator *() const
```

AST · строки 852–854

```
853 Возвращает (*this) () (it1_, it2_)
```

<a id="sym-1712920"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 856 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 856–858

```
857 Возвращает *(*this + n)
```

<a id="sym-1712921"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 865 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::symmetric_matrix::iterator2::begin() const
```

AST · строки 865–867

```
866 Возвращает (*this) ().find1 (1, 0, it2_)
```

<a id="sym-1712922"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 872 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::symmetric_matrix::iterator2::end() const
```

AST · строки 872–874

```
873 Возвращает (*this) ().find1 (1, (*this) ().size1 (), it2_)
```

<a id="sym-1712923"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 879 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::symmetric_matrix::iterator2::rbegin() const
```

AST · строки 879–881

```
880 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1712924"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 886 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::symmetric_matrix::iterator2::rend() const
```

AST · строки 886–888

```
887 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1712925"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 893 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::iterator2::index1() const
```

AST · строки 893–895

```
894 Возвращает it1_
```

<a id="sym-1712926"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 897 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_matrix::iterator2::index2() const
```

AST · строки 897–899

```
898 Возвращает it2_
```

<a id="sym-1712927"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 903 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::symmetric_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 903–908

```
904 Вызывает container_reference<self_type>::assign (&it ())
905 Записывает в it1_ значение it.it1_
906 Записывает в it2_ значение it.it2_
907 Возвращает *this
```

<a id="sym-1712928"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 912 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 912–916

```
913 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
914 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
915 Возвращает it2_ == it.it2_
```

<a id="sym-1712929"></a>

## boost::numeric::ublas::symmetric_matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 918 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 918–922

```
919 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
920 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
921 Возвращает it2_ < it.it2_
```

<a id="sym-1712930"></a>

## boost::numeric::ublas::symmetric_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 933 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::symmetric_matrix::begin2()
```

AST · строки 933–935

```
934 Возвращает find2 (0, 0, 0)
```

<a id="sym-1712931"></a>

## boost::numeric::ublas::symmetric_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 937 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::symmetric_matrix::end2()
```

AST · строки 937–939

```
938 Возвращает find2 (0, 0, size_)
```

<a id="sym-1712932"></a>

## boost::numeric::ublas::symmetric_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 944 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::rbegin1() const
```

AST · строки 944–946

```
945 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1712933"></a>

## boost::numeric::ublas::symmetric_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 948 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::crbegin1() const
```

AST · строки 948–950

```
949 Возвращает rbegin1 ()
```

<a id="sym-1712934"></a>

## boost::numeric::ublas::symmetric_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 952 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::rend1() const
```

AST · строки 952–954

```
953 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1712935"></a>

## boost::numeric::ublas::symmetric_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 956 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::symmetric_matrix::crend1() const
```

AST · строки 956–958

```
957 Возвращает rend1 ()
```

<a id="sym-1712936"></a>

## boost::numeric::ublas::symmetric_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 961 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::symmetric_matrix::rbegin1()
```

AST · строки 961–963

```
962 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1712937"></a>

## boost::numeric::ublas::symmetric_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 965 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::symmetric_matrix::rend1()
```

AST · строки 965–967

```
966 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1712938"></a>

## boost::numeric::ublas::symmetric_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 970 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::rbegin2() const
```

AST · строки 970–972

```
971 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1712939"></a>

## boost::numeric::ublas::symmetric_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 974 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::crbegin2() const
```

AST · строки 974–976

```
975 Возвращает rbegin2 ()
```

<a id="sym-1712940"></a>

## boost::numeric::ublas::symmetric_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 978 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::rend2() const
```

AST · строки 978–980

```
979 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1712941"></a>

## boost::numeric::ublas::symmetric_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 982 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::symmetric_matrix::crend2() const
```

AST · строки 982–984

```
983 Возвращает rend2 ()
```

<a id="sym-1712942"></a>

## boost::numeric::ublas::symmetric_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 986 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::symmetric_matrix::rbegin2()
```

AST · строки 986–988

```
987 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1712943"></a>

## boost::numeric::ublas::symmetric_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 990 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::symmetric_matrix::rend2()
```

AST · строки 990–992

```
991 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1712944"></a>

## boost::numeric::ublas::symmetric_adaptor::symmetric_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1034 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::symmetric_adaptor(matrix_type & data)
```

AST · строки 1034–1038

```
1034 Инициализирует — : matrix_expression<self_type> (), data_ (data)
1037 Вызывает BOOST_UBLAS_CHECK (data_.size1 () == data_.size2 (), bad_size ())
```

<a id="sym-1712945"></a>

## boost::numeric::ublas::symmetric_adaptor::symmetric_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1040 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::symmetric_adaptor(const symmetric_adaptor & m)
```

AST · строки 1040–1044

```
1040 Инициализирует — : matrix_expression<self_type> (), data_ (m.data_)
1043 Вызывает BOOST_UBLAS_CHECK (data_.size1 () == data_.size2 (), bad_size ())
```

<a id="sym-1712946"></a>

## boost::numeric::ublas::symmetric_adaptor::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1048 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::size1() const
```

AST · строки 1048–1050

```
1049 Возвращает data_.size1 ()
```

<a id="sym-1712947"></a>

## boost::numeric::ublas::symmetric_adaptor::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1052 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::size2() const
```

AST · строки 1052–1054

```
1053 Возвращает data_.size2 ()
```

<a id="sym-1712948"></a>

## boost::numeric::ublas::symmetric_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1058 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::symmetric_adaptor::data() const
```

Границы Ctags · строки 1058–1060

```
1059 Возвращает data_
```

<a id="sym-1712949"></a>

## boost::numeric::ublas::symmetric_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1062 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::symmetric_adaptor::data()
```

Границы Ctags · строки 1062–1064

```
1063 Возвращает data_
```

<a id="sym-1712950"></a>

## boost::numeric::ublas::symmetric_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1069 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1069–1076

```
1070 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1071 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1072 Если (triangular_type::other (i, j))
1073   Возвращает data () (i, j)
1074 Иначе
1075   Возвращает data () (j, i)
```

<a id="sym-1712951"></a>

## boost::numeric::ublas::symmetric_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1078 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_adaptor::operator () (size_type i,size_type j)
```

AST · строки 1078–1085

```
1079 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1080 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1081 Если (triangular_type::other (i, j))
1082   Возвращает data () (i, j)
1083 Иначе
1084   Возвращает data () (j, i)
```

<a id="sym-1712952"></a>

## boost::numeric::ublas::symmetric_adaptor::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1088 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::symmetric_adaptor::operator () (size_type i,size_type j) const
```

AST · строки 1088–1095

```
1089 Вызывает BOOST_UBLAS_CHECK (i < size1 (), bad_index ())
1090 Вызывает BOOST_UBLAS_CHECK (j < size2 (), bad_index ())
1091 Если (triangular_type::other (i, j))
1092   Возвращает data () (i, j)
1093 Иначе
1094   Возвращает data () (j, i)
```

<a id="sym-1712953"></a>

## boost::numeric::ublas::symmetric_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1100 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::operator =(const symmetric_adaptor & m)
```

Границы Ctags · строки 1100–1103

```
1101 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, m)
1102 Возвращает *this
```

<a id="sym-1712954"></a>

## boost::numeric::ublas::symmetric_adaptor::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1105 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::assign_temporary(symmetric_adaptor & m)
```

Границы Ctags · строки 1105–1108

```
1106 Записывает в *this значение m
1107 Возвращает *this
```

<a id="sym-1712955"></a>

## boost::numeric::ublas::symmetric_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1111 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1111–1114

```
1112 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, matrix<value_type> (ae))
1113 Возвращает *this
```

<a id="sym-1712956"></a>

## boost::numeric::ublas::symmetric_adaptor::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1117 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1117–1120

```
1118 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, ae)
1119 Возвращает *this
```

<a id="sym-1712957"></a>

## boost::numeric::ublas::symmetric_adaptor::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1123 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1123–1126

```
1124 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, matrix<value_type> (*this + ae))
1125 Возвращает *this
```

<a id="sym-1712958"></a>

## boost::numeric::ublas::symmetric_adaptor::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1129 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1129–1132

```
1130 Вызывает matrix_assign<scalar_plus_assign, triangular_type> (*this, ae)
1131 Возвращает *this
```

<a id="sym-1712959"></a>

## boost::numeric::ublas::symmetric_adaptor::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1135 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1135–1138

```
1136 Вызывает matrix_assign<scalar_assign, triangular_type> (*this, matrix<value_type> (*this - ae))
1137 Возвращает *this
```

<a id="sym-1712960"></a>

## boost::numeric::ublas::symmetric_adaptor::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1141 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1141–1144

```
1142 Вызывает matrix_assign<scalar_minus_assign, triangular_type> (*this, ae)
1143 Возвращает *this
```

<a id="sym-1712961"></a>

## boost::numeric::ublas::symmetric_adaptor::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1147 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::operator *=(const AT & at)
```

Границы Ctags · строки 1147–1150

```
1148 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
1149 Возвращает *this
```

<a id="sym-1712962"></a>

## boost::numeric::ublas::symmetric_adaptor::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1153 · function

```
BOOST_UBLAS_INLINE symmetric_adaptor & boost::numeric::ublas::symmetric_adaptor::operator /=(const AT & at)
```

Границы Ctags · строки 1153–1156

```
1154 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
1155 Возвращает *this
```

<a id="sym-1712963"></a>

## boost::numeric::ublas::symmetric_adaptor::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1160 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::same_closure(const symmetric_adaptor & sa) const
```

AST · строки 1160–1162

```
1161 Возвращает (*this).data ().same_closure (sa.data ())
```

<a id="sym-1712964"></a>

## boost::numeric::ublas::symmetric_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1166 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::symmetric_adaptor::swap(symmetric_adaptor & m)
```

AST · строки 1166–1169

```
1167 Если (this != &m)
1168   Вызывает matrix_swap<scalar_swap, triangular_type> (*this, m)
```

<a id="sym-1712965"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1171 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(symmetric_adaptor & m1,symmetric_adaptor & m2)
```

AST · строки 1171–1173

```
1172 Вызывает m1.swap (m2)
```

<a id="sym-1712966"></a>

## boost::numeric::ublas::symmetric_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1206 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_adaptor::find1(int rank,size_type i,size_type j) const
```

AST · строки 1206–1228

```
1207 Если (triangular_type::other (i, j))
1208   Если (triangular_type::other (size1 (), j))
1209     Возвращает const_iterator1 (*this, 0, 0, data ().find1 (rank, i, j), data ().find1 (rank, size1 (), j), data ().find2 (rank, size2 (), size1 ()), data ().find2 (rank, size2 (), size1 ()))
1212   Иначе
1213     Возвращает const_iterator1 (*this, 0, 1, data ().find1 (rank, i, j), data ().find1 (rank, j, j), data ().find2 (rank, j, j), data ().find2 (rank, j, size1 ()))
1217 Иначе
1218   Если (triangular_type::other (size1 (), j))
1219     Возвращает const_iterator1 (*this, 1, 0, data ().find1 (rank, j, j), data ().find1 (rank, size1 (), j), data ().find2 (rank, j, i), data ().find2 (rank, j, j))
1222   Иначе
1223     Возвращает const_iterator1 (*this, 1, 1, data ().find1 (rank, size1 (), size2 ()), data ().find1 (rank, size1 (), size2 ()), data ().find2 (rank, j, i), data ().find2 (rank, j, size1 ()))
```

<a id="sym-1712967"></a>

## boost::numeric::ublas::symmetric_adaptor::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1230 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::symmetric_adaptor::find1(int rank,size_type i,size_type j)
```

AST · строки 1230–1234

```
1231 Если (rank == 1)
1232   Записывает в i значение triangular_type::mutable_restrict1 (i, j, size1(), size2())
1233 Возвращает iterator1 (*this, data ().find1 (rank, i, j))
```

<a id="sym-1712968"></a>

## boost::numeric::ublas::symmetric_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1236 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::symmetric_adaptor::find2(int rank,size_type i,size_type j) const
```

AST · строки 1236–1258

```
1237 Если (triangular_type::other (i, j))
1238   Если (triangular_type::other (i, size2 ()))
1239     Возвращает const_iterator2 (*this, 1, 1, data ().find1 (rank, size2 (), size1 ()), data ().find1 (rank, size2 (), size1 ()), data ().find2 (rank, i, j), data ().find2 (rank, i, size2 ()))
1242   Иначе
1243     Возвращает const_iterator2 (*this, 1, 0, data ().find1 (rank, i, i), data ().find1 (rank, size2 (), i), data ().find2 (rank, i, j), data ().find2 (rank, i, i))
1247 Иначе
1248   Если (triangular_type::other (i, size2 ()))
1249     Возвращает const_iterator2 (*this, 0, 1, data ().find1 (rank, j, i), data ().find1 (rank, i, i), data ().find2 (rank, i, i), data ().find2 (rank, i, size2 ()))
1252   Иначе
1253     Возвращает const_iterator2 (*this, 0, 0, data ().find1 (rank, j, i), data ().find1 (rank, size2 (), i), data ().find2 (rank, size1 (), size2 ()), data ().find2 (rank, size2 (), size2 ()))
```

<a id="sym-1712969"></a>

## boost::numeric::ublas::symmetric_adaptor::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1260 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::symmetric_adaptor::find2(int rank,size_type i,size_type j)
```

AST · строки 1260–1264

```
1261 Если (rank == 1)
1262   Записывает в j значение triangular_type::mutable_restrict2 (i, j, size1(), size2())
1263 Возвращает iterator2 (*this, data ().find2 (rank, i, j))
```

<a id="sym-1712970"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1285 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::const_iterator1::const_iterator1()
```

AST · строки 1285–1289

```
1285 Инициализирует — : container_const_reference<self_type> (), begin_ (-1), end_ (-1), current_ (-1), it1_begin_ (), it1_end_ (), it1_ (), it2_begin_ (), it2_end_ (), it2_ ()
1289 Пустое тело функции.
```

<a id="sym-1712971"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1291 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::const_iterator1::const_iterator1(const self_type & m,int begin,int end,const const_subiterator1_type & it1_begin,const const_subiterator1_type & it1_end,const const_subiterator2_type & it2_begin,const const_subiterator2_type & it2_end)
```

AST · строки 1291–1308

```
1293 Инициализирует — : container_const_reference<self_type> (m), begin_ (begin), end_ (end), current_ (begin), it1_begin_ (it1_begin), it1_end_ (it1_end), it1_ (it1_begin_), it2_begin_ (it2_begin), it2_end_ (it2_end), it2_ (it2_begin_)
1298 Если (current_ == 0 && it1_ == it1_end_)
1299   Записывает в current_ значение 1
1300 Если (current_ == 1 && it2_ == it2_end_)
1301   Записывает в current_ значение 0
1302 Если ((current_ == 0 && it1_ == it1_end_) || (current_ == 1 && it2_ == it2_end_))
1304   Записывает в current_ значение end_
1305 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1712972"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1312 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 1312–1320

```
1312 Инициализирует — : container_const_reference<self_type> (it ()), begin_ (it.begin_), end_ (it.end_), current_ (it.current_), it1_begin_ (it.it1_begin_), it1_end_ (it.it1_end_), it1_ (it.it1_), it2_begin_ (it.it2_begin_), it2_end_ (it.it2_end_), it2_ (it.it2_)
1317 Вызывает BOOST_UBLAS_CHECK (current_ == end_ || (current_ == 0 && it1_ != it1_end_) || (current_ == 1 && it2_ != it2_end_), internal_logic ())
```

<a id="sym-1712973"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1324 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator ++()
```

Границы Ctags · строки 1324–1342

```
1325 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1326 Если (current_ == 0)
1327   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1328   Операция — ++ it1_
1329   Если (it1_ == it1_end_ && end_ == 1)
1330     Записывает в it2_ значение it2_begin_
1331     Записывает в current_ значение 1
1333 Иначе
1334   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1335   Операция — ++ it2_
1336   Если (it2_ == it2_end_ && end_ == 0)
1337     Записывает в it1_ значение it1_begin_
1338     Записывает в current_ значение 0
1341 Возвращает *this
```

<a id="sym-1712974"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1344 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator --()
```

Границы Ctags · строки 1344–1366

```
1345 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1346 Если (current_ == 0)
1347   Если (it1_ == it1_begin_ && begin_ == 1)
1348     Записывает в it2_ значение it2_end_
1349     Вызывает BOOST_UBLAS_CHECK (it2_ != it2_begin_, internal_logic ())
1350     Операция — -- it2_
1351     Записывает в current_ значение 1
1352   Иначе
1353     Операция — -- it1_
1355 Иначе
1356   Если (it2_ == it2_begin_ && begin_ == 0)
1357     Записывает в it1_ значение it1_end_
1358     Вызывает BOOST_UBLAS_CHECK (it1_ != it1_begin_, internal_logic ())
1359     Операция — -- it1_
1360     Записывает в current_ значение 0
1361   Иначе
1362     Операция — -- it2_
1365 Возвращает *this
```

<a id="sym-1712975"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1368 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1368–1395

```
1369 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1370 Если (current_ == 0)
1371   Объявляет — size_type d = (std::min) (n, it1_end_ - it1_);
1372   Обновляет it1_ операцией += с d
1373   Обновляет n операцией -= с d
1374   Если (n > 0 || (end_ == 1 && it1_ == it1_end_))
1375     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
1376     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
1377     Записывает в it2_ значение it2_begin_ + d
1378     Обновляет n операцией -= с d
1379     Записывает в current_ значение 1
1381 Иначе
1382   Объявляет — size_type d = (std::min) (n, it2_end_ - it2_);
1383   Обновляет it2_ операцией += с d
1384   Обновляет n операцией -= с d
1385   Если (n > 0 || (end_ == 0 && it2_ == it2_end_))
1386     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
1387     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
1388     Записывает в it1_ значение it1_begin_ + d
1389     Обновляет n операцией -= с d
1390     Записывает в current_ значение 0
1393 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
1394 Возвращает *this
```

<a id="sym-1712976"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1397 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1397–1424

```
1398 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1399 Если (current_ == 0)
1400   Объявляет — size_type d = (std::min) (n, it1_ - it1_begin_);
1401   Обновляет it1_ операцией -= с d
1402   Обновляет n операцией -= с d
1403   Если (n > 0)
1404     Вызывает BOOST_UBLAS_CHECK (end_ == 1, external_logic ())
1405     Записывает в d значение (std::min) (n, it2_end_ - it2_begin_)
1406     Записывает в it2_ значение it2_end_ - d
1407     Обновляет n операцией -= с d
1408     Записывает в current_ значение 1
1410 Иначе
1411   Объявляет — size_type d = (std::min) (n, it2_ - it2_begin_);
1412   Обновляет it2_ операцией -= с d
1413   Обновляет n операцией -= с d
1414   Если (n > 0)
1415     Вызывает BOOST_UBLAS_CHECK (end_ == 0, external_logic ())
1416     Записывает в d значение (std::min) (n, it1_end_ - it1_begin_)
1417     Записывает в it1_ значение it1_end_ - d
1418     Обновляет n операцией -= с d
1419     Записывает в current_ значение 0
1422 Вызывает BOOST_UBLAS_CHECK (n == 0, external_logic ())
1423 Возвращает *this
```

<a id="sym-1712977"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1426 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1426–1450

```
1427 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1428 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1429 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
1430 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
1431 Если (current_ == 0 && it.current_ == 0)
1432   Возвращает it1_ - it.it1_
1433 Иначе
1433   Если (current_ == 0 && it.current_ == 1)
1434     Если (end_ == 1 && it.end_ == 1)
1435       Возвращает (it1_ - it.it1_end_) + (it.it2_begin_ - it.it2_)
1436     Иначе
1437       Возвращает (it1_ - it.it1_begin_) + (it.it2_end_ - it.it2_)
1440   Иначе
1440     Если (current_ == 1 && it.current_ == 0)
1441       Если (end_ == 1 && it.end_ == 1)
1442         Возвращает (it2_ - it.it2_begin_) + (it.it1_end_ - it.it1_)
1443       Иначе
1444         Возвращает (it2_ - it.it2_end_) + (it.it1_begin_ - it.it1_)
1448 Возвращает it2_ - it.it2_
```

<a id="sym-1712978"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1454 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator *() const
```

AST · строки 1454–1463

```
1455 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1456 Если (current_ == 0)
1457   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1458   Возвращает *it1_
1459 Иначе
1460   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1461   Возвращает *it2_
```

<a id="sym-1712979"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1465 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1465–1467

```
1466 Возвращает *(*this + n)
```

<a id="sym-1712980"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1474 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::begin() const
```

AST · строки 1474–1476

```
1475 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1712981"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1481 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::cbegin() const
```

AST · строки 1481–1483

```
1482 Возвращает begin ()
```

<a id="sym-1712982"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1488 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::end() const
```

AST · строки 1488–1490

```
1489 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1712983"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1495 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::cend() const
```

AST · строки 1495–1497

```
1496 Возвращает end ()
```

<a id="sym-1712984"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1502 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::rbegin() const
```

AST · строки 1502–1504

```
1503 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1712985"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1509 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::crbegin() const
```

AST · строки 1509–1511

```
1510 Возвращает rbegin ()
```

<a id="sym-1712986"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1516 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::rend() const
```

AST · строки 1516–1518

```
1517 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1712987"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1523 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::symmetric_adaptor::const_iterator1::crend() const
```

AST · строки 1523–1525

```
1524 Возвращает rend ()
```

<a id="sym-1712988"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1530 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::const_iterator1::index1() const
```

AST · строки 1530–1539

```
1531 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1532 Если (current_ == 0)
1533   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1534   Возвращает it1_.index1 ()
1535 Иначе
1536   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1537   Возвращает it2_.index2 ()
```

<a id="sym-1712989"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1541 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::symmetric_adaptor::const_iterator1::index2() const
```

AST · строки 1541–1550

```
1542 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1543 Если (current_ == 0)
1544   Вызывает BOOST_UBLAS_CHECK (it1_ != it1_end_, internal_logic ())
1545   Возвращает it1_.index2 ()
1546 Иначе
1547   Вызывает BOOST_UBLAS_CHECK (it2_ != it2_end_, internal_logic ())
1548   Возвращает it2_.index1 ()
```

<a id="sym-1712990"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1554 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1554–1566

```
1555 Вызывает container_const_reference<self_type>::assign (&it ())
1556 Записывает в begin_ значение it.begin_
1557 Записывает в end_ значение it.end_
1558 Записывает в current_ значение it.current_
1559 Записывает в it1_begin_ значение it.it1_begin_
1560 Записывает в it1_end_ значение it.it1_end_
1561 Записывает в it1_ значение it.it1_
1562 Записывает в it2_begin_ значение it.it2_begin_
1563 Записывает в it2_end_ значение it.it2_end_
1564 Записывает в it2_ значение it.it2_
1565 Возвращает *this
```

<a id="sym-1712991"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1570 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1570–1577

```
1571 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1572 Вызывает BOOST_UBLAS_CHECK (current_ == 0 || current_ == 1, internal_logic ())
1573 Вызывает BOOST_UBLAS_CHECK (it.current_ == 0 || it.current_ == 1, internal_logic ())
1574 Вызывает BOOST_UBLAS_CHECK (/* begin_ == it.begin_ && */ end_ == it.end_, internal_logic ())
1575 Возвращает (current_ == 0 && it.current_ == 0 && it1_ == it.it1_) || (current_ == 1 && it.current_ == 1 && it2_ == it.it2_)
```

<a id="sym-1712992"></a>

## boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1579 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::symmetric_adaptor::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1579–1582

```
1580 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1581 Возвращает it - *this > 0
```

<a id="sym-1712993"></a>

## boost::numeric::ublas::symmetric_adaptor::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1598 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_adaptor::begin1() const
```

AST · строки 1598–1600

```
1599 Возвращает find1 (0, 0, 0)
```

<a id="sym-1712994"></a>

## boost::numeric::ublas::symmetric_adaptor::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1602 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_adaptor::cbegin1() const
```

AST · строки 1602–1604

```
1603 Возвращает begin1 ()
```

<a id="sym-1712995"></a>

## boost::numeric::ublas::symmetric_adaptor::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1606 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_adaptor::end1() const
```

AST · строки 1606–1608

```
1607 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1712996"></a>

## boost::numeric::ublas::symmetric_adaptor::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1610 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::symmetric_adaptor::cend1() const
```

AST · строки 1610–1612

```
1611 Возвращает end1 ()
```

<a id="sym-1712997"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1631 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::iterator1::iterator1()
```

AST · строки 1631–1632

```
1631 Инициализирует — : container_reference<self_type> (), it1_ ()
1632 Пустое тело функции.
```

<a id="sym-1712998"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1634 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::symmetric_adaptor::iterator1::iterator1(self_type & m,const subiterator1_type & it1)
```

AST · строки 1634–1635

```
1634 Инициализирует — : container_reference<self_type> (m), it1_ (it1)
1635 Пустое тело функции.
```

<a id="sym-1712999"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1639 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_adaptor::iterator1::operator ++()
```

Границы Ctags · строки 1639–1642

```
1640 Операция — ++ it1_
1641 Возвращает *this
```

<a id="sym-1713000"></a>

## boost::numeric::ublas::symmetric_adaptor::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/symmetric.hpp, строка 1644 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::symmetric_adaptor::iterator1::operator --()
```

Границы Ctags · строки 1644–1647

```
1645 Операция — -- it1_
1646 Возвращает *this
```

