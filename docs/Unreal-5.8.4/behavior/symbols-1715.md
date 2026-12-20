# Записи 1714001–1715000

[По модулям](README.md) · [Предыдущий том](symbols-1714.md) · [Следующий том](symbols-1716.md)

<a id="sym-1714001"></a>

## boost::numeric::ublas::c_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2500 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::c_vector::find_element(size_type i) const
```

AST · строки 2500–2502

```
2501 Возвращает & data_ [i]
```

<a id="sym-1714002"></a>

## boost::numeric::ublas::c_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2506 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_vector::operator () (size_type i) const
```

AST · строки 2506–2509

```
2507 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
2508 Возвращает data_ [i]
```

<a id="sym-1714003"></a>

## boost::numeric::ublas::c_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2511 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_vector::operator () (size_type i)
```

AST · строки 2511–2514

```
2512 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
2513 Возвращает data_ [i]
```

<a id="sym-1714004"></a>

## boost::numeric::ublas::c_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2517 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_vector::operator [] (size_type i) const
```

AST · строки 2517–2519

```
2518 Возвращает (*this) (i)
```

<a id="sym-1714005"></a>

## boost::numeric::ublas::c_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2521 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_vector::operator [] (size_type i)
```

AST · строки 2521–2523

```
2522 Возвращает (*this) (i)
```

<a id="sym-1714006"></a>

## boost::numeric::ublas::c_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2527 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_vector::insert_element(size_type i,const_reference t)
```

AST · строки 2527–2530

```
2528 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
2529 Возвращает (data_ [i] = t)
```

<a id="sym-1714007"></a>

## boost::numeric::ublas::c_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2532 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_vector::erase_element(size_type i)
```

AST · строки 2532–2535

```
2533 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
2534 Записывает в data_ [i] значение value_type/*zero*/()
```

<a id="sym-1714008"></a>

## boost::numeric::ublas::c_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2539 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_vector::clear()
```

AST · строки 2539–2541

```
2540 Вызывает std::fill (data_, data_ + size_, value_type/*zero*/())
```

<a id="sym-1714009"></a>

## boost::numeric::ublas::c_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2548 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator =(c_vector v)
```

Границы Ctags · строки 2548–2551

```
2549 Вызывает assign_temporary(v)
2550 Возвращает *this
```

<a id="sym-1714010"></a>

## boost::numeric::ublas::c_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2554 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator =(const c_vector & v)
```

Границы Ctags · строки 2554–2558

```
2555 Записывает в size_ значение v.size_
2556 Вызывает std::copy (v.data_, v.data_ + v.size_, data_)
2557 Возвращает *this
```

<a id="sym-1714011"></a>

## boost::numeric::ublas::c_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2562 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 2562–2566

```
2563 Вызывает resize (v ().size (), false)
2564 Вызывает assign (v)
2565 Возвращает *this
```

<a id="sym-1714012"></a>

## boost::numeric::ublas::c_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2568 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::assign_temporary(c_vector & v)
```

Границы Ctags · строки 2568–2571

```
2569 Вызывает swap (v)
2570 Возвращает *this
```

<a id="sym-1714013"></a>

## boost::numeric::ublas::c_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2574 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2574–2577

```
2575 Объявляет — self_type temporary (ae);
2576 Возвращает assign_temporary (temporary)
```

<a id="sym-1714014"></a>

## boost::numeric::ublas::c_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2580 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2580–2583

```
2581 Вызывает vector_assign<scalar_assign> (*this, ae)
2582 Возвращает *this
```

<a id="sym-1714015"></a>

## boost::numeric::ublas::c_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2588 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2588–2591

```
2589 Объявляет — self_type temporary (*this + ae);
2590 Возвращает assign_temporary (temporary)
```

<a id="sym-1714016"></a>

## boost::numeric::ublas::c_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2594 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator +=(const vector_container<C> & v)
```

Границы Ctags · строки 2594–2597

```
2595 Вызывает plus_assign (v)
2596 Возвращает *this
```

<a id="sym-1714017"></a>

## boost::numeric::ublas::c_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2600 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2600–2603

```
2601 Вызывает vector_assign<scalar_plus_assign> ( *this, ae)
2602 Возвращает *this
```

<a id="sym-1714018"></a>

## boost::numeric::ublas::c_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2606 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2606–2609

```
2607 Объявляет — self_type temporary (*this - ae);
2608 Возвращает assign_temporary (temporary)
```

<a id="sym-1714019"></a>

## boost::numeric::ublas::c_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2612 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator -=(const vector_container<C> & v)
```

Границы Ctags · строки 2612–2615

```
2613 Вызывает minus_assign (v)
2614 Возвращает *this
```

<a id="sym-1714020"></a>

## boost::numeric::ublas::c_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2618 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2618–2621

```
2619 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
2620 Возвращает *this
```

<a id="sym-1714021"></a>

## boost::numeric::ublas::c_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2624 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator *=(const AT & at)
```

Границы Ctags · строки 2624–2627

```
2625 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
2626 Возвращает *this
```

<a id="sym-1714022"></a>

## boost::numeric::ublas::c_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2630 · function

```
BOOST_UBLAS_INLINE c_vector & boost::numeric::ublas::c_vector::operator /=(const AT & at)
```

Границы Ctags · строки 2630–2633

```
2631 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
2632 Возвращает *this
```

<a id="sym-1714023"></a>

## boost::numeric::ublas::c_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2637 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_vector::swap(c_vector & v)
```

AST · строки 2637–2643

```
2638 Если (this != &v)
2639   Вызывает BOOST_UBLAS_CHECK (size_ == v.size_, bad_size ())
2640   Вызывает std::swap (size_, v.size_)
2641   Вызывает std::swap_ranges (data_, data_ + size_, v.data_)
```

<a id="sym-1714024"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2645 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(c_vector & v1,c_vector & v2)
```

AST · строки 2645–2647

```
2646 Вызывает v1.swap (v2)
```

<a id="sym-1714025"></a>

## boost::numeric::ublas::c_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2666 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_vector::find(size_type i) const
```

AST · строки 2666–2672

```
2667 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_INDEXED_ITERATOR
2668   Возвращает const_iterator (*this, &data_ [i])
2669   Ветка препроцессора — #else
2670     Возвращает const_iterator (*this, i)
```

<a id="sym-1714026"></a>

## boost::numeric::ublas::c_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2674 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::c_vector::find(size_type i)
```

AST · строки 2674–2680

```
2675 Ветка препроцессора — #ifndef BOOST_UBLAS_USE_INDEXED_ITERATOR
2676   Возвращает iterator (*this, &data_ [i])
2677   Ветка препроцессора — #else
2678     Возвращает iterator (*this, i)
```

<a id="sym-1714027"></a>

## boost::numeric::ublas::c_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2695 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::const_iterator::const_iterator()
```

AST · строки 2695–2696

```
2695 Инициализирует — : container_const_reference<self_type> (), it_ ()
2696 Пустое тело функции.
```

<a id="sym-1714028"></a>

## boost::numeric::ublas::c_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2698 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::const_iterator::const_iterator(const self_type & v,const const_subiterator_type & it)
```

AST · строки 2698–2699

```
2698 Инициализирует — : container_const_reference<self_type> (v), it_ (it)
2699 Пустое тело функции.
```

<a id="sym-1714029"></a>

## boost::numeric::ublas::c_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2701 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 2701–2702

```
2701 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
2702 Пустое тело функции.
```

<a id="sym-1714030"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2706 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::c_vector::const_iterator::operator ++()
```

Границы Ctags · строки 2706–2709

```
2707 Операция — ++ it_
2708 Возвращает *this
```

<a id="sym-1714031"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2711 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::c_vector::const_iterator::operator --()
```

Границы Ctags · строки 2711–2714

```
2712 Операция — -- it_
2713 Возвращает *this
```

<a id="sym-1714032"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2716 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::c_vector::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 2716–2719

```
2717 Обновляет it_ операцией += с n
2718 Возвращает *this
```

<a id="sym-1714033"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2721 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::c_vector::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 2721–2724

```
2722 Обновляет it_ операцией -= с n
2723 Возвращает *this
```

<a id="sym-1714034"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2726 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::c_vector::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 2726–2729

```
2727 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2728 Возвращает it_ - it.it_
```

<a id="sym-1714035"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2733 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_vector::const_iterator::operator *() const
```

AST · строки 2733–2736

```
2734 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
2735 Возвращает *it_
```

<a id="sym-1714036"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2738 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_vector::const_iterator::operator [] (difference_type n) const
```

AST · строки 2738–2740

```
2739 Возвращает *(it_ + n)
```

<a id="sym-1714037"></a>

## boost::numeric::ublas::c_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2744 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_vector::const_iterator::index() const
```

AST · строки 2744–2748

```
2745 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
2746 Объявляет — const self_type &v = (*this) ();
2747 Возвращает it_ - v.begin ().it_
```

<a id="sym-1714038"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2752 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::c_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 2752–2756

```
2753 Вызывает container_const_reference<self_type>::assign (&it ())
2754 Записывает в it_ значение it.it_
2755 Возвращает *this
```

<a id="sym-1714039"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2760 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 2760–2763

```
2761 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2762 Возвращает it_ == it.it_
```

<a id="sym-1714040"></a>

## boost::numeric::ublas::c_vector::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2765 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_vector::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 2765–2768

```
2766 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2767 Возвращает it_ < it.it_
```

<a id="sym-1714041"></a>

## boost::numeric::ublas::c_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2778 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_vector::begin() const
```

AST · строки 2778–2780

```
2779 Возвращает find (0)
```

<a id="sym-1714042"></a>

## boost::numeric::ublas::c_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2782 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_vector::cbegin() const
```

AST · строки 2782–2784

```
2783 Возвращает begin ()
```

<a id="sym-1714043"></a>

## boost::numeric::ublas::c_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2786 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_vector::end() const
```

AST · строки 2786–2788

```
2787 Возвращает find (size_)
```

<a id="sym-1714044"></a>

## boost::numeric::ublas::c_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2790 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::c_vector::cend() const
```

AST · строки 2790–2792

```
2791 Возвращает end ()
```

<a id="sym-1714045"></a>

## boost::numeric::ublas::c_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2807 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::iterator::iterator()
```

AST · строки 2807–2808

```
2807 Инициализирует — : container_reference<self_type> (), it_ ()
2808 Пустое тело функции.
```

<a id="sym-1714046"></a>

## boost::numeric::ublas::c_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2810 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_vector::iterator::iterator(self_type & v,const subiterator_type & it)
```

AST · строки 2810–2811

```
2810 Инициализирует — : container_reference<self_type> (v), it_ (it)
2811 Пустое тело функции.
```

<a id="sym-1714047"></a>

## boost::numeric::ublas::c_vector::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2815 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::c_vector::iterator::operator ++()
```

Границы Ctags · строки 2815–2818

```
2816 Операция — ++ it_
2817 Возвращает *this
```

<a id="sym-1714048"></a>

## boost::numeric::ublas::c_vector::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2820 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::c_vector::iterator::operator --()
```

Границы Ctags · строки 2820–2823

```
2821 Операция — -- it_
2822 Возвращает *this
```

<a id="sym-1714049"></a>

## boost::numeric::ublas::c_vector::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2825 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::c_vector::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 2825–2828

```
2826 Обновляет it_ операцией += с n
2827 Возвращает *this
```

<a id="sym-1714050"></a>

## boost::numeric::ublas::c_vector::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2830 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::c_vector::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 2830–2833

```
2831 Обновляет it_ операцией -= с n
2832 Возвращает *this
```

<a id="sym-1714051"></a>

## boost::numeric::ublas::c_vector::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2835 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::c_vector::iterator::operator -(const iterator & it) const
```

AST · строки 2835–2838

```
2836 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2837 Возвращает it_ - it.it_
```

<a id="sym-1714052"></a>

## boost::numeric::ublas::c_vector::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2842 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_vector::iterator::operator *() const
```

AST · строки 2842–2845

```
2843 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
2844 Возвращает *it_
```

<a id="sym-1714053"></a>

## boost::numeric::ublas::c_vector::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2847 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_vector::iterator::operator [] (difference_type n) const
```

AST · строки 2847–2849

```
2848 Возвращает *(it_ + n)
```

<a id="sym-1714054"></a>

## boost::numeric::ublas::c_vector::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2853 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_vector::iterator::index() const
```

AST · строки 2853–2858

```
2854 Вызывает BOOST_UBLAS_CHECK (it_ >= (*this) ().begin ().it_ && it_ < (*this) ().end ().it_, bad_index ())
2856 Объявляет — self_type &v = (*this) ();
2857 Возвращает it_ - v.begin ().it_
```

<a id="sym-1714055"></a>

## boost::numeric::ublas::c_vector::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2862 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::c_vector::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 2862–2866

```
2863 Вызывает container_reference<self_type>::assign (&it ())
2864 Записывает в it_ значение it.it_
2865 Возвращает *this
```

<a id="sym-1714056"></a>

## boost::numeric::ublas::c_vector::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2870 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_vector::iterator::operator ==(const iterator & it) const
```

AST · строки 2870–2873

```
2871 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2872 Возвращает it_ == it.it_
```

<a id="sym-1714057"></a>

## boost::numeric::ublas::c_vector::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2875 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_vector::iterator::operator <(const iterator & it) const
```

AST · строки 2875–2878

```
2876 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2877 Возвращает it_ < it.it_
```

<a id="sym-1714058"></a>

## boost::numeric::ublas::c_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2888 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::c_vector::begin()
```

AST · строки 2888–2890

```
2889 Возвращает find (0)
```

<a id="sym-1714059"></a>

## boost::numeric::ublas::c_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2892 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::c_vector::end()
```

AST · строки 2892–2894

```
2893 Возвращает find (size_)
```

<a id="sym-1714060"></a>

## boost::numeric::ublas::c_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2901 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::c_vector::rbegin() const
```

AST · строки 2901–2903

```
2902 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714061"></a>

## boost::numeric::ublas::c_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2905 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::c_vector::crbegin() const
```

AST · строки 2905–2907

```
2906 Возвращает rbegin ()
```

<a id="sym-1714062"></a>

## boost::numeric::ublas::c_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2909 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::c_vector::rend() const
```

AST · строки 2909–2911

```
2910 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714063"></a>

## boost::numeric::ublas::c_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2913 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::c_vector::crend() const
```

AST · строки 2913–2915

```
2914 Возвращает rend ()
```

<a id="sym-1714064"></a>

## boost::numeric::ublas::c_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2917 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::c_vector::rbegin()
```

AST · строки 2917–2919

```
2918 Возвращает reverse_iterator (end ())
```

<a id="sym-1714065"></a>

## boost::numeric::ublas::c_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2921 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::c_vector::rend()
```

AST · строки 2921–2923

```
2922 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714066"></a>

## boost::numeric::ublas::c_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector.hpp, строка 2927 · function

```
void boost::numeric::ublas::c_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 2927–2938

```
2928 Объявляет — serialization::collection_size_type s (size_);
2929 Операция — ar & serialization::make_nvp("size",s)
2932 Если (Archive::is_loading::value)
2933   Если (s > N)
2933     Вызывает bad_size("too large size in bounded_vector::load()\n").raise()
2934   Записывает в size_ значение s
2937 Операция — ar & serialization::make_nvp("data",data_)
```

<a id="sym-1714067"></a>

## boost::numeric::ublas::vector_reference::vector_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 49 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_reference::vector_reference(referred_type & e)
```

AST · строки 49–50

```
49 Инициализирует — : e_ (e)
50 Пустое тело функции.
```

<a id="sym-1714068"></a>

## boost::numeric::ublas::vector_reference::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 54 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_reference::size() const
```

AST · строки 54–56

```
55 Возвращает expression ().size ()
```

<a id="sym-1714069"></a>

## boost::numeric::ublas::vector_reference::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 61 · function

```
BOOST_UBLAS_INLINE const referred_type & boost::numeric::ublas::vector_reference::expression() const
```

Границы Ctags · строки 61–63

```
62 Возвращает e_
```

<a id="sym-1714070"></a>

## boost::numeric::ublas::vector_reference::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 65 · function

```
BOOST_UBLAS_INLINE referred_type & boost::numeric::ublas::vector_reference::expression()
```

Границы Ctags · строки 65–67

```
66 Возвращает e_
```

<a id="sym-1714071"></a>

## boost::numeric::ublas::vector_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 73 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_reference::operator () (size_type i) const
```

AST · строки 73–75

```
74 Возвращает expression () (i)
```

<a id="sym-1714072"></a>

## boost::numeric::ublas::vector_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 77 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_reference::operator () (size_type i)
```

AST · строки 77–79

```
78 Возвращает expression () (i)
```

<a id="sym-1714073"></a>

## boost::numeric::ublas::vector_reference::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 82 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_reference::operator [] (size_type i) const
```

AST · строки 82–84

```
83 Возвращает expression () [i]
```

<a id="sym-1714074"></a>

## boost::numeric::ublas::vector_reference::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 86 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_reference::operator [] (size_type i)
```

AST · строки 86–88

```
87 Возвращает expression () [i]
```

<a id="sym-1714075"></a>

## boost::numeric::ublas::vector_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 103 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::operator =(const vector_reference & v)
```

Границы Ctags с фрагментами · строки 103–106

```
104 Вызывает expression ().operator = (v)
105 Возвращает *this
```

<a id="sym-1714076"></a>

## boost::numeric::ublas::vector_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 109 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 109–112

```
110 Вызывает expression ().operator = (ae)
111 Возвращает *this
```

<a id="sym-1714077"></a>

## boost::numeric::ublas::vector_reference::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 115 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 115–118

```
116 Вызывает expression ().assign (ae)
117 Возвращает *this
```

<a id="sym-1714078"></a>

## boost::numeric::ublas::vector_reference::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 121 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 121–124

```
122 Вызывает expression ().operator += (ae)
123 Возвращает *this
```

<a id="sym-1714079"></a>

## boost::numeric::ublas::vector_reference::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 127 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 127–130

```
128 Вызывает expression ().plus_assign (ae)
129 Возвращает *this
```

<a id="sym-1714080"></a>

## boost::numeric::ublas::vector_reference::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 133 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 133–136

```
134 Вызывает expression ().operator -= (ae)
135 Возвращает *this
```

<a id="sym-1714081"></a>

## boost::numeric::ublas::vector_reference::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 139 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 139–142

```
140 Вызывает expression ().minus_assign (ae)
141 Возвращает *this
```

<a id="sym-1714082"></a>

## boost::numeric::ublas::vector_reference::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 145 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::operator *=(const AT & at)
```

Границы Ctags с фрагментами · строки 145–148

```
146 Вызывает expression ().operator *= (at)
147 Возвращает *this
```

<a id="sym-1714083"></a>

## boost::numeric::ublas::vector_reference::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 151 · function

```
BOOST_UBLAS_INLINE vector_reference & boost::numeric::ublas::vector_reference::operator /=(const AT & at)
```

Границы Ctags с фрагментами · строки 151–154

```
152 Вызывает expression ().operator /= (at)
153 Возвращает *this
```

<a id="sym-1714084"></a>

## boost::numeric::ublas::vector_reference::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 158 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_reference::swap(vector_reference & v)
```

AST · строки 158–160

```
159 Вызывает expression ().swap (v.expression ())
```

<a id="sym-1714085"></a>

## boost::numeric::ublas::vector_reference::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 164 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_reference::same_closure(const vector_reference & vr) const
```

AST · строки 164–166

```
165 Возвращает &(*this).e_ == &vr.e_
```

<a id="sym-1714086"></a>

## boost::numeric::ublas::vector_reference::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 176 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_reference::find(size_type i) const
```

AST · строки 176–178

```
177 Возвращает expression ().find (i)
```

<a id="sym-1714087"></a>

## boost::numeric::ublas::vector_reference::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 180 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_reference::find(size_type i)
```

AST · строки 180–182

```
181 Возвращает expression ().find (i)
```

<a id="sym-1714088"></a>

## boost::numeric::ublas::vector_reference::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 187 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_reference::begin() const
```

AST · строки 187–189

```
188 Возвращает expression ().begin ()
```

<a id="sym-1714089"></a>

## boost::numeric::ublas::vector_reference::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 191 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_reference::cbegin() const
```

AST · строки 191–193

```
192 Возвращает begin ()
```

<a id="sym-1714090"></a>

## boost::numeric::ublas::vector_reference::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 195 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_reference::end() const
```

AST · строки 195–197

```
196 Возвращает expression ().end ()
```

<a id="sym-1714091"></a>

## boost::numeric::ublas::vector_reference::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 199 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_reference::cend() const
```

AST · строки 199–201

```
200 Возвращает end ()
```

<a id="sym-1714092"></a>

## boost::numeric::ublas::vector_reference::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 204 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_reference::begin()
```

AST · строки 204–206

```
205 Возвращает expression ().begin ()
```

<a id="sym-1714093"></a>

## boost::numeric::ublas::vector_reference::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 208 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_reference::end()
```

AST · строки 208–210

```
209 Возвращает expression ().end ()
```

<a id="sym-1714094"></a>

## boost::numeric::ublas::vector_reference::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 217 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_reference::rbegin() const
```

AST · строки 217–219

```
218 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714095"></a>

## boost::numeric::ublas::vector_reference::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 221 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_reference::crbegin() const
```

AST · строки 221–223

```
222 Возвращает rbegin ()
```

<a id="sym-1714096"></a>

## boost::numeric::ublas::vector_reference::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 225 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_reference::rend() const
```

AST · строки 225–227

```
226 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714097"></a>

## boost::numeric::ublas::vector_reference::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 229 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_reference::crend() const
```

AST · строки 229–231

```
230 Возвращает rend ()
```

<a id="sym-1714098"></a>

## boost::numeric::ublas::vector_reference::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 234 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_reference::rbegin()
```

AST · строки 234–236

```
235 Возвращает reverse_iterator (end ())
```

<a id="sym-1714099"></a>

## boost::numeric::ublas::vector_reference::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 238 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_reference::rend()
```

AST · строки 238–240

```
239 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714100"></a>

## boost::numeric::ublas::vector_unary::vector_unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 277 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_unary::vector_unary(expression_type & e)
```

AST · строки 277–278

```
277 Инициализирует — : e_ (e)
278 Пустое тело функции.
```

<a id="sym-1714101"></a>

## boost::numeric::ublas::vector_unary::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 282 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_unary::size() const
```

AST · строки 282–284

```
283 Возвращает e_.size ()
```

<a id="sym-1714102"></a>

## boost::numeric::ublas::vector_unary::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 289 · function

```
BOOST_UBLAS_INLINE const expression_closure_type & boost::numeric::ublas::vector_unary::expression() const
```

Границы Ctags · строки 289–291

```
290 Возвращает e_
```

<a id="sym-1714103"></a>

## boost::numeric::ublas::vector_unary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 296 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_unary::operator () (size_type i) const
```

AST · строки 296–298

```
297 Возвращает functor_type::apply (e_ (i))
```

<a id="sym-1714104"></a>

## boost::numeric::ublas::vector_unary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 300 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_unary::operator () (size_type i)
```

AST · строки 300–303

```
301 Вызывает BOOST_STATIC_ASSERT ((boost::is_same<functor_type, scalar_identity<value_type > >::value))
302 Возвращает e_ (i)
```

<a id="sym-1714105"></a>

## boost::numeric::ublas::vector_unary::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 306 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_unary::operator [] (size_type i) const
```

AST · строки 306–308

```
307 Возвращает functor_type::apply (e_ [i])
```

<a id="sym-1714106"></a>

## boost::numeric::ublas::vector_unary::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 310 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_unary::operator [] (size_type i)
```

AST · строки 310–313

```
311 Вызывает BOOST_STATIC_ASSERT ((boost::is_same<functor_type, scalar_identity<value_type > >::value))
312 Возвращает e_ [i]
```

<a id="sym-1714107"></a>

## boost::numeric::ublas::vector_unary::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 317 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_unary::same_closure(const vector_unary & vu) const
```

AST · строки 317–319

```
318 Возвращает (*this).expression ().same_closure (vu.expression ())
```

<a id="sym-1714108"></a>

## boost::numeric::ublas::vector_unary::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 337 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_unary::find(size_type i) const
```

AST · строки 337–344

```
338 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
339   Объявляет — const_subiterator_type it (e_.find (i));
340   Возвращает const_iterator (*this, it.index ())
341   Ветка препроцессора — #else
342     Возвращает const_iterator (*this, e_.find (i))
```

<a id="sym-1714109"></a>

## boost::numeric::ublas::vector_unary::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 363 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_unary::const_iterator::const_iterator()
```

AST · строки 363–364

```
363 Инициализирует — : container_const_reference<self_type> (), it_ ()
364 Пустое тело функции.
```

<a id="sym-1714110"></a>

## boost::numeric::ublas::vector_unary::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 366 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_unary::const_iterator::const_iterator(const self_type & vu,const const_subiterator_type & it)
```

AST · строки 366–367

```
366 Инициализирует — : container_const_reference<self_type> (vu), it_ (it)
367 Пустое тело функции.
```

<a id="sym-1714111"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 371 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_unary::const_iterator::operator ++()
```

Границы Ctags · строки 371–374

```
372 Операция — ++ it_
373 Возвращает *this
```

<a id="sym-1714112"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 376 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_unary::const_iterator::operator --()
```

Границы Ctags · строки 376–379

```
377 Операция — -- it_
378 Возвращает *this
```

<a id="sym-1714113"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 381 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_unary::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 381–384

```
382 Обновляет it_ операцией += с n
383 Возвращает *this
```

<a id="sym-1714114"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 386 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_unary::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 386–389

```
387 Обновляет it_ операцией -= с n
388 Возвращает *this
```

<a id="sym-1714115"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 391 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_unary::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 391–394

```
392 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
393 Возвращает it_ - it.it_
```

<a id="sym-1714116"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 398 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_unary::const_iterator::operator *() const
```

AST · строки 398–400

```
399 Возвращает functor_type::apply (*it_)
```

<a id="sym-1714117"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 402 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_unary::const_iterator::operator [] (difference_type n) const
```

AST · строки 402–404

```
403 Возвращает *(*this + n)
```

<a id="sym-1714118"></a>

## boost::numeric::ublas::vector_unary::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 408 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_unary::const_iterator::index() const
```

AST · строки 408–410

```
409 Возвращает it_.index ()
```

<a id="sym-1714119"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 414 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_unary::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 414–418

```
415 Вызывает container_const_reference<self_type>::assign (&it ())
416 Записывает в it_ значение it.it_
417 Возвращает *this
```

<a id="sym-1714120"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 422 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_unary::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 422–425

```
423 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
424 Возвращает it_ == it.it_
```

<a id="sym-1714121"></a>

## boost::numeric::ublas::vector_unary::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 427 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_unary::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 427–430

```
428 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
429 Возвращает it_ < it.it_
```

<a id="sym-1714122"></a>

## boost::numeric::ublas::vector_unary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 438 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_unary::begin() const
```

AST · строки 438–440

```
439 Возвращает find (0)
```

<a id="sym-1714123"></a>

## boost::numeric::ublas::vector_unary::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 442 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_unary::cbegin() const
```

AST · строки 442–444

```
443 Возвращает begin ()
```

<a id="sym-1714124"></a>

## boost::numeric::ublas::vector_unary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 446 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_unary::end() const
```

AST · строки 446–448

```
447 Возвращает find (size ())
```

<a id="sym-1714125"></a>

## boost::numeric::ublas::vector_unary::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 450 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_unary::cend() const
```

AST · строки 450–452

```
451 Возвращает end ()
```

<a id="sym-1714126"></a>

## boost::numeric::ublas::vector_unary::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 458 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_unary::rbegin() const
```

AST · строки 458–460

```
459 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714127"></a>

## boost::numeric::ublas::vector_unary::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 462 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_unary::crbegin() const
```

AST · строки 462–464

```
463 Возвращает rbegin ()
```

<a id="sym-1714128"></a>

## boost::numeric::ublas::vector_unary::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_unary::rend() const
```

AST · строки 466–468

```
467 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714129"></a>

## boost::numeric::ublas::vector_unary::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_unary::crend() const
```

AST · строки 470–472

```
471 Возвращает rend ()
```

<a id="sym-1714130"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 493 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_negate<typename E::value_type>>::result_type boost::numeric::ublas::operator -(const vector_expression<E> & e)
```

AST · строки 493–496

```
494 Операция — typedef typename vector_unary_traits<E, scalar_negate<typename E::value_type> >::expression_type expression_type;
495 Возвращает expression_type (e ())
```

<a id="sym-1714131"></a>

## boost::numeric::ublas::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 502 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_conj<typename E::value_type>>::result_type boost::numeric::ublas::conj(const vector_expression<E> & e)
```

AST · строки 502–505

```
503 Операция — typedef typename vector_unary_traits<E, scalar_conj<typename E::value_type> >::expression_type expression_type;
504 Возвращает expression_type (e ())
```

<a id="sym-1714132"></a>

## boost::numeric::ublas::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 511 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_real<typename E::value_type>>::result_type boost::numeric::ublas::real(const vector_expression<E> & e)
```

AST · строки 511–514

```
512 Операция — typedef typename vector_unary_traits<E, scalar_real<typename E::value_type> >::expression_type expression_type;
513 Возвращает expression_type (e ())
```

<a id="sym-1714133"></a>

## boost::numeric::ublas::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 520 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_imag<typename E::value_type>>::result_type boost::numeric::ublas::imag(const vector_expression<E> & e)
```

AST · строки 520–523

```
521 Операция — typedef typename vector_unary_traits<E, scalar_imag<typename E::value_type> >::expression_type expression_type;
522 Возвращает expression_type (e ())
```

<a id="sym-1714134"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 529 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<const E,scalar_identity<typename E::value_type>>::result_type boost::numeric::ublas::trans(const vector_expression<E> & e)
```

AST · строки 529–532

```
530 Операция — typedef typename vector_unary_traits<const E, scalar_identity<typename E::value_type> >::expression_type expression_type;
531 Возвращает expression_type (e ())
```

<a id="sym-1714135"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 536 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_identity<typename E::value_type>>::result_type boost::numeric::ublas::trans(vector_expression<E> & e)
```

AST · строки 536–539

```
537 Операция — typedef typename vector_unary_traits<E, scalar_identity<typename E::value_type> >::expression_type expression_type;
538 Возвращает expression_type (e ())
```

<a id="sym-1714136"></a>

## boost::numeric::ublas::herm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 545 · function

```
BOOST_UBLAS_INLINE typename vector_unary_traits<E,scalar_conj<typename E::value_type>>::result_type boost::numeric::ublas::herm(const vector_expression<E> & e)
```

AST · строки 545–548

```
546 Операция — typedef typename vector_unary_traits<E, scalar_conj<typename E::value_type> >::expression_type expression_type;
547 Возвращает expression_type (e ())
```

<a id="sym-1714137"></a>

## boost::numeric::ublas::vector_binary::vector_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 575 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary::vector_binary(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 575–576

```
575 Инициализирует — : e1_ (e1), e2_ (e2)
576 Пустое тело функции.
```

<a id="sym-1714138"></a>

## boost::numeric::ublas::vector_binary::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 580 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_binary::size() const
```

AST · строки 580–582

```
581 Возвращает BOOST_UBLAS_SAME (e1_.size (), e2_.size ())
```

<a id="sym-1714139"></a>

## boost::numeric::ublas::vector_binary::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 587 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::vector_binary::expression1() const
```

Границы Ctags · строки 587–589

```
588 Возвращает e1_
```

<a id="sym-1714140"></a>

## boost::numeric::ublas::vector_binary::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 591 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::vector_binary::expression2() const
```

Границы Ctags · строки 591–593

```
592 Возвращает e2_
```

<a id="sym-1714141"></a>

## boost::numeric::ublas::vector_binary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 598 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary::operator () (size_type i) const
```

AST · строки 598–600

```
599 Возвращает functor_type::apply (e1_ (i), e2_ (i))
```

<a id="sym-1714142"></a>

## boost::numeric::ublas::vector_binary::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 603 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary::operator [] (size_type i) const
```

AST · строки 603–605

```
604 Возвращает functor_type::apply (e1_ [i], e2_ [i])
```

<a id="sym-1714143"></a>

## boost::numeric::ublas::vector_binary::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 609 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary::same_closure(const vector_binary & vb) const
```

AST · строки 609–612

```
610 Возвращает (*this).expression1 ().same_closure (vb.expression1 ()) && (*this).expression2 ().same_closure (vb.expression2 ())
```

<a id="sym-1714144"></a>

## boost::numeric::ublas::vector_binary::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 633 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary::find(size_type i) const
```

AST · строки 633–645

```
634 Объявляет — const_subiterator1_type it1 (e1_.find (i));
635 Объявляет — const_subiterator1_type it1_end (e1_.find (size ()));
636 Объявляет — const_subiterator2_type it2 (e2_.find (i));
637 Объявляет — const_subiterator2_type it2_end (e2_.find (size ()));
638 Записывает в i значение (std::min) (it1 != it1_end ? it1.index () : size (), it2 != it2_end ? it2.index () : size ())
640 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
641   Возвращает const_iterator (*this, i)
642   Ветка препроцессора — #else
643     Возвращает const_iterator (*this, i, it1, it1_end, it2, it2_end)
```

<a id="sym-1714145"></a>

## boost::numeric::ublas::vector_binary::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 666 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary::const_iterator::const_iterator()
```

AST · строки 666–667

```
666 Инициализирует — : container_const_reference<self_type> (), i_ (), it1_ (), it1_end_ (), it2_ (), it2_end_ ()
667 Пустое тело функции.
```

<a id="sym-1714146"></a>

## boost::numeric::ublas::vector_binary::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 669 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary::const_iterator::const_iterator(const self_type & vb,size_type i,const const_subiterator1_type & it1,const const_subiterator1_type & it1_end,const const_subiterator2_type & it2,const const_subiterator2_type & it2_end)
```

AST · строки 669–672

```
671 Инициализирует — : container_const_reference<self_type> (vb), i_ (i), it1_ (it1), it1_end_ (it1_end), it2_ (it2), it2_end_ (it2_end)
672 Пустое тело функции.
```

<a id="sym-1714147"></a>

## boost::numeric::ublas::vector_binary::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 677 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::increment(dense_random_access_iterator_tag)
```

AST · строки 677–679

```
678 Операция — ++ i_
678 Операция — ++ it1_
678 Операция — ++ it2_
```

<a id="sym-1714148"></a>

## boost::numeric::ublas::vector_binary::const_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 681 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::decrement(dense_random_access_iterator_tag)
```

AST · строки 681–683

```
682 Операция — -- i_
682 Операция — -- it1_
682 Операция — -- it2_
```

<a id="sym-1714149"></a>

## boost::numeric::ublas::vector_binary::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 685 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::increment(dense_random_access_iterator_tag,difference_type n)
```

AST · строки 685–687

```
686 Обновляет i_ операцией += с n
686 Обновляет it1_ операцией += с n
686 Обновляет it2_ операцией += с n
```

<a id="sym-1714150"></a>

## boost::numeric::ublas::vector_binary::const_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 689 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::decrement(dense_random_access_iterator_tag,difference_type n)
```

AST · строки 689–691

```
690 Обновляет i_ операцией -= с n
690 Обновляет it1_ операцией -= с n
690 Обновляет it2_ операцией -= с n
```

<a id="sym-1714151"></a>

## boost::numeric::ublas::vector_binary::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 693 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_binary::const_iterator::dereference(dense_random_access_iterator_tag) const
```

AST · строки 693–695

```
694 Возвращает functor_type::apply (*it1_, *it2_)
```

<a id="sym-1714152"></a>

## boost::numeric::ublas::vector_binary::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 699 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::increment(packed_random_access_iterator_tag)
```

AST · строки 699–707

```
700 Если (it1_ != it1_end_)
701   Если (it1_.index () <= i_)
702     Операция — ++ it1_
703 Если (it2_ != it2_end_)
704   Если (it2_.index () <= i_)
705     Операция — ++ it2_
706 Операция — ++ i_
```

<a id="sym-1714153"></a>

## boost::numeric::ublas::vector_binary::const_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 709 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::decrement(packed_random_access_iterator_tag)
```

AST · строки 709–717

```
710 Если (it1_ != it1_end_)
711   Если (i_ <= it1_.index ())
712     Операция — -- it1_
713 Если (it2_ != it2_end_)
714   Если (i_ <= it2_.index ())
715     Операция — -- it2_
716 Операция — -- i_
```

<a id="sym-1714154"></a>

## boost::numeric::ublas::vector_binary::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 719 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::increment(packed_random_access_iterator_tag,difference_type n)
```

AST · строки 719–728

```
720 Цикл с условием — while (n > 0)
721   Вызывает increment (packed_random_access_iterator_tag ())
722   Операция — --n
724 Цикл с условием — while (n < 0)
725   Вызывает decrement (packed_random_access_iterator_tag ())
726   Операция — ++n
```

<a id="sym-1714155"></a>

## boost::numeric::ublas::vector_binary::const_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 730 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::decrement(packed_random_access_iterator_tag,difference_type n)
```

AST · строки 730–739

```
731 Цикл с условием — while (n > 0)
732   Вызывает decrement (packed_random_access_iterator_tag ())
733   Операция — --n
735 Цикл с условием — while (n < 0)
736   Вызывает increment (packed_random_access_iterator_tag ())
737   Операция — ++n
```

<a id="sym-1714156"></a>

## boost::numeric::ublas::vector_binary::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 741 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_binary::const_iterator::dereference(packed_random_access_iterator_tag) const
```

AST с фрагментами · строки 741–751

```
742 Объявляет — typename E1::value_type t1 = typename E1::value_type/*zero*/();
743 Если (it1_ != it1_end_)
744   Если (it1_.index () == i_)
745     Записывает в t1 значение *it1_
746 Объявляет — typename E2::value_type t2 = typename E2::value_type/*zero*/();
747 Если (it2_ != it2_end_)
748   Если (it2_.index () == i_)
749     Записывает в t2 значение *it2_
750 Возвращает functor_type::apply (t1, t2)
```

<a id="sym-1714157"></a>

## boost::numeric::ublas::vector_binary::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 755 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::increment(sparse_bidirectional_iterator_tag)
```

AST · строки 755–771

```
756 Объявляет — size_type index1 = (*this) ().size ();
757 Если (it1_ != it1_end_)
758   Если (it1_.index () <= i_)
759     Операция — ++ it1_
760   Если (it1_ != it1_end_)
761     Записывает в index1 значение it1_.index ()
763 Объявляет — size_type index2 = (*this) ().size ();
764 Если (it2_ != it2_end_)
765   Если (it2_.index () <= i_)
766     Операция — ++ it2_
767   Если (it2_ != it2_end_)
768     Записывает в index2 значение it2_.index ()
770 Записывает в i_ значение (std::min) (index1, index2)
```

<a id="sym-1714158"></a>

## boost::numeric::ublas::vector_binary::const_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 773 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::decrement(sparse_bidirectional_iterator_tag)
```

AST · строки 773–789

```
774 Объявляет — size_type index1 = (*this) ().size ();
775 Если (it1_ != it1_end_)
776   Если (i_ <= it1_.index ())
777     Операция — -- it1_
778   Если (it1_ != it1_end_)
779     Записывает в index1 значение it1_.index ()
781 Объявляет — size_type index2 = (*this) ().size ();
782 Если (it2_ != it2_end_)
783   Если (i_ <= it2_.index ())
784     Операция — -- it2_
785   Если (it2_ != it2_end_)
786     Записывает в index2 значение it2_.index ()
788 Записывает в i_ значение (std::max) (index1, index2)
```

<a id="sym-1714159"></a>

## boost::numeric::ublas::vector_binary::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 791 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::increment(sparse_bidirectional_iterator_tag,difference_type n)
```

AST · строки 791–800

```
792 Цикл с условием — while (n > 0)
793   Вызывает increment (sparse_bidirectional_iterator_tag ())
794   Операция — --n
796 Цикл с условием — while (n < 0)
797   Вызывает decrement (sparse_bidirectional_iterator_tag ())
798   Операция — ++n
```

<a id="sym-1714160"></a>

## boost::numeric::ublas::vector_binary::const_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 802 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_binary::const_iterator::decrement(sparse_bidirectional_iterator_tag,difference_type n)
```

AST · строки 802–811

```
803 Цикл с условием — while (n > 0)
804   Вызывает decrement (sparse_bidirectional_iterator_tag ())
805   Операция — --n
807 Цикл с условием — while (n < 0)
808   Вызывает increment (sparse_bidirectional_iterator_tag ())
809   Операция — ++n
```

<a id="sym-1714161"></a>

## boost::numeric::ublas::vector_binary::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 813 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_binary::const_iterator::dereference(sparse_bidirectional_iterator_tag) const
```

AST с фрагментами · строки 813–823

```
814 Объявляет — typename E1::value_type t1 = typename E1::value_type/*zero*/();
815 Если (it1_ != it1_end_)
816   Если (it1_.index () == i_)
817     Записывает в t1 значение *it1_
818 Объявляет — typename E2::value_type t2 = typename E2::value_type/*zero*/();
819 Если (it2_ != it2_end_)
820   Если (it2_.index () == i_)
821     Записывает в t2 значение *it2_
822 Возвращает static_cast<value_type>(functor_type::apply (t1, t2))
```

<a id="sym-1714162"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 828 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary::const_iterator::operator ++()
```

Границы Ctags · строки 828–831

```
829 Вызывает increment (iterator_category ())
830 Возвращает *this
```

<a id="sym-1714163"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 833 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary::const_iterator::operator --()
```

Границы Ctags · строки 833–836

```
834 Вызывает decrement (iterator_category ())
835 Возвращает *this
```

<a id="sym-1714164"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 838 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 838–841

```
839 Вызывает increment (iterator_category (), n)
840 Возвращает *this
```

<a id="sym-1714165"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 843 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 843–846

```
844 Вызывает decrement (iterator_category (), n)
845 Возвращает *this
```

<a id="sym-1714166"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 848 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_binary::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 848–851

```
849 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
850 Возвращает index () - it.index ()
```

<a id="sym-1714167"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 855 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary::const_iterator::operator *() const
```

AST · строки 855–857

```
856 Возвращает dereference (iterator_category ())
```

<a id="sym-1714168"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 859 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary::const_iterator::operator [] (difference_type n) const
```

AST · строки 859–861

```
860 Возвращает *(*this + n)
```

<a id="sym-1714169"></a>

## boost::numeric::ublas::vector_binary::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 865 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_binary::const_iterator::index() const
```

AST · строки 865–867

```
866 Возвращает i_
```

<a id="sym-1714170"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 871 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 871–879

```
872 Вызывает container_const_reference<self_type>::assign (&it ())
873 Записывает в i_ значение it.i_
874 Записывает в it1_ значение it.it1_
875 Записывает в it1_end_ значение it.it1_end_
876 Записывает в it2_ значение it.it2_
877 Записывает в it2_end_ значение it.it2_end_
878 Возвращает *this
```

<a id="sym-1714171"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 883 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 883–886

```
884 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
885 Возвращает index () == it.index ()
```

<a id="sym-1714172"></a>

## boost::numeric::ublas::vector_binary::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 888 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 888–891

```
889 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
890 Возвращает index () < it.index ()
```

<a id="sym-1714173"></a>

## boost::numeric::ublas::vector_binary::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 903 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary::begin() const
```

AST · строки 903–905

```
904 Возвращает find (0)
```

<a id="sym-1714174"></a>

## boost::numeric::ublas::vector_binary::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 907 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary::cbegin() const
```

AST · строки 907–909

```
908 Возвращает begin ()
```

<a id="sym-1714175"></a>

## boost::numeric::ublas::vector_binary::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 911 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary::end() const
```

AST · строки 911–913

```
912 Возвращает find (size ())
```

<a id="sym-1714176"></a>

## boost::numeric::ublas::vector_binary::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 915 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary::cend() const
```

AST · строки 915–917

```
916 Возвращает end ()
```

<a id="sym-1714177"></a>

## boost::numeric::ublas::vector_binary::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 923 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary::rbegin() const
```

AST · строки 923–925

```
924 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714178"></a>

## boost::numeric::ublas::vector_binary::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 927 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary::crbegin() const
```

AST · строки 927–929

```
928 Возвращает rbegin ()
```

<a id="sym-1714179"></a>

## boost::numeric::ublas::vector_binary::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 931 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary::rend() const
```

AST · строки 931–933

```
932 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714180"></a>

## boost::numeric::ublas::vector_binary::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 935 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary::crend() const
```

AST · строки 935–937

```
936 Возвращает rend ()
```

<a id="sym-1714181"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 959 · function

```
BOOST_UBLAS_INLINE typename vector_binary_traits<E1,E2,scalar_plus<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::operator +(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 959–964

```
961 Операция — typedef typename vector_binary_traits<E1, E2, scalar_plus<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
963 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1714182"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 971 · function

```
BOOST_UBLAS_INLINE typename vector_binary_traits<E1,E2,scalar_minus<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::operator -(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 971–976

```
973 Операция — typedef typename vector_binary_traits<E1, E2, scalar_minus<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
975 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1714183"></a>

## boost::numeric::ublas::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 983 · function

```
BOOST_UBLAS_INLINE typename vector_binary_traits<E1,E2,scalar_multiplies<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::element_prod(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 983–988

```
985 Операция — typedef typename vector_binary_traits<E1, E2, scalar_multiplies<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
987 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1714184"></a>

## boost::numeric::ublas::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 995 · function

```
BOOST_UBLAS_INLINE typename vector_binary_traits<E1,E2,scalar_divides<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::element_div(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 995–1000

```
997 Операция — typedef typename vector_binary_traits<E1, E2, scalar_divides<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
999 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1714185"></a>

## boost::numeric::ublas::vector_binary_scalar1::vector_binary_scalar1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1030 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary_scalar1::vector_binary_scalar1(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 1030–1031

```
1030 Инициализирует — : e1_ (e1), e2_ (e2)
1031 Пустое тело функции.
```

<a id="sym-1714186"></a>

## boost::numeric::ublas::vector_binary_scalar1::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1035 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_binary_scalar1::size() const
```

AST · строки 1035–1037

```
1036 Возвращает e2_.size ()
```

<a id="sym-1714187"></a>

## boost::numeric::ublas::vector_binary_scalar1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1042 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar1::operator () (size_type i) const
```

AST · строки 1042–1044

```
1043 Возвращает functor_type::apply (e1_, e2_ (i))
```

<a id="sym-1714188"></a>

## boost::numeric::ublas::vector_binary_scalar1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1047 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar1::operator [] (size_type i) const
```

AST · строки 1047–1049

```
1048 Возвращает functor_type::apply (e1_, e2_ [i])
```

<a id="sym-1714189"></a>

## boost::numeric::ublas::vector_binary_scalar1::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1053 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary_scalar1::same_closure(const vector_binary_scalar1 & vbs1) const
```

AST · строки 1053–1056

```
1054 Возвращает &e1_ == &(vbs1.e1_) && (*this).e2_.same_closure (vbs1.e2_)
```

<a id="sym-1714190"></a>

## boost::numeric::ublas::vector_binary_scalar1::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1075 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar1::find(size_type i) const
```

AST · строки 1075–1082

```
1076 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1077   Объявляет — const_subiterator2_type it (e2_.find (i));
1078   Возвращает const_iterator (*this, it.index ())
1079   Ветка препроцессора — #else
1080     Возвращает const_iterator (*this, const_subiterator1_type (e1_), e2_.find (i))
```

<a id="sym-1714191"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1101 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary_scalar1::const_iterator::const_iterator()
```

AST · строки 1101–1102

```
1101 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
1102 Пустое тело функции.
```

<a id="sym-1714192"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1104 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary_scalar1::const_iterator::const_iterator(const self_type & vbs,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 1104–1105

```
1104 Инициализирует — : container_const_reference<self_type> (vbs), it1_ (it1), it2_ (it2)
1105 Пустое тело функции.
```

<a id="sym-1714193"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1109 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator ++()
```

Границы Ctags · строки 1109–1112

```
1110 Операция — ++ it2_
1111 Возвращает *this
```

<a id="sym-1714194"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1114 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator --()
```

Границы Ctags · строки 1114–1117

```
1115 Операция — -- it2_
1116 Возвращает *this
```

<a id="sym-1714195"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1119 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1119–1122

```
1120 Обновляет it2_ операцией += с n
1121 Возвращает *this
```

<a id="sym-1714196"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1124 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1124–1127

```
1125 Обновляет it2_ операцией -= с n
1126 Возвращает *this
```

<a id="sym-1714197"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1129 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 1129–1134

```
1130 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1133 Возвращает it2_ - it.it2_
```

<a id="sym-1714198"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1138 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator *() const
```

AST · строки 1138–1140

```
1139 Возвращает functor_type::apply (it1_, *it2_)
```

<a id="sym-1714199"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1142 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator [] (difference_type n) const
```

AST · строки 1142–1144

```
1143 Возвращает *(*this + n)
```

<a id="sym-1714200"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1148 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_binary_scalar1::const_iterator::index() const
```

AST · строки 1148–1150

```
1149 Возвращает it2_.index ()
```

<a id="sym-1714201"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1154 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1154–1159

```
1155 Вызывает container_const_reference<self_type>::assign (&it ())
1156 Записывает в it1_ значение it.it1_
1157 Записывает в it2_ значение it.it2_
1158 Возвращает *this
```

<a id="sym-1714202"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1163 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1163–1168

```
1164 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1167 Возвращает it2_ == it.it2_
```

<a id="sym-1714203"></a>

## boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1170 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary_scalar1::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 1170–1175

```
1171 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1174 Возвращает it2_ < it.it2_
```

<a id="sym-1714204"></a>

## boost::numeric::ublas::vector_binary_scalar1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1184 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar1::begin() const
```

AST · строки 1184–1186

```
1185 Возвращает find (0)
```

<a id="sym-1714205"></a>

## boost::numeric::ublas::vector_binary_scalar1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1188 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar1::cbegin() const
```

AST · строки 1188–1190

```
1189 Возвращает begin ()
```

<a id="sym-1714206"></a>

## boost::numeric::ublas::vector_binary_scalar1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1192 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar1::end() const
```

AST · строки 1192–1194

```
1193 Возвращает find (size ())
```

<a id="sym-1714207"></a>

## boost::numeric::ublas::vector_binary_scalar1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1196 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar1::cend() const
```

AST · строки 1196–1198

```
1197 Возвращает end ()
```

<a id="sym-1714208"></a>

## boost::numeric::ublas::vector_binary_scalar1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1204 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar1::rbegin() const
```

AST · строки 1204–1206

```
1205 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714209"></a>

## boost::numeric::ublas::vector_binary_scalar1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1208 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar1::crbegin() const
```

AST · строки 1208–1210

```
1209 Возвращает rbegin ()
```

<a id="sym-1714210"></a>

## boost::numeric::ublas::vector_binary_scalar1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1212 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar1::rend() const
```

AST · строки 1212–1214

```
1213 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714211"></a>

## boost::numeric::ublas::vector_binary_scalar1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1216 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar1::crend() const
```

AST · строки 1216–1218

```
1217 Возвращает end ()
```

<a id="sym-1714212"></a>

## boost::numeric::ublas::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1241 · function

```
boost::numeric::ublas::operator *(const T1 & e1,const vector_expression<E2> & e2)
```

AST · строки 1241–1245

```
1243 Операция — typedef typename vector_binary_scalar1_traits<const T1, E2, scalar_multiplies<T1, typename E2::value_type> >::expression_type expression_type;
1244 Возвращает expression_type (e1, e2 ())
```

<a id="sym-1714213"></a>

## boost::numeric::ublas::vector_binary_scalar2::vector_binary_scalar2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1273 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary_scalar2::vector_binary_scalar2(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 1273–1274

```
1273 Инициализирует — : e1_ (e1), e2_ (e2)
1274 Пустое тело функции.
```

<a id="sym-1714214"></a>

## boost::numeric::ublas::vector_binary_scalar2::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1278 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_binary_scalar2::size() const
```

AST · строки 1278–1280

```
1279 Возвращает e1_.size ()
```

<a id="sym-1714215"></a>

## boost::numeric::ublas::vector_binary_scalar2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1285 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar2::operator () (size_type i) const
```

AST · строки 1285–1287

```
1286 Возвращает functor_type::apply (e1_ (i), e2_)
```

<a id="sym-1714216"></a>

## boost::numeric::ublas::vector_binary_scalar2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1290 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar2::operator [] (size_type i) const
```

AST · строки 1290–1292

```
1291 Возвращает functor_type::apply (e1_ [i], e2_)
```

<a id="sym-1714217"></a>

## boost::numeric::ublas::vector_binary_scalar2::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1296 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary_scalar2::same_closure(const vector_binary_scalar2 & vbs2) const
```

AST · строки 1296–1299

```
1297 Возвращает (*this).e1_.same_closure (vbs2.e1_) && &e2_ == &(vbs2.e2_)
```

<a id="sym-1714218"></a>

## boost::numeric::ublas::vector_binary_scalar2::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1318 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar2::find(size_type i) const
```

AST · строки 1318–1325

```
1319 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1320   Объявляет — const_subiterator1_type it (e1_.find (i));
1321   Возвращает const_iterator (*this, it.index ())
1322   Ветка препроцессора — #else
1323     Возвращает const_iterator (*this, e1_.find (i), const_subiterator2_type (e2_))
```

<a id="sym-1714219"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1344 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary_scalar2::const_iterator::const_iterator()
```

AST · строки 1344–1345

```
1344 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
1345 Пустое тело функции.
```

<a id="sym-1714220"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1347 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_binary_scalar2::const_iterator::const_iterator(const self_type & vbs,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 1347–1348

```
1347 Инициализирует — : container_const_reference<self_type> (vbs), it1_ (it1), it2_ (it2)
1348 Пустое тело функции.
```

<a id="sym-1714221"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1352 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator ++()
```

Границы Ctags · строки 1352–1355

```
1353 Операция — ++ it1_
1354 Возвращает *this
```

<a id="sym-1714222"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1357 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator --()
```

Границы Ctags · строки 1357–1360

```
1358 Операция — -- it1_
1359 Возвращает *this
```

<a id="sym-1714223"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1362 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1362–1365

```
1363 Обновляет it1_ операцией += с n
1364 Возвращает *this
```

<a id="sym-1714224"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1367 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1367–1370

```
1368 Обновляет it1_ операцией -= с n
1369 Возвращает *this
```

<a id="sym-1714225"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1372 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 1372–1377

```
1373 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1376 Возвращает it1_ - it.it1_
```

<a id="sym-1714226"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1381 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator *() const
```

AST · строки 1381–1383

```
1382 Возвращает functor_type::apply (*it1_, it2_)
```

<a id="sym-1714227"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1385 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator [] (difference_type n) const
```

AST · строки 1385–1387

```
1386 Возвращает *(*this + n)
```

<a id="sym-1714228"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1391 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_binary_scalar2::const_iterator::index() const
```

AST · строки 1391–1393

```
1392 Возвращает it1_.index ()
```

<a id="sym-1714229"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1397 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1397–1402

```
1398 Вызывает container_const_reference<self_type>::assign (&it ())
1399 Записывает в it1_ значение it.it1_
1400 Записывает в it2_ значение it.it2_
1401 Возвращает *this
```

<a id="sym-1714230"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1406 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1406–1411

```
1407 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1410 Возвращает it1_ == it.it1_
```

<a id="sym-1714231"></a>

## boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1413 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_binary_scalar2::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 1413–1418

```
1414 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1417 Возвращает it1_ < it.it1_
```

<a id="sym-1714232"></a>

## boost::numeric::ublas::vector_binary_scalar2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1427 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar2::begin() const
```

AST · строки 1427–1429

```
1428 Возвращает find (0)
```

<a id="sym-1714233"></a>

## boost::numeric::ublas::vector_binary_scalar2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1431 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar2::cbegin() const
```

AST · строки 1431–1433

```
1432 Возвращает begin ()
```

<a id="sym-1714234"></a>

## boost::numeric::ublas::vector_binary_scalar2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1435 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar2::end() const
```

AST · строки 1435–1437

```
1436 Возвращает find (size ())
```

<a id="sym-1714235"></a>

## boost::numeric::ublas::vector_binary_scalar2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1439 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_binary_scalar2::cend() const
```

AST · строки 1439–1441

```
1440 Возвращает end ()
```

<a id="sym-1714236"></a>

## boost::numeric::ublas::vector_binary_scalar2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1447 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar2::rbegin() const
```

AST · строки 1447–1449

```
1448 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714237"></a>

## boost::numeric::ublas::vector_binary_scalar2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1451 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar2::crbegin() const
```

AST · строки 1451–1453

```
1452 Возвращает rbegin ()
```

<a id="sym-1714238"></a>

## boost::numeric::ublas::vector_binary_scalar2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1455 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar2::rend() const
```

AST · строки 1455–1457

```
1456 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714239"></a>

## boost::numeric::ublas::vector_binary_scalar2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1459 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_binary_scalar2::crend() const
```

AST · строки 1459–1461

```
1460 Возвращает rend ()
```

<a id="sym-1714240"></a>

## boost::numeric::ublas::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1484 · function

```
boost::numeric::ublas::operator *(const vector_expression<E1> & e1,const T2 & e2)
```

AST · строки 1484–1488

```
1486 Операция — typedef typename vector_binary_scalar2_traits<E1, const T2, scalar_multiplies<typename E1::value_type, T2> >::expression_type expression_type;
1487 Возвращает expression_type (e1 (), e2)
```

<a id="sym-1714241"></a>

## boost::numeric::ublas::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1496 · function

```
boost::numeric::ublas::operator /(const vector_expression<E1> & e1,const T2 & e2)
```

AST · строки 1496–1500

```
1498 Операция — typedef typename vector_binary_scalar2_traits<E1, const T2, scalar_divides<typename E1::value_type, T2> >::expression_type expression_type;
1499 Возвращает expression_type (e1 (), e2)
```

<a id="sym-1714242"></a>

## boost::numeric::ublas::vector_scalar_unary::vector_scalar_unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1521 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_scalar_unary::vector_scalar_unary(const expression_type & e)
```

AST · строки 1521–1522

```
1521 Инициализирует — : e_ (e)
1522 Пустое тело функции.
```

<a id="sym-1714243"></a>

## boost::numeric::ublas::vector_scalar_unary::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1527 · function

```
BOOST_UBLAS_INLINE const expression_closure_type & boost::numeric::ublas::vector_scalar_unary::expression() const
```

Границы Ctags · строки 1527–1529

```
1528 Возвращает e_
```

<a id="sym-1714244"></a>

## boost::numeric::ublas::vector_scalar_unary::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1533 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_scalar_unary::operator value_type() const
```

Границы Ctags · строки 1533–1535

```
1534 Возвращает evaluate (iterator_category ())
```

<a id="sym-1714245"></a>

## boost::numeric::ublas::vector_scalar_unary::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1540 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_scalar_unary::evaluate(dense_random_access_iterator_tag) const
```

AST · строки 1540–1553

```
1541 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
1542   Возвращает functor_type::apply (e_)
1543   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
1544     Объявляет — difference_type size = e_.size ();
1545     Возвращает functor_type::apply (size, e_.begin ())
1546     Ветка препроцессора — #else
1547       Объявляет — difference_type size = e_.size ();
1548       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
1549         Возвращает functor_type::apply (size, e_.begin ())
1550       Иначе
1551         Возвращает functor_type::apply (e_)
```

<a id="sym-1714246"></a>

## boost::numeric::ublas::vector_scalar_unary::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1557 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_scalar_unary::evaluate(packed_random_access_iterator_tag) const
```

AST · строки 1557–1559

```
1558 Возвращает functor_type::apply (e_.begin (), e_.end ())
```

<a id="sym-1714247"></a>

## boost::numeric::ublas::vector_scalar_unary::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1563 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_scalar_unary::evaluate(sparse_bidirectional_iterator_tag) const
```

AST · строки 1563–1565

```
1564 Возвращает functor_type::apply (e_.begin (), e_.end ())
```

<a id="sym-1714248"></a>

## boost::numeric::ublas::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1587 · function

```
BOOST_UBLAS_INLINE typename vector_scalar_unary_traits<E,vector_sum<E>>::result_type boost::numeric::ublas::sum(const vector_expression<E> & e)
```

AST · строки 1587–1590

```
1588 Операция — typedef typename vector_scalar_unary_traits<E, vector_sum<E> >::expression_type expression_type;
1589 Возвращает expression_type (e ())
```

<a id="sym-1714249"></a>

## boost::numeric::ublas::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1597 · function

```
BOOST_UBLAS_INLINE typename vector_scalar_unary_traits<E,vector_norm_1<E>>::result_type boost::numeric::ublas::norm_1(const vector_expression<E> & e)
```

AST · строки 1597–1600

```
1598 Операция — typedef typename vector_scalar_unary_traits<E, vector_norm_1<E> >::expression_type expression_type;
1599 Возвращает expression_type (e ())
```

<a id="sym-1714250"></a>

## boost::numeric::ublas::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1607 · function

```
BOOST_UBLAS_INLINE typename vector_scalar_unary_traits<E,vector_norm_2<E>>::result_type boost::numeric::ublas::norm_2(const vector_expression<E> & e)
```

AST · строки 1607–1610

```
1608 Операция — typedef typename vector_scalar_unary_traits<E, vector_norm_2<E> >::expression_type expression_type;
1609 Возвращает expression_type (e ())
```

<a id="sym-1714251"></a>

## boost::numeric::ublas::norm_2_square

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1617 · function

```
BOOST_UBLAS_INLINE typename vector_scalar_unary_traits<E,vector_norm_2_square<E>>::result_type boost::numeric::ublas::norm_2_square(const vector_expression<E> & e)
```

AST · строки 1617–1620

```
1618 Операция — typedef typename vector_scalar_unary_traits<E, vector_norm_2_square<E> >::expression_type expression_type;
1619 Возвращает expression_type (e ())
```

<a id="sym-1714252"></a>

## boost::numeric::ublas::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1627 · function

```
BOOST_UBLAS_INLINE typename vector_scalar_unary_traits<E,vector_norm_inf<E>>::result_type boost::numeric::ublas::norm_inf(const vector_expression<E> & e)
```

AST · строки 1627–1630

```
1628 Операция — typedef typename vector_scalar_unary_traits<E, vector_norm_inf<E> >::expression_type expression_type;
1629 Возвращает expression_type (e ())
```

<a id="sym-1714253"></a>

## boost::numeric::ublas::index_norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1636 · function

```
BOOST_UBLAS_INLINE typename vector_scalar_unary_traits<E,vector_index_norm_inf<E>>::result_type boost::numeric::ublas::index_norm_inf(const vector_expression<E> & e)
```

AST · строки 1636–1639

```
1637 Операция — typedef typename vector_scalar_unary_traits<E, vector_index_norm_inf<E> >::expression_type expression_type;
1638 Возвращает expression_type (e ())
```

<a id="sym-1714254"></a>

## boost::numeric::ublas::vector_scalar_binary::vector_scalar_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1663 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_scalar_binary::vector_scalar_binary(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 1663–1664

```
1663 Инициализирует — : e1_ (e1), e2_ (e2)
1664 Пустое тело функции.
```

<a id="sym-1714255"></a>

## boost::numeric::ublas::vector_scalar_binary::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1669 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::vector_scalar_binary::expression1() const
```

Границы Ctags · строки 1669–1671

```
1670 Возвращает e1_
```

<a id="sym-1714256"></a>

## boost::numeric::ublas::vector_scalar_binary::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1673 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::vector_scalar_binary::expression2() const
```

Границы Ctags · строки 1673–1675

```
1674 Возвращает e2_
```

<a id="sym-1714257"></a>

## boost::numeric::ublas::vector_scalar_binary::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1679 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_scalar_binary::operator value_type() const
```

Границы Ctags · строки 1679–1681

```
1680 Возвращает evaluate (iterator_category ())
```

<a id="sym-1714258"></a>

## boost::numeric::ublas::vector_scalar_binary::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1686 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_scalar_binary::evaluate(dense_random_access_iterator_tag) const
```

AST · строки 1686–1700

```
1687 Вызывает BOOST_UBLAS_CHECK (e1_.size () == e2_.size (), external_logic())
1688 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
1689   Возвращает functor_type::apply (e1_, e2_)
1690   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
1691     Объявляет — difference_type size = BOOST_UBLAS_SAME (e1_.size (), e2_.size ());
1692     Возвращает functor_type::apply (size, e1_.begin (), e2_.begin ())
1693     Ветка препроцессора — #else
1694       Объявляет — difference_type size = BOOST_UBLAS_SAME (e1_.size (), e2_.size ());
1695       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
1696         Возвращает functor_type::apply (size, e1_.begin (), e2_.begin ())
1697       Иначе
1698         Возвращает functor_type::apply (e1_, e2_)
```

<a id="sym-1714259"></a>

## boost::numeric::ublas::vector_scalar_binary::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1704 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_scalar_binary::evaluate(packed_random_access_iterator_tag) const
```

AST · строки 1704–1707

```
1705 Вызывает BOOST_UBLAS_CHECK (e1_.size () == e2_.size (), external_logic())
1706 Возвращает functor_type::apply (e1_.begin (), e1_.end (), e2_.begin (), e2_.end ())
```

<a id="sym-1714260"></a>

## boost::numeric::ublas::vector_scalar_binary::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1711 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::vector_scalar_binary::evaluate(sparse_bidirectional_iterator_tag) const
```

AST · строки 1711–1714

```
1712 Вызывает BOOST_UBLAS_CHECK (e1_.size () == e2_.size (), external_logic())
1713 Возвращает functor_type::apply (e1_.begin (), e1_.end (), e2_.begin (), e2_.end (), sparse_bidirectional_iterator_tag ())
```

<a id="sym-1714261"></a>

## boost::numeric::ublas::inner_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1739 · function

```
boost::numeric::ublas::inner_prod(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 1739–1745

```
1741 Операция — typedef typename vector_scalar_binary_traits<E1, E2, vector_inner_prod<E1, E2, typename promote_traits<typename E1::value_type, typename E2::value_type>::promote_type> >::expression_type expression_type;
1744 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1714262"></a>

## boost::numeric::ublas::prec_inner_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_expression.hpp, строка 1752 · function

```
boost::numeric::ublas::prec_inner_prod(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 1752–1758

```
1754 Операция — typedef typename vector_scalar_binary_traits<E1, E2, vector_inner_prod<E1, E2, typename type_traits<typename promote_traits<typename E1::value_type, typename E2::value_type>::promote_type>::precision_type> >::expression_type expression_type;
1757 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1714263"></a>

## boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 60 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector()
```

AST · строки 60–67

```
60 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), data_ (1)
63 Объявляет — const size_type sizeM = layout_type::size_M (size1_, size2_);
65 Вызывает data_.insert_element (sizeM, vector_data_value_type ())
66 Вызывает storage_invariants ()
```

<a id="sym-1714264"></a>

## boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 69 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector(size_type size1,size_type size2,size_type)
```

AST · строки 69–78

```
69 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ (layout_type::size_M (size1_, size2_) + 1)
72 Объявляет — const size_type sizeM = layout_type::size_M (size1_, size2_);
73 Объявляет — const size_type sizem = layout_type::size_m (size1_, size2_);
74 Цикл — for (size_type i = 0; i < sizeM; ++ i) // create size1 vector elements
75   Вызывает data_.insert_element (i, vector_data_value_type ()) .resize (sizem, false)
76 Вызывает data_.insert_element (sizeM, vector_data_value_type ())
77 Вызывает storage_invariants ()
```

<a id="sym-1714265"></a>

## boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 80 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector(const generalized_vector_of_vector & m)
```

AST · строки 80–84

```
80 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), data_ (m.data_)
83 Вызывает storage_invariants ()
```

<a id="sym-1714266"></a>

## boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 87 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::generalized_vector_of_vector(const matrix_expression<AE> & ae,size_type)
```

AST · строки 87–97

```
87 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), data_ (layout_type::size_M (size1_, size2_) + 1)
90 Объявляет — const size_type sizeM = layout_type::size_M (size1_, size2_);
91 Объявляет — const size_type sizem = layout_type::size_m (size1_, size2_);
92 Цикл — for (size_type i = 0; i < sizeM; ++ i) // create size1 vector elements
93   Вызывает data_.insert_element (i, vector_data_value_type ()) .resize (sizem, false)
94 Вызывает data_.insert_element (sizeM, vector_data_value_type ())
95 Вызывает storage_invariants ()
96 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1714267"></a>

## boost::numeric::ublas::generalized_vector_of_vector::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 101 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::size1() const
```

AST · строки 101–103

```
102 Возвращает size1_
```

<a id="sym-1714268"></a>

## boost::numeric::ublas::generalized_vector_of_vector::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 105 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::size2() const
```

AST · строки 105–107

```
106 Возвращает size2_
```

<a id="sym-1714269"></a>

## boost::numeric::ublas::generalized_vector_of_vector::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 109 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::nnz_capacity() const
```

AST · строки 109–114

```
110 Объявляет — size_type non_zeros = 0;
111 Цикл — for (const_vectoriterator_type itv = data_.begin (); itv != data_.end (); ++ itv)
112   Обновляет non_zeros операцией += с (*itv).nnz_capacity ()
113 Возвращает non_zeros
```

<a id="sym-1714270"></a>

## boost::numeric::ublas::generalized_vector_of_vector::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 116 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::nnz() const
```

AST · строки 116–121

```
117 Объявляет — size_type non_zeros = 0;
118 Цикл — for (const_vectoriterator_type itv = data_.begin (); itv != data_.end (); ++ itv)
119   Обновляет non_zeros операцией += с (*itv).nnz ()
120 Возвращает non_zeros
```

<a id="sym-1714271"></a>

## boost::numeric::ublas::generalized_vector_of_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 125 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::generalized_vector_of_vector::data() const
```

Границы Ctags · строки 125–127

```
126 Возвращает data_
```

<a id="sym-1714272"></a>

## boost::numeric::ublas::generalized_vector_of_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 129 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::generalized_vector_of_vector::data()
```

Границы Ctags · строки 129–131

```
130 Возвращает data_
```

<a id="sym-1714273"></a>

## boost::numeric::ublas::generalized_vector_of_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 135 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::generalized_vector_of_vector::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 135–158

```
136 Объявляет — const size_type oldM = layout_type::size_M (size1_, size2_);
137 Записывает в size1_ значение size1
138 Записывает в size2_ значение size2
139 Объявляет — const size_type sizeM = layout_type::size_M (size1_, size2_);
140 Объявляет — const size_type sizem = layout_type::size_m (size1_, size2_);
141 Вызывает data ().resize (sizeM + 1, preserve)
142 Если (preserve)
143   Цикл — for (size_type i = 0; (i <= oldM) && (i < sizeM); ++ i)
144     Вызывает ref (data () [i]).resize (sizem, preserve)
145   Цикл — for (size_type i = oldM+1; i < sizeM; ++ i) // create new vector elements
146     Вызывает data_.insert_element (i, vector_data_value_type ()) .resize (sizem, false)
147   Если (sizeM > oldM)
148     Вызывает data_.insert_element (sizeM, vector_data_value_type ())
149   Иначе
150     Вызывает ref (data () [sizeM]).resize (0, false)
152 Иначе
153   Цикл — for (size_type i = 0; i < sizeM; ++ i)
154     Вызывает data_.insert_element (i, vector_data_value_type ()) .resize (sizem, false)
155   Вызывает data_.insert_element (sizeM, vector_data_value_type ())
157 Вызывает storage_invariants ()
```

<a id="sym-1714274"></a>

## boost::numeric::ublas::generalized_vector_of_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 162 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::generalized_vector_of_vector::find_element(size_type i,size_type j)
```

AST · строки 162–164

```
163 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i, j))
```

<a id="sym-1714275"></a>

## boost::numeric::ublas::generalized_vector_of_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 166 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::generalized_vector_of_vector::find_element(size_type i,size_type j) const
```

AST · строки 166–179

```
167 Объявляет — const size_type elementM = layout_type::index_M (i, j);
168 Объявляет — const size_type elementm = layout_type::index_m (i, j);
170 Если (boost::is_convertible<typename array_type::storage_category, packed_tag>::value)
171   Возвращает & (data () [elementM] [elementm])
173 Иначе
174   Объявляет — const typename array_type::value_type *pv = data ().find_element (elementM);
175   Если (!pv)
176     Возвращает 0
177   Возвращает pv->find_element (elementm)
```

<a id="sym-1714276"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 183 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::generalized_vector_of_vector::operator () (size_type i,size_type j) const
```

AST · строки 183–196

```
184 Объявляет — const_pointer p = find_element (i, j);
186 Если (boost::is_convertible<typename array_type::storage_category, packed_tag>::value)
187   Вызывает BOOST_UBLAS_CHECK (p, internal_logic () )
188   Возвращает *p
190 Иначе
191   Если (p)
192     Возвращает *p
193   Иначе
194     Возвращает zero_
```

<a id="sym-1714277"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 198 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::generalized_vector_of_vector::operator () (size_type i,size_type j)
```

AST · строки 198–204

```
199 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_MATRIX_SPARSE
200   Возвращает at_element (i, j)
201   Ветка препроцессора — #else
202     Возвращает reference (*this, i, j)
```

<a id="sym-1714278"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 208 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::operator =(const generalized_vector_of_vector & m)
```

Границы Ctags · строки 208–216

```
209 Если (this != &m)
210   Записывает в size1_ значение m.size1_
211   Записывает в size2_ значение m.size2_
212   Записывает в data () значение m.data ()
214 Вызывает storage_invariants ()
215 Возвращает *this
```

<a id="sym-1714279"></a>

## boost::numeric::ublas::generalized_vector_of_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 218 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::assign_temporary(generalized_vector_of_vector & m)
```

Границы Ctags · строки 218–221

```
219 Вызывает swap (m)
220 Возвращает *this
```

<a id="sym-1714280"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 224 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 224–227

```
225 Объявляет — self_type temporary (ae);
226 Возвращает assign_temporary (temporary)
```

<a id="sym-1714281"></a>

## boost::numeric::ublas::generalized_vector_of_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 230 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 230–233

```
231 Вызывает matrix_assign<scalar_assign> (*this, ae)
232 Возвращает *this
```

<a id="sym-1714282"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 236 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 236–239

```
237 Объявляет — self_type temporary (*this + ae);
238 Возвращает assign_temporary (temporary)
```

<a id="sym-1714283"></a>

## boost::numeric::ublas::generalized_vector_of_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 242 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 242–245

```
243 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
244 Возвращает *this
```

<a id="sym-1714284"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 248 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 248–251

```
249 Объявляет — self_type temporary (*this - ae);
250 Возвращает assign_temporary (temporary)
```

<a id="sym-1714285"></a>

## boost::numeric::ublas::generalized_vector_of_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 254 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 254–257

```
255 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
256 Возвращает *this
```

<a id="sym-1714286"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 260 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::operator *=(const AT & at)
```

Границы Ctags · строки 260–263

```
261 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
262 Возвращает *this
```

<a id="sym-1714287"></a>

## boost::numeric::ublas::generalized_vector_of_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 266 · function

```
BOOST_UBLAS_INLINE generalized_vector_of_vector & boost::numeric::ublas::generalized_vector_of_vector::operator /=(const AT & at)
```

Границы Ctags · строки 266–269

```
267 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
268 Возвращает *this
```

<a id="sym-1714288"></a>

## boost::numeric::ublas::generalized_vector_of_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 273 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::generalized_vector_of_vector::swap(generalized_vector_of_vector & m)
```

AST · строки 273–280

```
274 Если (this != &m)
275   Вызывает std::swap (size1_, m.size1_)
276   Вызывает std::swap (size2_, m.size2_)
277   Вызывает data ().swap (m.data ())
279 Вызывает storage_invariants ()
```

<a id="sym-1714289"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 282 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(generalized_vector_of_vector & m1,generalized_vector_of_vector & m2)
```

AST · строки 282–284

```
283 Вызывает m1.swap (m2)
```

<a id="sym-1714290"></a>

## boost::numeric::ublas::generalized_vector_of_vector::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 287 · function

```
void boost::numeric::ublas::generalized_vector_of_vector::sort()
```

AST · строки 287–294

```
288 Объявляет — vectoriterator_type itv (data ().begin ());
289 Объявляет — vectoriterator_type itv_end (data ().end ());
290 Цикл с условием — while (itv != itv_end)
291   Вызывает (*itv).sort ()
292   Операция — ++ itv
```

<a id="sym-1714291"></a>

## boost::numeric::ublas::generalized_vector_of_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 298 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::generalized_vector_of_vector::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 298–304

```
299 Объявляет — const size_type elementM = layout_type::index_M (i, j);
300 Объявляет — const size_type elementm = layout_type::index_m (i, j);
301 Объявляет — vector_data_value_type& vd (ref (data () [elementM]));
302 Вызывает storage_invariants ()
303 Возвращает vd.insert_element (elementm, t)
```

<a id="sym-1714292"></a>

## boost::numeric::ublas::generalized_vector_of_vector::append_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 306 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::generalized_vector_of_vector::append_element(size_type i,size_type j,const_reference t)
```

AST · строки 306–312

```
307 Объявляет — const size_type elementM = layout_type::index_M (i, j);
308 Объявляет — const size_type elementm = layout_type::index_m (i, j);
309 Объявляет — vector_data_value_type& vd (ref (data () [elementM]));
310 Вызывает storage_invariants ()
311 Возвращает vd.append_element (elementm, t)
```

<a id="sym-1714293"></a>

## boost::numeric::ublas::generalized_vector_of_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 314 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::generalized_vector_of_vector::erase_element(size_type i,size_type j)
```

AST · строки 314–320

```
315 Объявляет — vectoriterator_type itv (data ().find (layout_type::index_M (i, j)));
316 Если (itv == data ().end ())
317   Завершает вызов без значения
318 Вызывает (*itv).erase_element (layout_type::index_m (i, j))
319 Вызывает storage_invariants ()
```

<a id="sym-1714294"></a>

## boost::numeric::ublas::generalized_vector_of_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 322 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::generalized_vector_of_vector::clear()
```

AST · строки 322–328

```
323 Объявляет — const size_type sizeM = layout_type::size_M (size1_, size2_);
325 Цикл — for (size_type i = 0; i < sizeM; ++ i)
326   Вызывает ref (data () [i]).clear ()
327 Вызывает storage_invariants ()
```

<a id="sym-1714295"></a>

## boost::numeric::ublas::generalized_vector_of_vector::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 339 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::generalized_vector_of_vector::at_element(size_type i,size_type j)
```

AST · строки 339–341

```
340 Возвращает ref (ref (data () [layout_type::index_M (i, j)]) [layout_type::index_m (i, j)])
```

<a id="sym-1714296"></a>

## boost::numeric::ublas::generalized_vector_of_vector::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 355 · function

```
const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::find1(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 355–391

```
356 Цикл — for (;;)
357   Объявляет — const_vectoriterator_type itv (data ().find (layout_type::index_M (i, j)));
358   Объявляет — const_vectoriterator_type itv_end (data ().end ());
359   Если (itv == itv_end)
360     Возвращает const_iterator1 (*this, rank, i, j, itv_end, (*(-- itv)).end ())
362   Объявляет — const_subiterator_type it ((*itv).find (layout_type::index_m (i, j)));
363   Объявляет — const_subiterator_type it_end ((*itv).end ());
364   Если (rank == 0)
365     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
366   Если (it != it_end && it.index () == layout_type::index_m (i, j))
367     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
368   Если (direction > 0)
369     Если (layout_type::fast_i ())
370       Если (it == it_end)
371         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
372       Записывает в i значение it.index ()
373     Иначе
374       Если (i >= size1_)
375         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
376       Операция — ++ i
378   Иначе
379     Если (layout_type::fast_i ())
380       Если (it == (*itv).begin ())
381         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
382       Операция — --it
383       Записывает в i значение it.index ()
384     Иначе
385       Если (i == 0)
386         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
387       Операция — -- i
```

<a id="sym-1714297"></a>

## boost::numeric::ublas::generalized_vector_of_vector::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 393 · function

```
iterator1 boost::numeric::ublas::generalized_vector_of_vector::find1(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 393–429

```
394 Цикл — for (;;)
395   Объявляет — vectoriterator_type itv (data ().find (layout_type::index_M (i, j)));
396   Объявляет — vectoriterator_type itv_end (data ().end ());
397   Если (itv == itv_end)
398     Возвращает iterator1 (*this, rank, i, j, itv_end, (*(-- itv)).end ())
400   Объявляет — subiterator_type it ((*itv).find (layout_type::index_m (i, j)));
401   Объявляет — subiterator_type it_end ((*itv).end ());
402   Если (rank == 0)
403     Возвращает iterator1 (*this, rank, i, j, itv, it)
404   Если (it != it_end && it.index () == layout_type::index_m (i, j))
405     Возвращает iterator1 (*this, rank, i, j, itv, it)
406   Если (direction > 0)
407     Если (layout_type::fast_i ())
408       Если (it == it_end)
409         Возвращает iterator1 (*this, rank, i, j, itv, it)
410       Записывает в i значение it.index ()
411     Иначе
412       Если (i >= size1_)
413         Возвращает iterator1 (*this, rank, i, j, itv, it)
414       Операция — ++ i
416   Иначе
417     Если (layout_type::fast_i ())
418       Если (it == (*itv).begin ())
419         Возвращает iterator1 (*this, rank, i, j, itv, it)
420       Операция — --it
421       Записывает в i значение it.index ()
422     Иначе
423       Если (i == 0)
424         Возвращает iterator1 (*this, rank, i, j, itv, it)
425       Операция — -- i
```

<a id="sym-1714298"></a>

## boost::numeric::ublas::generalized_vector_of_vector::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 431 · function

```
const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::find2(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 431–467

```
432 Цикл — for (;;)
433   Объявляет — const_vectoriterator_type itv (data ().find (layout_type::index_M (i, j)));
434   Объявляет — const_vectoriterator_type itv_end (data ().end ());
435   Если (itv == itv_end)
436     Возвращает const_iterator2 (*this, rank, i, j, itv_end, (*(-- itv)).end ())
438   Объявляет — const_subiterator_type it ((*itv).find (layout_type::index_m (i, j)));
439   Объявляет — const_subiterator_type it_end ((*itv).end ());
440   Если (rank == 0)
441     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
442   Если (it != it_end && it.index () == layout_type::index_m (i, j))
443     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
444   Если (direction > 0)
445     Если (layout_type::fast_j ())
446       Если (it == it_end)
447         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
448       Записывает в j значение it.index ()
449     Иначе
450       Если (j >= size2_)
451         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
452       Операция — ++ j
454   Иначе
455     Если (layout_type::fast_j ())
456       Если (it == (*itv).begin ())
457         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
458       Операция — --it
459       Записывает в j значение it.index ()
460     Иначе
461       Если (j == 0)
462         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
463       Операция — -- j
```

<a id="sym-1714299"></a>

## boost::numeric::ublas::generalized_vector_of_vector::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 469 · function

```
iterator2 boost::numeric::ublas::generalized_vector_of_vector::find2(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 469–505

```
470 Цикл — for (;;)
471   Объявляет — vectoriterator_type itv (data ().find (layout_type::index_M (i, j)));
472   Объявляет — vectoriterator_type itv_end (data ().end ());
473   Если (itv == itv_end)
474     Возвращает iterator2 (*this, rank, i, j, itv_end, (*(-- itv)).end ())
476   Объявляет — subiterator_type it ((*itv).find (layout_type::index_m (i, j)));
477   Объявляет — subiterator_type it_end ((*itv).end ());
478   Если (rank == 0)
479     Возвращает iterator2 (*this, rank, i, j, itv, it)
480   Если (it != it_end && it.index () == layout_type::index_m (i, j))
481     Возвращает iterator2 (*this, rank, i, j, itv, it)
482   Если (direction > 0)
483     Если (layout_type::fast_j ())
484       Если (it == it_end)
485         Возвращает iterator2 (*this, rank, i, j, itv, it)
486       Записывает в j значение it.index ()
487     Иначе
488       Если (j >= size2_)
489         Возвращает iterator2 (*this, rank, i, j, itv, it)
490       Операция — ++ j
492   Иначе
493     Если (layout_type::fast_j ())
494       Если (it == (*itv).begin ())
495         Возвращает iterator2 (*this, rank, i, j, itv, it)
496       Операция — --it
497       Записывает в j значение it.index ()
498     Иначе
499       Если (j == 0)
500         Возвращает iterator2 (*this, rank, i, j, itv, it)
501       Операция — -- j
```

<a id="sym-1714300"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 523 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::const_iterator1()
```

AST · строки 523–524

```
523 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
524 Пустое тело функции.
```

<a id="sym-1714301"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 526 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::const_iterator1(const self_type & m,int rank,size_type i,size_type j,const const_vectoriterator_type & itv,const const_subiterator_type & it)
```

AST · строки 526–527

```
526 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
527 Пустое тело функции.
```

<a id="sym-1714302"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 529 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 529–530

```
529 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
530 Пустое тело функции.
```

<a id="sym-1714303"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 534 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator ++()
```

Границы Ctags · строки 534–549

```
535 Если (rank_ == 1 && layout_type::fast_i ())
536   Операция — ++ it_
537 Иначе
538   Объявляет — const self_type &m = (*this) ();
539   Записывает в i_ значение index1 () + 1
540   Если (rank_ == 1 && ++ itv_ == m.end1 ().itv_)
541     Записывает в *this значение m.find1 (rank_, i_, j_, 1)
542   Иначе
542     Если (rank_ == 1)
543       Записывает в it_ значение (*itv_).begin ()
544       Если (it_ == (*itv_).end () || index2 () != j_)
545         Записывает в *this значение m.find1 (rank_, i_, j_, 1)
548 Возвращает *this
```

<a id="sym-1714304"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 551 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator --()
```

Границы Ctags · строки 551–566

```
552 Если (rank_ == 1 && layout_type::fast_i ())
553   Операция — -- it_
554 Иначе
555   Объявляет — const self_type &m = (*this) ();
556   Записывает в i_ значение index1 () - 1
557   Если (rank_ == 1 && -- itv_ == m.end1 ().itv_)
558     Записывает в *this значение m.find1 (rank_, i_, j_, -1)
559   Иначе
559     Если (rank_ == 1)
560       Записывает в it_ значение (*itv_).begin ()
561       Если (it_ == (*itv_).end () || index2 () != j_)
562         Записывает в *this значение m.find1 (rank_, i_, j_, -1)
565 Возвращает *this
```

<a id="sym-1714305"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 570 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator *() const
```

AST · строки 570–578

```
571 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
572 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
573 Если (rank_ == 1)
574   Возвращает *it_
575 Иначе
576   Возвращает (*this) () (i_, j_)
```

<a id="sym-1714306"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 585 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::begin() const
```

AST · строки 585–588

```
586 Объявляет — const self_type &m = (*this) ();
587 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1714307"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 593 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::cbegin() const
```

AST · строки 593–595

```
594 Возвращает begin ()
```

<a id="sym-1714308"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 600 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::end() const
```

AST · строки 600–603

```
601 Объявляет — const self_type &m = (*this) ();
602 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1714309"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 608 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::cend() const
```

AST · строки 608–610

```
609 Возвращает end ()
```

<a id="sym-1714310"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 616 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::rbegin() const
```

AST · строки 616–618

```
617 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1714311"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 623 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::crbegin() const
```

AST · строки 623–625

```
624 Возвращает rbegin ()
```

<a id="sym-1714312"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 630 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::rend() const
```

AST · строки 630–632

```
631 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1714313"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 637 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::crend() const
```

AST · строки 637–639

```
638 Возвращает rend ()
```

<a id="sym-1714314"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 644 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::index1() const
```

AST · строки 644–652

```
645 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
646 Если (rank_ == 1)
647   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_.index (), it_.index ()) < (*this) ().size1 (), bad_index ())
648   Возвращает layout_type::index_M (itv_.index (), it_.index ())
649 Иначе
650   Возвращает i_
```

<a id="sym-1714315"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::index2() const
```

AST · строки 654–662

```
655 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
656 Если (rank_ == 1)
657   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_.index (), it_.index ()) < (*this) ().size2 (), bad_index ())
658   Возвращает layout_type::index_m (itv_.index (), it_.index ())
659 Иначе
660   Возвращает j_
```

<a id="sym-1714316"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 666 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 666–674

```
667 Вызывает container_const_reference<self_type>::assign (&it ())
668 Записывает в rank_ значение it.rank_
669 Записывает в i_ значение it.i_
670 Записывает в j_ значение it.j_
671 Записывает в itv_ значение it.itv_
672 Записывает в it_ значение it.it_
673 Возвращает *this
```

<a id="sym-1714317"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 678 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::generalized_vector_of_vector::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 678–686

```
679 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
681 Если (rank_ == 1 || it.rank_ == 1)
682   Возвращает it_ == it.it_
683 Иначе
684   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1714318"></a>

## boost::numeric::ublas::generalized_vector_of_vector::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 697 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::begin1() const
```

AST · строки 697–699

```
698 Возвращает find1 (0, 0, 0)
```

<a id="sym-1714319"></a>

## boost::numeric::ublas::generalized_vector_of_vector::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 701 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::cbegin1() const
```

AST · строки 701–703

```
702 Возвращает begin1 ()
```

<a id="sym-1714320"></a>

## boost::numeric::ublas::generalized_vector_of_vector::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 705 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::end1() const
```

AST · строки 705–707

```
706 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1714321"></a>

## boost::numeric::ublas::generalized_vector_of_vector::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 709 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::cend1() const
```

AST · строки 709–711

```
710 Возвращает end1 ()
```

<a id="sym-1714322"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 728 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::iterator1::iterator1()
```

AST · строки 728–729

```
728 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
729 Пустое тело функции.
```

<a id="sym-1714323"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 731 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::iterator1::iterator1(self_type & m,int rank,size_type i,size_type j,const vectoriterator_type & itv,const subiterator_type & it)
```

AST · строки 731–732

```
731 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
732 Пустое тело функции.
```

<a id="sym-1714324"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 736 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator ++()
```

Границы Ctags · строки 736–751

```
737 Если (rank_ == 1 && layout_type::fast_i ())
738   Операция — ++ it_
739 Иначе
740   Объявляет — self_type &m = (*this) ();
741   Записывает в i_ значение index1 () + 1
742   Если (rank_ == 1 && ++ itv_ == m.end1 ().itv_)
743     Записывает в *this значение m.find1 (rank_, i_, j_, 1)
744   Иначе
744     Если (rank_ == 1)
745       Записывает в it_ значение (*itv_).begin ()
746       Если (it_ == (*itv_).end () || index2 () != j_)
747         Записывает в *this значение m.find1 (rank_, i_, j_, 1)
750 Возвращает *this
```

<a id="sym-1714325"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 753 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator --()
```

Границы Ctags · строки 753–768

```
754 Если (rank_ == 1 && layout_type::fast_i ())
755   Операция — -- it_
756 Иначе
757   Объявляет — self_type &m = (*this) ();
758   Записывает в i_ значение index1 () - 1
759   Если (rank_ == 1 && -- itv_ == m.end1 ().itv_)
760     Записывает в *this значение m.find1 (rank_, i_, j_, -1)
761   Иначе
761     Если (rank_ == 1)
762       Записывает в it_ значение (*itv_).begin ()
763       Если (it_ == (*itv_).end () || index2 () != j_)
764         Записывает в *this значение m.find1 (rank_, i_, j_, -1)
767 Возвращает *this
```

<a id="sym-1714326"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 772 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator *() const
```

AST · строки 772–780

```
773 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
774 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
775 Если (rank_ == 1)
776   Возвращает *it_
777 Иначе
778   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1714327"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 787 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::generalized_vector_of_vector::iterator1::begin() const
```

AST · строки 787–790

```
788 Объявляет — self_type &m = (*this) ();
789 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1714328"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 795 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::generalized_vector_of_vector::iterator1::end() const
```

AST · строки 795–798

```
796 Объявляет — self_type &m = (*this) ();
797 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1714329"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 803 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::iterator1::rbegin() const
```

AST · строки 803–805

```
804 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1714330"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 810 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::iterator1::rend() const
```

AST · строки 810–812

```
811 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1714331"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 817 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::iterator1::index1() const
```

AST · строки 817–825

```
818 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
819 Если (rank_ == 1)
820   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_.index (), it_.index ()) < (*this) ().size1 (), bad_index ())
821   Возвращает layout_type::index_M (itv_.index (), it_.index ())
822 Иначе
823   Возвращает i_
```

<a id="sym-1714332"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 827 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::iterator1::index2() const
```

AST · строки 827–835

```
828 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
829 Если (rank_ == 1)
830   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_.index (), it_.index ()) < (*this) ().size2 (), bad_index ())
831   Возвращает layout_type::index_m (itv_.index (), it_.index ())
832 Иначе
833   Возвращает j_
```

<a id="sym-1714333"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 839 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 839–847

```
840 Вызывает container_reference<self_type>::assign (&it ())
841 Записывает в rank_ значение it.rank_
842 Записывает в i_ значение it.i_
843 Записывает в j_ значение it.j_
844 Записывает в itv_ значение it.itv_
845 Записывает в it_ значение it.it_
846 Возвращает *this
```

<a id="sym-1714334"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 851 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::generalized_vector_of_vector::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 851–859

```
852 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
854 Если (rank_ == 1 || it.rank_ == 1)
855   Возвращает it_ == it.it_
856 Иначе
857   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1714335"></a>

## boost::numeric::ublas::generalized_vector_of_vector::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 872 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::generalized_vector_of_vector::begin1()
```

AST · строки 872–874

```
873 Возвращает find1 (0, 0, 0)
```

<a id="sym-1714336"></a>

## boost::numeric::ublas::generalized_vector_of_vector::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 876 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::generalized_vector_of_vector::end1()
```

AST · строки 876–878

```
877 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1714337"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 895 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::const_iterator2()
```

AST · строки 895–896

```
895 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
896 Пустое тело функции.
```

<a id="sym-1714338"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 898 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::const_iterator2(const self_type & m,int rank,size_type i,size_type j,const const_vectoriterator_type & itv,const const_subiterator_type & it)
```

AST · строки 898–899

```
898 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
899 Пустое тело функции.
```

<a id="sym-1714339"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 901 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 901–902

```
901 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
902 Пустое тело функции.
```

<a id="sym-1714340"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 906 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator ++()
```

Границы Ctags · строки 906–921

```
907 Если (rank_ == 1 && layout_type::fast_j ())
908   Операция — ++ it_
909 Иначе
910   Объявляет — const self_type &m = (*this) ();
911   Записывает в j_ значение index2 () + 1
912   Если (rank_ == 1 && ++ itv_ == m.end2 ().itv_)
913     Записывает в *this значение m.find2 (rank_, i_, j_, 1)
914   Иначе
914     Если (rank_ == 1)
915       Записывает в it_ значение (*itv_).begin ()
916       Если (it_ == (*itv_).end () || index1 () != i_)
917         Записывает в *this значение m.find2 (rank_, i_, j_, 1)
920 Возвращает *this
```

<a id="sym-1714341"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 923 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator --()
```

Границы Ctags · строки 923–938

```
924 Если (rank_ == 1 && layout_type::fast_j ())
925   Операция — -- it_
926 Иначе
927   Объявляет — const self_type &m = (*this) ();
928   Записывает в j_ значение index2 () - 1
929   Если (rank_ == 1 && -- itv_ == m.end2 ().itv_)
930     Записывает в *this значение m.find2 (rank_, i_, j_, -1)
931   Иначе
931     Если (rank_ == 1)
932       Записывает в it_ значение (*itv_).begin ()
933       Если (it_ == (*itv_).end () || index1 () != i_)
934         Записывает в *this значение m.find2 (rank_, i_, j_, -1)
937 Возвращает *this
```

<a id="sym-1714342"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 942 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator *() const
```

AST · строки 942–950

```
943 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
944 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
945 Если (rank_ == 1)
946   Возвращает *it_
947 Иначе
948   Возвращает (*this) () (i_, j_)
```

<a id="sym-1714343"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 957 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::begin() const
```

AST · строки 957–960

```
958 Объявляет — const self_type &m = (*this) ();
959 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1714344"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 965 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::cbegin() const
```

AST · строки 965–967

```
966 Возвращает begin ()
```

<a id="sym-1714345"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 972 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::end() const
```

AST · строки 972–975

```
973 Объявляет — const self_type &m = (*this) ();
974 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1714346"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 980 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::cend() const
```

AST · строки 980–982

```
981 Возвращает end ()
```

<a id="sym-1714347"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 987 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::rbegin() const
```

AST · строки 987–989

```
988 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1714348"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 994 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::crbegin() const
```

AST · строки 994–996

```
995 Возвращает rbegin ()
```

<a id="sym-1714349"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1001 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::rend() const
```

AST · строки 1001–1003

```
1002 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1714350"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1008 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::crend() const
```

AST · строки 1008–1010

```
1009 Возвращает rend ()
```

<a id="sym-1714351"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1015 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::index1() const
```

AST · строки 1015–1023

```
1016 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
1017 Если (rank_ == 1)
1018   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_.index (), it_.index ()) < (*this) ().size1 (), bad_index ())
1019   Возвращает layout_type::index_M (itv_.index (), it_.index ())
1020 Иначе
1021   Возвращает i_
```

<a id="sym-1714352"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1025 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::index2() const
```

AST · строки 1025–1033

```
1026 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
1027 Если (rank_ == 1)
1028   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_.index (), it_.index ()) < (*this) ().size2 (), bad_index ())
1029   Возвращает layout_type::index_m (itv_.index (), it_.index ())
1030 Иначе
1031   Возвращает j_
```

<a id="sym-1714353"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1037 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 1037–1045

```
1038 Вызывает container_const_reference<self_type>::assign (&it ())
1039 Записывает в rank_ значение it.rank_
1040 Записывает в i_ значение it.i_
1041 Записывает в j_ значение it.j_
1042 Записывает в itv_ значение it.itv_
1043 Записывает в it_ значение it.it_
1044 Возвращает *this
```

<a id="sym-1714354"></a>

## boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1049 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::generalized_vector_of_vector::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 1049–1057

```
1050 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1052 Если (rank_ == 1 || it.rank_ == 1)
1053   Возвращает it_ == it.it_
1054 Иначе
1055   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1714355"></a>

## boost::numeric::ublas::generalized_vector_of_vector::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1068 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::begin2() const
```

AST · строки 1068–1070

```
1069 Возвращает find2 (0, 0, 0)
```

<a id="sym-1714356"></a>

## boost::numeric::ublas::generalized_vector_of_vector::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1072 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::cbegin2() const
```

AST · строки 1072–1074

```
1073 Возвращает begin2 ()
```

<a id="sym-1714357"></a>

## boost::numeric::ublas::generalized_vector_of_vector::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1076 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::end2() const
```

AST · строки 1076–1078

```
1077 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1714358"></a>

## boost::numeric::ublas::generalized_vector_of_vector::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1080 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::generalized_vector_of_vector::cend2() const
```

AST · строки 1080–1082

```
1081 Возвращает end2 ()
```

<a id="sym-1714359"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1099 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::iterator2::iterator2()
```

AST · строки 1099–1100

```
1099 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
1100 Пустое тело функции.
```

<a id="sym-1714360"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1102 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::generalized_vector_of_vector::iterator2::iterator2(self_type & m,int rank,size_type i,size_type j,const vectoriterator_type & itv,const subiterator_type & it)
```

AST · строки 1102–1103

```
1102 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
1103 Пустое тело функции.
```

<a id="sym-1714361"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1107 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator ++()
```

Границы Ctags · строки 1107–1122

```
1108 Если (rank_ == 1 && layout_type::fast_j ())
1109   Операция — ++ it_
1110 Иначе
1111   Объявляет — self_type &m = (*this) ();
1112   Записывает в j_ значение index2 () + 1
1113   Если (rank_ == 1 && ++ itv_ == m.end2 ().itv_)
1114     Записывает в *this значение m.find2 (rank_, i_, j_, 1)
1115   Иначе
1115     Если (rank_ == 1)
1116       Записывает в it_ значение (*itv_).begin ()
1117       Если (it_ == (*itv_).end () || index1 () != i_)
1118         Записывает в *this значение m.find2 (rank_, i_, j_, 1)
1121 Возвращает *this
```

<a id="sym-1714362"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1124 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator --()
```

Границы Ctags · строки 1124–1139

```
1125 Если (rank_ == 1 && layout_type::fast_j ())
1126   Операция — -- it_
1127 Иначе
1128   Объявляет — self_type &m = (*this) ();
1129   Записывает в j_ значение index2 () - 1
1130   Если (rank_ == 1 && -- itv_ == m.end2 ().itv_)
1131     Записывает в *this значение m.find2 (rank_, i_, j_, -1)
1132   Иначе
1132     Если (rank_ == 1)
1133       Записывает в it_ значение (*itv_).begin ()
1134       Если (it_ == (*itv_).end () || index1 () != i_)
1135         Записывает в *this значение m.find2 (rank_, i_, j_, -1)
1138 Возвращает *this
```

<a id="sym-1714363"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1143 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator *() const
```

AST · строки 1143–1151

```
1144 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1145 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1146 Если (rank_ == 1)
1147   Возвращает *it_
1148 Иначе
1149   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1714364"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1158 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::generalized_vector_of_vector::iterator2::begin() const
```

AST · строки 1158–1161

```
1159 Объявляет — self_type &m = (*this) ();
1160 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1714365"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1166 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::generalized_vector_of_vector::iterator2::end() const
```

AST · строки 1166–1169

```
1167 Объявляет — self_type &m = (*this) ();
1168 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1714366"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1174 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::iterator2::rbegin() const
```

AST · строки 1174–1176

```
1175 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1714367"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1181 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::iterator2::rend() const
```

AST · строки 1181–1183

```
1182 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1714368"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1188 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::iterator2::index1() const
```

AST · строки 1188–1196

```
1189 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
1190 Если (rank_ == 1)
1191   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M (itv_.index (), it_.index ()) < (*this) ().size1 (), bad_index ())
1192   Возвращает layout_type::index_M (itv_.index (), it_.index ())
1193 Иначе
1194   Возвращает i_
```

<a id="sym-1714369"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1198 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::generalized_vector_of_vector::iterator2::index2() const
```

AST · строки 1198–1206

```
1199 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
1200 Если (rank_ == 1)
1201   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m (itv_.index (), it_.index ()) < (*this) ().size2 (), bad_index ())
1202   Возвращает layout_type::index_m (itv_.index (), it_.index ())
1203 Иначе
1204   Возвращает j_
```

<a id="sym-1714370"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1210 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 1210–1218

```
1211 Вызывает container_reference<self_type>::assign (&it ())
1212 Записывает в rank_ значение it.rank_
1213 Записывает в i_ значение it.i_
1214 Записывает в j_ значение it.j_
1215 Записывает в itv_ значение it.itv_
1216 Записывает в it_ значение it.it_
1217 Возвращает *this
```

<a id="sym-1714371"></a>

## boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1222 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::generalized_vector_of_vector::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 1222–1230

```
1223 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1225 Если (rank_ == 1 || it.rank_ == 1)
1226   Возвращает it_ == it.it_
1227 Иначе
1228   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1714372"></a>

## boost::numeric::ublas::generalized_vector_of_vector::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1243 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::generalized_vector_of_vector::begin2()
```

AST · строки 1243–1245

```
1244 Возвращает find2 (0, 0, 0)
```

<a id="sym-1714373"></a>

## boost::numeric::ublas::generalized_vector_of_vector::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1247 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::generalized_vector_of_vector::end2()
```

AST · строки 1247–1249

```
1248 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1714374"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1254 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::rbegin1() const
```

AST · строки 1254–1256

```
1255 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1714375"></a>

## boost::numeric::ublas::generalized_vector_of_vector::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1258 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::crbegin1() const
```

AST · строки 1258–1260

```
1259 Возвращает rbegin1 ()
```

<a id="sym-1714376"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1262 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::rend1() const
```

AST · строки 1262–1264

```
1263 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1714377"></a>

## boost::numeric::ublas::generalized_vector_of_vector::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1266 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::crend1() const
```

AST · строки 1266–1268

```
1267 Возвращает rend1 ()
```

<a id="sym-1714378"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1271 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::rbegin1()
```

AST · строки 1271–1273

```
1272 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1714379"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1275 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::generalized_vector_of_vector::rend1()
```

AST · строки 1275–1277

```
1276 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1714380"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1280 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::rbegin2() const
```

AST · строки 1280–1282

```
1281 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1714381"></a>

## boost::numeric::ublas::generalized_vector_of_vector::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1284 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::crbegin2() const
```

AST · строки 1284–1286

```
1285 Возвращает rbegin2 ()
```

<a id="sym-1714382"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1288 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::rend2() const
```

AST · строки 1288–1290

```
1289 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1714383"></a>

## boost::numeric::ublas::generalized_vector_of_vector::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1292 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::crend2() const
```

AST · строки 1292–1294

```
1293 Возвращает rend2 ()
```

<a id="sym-1714384"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1297 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::rbegin2()
```

AST · строки 1297–1299

```
1298 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1714385"></a>

## boost::numeric::ublas::generalized_vector_of_vector::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1301 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::generalized_vector_of_vector::rend2()
```

AST · строки 1301–1303

```
1302 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1714386"></a>

## boost::numeric::ublas::generalized_vector_of_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1307 · function

```
void boost::numeric::ublas::generalized_vector_of_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 1307–1327

```
1311 Объявляет — serialization::collection_size_type s1 (size1_);
1312 Объявляет — serialization::collection_size_type s2 (size2_);
1315 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
1319 Если (Archive::is_loading::value)
1320   Записывает в size1_ значение s1
1321   Записывает в size2_ значение s2
1324 Операция — ar & serialization::make_nvp("data", data_)
1326 Вызывает storage_invariants()
```

<a id="sym-1714387"></a>

## boost::numeric::ublas::generalized_vector_of_vector::storage_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_of_vector.hpp, строка 1330 · function

```
void boost::numeric::ublas::generalized_vector_of_vector::storage_invariants() const
```

AST · строки 1330–1335

```
1332 Вызывает BOOST_UBLAS_CHECK (layout_type::size_M (size1_, size2_) + 1 == data_.size (), internal_logic ())
1333 Вызывает BOOST_UBLAS_CHECK (data ().begin () != data ().end (), internal_logic ())
```

<a id="sym-1714388"></a>

## boost::numeric::ublas::vector_range::vector_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 62 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::vector_range(vector_type & data,const range_type & r)
```

AST · строки 62–67

```
62 Инициализирует — : data_ (data), r_ (r.preprocess (data.size ()))
63 Пустое тело функции.
```

<a id="sym-1714389"></a>

## boost::numeric::ublas::vector_range::vector_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 69 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::vector_range(const vector_closure_type & data,const range_type & r,bool)
```

AST · строки 69–74

```
69 Инициализирует — : data_ (data), r_ (r.preprocess (data.size ()))
70 Пустое тело функции.
```

<a id="sym-1714390"></a>

## boost::numeric::ublas::vector_range::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 78 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_range::start() const
```

AST · строки 78–80

```
79 Возвращает r_.start ()
```

<a id="sym-1714391"></a>

## boost::numeric::ublas::vector_range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 82 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_range::size() const
```

AST · строки 82–84

```
83 Возвращает r_.size ()
```

<a id="sym-1714392"></a>

## boost::numeric::ublas::vector_range::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE const vector_closure_type & boost::numeric::ublas::vector_range::data() const
```

Границы Ctags · строки 88–90

```
89 Возвращает data_
```

<a id="sym-1714393"></a>

## boost::numeric::ublas::vector_range::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE vector_closure_type & boost::numeric::ublas::vector_range::data()
```

Границы Ctags · строки 92–94

```
93 Возвращает data_
```

<a id="sym-1714394"></a>

## boost::numeric::ublas::vector_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 99 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_range::operator () (size_type i) const
```

AST · строки 99–101

```
100 Возвращает data_ (r_ (i))
```

<a id="sym-1714395"></a>

## boost::numeric::ublas::vector_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 103 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_range::operator () (size_type i)
```

AST · строки 103–105

```
104 Возвращает data_ (r_ (i))
```

<a id="sym-1714396"></a>

## boost::numeric::ublas::vector_range::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 108 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_range::operator [] (size_type i) const
```

AST · строки 108–110

```
109 Возвращает (*this) (i)
```

<a id="sym-1714397"></a>

## boost::numeric::ublas::vector_range::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 112 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_range::operator [] (size_type i)
```

AST · строки 112–114

```
113 Возвращает (*this) (i)
```

<a id="sym-1714398"></a>

## boost::numeric::ublas::vector_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 117 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_range::operator () (size_type i) const
```

AST · строки 117–119

```
118 Возвращает data_ (r_ (i))
```

<a id="sym-1714399"></a>

## boost::numeric::ublas::vector_range::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 122 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_range::operator [] (size_type i) const
```

AST · строки 122–124

```
123 Возвращает (*this) (i)
```

<a id="sym-1714400"></a>

## boost::numeric::ublas::vector_range::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 131 · function

```
BOOST_UBLAS_INLINE vector_range<vector_type> boost::numeric::ublas::vector_range::project(const range_type & r) const
```

AST · строки 131–133

```
132 Возвращает vector_range<vector_type> (data_, r_.compose (r.preprocess (data_.size ())), false)
```

<a id="sym-1714401"></a>

## boost::numeric::ublas::vector_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 137 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::operator =(const vector_range & vr)
```

Границы Ctags с фрагментами · строки 137–141

```
139 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (vr))
140 Возвращает *this
```

<a id="sym-1714402"></a>

## boost::numeric::ublas::vector_range::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 143 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::assign_temporary(vector_range & vr)
```

Границы Ctags · строки 143–147

```
145 Вызывает vector_assign<scalar_assign> (*this, vr)
146 Возвращает *this
```

<a id="sym-1714403"></a>

## boost::numeric::ublas::vector_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 150 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 150–153

```
151 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (ae))
152 Возвращает *this
```

<a id="sym-1714404"></a>

## boost::numeric::ublas::vector_range::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 156 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 156–159

```
157 Вызывает vector_assign<scalar_assign> (*this, ae)
158 Возвращает *this
```

<a id="sym-1714405"></a>

## boost::numeric::ublas::vector_range::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 162 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 162–165

```
163 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (*this + ae))
164 Возвращает *this
```

<a id="sym-1714406"></a>

## boost::numeric::ublas::vector_range::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 168 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 168–171

```
169 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
170 Возвращает *this
```

<a id="sym-1714407"></a>

## boost::numeric::ublas::vector_range::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 174 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 174–177

```
175 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (*this - ae))
176 Возвращает *this
```

<a id="sym-1714408"></a>

## boost::numeric::ublas::vector_range::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 180 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 180–183

```
181 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
182 Возвращает *this
```

<a id="sym-1714409"></a>

## boost::numeric::ublas::vector_range::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 186 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::operator *=(const AT & at)
```

Границы Ctags · строки 186–189

```
187 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
188 Возвращает *this
```

<a id="sym-1714410"></a>

## boost::numeric::ublas::vector_range::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 192 · function

```
BOOST_UBLAS_INLINE vector_range & boost::numeric::ublas::vector_range::operator /=(const AT & at)
```

Границы Ctags · строки 192–195

```
193 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
194 Возвращает *this
```

<a id="sym-1714411"></a>

## boost::numeric::ublas::vector_range::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 199 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_range::same_closure(const vector_range & vr) const
```

AST · строки 199–201

```
200 Возвращает (*this).data_.same_closure (vr.data_)
```

<a id="sym-1714412"></a>

## boost::numeric::ublas::vector_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 205 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_range::operator ==(const vector_range & vr) const
```

AST · строки 205–207

```
206 Возвращает (*this).data_ == vr.data_ && r_ == vr.r_
```

<a id="sym-1714413"></a>

## boost::numeric::ublas::vector_range::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 211 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_range::swap(vector_range vr)
```

AST · строки 211–218

```
212 Если (this != &vr)
213   Вызывает BOOST_UBLAS_CHECK (size () == vr.size (), bad_size ())
216   Вызывает vector_swap<scalar_swap> (*this, vr)
```

<a id="sym-1714414"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 220 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(vector_range vr1,vector_range vr2)
```

AST · строки 220–222

```
221 Вызывает vr1.swap (vr2)
```

<a id="sym-1714415"></a>

## boost::numeric::ublas::vector_range::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_range::find(size_type i) const
```

AST · строки 244–251

```
245 Объявляет — const_subiterator_type it (data_.find (start () + i));
246 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
247   Возвращает const_iterator (*this, it.index ())
248   Ветка препроцессора — #else
249     Возвращает const_iterator (*this, it)
```

<a id="sym-1714416"></a>

## boost::numeric::ublas::vector_range::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 253 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_range::find(size_type i)
```

AST · строки 253–260

```
254 Объявляет — subiterator_type it (data_.find (start () + i));
255 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
256   Возвращает iterator (*this, it.index ())
257   Ветка препроцессора — #else
258     Возвращает iterator (*this, it)
```

<a id="sym-1714417"></a>

## boost::numeric::ublas::vector_range::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 275 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::const_iterator::const_iterator()
```

AST · строки 275–276

```
275 Инициализирует — : container_const_reference<self_type> (), it_ ()
276 Пустое тело функции.
```

<a id="sym-1714418"></a>

## boost::numeric::ublas::vector_range::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 278 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::const_iterator::const_iterator(const self_type & vr,const const_subiterator_type & it)
```

AST · строки 278–279

```
278 Инициализирует — : container_const_reference<self_type> (vr), it_ (it)
279 Пустое тело функции.
```

<a id="sym-1714419"></a>

## boost::numeric::ublas::vector_range::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 281 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 281–282

```
281 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
282 Пустое тело функции.
```

<a id="sym-1714420"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 286 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_range::const_iterator::operator ++()
```

Границы Ctags · строки 286–289

```
287 Операция — ++ it_
288 Возвращает *this
```

<a id="sym-1714421"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 291 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_range::const_iterator::operator --()
```

Границы Ctags · строки 291–294

```
292 Операция — -- it_
293 Возвращает *this
```

<a id="sym-1714422"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 296 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_range::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 296–299

```
297 Обновляет it_ операцией += с n
298 Возвращает *this
```

<a id="sym-1714423"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 301 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_range::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 301–304

```
302 Обновляет it_ операцией -= с n
303 Возвращает *this
```

<a id="sym-1714424"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 306 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_range::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 306–309

```
307 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
308 Возвращает it_ - it.it_
```

<a id="sym-1714425"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 313 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_range::const_iterator::operator *() const
```

AST · строки 313–316

```
314 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
315 Возвращает *it_
```

<a id="sym-1714426"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 318 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_range::const_iterator::operator [] (difference_type n) const
```

AST · строки 318–320

```
319 Возвращает *(*this + n)
```

<a id="sym-1714427"></a>

## boost::numeric::ublas::vector_range::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 324 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_range::const_iterator::index() const
```

AST · строки 324–326

```
325 Возвращает it_.index () - (*this) ().start ()
```

<a id="sym-1714428"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 330 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_range::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 330–334

```
331 Вызывает container_const_reference<self_type>::assign (&it ())
332 Записывает в it_ значение it.it_
333 Возвращает *this
```

<a id="sym-1714429"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 338 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_range::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 338–341

```
339 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
340 Возвращает it_ == it.it_
```

<a id="sym-1714430"></a>

## boost::numeric::ublas::vector_range::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 343 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_range::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 343–346

```
344 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
345 Возвращает it_ < it.it_
```

<a id="sym-1714431"></a>

## boost::numeric::ublas::vector_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 354 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_range::begin() const
```

AST · строки 354–356

```
355 Возвращает find (0)
```

<a id="sym-1714432"></a>

## boost::numeric::ublas::vector_range::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 358 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_range::cbegin() const
```

AST · строки 358–360

```
359 Возвращает begin ()
```

<a id="sym-1714433"></a>

## boost::numeric::ublas::vector_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 362 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_range::end() const
```

AST · строки 362–364

```
363 Возвращает find (size ())
```

<a id="sym-1714434"></a>

## boost::numeric::ublas::vector_range::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 366 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_range::cend() const
```

AST · строки 366–368

```
367 Возвращает end ()
```

<a id="sym-1714435"></a>

## boost::numeric::ublas::vector_range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 383 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::iterator::iterator()
```

AST · строки 383–384

```
383 Инициализирует — : container_reference<self_type> (), it_ ()
384 Пустое тело функции.
```

<a id="sym-1714436"></a>

## boost::numeric::ublas::vector_range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 386 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_range::iterator::iterator(self_type & vr,const subiterator_type & it)
```

AST · строки 386–387

```
386 Инициализирует — : container_reference<self_type> (vr), it_ (it)
387 Пустое тело функции.
```

<a id="sym-1714437"></a>

## boost::numeric::ublas::vector_range::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 391 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_range::iterator::operator ++()
```

Границы Ctags · строки 391–394

```
392 Операция — ++ it_
393 Возвращает *this
```

<a id="sym-1714438"></a>

## boost::numeric::ublas::vector_range::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 396 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_range::iterator::operator --()
```

Границы Ctags · строки 396–399

```
397 Операция — -- it_
398 Возвращает *this
```

<a id="sym-1714439"></a>

## boost::numeric::ublas::vector_range::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 401 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_range::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 401–404

```
402 Обновляет it_ операцией += с n
403 Возвращает *this
```

<a id="sym-1714440"></a>

## boost::numeric::ublas::vector_range::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 406 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_range::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 406–409

```
407 Обновляет it_ операцией -= с n
408 Возвращает *this
```

<a id="sym-1714441"></a>

## boost::numeric::ublas::vector_range::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 411 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_range::iterator::operator -(const iterator & it) const
```

AST · строки 411–414

```
412 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
413 Возвращает it_ - it.it_
```

<a id="sym-1714442"></a>

## boost::numeric::ublas::vector_range::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 418 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_range::iterator::operator *() const
```

AST · строки 418–421

```
419 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
420 Возвращает *it_
```

<a id="sym-1714443"></a>

## boost::numeric::ublas::vector_range::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 423 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_range::iterator::operator [] (difference_type n) const
```

AST · строки 423–425

```
424 Возвращает *(*this + n)
```

<a id="sym-1714444"></a>

## boost::numeric::ublas::vector_range::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 429 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_range::iterator::index() const
```

AST · строки 429–431

```
430 Возвращает it_.index () - (*this) ().start ()
```

<a id="sym-1714445"></a>

## boost::numeric::ublas::vector_range::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 435 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_range::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 435–439

```
436 Вызывает container_reference<self_type>::assign (&it ())
437 Записывает в it_ значение it.it_
438 Возвращает *this
```

<a id="sym-1714446"></a>

## boost::numeric::ublas::vector_range::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 443 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_range::iterator::operator ==(const iterator & it) const
```

AST · строки 443–446

```
444 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
445 Возвращает it_ == it.it_
```

<a id="sym-1714447"></a>

## boost::numeric::ublas::vector_range::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 448 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_range::iterator::operator <(const iterator & it) const
```

AST · строки 448–451

```
449 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
450 Возвращает it_ < it.it_
```

<a id="sym-1714448"></a>

## boost::numeric::ublas::vector_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 461 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_range::begin()
```

AST · строки 461–463

```
462 Возвращает find (0)
```

<a id="sym-1714449"></a>

## boost::numeric::ublas::vector_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 465 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_range::end()
```

AST · строки 465–467

```
466 Возвращает find (size ())
```

<a id="sym-1714450"></a>

## boost::numeric::ublas::vector_range::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 474 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_range::rbegin() const
```

AST · строки 474–476

```
475 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714451"></a>

## boost::numeric::ublas::vector_range::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 478 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_range::crbegin() const
```

AST · строки 478–480

```
479 Возвращает rbegin ()
```

<a id="sym-1714452"></a>

## boost::numeric::ublas::vector_range::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 482 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_range::rend() const
```

AST · строки 482–484

```
483 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714453"></a>

## boost::numeric::ublas::vector_range::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 486 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_range::crend() const
```

AST · строки 486–488

```
487 Возвращает rend ()
```

<a id="sym-1714454"></a>

## boost::numeric::ublas::vector_range::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 491 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_range::rbegin()
```

AST · строки 491–493

```
492 Возвращает reverse_iterator (end ())
```

<a id="sym-1714455"></a>

## boost::numeric::ublas::vector_range::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 495 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_range::rend()
```

AST · строки 495–497

```
496 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714456"></a>

## boost::numeric::ublas::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 515 · function

```
BOOST_UBLAS_INLINE vector_range<V> boost::numeric::ublas::subrange(V & data,typename V::size_type start,typename V::size_type stop)
```

AST · строки 515–518

```
516 Операция — typedef basic_range<typename V::size_type, typename V::difference_type> range_type;
517 Возвращает vector_range<V> (data, range_type (start, stop))
```

<a id="sym-1714457"></a>

## boost::numeric::ublas::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 527 · function

```
BOOST_UBLAS_INLINE vector_range<const V> boost::numeric::ublas::subrange(const V & data,typename V::size_type start,typename V::size_type stop)
```

AST · строки 527–530

```
528 Операция — typedef basic_range<typename V::size_type, typename V::difference_type> range_type;
529 Возвращает vector_range<const V> (data, range_type (start, stop))
```

<a id="sym-1714458"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 543 · function

```
BOOST_UBLAS_INLINE vector_range<V> boost::numeric::ublas::project(V & data,typename vector_range<V>::range_type const & r)
```

AST · строки 543–545

```
544 Возвращает vector_range<V> (data, r)
```

<a id="sym-1714459"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 554 · function

```
BOOST_UBLAS_INLINE const vector_range<const V> boost::numeric::ublas::project(const V & data,typename vector_range<V>::range_type const & r)
```

AST · строки 554–557

```
556 Возвращает vector_range<const V> (data, r)
```

<a id="sym-1714460"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 566 · function

```
BOOST_UBLAS_INLINE vector_range<V> boost::numeric::ublas::project(vector_range<V> & data,const typename vector_range<V>::range_type & r)
```

AST · строки 566–568

```
567 Возвращает data.project (r)
```

<a id="sym-1714461"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 577 · function

```
BOOST_UBLAS_INLINE const vector_range<V> boost::numeric::ublas::project(const vector_range<V> & data,const typename vector_range<V>::range_type & r)
```

AST · строки 577–579

```
578 Возвращает data.project (r)
```

<a id="sym-1714462"></a>

## boost::numeric::ublas::vector_slice::vector_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 634 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::vector_slice(vector_type & data,const slice_type & s)
```

AST · строки 634–639

```
634 Инициализирует — : data_ (data), s_ (s.preprocess (data.size ()))
635 Пустое тело функции.
```

<a id="sym-1714463"></a>

## boost::numeric::ublas::vector_slice::vector_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 641 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::vector_slice(const vector_closure_type & data,const slice_type & s,int)
```

AST · строки 641–646

```
641 Инициализирует — : data_ (data), s_ (s.preprocess (data.size ()))
642 Пустое тело функции.
```

<a id="sym-1714464"></a>

## boost::numeric::ublas::vector_slice::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 650 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_slice::start() const
```

AST · строки 650–652

```
651 Возвращает s_.start ()
```

<a id="sym-1714465"></a>

## boost::numeric::ublas::vector_slice::stride

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_slice::stride() const
```

AST · строки 654–656

```
655 Возвращает s_.stride ()
```

<a id="sym-1714466"></a>

## boost::numeric::ublas::vector_slice::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 658 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_slice::size() const
```

AST · строки 658–660

```
659 Возвращает s_.size ()
```

<a id="sym-1714467"></a>

## boost::numeric::ublas::vector_slice::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 664 · function

```
BOOST_UBLAS_INLINE const vector_closure_type & boost::numeric::ublas::vector_slice::data() const
```

Границы Ctags · строки 664–666

```
665 Возвращает data_
```

<a id="sym-1714468"></a>

## boost::numeric::ublas::vector_slice::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 668 · function

```
BOOST_UBLAS_INLINE vector_closure_type & boost::numeric::ublas::vector_slice::data()
```

Границы Ctags · строки 668–670

```
669 Возвращает data_
```

<a id="sym-1714469"></a>

## boost::numeric::ublas::vector_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 675 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_slice::operator () (size_type i) const
```

AST · строки 675–677

```
676 Возвращает data_ (s_ (i))
```

<a id="sym-1714470"></a>

## boost::numeric::ublas::vector_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 679 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_slice::operator () (size_type i)
```

AST · строки 679–681

```
680 Возвращает data_ (s_ (i))
```

<a id="sym-1714471"></a>

## boost::numeric::ublas::vector_slice::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 684 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_slice::operator [] (size_type i) const
```

AST · строки 684–686

```
685 Возвращает (*this) (i)
```

<a id="sym-1714472"></a>

## boost::numeric::ublas::vector_slice::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 688 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_slice::operator [] (size_type i)
```

AST · строки 688–690

```
689 Возвращает (*this) (i)
```

<a id="sym-1714473"></a>

## boost::numeric::ublas::vector_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 693 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_slice::operator () (size_type i) const
```

AST · строки 693–695

```
694 Возвращает data_ (s_ (i))
```

<a id="sym-1714474"></a>

## boost::numeric::ublas::vector_slice::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 698 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_slice::operator [] (size_type i) const
```

AST · строки 698–700

```
699 Возвращает (*this) (i)
```

<a id="sym-1714475"></a>

## boost::numeric::ublas::vector_slice::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 707 · function

```
BOOST_UBLAS_INLINE vector_slice<vector_type> boost::numeric::ublas::vector_slice::project(const range_type & r) const
```

AST · строки 707–709

```
708 Возвращает vector_slice<vector_type> (data_, s_.compose (r.preprocess (data_.size ())), false)
```

<a id="sym-1714476"></a>

## boost::numeric::ublas::vector_slice::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 711 · function

```
BOOST_UBLAS_INLINE vector_slice<vector_type> boost::numeric::ublas::vector_slice::project(const slice_type & s) const
```

AST · строки 711–713

```
712 Возвращает vector_slice<vector_type> (data_, s_.compose (s.preprocess (data_.size ())), false)
```

<a id="sym-1714477"></a>

## boost::numeric::ublas::vector_slice::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 717 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::operator =(const vector_slice & vs)
```

Границы Ctags с фрагментами · строки 717–721

```
719 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (vs))
720 Возвращает *this
```

<a id="sym-1714478"></a>

## boost::numeric::ublas::vector_slice::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 723 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::assign_temporary(vector_slice & vs)
```

Границы Ctags · строки 723–727

```
725 Вызывает vector_assign<scalar_assign> (*this, vs)
726 Возвращает *this
```

<a id="sym-1714479"></a>

## boost::numeric::ublas::vector_slice::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 730 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 730–733

```
731 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (ae))
732 Возвращает *this
```

<a id="sym-1714480"></a>

## boost::numeric::ublas::vector_slice::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 736 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 736–739

```
737 Вызывает vector_assign<scalar_assign> (*this, ae)
738 Возвращает *this
```

<a id="sym-1714481"></a>

## boost::numeric::ublas::vector_slice::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 742 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 742–745

```
743 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (*this + ae))
744 Возвращает *this
```

<a id="sym-1714482"></a>

## boost::numeric::ublas::vector_slice::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 748 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 748–751

```
749 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
750 Возвращает *this
```

<a id="sym-1714483"></a>

## boost::numeric::ublas::vector_slice::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 754 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 754–757

```
755 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (*this - ae))
756 Возвращает *this
```

<a id="sym-1714484"></a>

## boost::numeric::ublas::vector_slice::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 760 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 760–763

```
761 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
762 Возвращает *this
```

<a id="sym-1714485"></a>

## boost::numeric::ublas::vector_slice::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 766 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::operator *=(const AT & at)
```

Границы Ctags · строки 766–769

```
767 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
768 Возвращает *this
```

<a id="sym-1714486"></a>

## boost::numeric::ublas::vector_slice::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 772 · function

```
BOOST_UBLAS_INLINE vector_slice & boost::numeric::ublas::vector_slice::operator /=(const AT & at)
```

Границы Ctags · строки 772–775

```
773 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
774 Возвращает *this
```

<a id="sym-1714487"></a>

## boost::numeric::ublas::vector_slice::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 779 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_slice::same_closure(const vector_slice & vr) const
```

AST · строки 779–781

```
780 Возвращает (*this).data_.same_closure (vr.data_)
```

<a id="sym-1714488"></a>

## boost::numeric::ublas::vector_slice::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 785 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_slice::operator ==(const vector_slice & vs) const
```

AST · строки 785–787

```
786 Возвращает (*this).data_ == vs.data_ && s_ == vs.s_
```

<a id="sym-1714489"></a>

## boost::numeric::ublas::vector_slice::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 791 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_slice::swap(vector_slice vs)
```

AST · строки 791–798

```
792 Если (this != &vs)
793   Вызывает BOOST_UBLAS_CHECK (size () == vs.size (), bad_size ())
796   Вызывает vector_swap<scalar_swap> (*this, vs)
```

<a id="sym-1714490"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 800 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(vector_slice vs1,vector_slice vs2)
```

AST · строки 800–802

```
801 Вызывает vs1.swap (vs2)
```

<a id="sym-1714491"></a>

## boost::numeric::ublas::vector_slice::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 823 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_slice::find(size_type i) const
```

AST · строки 823–829

```
824 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
825   Возвращает const_iterator (*this, i)
826   Ветка препроцессора — #else
827     Возвращает const_iterator (*this, s_.begin () + i)
```

<a id="sym-1714492"></a>

## boost::numeric::ublas::vector_slice::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 831 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_slice::find(size_type i)
```

AST · строки 831–837

```
832 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
833   Возвращает iterator (*this, i)
834   Ветка препроцессора — #else
835     Возвращает iterator (*this, s_.begin () + i)
```

<a id="sym-1714493"></a>

## boost::numeric::ublas::vector_slice::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 852 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::const_iterator::const_iterator()
```

AST · строки 852–853

```
852 Инициализирует — : container_const_reference<self_type> (), it_ ()
853 Пустое тело функции.
```

<a id="sym-1714494"></a>

## boost::numeric::ublas::vector_slice::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 855 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::const_iterator::const_iterator(const self_type & vs,const const_subiterator_type & it)
```

AST · строки 855–856

```
855 Инициализирует — : container_const_reference<self_type> (vs), it_ (it)
856 Пустое тело функции.
```

<a id="sym-1714495"></a>

## boost::numeric::ublas::vector_slice::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 858 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 858–859

```
858 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
859 Пустое тело функции.
```

<a id="sym-1714496"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 863 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_slice::const_iterator::operator ++()
```

Границы Ctags · строки 863–866

```
864 Операция — ++ it_
865 Возвращает *this
```

<a id="sym-1714497"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 868 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_slice::const_iterator::operator --()
```

Границы Ctags · строки 868–871

```
869 Операция — -- it_
870 Возвращает *this
```

<a id="sym-1714498"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 873 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_slice::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 873–876

```
874 Обновляет it_ операцией += с n
875 Возвращает *this
```

<a id="sym-1714499"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 878 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_slice::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 878–881

```
879 Обновляет it_ операцией -= с n
880 Возвращает *this
```

<a id="sym-1714500"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 883 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_slice::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 883–886

```
884 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
885 Возвращает it_ - it.it_
```

<a id="sym-1714501"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 890 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_slice::const_iterator::operator *() const
```

AST · строки 890–894

```
892 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
893 Возвращает (*this) ().data_ (*it_)
```

<a id="sym-1714502"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 896 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_slice::const_iterator::operator [] (difference_type n) const
```

AST · строки 896–898

```
897 Возвращает *(*this + n)
```

<a id="sym-1714503"></a>

## boost::numeric::ublas::vector_slice::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 902 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_slice::const_iterator::index() const
```

AST · строки 902–904

```
903 Возвращает it_.index ()
```

<a id="sym-1714504"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 908 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_slice::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 908–912

```
909 Вызывает container_const_reference<self_type>::assign (&it ())
910 Записывает в it_ значение it.it_
911 Возвращает *this
```

<a id="sym-1714505"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 916 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_slice::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 916–919

```
917 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
918 Возвращает it_ == it.it_
```

<a id="sym-1714506"></a>

## boost::numeric::ublas::vector_slice::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 921 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_slice::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 921–924

```
922 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
923 Возвращает it_ < it.it_
```

<a id="sym-1714507"></a>

## boost::numeric::ublas::vector_slice::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 932 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_slice::begin() const
```

AST · строки 932–934

```
933 Возвращает find (0)
```

<a id="sym-1714508"></a>

## boost::numeric::ublas::vector_slice::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 936 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_slice::cbegin() const
```

AST · строки 936–938

```
937 Возвращает begin ()
```

<a id="sym-1714509"></a>

## boost::numeric::ublas::vector_slice::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 940 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_slice::end() const
```

AST · строки 940–942

```
941 Возвращает find (size ())
```

<a id="sym-1714510"></a>

## boost::numeric::ublas::vector_slice::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 944 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_slice::cend() const
```

AST · строки 944–946

```
945 Возвращает end ()
```

<a id="sym-1714511"></a>

## boost::numeric::ublas::vector_slice::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 961 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::iterator::iterator()
```

AST · строки 961–962

```
961 Инициализирует — : container_reference<self_type> (), it_ ()
962 Пустое тело функции.
```

<a id="sym-1714512"></a>

## boost::numeric::ublas::vector_slice::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 964 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_slice::iterator::iterator(self_type & vs,const subiterator_type & it)
```

AST · строки 964–965

```
964 Инициализирует — : container_reference<self_type> (vs), it_ (it)
965 Пустое тело функции.
```

<a id="sym-1714513"></a>

## boost::numeric::ublas::vector_slice::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 969 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_slice::iterator::operator ++()
```

Границы Ctags · строки 969–972

```
970 Операция — ++ it_
971 Возвращает *this
```

<a id="sym-1714514"></a>

## boost::numeric::ublas::vector_slice::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 974 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_slice::iterator::operator --()
```

Границы Ctags · строки 974–977

```
975 Операция — -- it_
976 Возвращает *this
```

<a id="sym-1714515"></a>

## boost::numeric::ublas::vector_slice::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 979 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_slice::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 979–982

```
980 Обновляет it_ операцией += с n
981 Возвращает *this
```

<a id="sym-1714516"></a>

## boost::numeric::ublas::vector_slice::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 984 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_slice::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 984–987

```
985 Обновляет it_ операцией -= с n
986 Возвращает *this
```

<a id="sym-1714517"></a>

## boost::numeric::ublas::vector_slice::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 989 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_slice::iterator::operator -(const iterator & it) const
```

AST · строки 989–992

```
990 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
991 Возвращает it_ - it.it_
```

<a id="sym-1714518"></a>

## boost::numeric::ublas::vector_slice::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 996 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_slice::iterator::operator *() const
```

AST · строки 996–1000

```
998 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
999 Возвращает (*this) ().data_ (*it_)
```

<a id="sym-1714519"></a>

## boost::numeric::ublas::vector_slice::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1002 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_slice::iterator::operator [] (difference_type n) const
```

AST · строки 1002–1004

```
1003 Возвращает *(*this + n)
```

<a id="sym-1714520"></a>

## boost::numeric::ublas::vector_slice::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1009 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_slice::iterator::index() const
```

AST · строки 1009–1011

```
1010 Возвращает it_.index ()
```

<a id="sym-1714521"></a>

## boost::numeric::ublas::vector_slice::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1015 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_slice::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 1015–1019

```
1016 Вызывает container_reference<self_type>::assign (&it ())
1017 Записывает в it_ значение it.it_
1018 Возвращает *this
```

<a id="sym-1714522"></a>

## boost::numeric::ublas::vector_slice::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1023 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_slice::iterator::operator ==(const iterator & it) const
```

AST · строки 1023–1026

```
1024 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1025 Возвращает it_ == it.it_
```

<a id="sym-1714523"></a>

## boost::numeric::ublas::vector_slice::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1028 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_slice::iterator::operator <(const iterator & it) const
```

AST · строки 1028–1031

```
1029 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1030 Возвращает it_ < it.it_
```

<a id="sym-1714524"></a>

## boost::numeric::ublas::vector_slice::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1041 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_slice::begin()
```

AST · строки 1041–1043

```
1042 Возвращает find (0)
```

<a id="sym-1714525"></a>

## boost::numeric::ublas::vector_slice::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1045 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_slice::end()
```

AST · строки 1045–1047

```
1046 Возвращает find (size ())
```

<a id="sym-1714526"></a>

## boost::numeric::ublas::vector_slice::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1054 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_slice::rbegin() const
```

AST · строки 1054–1056

```
1055 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714527"></a>

## boost::numeric::ublas::vector_slice::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1058 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_slice::crbegin() const
```

AST · строки 1058–1060

```
1059 Возвращает rbegin ()
```

<a id="sym-1714528"></a>

## boost::numeric::ublas::vector_slice::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1062 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_slice::rend() const
```

AST · строки 1062–1064

```
1063 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714529"></a>

## boost::numeric::ublas::vector_slice::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1066 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_slice::crend() const
```

AST · строки 1066–1068

```
1067 Возвращает rend ()
```

<a id="sym-1714530"></a>

## boost::numeric::ublas::vector_slice::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1070 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_slice::rbegin()
```

AST · строки 1070–1072

```
1071 Возвращает reverse_iterator (end ())
```

<a id="sym-1714531"></a>

## boost::numeric::ublas::vector_slice::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1074 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_slice::rend()
```

AST · строки 1074–1076

```
1075 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714532"></a>

## boost::numeric::ublas::subslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1086 · function

```
BOOST_UBLAS_INLINE vector_slice<V> boost::numeric::ublas::subslice(V & data,typename V::size_type start,typename V::difference_type stride,typename V::size_type size)
```

AST · строки 1086–1089

```
1087 Операция — typedef basic_slice<typename V::size_type, typename V::difference_type> slice_type;
1088 Возвращает vector_slice<V> (data, slice_type (start, stride, size))
```

<a id="sym-1714533"></a>

## boost::numeric::ublas::subslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1092 · function

```
BOOST_UBLAS_INLINE vector_slice<const V> boost::numeric::ublas::subslice(const V & data,typename V::size_type start,typename V::difference_type stride,typename V::size_type size)
```

AST · строки 1092–1095

```
1093 Операция — typedef basic_slice<typename V::size_type, typename V::difference_type> slice_type;
1094 Возвращает vector_slice<const V> (data, slice_type (start, stride, size))
```

<a id="sym-1714534"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1100 · function

```
BOOST_UBLAS_INLINE vector_slice<V> boost::numeric::ublas::project(V & data,const typename vector_slice<V>::slice_type & s)
```

AST · строки 1100–1102

```
1101 Возвращает vector_slice<V> (data, s)
```

<a id="sym-1714535"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1105 · function

```
BOOST_UBLAS_INLINE const vector_slice<const V> boost::numeric::ublas::project(const V & data,const typename vector_slice<V>::slice_type & s)
```

AST · строки 1105–1108

```
1107 Возвращает vector_slice<const V> (data, s)
```

<a id="sym-1714536"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1111 · function

```
BOOST_UBLAS_INLINE vector_slice<V> boost::numeric::ublas::project(vector_slice<V> & data,const typename vector_slice<V>::slice_type & s)
```

AST · строки 1111–1113

```
1112 Возвращает data.project (s)
```

<a id="sym-1714537"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1116 · function

```
BOOST_UBLAS_INLINE const vector_slice<V> boost::numeric::ublas::project(const vector_slice<V> & data,const typename vector_slice<V>::slice_type & s)
```

AST · строки 1116–1118

```
1117 Возвращает data.project (s)
```

<a id="sym-1714538"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1122 · function

```
BOOST_UBLAS_INLINE vector_slice<V> boost::numeric::ublas::project(vector_slice<V> & data,const typename vector_range<V>::range_type & r)
```

AST · строки 1122–1124

```
1123 Возвращает data.project (r)
```

<a id="sym-1714539"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1127 · function

```
BOOST_UBLAS_INLINE const vector_slice<V> boost::numeric::ublas::project(const vector_slice<V> & data,const typename vector_range<V>::range_type & r)
```

AST · строки 1127–1129

```
1128 Возвращает data.project (r)
```

<a id="sym-1714540"></a>

## boost::numeric::ublas::vector_indirect::vector_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1195 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::vector_indirect(vector_type & data,size_type size)
```

AST · строки 1195–1196

```
1195 Инициализирует — : data_ (data), ia_ (size)
1196 Пустое тело функции.
```

<a id="sym-1714541"></a>

## boost::numeric::ublas::vector_indirect::vector_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1198 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::vector_indirect(vector_type & data,const indirect_array_type & ia)
```

AST · строки 1198–1199

```
1198 Инициализирует — : data_ (data), ia_ (ia.preprocess (data.size ()))
1199 Пустое тело функции.
```

<a id="sym-1714542"></a>

## boost::numeric::ublas::vector_indirect::vector_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1201 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::vector_indirect(const vector_closure_type & data,const indirect_array_type & ia,int)
```

AST · строки 1201–1202

```
1201 Инициализирует — : data_ (data), ia_ (ia.preprocess (data.size ()))
1202 Пустое тело функции.
```

<a id="sym-1714543"></a>

## boost::numeric::ublas::vector_indirect::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1206 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_indirect::size() const
```

AST · строки 1206–1208

```
1207 Возвращает ia_.size ()
```

<a id="sym-1714544"></a>

## boost::numeric::ublas::vector_indirect::indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1210 · function

```
BOOST_UBLAS_INLINE const_indirect_array_type & boost::numeric::ublas::vector_indirect::indirect() const
```

Границы Ctags · строки 1210–1212

```
1211 Возвращает ia_
```

<a id="sym-1714545"></a>

## boost::numeric::ublas::vector_indirect::indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1214 · function

```
BOOST_UBLAS_INLINE indirect_array_type & boost::numeric::ublas::vector_indirect::indirect()
```

Границы Ctags · строки 1214–1216

```
1215 Возвращает ia_
```

<a id="sym-1714546"></a>

## boost::numeric::ublas::vector_indirect::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1220 · function

```
BOOST_UBLAS_INLINE const vector_closure_type & boost::numeric::ublas::vector_indirect::data() const
```

Границы Ctags · строки 1220–1222

```
1221 Возвращает data_
```

<a id="sym-1714547"></a>

## boost::numeric::ublas::vector_indirect::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1224 · function

```
BOOST_UBLAS_INLINE vector_closure_type & boost::numeric::ublas::vector_indirect::data()
```

Границы Ctags · строки 1224–1226

```
1225 Возвращает data_
```

<a id="sym-1714548"></a>

## boost::numeric::ublas::vector_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1231 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_indirect::operator () (size_type i) const
```

AST · строки 1231–1233

```
1232 Возвращает data_ (ia_ (i))
```

<a id="sym-1714549"></a>

## boost::numeric::ublas::vector_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1235 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_indirect::operator () (size_type i)
```

AST · строки 1235–1237

```
1236 Возвращает data_ (ia_ (i))
```

<a id="sym-1714550"></a>

## boost::numeric::ublas::vector_indirect::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1240 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_indirect::operator [] (size_type i) const
```

AST · строки 1240–1242

```
1241 Возвращает (*this) (i)
```

<a id="sym-1714551"></a>

## boost::numeric::ublas::vector_indirect::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1244 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_indirect::operator [] (size_type i)
```

AST · строки 1244–1246

```
1245 Возвращает (*this) (i)
```

<a id="sym-1714552"></a>

## boost::numeric::ublas::vector_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1249 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_indirect::operator () (size_type i) const
```

AST · строки 1249–1251

```
1250 Возвращает data_ (ia_ (i))
```

<a id="sym-1714553"></a>

## boost::numeric::ublas::vector_indirect::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1254 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_indirect::operator [] (size_type i) const
```

AST · строки 1254–1256

```
1255 Возвращает (*this) (i)
```

<a id="sym-1714554"></a>

## boost::numeric::ublas::vector_indirect::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1263 · function

```
BOOST_UBLAS_INLINE vector_indirect<vector_type,indirect_array_type> boost::numeric::ublas::vector_indirect::project(const range_type & r) const
```

AST · строки 1263–1265

```
1264 Возвращает vector_indirect<vector_type, indirect_array_type> (data_, ia_.compose (r.preprocess (data_.size ())), 0)
```

<a id="sym-1714555"></a>

## boost::numeric::ublas::vector_indirect::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1267 · function

```
BOOST_UBLAS_INLINE vector_indirect<vector_type,indirect_array_type> boost::numeric::ublas::vector_indirect::project(const slice_type & s) const
```

AST · строки 1267–1269

```
1268 Возвращает vector_indirect<vector_type, indirect_array_type> (data_, ia_.compose (s.preprocess (data_.size ())), 0)
```

<a id="sym-1714556"></a>

## boost::numeric::ublas::vector_indirect::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1271 · function

```
BOOST_UBLAS_INLINE vector_indirect<vector_type,indirect_array_type> boost::numeric::ublas::vector_indirect::project(const indirect_array_type & ia) const
```

AST · строки 1271–1273

```
1272 Возвращает vector_indirect<vector_type, indirect_array_type> (data_, ia_.compose (ia.preprocess (data_.size ())), 0)
```

<a id="sym-1714557"></a>

## boost::numeric::ublas::vector_indirect::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1277 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::operator =(const vector_indirect & vi)
```

Границы Ctags с фрагментами · строки 1277–1281

```
1279 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (vi))
1280 Возвращает *this
```

<a id="sym-1714558"></a>

## boost::numeric::ublas::vector_indirect::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1283 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::assign_temporary(vector_indirect & vi)
```

Границы Ctags · строки 1283–1287

```
1285 Вызывает vector_assign<scalar_assign> (*this, vi)
1286 Возвращает *this
```

<a id="sym-1714559"></a>

## boost::numeric::ublas::vector_indirect::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1290 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1290–1293

```
1291 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (ae))
1292 Возвращает *this
```

<a id="sym-1714560"></a>

## boost::numeric::ublas::vector_indirect::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1296 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1296–1299

```
1297 Вызывает vector_assign<scalar_assign> (*this, ae)
1298 Возвращает *this
```

<a id="sym-1714561"></a>

## boost::numeric::ublas::vector_indirect::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1302 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1302–1305

```
1303 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (*this + ae))
1304 Возвращает *this
```

<a id="sym-1714562"></a>

## boost::numeric::ublas::vector_indirect::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1308 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1308–1311

```
1309 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
1310 Возвращает *this
```

<a id="sym-1714563"></a>

## boost::numeric::ublas::vector_indirect::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1314 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1314–1317

```
1315 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<V>::type (*this - ae))
1316 Возвращает *this
```

<a id="sym-1714564"></a>

## boost::numeric::ublas::vector_indirect::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1320 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1320–1323

```
1321 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
1322 Возвращает *this
```

<a id="sym-1714565"></a>

## boost::numeric::ublas::vector_indirect::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1326 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::operator *=(const AT & at)
```

Границы Ctags · строки 1326–1329

```
1327 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
1328 Возвращает *this
```

<a id="sym-1714566"></a>

## boost::numeric::ublas::vector_indirect::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1332 · function

```
BOOST_UBLAS_INLINE vector_indirect & boost::numeric::ublas::vector_indirect::operator /=(const AT & at)
```

Границы Ctags · строки 1332–1335

```
1333 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
1334 Возвращает *this
```

<a id="sym-1714567"></a>

## boost::numeric::ublas::vector_indirect::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1339 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_indirect::same_closure(const vector_indirect &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1339–1341

```
1340 Возвращает true
```

<a id="sym-1714568"></a>

## boost::numeric::ublas::vector_indirect::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1345 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_indirect::operator ==(const vector_indirect & vi) const
```

AST · строки 1345–1347

```
1346 Возвращает (*this).data_ == vi.data_ && ia_ == vi.ia_
```

<a id="sym-1714569"></a>

## boost::numeric::ublas::vector_indirect::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1351 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::vector_indirect::swap(vector_indirect vi)
```

AST · строки 1351–1358

```
1352 Если (this != &vi)
1353   Вызывает BOOST_UBLAS_CHECK (size () == vi.size (), bad_size ())
1356   Вызывает vector_swap<scalar_swap> (*this, vi)
```

<a id="sym-1714570"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1360 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(vector_indirect vi1,vector_indirect vi2)
```

AST · строки 1360–1362

```
1361 Вызывает vi1.swap (vi2)
```

<a id="sym-1714571"></a>

## boost::numeric::ublas::vector_indirect::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1382 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_indirect::find(size_type i) const
```

AST · строки 1382–1388

```
1383 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1384   Возвращает const_iterator (*this, i)
1385   Ветка препроцессора — #else
1386     Возвращает const_iterator (*this, ia_.begin () + i)
```

<a id="sym-1714572"></a>

## boost::numeric::ublas::vector_indirect::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1390 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_indirect::find(size_type i)
```

AST · строки 1390–1396

```
1391 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1392   Возвращает iterator (*this, i)
1393   Ветка препроцессора — #else
1394     Возвращает iterator (*this, ia_.begin () + i)
```

<a id="sym-1714573"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1413 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::const_iterator::const_iterator()
```

AST · строки 1413–1414

```
1413 Инициализирует — : container_const_reference<self_type> (), it_ ()
1414 Пустое тело функции.
```

<a id="sym-1714574"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1416 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::const_iterator::const_iterator(const self_type & vi,const const_subiterator_type & it)
```

AST · строки 1416–1417

```
1416 Инициализирует — : container_const_reference<self_type> (vi), it_ (it)
1417 Пустое тело функции.
```

<a id="sym-1714575"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1419 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 1419–1420

```
1419 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
1420 Пустое тело функции.
```

<a id="sym-1714576"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1424 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_indirect::const_iterator::operator ++()
```

Границы Ctags · строки 1424–1427

```
1425 Операция — ++ it_
1426 Возвращает *this
```

<a id="sym-1714577"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1429 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_indirect::const_iterator::operator --()
```

Границы Ctags · строки 1429–1432

```
1430 Операция — -- it_
1431 Возвращает *this
```

<a id="sym-1714578"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1434 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_indirect::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1434–1437

```
1435 Обновляет it_ операцией += с n
1436 Возвращает *this
```

<a id="sym-1714579"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1439 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_indirect::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1439–1442

```
1440 Обновляет it_ операцией -= с n
1441 Возвращает *this
```

<a id="sym-1714580"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1444 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_indirect::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 1444–1447

```
1445 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1446 Возвращает it_ - it.it_
```

<a id="sym-1714581"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1451 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_indirect::const_iterator::operator *() const
```

AST · строки 1451–1455

```
1453 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
1454 Возвращает (*this) ().data_ (*it_)
```

<a id="sym-1714582"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1457 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_indirect::const_iterator::operator [] (difference_type n) const
```

AST · строки 1457–1459

```
1458 Возвращает *(*this + n)
```

<a id="sym-1714583"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1463 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_indirect::const_iterator::index() const
```

AST · строки 1463–1465

```
1464 Возвращает it_.index ()
```

<a id="sym-1714584"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1469 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::vector_indirect::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1469–1473

```
1470 Вызывает container_const_reference<self_type>::assign (&it ())
1471 Записывает в it_ значение it.it_
1472 Возвращает *this
```

<a id="sym-1714585"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1477 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_indirect::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1477–1480

```
1478 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1479 Возвращает it_ == it.it_
```

<a id="sym-1714586"></a>

## boost::numeric::ublas::vector_indirect::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1482 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_indirect::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 1482–1485

```
1483 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1484 Возвращает it_ < it.it_
```

<a id="sym-1714587"></a>

## boost::numeric::ublas::vector_indirect::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1493 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_indirect::begin() const
```

AST · строки 1493–1495

```
1494 Возвращает find (0)
```

<a id="sym-1714588"></a>

## boost::numeric::ublas::vector_indirect::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1497 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_indirect::cbegin() const
```

AST · строки 1497–1499

```
1498 Возвращает begin ()
```

<a id="sym-1714589"></a>

## boost::numeric::ublas::vector_indirect::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1501 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_indirect::end() const
```

AST · строки 1501–1503

```
1502 Возвращает find (size ())
```

<a id="sym-1714590"></a>

## boost::numeric::ublas::vector_indirect::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1505 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::vector_indirect::cend() const
```

AST · строки 1505–1507

```
1506 Возвращает end ()
```

<a id="sym-1714591"></a>

## boost::numeric::ublas::vector_indirect::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1522 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::iterator::iterator()
```

AST · строки 1522–1523

```
1522 Инициализирует — : container_reference<self_type> (), it_ ()
1523 Пустое тело функции.
```

<a id="sym-1714592"></a>

## boost::numeric::ublas::vector_indirect::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1525 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_indirect::iterator::iterator(self_type & vi,const subiterator_type & it)
```

AST · строки 1525–1526

```
1525 Инициализирует — : container_reference<self_type> (vi), it_ (it)
1526 Пустое тело функции.
```

<a id="sym-1714593"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1530 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_indirect::iterator::operator ++()
```

Границы Ctags · строки 1530–1533

```
1531 Операция — ++ it_
1532 Возвращает *this
```

<a id="sym-1714594"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1535 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_indirect::iterator::operator --()
```

Границы Ctags · строки 1535–1538

```
1536 Операция — -- it_
1537 Возвращает *this
```

<a id="sym-1714595"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1540 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_indirect::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1540–1543

```
1541 Обновляет it_ операцией += с n
1542 Возвращает *this
```

<a id="sym-1714596"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1545 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_indirect::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1545–1548

```
1546 Обновляет it_ операцией -= с n
1547 Возвращает *this
```

<a id="sym-1714597"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1550 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_indirect::iterator::operator -(const iterator & it) const
```

AST · строки 1550–1553

```
1551 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1552 Возвращает it_ - it.it_
```

<a id="sym-1714598"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1557 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_indirect::iterator::operator *() const
```

AST · строки 1557–1561

```
1559 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
1560 Возвращает (*this) ().data_ (*it_)
```

<a id="sym-1714599"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1563 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::vector_indirect::iterator::operator [] (difference_type n) const
```

AST · строки 1563–1565

```
1564 Возвращает *(*this + n)
```

<a id="sym-1714600"></a>

## boost::numeric::ublas::vector_indirect::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1569 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_indirect::iterator::index() const
```

AST · строки 1569–1571

```
1570 Возвращает it_.index ()
```

<a id="sym-1714601"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1575 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::vector_indirect::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 1575–1579

```
1576 Вызывает container_reference<self_type>::assign (&it ())
1577 Записывает в it_ значение it.it_
1578 Возвращает *this
```

<a id="sym-1714602"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1583 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_indirect::iterator::operator ==(const iterator & it) const
```

AST · строки 1583–1586

```
1584 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1585 Возвращает it_ == it.it_
```

<a id="sym-1714603"></a>

## boost::numeric::ublas::vector_indirect::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1588 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_indirect::iterator::operator <(const iterator & it) const
```

AST · строки 1588–1591

```
1589 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1590 Возвращает it_ < it.it_
```

<a id="sym-1714604"></a>

## boost::numeric::ublas::vector_indirect::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1601 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_indirect::begin()
```

AST · строки 1601–1603

```
1602 Возвращает find (0)
```

<a id="sym-1714605"></a>

## boost::numeric::ublas::vector_indirect::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1605 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::vector_indirect::end()
```

AST · строки 1605–1607

```
1606 Возвращает find (size ())
```

<a id="sym-1714606"></a>

## boost::numeric::ublas::vector_indirect::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1614 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_indirect::rbegin() const
```

AST · строки 1614–1616

```
1615 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714607"></a>

## boost::numeric::ublas::vector_indirect::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1618 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_indirect::crbegin() const
```

AST · строки 1618–1620

```
1619 Возвращает rbegin ()
```

<a id="sym-1714608"></a>

## boost::numeric::ublas::vector_indirect::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1622 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_indirect::rend() const
```

AST · строки 1622–1624

```
1623 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714609"></a>

## boost::numeric::ublas::vector_indirect::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1626 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::vector_indirect::crend() const
```

AST · строки 1626–1628

```
1627 Возвращает rend ()
```

<a id="sym-1714610"></a>

## boost::numeric::ublas::vector_indirect::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1631 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_indirect::rbegin()
```

AST · строки 1631–1633

```
1632 Возвращает reverse_iterator (end ())
```

<a id="sym-1714611"></a>

## boost::numeric::ublas::vector_indirect::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1635 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::vector_indirect::rend()
```

AST · строки 1635–1637

```
1636 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714612"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1647 · function

```
BOOST_UBLAS_INLINE vector_indirect<V,indirect_array<A>> boost::numeric::ublas::project(V & data,const indirect_array<A> & ia)
```

AST · строки 1647–1649

```
1648 Возвращает vector_indirect<V, indirect_array<A> > (data, ia)
```

<a id="sym-1714613"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1652 · function

```
BOOST_UBLAS_INLINE const vector_indirect<const V,indirect_array<A>> boost::numeric::ublas::project(const V & data,const indirect_array<A> & ia)
```

AST · строки 1652–1655

```
1654 Возвращает vector_indirect<const V, indirect_array<A> > (data, ia)
```

<a id="sym-1714614"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1658 · function

```
BOOST_UBLAS_INLINE vector_indirect<V,IA> boost::numeric::ublas::project(vector_indirect<V,IA> & data,const typename vector_indirect<V,IA>::range_type & r)
```

AST · строки 1658–1660

```
1659 Возвращает data.project (r)
```

<a id="sym-1714615"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1663 · function

```
BOOST_UBLAS_INLINE const vector_indirect<V,IA> boost::numeric::ublas::project(const vector_indirect<V,IA> & data,const typename vector_indirect<V,IA>::range_type & r)
```

AST · строки 1663–1665

```
1664 Возвращает data.project (r)
```

<a id="sym-1714616"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1668 · function

```
BOOST_UBLAS_INLINE vector_indirect<V,IA> boost::numeric::ublas::project(vector_indirect<V,IA> & data,const typename vector_indirect<V,IA>::slice_type & s)
```

AST · строки 1668–1670

```
1669 Возвращает data.project (s)
```

<a id="sym-1714617"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1673 · function

```
BOOST_UBLAS_INLINE const vector_indirect<V,IA> boost::numeric::ublas::project(const vector_indirect<V,IA> & data,const typename vector_indirect<V,IA>::slice_type & s)
```

AST · строки 1673–1675

```
1674 Возвращает data.project (s)
```

<a id="sym-1714618"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1678 · function

```
BOOST_UBLAS_INLINE vector_indirect<V,indirect_array<A>> boost::numeric::ublas::project(vector_indirect<V,indirect_array<A>> & data,const indirect_array<A> & ia)
```

AST · строки 1678–1680

```
1679 Возвращает data.project (ia)
```

<a id="sym-1714619"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_proxy.hpp, строка 1683 · function

```
BOOST_UBLAS_INLINE const vector_indirect<V,indirect_array<A>> boost::numeric::ublas::project(const vector_indirect<V,indirect_array<A>> & data,const indirect_array<A> & ia)
```

AST · строки 1683–1685

```
1684 Возвращает data.project (ia)
```

<a id="sym-1714620"></a>

## boost::numeric::ublas::sparse_vector_element::get_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 66 · function

```
void boost::numeric::ublas::sparse_vector_element::get_d() const
```

AST · строки 66–72

```
67 Объявляет — pointer p = (*this) ().find_element (i_);
68 Если (p)
69   Записывает в d_ значение *p
70 Иначе
71   Записывает в d_ значение value_type/*zero*/()
```

<a id="sym-1714621"></a>

## boost::numeric::ublas::sparse_vector_element::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 74 · function

```
void boost::numeric::ublas::sparse_vector_element::set(const value_type & s) const
```

AST · строки 74–80

```
75 Объявляет — pointer p = (*this) ().find_element (i_);
76 Если (!p)
77   Вызывает (*this) ().insert_element (i_, s)
78 Иначе
79   Записывает в *p значение s
```

<a id="sym-1714622"></a>

## boost::numeric::ublas::sparse_vector_element::sparse_vector_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 84 · function

```
boost::numeric::ublas::sparse_vector_element::sparse_vector_element(vector_type & v,size_type i)
```

AST · строки 84–86

```
84 Инициализирует — : container_reference<vector_type> (v), i_ (i)
85 Пустое тело функции.
```

<a id="sym-1714623"></a>

## boost::numeric::ublas::sparse_vector_element::sparse_vector_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 88 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_vector_element::sparse_vector_element(const sparse_vector_element & p)
```

AST · строки 88–89

```
88 Инициализирует — : container_reference<vector_type> (p), i_ (p.i_)
89 Пустое тело функции.
```

<a id="sym-1714624"></a>

## boost::numeric::ublas::sparse_vector_element::~sparse_vector_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 91 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_vector_element::~sparse_vector_element()
```

AST · строки 91–92

```
91 Пустое тело функции.
```

<a id="sym-1714625"></a>

## boost::numeric::ublas::sparse_vector_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 96 · function

```
BOOST_UBLAS_INLINE sparse_vector_element & boost::numeric::ublas::sparse_vector_element::operator =(const sparse_vector_element & p)
```

Границы Ctags · строки 96–101

```
98 Вызывает p.get_d ()
99 Вызывает set (p.d_)
100 Возвращает *this
```

<a id="sym-1714626"></a>

## boost::numeric::ublas::sparse_vector_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 104 · function

```
BOOST_UBLAS_INLINE sparse_vector_element & boost::numeric::ublas::sparse_vector_element::operator =(const D & d)
```

Границы Ctags · строки 104–107

```
105 Вызывает set (d)
106 Возвращает *this
```

<a id="sym-1714627"></a>

## boost::numeric::ublas::sparse_vector_element::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 110 · function

```
BOOST_UBLAS_INLINE sparse_vector_element & boost::numeric::ublas::sparse_vector_element::operator +=(const D & d)
```

Границы Ctags · строки 110–115

```
111 Вызывает get_d ()
112 Обновляет d_ операцией += с d
113 Вызывает set (d_)
114 Возвращает *this
```

<a id="sym-1714628"></a>

## boost::numeric::ublas::sparse_vector_element::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 118 · function

```
BOOST_UBLAS_INLINE sparse_vector_element & boost::numeric::ublas::sparse_vector_element::operator -=(const D & d)
```

Границы Ctags · строки 118–123

```
119 Вызывает get_d ()
120 Обновляет d_ операцией -= с d
121 Вызывает set (d_)
122 Возвращает *this
```

<a id="sym-1714629"></a>

## boost::numeric::ublas::sparse_vector_element::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 126 · function

```
BOOST_UBLAS_INLINE sparse_vector_element & boost::numeric::ublas::sparse_vector_element::operator *=(const D & d)
```

Границы Ctags · строки 126–131

```
127 Вызывает get_d ()
128 Обновляет d_ операцией *= с d
129 Вызывает set (d_)
130 Возвращает *this
```

<a id="sym-1714630"></a>

## boost::numeric::ublas::sparse_vector_element::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 134 · function

```
BOOST_UBLAS_INLINE sparse_vector_element & boost::numeric::ublas::sparse_vector_element::operator /=(const D & d)
```

Границы Ctags · строки 134–139

```
135 Вызывает get_d ()
136 Обновляет d_ операцией /= с d
137 Вызывает set (d_)
138 Возвращает *this
```

<a id="sym-1714631"></a>

## boost::numeric::ublas::sparse_vector_element::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 144 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::sparse_vector_element::operator ==(const D & d) const
```

AST · строки 144–147

```
145 Вызывает get_d ()
146 Возвращает d_ == d
```

<a id="sym-1714632"></a>

## boost::numeric::ublas::sparse_vector_element::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 150 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::sparse_vector_element::operator !=(const D & d) const
```

AST · строки 150–153

```
151 Вызывает get_d ()
152 Возвращает d_ != d
```

<a id="sym-1714633"></a>

## boost::numeric::ublas::sparse_vector_element::operator const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 157 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_vector_element::operator const_reference() const
```

Границы Ctags · строки 157–160

```
158 Вызывает get_d ()
159 Возвращает d_
```

<a id="sym-1714634"></a>

## boost::numeric::ublas::sparse_vector_element::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 164 · function

```
BOOST_UBLAS_INLINE value_type & boost::numeric::ublas::sparse_vector_element::ref() const
```

Границы Ctags · строки 164–170

```
165 Объявляет — const pointer p = (*this) ().find_element (i_);
166 Если (!p)
167   Возвращает (*this) ().insert_element (i_, value_type/*zero*/())
168 Иначе
169   Возвращает *p
```

<a id="sym-1714635"></a>

## boost::numeric::ublas::detail::element_reference::get_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 184 · function

```
reference boost::numeric::ublas::detail::element_reference::get_reference(reference r)
```

AST · строки 184–187

```
186 Возвращает r
```

<a id="sym-1714636"></a>

## boost::numeric::ublas::detail::element_reference::get_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 192 · function

```
reference boost::numeric::ublas::detail::element_reference::get_reference(const sparse_vector_element<V> & sve)
```

AST · строки 192–195

```
194 Возвращает sve.ref ()
```

<a id="sym-1714637"></a>

## boost::numeric::ublas::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 199 · function

```
detail::element_reference<VER>::reference boost::numeric::ublas::ref(VER & ver)
```

AST · строки 199–201

```
200 Возвращает detail::element_reference<VER>::get_reference (ver)
```

<a id="sym-1714638"></a>

## boost::numeric::ublas::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 203 · function

```
detail::element_reference<VER>::reference boost::numeric::ublas::ref(const VER & ver)
```

AST · строки 203–205

```
204 Возвращает detail::element_reference<VER>::get_reference (ver)
```

<a id="sym-1714639"></a>

## boost::numeric::ublas::type_traits::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 223 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::real(const_reference t)
```

AST · строки 223–225

```
224 Возвращает type_traits<element_type>::real (t)
```

<a id="sym-1714640"></a>

## boost::numeric::ublas::type_traits::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 228 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::imag(const_reference t)
```

AST · строки 228–230

```
229 Возвращает type_traits<element_type>::imag (t)
```

<a id="sym-1714641"></a>

## boost::numeric::ublas::type_traits::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 233 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::type_traits::conj(const_reference t)
```

AST · строки 233–235

```
234 Возвращает type_traits<element_type>::conj (t)
```

<a id="sym-1714642"></a>

## boost::numeric::ublas::type_traits::type_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 239 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::type_abs(const_reference t)
```

AST · строки 239–241

```
240 Возвращает type_traits<element_type>::type_abs (t)
```

<a id="sym-1714643"></a>

## boost::numeric::ublas::type_traits::type_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::type_traits::type_sqrt(const_reference t)
```

AST · строки 244–246

```
245 Возвращает type_traits<element_type>::type_sqrt (t)
```

<a id="sym-1714644"></a>

## boost::numeric::ublas::type_traits::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 250 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_1(const_reference t)
```

AST · строки 250–252

```
251 Возвращает type_traits<element_type>::norm_1 (t)
```

<a id="sym-1714645"></a>

## boost::numeric::ublas::type_traits::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 255 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_2(const_reference t)
```

AST · строки 255–257

```
256 Возвращает type_traits<element_type>::norm_2 (t)
```

<a id="sym-1714646"></a>

## boost::numeric::ublas::type_traits::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 260 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_inf(const_reference t)
```

AST · строки 260–262

```
261 Возвращает type_traits<element_type>::norm_inf (t)
```

<a id="sym-1714647"></a>

## boost::numeric::ublas::type_traits::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 266 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::type_traits::equals(const_reference t1,const_reference t2)
```

AST · строки 266–268

```
267 Возвращает type_traits<element_type>::equals (t1, t2)
```

<a id="sym-1714648"></a>

## boost::numeric::ublas::mapped_vector::mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 333 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::mapped_vector()
```

AST · строки 333–335

```
333 Инициализирует — : vector_container<self_type> (), size_ (0), data_ ()
335 Пустое тело функции.
```

<a id="sym-1714649"></a>

## boost::numeric::ublas::mapped_vector::mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 337 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::mapped_vector(size_type size,size_type non_zeros=0)
```

AST · строки 337–341

```
337 Инициализирует — : vector_container<self_type> (), size_ (size), data_ ()
340 Вызывает detail::map_reserve (data(), restrict_capacity (non_zeros))
```

<a id="sym-1714650"></a>

## boost::numeric::ublas::mapped_vector::mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 343 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::mapped_vector(const mapped_vector & v)
```

AST · строки 343–345

```
343 Инициализирует — : vector_container<self_type> (), size_ (v.size_), data_ (v.data_)
345 Пустое тело функции.
```

<a id="sym-1714651"></a>

## boost::numeric::ublas::mapped_vector::mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 348 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::mapped_vector(const vector_expression<AE> & ae,size_type non_zeros=0)
```

AST · строки 348–353

```
348 Инициализирует — : vector_container<self_type> (), size_ (ae ().size ()), data_ ()
351 Вызывает detail::map_reserve (data(), restrict_capacity (non_zeros))
352 Вызывает vector_assign<scalar_assign> (*this, ae)
```

<a id="sym-1714652"></a>

## boost::numeric::ublas::mapped_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 357 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector::size() const
```

AST · строки 357–359

```
358 Возвращает size_
```

<a id="sym-1714653"></a>

## boost::numeric::ublas::mapped_vector::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 361 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector::nnz_capacity() const
```

AST · строки 361–363

```
362 Возвращает detail::map_capacity (data ())
```

<a id="sym-1714654"></a>

## boost::numeric::ublas::mapped_vector::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 365 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector::nnz() const
```

AST · строки 365–367

```
366 Возвращает data (). size ()
```

<a id="sym-1714655"></a>

## boost::numeric::ublas::mapped_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 371 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::mapped_vector::data() const
```

Границы Ctags · строки 371–373

```
372 Возвращает data_
```

<a id="sym-1714656"></a>

## boost::numeric::ublas::mapped_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 375 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::mapped_vector::data()
```

Границы Ctags · строки 375–377

```
376 Возвращает data_
```

<a id="sym-1714657"></a>

## boost::numeric::ublas::mapped_vector::restrict_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 382 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector::restrict_capacity(size_type non_zeros) const
```

AST · строки 382–385

```
383 Записывает в non_zeros значение (std::min) (non_zeros, size_)
384 Возвращает non_zeros
```

<a id="sym-1714658"></a>

## boost::numeric::ublas::mapped_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 388 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector::resize(size_type size,bool preserve=true)
```

AST · строки 388–396

```
389 Записывает в size_ значение size
390 Если (preserve)
391   Вызывает data ().erase (data ().lower_bound(size_), data ().end())
393 Иначе
394   Вызывает data ().clear ()
```

<a id="sym-1714659"></a>

## boost::numeric::ublas::mapped_vector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 400 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector::reserve(size_type non_zeros,bool=true)
```

AST · строки 400–402

```
401 Вызывает detail::map_reserve (data (), restrict_capacity (non_zeros))
```

<a id="sym-1714660"></a>

## boost::numeric::ublas::mapped_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 406 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::mapped_vector::find_element(size_type i)
```

AST · строки 406–408

```
407 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i))
```

<a id="sym-1714661"></a>

## boost::numeric::ublas::mapped_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 410 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::mapped_vector::find_element(size_type i) const
```

AST · строки 410–416

```
411 Объявляет — const_subiterator_type it (data ().find (i));
412 Если (it == data ().end ())
413   Возвращает 0
414 Вызывает BOOST_UBLAS_CHECK ((*it).first == i, internal_logic ())
415 Возвращает &(*it).second
```

<a id="sym-1714662"></a>

## boost::numeric::ublas::mapped_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 420 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_vector::operator () (size_type i) const
```

AST · строки 420–427

```
421 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
422 Объявляет — const_subiterator_type it (data ().find (i));
423 Если (it == data ().end ())
424   Возвращает zero_
425 Вызывает BOOST_UBLAS_CHECK ((*it).first == i, internal_logic ())
426 Возвращает (*it).second
```

<a id="sym-1714663"></a>

## boost::numeric::ublas::mapped_vector::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 429 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_vector::ref(size_type i)
```

AST с фрагментами · строки 429–434

```
430 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
431 Объявляет — std::pair<subiterator_type, bool> ii (data ().insert (typename array_type::value_type (i, value_type/*zero*/())));
432 Вызывает BOOST_UBLAS_CHECK ((ii.first)->first == i, internal_logic ())
433 Возвращает (ii.first)->second
```

<a id="sym-1714664"></a>

## boost::numeric::ublas::mapped_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 436 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_vector::operator () (size_type i)
```

AST · строки 436–443

```
437 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_VECTOR_SPARSE
438   Возвращает ref (i)
439   Ветка препроцессора — #else
440     Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
441     Возвращает reference (*this, i)
```

<a id="sym-1714665"></a>

## boost::numeric::ublas::mapped_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 446 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_vector::operator [] (size_type i) const
```

AST · строки 446–448

```
447 Возвращает (*this) (i)
```

<a id="sym-1714666"></a>

## boost::numeric::ublas::mapped_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 450 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_vector::operator [] (size_type i)
```

AST · строки 450–452

```
451 Возвращает (*this) (i)
```

<a id="sym-1714667"></a>

## boost::numeric::ublas::mapped_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 456 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_vector::insert_element(size_type i,const_reference t)
```

AST с фрагментами · строки 456–463

```
457 Объявляет — std::pair<subiterator_type, bool> ii = data ().insert (typename array_type::value_type (i, t));
458 Вызывает BOOST_UBLAS_CHECK (ii.second, bad_index ())
459 Вызывает BOOST_UBLAS_CHECK ((ii.first)->first == i, internal_logic ())
460 Если (!ii.second)
461   Записывает в (ii.first)->second значение t
462 Возвращает (ii.first)->second
```

<a id="sym-1714668"></a>

## boost::numeric::ublas::mapped_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 465 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector::erase_element(size_type i)
```

AST · строки 465–470

```
466 Объявляет — subiterator_type it = data ().find (i);
467 Если (it == data ().end ())
468   Завершает вызов без значения
469 Вызывает data ().erase (it)
```

<a id="sym-1714669"></a>

## boost::numeric::ublas::mapped_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 474 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector::clear()
```

AST · строки 474–476

```
475 Вызывает data ().clear ()
```

<a id="sym-1714670"></a>

## boost::numeric::ublas::mapped_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 480 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator =(const mapped_vector & v)
```

Границы Ctags · строки 480–486

```
481 Если (this != &v)
482   Записывает в size_ значение v.size_
483   Записывает в data () значение v.data ()
485 Возвращает *this
```

<a id="sym-1714671"></a>

## boost::numeric::ublas::mapped_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 489 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 489–493

```
490 Вызывает resize (v ().size (), false)
491 Вызывает assign (v)
492 Возвращает *this
```

<a id="sym-1714672"></a>

## boost::numeric::ublas::mapped_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 495 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::assign_temporary(mapped_vector & v)
```

Границы Ctags · строки 495–498

```
496 Вызывает swap (v)
497 Возвращает *this
```

<a id="sym-1714673"></a>

## boost::numeric::ublas::mapped_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 501 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 501–504

```
502 Объявляет — self_type temporary (ae, detail::map_capacity (data()));
503 Возвращает assign_temporary (temporary)
```

<a id="sym-1714674"></a>

## boost::numeric::ublas::mapped_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 507 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 507–510

```
508 Вызывает vector_assign<scalar_assign> (*this, ae)
509 Возвращает *this
```

<a id="sym-1714675"></a>

## boost::numeric::ublas::mapped_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 515 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 515–518

```
516 Объявляет — self_type temporary (*this + ae, detail::map_capacity (data()));
517 Возвращает assign_temporary (temporary)
```

<a id="sym-1714676"></a>

## boost::numeric::ublas::mapped_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 521 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator +=(const vector_container<C> & v)
```

Границы Ctags · строки 521–524

```
522 Вызывает plus_assign (v)
523 Возвращает *this
```

<a id="sym-1714677"></a>

## boost::numeric::ublas::mapped_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 527 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 527–530

```
528 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
529 Возвращает *this
```

<a id="sym-1714678"></a>

## boost::numeric::ublas::mapped_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 533 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 533–536

```
534 Объявляет — self_type temporary (*this - ae, detail::map_capacity (data()));
535 Возвращает assign_temporary (temporary)
```

<a id="sym-1714679"></a>

## boost::numeric::ublas::mapped_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 539 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator -=(const vector_container<C> & v)
```

Границы Ctags · строки 539–542

```
540 Вызывает minus_assign (v)
541 Возвращает *this
```

<a id="sym-1714680"></a>

## boost::numeric::ublas::mapped_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 545 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 545–548

```
546 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
547 Возвращает *this
```

<a id="sym-1714681"></a>

## boost::numeric::ublas::mapped_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 551 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator *=(const AT & at)
```

Границы Ctags · строки 551–554

```
552 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
553 Возвращает *this
```

<a id="sym-1714682"></a>

## boost::numeric::ublas::mapped_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 557 · function

```
BOOST_UBLAS_INLINE mapped_vector & boost::numeric::ublas::mapped_vector::operator /=(const AT & at)
```

Границы Ctags · строки 557–560

```
558 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
559 Возвращает *this
```

<a id="sym-1714683"></a>

## boost::numeric::ublas::mapped_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 564 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector::swap(mapped_vector & v)
```

AST · строки 564–569

```
565 Если (this != &v)
566   Вызывает std::swap (size_, v.size_)
567   Вызывает data ().swap (v.data ())
```

<a id="sym-1714684"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 571 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(mapped_vector & v1,mapped_vector & v2)
```

AST · строки 571–573

```
572 Вызывает v1.swap (v2)
```

<a id="sym-1714685"></a>

## boost::numeric::ublas::mapped_vector::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 582 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_vector::at_element(size_type i)
```

AST · строки 582–588

```
583 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
584 Объявляет — subiterator_type it (data ().find (i));
585 Вызывает BOOST_UBLAS_CHECK (it != data ().end(), bad_index ())
586 Вызывает BOOST_UBLAS_CHECK ((*it).first == i, internal_logic ())
587 Возвращает it->second
```

<a id="sym-1714686"></a>

## boost::numeric::ublas::mapped_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 596 · function

```
const_iterator boost::numeric::ublas::mapped_vector::find(size_type i) const
```

AST · строки 596–598

```
597 Возвращает const_iterator (*this, data ().lower_bound (i))
```

<a id="sym-1714687"></a>

## boost::numeric::ublas::mapped_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 600 · function

```
iterator boost::numeric::ublas::mapped_vector::find(size_type i)
```

AST · строки 600–602

```
601 Возвращает iterator (*this, data ().lower_bound (i))
```

<a id="sym-1714688"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 617 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::const_iterator::const_iterator()
```

AST · строки 617–618

```
617 Инициализирует — : container_const_reference<self_type> (), it_ ()
618 Пустое тело функции.
```

<a id="sym-1714689"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 620 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::const_iterator::const_iterator(const self_type & v,const const_subiterator_type & it)
```

AST · строки 620–621

```
620 Инициализирует — : container_const_reference<self_type> (v), it_ (it)
621 Пустое тело функции.
```

<a id="sym-1714690"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 623 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 623–624

```
623 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
624 Пустое тело функции.
```

<a id="sym-1714691"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 628 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::mapped_vector::const_iterator::operator ++()
```

Границы Ctags · строки 628–631

```
629 Операция — ++ it_
630 Возвращает *this
```

<a id="sym-1714692"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 633 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::mapped_vector::const_iterator::operator --()
```

Границы Ctags · строки 633–636

```
634 Операция — -- it_
635 Возвращает *this
```

<a id="sym-1714693"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 640 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_vector::const_iterator::operator *() const
```

AST · строки 640–643

```
641 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
642 Возвращает (*it_).second
```

<a id="sym-1714694"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 647 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector::const_iterator::index() const
```

AST · строки 647–651

```
648 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().end (), bad_index ())
649 Вызывает BOOST_UBLAS_CHECK ((*it_).first < (*this) ().size (), bad_index ())
650 Возвращает (*it_).first
```

<a id="sym-1714695"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 655 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::mapped_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 655–659

```
656 Вызывает container_const_reference<self_type>::assign (&it ())
657 Записывает в it_ значение it.it_
658 Возвращает *this
```

<a id="sym-1714696"></a>

## boost::numeric::ublas::mapped_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 663 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 663–666

```
664 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
665 Возвращает it_ == it.it_
```

<a id="sym-1714697"></a>

## boost::numeric::ublas::mapped_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 673 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::mapped_vector::begin() const
```

AST · строки 673–675

```
674 Возвращает const_iterator (*this, data ().begin ())
```

<a id="sym-1714698"></a>

## boost::numeric::ublas::mapped_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 677 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::mapped_vector::cbegin() const
```

AST · строки 677–679

```
678 Возвращает begin ()
```

<a id="sym-1714699"></a>

## boost::numeric::ublas::mapped_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 681 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::mapped_vector::end() const
```

AST · строки 681–683

```
682 Возвращает const_iterator (*this, data ().end ())
```

<a id="sym-1714700"></a>

## boost::numeric::ublas::mapped_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 685 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::mapped_vector::cend() const
```

AST · строки 685–687

```
686 Возвращает end ()
```

<a id="sym-1714701"></a>

## boost::numeric::ublas::mapped_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 701 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::iterator::iterator()
```

AST · строки 701–702

```
701 Инициализирует — : container_reference<self_type> (), it_ ()
702 Пустое тело функции.
```

<a id="sym-1714702"></a>

## boost::numeric::ublas::mapped_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 704 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector::iterator::iterator(self_type & v,const subiterator_type & it)
```

AST · строки 704–705

```
704 Инициализирует — : container_reference<self_type> (v), it_ (it)
705 Пустое тело функции.
```

<a id="sym-1714703"></a>

## boost::numeric::ublas::mapped_vector::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 709 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::mapped_vector::iterator::operator ++()
```

Границы Ctags · строки 709–712

```
710 Операция — ++ it_
711 Возвращает *this
```

<a id="sym-1714704"></a>

## boost::numeric::ublas::mapped_vector::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 714 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::mapped_vector::iterator::operator --()
```

Границы Ctags · строки 714–717

```
715 Операция — -- it_
716 Возвращает *this
```

<a id="sym-1714705"></a>

## boost::numeric::ublas::mapped_vector::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 721 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_vector::iterator::operator *() const
```

AST · строки 721–724

```
722 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
723 Возвращает (*it_).second
```

<a id="sym-1714706"></a>

## boost::numeric::ublas::mapped_vector::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 728 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector::iterator::index() const
```

AST · строки 728–732

```
729 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().end (), bad_index ())
730 Вызывает BOOST_UBLAS_CHECK ((*it_).first < (*this) ().size (), bad_index ())
731 Возвращает (*it_).first
```

<a id="sym-1714707"></a>

## boost::numeric::ublas::mapped_vector::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 736 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::mapped_vector::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 736–740

```
737 Вызывает container_reference<self_type>::assign (&it ())
738 Записывает в it_ значение it.it_
739 Возвращает *this
```

<a id="sym-1714708"></a>

## boost::numeric::ublas::mapped_vector::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 744 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_vector::iterator::operator ==(const iterator & it) const
```

AST · строки 744–747

```
745 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
746 Возвращает it_ == it.it_
```

<a id="sym-1714709"></a>

## boost::numeric::ublas::mapped_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 756 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::mapped_vector::begin()
```

AST · строки 756–758

```
757 Возвращает iterator (*this, data ().begin ())
```

<a id="sym-1714710"></a>

## boost::numeric::ublas::mapped_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 760 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::mapped_vector::end()
```

AST · строки 760–762

```
761 Возвращает iterator (*this, data ().end ())
```

<a id="sym-1714711"></a>

## boost::numeric::ublas::mapped_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 769 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::mapped_vector::rbegin() const
```

AST · строки 769–771

```
770 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714712"></a>

## boost::numeric::ublas::mapped_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 773 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::mapped_vector::crbegin() const
```

AST · строки 773–775

```
774 Возвращает rbegin ()
```

<a id="sym-1714713"></a>

## boost::numeric::ublas::mapped_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 777 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::mapped_vector::rend() const
```

AST · строки 777–779

```
778 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714714"></a>

## boost::numeric::ublas::mapped_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 781 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::mapped_vector::crend() const
```

AST · строки 781–783

```
782 Возвращает rend ()
```

<a id="sym-1714715"></a>

## boost::numeric::ublas::mapped_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 785 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::mapped_vector::rbegin()
```

AST · строки 785–787

```
786 Возвращает reverse_iterator (end ())
```

<a id="sym-1714716"></a>

## boost::numeric::ublas::mapped_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 789 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::mapped_vector::rend()
```

AST · строки 789–791

```
790 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714717"></a>

## boost::numeric::ublas::mapped_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 795 · function

```
void boost::numeric::ublas::mapped_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 795–802

```
796 Объявляет — serialization::collection_size_type s (size_);
797 Операция — ar & serialization::make_nvp("size",s)
798 Если (Archive::is_loading::value)
799   Записывает в size_ значение s
801 Операция — ar & serialization::make_nvp("data", data_)
```

<a id="sym-1714718"></a>

## boost::numeric::ublas::compressed_vector::compressed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 869 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::compressed_vector()
```

AST · строки 869–874

```
869 Инициализирует — : vector_container<self_type> (), size_ (0), capacity_ (restrict_capacity (0)), filled_ (0), index_data_ (capacity_), value_data_ (capacity_)
873 Вызывает storage_invariants ()
```

<a id="sym-1714719"></a>

## boost::numeric::ublas::compressed_vector::compressed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 876 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::compressed_vector(size_type size,size_type non_zeros=0)
```

AST · строки 876–881

```
876 Инициализирует — : vector_container<self_type> (), size_ (size), capacity_ (restrict_capacity (non_zeros)), filled_ (0), index_data_ (capacity_), value_data_ (capacity_)
880 Вызывает storage_invariants ()
```

<a id="sym-1714720"></a>

## boost::numeric::ublas::compressed_vector::compressed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 883 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::compressed_vector(const compressed_vector & v)
```

AST · строки 883–888

```
883 Инициализирует — : vector_container<self_type> (), size_ (v.size_), capacity_ (v.capacity_), filled_ (v.filled_), index_data_ (v.index_data_), value_data_ (v.value_data_)
887 Вызывает storage_invariants ()
```

<a id="sym-1714721"></a>

## boost::numeric::ublas::compressed_vector::compressed_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 891 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::compressed_vector(const vector_expression<AE> & ae,size_type non_zeros=0)
```

AST · строки 891–897

```
891 Инициализирует — : vector_container<self_type> (), size_ (ae ().size ()), capacity_ (restrict_capacity (non_zeros)), filled_ (0), index_data_ (capacity_), value_data_ (capacity_)
895 Вызывает storage_invariants ()
896 Вызывает vector_assign<scalar_assign> (*this, ae)
```

<a id="sym-1714722"></a>

## boost::numeric::ublas::compressed_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 901 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::size() const
```

AST · строки 901–903

```
902 Возвращает size_
```

<a id="sym-1714723"></a>

## boost::numeric::ublas::compressed_vector::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 905 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::nnz_capacity() const
```

AST · строки 905–907

```
906 Возвращает capacity_
```

<a id="sym-1714724"></a>

## boost::numeric::ublas::compressed_vector::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 909 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::nnz() const
```

AST · строки 909–911

```
910 Возвращает filled_
```

<a id="sym-1714725"></a>

## boost::numeric::ublas::compressed_vector::index_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 915 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::index_base()
```

AST · строки 915–917

```
916 Возвращает IB
```

<a id="sym-1714726"></a>

## boost::numeric::ublas::compressed_vector::filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 919 · function

```
BOOST_UBLAS_INLINE typename index_array_type::size_type boost::numeric::ublas::compressed_vector::filled() const
```

AST · строки 919–921

```
920 Возвращает filled_
```

<a id="sym-1714727"></a>

## boost::numeric::ublas::compressed_vector::index_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 923 · function

```
BOOST_UBLAS_INLINE const index_array_type & boost::numeric::ublas::compressed_vector::index_data() const
```

Границы Ctags · строки 923–925

```
924 Возвращает index_data_
```

<a id="sym-1714728"></a>

## boost::numeric::ublas::compressed_vector::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 927 · function

```
BOOST_UBLAS_INLINE const value_array_type & boost::numeric::ublas::compressed_vector::value_data() const
```

Границы Ctags · строки 927–929

```
928 Возвращает value_data_
```

<a id="sym-1714729"></a>

## boost::numeric::ublas::compressed_vector::set_filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 931 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::set_filled(const typename index_array_type::size_type & filled)
```

AST · строки 931–934

```
932 Записывает в filled_ значение filled
933 Вызывает storage_invariants ()
```

<a id="sym-1714730"></a>

## boost::numeric::ublas::compressed_vector::index_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 936 · function

```
BOOST_UBLAS_INLINE index_array_type & boost::numeric::ublas::compressed_vector::index_data()
```

Границы Ctags · строки 936–938

```
937 Возвращает index_data_
```

<a id="sym-1714731"></a>

## boost::numeric::ublas::compressed_vector::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 940 · function

```
BOOST_UBLAS_INLINE value_array_type & boost::numeric::ublas::compressed_vector::value_data()
```

Границы Ctags · строки 940–942

```
941 Возвращает value_data_
```

<a id="sym-1714732"></a>

## boost::numeric::ublas::compressed_vector::restrict_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 947 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::restrict_capacity(size_type non_zeros) const
```

AST · строки 947–951

```
948 Записывает в non_zeros значение (std::max) (non_zeros, size_type (1))
949 Записывает в non_zeros значение (std::min) (non_zeros, size_)
950 Возвращает non_zeros
```

<a id="sym-1714733"></a>

## boost::numeric::ublas::compressed_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 954 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::resize(size_type size,bool preserve=true)
```

AST · строки 954–971

```
955 Записывает в size_ значение size
956 Записывает в capacity_ значение restrict_capacity (capacity_)
957 Если (preserve)
958   Вызывает index_data_. resize (capacity_, size_type ())
959   Вызывает value_data_. resize (capacity_, value_type ())
960   Записывает в filled_ значение (std::min) (capacity_, filled_)
961   Цикл с условием — while ((filled_ > 0) && (zero_based(index_data_[filled_ - 1]) >= size))
962     Операция — --filled_
965 Иначе
966   Вызывает index_data_. resize (capacity_)
967   Вызывает value_data_. resize (capacity_)
968   Записывает в filled_ значение 0
970 Вызывает storage_invariants ()
```

<a id="sym-1714734"></a>

## boost::numeric::ublas::compressed_vector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 975 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::reserve(size_type non_zeros,bool preserve=true)
```

AST · строки 975–988

```
976 Записывает в capacity_ значение restrict_capacity (non_zeros)
977 Если (preserve)
978   Вызывает index_data_. resize (capacity_, size_type ())
979   Вызывает value_data_. resize (capacity_, value_type ())
980   Записывает в filled_ значение (std::min) (capacity_, filled_)
982 Иначе
983   Вызывает index_data_. resize (capacity_)
984   Вызывает value_data_. resize (capacity_)
985   Записывает в filled_ значение 0
987 Вызывает storage_invariants ()
```

<a id="sym-1714735"></a>

## boost::numeric::ublas::compressed_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 992 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::compressed_vector::find_element(size_type i)
```

AST · строки 992–994

```
993 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i))
```

<a id="sym-1714736"></a>

## boost::numeric::ublas::compressed_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 996 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::compressed_vector::find_element(size_type i) const
```

AST · строки 996–1001

```
997 Объявляет — const_subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
998 Если (it == index_data_.begin () + filled_ || *it != k_based (i))
999   Возвращает 0
1000 Возвращает &value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714737"></a>

## boost::numeric::ublas::compressed_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1005 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::compressed_vector::operator () (size_type i) const
```

AST · строки 1005–1011

```
1006 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1007 Объявляет — const_subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1008 Если (it == index_data_.begin () + filled_ || *it != k_based (i))
1009   Возвращает zero_
1010 Возвращает value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714738"></a>

## boost::numeric::ublas::compressed_vector::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1013 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::compressed_vector::ref(size_type i)
```

AST · строки 1013–1020

```
1014 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1015 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1016 Если (it == index_data_.begin () + filled_ || *it != k_based (i))
1017   Возвращает insert_element (i, value_type/*zero*/())
1018 Иначе
1019   Возвращает value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714739"></a>

## boost::numeric::ublas::compressed_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1022 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::compressed_vector::operator () (size_type i)
```

AST · строки 1022–1029

```
1023 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_VECTOR_SPARSE
1024   Возвращает ref (i)
1025   Ветка препроцессора — #else
1026     Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1027     Возвращает reference (*this, i)
```

<a id="sym-1714740"></a>

## boost::numeric::ublas::compressed_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1032 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::compressed_vector::operator [] (size_type i) const
```

AST · строки 1032–1034

```
1033 Возвращает (*this) (i)
```

<a id="sym-1714741"></a>

## boost::numeric::ublas::compressed_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1036 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::compressed_vector::operator [] (size_type i)
```

AST · строки 1036–1038

```
1037 Возвращает (*this) (i)
```

<a id="sym-1714742"></a>

## boost::numeric::ublas::compressed_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1042 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::compressed_vector::insert_element(size_type i,const_reference t)
```

AST с фрагментами · строки 1042–1059

```
1043 Вызывает BOOST_UBLAS_CHECK (!find_element (i), bad_index ())
1044 Если (filled_ >= capacity_)
1045   Вызывает reserve (2 * capacity_, true)
1046 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1048 Объявляет — typename std::iterator_traits<subiterator_type>::difference_type n = it - index_data_.begin ();
1049 Вызывает BOOST_UBLAS_CHECK (filled_ == 0 || filled_ == typename index_array_type::size_type (n) || *it != k_based (i), internal_logic ())
1050 Операция — ++ filled_
1051 Записывает в it значение index_data_.begin () + n
1052 Вызывает std::copy_backward (it, index_data_.begin () + filled_ - 1, index_data_.begin () + filled_)
1053 Записывает в *it значение k_based (i)
1054 Объявляет — typename value_array_type::iterator itt (value_data_.begin () + n);
1055 Вызывает std::copy_backward (itt, value_data_.begin () + filled_ - 1, value_data_.begin () + filled_)
1056 Записывает в *itt значение t
1057 Вызывает storage_invariants ()
1058 Возвращает *itt
```

<a id="sym-1714743"></a>

## boost::numeric::ublas::compressed_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1061 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::erase_element(size_type i)
```

AST с фрагментами · строки 1061–1071

```
1062 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1063 Объявляет — typename std::iterator_traits<subiterator_type>::difference_type n = it - index_data_.begin ();
1064 Если (filled_ > typename index_array_type::size_type (n) && *it == k_based (i))
1065   Вызывает std::copy (it + 1, index_data_.begin () + filled_, it)
1066   Объявляет — typename value_array_type::iterator itt (value_data_.begin () + n);
1067   Вызывает std::copy (itt + 1, value_data_.begin () + filled_, itt)
1068   Операция — -- filled_
1070 Вызывает storage_invariants ()
```

<a id="sym-1714744"></a>

## boost::numeric::ublas::compressed_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1075 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::clear()
```

AST · строки 1075–1078

```
1076 Записывает в filled_ значение 0
1077 Вызывает storage_invariants ()
```

<a id="sym-1714745"></a>

## boost::numeric::ublas::compressed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1082 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator =(const compressed_vector & v)
```

Границы Ctags · строки 1082–1092

```
1083 Если (this != &v)
1084   Записывает в size_ значение v.size_
1085   Записывает в capacity_ значение v.capacity_
1086   Записывает в filled_ значение v.filled_
1087   Записывает в index_data_ значение v.index_data_
1088   Записывает в value_data_ значение v.value_data_
1090 Вызывает storage_invariants ()
1091 Возвращает *this
```

<a id="sym-1714746"></a>

## boost::numeric::ublas::compressed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1095 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 1095–1099

```
1096 Вызывает resize (v ().size (), false)
1097 Вызывает assign (v)
1098 Возвращает *this
```

<a id="sym-1714747"></a>

## boost::numeric::ublas::compressed_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1101 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::assign_temporary(compressed_vector & v)
```

Границы Ctags · строки 1101–1104

```
1102 Вызывает swap (v)
1103 Возвращает *this
```

<a id="sym-1714748"></a>

## boost::numeric::ublas::compressed_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1107 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1107–1110

```
1108 Объявляет — self_type temporary (ae, capacity_);
1109 Возвращает assign_temporary (temporary)
```

<a id="sym-1714749"></a>

## boost::numeric::ublas::compressed_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1113 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1113–1116

```
1114 Вызывает vector_assign<scalar_assign> (*this, ae)
1115 Возвращает *this
```

<a id="sym-1714750"></a>

## boost::numeric::ublas::compressed_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1121 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1121–1124

```
1122 Объявляет — self_type temporary (*this + ae, capacity_);
1123 Возвращает assign_temporary (temporary)
```

<a id="sym-1714751"></a>

## boost::numeric::ublas::compressed_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1127 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator +=(const vector_container<C> & v)
```

Границы Ctags · строки 1127–1130

```
1128 Вызывает plus_assign (v)
1129 Возвращает *this
```

<a id="sym-1714752"></a>

## boost::numeric::ublas::compressed_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1133 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1133–1136

```
1134 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
1135 Возвращает *this
```

<a id="sym-1714753"></a>

## boost::numeric::ublas::compressed_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1139 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1139–1142

```
1140 Объявляет — self_type temporary (*this - ae, capacity_);
1141 Возвращает assign_temporary (temporary)
```

<a id="sym-1714754"></a>

## boost::numeric::ublas::compressed_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1145 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator -=(const vector_container<C> & v)
```

Границы Ctags · строки 1145–1148

```
1146 Вызывает minus_assign (v)
1147 Возвращает *this
```

<a id="sym-1714755"></a>

## boost::numeric::ublas::compressed_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1151 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1151–1154

```
1152 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
1153 Возвращает *this
```

<a id="sym-1714756"></a>

## boost::numeric::ublas::compressed_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1157 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator *=(const AT & at)
```

Границы Ctags · строки 1157–1160

```
1158 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
1159 Возвращает *this
```

<a id="sym-1714757"></a>

## boost::numeric::ublas::compressed_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1163 · function

```
BOOST_UBLAS_INLINE compressed_vector & boost::numeric::ublas::compressed_vector::operator /=(const AT & at)
```

Границы Ctags · строки 1163–1166

```
1164 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
1165 Возвращает *this
```

<a id="sym-1714758"></a>

## boost::numeric::ublas::compressed_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1170 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::swap(compressed_vector & v)
```

AST · строки 1170–1179

```
1171 Если (this != &v)
1172   Вызывает std::swap (size_, v.size_)
1173   Вызывает std::swap (capacity_, v.capacity_)
1174   Вызывает std::swap (filled_, v.filled_)
1175   Вызывает index_data_.swap (v.index_data_)
1176   Вызывает value_data_.swap (v.value_data_)
1178 Вызывает storage_invariants ()
```

<a id="sym-1714759"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1181 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(compressed_vector & v1,compressed_vector & v2)
```

AST · строки 1181–1183

```
1182 Вызывает v1.swap (v2)
```

<a id="sym-1714760"></a>

## boost::numeric::ublas::compressed_vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1187 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::push_back(size_type i,const_reference t)
```

AST · строки 1187–1196

```
1188 Вызывает BOOST_UBLAS_CHECK (filled_ == 0 || index_data_ [filled_ - 1] < k_based (i), external_logic ())
1189 Если (filled_ >= capacity_)
1190   Вызывает reserve (2 * capacity_, true)
1191 Вызывает BOOST_UBLAS_CHECK (filled_ < capacity_, internal_logic ())
1192 Записывает в index_data_ [filled_] значение k_based (i)
1193 Записывает в value_data_ [filled_] значение t
1194 Операция — ++ filled_
1195 Вызывает storage_invariants ()
```

<a id="sym-1714761"></a>

## boost::numeric::ublas::compressed_vector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1198 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_vector::pop_back()
```

AST · строки 1198–1202

```
1199 Вызывает BOOST_UBLAS_CHECK (filled_ > 0, external_logic ())
1200 Операция — -- filled_
1201 Вызывает storage_invariants ()
```

<a id="sym-1714762"></a>

## boost::numeric::ublas::compressed_vector::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1211 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::compressed_vector::at_element(size_type i)
```

AST · строки 1211–1216

```
1212 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1213 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1214 Вызывает BOOST_UBLAS_CHECK (it != index_data_.begin () + filled_ && *it == k_based (i), bad_index ())
1215 Возвращает value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714763"></a>

## boost::numeric::ublas::compressed_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1224 · function

```
const_iterator boost::numeric::ublas::compressed_vector::find(size_type i) const
```

AST · строки 1224–1226

```
1225 Возвращает const_iterator (*this, detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()))
```

<a id="sym-1714764"></a>

## boost::numeric::ublas::compressed_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1228 · function

```
iterator boost::numeric::ublas::compressed_vector::find(size_type i)
```

AST · строки 1228–1230

```
1229 Возвращает iterator (*this, detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()))
```

<a id="sym-1714765"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1245 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::const_iterator::const_iterator()
```

AST · строки 1245–1246

```
1245 Инициализирует — : container_const_reference<self_type> (), it_ ()
1246 Пустое тело функции.
```

<a id="sym-1714766"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1248 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::const_iterator::const_iterator(const self_type & v,const const_subiterator_type & it)
```

AST · строки 1248–1249

```
1248 Инициализирует — : container_const_reference<self_type> (v), it_ (it)
1249 Пустое тело функции.
```

<a id="sym-1714767"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1251 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 1251–1252

```
1251 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
1252 Пустое тело функции.
```

<a id="sym-1714768"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1256 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::compressed_vector::const_iterator::operator ++()
```

Границы Ctags · строки 1256–1259

```
1257 Операция — ++ it_
1258 Возвращает *this
```

<a id="sym-1714769"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1261 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::compressed_vector::const_iterator::operator --()
```

Границы Ctags · строки 1261–1264

```
1262 Операция — -- it_
1263 Возвращает *this
```

<a id="sym-1714770"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1268 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::compressed_vector::const_iterator::operator *() const
```

AST · строки 1268–1271

```
1269 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
1270 Возвращает (*this) ().value_data_ [it_ - (*this) ().index_data_.begin ()]
```

<a id="sym-1714771"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1275 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::const_iterator::index() const
```

AST · строки 1275–1279

```
1276 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().end (), bad_index ())
1277 Вызывает BOOST_UBLAS_CHECK ((*this) ().zero_based (*it_) < (*this) ().size (), bad_index ())
1278 Возвращает (*this) ().zero_based (*it_)
```

<a id="sym-1714772"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1283 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::compressed_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1283–1287

```
1284 Вызывает container_const_reference<self_type>::assign (&it ())
1285 Записывает в it_ значение it.it_
1286 Возвращает *this
```

<a id="sym-1714773"></a>

## boost::numeric::ublas::compressed_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1291 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::compressed_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1291–1294

```
1292 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1293 Возвращает it_ == it.it_
```

<a id="sym-1714774"></a>

## boost::numeric::ublas::compressed_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1301 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::compressed_vector::begin() const
```

AST · строки 1301–1303

```
1302 Возвращает find (0)
```

<a id="sym-1714775"></a>

## boost::numeric::ublas::compressed_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1305 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::compressed_vector::cbegin() const
```

AST · строки 1305–1307

```
1306 Возвращает begin ()
```

<a id="sym-1714776"></a>

## boost::numeric::ublas::compressed_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1309 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::compressed_vector::end() const
```

AST · строки 1309–1311

```
1310 Возвращает find (size_)
```

<a id="sym-1714777"></a>

## boost::numeric::ublas::compressed_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1313 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::compressed_vector::cend() const
```

AST · строки 1313–1315

```
1314 Возвращает end ()
```

<a id="sym-1714778"></a>

## boost::numeric::ublas::compressed_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1329 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::iterator::iterator()
```

AST · строки 1329–1330

```
1329 Инициализирует — : container_reference<self_type> (), it_ ()
1330 Пустое тело функции.
```

<a id="sym-1714779"></a>

## boost::numeric::ublas::compressed_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1332 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_vector::iterator::iterator(self_type & v,const subiterator_type & it)
```

AST · строки 1332–1333

```
1332 Инициализирует — : container_reference<self_type> (v), it_ (it)
1333 Пустое тело функции.
```

<a id="sym-1714780"></a>

## boost::numeric::ublas::compressed_vector::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1337 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::compressed_vector::iterator::operator ++()
```

Границы Ctags · строки 1337–1340

```
1338 Операция — ++ it_
1339 Возвращает *this
```

<a id="sym-1714781"></a>

## boost::numeric::ublas::compressed_vector::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1342 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::compressed_vector::iterator::operator --()
```

Границы Ctags · строки 1342–1345

```
1343 Операция — -- it_
1344 Возвращает *this
```

<a id="sym-1714782"></a>

## boost::numeric::ublas::compressed_vector::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1349 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::compressed_vector::iterator::operator *() const
```

AST · строки 1349–1352

```
1350 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
1351 Возвращает (*this) ().value_data_ [it_ - (*this) ().index_data_.begin ()]
```

<a id="sym-1714783"></a>

## boost::numeric::ublas::compressed_vector::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1356 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::iterator::index() const
```

AST · строки 1356–1360

```
1357 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().end (), bad_index ())
1358 Вызывает BOOST_UBLAS_CHECK ((*this) ().zero_based (*it_) < (*this) ().size (), bad_index ())
1359 Возвращает (*this) ().zero_based (*it_)
```

<a id="sym-1714784"></a>

## boost::numeric::ublas::compressed_vector::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1364 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::compressed_vector::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 1364–1368

```
1365 Вызывает container_reference<self_type>::assign (&it ())
1366 Записывает в it_ значение it.it_
1367 Возвращает *this
```

<a id="sym-1714785"></a>

## boost::numeric::ublas::compressed_vector::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1372 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::compressed_vector::iterator::operator ==(const iterator & it) const
```

AST · строки 1372–1375

```
1373 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1374 Возвращает it_ == it.it_
```

<a id="sym-1714786"></a>

## boost::numeric::ublas::compressed_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1384 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::compressed_vector::begin()
```

AST · строки 1384–1386

```
1385 Возвращает find (0)
```

<a id="sym-1714787"></a>

## boost::numeric::ublas::compressed_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1388 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::compressed_vector::end()
```

AST · строки 1388–1390

```
1389 Возвращает find (size_)
```

<a id="sym-1714788"></a>

## boost::numeric::ublas::compressed_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1397 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::compressed_vector::rbegin() const
```

AST · строки 1397–1399

```
1398 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714789"></a>

## boost::numeric::ublas::compressed_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1401 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::compressed_vector::crbegin() const
```

AST · строки 1401–1403

```
1402 Возвращает rbegin ()
```

<a id="sym-1714790"></a>

## boost::numeric::ublas::compressed_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1405 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::compressed_vector::rend() const
```

AST · строки 1405–1407

```
1406 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714791"></a>

## boost::numeric::ublas::compressed_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1409 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::compressed_vector::crend() const
```

AST · строки 1409–1411

```
1410 Возвращает rend ()
```

<a id="sym-1714792"></a>

## boost::numeric::ublas::compressed_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1413 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::compressed_vector::rbegin()
```

AST · строки 1413–1415

```
1414 Возвращает reverse_iterator (end ())
```

<a id="sym-1714793"></a>

## boost::numeric::ublas::compressed_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1417 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::compressed_vector::rend()
```

AST · строки 1417–1419

```
1418 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714794"></a>

## boost::numeric::ublas::compressed_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1423 · function

```
void boost::numeric::ublas::compressed_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 1423–1436

```
1424 Объявляет — serialization::collection_size_type s (size_);
1425 Операция — ar & serialization::make_nvp("size",s)
1426 Если (Archive::is_loading::value)
1427   Записывает в size_ значение s
1431 Операция — ar & serialization::make_nvp("capacity", capacity_)
1432 Операция — ar & serialization::make_nvp("filled", filled_)
1433 Операция — ar & serialization::make_nvp("index_data", index_data_)
1434 Операция — ar & serialization::make_nvp("value_data", value_data_)
1435 Вызывает storage_invariants()
```

<a id="sym-1714795"></a>

## boost::numeric::ublas::compressed_vector::storage_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1439 · function

```
void boost::numeric::ublas::compressed_vector::storage_invariants() const
```

AST · строки 1439–1445

```
1441 Вызывает BOOST_UBLAS_CHECK (capacity_ == index_data_.size (), internal_logic ())
1442 Вызывает BOOST_UBLAS_CHECK (capacity_ == value_data_.size (), internal_logic ())
1443 Вызывает BOOST_UBLAS_CHECK (filled_ <= capacity_, internal_logic ())
1444 Вызывает BOOST_UBLAS_CHECK ((0 == filled_) || (zero_based(index_data_[filled_ - 1]) < size_), internal_logic ())
```

<a id="sym-1714796"></a>

## boost::numeric::ublas::compressed_vector::zero_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1455 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::zero_based(size_type k_based_index)
```

AST · строки 1455–1457

```
1456 Возвращает k_based_index - IB
```

<a id="sym-1714797"></a>

## boost::numeric::ublas::compressed_vector::k_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1459 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_vector::k_based(size_type zero_based_index)
```

AST · строки 1459–1461

```
1460 Возвращает zero_based_index + IB
```

<a id="sym-1714798"></a>

## boost::numeric::ublas::coordinate_vector::coordinate_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1525 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::coordinate_vector()
```

AST · строки 1525–1531

```
1525 Инициализирует — : vector_container<self_type> (), size_ (0), capacity_ (restrict_capacity (0)), filled_ (0), sorted_filled_ (filled_), sorted_ (true), index_data_ (capacity_), value_data_ (capacity_)
1530 Вызывает storage_invariants ()
```

<a id="sym-1714799"></a>

## boost::numeric::ublas::coordinate_vector::coordinate_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1533 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::coordinate_vector(size_type size,size_type non_zeros=0)
```

AST · строки 1533–1539

```
1533 Инициализирует — : vector_container<self_type> (), size_ (size), capacity_ (restrict_capacity (non_zeros)), filled_ (0), sorted_filled_ (filled_), sorted_ (true), index_data_ (capacity_), value_data_ (capacity_)
1538 Вызывает storage_invariants ()
```

<a id="sym-1714800"></a>

## boost::numeric::ublas::coordinate_vector::coordinate_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1541 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::coordinate_vector(const coordinate_vector & v)
```

AST · строки 1541–1547

```
1541 Инициализирует — : vector_container<self_type> (), size_ (v.size_), capacity_ (v.capacity_), filled_ (v.filled_), sorted_filled_ (v.sorted_filled_), sorted_ (v.sorted_), index_data_ (v.index_data_), value_data_ (v.value_data_)
1546 Вызывает storage_invariants ()
```

<a id="sym-1714801"></a>

## boost::numeric::ublas::coordinate_vector::coordinate_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1550 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::coordinate_vector(const vector_expression<AE> & ae,size_type non_zeros=0)
```

AST · строки 1550–1557

```
1550 Инициализирует — : vector_container<self_type> (), size_ (ae ().size ()), capacity_ (restrict_capacity (non_zeros)), filled_ (0), sorted_filled_ (filled_), sorted_ (true), index_data_ (capacity_), value_data_ (capacity_)
1555 Вызывает storage_invariants ()
1556 Вызывает vector_assign<scalar_assign> (*this, ae)
```

<a id="sym-1714802"></a>

## boost::numeric::ublas::coordinate_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1561 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::size() const
```

AST · строки 1561–1563

```
1562 Возвращает size_
```

<a id="sym-1714803"></a>

## boost::numeric::ublas::coordinate_vector::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1565 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::nnz_capacity() const
```

AST · строки 1565–1567

```
1566 Возвращает capacity_
```

<a id="sym-1714804"></a>

## boost::numeric::ublas::coordinate_vector::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1569 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::nnz() const
```

AST · строки 1569–1571

```
1570 Возвращает filled_
```

<a id="sym-1714805"></a>

## boost::numeric::ublas::coordinate_vector::index_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1575 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::index_base()
```

AST · строки 1575–1577

```
1576 Возвращает IB
```

<a id="sym-1714806"></a>

## boost::numeric::ublas::coordinate_vector::filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1579 · function

```
BOOST_UBLAS_INLINE typename index_array_type::size_type boost::numeric::ublas::coordinate_vector::filled() const
```

AST · строки 1579–1581

```
1580 Возвращает filled_
```

<a id="sym-1714807"></a>

## boost::numeric::ublas::coordinate_vector::index_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1583 · function

```
BOOST_UBLAS_INLINE const index_array_type & boost::numeric::ublas::coordinate_vector::index_data() const
```

Границы Ctags · строки 1583–1585

```
1584 Возвращает index_data_
```

<a id="sym-1714808"></a>

## boost::numeric::ublas::coordinate_vector::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1587 · function

```
BOOST_UBLAS_INLINE const value_array_type & boost::numeric::ublas::coordinate_vector::value_data() const
```

Границы Ctags · строки 1587–1589

```
1588 Возвращает value_data_
```

<a id="sym-1714809"></a>

## boost::numeric::ublas::coordinate_vector::set_filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1591 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::set_filled(const typename index_array_type::size_type & sorted,const typename index_array_type::size_type & filled)
```

AST · строки 1591–1595

```
1592 Записывает в sorted_filled_ значение sorted
1593 Записывает в filled_ значение filled
1594 Вызывает storage_invariants ()
```

<a id="sym-1714810"></a>

## boost::numeric::ublas::coordinate_vector::index_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1597 · function

```
BOOST_UBLAS_INLINE index_array_type & boost::numeric::ublas::coordinate_vector::index_data()
```

Границы Ctags · строки 1597–1599

```
1598 Возвращает index_data_
```

<a id="sym-1714811"></a>

## boost::numeric::ublas::coordinate_vector::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1601 · function

```
BOOST_UBLAS_INLINE value_array_type & boost::numeric::ublas::coordinate_vector::value_data()
```

Границы Ctags · строки 1601–1603

```
1602 Возвращает value_data_
```

<a id="sym-1714812"></a>

## boost::numeric::ublas::coordinate_vector::restrict_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1608 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::restrict_capacity(size_type non_zeros) const
```

AST · строки 1608–1613

```
1610 Записывает в non_zeros значение (std::max) (non_zeros, size_type (1))
1612 Возвращает non_zeros
```

<a id="sym-1714813"></a>

## boost::numeric::ublas::coordinate_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1616 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::resize(size_type size,bool preserve=true)
```

AST · строки 1616–1636

```
1617 Если (preserve)
1618   Вызывает sort ()
1619 Записывает в size_ значение size
1620 Записывает в capacity_ значение restrict_capacity (capacity_)
1621 Если (preserve)
1622   Вызывает index_data_. resize (capacity_, size_type ())
1623   Вызывает value_data_. resize (capacity_, value_type ())
1624   Записывает в filled_ значение (std::min) (capacity_, filled_)
1625   Цикл с условием — while ((filled_ > 0) && (zero_based(index_data_[filled_ - 1]) >= size))
1626     Операция — --filled_
1629 Иначе
1630   Вызывает index_data_. resize (capacity_)
1631   Вызывает value_data_. resize (capacity_)
1632   Записывает в filled_ значение 0
1634 Записывает в sorted_filled_ значение filled_
1635 Вызывает storage_invariants ()
```

<a id="sym-1714814"></a>

## boost::numeric::ublas::coordinate_vector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1639 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::reserve(size_type non_zeros,bool preserve=true)
```

AST · строки 1639–1655

```
1640 Если (preserve)
1641   Вызывает sort ()
1642 Записывает в capacity_ значение restrict_capacity (non_zeros)
1643 Если (preserve)
1644   Вызывает index_data_. resize (capacity_, size_type ())
1645   Вызывает value_data_. resize (capacity_, value_type ())
1646   Записывает в filled_ значение (std::min) (capacity_, filled_)
1648 Иначе
1649   Вызывает index_data_. resize (capacity_)
1650   Вызывает value_data_. resize (capacity_)
1651   Записывает в filled_ значение 0
1653 Записывает в sorted_filled_ значение filled_
1654 Вызывает storage_invariants ()
```

<a id="sym-1714815"></a>

## boost::numeric::ublas::coordinate_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1659 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::coordinate_vector::find_element(size_type i)
```

AST · строки 1659–1661

```
1660 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i))
```

<a id="sym-1714816"></a>

## boost::numeric::ublas::coordinate_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1663 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::coordinate_vector::find_element(size_type i) const
```

AST · строки 1663–1669

```
1664 Вызывает sort ()
1665 Объявляет — const_subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1666 Если (it == index_data_.begin () + filled_ || *it != k_based (i))
1667   Возвращает 0
1668 Возвращает &value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714817"></a>

## boost::numeric::ublas::coordinate_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1673 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::coordinate_vector::operator () (size_type i) const
```

AST · строки 1673–1680

```
1674 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1675 Вызывает sort ()
1676 Объявляет — const_subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1677 Если (it == index_data_.begin () + filled_ || *it != k_based (i))
1678   Возвращает zero_
1679 Возвращает value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714818"></a>

## boost::numeric::ublas::coordinate_vector::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1682 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::coordinate_vector::ref(size_type i)
```

AST · строки 1682–1690

```
1683 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1684 Вызывает sort ()
1685 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1686 Если (it == index_data_.begin () + filled_ || *it != k_based (i))
1687   Возвращает insert_element (i, value_type/*zero*/())
1688 Иначе
1689   Возвращает value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714819"></a>

## boost::numeric::ublas::coordinate_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1692 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::coordinate_vector::operator () (size_type i)
```

AST · строки 1692–1699

```
1693 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_VECTOR_SPARSE
1694   Возвращает ref (i)
1695   Ветка препроцессора — #else
1696     Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1697     Возвращает reference (*this, i)
```

<a id="sym-1714820"></a>

## boost::numeric::ublas::coordinate_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1702 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::coordinate_vector::operator [] (size_type i) const
```

AST · строки 1702–1704

```
1703 Возвращает (*this) (i)
```

<a id="sym-1714821"></a>

## boost::numeric::ublas::coordinate_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1706 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::coordinate_vector::operator [] (size_type i)
```

AST · строки 1706–1708

```
1707 Возвращает (*this) (i)
```

<a id="sym-1714822"></a>

## boost::numeric::ublas::coordinate_vector::append_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1712 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::append_element(size_type i,const_reference t)
```

AST · строки 1712–1721

```
1713 Если (filled_ >= capacity_)
1714   Вызывает reserve (2 * filled_, true)
1715 Вызывает BOOST_UBLAS_CHECK (filled_ < capacity_, internal_logic ())
1716 Записывает в index_data_ [filled_] значение k_based (i)
1717 Записывает в value_data_ [filled_] значение t
1718 Операция — ++ filled_
1719 Записывает в sorted_ значение false
1720 Вызывает storage_invariants ()
```

<a id="sym-1714823"></a>

## boost::numeric::ublas::coordinate_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1723 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::coordinate_vector::insert_element(size_type i,const_reference t)
```

AST · строки 1723–1727

```
1724 Вызывает BOOST_UBLAS_CHECK (!find_element (i), bad_index ())
1725 Вызывает append_element (i, t)
1726 Возвращает value_data_ [filled_ - 1]
```

<a id="sym-1714824"></a>

## boost::numeric::ublas::coordinate_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1729 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::erase_element(size_type i)
```

AST с фрагментами · строки 1729–1741

```
1730 Вызывает sort ()
1731 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1732 Объявляет — typename std::iterator_traits<subiterator_type>::difference_type n = it - index_data_.begin ();
1733 Если (filled_ > typename index_array_type::size_type (n) && *it == k_based (i))
1734   Вызывает std::copy (it + 1, index_data_.begin () + filled_, it)
1735   Объявляет — typename value_array_type::iterator itt (value_data_.begin () + n);
1736   Вызывает std::copy (itt + 1, value_data_.begin () + filled_, itt)
1737   Операция — -- filled_
1738   Записывает в sorted_filled_ значение filled_
1740 Вызывает storage_invariants ()
```

<a id="sym-1714825"></a>

## boost::numeric::ublas::coordinate_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1745 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::clear()
```

AST · строки 1745–1750

```
1746 Записывает в filled_ значение 0
1747 Записывает в sorted_filled_ значение filled_
1748 Записывает в sorted_ значение true
1749 Вызывает storage_invariants ()
```

<a id="sym-1714826"></a>

## boost::numeric::ublas::coordinate_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1754 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator =(const coordinate_vector & v)
```

Границы Ctags · строки 1754–1766

```
1755 Если (this != &v)
1756   Записывает в size_ значение v.size_
1757   Записывает в capacity_ значение v.capacity_
1758   Записывает в filled_ значение v.filled_
1759   Записывает в sorted_filled_ значение v.sorted_filled_
1760   Записывает в sorted_ значение v.sorted_
1761   Записывает в index_data_ значение v.index_data_
1762   Записывает в value_data_ значение v.value_data_
1764 Вызывает storage_invariants ()
1765 Возвращает *this
```

<a id="sym-1714827"></a>

## boost::numeric::ublas::coordinate_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1769 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator =(const vector_container<C> & v)
```

Границы Ctags · строки 1769–1773

```
1770 Вызывает resize (v ().size (), false)
1771 Вызывает assign (v)
1772 Возвращает *this
```

<a id="sym-1714828"></a>

## boost::numeric::ublas::coordinate_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1775 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::assign_temporary(coordinate_vector & v)
```

Границы Ctags · строки 1775–1778

```
1776 Вызывает swap (v)
1777 Возвращает *this
```

<a id="sym-1714829"></a>

## boost::numeric::ublas::coordinate_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1781 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator =(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1781–1784

```
1782 Объявляет — self_type temporary (ae, capacity_);
1783 Возвращает assign_temporary (temporary)
```

<a id="sym-1714830"></a>

## boost::numeric::ublas::coordinate_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1787 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1787–1790

```
1788 Вызывает vector_assign<scalar_assign> (*this, ae)
1789 Возвращает *this
```

<a id="sym-1714831"></a>

## boost::numeric::ublas::coordinate_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1795 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1795–1798

```
1796 Объявляет — self_type temporary (*this + ae, capacity_);
1797 Возвращает assign_temporary (temporary)
```

<a id="sym-1714832"></a>

## boost::numeric::ublas::coordinate_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1801 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator +=(const vector_container<C> & v)
```

Границы Ctags · строки 1801–1804

```
1802 Вызывает plus_assign (v)
1803 Возвращает *this
```

<a id="sym-1714833"></a>

## boost::numeric::ublas::coordinate_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1807 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1807–1810

```
1808 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
1809 Возвращает *this
```

<a id="sym-1714834"></a>

## boost::numeric::ublas::coordinate_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1813 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1813–1816

```
1814 Объявляет — self_type temporary (*this - ae, capacity_);
1815 Возвращает assign_temporary (temporary)
```

<a id="sym-1714835"></a>

## boost::numeric::ublas::coordinate_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1819 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator -=(const vector_container<C> & v)
```

Границы Ctags · строки 1819–1822

```
1820 Вызывает minus_assign (v)
1821 Возвращает *this
```

<a id="sym-1714836"></a>

## boost::numeric::ublas::coordinate_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1825 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1825–1828

```
1826 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
1827 Возвращает *this
```

<a id="sym-1714837"></a>

## boost::numeric::ublas::coordinate_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1831 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator *=(const AT & at)
```

Границы Ctags · строки 1831–1834

```
1832 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
1833 Возвращает *this
```

<a id="sym-1714838"></a>

## boost::numeric::ublas::coordinate_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1837 · function

```
BOOST_UBLAS_INLINE coordinate_vector & boost::numeric::ublas::coordinate_vector::operator /=(const AT & at)
```

Границы Ctags · строки 1837–1840

```
1838 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
1839 Возвращает *this
```

<a id="sym-1714839"></a>

## boost::numeric::ublas::coordinate_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1844 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::swap(coordinate_vector & v)
```

AST · строки 1844–1855

```
1845 Если (this != &v)
1846   Вызывает std::swap (size_, v.size_)
1847   Вызывает std::swap (capacity_, v.capacity_)
1848   Вызывает std::swap (filled_, v.filled_)
1849   Вызывает std::swap (sorted_filled_, v.sorted_filled_)
1850   Вызывает std::swap (sorted_, v.sorted_)
1851   Вызывает index_data_.swap (v.index_data_)
1852   Вызывает value_data_.swap (v.value_data_)
1854 Вызывает storage_invariants ()
```

<a id="sym-1714840"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1857 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(coordinate_vector & v1,coordinate_vector & v2)
```

AST · строки 1857–1859

```
1858 Вызывает v1.swap (v2)
```

<a id="sym-1714841"></a>

## boost::numeric::ublas::coordinate_vector::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1862 · function

```
size_type boost::numeric::ublas::coordinate_vector::lower_bound(size_type beg,size_type end,size_type target) const
```

AST · строки 1862–1872

```
1863 Цикл с условием — while (end > beg)
1864   Объявляет — size_type mid = (beg + end) / 2;
1865   Если (index_data_[mid] < index_data_[target])
1866     Записывает в beg значение mid + 1
1867   Иначе
1868     Записывает в end значение mid
1871 Возвращает beg
```

<a id="sym-1714842"></a>

## boost::numeric::ublas::coordinate_vector::inplace_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1876 · function

```
void boost::numeric::ublas::coordinate_vector::inplace_merge(size_type beg,size_type mid,size_type end) const
```

AST · строки 1876–1901

```
1877 Объявляет — size_type len_lef = mid - beg;
1878 Объявляет — size_type len_rig = end - mid;
1880 Если (len_lef == 1 && len_rig == 1)
1881   Если (index_data_[mid] < index_data_[beg])
1882     Вызывает std::swap(index_data_[beg], index_data_[mid])
1883     Вызывает std::swap(value_data_[beg], value_data_[mid])
1885 Иначе
1885   Если (len_lef > 0 && len_rig > 0)
1886     Объявляет — size_type lef_mid, rig_mid;
1887     Если (len_lef >= len_rig)
1888       Записывает в lef_mid значение (beg + mid) / 2
1889       Записывает в rig_mid значение lower_bound(mid, end, lef_mid)
1890     Иначе
1891       Записывает в rig_mid значение (mid + end) / 2
1892       Записывает в lef_mid значение lower_bound(beg, mid, rig_mid)
1894     Вызывает std::rotate(&index_data_[0] + lef_mid, &index_data_[0] + mid, &index_data_[0] + rig_mid)
1895     Вызывает std::rotate(&value_data_[0] + lef_mid, &value_data_[0] + mid, &value_data_[0] + rig_mid)
1897     Объявляет — size_type new_mid = lef_mid + rig_mid - mid;
1898     Вызывает inplace_merge(beg, lef_mid, new_mid)
1899     Вызывает inplace_merge(new_mid, rig_mid, end)
```

<a id="sym-1714843"></a>

## boost::numeric::ublas::coordinate_vector::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1905 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::sort() const
```

AST · строки 1905–1937

```
1906 Если (! sorted_ && filled_ > 0)
1907   Операция — typedef index_pair_array<index_array_type, value_array_type> array_pair;
1908   Объявляет — array_pair ipa (filled_, index_data_, value_data_);
1909   Ветка препроцессора — #ifndef BOOST_UBLAS_COO_ALWAYS_DO_FULL_SORT
1910     Объявляет — const typename array_pair::iterator iunsorted = ipa.begin () + sorted_filled_;
1912     Вызывает std::sort (iunsorted, ipa.end ())
1913     Вызывает inplace_merge(0, sorted_filled_, filled_)
1914     Ветка препроцессора — #else
1915       Объявляет — const typename array_pair::iterator iunsorted = ipa.begin ();
1916       Вызывает std::sort (iunsorted, ipa.end ())
1920   Объявляет — size_type filled = 0;
1921   Цикл — for (size_type i = 1; i < filled_; ++ i)
1922     Если (index_data_ [filled] != index_data_ [i])
1923       Операция — ++ filled
1924       Если (filled != i)
1925         Записывает в index_data_ [filled] значение index_data_ [i]
1926         Записывает в value_data_ [filled] значение value_data_ [i]
1928     Иначе
1929       Обновляет value_data_ [filled] операцией += с value_data_ [i]
1932   Записывает в filled_ значение filled + 1
1933   Записывает в sorted_filled_ значение filled_
1934   Записывает в sorted_ значение true
1935   Вызывает storage_invariants ()
```

<a id="sym-1714844"></a>

## boost::numeric::ublas::coordinate_vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1941 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::push_back(size_type i,const_reference t)
```

AST · строки 1941–1952

```
1943 Вызывает BOOST_UBLAS_CHECK (sorted_ && (filled_ == 0 || index_data_ [filled_ - 1] < k_based (i)), external_logic ())
1944 Если (filled_ >= capacity_)
1945   Вызывает reserve (2 * filled_, true)
1946 Вызывает BOOST_UBLAS_CHECK (filled_ < capacity_, internal_logic ())
1947 Записывает в index_data_ [filled_] значение k_based (i)
1948 Записывает в value_data_ [filled_] значение t
1949 Операция — ++ filled_
1950 Записывает в sorted_filled_ значение filled_
1951 Вызывает storage_invariants ()
```

<a id="sym-1714845"></a>

## boost::numeric::ublas::coordinate_vector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1954 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::coordinate_vector::pop_back()
```

AST · строки 1954–1961

```
1956 Вызывает BOOST_UBLAS_CHECK (filled_ > 0, external_logic ())
1957 Операция — -- filled_
1958 Записывает в sorted_filled_ значение (std::min) (sorted_filled_, filled_)
1959 Записывает в sorted_ значение sorted_filled_ = filled_
1960 Вызывает storage_invariants ()
```

<a id="sym-1714846"></a>

## boost::numeric::ublas::coordinate_vector::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1970 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::coordinate_vector::at_element(size_type i)
```

AST · строки 1970–1976

```
1971 Вызывает BOOST_UBLAS_CHECK (i < size_, bad_index ())
1972 Вызывает sort ()
1973 Объявляет — subiterator_type it (detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()));
1974 Вызывает BOOST_UBLAS_CHECK (it != index_data_.begin () + filled_ && *it == k_based (i), bad_index ())
1975 Возвращает value_data_ [it - index_data_.begin ()]
```

<a id="sym-1714847"></a>

## boost::numeric::ublas::coordinate_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1984 · function

```
const_iterator boost::numeric::ublas::coordinate_vector::find(size_type i) const
```

AST · строки 1984–1987

```
1985 Вызывает sort ()
1986 Возвращает const_iterator (*this, detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()))
```

<a id="sym-1714848"></a>

## boost::numeric::ublas::coordinate_vector::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 1989 · function

```
iterator boost::numeric::ublas::coordinate_vector::find(size_type i)
```

AST · строки 1989–1992

```
1990 Вызывает sort ()
1991 Возвращает iterator (*this, detail::lower_bound (index_data_.begin (), index_data_.begin () + filled_, k_based (i), std::less<size_type> ()))
```

<a id="sym-1714849"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2007 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::const_iterator::const_iterator()
```

AST · строки 2007–2008

```
2007 Инициализирует — : container_const_reference<self_type> (), it_ ()
2008 Пустое тело функции.
```

<a id="sym-1714850"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2010 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::const_iterator::const_iterator(const self_type & v,const const_subiterator_type & it)
```

AST · строки 2010–2011

```
2010 Инициализирует — : container_const_reference<self_type> (v), it_ (it)
2011 Пустое тело функции.
```

<a id="sym-1714851"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2013 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 2013–2014

```
2013 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
2014 Пустое тело функции.
```

<a id="sym-1714852"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2018 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::coordinate_vector::const_iterator::operator ++()
```

Границы Ctags · строки 2018–2021

```
2019 Операция — ++ it_
2020 Возвращает *this
```

<a id="sym-1714853"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2023 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::coordinate_vector::const_iterator::operator --()
```

Границы Ctags · строки 2023–2026

```
2024 Операция — -- it_
2025 Возвращает *this
```

<a id="sym-1714854"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2030 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::coordinate_vector::const_iterator::operator *() const
```

AST · строки 2030–2033

```
2031 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
2032 Возвращает (*this) ().value_data_ [it_ - (*this) ().index_data_.begin ()]
```

<a id="sym-1714855"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2037 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::const_iterator::index() const
```

AST · строки 2037–2041

```
2038 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().end (), bad_index ())
2039 Вызывает BOOST_UBLAS_CHECK ((*this) ().zero_based (*it_) < (*this) ().size (), bad_index ())
2040 Возвращает (*this) ().zero_based (*it_)
```

<a id="sym-1714856"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2045 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::coordinate_vector::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 2045–2049

```
2046 Вызывает container_const_reference<self_type>::assign (&it ())
2047 Записывает в it_ значение it.it_
2048 Возвращает *this
```

<a id="sym-1714857"></a>

## boost::numeric::ublas::coordinate_vector::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2053 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::coordinate_vector::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 2053–2056

```
2054 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2055 Возвращает it_ == it.it_
```

<a id="sym-1714858"></a>

## boost::numeric::ublas::coordinate_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2063 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::coordinate_vector::begin() const
```

AST · строки 2063–2065

```
2064 Возвращает find (0)
```

<a id="sym-1714859"></a>

## boost::numeric::ublas::coordinate_vector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2067 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::coordinate_vector::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2067–2069

```
2068 Возвращает begin()
```

<a id="sym-1714860"></a>

## boost::numeric::ublas::coordinate_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2071 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::coordinate_vector::end() const
```

AST · строки 2071–2073

```
2072 Возвращает find (size_)
```

<a id="sym-1714861"></a>

## boost::numeric::ublas::coordinate_vector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2075 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::coordinate_vector::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2075–2077

```
2076 Возвращает end()
```

<a id="sym-1714862"></a>

## boost::numeric::ublas::coordinate_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2091 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::iterator::iterator()
```

AST · строки 2091–2092

```
2091 Инициализирует — : container_reference<self_type> (), it_ ()
2092 Пустое тело функции.
```

<a id="sym-1714863"></a>

## boost::numeric::ublas::coordinate_vector::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2094 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::coordinate_vector::iterator::iterator(self_type & v,const subiterator_type & it)
```

AST · строки 2094–2095

```
2094 Инициализирует — : container_reference<self_type> (v), it_ (it)
2095 Пустое тело функции.
```

<a id="sym-1714864"></a>

## boost::numeric::ublas::coordinate_vector::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2099 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::coordinate_vector::iterator::operator ++()
```

Границы Ctags · строки 2099–2102

```
2100 Операция — ++ it_
2101 Возвращает *this
```

<a id="sym-1714865"></a>

## boost::numeric::ublas::coordinate_vector::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2104 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::coordinate_vector::iterator::operator --()
```

Границы Ctags · строки 2104–2107

```
2105 Операция — -- it_
2106 Возвращает *this
```

<a id="sym-1714866"></a>

## boost::numeric::ublas::coordinate_vector::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2111 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::coordinate_vector::iterator::operator *() const
```

AST · строки 2111–2114

```
2112 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
2113 Возвращает (*this) ().value_data_ [it_ - (*this) ().index_data_.begin ()]
```

<a id="sym-1714867"></a>

## boost::numeric::ublas::coordinate_vector::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2118 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::iterator::index() const
```

AST · строки 2118–2122

```
2119 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().end (), bad_index ())
2120 Вызывает BOOST_UBLAS_CHECK ((*this) ().zero_based (*it_) < (*this) ().size (), bad_index ())
2121 Возвращает (*this) ().zero_based (*it_)
```

<a id="sym-1714868"></a>

## boost::numeric::ublas::coordinate_vector::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2126 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::coordinate_vector::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 2126–2130

```
2127 Вызывает container_reference<self_type>::assign (&it ())
2128 Записывает в it_ значение it.it_
2129 Возвращает *this
```

<a id="sym-1714869"></a>

## boost::numeric::ublas::coordinate_vector::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2134 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::coordinate_vector::iterator::operator ==(const iterator & it) const
```

AST · строки 2134–2137

```
2135 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2136 Возвращает it_ == it.it_
```

<a id="sym-1714870"></a>

## boost::numeric::ublas::coordinate_vector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2146 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::coordinate_vector::begin()
```

AST · строки 2146–2148

```
2147 Возвращает find (0)
```

<a id="sym-1714871"></a>

## boost::numeric::ublas::coordinate_vector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2150 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::coordinate_vector::end()
```

AST · строки 2150–2152

```
2151 Возвращает find (size_)
```

<a id="sym-1714872"></a>

## boost::numeric::ublas::coordinate_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2159 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::coordinate_vector::rbegin() const
```

AST · строки 2159–2161

```
2160 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1714873"></a>

## boost::numeric::ublas::coordinate_vector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2163 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::coordinate_vector::crbegin() const
```

AST · строки 2163–2165

```
2164 Возвращает rbegin ()
```

<a id="sym-1714874"></a>

## boost::numeric::ublas::coordinate_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2167 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::coordinate_vector::rend() const
```

AST · строки 2167–2169

```
2168 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1714875"></a>

## boost::numeric::ublas::coordinate_vector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2171 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::coordinate_vector::crend() const
```

AST · строки 2171–2173

```
2172 Возвращает rend ()
```

<a id="sym-1714876"></a>

## boost::numeric::ublas::coordinate_vector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2175 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::coordinate_vector::rbegin()
```

AST · строки 2175–2177

```
2176 Возвращает reverse_iterator (end ())
```

<a id="sym-1714877"></a>

## boost::numeric::ublas::coordinate_vector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2179 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::coordinate_vector::rend()
```

AST · строки 2179–2181

```
2180 Возвращает reverse_iterator (begin ())
```

<a id="sym-1714878"></a>

## boost::numeric::ublas::coordinate_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2185 · function

```
void boost::numeric::ublas::coordinate_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 2185–2200

```
2186 Объявляет — serialization::collection_size_type s (size_);
2187 Операция — ar & serialization::make_nvp("size",s)
2188 Если (Archive::is_loading::value)
2189   Записывает в size_ значение s
2193 Операция — ar & serialization::make_nvp("capacity", capacity_)
2194 Операция — ar & serialization::make_nvp("filled", filled_)
2195 Операция — ar & serialization::make_nvp("sorted_filled", sorted_filled_)
2196 Операция — ar & serialization::make_nvp("sorted", sorted_)
2197 Операция — ar & serialization::make_nvp("index_data", index_data_)
2198 Операция — ar & serialization::make_nvp("value_data", value_data_)
2199 Вызывает storage_invariants()
```

<a id="sym-1714879"></a>

## boost::numeric::ublas::coordinate_vector::storage_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2203 · function

```
void boost::numeric::ublas::coordinate_vector::storage_invariants() const
```

AST · строки 2203–2211

```
2205 Вызывает BOOST_UBLAS_CHECK (capacity_ == index_data_.size (), internal_logic ())
2206 Вызывает BOOST_UBLAS_CHECK (capacity_ == value_data_.size (), internal_logic ())
2207 Вызывает BOOST_UBLAS_CHECK (filled_ <= capacity_, internal_logic ())
2208 Вызывает BOOST_UBLAS_CHECK (sorted_filled_ <= filled_, internal_logic ())
2209 Вызывает BOOST_UBLAS_CHECK (sorted_ == (sorted_filled_ == filled_), internal_logic ())
2210 Вызывает BOOST_UBLAS_CHECK ((0 == filled_) || (zero_based(index_data_[filled_ - 1]) < size_), internal_logic ())
```

<a id="sym-1714880"></a>

## boost::numeric::ublas::coordinate_vector::zero_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2223 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::zero_based(size_type k_based_index)
```

AST · строки 2223–2225

```
2224 Возвращает k_based_index - IB
```

<a id="sym-1714881"></a>

## boost::numeric::ublas::coordinate_vector::k_based

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/vector_sparse.hpp, строка 2227 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::coordinate_vector::k_based(size_type zero_based_index)
```

AST · строки 2227–2229

```
2228 Возвращает zero_based_index + IB
```

<a id="sym-1714882"></a>

## boost::operators_impl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 144 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <=(const T & x,const U & y)
```

AST · строки 144–144

```
144 Возвращает !static_cast<bool>(x > y)
```

<a id="sym-1714883"></a>

## boost::operators_impl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 145 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >=(const T & x,const U & y)
```

AST · строки 145–145

```
145 Возвращает !static_cast<bool>(x < y)
```

<a id="sym-1714884"></a>

## boost::operators_impl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 146 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >(const U & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 146–146

```
146 Возвращает y < x
```

<a id="sym-1714885"></a>

## boost::operators_impl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 147 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <(const U & x,const T & y)
```

Результат определяет оператор > для левого операнда y и правого операнда x.

AST · строки 147–147

```
147 Возвращает y > x
```

<a id="sym-1714886"></a>

## boost::operators_impl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 148 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <=(const U & x,const T & y)
```

AST · строки 148–148

```
148 Возвращает !static_cast<bool>(y < x)
```

<a id="sym-1714887"></a>

## boost::operators_impl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 149 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >=(const U & x,const T & y)
```

AST · строки 149–149

```
149 Возвращает !static_cast<bool>(y > x)
```

<a id="sym-1714888"></a>

## boost::operators_impl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 155 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >(const T & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 155–155

```
155 Возвращает y < x
```

<a id="sym-1714889"></a>

## boost::operators_impl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 156 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <=(const T & x,const T & y)
```

AST · строки 156–156

```
156 Возвращает !static_cast<bool>(y < x)
```

<a id="sym-1714890"></a>

## boost::operators_impl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 157 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >=(const T & x,const T & y)
```

AST · строки 157–157

```
157 Возвращает !static_cast<bool>(x < y)
```

<a id="sym-1714891"></a>

## boost::operators_impl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 163 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator ==(const U & y,const T & x)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 163–163

```
163 Возвращает x == y
```

<a id="sym-1714892"></a>

## boost::operators_impl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 164 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator !=(const U & y,const T & x)
```

AST · строки 164–164

```
164 Возвращает !static_cast<bool>(x == y)
```

<a id="sym-1714893"></a>

## boost::operators_impl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 165 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator !=(const T & y,const U & x)
```

AST · строки 165–165

```
165 Возвращает !static_cast<bool>(y == x)
```

<a id="sym-1714894"></a>

## boost::operators_impl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 171 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator !=(const T & x,const T & y)
```

AST · строки 171–171

```
171 Возвращает !static_cast<bool>(x == y)
```

<a id="sym-1714895"></a>

## boost::operators_impl::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 286 · function

```
T boost::operators_impl::operator ++(T & x,int)
```

AST · строки 286–291

```
288 Объявляет — incrementable_type nrv(x);
289 Операция — ++x
290 Возвращает nrv
```

<a id="sym-1714896"></a>

## boost::operators_impl::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 299 · function

```
T boost::operators_impl::operator --(T & x,int)
```

AST · строки 299–304

```
301 Объявляет — decrementable_type nrv(x);
302 Операция — --x
303 Возвращает nrv
```

<a id="sym-1714897"></a>

## boost::operators_impl::dereferenceable::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 314 · function

```
P boost::operators_impl::dereferenceable::operator ->() const
```

AST · строки 314–317

```
316 Возвращает ::boost::addressof(*static_cast<const T&>(*this))
```

<a id="sym-1714898"></a>

## boost::operators_impl::indexable::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 323 · function

```
R boost::operators_impl::indexable::operator [](I n) const
```

AST · строки 323–326

```
325 Возвращает *(static_cast<const T&>(*this) + n)
```

<a id="sym-1714899"></a>

## boost::operators_impl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 374 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator ==(const T & x,const U & y)
```

AST · строки 374–377

```
376 Возвращает !static_cast<bool>(x < y) && !static_cast<bool>(x > y)
```

<a id="sym-1714900"></a>

## boost::operators_impl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 383 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator ==(const T & x,const T & y)
```

AST · строки 383–386

```
385 Возвращает !static_cast<bool>(x < y) && !static_cast<bool>(y < x)
```

<a id="sym-1714901"></a>

## boost::operators_impl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 392 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <=(const T & x,const U & y)
```

AST · строки 392–393

```
393 Возвращает static_cast<bool>(x < y) || static_cast<bool>(x == y)
```

<a id="sym-1714902"></a>

## boost::operators_impl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 394 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >=(const T & x,const U & y)
```

AST · строки 394–395

```
395 Возвращает static_cast<bool>(x > y) || static_cast<bool>(x == y)
```

<a id="sym-1714903"></a>

## boost::operators_impl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 396 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >(const U & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 396–397

```
397 Возвращает y < x
```

<a id="sym-1714904"></a>

## boost::operators_impl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 398 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <(const U & x,const T & y)
```

Результат определяет оператор > для левого операнда y и правого операнда x.

AST · строки 398–399

```
399 Возвращает y > x
```

<a id="sym-1714905"></a>

## boost::operators_impl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 400 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <=(const U & x,const T & y)
```

AST · строки 400–401

```
401 Возвращает static_cast<bool>(y > x) || static_cast<bool>(y == x)
```

<a id="sym-1714906"></a>

## boost::operators_impl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 402 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >=(const U & x,const T & y)
```

AST · строки 402–403

```
403 Возвращает static_cast<bool>(y < x) || static_cast<bool>(y == x)
```

<a id="sym-1714907"></a>

## boost::operators_impl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 409 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >(const T & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 409–410

```
410 Возвращает y < x
```

<a id="sym-1714908"></a>

## boost::operators_impl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 411 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator <=(const T & x,const T & y)
```

AST · строки 411–412

```
412 Возвращает static_cast<bool>(x < y) || static_cast<bool>(x == y)
```

<a id="sym-1714909"></a>

## boost::operators_impl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 413 · function

```
BOOST_OPERATORS_CONSTEXPR bool boost::operators_impl::operator >=(const T & x,const T & y)
```

AST · строки 413–414

```
414 Возвращает static_cast<bool>(y < x) || static_cast<bool>(x == y)
```

<a id="sym-1714910"></a>

## boost::operators_impl::output_iterator_helper::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 871 · function

```
T & boost::operators_impl::output_iterator_helper::operator *()
```

Границы Ctags · строки 871–871

```
871 Возвращает static_cast<T&>(*this)
```

<a id="sym-1714911"></a>

## boost::operators_impl::output_iterator_helper::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 872 · function

```
T & boost::operators_impl::output_iterator_helper::operator ++()
```

Границы Ctags · строки 872–872

```
872 Возвращает static_cast<T&>(*this)
```

<a id="sym-1714912"></a>

## boost::operators_impl::requires_difference_operator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators.hpp, строка 905 · function

```
D boost::operators_impl::requires_difference_operator(const T & x,const T & y)
```

AST · строки 905–907

```
906 Возвращает x - y
```

<a id="sym-1714913"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 128 · function

```
bool boost::operator <=(const T & x,const U & y)
```

AST · строки 128–128

```
128 Возвращает !static_cast<bool>(x > y)
```

<a id="sym-1714914"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 129 · function

```
bool boost::operator >=(const T & x,const U & y)
```

AST · строки 129–129

```
129 Возвращает !static_cast<bool>(x < y)
```

<a id="sym-1714915"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 130 · function

```
bool boost::operator >(const U & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 130–130

```
130 Возвращает y < x
```

<a id="sym-1714916"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 131 · function

```
bool boost::operator <(const U & x,const T & y)
```

Результат определяет оператор > для левого операнда y и правого операнда x.

AST · строки 131–131

```
131 Возвращает y > x
```

<a id="sym-1714917"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 132 · function

```
bool boost::operator <=(const U & x,const T & y)
```

AST · строки 132–132

```
132 Возвращает !static_cast<bool>(y < x)
```

<a id="sym-1714918"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 133 · function

```
bool boost::operator >=(const U & x,const T & y)
```

AST · строки 133–133

```
133 Возвращает !static_cast<bool>(y > x)
```

<a id="sym-1714919"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 139 · function

```
bool boost::operator >(const T & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 139–139

```
139 Возвращает y < x
```

<a id="sym-1714920"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 140 · function

```
bool boost::operator <=(const T & x,const T & y)
```

AST · строки 140–140

```
140 Возвращает !static_cast<bool>(y < x)
```

<a id="sym-1714921"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 141 · function

```
bool boost::operator >=(const T & x,const T & y)
```

AST · строки 141–141

```
141 Возвращает !static_cast<bool>(x < y)
```

<a id="sym-1714922"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 147 · function

```
bool boost::operator ==(const U & y,const T & x)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 147–147

```
147 Возвращает x == y
```

<a id="sym-1714923"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 148 · function

```
bool boost::operator !=(const U & y,const T & x)
```

AST · строки 148–148

```
148 Возвращает !static_cast<bool>(x == y)
```

<a id="sym-1714924"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 149 · function

```
bool boost::operator !=(const T & y,const U & x)
```

AST · строки 149–149

```
149 Возвращает !static_cast<bool>(y == x)
```

<a id="sym-1714925"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 155 · function

```
bool boost::operator !=(const T & x,const T & y)
```

AST · строки 155–155

```
155 Возвращает !static_cast<bool>(x == y)
```

<a id="sym-1714926"></a>

## boost::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 270 · function

```
T boost::operator ++(T & x,int)
```

AST · строки 270–275

```
272 Объявляет — incrementable_type nrv(x);
273 Операция — ++x
274 Возвращает nrv
```

<a id="sym-1714927"></a>

## boost::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 283 · function

```
T boost::operator --(T & x,int)
```

AST · строки 283–288

```
285 Объявляет — decrementable_type nrv(x);
286 Операция — --x
287 Возвращает nrv
```

<a id="sym-1714928"></a>

## boost::dereferenceable::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 298 · function

```
P boost::dereferenceable::operator ->() const
```

AST · строки 298–301

```
300 Возвращает &*static_cast<const T&>(*this)
```

<a id="sym-1714929"></a>

## boost::indexable::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 307 · function

```
R boost::indexable::operator [](I n) const
```

AST · строки 307–310

```
309 Возвращает *(static_cast<const T&>(*this) + n)
```

<a id="sym-1714930"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 358 · function

```
bool boost::operator ==(const T & x,const U & y)
```

AST · строки 358–361

```
360 Возвращает !static_cast<bool>(x < y) && !static_cast<bool>(x > y)
```

<a id="sym-1714931"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 367 · function

```
bool boost::operator ==(const T & x,const T & y)
```

AST · строки 367–370

```
369 Возвращает !static_cast<bool>(x < y) && !static_cast<bool>(y < x)
```

<a id="sym-1714932"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 376 · function

```
bool boost::operator <=(const T & x,const U & y)
```

AST · строки 376–377

```
377 Возвращает static_cast<bool>(x < y) || static_cast<bool>(x == y)
```

<a id="sym-1714933"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 378 · function

```
bool boost::operator >=(const T & x,const U & y)
```

AST · строки 378–379

```
379 Возвращает static_cast<bool>(x > y) || static_cast<bool>(x == y)
```

<a id="sym-1714934"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 380 · function

```
bool boost::operator >(const U & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 380–381

```
381 Возвращает y < x
```

<a id="sym-1714935"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 382 · function

```
bool boost::operator <(const U & x,const T & y)
```

Результат определяет оператор > для левого операнда y и правого операнда x.

AST · строки 382–383

```
383 Возвращает y > x
```

<a id="sym-1714936"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 384 · function

```
bool boost::operator <=(const U & x,const T & y)
```

AST · строки 384–385

```
385 Возвращает static_cast<bool>(y > x) || static_cast<bool>(y == x)
```

<a id="sym-1714937"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 386 · function

```
bool boost::operator >=(const U & x,const T & y)
```

AST · строки 386–387

```
387 Возвращает static_cast<bool>(y < x) || static_cast<bool>(y == x)
```

<a id="sym-1714938"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 393 · function

```
bool boost::operator >(const T & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 393–394

```
394 Возвращает y < x
```

<a id="sym-1714939"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 395 · function

```
bool boost::operator <=(const T & x,const T & y)
```

AST · строки 395–396

```
396 Возвращает static_cast<bool>(x < y) || static_cast<bool>(x == y)
```

<a id="sym-1714940"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 397 · function

```
bool boost::operator >=(const T & x,const T & y)
```

AST · строки 397–398

```
398 Возвращает static_cast<bool>(y < x) || static_cast<bool>(x == y)
```

<a id="sym-1714941"></a>

## boost::output_iterator_helper::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 906 · function

```
T & boost::output_iterator_helper::operator *()
```

Границы Ctags · строки 906–906

```
906 Возвращает static_cast<T&>(*this)
```

<a id="sym-1714942"></a>

## boost::output_iterator_helper::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 907 · function

```
T & boost::output_iterator_helper::operator ++()
```

Границы Ctags · строки 907–907

```
907 Возвращает static_cast<T&>(*this)
```

<a id="sym-1714943"></a>

## boost::requires_difference_operator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/operators_v1.hpp, строка 940 · function

```
D boost::requires_difference_operator(const T & x,const T & y)
```

AST · строки 940–942

```
941 Возвращает x - y
```

<a id="sym-1714944"></a>

## boost::bad_optional_access::bad_optional_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/bad_optional_access.hpp, строка 30 · function

```
boost::bad_optional_access::bad_optional_access()
```

AST · строки 30–32

```
31 Инициализирует — : std::logic_error("Attempted to access the value of an uninitialized optional object.")
32 Пустое тело функции.
```

<a id="sym-1714945"></a>

## boost::optional_detail::aligned_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 39 · function

```
void const * boost::optional_detail::aligned_storage::address() const
```

Применяет унарный оператор & к dummy_ и возвращает результат.

AST · строки 39–39

```
39 Возвращает &dummy_
```

<a id="sym-1714946"></a>

## boost::optional_detail::aligned_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 40 · function

```
void * boost::optional_detail::aligned_storage::address()
```

Применяет унарный оператор & к dummy_ и возвращает результат.

AST · строки 40–40

```
40 Возвращает &dummy_
```

<a id="sym-1714947"></a>

## boost::optional_detail::aligned_storage::ptr_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 48 · function

```
T const * boost::optional_detail::aligned_storage::ptr_ref() const
```

AST · строки 48–52

```
50 Объявляет — union { void const* ap_pvoid; T const* as_ptype; } caster = { address() };
51 Возвращает caster.as_ptype
```

<a id="sym-1714948"></a>

## boost::optional_detail::aligned_storage::ptr_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 53 · function

```
T * boost::optional_detail::aligned_storage::ptr_ref()
```

AST · строки 53–57

```
55 Объявляет — union { void* ap_pvoid; T* as_ptype; } caster = { address() };
56 Возвращает caster.as_ptype
```

<a id="sym-1714949"></a>

## boost::optional_detail::aligned_storage::ptr_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 59 · function

```
T const * boost::optional_detail::aligned_storage::ptr_ref() const
```

AST · строки 59–59

```
59 Возвращает static_cast<T const*>(address())
```

<a id="sym-1714950"></a>

## boost::optional_detail::aligned_storage::ptr_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 60 · function

```
T * boost::optional_detail::aligned_storage::ptr_ref()
```

AST · строки 60–60

```
60 Возвращает static_cast<T *> (address())
```

<a id="sym-1714951"></a>

## boost::optional_detail::aligned_storage::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 63 · function

```
T const & boost::optional_detail::aligned_storage::ref() const
```

Границы Ctags · строки 63–63

```
63 Возвращает *boost::core::launder(ptr_ref())
```

<a id="sym-1714952"></a>

## boost::optional_detail::aligned_storage::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_aligned_storage.hpp, строка 64 · function

```
T & boost::optional_detail::aligned_storage::ref()
```

Границы Ctags · строки 64–64

```
64 Возвращает *boost::core::launder(ptr_ref())
```

<a id="sym-1714953"></a>

## boost_optional_detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_factory_support.hpp, строка 24 · function

```
void boost_optional_detail::construct(Factory const & factory,void * address)
```

AST с фрагментами · строки 24–27

```
26 Операция — factory.BOOST_NESTED_TEMPLATE apply<T>(address)
```

<a id="sym-1714954"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_hash.hpp, строка 30 · function

```
BOOST_CONSTEXPR result_type std::hash::operator ()(const argument_type & arg) const
```

AST · строки 30–32

```
31 Возвращает arg ? std::hash<T>()(*arg) : result_type()
```

<a id="sym-1714955"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_hash.hpp, строка 41 · function

```
BOOST_CONSTEXPR result_type std::hash::operator ()(const argument_type & arg) const
```

AST · строки 41–43

```
42 Возвращает arg ? std::hash<T>()(*arg) : result_type()
```

<a id="sym-1714956"></a>

## boost::detail::prevent_binding_rvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 29 · function

```
void boost::detail::prevent_binding_rvalue()
```

AST · строки 29–35

```
31 Ветка препроцессора — #ifndef BOOST_OPTIONAL_CONFIG_ALLOW_BINDING_TO_RVALUES
32   Операция — static_assert(boost::is_lvalue_reference<From>::value, "binding rvalue references to optional lvalue references is disallowed");
```

<a id="sym-1714957"></a>

## boost::detail::forward_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 38 · function

```
BOOST_DEDUCED_TYPENAME boost::remove_reference<T>::type & boost::detail::forward_reference(T && r)
```

Границы Ctags · строки 38–43

```
40 Операция — static_assert(boost::is_lvalue_reference<T>::value, "binding rvalue references to optional lvalue references is disallowed");
42 Возвращает optional_detail::forward<T>(r)
```

<a id="sym-1714958"></a>

## boost::detail::prevent_assignment_from_false_const_integral

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 65 · function

```
void boost::detail::prevent_assignment_from_false_const_integral()
```

AST · строки 65–75

```
67 Ветка препроцессора — #ifndef BOOST_OPTIONAL_CONFIG_ALLOW_BINDING_TO_RVALUES
68   Ветка препроцессора — #ifdef BOOST_OPTIONAL_CONFIG_NO_PROPER_ASSIGN_FROM_CONST_INT
71     Операция — static_assert(!is_const_integral<From>::value, "binding const lvalue references to integral types is disabled in this compiler");
```

<a id="sym-1714959"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 126 · function

```
boost::optional::optional()
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1714960"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 127 · function

```
boost::optional::optional(none_t)
```

Границы Ctags · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1714961"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 130 · function

```
boost::optional::optional(const optional<U &> & rhs)
```

AST · строки 130–130

```
130 Инициализирует — : ptr_(rhs.get_ptr())
130 Пустое тело функции.
```

<a id="sym-1714962"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 131 · function

```
boost::optional::optional(const optional & rhs)
```

AST · строки 131–131

```
131 Инициализирует — : ptr_(rhs.get_ptr())
131 Пустое тело функции.
```

<a id="sym-1714963"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 135 · function

```
boost::optional::optional(U & rhs,BOOST_DEDUCED_TYPENAME boost::enable_if_c<detail::is_same_decayed<T,U>::value && detail::is_const_integral_bad_for_conversion<U>::value,bool>::type=true)
```

AST · строки 135–136

```
136 Инициализирует — : ptr_(boost::addressof(rhs))
136 Пустое тело функции.
```

<a id="sym-1714964"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 139 · function

```
boost::optional::optional(U & rhs,BOOST_DEDUCED_TYPENAME boost::enable_if_c<detail::is_same_decayed<T,U>::value &&!detail::is_const_integral_bad_for_conversion<U>::value,bool>::type=true)
```

AST · строки 139–140

```
140 Инициализирует — : ptr_(boost::addressof(rhs))
140 Пустое тело функции.
```

<a id="sym-1714965"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 142 · function

```
optional & boost::optional::operator =(const optional & rhs)
```

Границы Ctags · строки 142–142

```
142 Записывает в ptr_ значение rhs.get_ptr()
142 Возвращает *this
```

<a id="sym-1714966"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 144 · function

```
optional & boost::optional::operator =(const optional<U &> & rhs)
```

Границы Ctags · строки 144–144

```
144 Записывает в ptr_ значение rhs.get_ptr()
144 Возвращает *this
```

<a id="sym-1714967"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 145 · function

```
optional & boost::optional::operator =(none_t)
```

Границы Ctags · строки 145–145

```
145 Записывает в ptr_ значение 0
145 Возвращает *this
```

<a id="sym-1714968"></a>

## boost::optional::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 148 · function

```
void boost::optional::swap(optional & rhs)
```

Передаёт управление std::swap с аргументами ptr_, rhs.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает std::swap(ptr_, rhs.ptr_)
```

<a id="sym-1714969"></a>

## boost::optional::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 149 · function

```
T & boost::optional::get() const
```

Границы Ctags · строки 149–149

```
149 Вызывает BOOST_ASSERT(ptr_)
149 Возвращает *ptr_
```

<a id="sym-1714970"></a>

## boost::optional::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 151 · function

```
T * boost::optional::get_ptr() const
```

AST · строки 151–151

```
151 Возвращает ptr_
```

<a id="sym-1714971"></a>

## boost::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 152 · function

```
T * boost::optional::operator ->() const
```

AST · строки 152–152

```
152 Вызывает BOOST_ASSERT(ptr_)
152 Возвращает ptr_
```

<a id="sym-1714972"></a>

## boost::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 153 · function

```
T & boost::optional::operator *() const
```

Границы Ctags · строки 153–153

```
153 Вызывает BOOST_ASSERT(ptr_)
153 Возвращает *ptr_
```

<a id="sym-1714973"></a>

## boost::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 155 · function

```
T & boost::optional::value() const
```

Границы Ctags · строки 155–161

```
157 Если (this->is_initialized())
158   Возвращает this->get()
159 Иначе
160   Вызывает throw_exception(bad_optional_access())
```

<a id="sym-1714974"></a>

## boost::optional::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 163 · function

```
boost::optional::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда 0.

Границы Ctags · строки 163–163

```
163 Возвращает ptr_ != 0
```

<a id="sym-1714975"></a>

## boost::optional::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 165 · function

```
void boost::optional::reset()
```

Выполняет присваивание ptr_ из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 165–165

```
165 Записывает в ptr_ значение 0
```

<a id="sym-1714976"></a>

## boost::optional::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 167 · function

```
bool boost::optional::is_initialized() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда 0.

AST · строки 167–167

```
167 Возвращает ptr_ != 0
```

<a id="sym-1714977"></a>

## boost::optional::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 168 · function

```
bool boost::optional::has_value() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда 0.

AST · строки 168–168

```
168 Возвращает ptr_ != 0
```

<a id="sym-1714978"></a>

## boost::optional::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 172 · function

```
optional<typename optional_detail::result_of<F,reference_const_type>::type> boost::optional::map(F f) const
```

AST · строки 172–178

```
174 Если (this->has_value())
175   Возвращает f(this->get())
176 Иначе
177   Возвращает none
```

<a id="sym-1714979"></a>

## boost::optional::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 182 · function

```
optional<typename optional_detail::result_value_type<F,reference_const_type>::type> boost::optional::flat_map(F f) const
```

AST · строки 182–188

```
184 Если (this->has_value())
185   Возвращает f(get())
186 Иначе
187   Возвращает none
```

<a id="sym-1714980"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 192 · function

```
boost::optional::optional(T &&)
```

AST · строки 192–192

```
192 Вызывает detail::prevent_binding_rvalue<T&&>()
```

<a id="sym-1714981"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 195 · function

```
boost::optional::optional(R && r,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::no_unboxing_cond<T,R>,bool>::type=true)
```

AST · строки 195–196

```
196 Инициализирует — : ptr_(boost::addressof(r))
196 Вызывает detail::prevent_binding_rvalue<R>()
```

<a id="sym-1714982"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 199 · function

```
boost::optional::optional(bool cond,R && r,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<R>,bool>::type=true)
```

AST · строки 199–200

```
200 Инициализирует — : ptr_(cond ? boost::addressof(r) : 0)
200 Вызывает detail::prevent_binding_rvalue<R>()
```

<a id="sym-1714983"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 204 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<R>,optional<T &> &>::type boost::optional::operator =(R && r)
```

AST · строки 204–204

```
204 Вызывает detail::prevent_binding_rvalue<R>()
204 Записывает в ptr_ значение boost::addressof(r)
204 Возвращает *this
```

<a id="sym-1714984"></a>

## boost::optional::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 207 · function

```
void boost::optional::emplace(R && r,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<R>,bool>::type=true)
```

AST · строки 207–208

```
208 Вызывает detail::prevent_binding_rvalue<R>()
208 Записывает в ptr_ значение boost::addressof(r)
```

<a id="sym-1714985"></a>

## boost::optional::get_value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 211 · function

```
T & boost::optional::get_value_or(R && r,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<R>,bool>::type=true) const
```

Границы Ctags · строки 211–212

```
212 Вызывает detail::prevent_binding_rvalue<R>()
212 Возвращает ptr_ ? *ptr_ : r
```

<a id="sym-1714986"></a>

## boost::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 215 · function

```
T & boost::optional::value_or(R && r,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<R>,bool>::type=true) const
```

Границы Ctags · строки 215–216

```
216 Вызывает detail::prevent_binding_rvalue<R>()
216 Возвращает ptr_ ? *ptr_ : r
```

<a id="sym-1714987"></a>

## boost::optional::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 219 · function

```
void boost::optional::reset(R && r,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<R>,bool>::type=true)
```

AST · строки 219–220

```
220 Вызывает detail::prevent_binding_rvalue<R>()
220 Записывает в ptr_ значение boost::addressof(r)
```

<a id="sym-1714988"></a>

## boost::optional::value_or_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 223 · function

```
T & boost::optional::value_or_eval(F f) const
```

Границы Ctags · строки 223–223

```
223 Возвращает ptr_ ? *ptr_ : detail::forward_reference(f())
```

<a id="sym-1714989"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 230 · function

```
boost::optional::optional(U & v,BOOST_DEDUCED_TYPENAME boost::enable_if_c<detail::no_unboxing_cond<T,U>::value && detail::is_const_integral_bad_for_conversion<U>::value,bool>::type=true)
```

AST · строки 230–231

```
231 Инициализирует — : ptr_(boost::addressof(v))
231 Пустое тело функции.
```

<a id="sym-1714990"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 234 · function

```
boost::optional::optional(U & v,BOOST_DEDUCED_TYPENAME boost::enable_if_c<detail::no_unboxing_cond<T,U>::value &&!detail::is_const_integral_bad_for_conversion<U>::value,bool>::type=true)
```

AST · строки 234–235

```
235 Инициализирует — : ptr_(boost::addressof(v))
235 Пустое тело функции.
```

<a id="sym-1714991"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 238 · function

```
boost::optional::optional(bool cond,U & v,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<U>,bool>::type=true)
```

AST · строки 238–238

```
238 Инициализирует — : ptr_(cond ? boost::addressof(v) : 0)
238 Пустое тело функции.
```

<a id="sym-1714992"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 242 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<U>,optional<T &> &>::type boost::optional::operator =(U & v)
```

AST · строки 242–246

```
244 Вызывает detail::prevent_assignment_from_false_const_integral<U>()
245 Записывает в ptr_ значение boost::addressof(v)
245 Возвращает *this
```

<a id="sym-1714993"></a>

## boost::optional::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 249 · function

```
void boost::optional::emplace(U & v,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<U>,bool>::type=true)
```

AST · строки 249–250

```
250 Записывает в ptr_ значение boost::addressof(v)
```

<a id="sym-1714994"></a>

## boost::optional::get_value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 253 · function

```
T & boost::optional::get_value_or(U & v,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<U>,bool>::type=true) const
```

Границы Ctags · строки 253–254

```
254 Возвращает ptr_ ? *ptr_ : v
```

<a id="sym-1714995"></a>

## boost::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 257 · function

```
T & boost::optional::value_or(U & v,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<U>,bool>::type=true) const
```

Границы Ctags · строки 257–258

```
258 Возвращает ptr_ ? *ptr_ : v
```

<a id="sym-1714996"></a>

## boost::optional::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 261 · function

```
void boost::optional::reset(U & v,BOOST_DEDUCED_TYPENAME boost::enable_if<detail::is_no_optional<U>,bool>::type=true)
```

AST · строки 261–262

```
262 Записывает в ptr_ значение boost::addressof(v)
```

<a id="sym-1714997"></a>

## boost::optional::value_or_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 265 · function

```
T & boost::optional::value_or_eval(F f) const
```

Границы Ctags · строки 265–265

```
265 Возвращает ptr_ ? *ptr_ : f()
```

<a id="sym-1714998"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_reference_spec.hpp, строка 271 · function

```
void boost::swap(optional<T &> & x,optional<T &> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает x.swap(y)
```

<a id="sym-1714999"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 29 · function

```
bool boost::operator ==(optional<T> const & x,optional<T> const & y)
```

AST · строки 29–30

```
30 Возвращает bool(x) && bool(y) ? *x == *y : bool(x) == bool(y)
```

<a id="sym-1715000"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 34 · function

```
bool boost::operator <(optional<T> const & x,optional<T> const & y)
```

AST · строки 34–35

```
35 Возвращает !y ? false : (!x ? true : (*x) < (*y))
```

