# Записи 709001–710000

[По модулям](README.md) · [Предыдущий том](symbols-0709.md) · [Следующий том](symbols-0711.md)

<a id="sym-709001"></a>

## cv::MatConstIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2521 · function

```
MatConstIterator_<_Tp> & cv::MatConstIterator_::operator --()
```

Границы Ctags · строки 2521–2525

```
2523 Вызывает MatConstIterator::operator --()
2524 Возвращает *this
```

<a id="sym-709002"></a>

## cv::MatConstIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2528 · function

```
MatConstIterator_<_Tp> cv::MatConstIterator_::operator --(int)
```

AST · строки 2528–2533

```
2530 Объявляет — MatConstIterator_ b = *this;
2531 Вызывает MatConstIterator::operator --()
2532 Возвращает b
```

<a id="sym-709003"></a>

## cv::MatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2536 · function

```
MatConstIterator_<_Tp> & cv::MatConstIterator_::operator ++()
```

Границы Ctags · строки 2536–2540

```
2538 Вызывает MatConstIterator::operator ++()
2539 Возвращает *this
```

<a id="sym-709004"></a>

## cv::MatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2543 · function

```
MatConstIterator_<_Tp> cv::MatConstIterator_::operator ++(int)
```

AST · строки 2543–2548

```
2545 Объявляет — MatConstIterator_ b = *this;
2546 Вызывает MatConstIterator::operator ++()
2547 Возвращает b
```

<a id="sym-709005"></a>

## cv::MatConstIterator_::pos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2552 · function

```
Point cv::MatConstIterator_::pos() const
```

AST · строки 2552–2571

```
2554 Если ( !m )
2555   Возвращает Point()
2556 Вызывает CV_DbgAssert( m->dims <= 2 )
2557 Если ( m->isContinuous() )
2559   Объявляет — ptrdiff_t ofs = (const _Tp*)ptr - (const _Tp*)m->data;
2560   Объявляет — int y = (int)(ofs / m->cols);
2561   Объявляет — int x = (int)(ofs - (ptrdiff_t)y * m->cols);
2562   Возвращает Point(x, y)
2564 Иначе
2566   Объявляет — ptrdiff_t ofs = (uchar*)ptr - m->data;
2567   Объявляет — int y = (int)(ofs / m->step);
2568   Объявляет — int x = (int)((ofs - y * m->step)/sizeof(_Tp));
2569   Возвращает Point(x, y)
```

<a id="sym-709006"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2575 · function

```
bool cv::operator ==(const MatConstIterator_<_Tp> & a,const MatConstIterator_<_Tp> & b)
```

AST · строки 2575–2578

```
2577 Возвращает a.m == b.m && a.ptr == b.ptr
```

<a id="sym-709007"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2581 · function

```
bool cv::operator !=(const MatConstIterator_<_Tp> & a,const MatConstIterator_<_Tp> & b)
```

AST · строки 2581–2584

```
2583 Возвращает a.m != b.m || a.ptr != b.ptr
```

<a id="sym-709008"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2587 · function

```
MatConstIterator_<_Tp> cv::operator +(const MatConstIterator_<_Tp> & a,ptrdiff_t ofs)
```

AST · строки 2587–2591

```
2589 Объявляет — MatConstIterator t = (const MatConstIterator&)a + ofs;
2590 Возвращает (MatConstIterator_<_Tp>&)t
```

<a id="sym-709009"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2594 · function

```
MatConstIterator_<_Tp> cv::operator +(ptrdiff_t ofs,const MatConstIterator_<_Tp> & a)
```

AST · строки 2594–2598

```
2596 Объявляет — MatConstIterator t = (const MatConstIterator&)a + ofs;
2597 Возвращает (MatConstIterator_<_Tp>&)t
```

<a id="sym-709010"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2601 · function

```
MatConstIterator_<_Tp> cv::operator -(const MatConstIterator_<_Tp> & a,ptrdiff_t ofs)
```

AST · строки 2601–2605

```
2603 Объявляет — MatConstIterator t = (const MatConstIterator&)a - ofs;
2604 Возвращает (MatConstIterator_<_Tp>&)t
```

<a id="sym-709011"></a>

## cv::MatConstIterator_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2608 · function

```
const _Tp & cv::MatConstIterator_::operator [](ptrdiff_t i) const
```

Границы Ctags · строки 2608–2611

```
2610 Возвращает *(_Tp*)MatConstIterator::operator [](i)
```

<a id="sym-709012"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2618 · function

```
cv::MatIterator_::MatIterator_()
```

AST · строки 2618–2620

```
2619 Инициализирует — : MatConstIterator_<_Tp>()
2620 Пустое тело функции.
```

<a id="sym-709013"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2623 · function

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m)
```

AST · строки 2623–2625

```
2624 Инициализирует — : MatConstIterator_<_Tp>(_m)
2625 Пустое тело функции.
```

<a id="sym-709014"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2628 · function

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m,int _row,int _col)
```

AST · строки 2628–2630

```
2629 Инициализирует — : MatConstIterator_<_Tp>(_m, _row, _col)
2630 Пустое тело функции.
```

<a id="sym-709015"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2633 · function

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m,Point _pt)
```

AST · строки 2633–2635

```
2634 Инициализирует — : MatConstIterator_<_Tp>(_m, _pt)
2635 Пустое тело функции.
```

<a id="sym-709016"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2638 · function

```
cv::MatIterator_::MatIterator_(Mat_<_Tp> * _m,const int * _idx)
```

AST · строки 2638–2640

```
2639 Инициализирует — : MatConstIterator_<_Tp>(_m, _idx)
2640 Пустое тело функции.
```

<a id="sym-709017"></a>

## cv::MatIterator_::MatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2643 · function

```
cv::MatIterator_::MatIterator_(const MatIterator_ & it)
```

AST · строки 2643–2645

```
2644 Инициализирует — : MatConstIterator_<_Tp>(it)
2645 Пустое тело функции.
```

<a id="sym-709018"></a>

## cv::MatIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2648 · function

```
MatIterator_<_Tp> & cv::MatIterator_::operator =(const MatIterator_<_Tp> & it)
```

Границы Ctags · строки 2648–2652

```
2650 Вызывает MatConstIterator::operator = (it)
2651 Возвращает *this
```

<a id="sym-709019"></a>

## cv::MatIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2655 · function

```
_Tp & cv::MatIterator_::operator *() const
```

Границы Ctags · строки 2655–2658

```
2657 Возвращает *(_Tp*)(this->ptr)
```

<a id="sym-709020"></a>

## cv::MatIterator_::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2661 · function

```
MatIterator_<_Tp> & cv::MatIterator_::operator +=(ptrdiff_t ofs)
```

Границы Ctags · строки 2661–2665

```
2663 Вызывает MatConstIterator::operator += (ofs)
2664 Возвращает *this
```

<a id="sym-709021"></a>

## cv::MatIterator_::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2668 · function

```
MatIterator_<_Tp> & cv::MatIterator_::operator -=(ptrdiff_t ofs)
```

Границы Ctags · строки 2668–2672

```
2670 Вызывает MatConstIterator::operator += (-ofs)
2671 Возвращает *this
```

<a id="sym-709022"></a>

## cv::MatIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2675 · function

```
MatIterator_<_Tp> & cv::MatIterator_::operator --()
```

Границы Ctags · строки 2675–2679

```
2677 Вызывает MatConstIterator::operator --()
2678 Возвращает *this
```

<a id="sym-709023"></a>

## cv::MatIterator_::operator --

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2682 · function

```
MatIterator_<_Tp> cv::MatIterator_::operator --(int)
```

AST · строки 2682–2687

```
2684 Объявляет — MatIterator_ b = *this;
2685 Вызывает MatConstIterator::operator --()
2686 Возвращает b
```

<a id="sym-709024"></a>

## cv::MatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2690 · function

```
MatIterator_<_Tp> & cv::MatIterator_::operator ++()
```

Границы Ctags · строки 2690–2694

```
2692 Вызывает MatConstIterator::operator ++()
2693 Возвращает *this
```

<a id="sym-709025"></a>

## cv::MatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2697 · function

```
MatIterator_<_Tp> cv::MatIterator_::operator ++(int)
```

AST · строки 2697–2702

```
2699 Объявляет — MatIterator_ b = *this;
2700 Вызывает MatConstIterator::operator ++()
2701 Возвращает b
```

<a id="sym-709026"></a>

## cv::MatIterator_::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2705 · function

```
_Tp & cv::MatIterator_::operator [](ptrdiff_t i) const
```

Границы Ctags · строки 2705–2708

```
2707 Возвращает *(*this + i)
```

<a id="sym-709027"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2712 · function

```
bool cv::operator ==(const MatIterator_<_Tp> & a,const MatIterator_<_Tp> & b)
```

AST · строки 2712–2715

```
2714 Возвращает a.m == b.m && a.ptr == b.ptr
```

<a id="sym-709028"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2718 · function

```
bool cv::operator !=(const MatIterator_<_Tp> & a,const MatIterator_<_Tp> & b)
```

AST · строки 2718–2721

```
2720 Возвращает a.m != b.m || a.ptr != b.ptr
```

<a id="sym-709029"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2724 · function

```
MatIterator_<_Tp> cv::operator +(const MatIterator_<_Tp> & a,ptrdiff_t ofs)
```

AST · строки 2724–2728

```
2726 Объявляет — MatConstIterator t = (const MatConstIterator&)a + ofs;
2727 Возвращает (MatIterator_<_Tp>&)t
```

<a id="sym-709030"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2731 · function

```
MatIterator_<_Tp> cv::operator +(ptrdiff_t ofs,const MatIterator_<_Tp> & a)
```

AST · строки 2731–2735

```
2733 Объявляет — MatConstIterator t = (const MatConstIterator&)a + ofs;
2734 Возвращает (MatIterator_<_Tp>&)t
```

<a id="sym-709031"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2738 · function

```
MatIterator_<_Tp> cv::operator -(const MatIterator_<_Tp> & a,ptrdiff_t ofs)
```

AST · строки 2738–2742

```
2740 Объявляет — MatConstIterator t = (const MatConstIterator&)a - ofs;
2741 Возвращает (MatIterator_<_Tp>&)t
```

<a id="sym-709032"></a>

## cv::SparseMatConstIterator::SparseMatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2749 · function

```
cv::SparseMatConstIterator::SparseMatConstIterator()
```

AST · строки 2749–2751

```
2750 Инициализирует — : m(0), hashidx(0), ptr(0)
2751 Пустое тело функции.
```

<a id="sym-709033"></a>

## cv::SparseMatConstIterator::SparseMatConstIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2754 · function

```
cv::SparseMatConstIterator::SparseMatConstIterator(const SparseMatConstIterator & it)
```

AST · строки 2754–2756

```
2755 Инициализирует — : m(it.m), hashidx(it.hashidx), ptr(it.ptr)
2756 Пустое тело функции.
```

<a id="sym-709034"></a>

## cv::SparseMatConstIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2758 · function

```
SparseMatConstIterator & cv::SparseMatConstIterator::operator =(const SparseMatConstIterator & it)
```

Границы Ctags · строки 2758–2767

```
2760 Если ( this != &it )
2762   Записывает в m значение it.m
2763   Записывает в hashidx значение it.hashidx
2764   Записывает в ptr значение it.ptr
2766 Возвращает *this
```

<a id="sym-709035"></a>

## cv::SparseMatConstIterator::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2770 · function

```
const _Tp & cv::SparseMatConstIterator::value() const
```

Границы Ctags · строки 2770–2773

```
2772 Возвращает *(const _Tp*)ptr
```

<a id="sym-709036"></a>

## cv::SparseMatConstIterator::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2776 · function

```
const SparseMat::Node * cv::SparseMatConstIterator::node() const
```

AST · строки 2776–2779

```
2778 Возвращает (ptr && m && m->hdr) ? (const SparseMat::Node*)(const void*)(ptr - m->hdr->valueOffset) : 0
```

<a id="sym-709037"></a>

## cv::SparseMatConstIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2782 · function

```
SparseMatConstIterator cv::SparseMatConstIterator::operator ++(int)
```

AST · строки 2782–2787

```
2784 Объявляет — SparseMatConstIterator it = *this;
2785 Операция — ++*this
2786 Возвращает it
```

<a id="sym-709038"></a>

## cv::SparseMatConstIterator::seekEnd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2790 · function

```
void cv::SparseMatConstIterator::seekEnd()
```

AST · строки 2790–2797

```
2792 Если ( m && m->hdr )
2794   Записывает в hashidx значение m->hdr->hashtab.size()
2795   Записывает в ptr значение 0
```

<a id="sym-709039"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2801 · function

```
bool cv::operator ==(const SparseMatConstIterator & it1,const SparseMatConstIterator & it2)
```

AST · строки 2801–2804

```
2803 Возвращает it1.m == it2.m && it1.ptr == it2.ptr
```

<a id="sym-709040"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2807 · function

```
bool cv::operator !=(const SparseMatConstIterator & it1,const SparseMatConstIterator & it2)
```

AST · строки 2807–2810

```
2809 Возвращает !(it1 == it2)
```

<a id="sym-709041"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2817 · function

```
cv::SparseMatIterator::SparseMatIterator()
```

AST · строки 2817–2818

```
2818 Пустое тело функции.
```

<a id="sym-709042"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2821 · function

```
cv::SparseMatIterator::SparseMatIterator(SparseMat * _m)
```

AST · строки 2821–2823

```
2822 Инициализирует — : SparseMatConstIterator(_m)
2823 Пустое тело функции.
```

<a id="sym-709043"></a>

## cv::SparseMatIterator::SparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2826 · function

```
cv::SparseMatIterator::SparseMatIterator(const SparseMatIterator & it)
```

AST · строки 2826–2828

```
2827 Инициализирует — : SparseMatConstIterator(it)
2828 Пустое тело функции.
```

<a id="sym-709044"></a>

## cv::SparseMatIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2831 · function

```
SparseMatIterator & cv::SparseMatIterator::operator =(const SparseMatIterator & it)
```

Границы Ctags · строки 2831–2835

```
2833 Операция — (SparseMatConstIterator&)*this = it
2834 Возвращает *this
```

<a id="sym-709045"></a>

## cv::SparseMatIterator::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2838 · function

```
_Tp & cv::SparseMatIterator::value() const
```

Границы Ctags · строки 2838–2841

```
2840 Возвращает *(_Tp*)ptr
```

<a id="sym-709046"></a>

## cv::SparseMatIterator::node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2844 · function

```
SparseMat::Node * cv::SparseMatIterator::node() const
```

AST · строки 2844–2847

```
2846 Возвращает (SparseMat::Node*)SparseMatConstIterator::node()
```

<a id="sym-709047"></a>

## cv::SparseMatIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2850 · function

```
SparseMatIterator & cv::SparseMatIterator::operator ++()
```

Границы Ctags · строки 2850–2854

```
2852 Вызывает SparseMatConstIterator::operator ++()
2853 Возвращает *this
```

<a id="sym-709048"></a>

## cv::SparseMatIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2857 · function

```
SparseMatIterator cv::SparseMatIterator::operator ++(int)
```

AST · строки 2857–2862

```
2859 Объявляет — SparseMatIterator it = *this;
2860 Операция — ++*this
2861 Возвращает it
```

<a id="sym-709049"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2869 · function

```
cv::SparseMatConstIterator_::SparseMatConstIterator_()
```

AST · строки 2869–2870

```
2870 Пустое тело функции.
```

<a id="sym-709050"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2873 · function

```
cv::SparseMatConstIterator_::SparseMatConstIterator_(const SparseMat_<_Tp> * _m)
```

AST · строки 2873–2875

```
2874 Инициализирует — : SparseMatConstIterator(_m)
2875 Пустое тело функции.
```

<a id="sym-709051"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2878 · function

```
cv::SparseMatConstIterator_::SparseMatConstIterator_(const SparseMat * _m)
```

AST · строки 2878–2882

```
2879 Инициализирует — : SparseMatConstIterator(_m)
2881 Вызывает CV_Assert( _m->type() == traits::Type<_Tp>::value )
```

<a id="sym-709052"></a>

## cv::SparseMatConstIterator_::SparseMatConstIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2885 · function

```
cv::SparseMatConstIterator_::SparseMatConstIterator_(const SparseMatConstIterator_<_Tp> & it)
```

AST · строки 2885–2887

```
2886 Инициализирует — : SparseMatConstIterator(it)
2887 Пустое тело функции.
```

<a id="sym-709053"></a>

## cv::SparseMatConstIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2890 · function

```
SparseMatConstIterator_<_Tp> & cv::SparseMatConstIterator_::operator =(const SparseMatConstIterator_<_Tp> & it)
```

Границы Ctags · строки 2890–2895

```
2892 Возвращает reinterpret_cast<SparseMatConstIterator_<_Tp>&> (*reinterpret_cast<SparseMatConstIterator*>(this) = reinterpret_cast<const SparseMatConstIterator&>(it))
```

<a id="sym-709054"></a>

## cv::SparseMatConstIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2898 · function

```
const _Tp & cv::SparseMatConstIterator_::operator *() const
```

Границы Ctags · строки 2898–2901

```
2900 Возвращает *(const _Tp*)this->ptr
```

<a id="sym-709055"></a>

## cv::SparseMatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2904 · function

```
SparseMatConstIterator_<_Tp> & cv::SparseMatConstIterator_::operator ++()
```

Границы Ctags · строки 2904–2908

```
2906 Вызывает SparseMatConstIterator::operator ++()
2907 Возвращает *this
```

<a id="sym-709056"></a>

## cv::SparseMatConstIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2911 · function

```
SparseMatConstIterator_<_Tp> cv::SparseMatConstIterator_::operator ++(int)
```

AST · строки 2911–2916

```
2913 Объявляет — SparseMatConstIterator_<_Tp> it = *this;
2914 Вызывает SparseMatConstIterator::operator ++()
2915 Возвращает it
```

<a id="sym-709057"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2923 · function

```
cv::SparseMatIterator_::SparseMatIterator_()
```

AST · строки 2923–2924

```
2924 Пустое тело функции.
```

<a id="sym-709058"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2927 · function

```
cv::SparseMatIterator_::SparseMatIterator_(SparseMat_<_Tp> * _m)
```

AST · строки 2927–2929

```
2928 Инициализирует — : SparseMatConstIterator_<_Tp>(_m)
2929 Пустое тело функции.
```

<a id="sym-709059"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2932 · function

```
cv::SparseMatIterator_::SparseMatIterator_(SparseMat * _m)
```

AST · строки 2932–2934

```
2933 Инициализирует — : SparseMatConstIterator_<_Tp>(_m)
2934 Пустое тело функции.
```

<a id="sym-709060"></a>

## cv::SparseMatIterator_::SparseMatIterator_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2937 · function

```
cv::SparseMatIterator_::SparseMatIterator_(const SparseMatIterator_<_Tp> & it)
```

AST · строки 2937–2939

```
2938 Инициализирует — : SparseMatConstIterator_<_Tp>(it)
2939 Пустое тело функции.
```

<a id="sym-709061"></a>

## cv::SparseMatIterator_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2942 · function

```
SparseMatIterator_<_Tp> & cv::SparseMatIterator_::operator =(const SparseMatIterator_<_Tp> & it)
```

Границы Ctags · строки 2942–2947

```
2944 Возвращает reinterpret_cast<SparseMatIterator_<_Tp>&> (*reinterpret_cast<SparseMatConstIterator*>(this) = reinterpret_cast<const SparseMatConstIterator&>(it))
```

<a id="sym-709062"></a>

## cv::SparseMatIterator_::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2950 · function

```
_Tp & cv::SparseMatIterator_::operator *() const
```

Границы Ctags · строки 2950–2953

```
2952 Возвращает *(_Tp*)this->ptr
```

<a id="sym-709063"></a>

## cv::SparseMatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2956 · function

```
SparseMatIterator_<_Tp> & cv::SparseMatIterator_::operator ++()
```

Границы Ctags · строки 2956–2960

```
2958 Вызывает SparseMatConstIterator::operator ++()
2959 Возвращает *this
```

<a id="sym-709064"></a>

## cv::SparseMatIterator_::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2963 · function

```
SparseMatIterator_<_Tp> cv::SparseMatIterator_::operator ++(int)
```

AST · строки 2963–2968

```
2965 Объявляет — SparseMatIterator_<_Tp> it = *this;
2966 Вызывает SparseMatConstIterator::operator ++()
2967 Возвращает it
```

<a id="sym-709065"></a>

## cv::MatCommaInitializer_::MatCommaInitializer_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2975 · function

```
cv::MatCommaInitializer_::MatCommaInitializer_(Mat_<_Tp> * _m)
```

AST · строки 2975–2977

```
2976 Инициализирует — : it(_m)
2977 Пустое тело функции.
```

<a id="sym-709066"></a>

## cv::MatCommaInitializer_::operator ,

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2980 · function

```
MatCommaInitializer_<_Tp> & cv::MatCommaInitializer_::operator ,(T2 v)
```

Границы Ctags · строки 2980–2986

```
2982 Вызывает CV_DbgAssert( this->it < ((const Mat_<_Tp>*)this->it.m)->end() )
2983 Записывает в *this->it значение _Tp(v)
2984 Операция — ++this->it
2985 Возвращает *this
```

<a id="sym-709067"></a>

## cv::MatCommaInitializer_::operator Mat_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2989 · function

```
cv::MatCommaInitializer_::operator Mat_<_Tp>() const
```

Границы Ctags · строки 2989–2993

```
2991 Вызывает CV_DbgAssert( this->it == ((const Mat_<_Tp>*)this->it.m)->end() )
2992 Возвращает Mat_<_Tp>(*this->it.m)
```

<a id="sym-709068"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 2997 · function

```
MatCommaInitializer_<_Tp> cv::operator <<(const Mat_<_Tp> & m,T2 val)
```

AST · строки 2997–3001

```
2999 Объявляет — MatCommaInitializer_<_Tp> commaInitializer((Mat_<_Tp>*)&m);
3000 Возвращает (commaInitializer, val)
```

<a id="sym-709069"></a>

## cv::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3008 · function

```
Mat & cv::Mat::operator =(const MatExpr & e)
```

Границы Ctags · строки 3008–3012

```
3010 Вызывает e.op->assign(e, *this)
3011 Возвращает *this
```

<a id="sym-709070"></a>

## cv::Mat_::Mat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3015 · function

```
cv::Mat_::Mat_(const MatExpr & e)
```

Передаёт управление e.op->assign с аргументами e, *this, traits::Type<_Tp>::value. Сам вызов записан как отдельная инструкция.

AST · строки 3015–3018

```
3017 Вызывает e.op->assign(e, *this, traits::Type<_Tp>::value)
```

<a id="sym-709071"></a>

## cv::Mat_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3021 · function

```
Mat_<_Tp> & cv::Mat_::operator =(const MatExpr & e)
```

Границы Ctags · строки 3021–3025

```
3023 Вызывает e.op->assign(e, *this, traits::Type<_Tp>::value)
3024 Возвращает *this
```

<a id="sym-709072"></a>

## cv::Mat_::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3028 · function

```
MatExpr cv::Mat_::zeros(int rows,int cols)
```

Возвращает результат Mat::zeros с аргументами rows, cols, traits::Type<_Tp>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3028–3031

```
3030 Возвращает Mat::zeros(rows, cols, traits::Type<_Tp>::value)
```

<a id="sym-709073"></a>

## cv::Mat_::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3034 · function

```
MatExpr cv::Mat_::zeros(Size sz)
```

Возвращает результат Mat::zeros с аргументами sz, traits::Type<_Tp>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3034–3037

```
3036 Возвращает Mat::zeros(sz, traits::Type<_Tp>::value)
```

<a id="sym-709074"></a>

## cv::Mat_::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3040 · function

```
MatExpr cv::Mat_::ones(int rows,int cols)
```

Возвращает результат Mat::ones с аргументами rows, cols, traits::Type<_Tp>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3040–3043

```
3042 Возвращает Mat::ones(rows, cols, traits::Type<_Tp>::value)
```

<a id="sym-709075"></a>

## cv::Mat_::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3046 · function

```
MatExpr cv::Mat_::ones(Size sz)
```

Возвращает результат Mat::ones с аргументами sz, traits::Type<_Tp>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3046–3049

```
3048 Возвращает Mat::ones(sz, traits::Type<_Tp>::value)
```

<a id="sym-709076"></a>

## cv::Mat_::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3052 · function

```
MatExpr cv::Mat_::eye(int rows,int cols)
```

Возвращает результат Mat::eye с аргументами rows, cols, traits::Type<_Tp>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3052–3055

```
3054 Возвращает Mat::eye(rows, cols, traits::Type<_Tp>::value)
```

<a id="sym-709077"></a>

## cv::Mat_::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3058 · function

```
MatExpr cv::Mat_::eye(Size sz)
```

Возвращает результат Mat::eye с аргументами sz, traits::Type<_Tp>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3058–3061

```
3060 Возвращает Mat::eye(sz, traits::Type<_Tp>::value)
```

<a id="sym-709078"></a>

## cv::MatExpr::MatExpr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3064 · function

```
cv::MatExpr::MatExpr()
```

AST · строки 3064–3066

```
3065 Инициализирует — : op(0), flags(0), a(Mat()), b(Mat()), c(Mat()), alpha(0), beta(0), s()
3066 Пустое тело функции.
```

<a id="sym-709079"></a>

## cv::MatExpr::MatExpr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3069 · function

```
cv::MatExpr::MatExpr(const MatOp * _op,int _flags,const Mat & _a,const Mat & _b,const Mat & _c,double _alpha,double _beta,const Scalar & _s)
```

AST · строки 3069–3072

```
3071 Инициализирует — : op(_op), flags(_flags), a(_a), b(_b), c(_c), alpha(_alpha), beta(_beta), s(_s)
3072 Пустое тело функции.
```

<a id="sym-709080"></a>

## cv::MatExpr::operator Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3075 · function

```
cv::MatExpr::operator Mat() const
```

Границы Ctags · строки 3075–3080

```
3077 Объявляет — Mat m;
3078 Вызывает op->assign(*this, m)
3079 Возвращает m
```

<a id="sym-709081"></a>

## cv::MatExpr::operator Mat_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3083 · function

```
cv::MatExpr::operator Mat_<_Tp>() const
```

Границы Ctags · строки 3083–3088

```
3085 Объявляет — Mat_<_Tp> m;
3086 Вызывает op->assign(*this, m, traits::Type<_Tp>::value)
3087 Возвращает m
```

<a id="sym-709082"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3092 · function

```
MatExpr cv::min(const Mat_<_Tp> & a,const Mat_<_Tp> & b)
```

AST · строки 3092–3095

```
3094 Возвращает cv::min((const Mat&)a, (const Mat&)b)
```

<a id="sym-709083"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3098 · function

```
MatExpr cv::min(const Mat_<_Tp> & a,double s)
```

AST · строки 3098–3101

```
3100 Возвращает cv::min((const Mat&)a, s)
```

<a id="sym-709084"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3104 · function

```
MatExpr cv::min(double s,const Mat_<_Tp> & a)
```

AST · строки 3104–3107

```
3106 Возвращает cv::min((const Mat&)a, s)
```

<a id="sym-709085"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3110 · function

```
MatExpr cv::max(const Mat_<_Tp> & a,const Mat_<_Tp> & b)
```

AST · строки 3110–3113

```
3112 Возвращает cv::max((const Mat&)a, (const Mat&)b)
```

<a id="sym-709086"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3116 · function

```
MatExpr cv::max(const Mat_<_Tp> & a,double s)
```

AST · строки 3116–3119

```
3118 Возвращает cv::max((const Mat&)a, s)
```

<a id="sym-709087"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3122 · function

```
MatExpr cv::max(double s,const Mat_<_Tp> & a)
```

AST · строки 3122–3125

```
3124 Возвращает cv::max((const Mat&)a, s)
```

<a id="sym-709088"></a>

## cv::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3128 · function

```
MatExpr cv::abs(const Mat_<_Tp> & m)
```

AST · строки 3128–3131

```
3130 Возвращает cv::abs((const Mat&)m)
```

<a id="sym-709089"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3135 · function

```
Mat & cv::operator +=(Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3135–3139

```
3137 Вызывает b.op->augAssignAdd(b, a)
3138 Возвращает a
```

<a id="sym-709090"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3142 · function

```
const Mat & cv::operator +=(const Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3142–3146

```
3144 Вызывает b.op->augAssignAdd(b, (Mat&)a)
3145 Возвращает a
```

<a id="sym-709091"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3149 · function

```
Mat_<_Tp> & cv::operator +=(Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3149–3153

```
3151 Вызывает b.op->augAssignAdd(b, a)
3152 Возвращает a
```

<a id="sym-709092"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3156 · function

```
const Mat_<_Tp> & cv::operator +=(const Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3156–3160

```
3158 Вызывает b.op->augAssignAdd(b, (Mat&)a)
3159 Возвращает a
```

<a id="sym-709093"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3163 · function

```
Mat & cv::operator -=(Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3163–3167

```
3165 Вызывает b.op->augAssignSubtract(b, a)
3166 Возвращает a
```

<a id="sym-709094"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3170 · function

```
const Mat & cv::operator -=(const Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3170–3174

```
3172 Вызывает b.op->augAssignSubtract(b, (Mat&)a)
3173 Возвращает a
```

<a id="sym-709095"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3177 · function

```
Mat_<_Tp> & cv::operator -=(Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3177–3181

```
3179 Вызывает b.op->augAssignSubtract(b, a)
3180 Возвращает a
```

<a id="sym-709096"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3184 · function

```
const Mat_<_Tp> & cv::operator -=(const Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3184–3188

```
3186 Вызывает b.op->augAssignSubtract(b, (Mat&)a)
3187 Возвращает a
```

<a id="sym-709097"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3191 · function

```
Mat & cv::operator *=(Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3191–3195

```
3193 Вызывает b.op->augAssignMultiply(b, a)
3194 Возвращает a
```

<a id="sym-709098"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3198 · function

```
const Mat & cv::operator *=(const Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3198–3202

```
3200 Вызывает b.op->augAssignMultiply(b, (Mat&)a)
3201 Возвращает a
```

<a id="sym-709099"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3205 · function

```
Mat_<_Tp> & cv::operator *=(Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3205–3209

```
3207 Вызывает b.op->augAssignMultiply(b, a)
3208 Возвращает a
```

<a id="sym-709100"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3212 · function

```
const Mat_<_Tp> & cv::operator *=(const Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3212–3216

```
3214 Вызывает b.op->augAssignMultiply(b, (Mat&)a)
3215 Возвращает a
```

<a id="sym-709101"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3219 · function

```
Mat & cv::operator /=(Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3219–3223

```
3221 Вызывает b.op->augAssignDivide(b, a)
3222 Возвращает a
```

<a id="sym-709102"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3226 · function

```
const Mat & cv::operator /=(const Mat & a,const MatExpr & b)
```

Границы Ctags · строки 3226–3230

```
3228 Вызывает b.op->augAssignDivide(b, (Mat&)a)
3229 Возвращает a
```

<a id="sym-709103"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3233 · function

```
Mat_<_Tp> & cv::operator /=(Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3233–3237

```
3235 Вызывает b.op->augAssignDivide(b, a)
3236 Возвращает a
```

<a id="sym-709104"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3240 · function

```
const Mat_<_Tp> & cv::operator /=(const Mat_<_Tp> & a,const MatExpr & b)
```

Границы Ctags · строки 3240–3244

```
3242 Вызывает b.op->augAssignDivide(b, (Mat&)a)
3243 Возвращает a
```

<a id="sym-709105"></a>

## cv::UMat::UMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3250 · function

```
cv::UMat::UMat(const std::vector<_Tp> & vec,bool copyData)
```

AST · строки 3250–3263

```
3251 Инициализирует — : flags(MAGIC_VAL + traits::Type<_Tp>::value + CV_MAT_CONT_FLAG), dims(2), rows((int)vec.size()), cols(1), allocator(0), usageFlags(USAGE_DEFAULT), u(0), offset(0), size(&rows)
3254 Если (vec.empty())
3255   Завершает вызов без значения
3256 Если ( !copyData )
3259   Вызывает CV_Error(Error::StsNotImplemented, "")
3261 Иначе
3262   Вызывает Mat((int)vec.size(), 1, traits::Type<_Tp>::value, (uchar*)&vec[0]).copyTo(*this)
```

<a id="sym-709106"></a>

## cv::UMat::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3266 · function

```
UMat cv::UMat::row(int y) const
```

AST · строки 3266–3269

```
3268 Возвращает UMat(*this, Range(y, y + 1), Range::all())
```

<a id="sym-709107"></a>

## cv::UMat::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3272 · function

```
UMat cv::UMat::col(int x) const
```

AST · строки 3272–3275

```
3274 Возвращает UMat(*this, Range::all(), Range(x, x + 1))
```

<a id="sym-709108"></a>

## cv::UMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3278 · function

```
UMat cv::UMat::rowRange(int startrow,int endrow) const
```

AST · строки 3278–3281

```
3280 Возвращает UMat(*this, Range(startrow, endrow), Range::all())
```

<a id="sym-709109"></a>

## cv::UMat::rowRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3284 · function

```
UMat cv::UMat::rowRange(const Range & r) const
```

AST · строки 3284–3287

```
3286 Возвращает UMat(*this, r, Range::all())
```

<a id="sym-709110"></a>

## cv::UMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3290 · function

```
UMat cv::UMat::colRange(int startcol,int endcol) const
```

AST · строки 3290–3293

```
3292 Возвращает UMat(*this, Range::all(), Range(startcol, endcol))
```

<a id="sym-709111"></a>

## cv::UMat::colRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3296 · function

```
UMat cv::UMat::colRange(const Range & r) const
```

AST · строки 3296–3299

```
3298 Возвращает UMat(*this, Range::all(), r)
```

<a id="sym-709112"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3302 · function

```
UMat cv::UMat::operator ()(Range _rowRange,Range _colRange) const
```

Возвращает результат UMat с аргументами *this, _rowRange, _colRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3302–3305

```
3304 Возвращает UMat(*this, _rowRange, _colRange)
```

<a id="sym-709113"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3308 · function

```
UMat cv::UMat::operator ()(const Rect & roi) const
```

Возвращает результат UMat с аргументами *this, roi. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3308–3311

```
3310 Возвращает UMat(*this, roi)
```

<a id="sym-709114"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3314 · function

```
UMat cv::UMat::operator ()(const Range * ranges) const
```

Возвращает результат UMat с аргументами *this, ranges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3314–3317

```
3316 Возвращает UMat(*this, ranges)
```

<a id="sym-709115"></a>

## cv::UMat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3320 · function

```
UMat cv::UMat::operator ()(const std::vector<Range> & ranges) const
```

Возвращает результат UMat с аргументами *this, ranges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3320–3323

```
3322 Возвращает UMat(*this, ranges)
```

<a id="sym-709116"></a>

## cv::UMat::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3326 · function

```
bool cv::UMat::isContinuous() const
```

AST · строки 3326–3329

```
3328 Возвращает (flags & CONTINUOUS_FLAG) != 0
```

<a id="sym-709117"></a>

## cv::UMat::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3332 · function

```
bool cv::UMat::isSubmatrix() const
```

AST · строки 3332–3335

```
3334 Возвращает (flags & SUBMATRIX_FLAG) != 0
```

<a id="sym-709118"></a>

## cv::UMat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3338 · function

```
size_t cv::UMat::elemSize() const
```

AST · строки 3338–3343

```
3340 Объявляет — size_t res = dims > 0 ? step.p[dims - 1] : 0;
3341 Вызывает CV_DbgAssert(res != 0)
3342 Возвращает res
```

<a id="sym-709119"></a>

## cv::UMat::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3346 · function

```
size_t cv::UMat::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3346–3349

```
3348 Возвращает CV_ELEM_SIZE1(flags)
```

<a id="sym-709120"></a>

## cv::UMat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3352 · function

```
int cv::UMat::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3352–3355

```
3354 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-709121"></a>

## cv::UMat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3358 · function

```
int cv::UMat::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3358–3361

```
3360 Возвращает CV_MAT_DEPTH(flags)
```

<a id="sym-709122"></a>

## cv::UMat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3364 · function

```
int cv::UMat::channels() const
```

Возвращает результат CV_MAT_CN с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3364–3367

```
3366 Возвращает CV_MAT_CN(flags)
```

<a id="sym-709123"></a>

## cv::UMat::step1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3370 · function

```
size_t cv::UMat::step1(int i) const
```

AST · строки 3370–3373

```
3372 Возвращает step.p[i] / elemSize1()
```

<a id="sym-709124"></a>

## cv::UMatData::hostCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3376 · function

```
bool cv::UMatData::hostCopyObsolete() const
```

AST · строки 3376–3376

```
3376 Возвращает (flags & HOST_COPY_OBSOLETE) != 0
```

<a id="sym-709125"></a>

## cv::UMatData::deviceCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3377 · function

```
bool cv::UMatData::deviceCopyObsolete() const
```

AST · строки 3377–3377

```
3377 Возвращает (flags & DEVICE_COPY_OBSOLETE) != 0
```

<a id="sym-709126"></a>

## cv::UMatData::deviceMemMapped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3378 · function

```
bool cv::UMatData::deviceMemMapped() const
```

AST · строки 3378–3378

```
3378 Возвращает (flags & DEVICE_MEM_MAPPED) != 0
```

<a id="sym-709127"></a>

## cv::UMatData::copyOnMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3379 · function

```
bool cv::UMatData::copyOnMap() const
```

AST · строки 3379–3379

```
3379 Возвращает (flags & COPY_ON_MAP) != 0
```

<a id="sym-709128"></a>

## cv::UMatData::tempUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3380 · function

```
bool cv::UMatData::tempUMat() const
```

AST · строки 3380–3380

```
3380 Возвращает (flags & TEMP_UMAT) != 0
```

<a id="sym-709129"></a>

## cv::UMatData::tempCopiedUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3381 · function

```
bool cv::UMatData::tempCopiedUMat() const
```

AST · строки 3381–3381

```
3381 Возвращает (flags & TEMP_COPIED_UMAT) == TEMP_COPIED_UMAT
```

<a id="sym-709130"></a>

## cv::UMatData::markDeviceMemMapped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3383 · function

```
void cv::UMatData::markDeviceMemMapped(bool flag)
```

AST · строки 3383–3389

```
3385 Если (flag)
3386   Обновляет flags операцией |= с DEVICE_MEM_MAPPED
3387 Иначе
3388   Обновляет flags операцией &= с ~DEVICE_MEM_MAPPED
```

<a id="sym-709131"></a>

## cv::UMatData::markHostCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3391 · function

```
void cv::UMatData::markHostCopyObsolete(bool flag)
```

AST · строки 3391–3397

```
3393 Если (flag)
3394   Обновляет flags операцией |= с HOST_COPY_OBSOLETE
3395 Иначе
3396   Обновляет flags операцией &= с ~HOST_COPY_OBSOLETE
```

<a id="sym-709132"></a>

## cv::UMatData::markDeviceCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3398 · function

```
void cv::UMatData::markDeviceCopyObsolete(bool flag)
```

AST · строки 3398–3404

```
3400 Если (flag)
3401   Обновляет flags операцией |= с DEVICE_COPY_OBSOLETE
3402 Иначе
3403   Обновляет flags операцией &= с ~DEVICE_COPY_OBSOLETE
```

<a id="sym-709133"></a>

## cv::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.inl.hpp, строка 3409 · function

```
void cv::swap(MatExpr & a,MatExpr & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 3409–3409

```
3409 Вызывает a.swap(b)
```

<a id="sym-709134"></a>

## cv::Matx_AddOp::Matx_AddOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 68 · function

```
cv::Matx_AddOp::Matx_AddOp()
```

AST · строки 68–68

```
68 Вложенное определение — Matx_AddOp() {}
68 Вложенное определение — Matx_AddOp(const Matx_AddOp&) {}
```

<a id="sym-709135"></a>

## cv::Matx_AddOp::Matx_AddOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 68 · function

```
cv::Matx_AddOp::Matx_AddOp(const Matx_AddOp &)
```

AST · строки 68–68

```
68 Вложенное определение — Matx_AddOp() {}
68 Вложенное определение — Matx_AddOp(const Matx_AddOp&) {}
```

<a id="sym-709136"></a>

## cv::Matx_SubOp::Matx_SubOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 69 · function

```
cv::Matx_SubOp::Matx_SubOp()
```

AST · строки 69–69

```
69 Вложенное определение — Matx_SubOp() {}
69 Вложенное определение — Matx_SubOp(const Matx_SubOp&) {}
```

<a id="sym-709137"></a>

## cv::Matx_SubOp::Matx_SubOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 69 · function

```
cv::Matx_SubOp::Matx_SubOp(const Matx_SubOp &)
```

AST · строки 69–69

```
69 Вложенное определение — Matx_SubOp() {}
69 Вложенное определение — Matx_SubOp(const Matx_SubOp&) {}
```

<a id="sym-709138"></a>

## cv::Matx_ScaleOp::Matx_ScaleOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 70 · function

```
cv::Matx_ScaleOp::Matx_ScaleOp()
```

AST · строки 70–70

```
70 Вложенное определение — Matx_ScaleOp() {}
70 Вложенное определение — Matx_ScaleOp(const Matx_ScaleOp&) {}
```

<a id="sym-709139"></a>

## cv::Matx_ScaleOp::Matx_ScaleOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 70 · function

```
cv::Matx_ScaleOp::Matx_ScaleOp(const Matx_ScaleOp &)
```

AST · строки 70–70

```
70 Вложенное определение — Matx_ScaleOp() {}
70 Вложенное определение — Matx_ScaleOp(const Matx_ScaleOp&) {}
```

<a id="sym-709140"></a>

## cv::Matx_MulOp::Matx_MulOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 71 · function

```
cv::Matx_MulOp::Matx_MulOp()
```

AST · строки 71–71

```
71 Вложенное определение — Matx_MulOp() {}
71 Вложенное определение — Matx_MulOp(const Matx_MulOp&) {}
```

<a id="sym-709141"></a>

## cv::Matx_MulOp::Matx_MulOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 71 · function

```
cv::Matx_MulOp::Matx_MulOp(const Matx_MulOp &)
```

AST · строки 71–71

```
71 Вложенное определение — Matx_MulOp() {}
71 Вложенное определение — Matx_MulOp(const Matx_MulOp&) {}
```

<a id="sym-709142"></a>

## cv::Matx_DivOp::Matx_DivOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 72 · function

```
cv::Matx_DivOp::Matx_DivOp()
```

AST · строки 72–72

```
72 Вложенное определение — Matx_DivOp() {}
72 Вложенное определение — Matx_DivOp(const Matx_DivOp&) {}
```

<a id="sym-709143"></a>

## cv::Matx_DivOp::Matx_DivOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 72 · function

```
cv::Matx_DivOp::Matx_DivOp(const Matx_DivOp &)
```

AST · строки 72–72

```
72 Вложенное определение — Matx_DivOp() {}
72 Вложенное определение — Matx_DivOp(const Matx_DivOp&) {}
```

<a id="sym-709144"></a>

## cv::Matx_MatMulOp::Matx_MatMulOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 73 · function

```
cv::Matx_MatMulOp::Matx_MatMulOp()
```

AST · строки 73–73

```
73 Вложенное определение — Matx_MatMulOp() {}
73 Вложенное определение — Matx_MatMulOp(const Matx_MatMulOp&) {}
```

<a id="sym-709145"></a>

## cv::Matx_MatMulOp::Matx_MatMulOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 73 · function

```
cv::Matx_MatMulOp::Matx_MatMulOp(const Matx_MatMulOp &)
```

AST · строки 73–73

```
73 Вложенное определение — Matx_MatMulOp() {}
73 Вложенное определение — Matx_MatMulOp(const Matx_MatMulOp&) {}
```

<a id="sym-709146"></a>

## cv::Matx_TOp::Matx_TOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 74 · function

```
cv::Matx_TOp::Matx_TOp()
```

AST · строки 74–74

```
74 Вложенное определение — Matx_TOp() {}
74 Вложенное определение — Matx_TOp(const Matx_TOp&) {}
```

<a id="sym-709147"></a>

## cv::Matx_TOp::Matx_TOp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 74 · function

```
cv::Matx_TOp::Matx_TOp(const Matx_TOp &)
```

AST · строки 74–74

```
74 Вложенное определение — Matx_TOp() {}
74 Вложенное определение — Matx_TOp(const Matx_TOp&) {}
```

<a id="sym-709148"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 118 · prototype

```
cv::Matx::Matx()
```

[Разбор связанной реализации](symbols-0710.md#sym-709241)

Комментарий исходника

```
! default constructor
```

<a id="sym-709149"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 120 · prototype

```
cv::Matx::Matx(_Tp v0)
```

[Разбор связанной реализации](symbols-0710.md#sym-709242)

<a id="sym-709150"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 121 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1)
```

[Разбор связанной реализации](symbols-0710.md#sym-709243)

<a id="sym-709151"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 122 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2)
```

[Разбор связанной реализации](symbols-0710.md#sym-709244)

<a id="sym-709152"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 123 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3)
```

[Разбор связанной реализации](symbols-0710.md#sym-709245)

<a id="sym-709153"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 124 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4)
```

[Разбор связанной реализации](symbols-0710.md#sym-709246)

<a id="sym-709154"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 125 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5)
```

[Разбор связанной реализации](symbols-0710.md#sym-709247)

<a id="sym-709155"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 126 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6)
```

[Разбор связанной реализации](symbols-0710.md#sym-709248)

<a id="sym-709156"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 127 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7)
```

[Разбор связанной реализации](symbols-0710.md#sym-709249)

<a id="sym-709157"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 128 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8)
```

[Разбор связанной реализации](symbols-0710.md#sym-709250)

<a id="sym-709158"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 129 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9)
```

[Разбор связанной реализации](symbols-0710.md#sym-709251)

<a id="sym-709159"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 130 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11)
```

[Разбор связанной реализации](symbols-0710.md#sym-709252)

<a id="sym-709160"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 133 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11,_Tp v12,_Tp v13)
```

[Разбор связанной реализации](symbols-0710.md#sym-709253)

<a id="sym-709161"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 137 · prototype

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11,_Tp v12,_Tp v13,_Tp v14,_Tp v15)
```

[Разбор связанной реализации](symbols-0710.md#sym-709254)

<a id="sym-709162"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 141 · prototype

```
cv::Matx::Matx(const _Tp * vals)
```

[Разбор связанной реализации](symbols-0710.md#sym-709255)

<a id="sym-709163"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 143 · prototype

```
cv::Matx::Matx(std::initializer_list<_Tp>)
```

[Разбор связанной реализации](symbols-0710.md#sym-709256)

<a id="sym-709164"></a>

## cv::Matx::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 145 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::all(_Tp alpha)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 698](symbols-0710.md#sym-709258) · [строка 704](symbols-0710.md#sym-709259)

<a id="sym-709165"></a>

## cv::Matx::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 146 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::zeros()
```

Реализация для этой записи пока не установлена.

<a id="sym-709166"></a>

## cv::Matx::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 147 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::ones()
```

Реализация для этой записи пока не установлена.

<a id="sym-709167"></a>

## cv::Matx::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 148 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::eye()
```

Реализация для этой записи пока не установлена.

<a id="sym-709168"></a>

## cv::Matx::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 149 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::diag(const diag_type & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-709169"></a>

## cv::Matx::randu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 155 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::randu(_Tp a,_Tp b)
```

Комментарий исходника

```
@brief Generates uniformly distributed random numbers
@param a Range boundary.
@param b The other range boundary (boundaries don't have to be ordered, the lower boundary is inclusive,
the upper one is exclusive).
```

<a id="sym-709170"></a>

## cv::Matx::randn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 160 · prototype

```
CV_NODISCARD_STD Matx cv::Matx::randn(_Tp a,_Tp b)
```

Комментарий исходника

```
@brief Generates normally distributed random numbers
@param a Mean value.
@param b Standard deviation.
```

<a id="sym-709171"></a>

## cv::Matx::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 163 · prototype

```
_Tp cv::Matx::dot(const Matx<_Tp,m,n> & v) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709261)

Комментарий исходника

```
! dot product computed with the default precision
```

<a id="sym-709172"></a>

## cv::Matx::ddot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 166 · prototype

```
double cv::Matx::ddot(const Matx<_Tp,m,n> & v) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709262)

Комментарий исходника

```
! dot product computed in double-precision arithmetics
```

<a id="sym-709173"></a>

## cv::Matx::operator Matx<T2,m,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 169 · prototype

```
cv::Matx::operator Matx<T2,m,n>() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709264)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-709174"></a>

## cv::Matx::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 172 · prototype

```
Matx<_Tp,m1,n1> cv::Matx::reshape() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709265)

Комментарий исходника

```
! change the matrix shape
```

<a id="sym-709175"></a>

## cv::Matx::get_minor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 175 · prototype

```
Matx<_Tp,m1,n1> cv::Matx::get_minor(int base_row,int base_col) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709266)

Комментарий исходника

```
! extract part of the matrix
```

<a id="sym-709176"></a>

## cv::Matx::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 178 · prototype

```
Matx<_Tp,1,n> cv::Matx::row(int i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709267)

Комментарий исходника

```
! extract the matrix row
```

<a id="sym-709177"></a>

## cv::Matx::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 181 · prototype

```
Matx<_Tp,m,1> cv::Matx::col(int i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709268)

Комментарий исходника

```
! extract the matrix column
```

<a id="sym-709178"></a>

## cv::Matx::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 184 · prototype

```
diag_type cv::Matx::diag() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709269)

Комментарий исходника

```
! extract the matrix diagonal
```

<a id="sym-709179"></a>

## cv::Matx::t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 187 · prototype

```
Matx<_Tp,n,m> cv::Matx::t() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709283)

Комментарий исходника

```
! transpose the matrix
```

<a id="sym-709180"></a>

## cv::Matx::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 190 · prototype

```
Matx<_Tp,n,m> cv::Matx::inv(int method=DECOMP_LU,bool * p_is_ok=NULL) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709982)

Комментарий исходника

```
! invert the matrix
```

<a id="sym-709181"></a>

## cv::Matx::solve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 193 · prototype

```
Matx<_Tp,n,l> cv::Matx::solve(const Matx<_Tp,m,l> & rhs,int flags=DECOMP_LU) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709983)

Комментарий исходника

```
! solve linear system
```

<a id="sym-709182"></a>

## cv::Matx::solve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 194 · prototype

```
Vec<_Tp,n> cv::Matx::solve(const Vec<_Tp,m> & rhs,int method) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709284)

Комментарий исходника

```
! solve linear system
```

<a id="sym-709183"></a>

## cv::Matx::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 197 · prototype

```
Matx<_Tp,m,n> cv::Matx::mul(const Matx<_Tp,m,n> & a) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709281)

Комментарий исходника

```
! multiply two matrices element-wise
```

<a id="sym-709184"></a>

## cv::Matx::div

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 200 · prototype

```
Matx<_Tp,m,n> cv::Matx::div(const Matx<_Tp,m,n> & a) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709282)

Комментарий исходника

```
! divide two matrices element-wise
```

<a id="sym-709185"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 203 · prototype

```
const _Tp & cv::Matx::operator ()(int row,int col) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709270)

Комментарий исходника

```
! element access
```

<a id="sym-709186"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 204 · prototype

```
_Tp & cv::Matx::operator ()(int row,int col)
```

[Разбор связанной реализации](symbols-0710.md#sym-709271)

<a id="sym-709187"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 207 · prototype

```
const _Tp & cv::Matx::operator ()(int i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709272)

Комментарий исходника

```
! 1D element access
```

<a id="sym-709188"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 208 · prototype

```
_Tp & cv::Matx::operator ()(int i)
```

[Разбор связанной реализации](symbols-0710.md#sym-709273)

<a id="sym-709189"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 210 · prototype

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_AddOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709274)

<a id="sym-709190"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 211 · prototype

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_SubOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709275)

<a id="sym-709191"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 212 · prototype

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,_T2 alpha,Matx_ScaleOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709276)

<a id="sym-709192"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 213 · prototype

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_MulOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709277)

<a id="sym-709193"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 214 · prototype

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_DivOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709278)

<a id="sym-709194"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 215 · prototype

```
cv::Matx::Matx(const Matx<_Tp,m,l> & a,const Matx<_Tp,l,n> & b,Matx_MatMulOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709279)

<a id="sym-709195"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 216 · prototype

```
cv::Matx::Matx(const Matx<_Tp,n,m> & a,Matx_TOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709280)

<a id="sym-709196"></a>

## cv::MatxCommaInitializer::MatxCommaInitializer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 293 · prototype

```
cv::MatxCommaInitializer::MatxCommaInitializer(Matx<_Tp,m,n> * _mtx)
```

[Разбор связанной реализации](symbols-0710.md#sym-709290)

<a id="sym-709197"></a>

## cv::MatxCommaInitializer::operator ,

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 294 · prototype

```
MatxCommaInitializer<_Tp,m,n> & cv::MatxCommaInitializer::operator ,(T2 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-709198"></a>

## cv::MatxCommaInitializer::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 295 · prototype

```
Matx<_Tp,m,n> cv::MatxCommaInitializer::operator *() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709292)

<a id="sym-709199"></a>

## cv::determinant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 304 · prototype

```
double cv::determinant(const Matx<_Tp,m,m> & a)
```

[Разбор связанной реализации](symbols-0710.md#sym-709285)

Комментарий исходника

```
Utility methods
```

<a id="sym-709200"></a>

## cv::trace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 305 · prototype

```
double cv::trace(const Matx<_Tp,m,n> & a)
```

[Разбор связанной реализации](symbols-0710.md#sym-709286)

Комментарий исходника

```
Utility methods
```

<a id="sym-709201"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 306 · prototype

```
double cv::norm(const Matx<_Tp,m,n> & M)
```

[Разбор связанной реализации](symbols-0710.md#sym-709287)

Комментарий исходника

```
Utility methods
```

<a id="sym-709202"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 307 · prototype

```
double cv::norm(const Matx<_Tp,m,n> & M,int normType)
```

[Разбор связанной реализации](symbols-0710.md#sym-709288)

Комментарий исходника

```
Utility methods
```

<a id="sym-709203"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 355 · prototype

```
cv::Vec::Vec()
```

[Разбор связанной реализации](symbols-0710.md#sym-709293)

Комментарий исходника

```
! default constructor
```

<a id="sym-709204"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 357 · prototype

```
cv::Vec::Vec(_Tp v0)
```

[Разбор связанной реализации](symbols-0710.md#sym-709294)

<a id="sym-709205"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 358 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1)
```

[Разбор связанной реализации](symbols-0710.md#sym-709295)

<a id="sym-709206"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 359 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2)
```

[Разбор связанной реализации](symbols-0710.md#sym-709296)

<a id="sym-709207"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 360 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3)
```

[Разбор связанной реализации](symbols-0710.md#sym-709297)

<a id="sym-709208"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 361 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4)
```

[Разбор связанной реализации](symbols-0710.md#sym-709298)

<a id="sym-709209"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 362 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5)
```

[Разбор связанной реализации](symbols-0710.md#sym-709299)

<a id="sym-709210"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 363 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6)
```

[Разбор связанной реализации](symbols-0710.md#sym-709300)

<a id="sym-709211"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 364 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7)
```

[Разбор связанной реализации](symbols-0710.md#sym-709301)

<a id="sym-709212"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 365 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8)
```

[Разбор связанной реализации](symbols-0710.md#sym-709302)

<a id="sym-709213"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 366 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9)
```

[Разбор связанной реализации](symbols-0710.md#sym-709303)

<a id="sym-709214"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 367 · prototype

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11,_Tp v12,_Tp v13)
```

[Разбор связанной реализации](symbols-0710.md#sym-709304)

<a id="sym-709215"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 368 · prototype

```
cv::Vec::Vec(const _Tp * values)
```

[Разбор связанной реализации](symbols-0710.md#sym-709305)

<a id="sym-709216"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 370 · prototype

```
cv::Vec::Vec(std::initializer_list<_Tp>)
```

[Разбор связанной реализации](symbols-0710.md#sym-709306)

<a id="sym-709217"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 372 · prototype

```
cv::Vec::Vec(const Vec<_Tp,cn> & v)
```

[Разбор связанной реализации](symbols-0710.md#sym-709307)

<a id="sym-709218"></a>

## cv::Vec::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 374 · prototype

```
Vec cv::Vec::all(_Tp alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-709219"></a>

## cv::Vec::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 377 · prototype

```
Vec cv::Vec::mul(const Vec<_Tp,cn> & v) const
```

Комментарий исходника

```
! per-element multiplication
```

<a id="sym-709220"></a>

## cv::Vec::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 380 · prototype

```
Vec cv::Vec::conj() const
```

Комментарий исходника

```
! conjugation (makes sense for complex numbers and quaternions)
```

<a id="sym-709221"></a>

## cv::Vec::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 387 · prototype

```
Vec cv::Vec::cross(const Vec & v) const
```

Комментарий исходника

```
!
cross product of the two 3D vectors.

For other dimensionalities the exception is raised
```

<a id="sym-709222"></a>

## cv::Vec::operator Vec<T2,cn>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 389 · prototype

```
cv::Vec::operator Vec<T2,cn>() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709320)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-709223"></a>

## cv::Vec::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 392 · prototype

```
const _Tp & cv::Vec::operator [](int i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709321)

Комментарий исходника

```
! element access
```

<a id="sym-709224"></a>

## cv::Vec::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 393 · prototype

```
_Tp & cv::Vec::operator [](int i)
```

[Разбор связанной реализации](symbols-0710.md#sym-709322)

<a id="sym-709225"></a>

## cv::Vec::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 394 · prototype

```
const _Tp & cv::Vec::operator ()(int i) const
```

[Разбор связанной реализации](symbols-0710.md#sym-709323)

<a id="sym-709226"></a>

## cv::Vec::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 395 · prototype

```
_Tp & cv::Vec::operator ()(int i)
```

[Разбор связанной реализации](symbols-0710.md#sym-709324)

<a id="sym-709227"></a>

## cv::Vec::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 398 · prototype

```
Vec<_Tp,cn> & cv::Vec::operator =(const Vec<_Tp,cn> & rhs)
```

Явное объявление · строки 398–398

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-709228"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 401 · prototype

```
cv::Vec::Vec(const Matx<_Tp,cn,1> & a,const Matx<_Tp,cn,1> & b,Matx_AddOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709308)

<a id="sym-709229"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 402 · prototype

```
cv::Vec::Vec(const Matx<_Tp,cn,1> & a,const Matx<_Tp,cn,1> & b,Matx_SubOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709309)

<a id="sym-709230"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 403 · prototype

```
cv::Vec::Vec(const Matx<_Tp,cn,1> & a,_T2 alpha,Matx_ScaleOp)
```

[Разбор связанной реализации](symbols-0710.md#sym-709310)

<a id="sym-709231"></a>

## cv::VecCommaInitializer::VecCommaInitializer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 473 · prototype

```
cv::VecCommaInitializer::VecCommaInitializer(Vec<_Tp,m> * _vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-709232"></a>

## cv::VecCommaInitializer::operator ,

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 474 · prototype

```
VecCommaInitializer<_Tp,m> & cv::VecCommaInitializer::operator ,(T2 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-709233"></a>

## cv::VecCommaInitializer::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 475 · prototype

```
Vec<_Tp,m> cv::VecCommaInitializer::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709234"></a>

## cv::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 478 · prototype

```
Vec<_Tp,cn> cv::normalize(const Vec<_Tp,cn> & v)
```

[Разбор связанной реализации](symbols-0710.md#sym-709325)

<a id="sym-709235"></a>

## cv::internal::Matx_DetOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 490 · function

```
double cv::internal::Matx_DetOp::operator ()(const Matx<_Tp,m,m> & a) const
```

AST · строки 490–499

```
492 Объявляет — Matx<_Tp, m, m> temp = a;
493 Объявляет — double p = LU(temp.val, m*sizeof(_Tp), m, 0, 0, 0);
494 Если ( p == 0 )
495   Возвращает p
496 Цикл — for( int i = 0; i < m; i++ )
497   Обновляет p операцией *= с temp(i, i)
498 Возвращает p
```

<a id="sym-709236"></a>

## cv::internal::Matx_DetOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 504 · function

```
double cv::internal::Matx_DetOp::operator ()(const Matx<_Tp,1,1> & a) const
```

Возвращает результат a с аргументами 0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает a(0,0)
```

<a id="sym-709237"></a>

## cv::internal::Matx_DetOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 512 · function

```
double cv::internal::Matx_DetOp::operator ()(const Matx<_Tp,2,2> & a) const
```

AST · строки 512–515

```
514 Возвращает a(0,0)*a(1,1) - a(0,1)*a(1,0)
```

<a id="sym-709238"></a>

## cv::internal::Matx_DetOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 520 · function

```
double cv::internal::Matx_DetOp::operator ()(const Matx<_Tp,3,3> & a) const
```

AST · строки 520–525

```
522 Возвращает a(0,0)*(a(1,1)*a(2,2) - a(2,1)*a(1,2)) - a(0,1)*(a(1,0)*a(2,2) - a(2,0)*a(1,2)) + a(0,2)*(a(1,0)*a(2,1) - a(2,0)*a(1,1))
```

<a id="sym-709239"></a>

## cv::internal::conjugate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 528 · function

```
Vec<_Tp,2> cv::internal::conjugate(const Vec<_Tp,2> & v)
```

AST · строки 528–531

```
530 Возвращает Vec<_Tp, 2>(v[0], -v[1])
```

<a id="sym-709240"></a>

## cv::internal::conjugate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 533 · function

```
Vec<_Tp,4> cv::internal::conjugate(const Vec<_Tp,4> & v)
```

AST · строки 533–536

```
535 Возвращает Vec<_Tp, 4>(v[0], -v[1], -v[2], -v[3])
```

<a id="sym-709241"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 545 · function

```
cv::Matx::Matx()
```

AST · строки 545–548

```
547 Цикл — for(int i = 0; i < channels; i++)
547   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709242"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 551 · function

```
cv::Matx::Matx(_Tp v0)
```

AST · строки 551–555

```
553 Записывает в val[0] значение v0
554 Цикл — for(int i = 1; i < channels; i++)
554   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709243"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 558 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1)
```

AST · строки 558–563

```
560 Вызывает CV_StaticAssert(channels >= 2, "Matx should have at least 2 elements.")
561 Записывает в val[0] значение v0
561 Записывает в val[1] значение v1
562 Цикл — for(int i = 2; i < channels; i++)
562   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709244"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 566 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2)
```

AST · строки 566–571

```
568 Вызывает CV_StaticAssert(channels >= 3, "Matx should have at least 3 elements.")
569 Записывает в val[0] значение v0
569 Записывает в val[1] значение v1
569 Записывает в val[2] значение v2
570 Цикл — for(int i = 3; i < channels; i++)
570   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709245"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 574 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3)
```

AST · строки 574–579

```
576 Вызывает CV_StaticAssert(channels >= 4, "Matx should have at least 4 elements.")
577 Записывает в val[0] значение v0
577 Записывает в val[1] значение v1
577 Записывает в val[2] значение v2
577 Записывает в val[3] значение v3
578 Цикл — for(int i = 4; i < channels; i++)
578   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709246"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 582 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4)
```

AST · строки 582–587

```
584 Вызывает CV_StaticAssert(channels >= 5, "Matx should have at least 5 elements.")
585 Записывает в val[0] значение v0
585 Записывает в val[1] значение v1
585 Записывает в val[2] значение v2
585 Записывает в val[3] значение v3
585 Записывает в val[4] значение v4
586 Цикл — for(int i = 5; i < channels; i++)
586   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709247"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 590 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5)
```

AST · строки 590–596

```
592 Вызывает CV_StaticAssert(channels >= 6, "Matx should have at least 6 elements.")
593 Записывает в val[0] значение v0
593 Записывает в val[1] значение v1
593 Записывает в val[2] значение v2
593 Записывает в val[3] значение v3
594 Записывает в val[4] значение v4
594 Записывает в val[5] значение v5
595 Цикл — for(int i = 6; i < channels; i++)
595   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709248"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 599 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6)
```

AST · строки 599–605

```
601 Вызывает CV_StaticAssert(channels >= 7, "Matx should have at least 7 elements.")
602 Записывает в val[0] значение v0
602 Записывает в val[1] значение v1
602 Записывает в val[2] значение v2
602 Записывает в val[3] значение v3
603 Записывает в val[4] значение v4
603 Записывает в val[5] значение v5
603 Записывает в val[6] значение v6
604 Цикл — for(int i = 7; i < channels; i++)
604   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709249"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 608 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7)
```

AST · строки 608–614

```
610 Вызывает CV_StaticAssert(channels >= 8, "Matx should have at least 8 elements.")
611 Записывает в val[0] значение v0
611 Записывает в val[1] значение v1
611 Записывает в val[2] значение v2
611 Записывает в val[3] значение v3
612 Записывает в val[4] значение v4
612 Записывает в val[5] значение v5
612 Записывает в val[6] значение v6
612 Записывает в val[7] значение v7
613 Цикл — for(int i = 8; i < channels; i++)
613   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709250"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 617 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8)
```

AST · строки 617–624

```
619 Вызывает CV_StaticAssert(channels >= 9, "Matx should have at least 9 elements.")
620 Записывает в val[0] значение v0
620 Записывает в val[1] значение v1
620 Записывает в val[2] значение v2
620 Записывает в val[3] значение v3
621 Записывает в val[4] значение v4
621 Записывает в val[5] значение v5
621 Записывает в val[6] значение v6
621 Записывает в val[7] значение v7
622 Записывает в val[8] значение v8
623 Цикл — for(int i = 9; i < channels; i++)
623   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709251"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 627 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9)
```

AST · строки 627–634

```
629 Вызывает CV_StaticAssert(channels >= 10, "Matx should have at least 10 elements.")
630 Записывает в val[0] значение v0
630 Записывает в val[1] значение v1
630 Записывает в val[2] значение v2
630 Записывает в val[3] значение v3
631 Записывает в val[4] значение v4
631 Записывает в val[5] значение v5
631 Записывает в val[6] значение v6
631 Записывает в val[7] значение v7
632 Записывает в val[8] значение v8
632 Записывает в val[9] значение v9
633 Цикл — for(int i = 10; i < channels; i++)
633   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709252"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 638 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11)
```

AST · строки 638–645

```
640 Вызывает CV_StaticAssert(channels >= 12, "Matx should have at least 12 elements.")
641 Записывает в val[0] значение v0
641 Записывает в val[1] значение v1
641 Записывает в val[2] значение v2
641 Записывает в val[3] значение v3
642 Записывает в val[4] значение v4
642 Записывает в val[5] значение v5
642 Записывает в val[6] значение v6
642 Записывает в val[7] значение v7
643 Записывает в val[8] значение v8
643 Записывает в val[9] значение v9
643 Записывает в val[10] значение v10
643 Записывает в val[11] значение v11
644 Цикл — for(int i = 12; i < channels; i++)
644   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709253"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 648 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11,_Tp v12,_Tp v13)
```

AST · строки 648–656

```
650 Вызывает CV_StaticAssert(channels >= 14, "Matx should have at least 14 elements.")
651 Записывает в val[0] значение v0
651 Записывает в val[1] значение v1
651 Записывает в val[2] значение v2
651 Записывает в val[3] значение v3
652 Записывает в val[4] значение v4
652 Записывает в val[5] значение v5
652 Записывает в val[6] значение v6
652 Записывает в val[7] значение v7
653 Записывает в val[8] значение v8
653 Записывает в val[9] значение v9
653 Записывает в val[10] значение v10
653 Записывает в val[11] значение v11
654 Записывает в val[12] значение v12
654 Записывает в val[13] значение v13
655 Цикл — for (int i = 14; i < channels; i++)
655   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709254"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 660 · function

```
cv::Matx::Matx(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11,_Tp v12,_Tp v13,_Tp v14,_Tp v15)
```

AST · строки 660–668

```
662 Вызывает CV_StaticAssert(channels >= 16, "Matx should have at least 16 elements.")
663 Записывает в val[0] значение v0
663 Записывает в val[1] значение v1
663 Записывает в val[2] значение v2
663 Записывает в val[3] значение v3
664 Записывает в val[4] значение v4
664 Записывает в val[5] значение v5
664 Записывает в val[6] значение v6
664 Записывает в val[7] значение v7
665 Записывает в val[8] значение v8
665 Записывает в val[9] значение v9
665 Записывает в val[10] значение v10
665 Записывает в val[11] значение v11
666 Записывает в val[12] значение v12
666 Записывает в val[13] значение v13
666 Записывает в val[14] значение v14
666 Записывает в val[15] значение v15
667 Цикл — for(int i = 16; i < channels; i++)
667   Записывает в val[i] значение _Tp(0)
```

<a id="sym-709255"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 671 · function

```
cv::Matx::Matx(const _Tp * values)
```

AST · строки 671–674

```
673 Цикл — for( int i = 0; i < channels; i++ )
673   Записывает в val[i] значение values[i]
```

<a id="sym-709256"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 677 · function

```
cv::Matx::Matx(std::initializer_list<_Tp> list)
```

AST · строки 677–685

```
679 Вызывает CV_DbgAssert(list.size() == channels)
680 Объявляет — int i = 0;
681 Перебор — for(const auto& elem : list)
683   Записывает в val[i++] значение elem
```

<a id="sym-709257"></a>

## cv::Matx::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 688 · function

```
Matx<_Tp,m,n> cv::Matx::all(_Tp alpha)
```

AST · строки 688–693

```
690 Объявляет — Matx<_Tp, m, n> M;
691 Цикл — for( int i = 0; i < m*n; i++ )
691   Записывает в M.val[i] значение alpha
692 Возвращает M
```

<a id="sym-709258"></a>

## cv::Matx::zeros

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 696 · function

```
Matx<_Tp,m,n> cv::Matx::zeros()
```

Возвращает результат all с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает all(0)
```

<a id="sym-709259"></a>

## cv::Matx::ones

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 702 · function

```
Matx<_Tp,m,n> cv::Matx::ones()
```

Возвращает результат all с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает all(1)
```

<a id="sym-709260"></a>

## cv::Matx::eye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 708 · function

```
Matx<_Tp,m,n> cv::Matx::eye()
```

AST · строки 708–714

```
710 Объявляет — Matx<_Tp,m,n> M;
711 Цикл — for(int i = 0; i < shortdim; i++)
712   Записывает в M(i,i) значение 1
713 Возвращает M
```

<a id="sym-709261"></a>

## cv::Matx::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 717 · function

```
_Tp cv::Matx::dot(const Matx<_Tp,m,n> & M) const
```

AST · строки 717–722

```
719 Объявляет — _Tp s = 0;
720 Цикл — for( int i = 0; i < channels; i++ )
720   Обновляет s операцией += с val[i]*M.val[i]
721 Возвращает s
```

<a id="sym-709262"></a>

## cv::Matx::ddot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 725 · function

```
double cv::Matx::ddot(const Matx<_Tp,m,n> & M) const
```

AST · строки 725–730

```
727 Объявляет — double s = 0;
728 Цикл — for( int i = 0; i < channels; i++ )
728   Обновляет s операцией += с (double)val[i]*M.val[i]
729 Возвращает s
```

<a id="sym-709263"></a>

## cv::Matx::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 733 · function

```
Matx<_Tp,m,n> cv::Matx::diag(const typename Matx<_Tp,m,n>::diag_type & d)
```

AST · строки 733–739

```
735 Объявляет — Matx<_Tp,m,n> M;
736 Цикл — for(int i = 0; i < shortdim; i++)
737   Записывает в M(i,i) значение d(i, 0)
738 Возвращает M
```

<a id="sym-709264"></a>

## cv::Matx::operator Matx<T2,m,n>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 742 · function

```
cv::Matx::operator Matx<T2,m,n>() const
```

Границы Ctags · строки 742–747

```
744 Объявляет — Matx<T2, m, n> M;
745 Цикл — for( int i = 0; i < m*n; i++ )
745   Записывает в M.val[i] значение saturate_cast<T2>(val[i])
746 Возвращает M
```

<a id="sym-709265"></a>

## cv::Matx::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 750 · function

```
Matx<_Tp,m1,n1> cv::Matx::reshape() const
```

AST · строки 750–754

```
752 Вызывает CV_StaticAssert(m1*n1 == m*n, "Input and destnarion matrices must have the same number of elements")
753 Возвращает (const Matx<_Tp, m1, n1>&)*this
```

<a id="sym-709266"></a>

## cv::Matx::get_minor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 758 · function

```
Matx<_Tp,m1,n1> cv::Matx::get_minor(int base_row,int base_col) const
```

AST · строки 758–766

```
760 Вызывает CV_DbgAssert(0 <= base_row && base_row+m1 <= m && 0 <= base_col && base_col+n1 <= n)
761 Объявляет — Matx<_Tp, m1, n1> s;
762 Цикл — for( int di = 0; di < m1; di++ )
763   Цикл — for( int dj = 0; dj < n1; dj++ )
764     Записывает в s(di, dj) значение (*this)(base_row+di, base_col+dj)
765 Возвращает s
```

<a id="sym-709267"></a>

## cv::Matx::row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 769 · function

```
Matx<_Tp,1,n> cv::Matx::row(int i) const
```

AST · строки 769–773

```
771 Вызывает CV_DbgAssert((unsigned)i < (unsigned)m)
772 Возвращает Matx<_Tp, 1, n>(&val[i*n])
```

<a id="sym-709268"></a>

## cv::Matx::col

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 776 · function

```
Matx<_Tp,m,1> cv::Matx::col(int j) const
```

AST · строки 776–783

```
778 Вызывает CV_DbgAssert((unsigned)j < (unsigned)n)
779 Объявляет — Matx<_Tp, m, 1> v;
780 Цикл — for( int i = 0; i < m; i++ )
781   Записывает в v.val[i] значение val[i*n + j]
782 Возвращает v
```

<a id="sym-709269"></a>

## cv::Matx::diag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 786 · function

```
Matx<_Tp,m,n>::diag_type cv::Matx::diag() const
```

AST · строки 786–792

```
788 Объявляет — diag_type d;
789 Цикл — for( int i = 0; i < shortdim; i++ )
790   Записывает в d.val[i] значение val[i*n + i]
791 Возвращает d
```

<a id="sym-709270"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 795 · function

```
const _Tp & cv::Matx::operator ()(int row_idx,int col_idx) const
```

Границы Ctags · строки 795–799

```
797 Вызывает CV_DbgAssert( (unsigned)row_idx < (unsigned)m && (unsigned)col_idx < (unsigned)n )
798 Возвращает this->val[row_idx*n + col_idx]
```

<a id="sym-709271"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 802 · function

```
_Tp & cv::Matx::operator ()(int row_idx,int col_idx)
```

Границы Ctags · строки 802–806

```
804 Вызывает CV_DbgAssert( (unsigned)row_idx < (unsigned)m && (unsigned)col_idx < (unsigned)n )
805 Возвращает val[row_idx*n + col_idx]
```

<a id="sym-709272"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 809 · function

```
const _Tp & cv::Matx::operator ()(int i) const
```

Границы Ctags · строки 809–814

```
811 Вызывает CV_StaticAssert(m == 1 || n == 1, "Single index indexation requires matrix to be a column or a row")
812 Вызывает CV_DbgAssert( (unsigned)i < (unsigned)(m+n-1) )
813 Возвращает val[i]
```

<a id="sym-709273"></a>

## cv::Matx::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 817 · function

```
_Tp & cv::Matx::operator ()(int i)
```

Границы Ctags · строки 817–822

```
819 Вызывает CV_StaticAssert(m == 1 || n == 1, "Single index indexation requires matrix to be a column or a row")
820 Вызывает CV_DbgAssert( (unsigned)i < (unsigned)(m+n-1) )
821 Возвращает val[i]
```

<a id="sym-709274"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 825 · function

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_AddOp)
```

AST · строки 825–829

```
827 Цикл — for( int i = 0; i < channels; i++ )
828   Записывает в val[i] значение saturate_cast<_Tp>(a.val[i] + b.val[i])
```

<a id="sym-709275"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 832 · function

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_SubOp)
```

AST · строки 832–836

```
834 Цикл — for( int i = 0; i < channels; i++ )
835   Записывает в val[i] значение saturate_cast<_Tp>(a.val[i] - b.val[i])
```

<a id="sym-709276"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 839 · function

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,_T2 alpha,Matx_ScaleOp)
```

AST · строки 839–843

```
841 Цикл — for( int i = 0; i < channels; i++ )
842   Записывает в val[i] значение saturate_cast<_Tp>(a.val[i] * alpha)
```

<a id="sym-709277"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 846 · function

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_MulOp)
```

AST · строки 846–850

```
848 Цикл — for( int i = 0; i < channels; i++ )
849   Записывает в val[i] значение saturate_cast<_Tp>(a.val[i] * b.val[i])
```

<a id="sym-709278"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 853 · function

```
cv::Matx::Matx(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b,Matx_DivOp)
```

AST · строки 853–857

```
855 Цикл — for( int i = 0; i < channels; i++ )
856   Записывает в val[i] значение saturate_cast<_Tp>(a.val[i] / b.val[i])
```

<a id="sym-709279"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 860 · function

```
cv::Matx::Matx(const Matx<_Tp,m,l> & a,const Matx<_Tp,l,n> & b,Matx_MatMulOp)
```

AST · строки 860–870

```
862 Цикл — for( int i = 0; i < m; i++ )
863   Цикл — for( int j = 0; j < n; j++ )
865     Объявляет — _Tp s = 0;
866     Цикл — for( int k = 0; k < l; k++ )
867       Обновляет s операцией += с a(i, k) * b(k, j)
868     Записывает в val[i*n + j] значение s
```

<a id="sym-709280"></a>

## cv::Matx::Matx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 873 · function

```
cv::Matx::Matx(const Matx<_Tp,n,m> & a,Matx_TOp)
```

AST · строки 873–878

```
875 Цикл — for( int i = 0; i < m; i++ )
876   Цикл — for( int j = 0; j < n; j++ )
877     Записывает в val[i*n + j] значение a(j, i)
```

<a id="sym-709281"></a>

## cv::Matx::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 881 · function

```
Matx<_Tp,m,n> cv::Matx::mul(const Matx<_Tp,m,n> & a) const
```

AST · строки 881–884

```
883 Возвращает Matx<_Tp, m, n>(*this, a, Matx_MulOp())
```

<a id="sym-709282"></a>

## cv::Matx::div

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 887 · function

```
Matx<_Tp,m,n> cv::Matx::div(const Matx<_Tp,m,n> & a) const
```

AST · строки 887–890

```
889 Возвращает Matx<_Tp, m, n>(*this, a, Matx_DivOp())
```

<a id="sym-709283"></a>

## cv::Matx::t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 893 · function

```
Matx<_Tp,n,m> cv::Matx::t() const
```

AST · строки 893–896

```
895 Возвращает Matx<_Tp, n, m>(*this, Matx_TOp())
```

<a id="sym-709284"></a>

## cv::Matx::solve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 899 · function

```
Vec<_Tp,n> cv::Matx::solve(const Vec<_Tp,m> & rhs,int method) const
```

AST · строки 899–903

```
901 Объявляет — Matx<_Tp, n, 1> x = solve((const Matx<_Tp, m, 1>&)(rhs), method);
902 Возвращает (Vec<_Tp, n>&)(x)
```

<a id="sym-709285"></a>

## cv::determinant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 906 · function

```
double cv::determinant(const Matx<_Tp,m,m> & a)
```

AST · строки 906–909

```
908 Возвращает cv::internal::Matx_DetOp<_Tp, m>()(a)
```

<a id="sym-709286"></a>

## cv::trace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 912 · function

```
double cv::trace(const Matx<_Tp,m,n> & a)
```

AST · строки 912–918

```
914 Объявляет — _Tp s = 0;
915 Цикл — for( int i = 0; i < std::min(m, n); i++ )
916   Обновляет s операцией += с a(i,i)
917 Возвращает s
```

<a id="sym-709287"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 921 · function

```
double cv::norm(const Matx<_Tp,m,n> & M)
```

AST · строки 921–924

```
923 Возвращает std::sqrt(normL2Sqr<_Tp, double>(M.val, m*n))
```

<a id="sym-709288"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 927 · function

```
double cv::norm(const Matx<_Tp,m,n> & M,int normType)
```

AST · строки 927–940

```
929 Выбор ветви — switch(normType)
930   Ветка NORM_INF
931     Возвращает (double)normInf<_Tp, typename DataType<_Tp>::work_type>(M.val, m*n)
932   Ветка NORM_L1
933     Возвращает (double)normL1<_Tp, typename DataType<_Tp>::work_type>(M.val, m*n)
934   Ветка NORM_L2SQR
935     Возвращает (double)normL2Sqr<_Tp, typename DataType<_Tp>::work_type>(M.val, m*n)
936   Ветка default
937   Ветка NORM_L2
938     Возвращает std::sqrt((double)normL2Sqr<_Tp, typename DataType<_Tp>::work_type>(M.val, m*n))
```

<a id="sym-709289"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 947 · function

```
MatxCommaInitializer<_Tp,m,n> cv::operator <<(const Matx<_Tp,m,n> & mtx,_T2 val)
```

AST · строки 947–951

```
949 Объявляет — MatxCommaInitializer<_Tp, m, n> commaInitializer((Matx<_Tp, m, n>*)&mtx);
950 Возвращает (commaInitializer, val)
```

<a id="sym-709290"></a>

## cv::MatxCommaInitializer::MatxCommaInitializer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 954 · function

```
cv::MatxCommaInitializer::MatxCommaInitializer(Matx<_Tp,m,n> * _mtx)
```

AST · строки 954–956

```
955 Инициализирует — : dst(_mtx), idx(0)
956 Пустое тело функции.
```

<a id="sym-709291"></a>

## cv::MatxCommaInitializer::operator ,

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 959 · function

```
MatxCommaInitializer<_Tp,m,n> & cv::MatxCommaInitializer::operator ,(_T2 value)
```

Границы Ctags · строки 959–964

```
961 Вызывает CV_DbgAssert( idx < m*n )
962 Записывает в dst->val[idx++] значение saturate_cast<_Tp>(value)
963 Возвращает *this
```

<a id="sym-709292"></a>

## cv::MatxCommaInitializer::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 967 · function

```
Matx<_Tp,m,n> cv::MatxCommaInitializer::operator *() const
```

AST · строки 967–971

```
969 Вызывает CV_DbgAssert( idx == n*m )
970 Возвращает *dst
```

<a id="sym-709293"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 978 · function

```
cv::Vec::Vec()
```

AST · строки 978–978

```
978 Пустое тело функции.
```

<a id="sym-709294"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 981 · function

```
cv::Vec::Vec(_Tp v0)
```

AST · строки 981–982

```
982 Инициализирует — : Matx<_Tp, cn, 1>(v0)
982 Пустое тело функции.
```

<a id="sym-709295"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 985 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1)
```

AST · строки 985–986

```
986 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1)
986 Пустое тело функции.
```

<a id="sym-709296"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 989 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2)
```

AST · строки 989–990

```
990 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2)
990 Пустое тело функции.
```

<a id="sym-709297"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 993 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3)
```

AST · строки 993–994

```
994 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3)
994 Пустое тело функции.
```

<a id="sym-709298"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 997 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4)
```

AST · строки 997–998

```
998 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4)
998 Пустое тело функции.
```

<a id="sym-709299"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1001 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5)
```

AST · строки 1001–1002

```
1002 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4, v5)
1002 Пустое тело функции.
```

<a id="sym-709300"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1005 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6)
```

AST · строки 1005–1006

```
1006 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4, v5, v6)
1006 Пустое тело функции.
```

<a id="sym-709301"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1009 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7)
```

AST · строки 1009–1010

```
1010 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4, v5, v6, v7)
1010 Пустое тело функции.
```

<a id="sym-709302"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1013 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8)
```

AST · строки 1013–1014

```
1014 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4, v5, v6, v7, v8)
1014 Пустое тело функции.
```

<a id="sym-709303"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1017 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9)
```

AST · строки 1017–1018

```
1018 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9)
1018 Пустое тело функции.
```

<a id="sym-709304"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1021 · function

```
cv::Vec::Vec(_Tp v0,_Tp v1,_Tp v2,_Tp v3,_Tp v4,_Tp v5,_Tp v6,_Tp v7,_Tp v8,_Tp v9,_Tp v10,_Tp v11,_Tp v12,_Tp v13)
```

AST · строки 1021–1022

```
1022 Инициализирует — : Matx<_Tp, cn, 1>(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13)
1022 Пустое тело функции.
```

<a id="sym-709305"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1025 · function

```
cv::Vec::Vec(const _Tp * values)
```

AST · строки 1025–1026

```
1026 Инициализирует — : Matx<_Tp, cn, 1>(values)
1026 Пустое тело функции.
```

<a id="sym-709306"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1029 · function

```
cv::Vec::Vec(std::initializer_list<_Tp> list)
```

AST · строки 1029–1030

```
1030 Инициализирует — : Matx<_Tp, cn, 1>(list)
1030 Пустое тело функции.
```

<a id="sym-709307"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1033 · function

```
cv::Vec::Vec(const Vec<_Tp,cn> & m)
```

AST · строки 1033–1034

```
1034 Инициализирует — : Matx<_Tp, cn, 1>(m.val)
1034 Пустое тело функции.
```

<a id="sym-709308"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1037 · function

```
cv::Vec::Vec(const Matx<_Tp,cn,1> & a,const Matx<_Tp,cn,1> & b,Matx_AddOp op)
```

AST · строки 1037–1038

```
1038 Инициализирует — : Matx<_Tp, cn, 1>(a, b, op)
1038 Пустое тело функции.
```

<a id="sym-709309"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1041 · function

```
cv::Vec::Vec(const Matx<_Tp,cn,1> & a,const Matx<_Tp,cn,1> & b,Matx_SubOp op)
```

AST · строки 1041–1042

```
1042 Инициализирует — : Matx<_Tp, cn, 1>(a, b, op)
1042 Пустое тело функции.
```

<a id="sym-709310"></a>

## cv::Vec::Vec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1045 · function

```
cv::Vec::Vec(const Matx<_Tp,cn,1> & a,_T2 alpha,Matx_ScaleOp op)
```

AST · строки 1045–1046

```
1046 Инициализирует — : Matx<_Tp, cn, 1>(a, alpha, op)
1046 Пустое тело функции.
```

<a id="sym-709311"></a>

## cv::Vec::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1049 · function

```
Vec<_Tp,cn> cv::Vec::all(_Tp alpha)
```

AST · строки 1049–1054

```
1051 Объявляет — Vec v;
1052 Цикл — for( int i = 0; i < cn; i++ )
1052   Записывает в v.val[i] значение alpha
1053 Возвращает v
```

<a id="sym-709312"></a>

## cv::Vec::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1057 · function

```
Vec<_Tp,cn> cv::Vec::mul(const Vec<_Tp,cn> & v) const
```

AST · строки 1057–1062

```
1059 Объявляет — Vec<_Tp, cn> w;
1060 Цикл — for( int i = 0; i < cn; i++ )
1060   Записывает в w.val[i] значение saturate_cast<_Tp>(this->val[i]*v.val[i])
1061 Возвращает w
```

<a id="sym-709313"></a>

## cv::Vec::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1065 · function

```
Vec<float,2> cv::Vec::conj() const
```

Возвращает результат cv::internal::conjugate с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1068

```
1067 Возвращает cv::internal::conjugate(*this)
```

<a id="sym-709314"></a>

## cv::Vec::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1071 · function

```
Vec<double,2> cv::Vec::conj() const
```

Возвращает результат cv::internal::conjugate с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1074

```
1073 Возвращает cv::internal::conjugate(*this)
```

<a id="sym-709315"></a>

## cv::Vec::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1077 · function

```
Vec<float,4> cv::Vec::conj() const
```

Возвращает результат cv::internal::conjugate с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает cv::internal::conjugate(*this)
```

<a id="sym-709316"></a>

## cv::Vec::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1083 · function

```
Vec<double,4> cv::Vec::conj() const
```

Возвращает результат cv::internal::conjugate с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1086

```
1085 Возвращает cv::internal::conjugate(*this)
```

<a id="sym-709317"></a>

## cv::Vec::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1089 · function

```
Vec<_Tp,cn> cv::Vec::cross(const Vec<_Tp,cn> &) const
```

AST · строки 1089–1093

```
1091 Вызывает CV_StaticAssert(cn == 3, "for arbitrary-size vector there is no cross-product defined")
1092 Возвращает Vec<_Tp, cn>()
```

<a id="sym-709318"></a>

## cv::Vec::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1096 · function

```
Vec<float,3> cv::Vec::cross(const Vec<float,3> & v) const
```

AST · строки 1096–1101

```
1098 Возвращает Vec<float,3>(this->val[1]*v.val[2] - this->val[2]*v.val[1], this->val[2]*v.val[0] - this->val[0]*v.val[2], this->val[0]*v.val[1] - this->val[1]*v.val[0])
```

<a id="sym-709319"></a>

## cv::Vec::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1104 · function

```
Vec<double,3> cv::Vec::cross(const Vec<double,3> & v) const
```

AST · строки 1104–1109

```
1106 Возвращает Vec<double,3>(this->val[1]*v.val[2] - this->val[2]*v.val[1], this->val[2]*v.val[0] - this->val[0]*v.val[2], this->val[0]*v.val[1] - this->val[1]*v.val[0])
```

<a id="sym-709320"></a>

## cv::Vec::operator Vec<T2,cn>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1112 · function

```
cv::Vec::operator Vec<T2,cn>() const
```

Границы Ctags · строки 1112–1117

```
1114 Объявляет — Vec<T2, cn> v;
1115 Цикл — for( int i = 0; i < cn; i++ )
1115   Записывает в v.val[i] значение saturate_cast<T2>(this->val[i])
1116 Возвращает v
```

<a id="sym-709321"></a>

## cv::Vec::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1120 · function

```
const _Tp & cv::Vec::operator [](int i) const
```

Границы Ctags · строки 1120–1124

```
1122 Вызывает CV_DbgAssert( (unsigned)i < (unsigned)cn )
1123 Возвращает this->val[i]
```

<a id="sym-709322"></a>

## cv::Vec::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1127 · function

```
_Tp & cv::Vec::operator [](int i)
```

Границы Ctags · строки 1127–1131

```
1129 Вызывает CV_DbgAssert( (unsigned)i < (unsigned)cn )
1130 Возвращает this->val[i]
```

<a id="sym-709323"></a>

## cv::Vec::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1134 · function

```
const _Tp & cv::Vec::operator ()(int i) const
```

Границы Ctags · строки 1134–1138

```
1136 Вызывает CV_DbgAssert( (unsigned)i < (unsigned)cn )
1137 Возвращает this->val[i]
```

<a id="sym-709324"></a>

## cv::Vec::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1141 · function

```
_Tp & cv::Vec::operator ()(int i)
```

Границы Ctags · строки 1141–1145

```
1143 Вызывает CV_DbgAssert( (unsigned)i < (unsigned)cn )
1144 Возвращает this->val[i]
```

<a id="sym-709325"></a>

## cv::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1148 · function

```
Vec<_Tp,cn> cv::normalize(const Vec<_Tp,cn> & v)
```

AST · строки 1148–1152

```
1150 Объявляет — double nv = norm(v);
1151 Возвращает v * (nv ? 1./nv : 0.)
```

<a id="sym-709326"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1160 · function

```
VecCommaInitializer<_Tp,cn> cv::operator <<(const Vec<_Tp,cn> & vec,_T2 val)
```

AST · строки 1160–1164

```
1162 Объявляет — VecCommaInitializer<_Tp, cn> commaInitializer((Vec<_Tp, cn>*)&vec);
1163 Возвращает (commaInitializer, val)
```

<a id="sym-709327"></a>

## cv::VecCommaInitializer::VecCommaInitializer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1167 · function

```
cv::VecCommaInitializer::VecCommaInitializer(Vec<_Tp,cn> * _vec)
```

AST · строки 1167–1169

```
1168 Инициализирует — : MatxCommaInitializer<_Tp, cn, 1>(_vec)
1169 Пустое тело функции.
```

<a id="sym-709328"></a>

## cv::VecCommaInitializer::operator ,

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1172 · function

```
VecCommaInitializer<_Tp,cn> & cv::VecCommaInitializer::operator ,(_T2 value)
```

Границы Ctags · строки 1172–1177

```
1174 Вызывает CV_DbgAssert( this->idx < cn )
1175 Записывает в this->dst->val[this->idx++] значение saturate_cast<_Tp>(value)
1176 Возвращает *this
```

<a id="sym-709329"></a>

## cv::VecCommaInitializer::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1180 · function

```
Vec<_Tp,cn> cv::VecCommaInitializer::operator *() const
```

AST · строки 1180–1184

```
1182 Вызывает CV_DbgAssert( this->idx == cn )
1183 Возвращает *this->dst
```

<a id="sym-709330"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1194 · function

```
Matx<_Tp1,m,n> & cv::operator +=(Matx<_Tp1,m,n> & a,const Matx<_Tp2,m,n> & b)
```

Границы Ctags · строки 1194–1199

```
1196 Цикл — for( int i = 0; i < m*n; i++ )
1197   Записывает в a.val[i] значение saturate_cast<_Tp1>(a.val[i] + b.val[i])
1198 Возвращает a
```

<a id="sym-709331"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1202 · function

```
Matx<_Tp1,m,n> & cv::operator -=(Matx<_Tp1,m,n> & a,const Matx<_Tp2,m,n> & b)
```

Границы Ctags · строки 1202–1207

```
1204 Цикл — for( int i = 0; i < m*n; i++ )
1205   Записывает в a.val[i] значение saturate_cast<_Tp1>(a.val[i] - b.val[i])
1206 Возвращает a
```

<a id="sym-709332"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1210 · function

```
Matx<_Tp,m,n> cv::operator +(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b)
```

AST · строки 1210–1213

```
1212 Возвращает Matx<_Tp, m, n>(a, b, Matx_AddOp())
```

<a id="sym-709333"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1216 · function

```
Matx<_Tp,m,n> cv::operator -(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b)
```

AST · строки 1216–1219

```
1218 Возвращает Matx<_Tp, m, n>(a, b, Matx_SubOp())
```

<a id="sym-709334"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1222 · function

```
Matx<_Tp,m,n> & cv::operator *=(Matx<_Tp,m,n> & a,int alpha)
```

Границы Ctags · строки 1222–1227

```
1224 Цикл — for( int i = 0; i < m*n; i++ )
1225   Записывает в a.val[i] значение saturate_cast<_Tp>(a.val[i] * alpha)
1226 Возвращает a
```

<a id="sym-709335"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1230 · function

```
Matx<_Tp,m,n> & cv::operator *=(Matx<_Tp,m,n> & a,float alpha)
```

Границы Ctags · строки 1230–1235

```
1232 Цикл — for( int i = 0; i < m*n; i++ )
1233   Записывает в a.val[i] значение saturate_cast<_Tp>(a.val[i] * alpha)
1234 Возвращает a
```

<a id="sym-709336"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1238 · function

```
Matx<_Tp,m,n> & cv::operator *=(Matx<_Tp,m,n> & a,double alpha)
```

Границы Ctags · строки 1238–1243

```
1240 Цикл — for( int i = 0; i < m*n; i++ )
1241   Записывает в a.val[i] значение saturate_cast<_Tp>(a.val[i] * alpha)
1242 Возвращает a
```

<a id="sym-709337"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1246 · function

```
Matx<_Tp,m,n> cv::operator *(const Matx<_Tp,m,n> & a,int alpha)
```

AST · строки 1246–1249

```
1248 Возвращает Matx<_Tp, m, n>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709338"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1252 · function

```
Matx<_Tp,m,n> cv::operator *(const Matx<_Tp,m,n> & a,float alpha)
```

AST · строки 1252–1255

```
1254 Возвращает Matx<_Tp, m, n>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709339"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1258 · function

```
Matx<_Tp,m,n> cv::operator *(const Matx<_Tp,m,n> & a,double alpha)
```

AST · строки 1258–1261

```
1260 Возвращает Matx<_Tp, m, n>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709340"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1264 · function

```
Matx<_Tp,m,n> cv::operator *(int alpha,const Matx<_Tp,m,n> & a)
```

AST · строки 1264–1267

```
1266 Возвращает Matx<_Tp, m, n>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709341"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1270 · function

```
Matx<_Tp,m,n> cv::operator *(float alpha,const Matx<_Tp,m,n> & a)
```

AST · строки 1270–1273

```
1272 Возвращает Matx<_Tp, m, n>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709342"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1276 · function

```
Matx<_Tp,m,n> cv::operator *(double alpha,const Matx<_Tp,m,n> & a)
```

AST · строки 1276–1279

```
1278 Возвращает Matx<_Tp, m, n>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709343"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1282 · function

```
Matx<_Tp,m,n> & cv::operator /=(Matx<_Tp,m,n> & a,float alpha)
```

Границы Ctags · строки 1282–1287

```
1284 Цикл — for( int i = 0; i < m*n; i++ )
1285   Записывает в a.val[i] значение a.val[i] / alpha
1286 Возвращает a
```

<a id="sym-709344"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1290 · function

```
Matx<_Tp,m,n> & cv::operator /=(Matx<_Tp,m,n> & a,double alpha)
```

Границы Ctags · строки 1290–1295

```
1292 Цикл — for( int i = 0; i < m*n; i++ )
1293   Записывает в a.val[i] значение a.val[i] / alpha
1294 Возвращает a
```

<a id="sym-709345"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1298 · function

```
Matx<_Tp,m,n> cv::operator /(const Matx<_Tp,m,n> & a,float alpha)
```

AST · строки 1298–1301

```
1300 Возвращает Matx<_Tp, m, n>(a, 1.f/alpha, Matx_ScaleOp())
```

<a id="sym-709346"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1304 · function

```
Matx<_Tp,m,n> cv::operator /(const Matx<_Tp,m,n> & a,double alpha)
```

AST · строки 1304–1307

```
1306 Возвращает Matx<_Tp, m, n>(a, 1./alpha, Matx_ScaleOp())
```

<a id="sym-709347"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1310 · function

```
Matx<_Tp,m,n> cv::operator -(const Matx<_Tp,m,n> & a)
```

AST · строки 1310–1313

```
1312 Возвращает Matx<_Tp, m, n>(a, -1, Matx_ScaleOp())
```

<a id="sym-709348"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1316 · function

```
Matx<_Tp,m,n> cv::operator *(const Matx<_Tp,m,l> & a,const Matx<_Tp,l,n> & b)
```

AST · строки 1316–1319

```
1318 Возвращает Matx<_Tp, m, n>(a, b, Matx_MatMulOp())
```

<a id="sym-709349"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1322 · function

```
Vec<_Tp,m> cv::operator *(const Matx<_Tp,m,n> & a,const Vec<_Tp,n> & b)
```

AST · строки 1322–1326

```
1324 Объявляет — Matx<_Tp, m, 1> c(a, b, Matx_MatMulOp());
1325 Возвращает (const Vec<_Tp, m>&)(c)
```

<a id="sym-709350"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1329 · function

```
bool cv::operator ==(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b)
```

AST · строки 1329–1334

```
1331 Цикл — for( int i = 0; i < m*n; i++ )
1332   Если ( a.val[i] != b.val[i] )
1332     Возвращает false
1333 Возвращает true
```

<a id="sym-709351"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1337 · function

```
bool cv::operator !=(const Matx<_Tp,m,n> & a,const Matx<_Tp,m,n> & b)
```

AST · строки 1337–1340

```
1339 Возвращает !(a == b)
```

<a id="sym-709352"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1350 · function

```
Vec<_Tp1,cn> & cv::operator +=(Vec<_Tp1,cn> & a,const Vec<_Tp2,cn> & b)
```

Границы Ctags · строки 1350–1355

```
1352 Цикл — for( int i = 0; i < cn; i++ )
1353   Записывает в a.val[i] значение saturate_cast<_Tp1>(a.val[i] + b.val[i])
1354 Возвращает a
```

<a id="sym-709353"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1358 · function

```
Vec<_Tp1,cn> & cv::operator -=(Vec<_Tp1,cn> & a,const Vec<_Tp2,cn> & b)
```

Границы Ctags · строки 1358–1363

```
1360 Цикл — for( int i = 0; i < cn; i++ )
1361   Записывает в a.val[i] значение saturate_cast<_Tp1>(a.val[i] - b.val[i])
1362 Возвращает a
```

<a id="sym-709354"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1366 · function

```
Vec<_Tp,cn> cv::operator +(const Vec<_Tp,cn> & a,const Vec<_Tp,cn> & b)
```

AST · строки 1366–1369

```
1368 Возвращает Vec<_Tp, cn>(a, b, Matx_AddOp())
```

<a id="sym-709355"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1372 · function

```
Vec<_Tp,cn> cv::operator -(const Vec<_Tp,cn> & a,const Vec<_Tp,cn> & b)
```

AST · строки 1372–1375

```
1374 Возвращает Vec<_Tp, cn>(a, b, Matx_SubOp())
```

<a id="sym-709356"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1378 · function

```
Vec<_Tp,cn> & cv::operator *=(Vec<_Tp,cn> & a,int alpha)
```

Границы Ctags · строки 1378–1383

```
1380 Цикл — for( int i = 0; i < cn; i++ )
1381   Записывает в a[i] значение saturate_cast<_Tp>(a[i]*alpha)
1382 Возвращает a
```

<a id="sym-709357"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1386 · function

```
Vec<_Tp,cn> & cv::operator *=(Vec<_Tp,cn> & a,float alpha)
```

Границы Ctags · строки 1386–1391

```
1388 Цикл — for( int i = 0; i < cn; i++ )
1389   Записывает в a[i] значение saturate_cast<_Tp>(a[i]*alpha)
1390 Возвращает a
```

<a id="sym-709358"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1394 · function

```
Vec<_Tp,cn> & cv::operator *=(Vec<_Tp,cn> & a,double alpha)
```

Границы Ctags · строки 1394–1399

```
1396 Цикл — for( int i = 0; i < cn; i++ )
1397   Записывает в a[i] значение saturate_cast<_Tp>(a[i]*alpha)
1398 Возвращает a
```

<a id="sym-709359"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1402 · function

```
Vec<_Tp,cn> & cv::operator /=(Vec<_Tp,cn> & a,int alpha)
```

Границы Ctags · строки 1402–1408

```
1404 Объявляет — double ialpha = 1./alpha;
1405 Цикл — for( int i = 0; i < cn; i++ )
1406   Записывает в a[i] значение saturate_cast<_Tp>(a[i]*ialpha)
1407 Возвращает a
```

<a id="sym-709360"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1411 · function

```
Vec<_Tp,cn> & cv::operator /=(Vec<_Tp,cn> & a,float alpha)
```

Границы Ctags · строки 1411–1417

```
1413 Объявляет — float ialpha = 1.f/alpha;
1414 Цикл — for( int i = 0; i < cn; i++ )
1415   Записывает в a[i] значение saturate_cast<_Tp>(a[i]*ialpha)
1416 Возвращает a
```

<a id="sym-709361"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1420 · function

```
Vec<_Tp,cn> & cv::operator /=(Vec<_Tp,cn> & a,double alpha)
```

Границы Ctags · строки 1420–1426

```
1422 Объявляет — double ialpha = 1./alpha;
1423 Цикл — for( int i = 0; i < cn; i++ )
1424   Записывает в a[i] значение saturate_cast<_Tp>(a[i]*ialpha)
1425 Возвращает a
```

<a id="sym-709362"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1429 · function

```
Vec<_Tp,cn> cv::operator *(const Vec<_Tp,cn> & a,int alpha)
```

AST · строки 1429–1432

```
1431 Возвращает Vec<_Tp, cn>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709363"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1435 · function

```
Vec<_Tp,cn> cv::operator *(int alpha,const Vec<_Tp,cn> & a)
```

AST · строки 1435–1438

```
1437 Возвращает Vec<_Tp, cn>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709364"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1441 · function

```
Vec<_Tp,cn> cv::operator *(const Vec<_Tp,cn> & a,float alpha)
```

AST · строки 1441–1444

```
1443 Возвращает Vec<_Tp, cn>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709365"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1447 · function

```
Vec<_Tp,cn> cv::operator *(float alpha,const Vec<_Tp,cn> & a)
```

AST · строки 1447–1450

```
1449 Возвращает Vec<_Tp, cn>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709366"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1453 · function

```
Vec<_Tp,cn> cv::operator *(const Vec<_Tp,cn> & a,double alpha)
```

AST · строки 1453–1456

```
1455 Возвращает Vec<_Tp, cn>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709367"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1459 · function

```
Vec<_Tp,cn> cv::operator *(double alpha,const Vec<_Tp,cn> & a)
```

AST · строки 1459–1462

```
1461 Возвращает Vec<_Tp, cn>(a, alpha, Matx_ScaleOp())
```

<a id="sym-709368"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1465 · function

```
Vec<_Tp,cn> cv::operator /(const Vec<_Tp,cn> & a,int alpha)
```

AST · строки 1465–1468

```
1467 Возвращает Vec<_Tp, cn>(a, 1./alpha, Matx_ScaleOp())
```

<a id="sym-709369"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1471 · function

```
Vec<_Tp,cn> cv::operator /(const Vec<_Tp,cn> & a,float alpha)
```

AST · строки 1471–1474

```
1473 Возвращает Vec<_Tp, cn>(a, 1.f/alpha, Matx_ScaleOp())
```

<a id="sym-709370"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1477 · function

```
Vec<_Tp,cn> cv::operator /(const Vec<_Tp,cn> & a,double alpha)
```

AST · строки 1477–1480

```
1479 Возвращает Vec<_Tp, cn>(a, 1./alpha, Matx_ScaleOp())
```

<a id="sym-709371"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1483 · function

```
Vec<_Tp,cn> cv::operator -(const Vec<_Tp,cn> & a)
```

AST · строки 1483–1488

```
1485 Объявляет — Vec<_Tp,cn> t;
1486 Цикл — for( int i = 0; i < cn; i++ )
1486   Записывает в t.val[i] значение saturate_cast<_Tp>(-a.val[i])
1487 Возвращает t
```

<a id="sym-709372"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1490 · function

```
Vec<_Tp,4> cv::operator *(const Vec<_Tp,4> & v1,const Vec<_Tp,4> & v2)
```

AST · строки 1490–1496

```
1492 Возвращает Vec<_Tp, 4>(saturate_cast<_Tp>(v1[0]*v2[0] - v1[1]*v2[1] - v1[2]*v2[2] - v1[3]*v2[3]), saturate_cast<_Tp>(v1[0]*v2[1] + v1[1]*v2[0] + v1[2]*v2[3] - v1[3]*v2[2]), saturate_cast<_Tp>(v1[0]*v2[2] - v1[1]*v2[3] + v1[2]*v2[0] + v1[3]*v2[1]), saturate_cast<_Tp>(v1[0]*v2[3] + v1[1]*v2[2] - v1[2]*v2[1] + v1[3]*v2[0]))
```

<a id="sym-709373"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/matx.hpp, строка 1498 · function

```
Vec<_Tp,4> & cv::operator *=(Vec<_Tp,4> & v1,const Vec<_Tp,4> & v2)
```

Границы Ctags · строки 1498–1502

```
1500 Записывает в v1 значение v1 * v2
1501 Возвращает v1
```

<a id="sym-709374"></a>

## cv_vrnd_s32_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 52 · function

```
int32x2_t cv_vrnd_s32_f32(float32x2_t v)
```

AST · строки 52–59

```
54 Объявляет — static int32x2_t v_sign = vdup_n_s32(1 << 31), v_05 = vreinterpret_s32_f32(vdup_n_f32(0.5f));
57 Объявляет — int32x2_t v_addition = vorr_s32(v_05, vand_s32(v_sign, vreinterpret_s32_f32(v)));
58 Возвращает vcvt_s32_f32(vadd_f32(v, vreinterpret_f32_s32(v_addition)))
```

<a id="sym-709375"></a>

## cv_vrndq_s32_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 61 · function

```
int32x4_t cv_vrndq_s32_f32(float32x4_t v)
```

AST · строки 61–68

```
63 Объявляет — static int32x4_t v_sign = vdupq_n_s32(1 << 31), v_05 = vreinterpretq_s32_f32(vdupq_n_f32(0.5f));
66 Объявляет — int32x4_t v_addition = vorrq_s32(v_05, vandq_s32(v_sign, vreinterpretq_s32_f32(v)));
67 Возвращает vcvtq_s32_f32(vaddq_f32(v, vreinterpretq_f32_s32(v_addition)))
```

<a id="sym-709376"></a>

## cv_vrnd_u32_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 70 · function

```
uint32x2_t cv_vrnd_u32_f32(float32x2_t v)
```

AST · строки 70–74

```
72 Объявляет — static float32x2_t v_05 = vdup_n_f32(0.5f);
73 Возвращает vcvt_u32_f32(vadd_f32(v, v_05))
```

<a id="sym-709377"></a>

## cv_vrndq_u32_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 76 · function

```
uint32x4_t cv_vrndq_u32_f32(float32x4_t v)
```

AST · строки 76–80

```
78 Объявляет — static float32x4_t v_05 = vdupq_n_f32(0.5f);
79 Возвращает vcvtq_u32_f32(vaddq_f32(v, v_05))
```

<a id="sym-709378"></a>

## cv_vrecpq_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 82 · function

```
float32x4_t cv_vrecpq_f32(float32x4_t val)
```

AST · строки 82–88

```
84 Объявляет — float32x4_t reciprocal = vrecpeq_f32(val);
85 Записывает в reciprocal значение vmulq_f32(vrecpsq_f32(val, reciprocal), reciprocal)
86 Записывает в reciprocal значение vmulq_f32(vrecpsq_f32(val, reciprocal), reciprocal)
87 Возвращает reciprocal
```

<a id="sym-709379"></a>

## cv_vrecp_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 90 · function

```
float32x2_t cv_vrecp_f32(float32x2_t val)
```

AST · строки 90–96

```
92 Объявляет — float32x2_t reciprocal = vrecpe_f32(val);
93 Записывает в reciprocal значение vmul_f32(vrecps_f32(val, reciprocal), reciprocal)
94 Записывает в reciprocal значение vmul_f32(vrecps_f32(val, reciprocal), reciprocal)
95 Возвращает reciprocal
```

<a id="sym-709380"></a>

## cv_vrsqrtq_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 98 · function

```
float32x4_t cv_vrsqrtq_f32(float32x4_t val)
```

AST · строки 98–104

```
100 Объявляет — float32x4_t e = vrsqrteq_f32(val);
101 Записывает в e значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(e, e), val), e)
102 Записывает в e значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(e, e), val), e)
103 Возвращает e
```

<a id="sym-709381"></a>

## cv_vrsqrt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 106 · function

```
float32x2_t cv_vrsqrt_f32(float32x2_t val)
```

AST · строки 106–112

```
108 Объявляет — float32x2_t e = vrsqrte_f32(val);
109 Записывает в e значение vmul_f32(vrsqrts_f32(vmul_f32(e, e), val), e)
110 Записывает в e значение vmul_f32(vrsqrts_f32(vmul_f32(e, e), val), e)
111 Возвращает e
```

<a id="sym-709382"></a>

## cv_vsqrtq_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 114 · function

```
float32x4_t cv_vsqrtq_f32(float32x4_t val)
```

AST · строки 114–117

```
116 Возвращает cv_vrecpq_f32(cv_vrsqrtq_f32(val))
```

<a id="sym-709383"></a>

## cv_vsqrt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/neon_utils.hpp, строка 119 · function

```
float32x2_t cv_vsqrt_f32(float32x2_t val)
```

AST · строки 119–122

```
121 Возвращает cv_vrecp_f32(cv_vrsqrt_f32(val))
```

<a id="sym-709384"></a>

## cv::ocl::haveOpenCL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 54 · prototype

```
CV_EXPORTS_W bool cv::ocl::haveOpenCL()
```

Реализация для этой записи пока не установлена.

<a id="sym-709385"></a>

## cv::ocl::useOpenCL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 55 · prototype

```
CV_EXPORTS_W bool cv::ocl::useOpenCL()
```

Реализация для этой записи пока не установлена.

<a id="sym-709386"></a>

## cv::ocl::haveAmdBlas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 56 · prototype

```
CV_EXPORTS_W bool cv::ocl::haveAmdBlas()
```

Реализация для этой записи пока не установлена.

<a id="sym-709387"></a>

## cv::ocl::haveAmdFft

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 57 · prototype

```
CV_EXPORTS_W bool cv::ocl::haveAmdFft()
```

Реализация для этой записи пока не установлена.

<a id="sym-709388"></a>

## cv::ocl::setUseOpenCL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 58 · prototype

```
CV_EXPORTS_W void cv::ocl::setUseOpenCL(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-709389"></a>

## cv::ocl::finish

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 59 · prototype

```
CV_EXPORTS_W void cv::ocl::finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-709390"></a>

## cv::ocl::haveSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 61 · prototype

```
CV_EXPORTS bool cv::ocl::haveSVM()
```

Реализация для этой записи пока не установлена.

<a id="sym-709391"></a>

## cv::ocl::Device::Device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 75 · prototype

```
CV_WRAP cv::ocl::Device::Device()
```

Реализация для этой записи пока не установлена.

<a id="sym-709392"></a>

## cv::ocl::Device::Device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 76 · prototype

```
cv::ocl::Device::Device(void * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-709393"></a>

## cv::ocl::Device::Device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 77 · prototype

```
cv::ocl::Device::Device(const Device & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-709394"></a>

## cv::ocl::Device::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 78 · prototype

```
Device & cv::ocl::Device::operator =(const Device & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-709395"></a>

## cv::ocl::Device::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 80 · prototype

```
Device & cv::ocl::Device::operator =(Device && d)
```

Реализация для этой записи пока не установлена.

<a id="sym-709396"></a>

## cv::ocl::Device::~Device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 81 · prototype

```
CV_WRAP cv::ocl::Device::~Device()
```

Реализация для этой записи пока не установлена.

<a id="sym-709397"></a>

## cv::ocl::Device::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 83 · prototype

```
void cv::ocl::Device::set(void * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-709398"></a>

## cv::ocl::Device::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 96 · prototype

```
CV_WRAP String cv::ocl::Device::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709399"></a>

## cv::ocl::Device::extensions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 97 · prototype

```
CV_WRAP String cv::ocl::Device::extensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709400"></a>

## cv::ocl::Device::isExtensionSupported

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 98 · prototype

```
CV_WRAP bool cv::ocl::Device::isExtensionSupported(const String & extensionName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-709401"></a>

## cv::ocl::Device::version

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 99 · prototype

```
CV_WRAP String cv::ocl::Device::version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709402"></a>

## cv::ocl::Device::vendorName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 100 · prototype

```
CV_WRAP String cv::ocl::Device::vendorName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709403"></a>

## cv::ocl::Device::OpenCL_C_Version

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 101 · prototype

```
CV_WRAP String cv::ocl::Device::OpenCL_C_Version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709404"></a>

## cv::ocl::Device::OpenCLVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 102 · prototype

```
CV_WRAP String cv::ocl::Device::OpenCLVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709405"></a>

## cv::ocl::Device::deviceVersionMajor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 103 · prototype

```
CV_WRAP int cv::ocl::Device::deviceVersionMajor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709406"></a>

## cv::ocl::Device::deviceVersionMinor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 104 · prototype

```
CV_WRAP int cv::ocl::Device::deviceVersionMinor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709407"></a>

## cv::ocl::Device::driverVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 105 · prototype

```
CV_WRAP String cv::ocl::Device::driverVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709408"></a>

## cv::ocl::Device::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 106 · prototype

```
void * cv::ocl::Device::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709409"></a>

## cv::ocl::Device::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 108 · prototype

```
CV_WRAP int cv::ocl::Device::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709410"></a>

## cv::ocl::Device::addressBits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 110 · prototype

```
CV_WRAP int cv::ocl::Device::addressBits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709411"></a>

## cv::ocl::Device::available

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 111 · prototype

```
CV_WRAP bool cv::ocl::Device::available() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709412"></a>

## cv::ocl::Device::compilerAvailable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 112 · prototype

```
CV_WRAP bool cv::ocl::Device::compilerAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709413"></a>

## cv::ocl::Device::linkerAvailable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 113 · prototype

```
CV_WRAP bool cv::ocl::Device::linkerAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709414"></a>

## cv::ocl::Device::doubleFPConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 126 · prototype

```
CV_WRAP int cv::ocl::Device::doubleFPConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709415"></a>

## cv::ocl::Device::singleFPConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 127 · prototype

```
CV_WRAP int cv::ocl::Device::singleFPConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709416"></a>

## cv::ocl::Device::halfFPConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 128 · prototype

```
CV_WRAP int cv::ocl::Device::halfFPConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709417"></a>

## cv::ocl::Device::endianLittle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 130 · prototype

```
CV_WRAP bool cv::ocl::Device::endianLittle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709418"></a>

## cv::ocl::Device::errorCorrectionSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 131 · prototype

```
CV_WRAP bool cv::ocl::Device::errorCorrectionSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709419"></a>

## cv::ocl::Device::executionCapabilities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 138 · prototype

```
CV_WRAP int cv::ocl::Device::executionCapabilities() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709420"></a>

## cv::ocl::Device::globalMemCacheSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 140 · prototype

```
CV_WRAP size_t cv::ocl::Device::globalMemCacheSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709421"></a>

## cv::ocl::Device::globalMemCacheType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 148 · prototype

```
CV_WRAP int cv::ocl::Device::globalMemCacheType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709422"></a>

## cv::ocl::Device::globalMemCacheLineSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 149 · prototype

```
CV_WRAP int cv::ocl::Device::globalMemCacheLineSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709423"></a>

## cv::ocl::Device::globalMemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 150 · prototype

```
CV_WRAP size_t cv::ocl::Device::globalMemSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709424"></a>

## cv::ocl::Device::localMemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 152 · prototype

```
CV_WRAP size_t cv::ocl::Device::localMemSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709425"></a>

## cv::ocl::Device::localMemType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 159 · prototype

```
CV_WRAP int cv::ocl::Device::localMemType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709426"></a>

## cv::ocl::Device::hostUnifiedMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 160 · prototype

```
CV_WRAP bool cv::ocl::Device::hostUnifiedMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709427"></a>

## cv::ocl::Device::imageSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 162 · prototype

```
CV_WRAP bool cv::ocl::Device::imageSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709428"></a>

## cv::ocl::Device::imageFromBufferSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 164 · prototype

```
CV_WRAP bool cv::ocl::Device::imageFromBufferSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709429"></a>

## cv::ocl::Device::imagePitchAlignment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 165 · prototype

```
uint cv::ocl::Device::imagePitchAlignment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709430"></a>

## cv::ocl::Device::imageBaseAddressAlignment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 166 · prototype

```
uint cv::ocl::Device::imageBaseAddressAlignment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709431"></a>

## cv::ocl::Device::intelSubgroupsSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 169 · prototype

```
CV_WRAP bool cv::ocl::Device::intelSubgroupsSupport() const
```

Комментарий исходника

```
deprecated, use isExtensionSupported() method (probably with "cl_khr_subgroups" value)
```

<a id="sym-709432"></a>

## cv::ocl::Device::image2DMaxWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 171 · prototype

```
CV_WRAP size_t cv::ocl::Device::image2DMaxWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709433"></a>

## cv::ocl::Device::image2DMaxHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 172 · prototype

```
CV_WRAP size_t cv::ocl::Device::image2DMaxHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709434"></a>

## cv::ocl::Device::image3DMaxWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 174 · prototype

```
CV_WRAP size_t cv::ocl::Device::image3DMaxWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709435"></a>

## cv::ocl::Device::image3DMaxHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 175 · prototype

```
CV_WRAP size_t cv::ocl::Device::image3DMaxHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709436"></a>

## cv::ocl::Device::image3DMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 176 · prototype

```
CV_WRAP size_t cv::ocl::Device::image3DMaxDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709437"></a>

## cv::ocl::Device::imageMaxBufferSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 178 · prototype

```
CV_WRAP size_t cv::ocl::Device::imageMaxBufferSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709438"></a>

## cv::ocl::Device::imageMaxArraySize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 179 · prototype

```
CV_WRAP size_t cv::ocl::Device::imageMaxArraySize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709439"></a>

## cv::ocl::Device::vendorID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 188 · prototype

```
CV_WRAP int cv::ocl::Device::vendorID() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-0710.md#sym-709440) · [строка 194](symbols-0710.md#sym-709441) · [строка 195](symbols-0710.md#sym-709442)

<a id="sym-709440"></a>

## cv::ocl::Device::isAMD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 193 · function

```
CV_WRAP bool cv::ocl::Device::isAMD() const
```

AST · строки 193–193

```
193 Возвращает vendorID() == VENDOR_AMD
```

<a id="sym-709441"></a>

## cv::ocl::Device::isIntel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 194 · function

```
CV_WRAP bool cv::ocl::Device::isIntel() const
```

AST · строки 194–194

```
194 Возвращает vendorID() == VENDOR_INTEL
```

<a id="sym-709442"></a>

## cv::ocl::Device::isNVidia

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 195 · function

```
CV_WRAP bool cv::ocl::Device::isNVidia() const
```

AST · строки 195–195

```
195 Возвращает vendorID() == VENDOR_NVIDIA
```

<a id="sym-709443"></a>

## cv::ocl::Device::maxClockFrequency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 197 · prototype

```
CV_WRAP int cv::ocl::Device::maxClockFrequency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709444"></a>

## cv::ocl::Device::maxComputeUnits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 198 · prototype

```
CV_WRAP int cv::ocl::Device::maxComputeUnits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709445"></a>

## cv::ocl::Device::maxConstantArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 199 · prototype

```
CV_WRAP int cv::ocl::Device::maxConstantArgs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709446"></a>

## cv::ocl::Device::maxConstantBufferSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 200 · prototype

```
CV_WRAP size_t cv::ocl::Device::maxConstantBufferSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709447"></a>

## cv::ocl::Device::maxMemAllocSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 202 · prototype

```
CV_WRAP size_t cv::ocl::Device::maxMemAllocSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709448"></a>

## cv::ocl::Device::maxParameterSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 203 · prototype

```
CV_WRAP size_t cv::ocl::Device::maxParameterSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709449"></a>

## cv::ocl::Device::maxReadImageArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 205 · prototype

```
CV_WRAP int cv::ocl::Device::maxReadImageArgs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709450"></a>

## cv::ocl::Device::maxWriteImageArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 206 · prototype

```
CV_WRAP int cv::ocl::Device::maxWriteImageArgs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709451"></a>

## cv::ocl::Device::maxSamplers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 207 · prototype

```
CV_WRAP int cv::ocl::Device::maxSamplers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709452"></a>

## cv::ocl::Device::maxWorkGroupSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 209 · prototype

```
CV_WRAP size_t cv::ocl::Device::maxWorkGroupSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709453"></a>

## cv::ocl::Device::maxWorkItemDims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 210 · prototype

```
CV_WRAP int cv::ocl::Device::maxWorkItemDims() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709454"></a>

## cv::ocl::Device::maxWorkItemSizes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 211 · prototype

```
void cv::ocl::Device::maxWorkItemSizes(size_t *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-709455"></a>

## cv::ocl::Device::memBaseAddrAlign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 213 · prototype

```
CV_WRAP int cv::ocl::Device::memBaseAddrAlign() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709456"></a>

## cv::ocl::Device::nativeVectorWidthChar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 215 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthChar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709457"></a>

## cv::ocl::Device::nativeVectorWidthShort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 216 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthShort() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709458"></a>

## cv::ocl::Device::nativeVectorWidthInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 217 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709459"></a>

## cv::ocl::Device::nativeVectorWidthLong

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 218 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709460"></a>

## cv::ocl::Device::nativeVectorWidthFloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 219 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709461"></a>

## cv::ocl::Device::nativeVectorWidthDouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 220 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthDouble() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709462"></a>

## cv::ocl::Device::nativeVectorWidthHalf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 221 · prototype

```
CV_WRAP int cv::ocl::Device::nativeVectorWidthHalf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709463"></a>

## cv::ocl::Device::preferredVectorWidthChar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 223 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthChar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709464"></a>

## cv::ocl::Device::preferredVectorWidthShort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 224 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthShort() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709465"></a>

## cv::ocl::Device::preferredVectorWidthInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 225 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709466"></a>

## cv::ocl::Device::preferredVectorWidthLong

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 226 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709467"></a>

## cv::ocl::Device::preferredVectorWidthFloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 227 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709468"></a>

## cv::ocl::Device::preferredVectorWidthDouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 228 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthDouble() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709469"></a>

## cv::ocl::Device::preferredVectorWidthHalf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 229 · prototype

```
CV_WRAP int cv::ocl::Device::preferredVectorWidthHalf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709470"></a>

## cv::ocl::Device::printfBufferSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 231 · prototype

```
CV_WRAP size_t cv::ocl::Device::printfBufferSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709471"></a>

## cv::ocl::Device::profilingTimerResolution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 232 · prototype

```
CV_WRAP size_t cv::ocl::Device::profilingTimerResolution() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709472"></a>

## cv::ocl::Device::getDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 234 · prototype

```
CV_WRAP const Device & cv::ocl::Device::getDefault()
```

Реализация для этой записи пока не установлена.

<a id="sym-709473"></a>

## cv::ocl::Device::fromHandle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 243 · prototype

```
Device cv::ocl::Device::fromHandle(void * d)
```

Комментарий исходника

```
@param d OpenCL handle (cl_device_id). clRetainDevice() is called on success.

@note Ownership of the passed device is passed to OpenCV on success.
The caller should additionally call `clRetainDevice` on it if it intends
to continue using the device.
```

<a id="sym-709474"></a>

## cv::ocl::Device::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 246 · function

```
Impl * cv::ocl::Device::getImpl() const
```

AST · строки 246–246

```
246 Возвращает (Impl*)p
```

<a id="sym-709475"></a>

## cv::ocl::Device::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 247 · function

```
bool cv::ocl::Device::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 247–247

```
247 Возвращает !p
```

<a id="sym-709476"></a>

## cv::ocl::Context::Context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 257 · prototype

```
cv::ocl::Context::Context(int dtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-709477"></a>

## cv::ocl::Context::~Context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 258 · prototype

```
cv::ocl::Context::~Context()
```

Реализация для этой записи пока не установлена.

<a id="sym-709478"></a>

## cv::ocl::Context::Context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 259 · prototype

```
cv::ocl::Context::Context(const Context & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-709479"></a>

## cv::ocl::Context::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 260 · prototype

```
Context & cv::ocl::Context::operator =(const Context & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-709480"></a>

## cv::ocl::Context::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 262 · prototype

```
Context & cv::ocl::Context::operator =(Context && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-709481"></a>

## cv::ocl::Context::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 265 · prototype

```
bool cv::ocl::Context::create()
```

Комментарий исходника

```
@deprecated
```

<a id="sym-709482"></a>

## cv::ocl::Context::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 267 · prototype

```
bool cv::ocl::Context::create(int dtype)
```

Комментарий исходника

```
@deprecated
```

<a id="sym-709483"></a>

## cv::ocl::Context::ndevices

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 269 · prototype

```
size_t cv::ocl::Context::ndevices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709484"></a>

## cv::ocl::Context::device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 270 · prototype

```
Device & cv::ocl::Context::device(size_t idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-709485"></a>

## cv::ocl::Context::getProg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 271 · prototype

```
Program cv::ocl::Context::getProg(const ProgramSource & prog,const String & buildopt,String & errmsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-709486"></a>

## cv::ocl::Context::unloadProg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 273 · prototype

```
void cv::ocl::Context::unloadProg(Program & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709487"></a>

## cv::ocl::Context::getDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 280 · prototype

```
Context & cv::ocl::Context::getDefault(bool initialize=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-709488"></a>

## cv::ocl::Context::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 284 · prototype

```
void * cv::ocl::Context::ptr() const
```

Комментарий исходника

```
@returns cl_context value
```

<a id="sym-709489"></a>

## cv::ocl::Context::getOpenCLContextProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 291 · prototype

```
void * cv::ocl::Context::getOpenCLContextProperty(int propertyId) const
```

Комментарий исходника

```
@brief Get OpenCL context property specified on context creation
@param propertyId Property id (CL_CONTEXT_* as defined in cl_context_properties type)
@returns Property value if property was specified on clCreateContext, or NULL if context created without the property
```

<a id="sym-709490"></a>

## cv::ocl::Context::useSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 293 · prototype

```
bool cv::ocl::Context::useSVM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709491"></a>

## cv::ocl::Context::setUseSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 294 · prototype

```
void cv::ocl::Context::setUseSVM(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-709492"></a>

## cv::ocl::Context::fromHandle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 299 · prototype

```
Context cv::ocl::Context::fromHandle(void * context)
```

Комментарий исходника

```
@param context OpenCL handle (cl_context). clRetainContext() is called on success
```

<a id="sym-709493"></a>

## cv::ocl::Context::fromDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 300 · prototype

```
Context cv::ocl::Context::fromDevice(const ocl::Device & device)
```

Реализация для этой записи пока не установлена.

<a id="sym-709494"></a>

## cv::ocl::Context::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 301 · prototype

```
Context cv::ocl::Context::create(const std::string & configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-709495"></a>

## cv::ocl::Context::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 303 · prototype

```
void cv::ocl::Context::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-709496"></a>

## cv::ocl::Context::UserContext::~UserContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 307 · prototype

```
cv::ocl::Context::UserContext::~UserContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-709497"></a>

## cv::ocl::Context::setUserContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 310 · function

```
void cv::ocl::Context::setUserContext(const std::shared_ptr<T> & userContext)
```

AST · строки 310–312

```
311 Вызывает setUserContext(typeid(T), userContext)
```

<a id="sym-709498"></a>

## cv::ocl::Context::getUserContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 314 · function

```
std::shared_ptr<T> cv::ocl::Context::getUserContext()
```

AST · строки 314–316

```
315 Возвращает std::dynamic_pointer_cast<T>(getUserContext(typeid(T)))
```

<a id="sym-709499"></a>

## cv::ocl::Context::setUserContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 317 · prototype

```
void cv::ocl::Context::setUserContext(std::type_index typeId,const std::shared_ptr<UserContext> & userContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-709500"></a>

## cv::ocl::Context::getUserContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 318 · prototype

```
std::shared_ptr<UserContext> cv::ocl::Context::getUserContext(std::type_index typeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-709501"></a>

## cv::ocl::Context::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 321 · function

```
Impl * cv::ocl::Context::getImpl() const
```

AST · строки 321–321

```
321 Возвращает (Impl*)p
```

<a id="sym-709502"></a>

## cv::ocl::Context::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 322 · function

```
bool cv::ocl::Context::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 322–322

```
322 Возвращает !p
```

<a id="sym-709503"></a>

## cv::ocl::Platform::~Platform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 333 · prototype

```
cv::ocl::Platform::~Platform()
```

Реализация для этой записи пока не установлена.

<a id="sym-709504"></a>

## cv::ocl::Platform::Platform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 334 · prototype

```
cv::ocl::Platform::Platform(const Platform & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-709505"></a>

## cv::ocl::Platform::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 335 · prototype

```
Platform & cv::ocl::Platform::operator =(const Platform & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-709506"></a>

## cv::ocl::Platform::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 337 · prototype

```
Platform & cv::ocl::Platform::operator =(Platform && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-709507"></a>

## cv::ocl::Platform::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 339 · prototype

```
void * cv::ocl::Platform::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709508"></a>

## cv::ocl::Platform::getDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 342 · prototype

```
Platform & cv::ocl::Platform::getDefault()
```

Комментарий исходника

```
@deprecated
```

<a id="sym-709509"></a>

## cv::ocl::Platform::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 345 · function

```
Impl * cv::ocl::Platform::getImpl() const
```

AST · строки 345–345

```
345 Возвращает (Impl*)p
```

<a id="sym-709510"></a>

## cv::ocl::Platform::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 346 · function

```
bool cv::ocl::Platform::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 346–346

```
346 Возвращает !p
```

<a id="sym-709511"></a>

## cv::ocl::attachContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 361 · prototype

```
CV_EXPORTS void cv::ocl::attachContext(const String & platformName,void * platformID,void * context,void * deviceID)
```

Комментарий исходника

```
@brief Attaches OpenCL context to OpenCV
@note
OpenCV will check if available OpenCL platform has platformName name, then assign context to
OpenCV and call `clRetainContext` function. The deviceID device will be used as target device and
new command queue will be created.
@param platformName name of OpenCL platform to attach, this string is used to check if platform is available to OpenCV at runtime
@param platformID ID of platform attached context was created for
@param context OpenCL context to be attached to OpenCV
@param deviceID ID of device, must be created from attached context
```

<a id="sym-709512"></a>

## cv::ocl::convertFromBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 375 · prototype

```
CV_EXPORTS void cv::ocl::convertFromBuffer(void * cl_mem_buffer,size_t step,int rows,int cols,int type,UMat & dst)
```

Комментарий исходника

```
@brief Convert OpenCL buffer to UMat
@note
OpenCL buffer (cl_mem_buffer) should contain 2D image data, compatible with OpenCV. Memory
content is not copied from `clBuffer` to UMat. Instead, buffer handle assigned to UMat and
`clRetainMemObject` is called.
@param cl_mem_buffer source clBuffer handle
@param step num of bytes in single row
@param rows number of rows
@param cols number of cols
@param type OpenCV type of image
@param dst destination UMat
```

<a id="sym-709513"></a>

## cv::ocl::convertFromImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 384 · prototype

```
CV_EXPORTS void cv::ocl::convertFromImage(void * cl_mem_image,UMat & dst)
```

Комментарий исходника

```
@brief Convert OpenCL image2d_t to UMat
@note
OpenCL `image2d_t` (cl_mem_image), should be compatible with OpenCV UMat formats. Memory content
is copied from image to UMat with `clEnqueueCopyImageToBuffer` function.
@param cl_mem_image source image2d_t handle
@param dst destination UMat
```

<a id="sym-709514"></a>

## cv::ocl::initializeContextFromHandle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 388 · prototype

```
void cv::ocl::initializeContextFromHandle(Context & ctx,void * platform,void * context,void * device)
```

Комментарий исходника

```
TODO Move to internal header
@deprecated
```

<a id="sym-709515"></a>

## cv::ocl::Queue::Queue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 394 · prototype

```
cv::ocl::Queue::Queue(const Context & c,const Device & d=Device ())
```

Реализация для этой записи пока не установлена.

<a id="sym-709516"></a>

## cv::ocl::Queue::~Queue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 395 · prototype

```
cv::ocl::Queue::~Queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-709517"></a>

## cv::ocl::Queue::Queue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 396 · prototype

```
cv::ocl::Queue::Queue(const Queue & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-709518"></a>

## cv::ocl::Queue::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 397 · prototype

```
Queue & cv::ocl::Queue::operator =(const Queue & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-709519"></a>

## cv::ocl::Queue::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 399 · prototype

```
Queue & cv::ocl::Queue::operator =(Queue && q)
```

Реализация для этой записи пока не установлена.

<a id="sym-709520"></a>

## cv::ocl::Queue::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 401 · prototype

```
bool cv::ocl::Queue::create(const Context & c=Context (),const Device & d=Device ())
```

Реализация для этой записи пока не установлена.

<a id="sym-709521"></a>

## cv::ocl::Queue::finish

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 402 · prototype

```
void cv::ocl::Queue::finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-709522"></a>

## cv::ocl::Queue::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 403 · prototype

```
void * cv::ocl::Queue::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709523"></a>

## cv::ocl::Queue::getDefault

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 404 · prototype

```
Queue & cv::ocl::Queue::getDefault()
```

Реализация для этой записи пока не установлена.

<a id="sym-709524"></a>

## cv::ocl::Queue::getProfilingQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 407 · prototype

```
const Queue & cv::ocl::Queue::getProfilingQueue() const
```

Комментарий исходника

```
@brief Returns OpenCL command queue with enable profiling mode support
```

<a id="sym-709525"></a>

## cv::ocl::Queue::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 410 · function

```
Impl * cv::ocl::Queue::getImpl() const
```

AST · строки 410–410

```
410 Возвращает p
```

<a id="sym-709526"></a>

## cv::ocl::Queue::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 411 · function

```
bool cv::ocl::Queue::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 411–411

```
411 Возвращает !p
```

<a id="sym-709527"></a>

## cv::ocl::KernelArg::KernelArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 421 · prototype

```
cv::ocl::KernelArg::KernelArg(int _flags,UMat * _m,int wscale=1,int iwscale=1,const void * _obj=0,size_t _sz=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 425](symbols-0710.md#sym-709528) · [строка 427](symbols-0710.md#sym-709529) · [строка 429](symbols-0710.md#sym-709530) · [строка 431](symbols-0710.md#sym-709531)

<a id="sym-709528"></a>

## cv::ocl::KernelArg::Local

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 424 · function

```
KernelArg cv::ocl::KernelArg::Local(size_t localMemSize)
```

Возвращает результат KernelArg с аргументами LOCAL, 0, 1, 1, 0, localMemSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–425

```
425 Возвращает KernelArg(LOCAL, 0, 1, 1, 0, localMemSize)
```

<a id="sym-709529"></a>

## cv::ocl::KernelArg::PtrWriteOnly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 426 · function

```
KernelArg cv::ocl::KernelArg::PtrWriteOnly(const UMat & m)
```

AST · строки 426–427

```
427 Возвращает KernelArg(PTR_ONLY+WRITE_ONLY, (UMat*)&m)
```

<a id="sym-709530"></a>

## cv::ocl::KernelArg::PtrReadOnly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 428 · function

```
KernelArg cv::ocl::KernelArg::PtrReadOnly(const UMat & m)
```

AST · строки 428–429

```
429 Возвращает KernelArg(PTR_ONLY+READ_ONLY, (UMat*)&m)
```

<a id="sym-709531"></a>

## cv::ocl::KernelArg::PtrReadWrite

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 430 · function

```
KernelArg cv::ocl::KernelArg::PtrReadWrite(const UMat & m)
```

AST · строки 430–431

```
431 Возвращает KernelArg(PTR_ONLY+READ_WRITE, (UMat*)&m)
```

<a id="sym-709532"></a>

## cv::ocl::KernelArg::ReadWrite

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 432 · function

```
KernelArg cv::ocl::KernelArg::ReadWrite(const UMat & m,int wscale=1,int iwscale=1)
```

AST · строки 432–433

```
433 Возвращает KernelArg(READ_WRITE, (UMat*)&m, wscale, iwscale)
```

<a id="sym-709533"></a>

## cv::ocl::KernelArg::ReadWriteNoSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 434 · function

```
KernelArg cv::ocl::KernelArg::ReadWriteNoSize(const UMat & m,int wscale=1,int iwscale=1)
```

AST · строки 434–435

```
435 Возвращает KernelArg(READ_WRITE+NO_SIZE, (UMat*)&m, wscale, iwscale)
```

<a id="sym-709534"></a>

## cv::ocl::KernelArg::ReadOnly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 436 · function

```
KernelArg cv::ocl::KernelArg::ReadOnly(const UMat & m,int wscale=1,int iwscale=1)
```

AST · строки 436–437

```
437 Возвращает KernelArg(READ_ONLY, (UMat*)&m, wscale, iwscale)
```

<a id="sym-709535"></a>

## cv::ocl::KernelArg::WriteOnly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 438 · function

```
KernelArg cv::ocl::KernelArg::WriteOnly(const UMat & m,int wscale=1,int iwscale=1)
```

AST · строки 438–439

```
439 Возвращает KernelArg(WRITE_ONLY, (UMat*)&m, wscale, iwscale)
```

<a id="sym-709536"></a>

## cv::ocl::KernelArg::ReadOnlyNoSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 440 · function

```
KernelArg cv::ocl::KernelArg::ReadOnlyNoSize(const UMat & m,int wscale=1,int iwscale=1)
```

AST · строки 440–441

```
441 Возвращает KernelArg(READ_ONLY+NO_SIZE, (UMat*)&m, wscale, iwscale)
```

<a id="sym-709537"></a>

## cv::ocl::KernelArg::WriteOnlyNoSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 442 · function

```
KernelArg cv::ocl::KernelArg::WriteOnlyNoSize(const UMat & m,int wscale=1,int iwscale=1)
```

AST · строки 442–443

```
443 Возвращает KernelArg(WRITE_ONLY+NO_SIZE, (UMat*)&m, wscale, iwscale)
```

<a id="sym-709538"></a>

## cv::ocl::KernelArg::Constant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 444 · prototype

```
KernelArg cv::ocl::KernelArg::Constant(const Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-709539"></a>

## cv::ocl::KernelArg::Constant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 445 · function

```
KernelArg cv::ocl::KernelArg::Constant(const _Tp * arr,size_t n)
```

AST · строки 445–446

```
446 Возвращает KernelArg(CONSTANT, 0, 1, 1, (void*)arr, n)
```

<a id="sym-709540"></a>

## cv::ocl::Kernel::Kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 460 · prototype

```
cv::ocl::Kernel::Kernel(const char * kname,const Program & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709541"></a>

## cv::ocl::Kernel::Kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 461 · prototype

```
cv::ocl::Kernel::Kernel(const char * kname,const ProgramSource & prog,const String & buildopts=String (),String * errmsg=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-709542"></a>

## cv::ocl::Kernel::~Kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 463 · prototype

```
cv::ocl::Kernel::~Kernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-709543"></a>

## cv::ocl::Kernel::Kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 464 · prototype

```
cv::ocl::Kernel::Kernel(const Kernel & k)
```

Реализация для этой записи пока не установлена.

<a id="sym-709544"></a>

## cv::ocl::Kernel::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 465 · prototype

```
Kernel & cv::ocl::Kernel::operator =(const Kernel & k)
```

Реализация для этой записи пока не установлена.

<a id="sym-709545"></a>

## cv::ocl::Kernel::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 467 · prototype

```
Kernel & cv::ocl::Kernel::operator =(Kernel && k)
```

Реализация для этой записи пока не установлена.

<a id="sym-709546"></a>

## cv::ocl::Kernel::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 469 · prototype

```
bool cv::ocl::Kernel::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709547"></a>

## cv::ocl::Kernel::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 470 · prototype

```
bool cv::ocl::Kernel::create(const char * kname,const Program & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709548"></a>

## cv::ocl::Kernel::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 471 · prototype

```
bool cv::ocl::Kernel::create(const char * kname,const ProgramSource & prog,const String & buildopts,String * errmsg=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-709549"></a>

## cv::ocl::Kernel::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 474 · prototype

```
int cv::ocl::Kernel::set(int i,const void * value,size_t sz)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 484](symbols-0710.md#sym-709554)

<a id="sym-709550"></a>

## cv::ocl::Kernel::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 475 · prototype

```
int cv::ocl::Kernel::set(int i,const Image2D & image2D)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 484](symbols-0710.md#sym-709554)

<a id="sym-709551"></a>

## cv::ocl::Kernel::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 476 · prototype

```
int cv::ocl::Kernel::set(int i,const UMat & m)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 484](symbols-0710.md#sym-709554)

<a id="sym-709552"></a>

## cv::ocl::Kernel::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 477 · prototype

```
int cv::ocl::Kernel::set(int i,const KernelArg & arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 484](symbols-0710.md#sym-709554)

<a id="sym-709553"></a>

## cv::ocl::Kernel::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 478 · function

```
int cv::ocl::Kernel::set(int i,const _Tp & value)
```

AST · строки 478–479

```
479 Возвращает set(i, &value, sizeof(value))
```

<a id="sym-709554"></a>

## cv::ocl::Kernel::set_args_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 484 · function

```
int cv::ocl::Kernel::set_args_(int i,const _Tp0 & a0)
```

Возвращает результат set с аргументами i, a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает set(i, a0)
```

<a id="sym-709555"></a>

## cv::ocl::Kernel::set_args_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 486 · function

```
int cv::ocl::Kernel::set_args_(int i,const _Tp0 & a0,const _Tps &...rest_args)
```

AST · строки 486–486

```
486 Записывает в i значение set(i, a0)
486 Возвращает set_args_(i, rest_args...)
```

<a id="sym-709556"></a>

## cv::ocl::Kernel::args

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 500 · function

```
Kernel & cv::ocl::Kernel::args(const _Tps &...kernel_args)
```

Границы Ctags · строки 500–500

```
500 Вызывает set_args_(0, kernel_args...)
500 Возвращает *this
```

<a id="sym-709557"></a>

## cv::ocl::Kernel::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 515 · prototype

```
bool cv::ocl::Kernel::run(int dims,size_t globalsize[],size_t localsize[],bool sync,const Queue & q=Queue ())
```

Комментарий исходника

```
@brief Run the OpenCL kernel (globalsize value may be adjusted)

@param dims the work problem dimensions. It is the length of globalsize and localsize. It can be either 1, 2 or 3.
@param globalsize work items for each dimension. It is not the final globalsize passed to
OpenCL. Each dimension will be adjusted to the nearest integer divisible by the corresponding
value in localsize. If localsize is NULL, it will still be adjusted depending on dims. The
adjusted values are greater than or equal to the original values.
@param localsize work-group size for each dimension.
@param sync specify whether to wait for OpenCL computation to finish before return.
@param q command queue

@note Use run_() if your kernel code doesn't support adjusted globalsize.
```

<a id="sym-709558"></a>

## cv::ocl::Kernel::run_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 526 · prototype

```
bool cv::ocl::Kernel::run_(int dims,size_t globalsize[],size_t localsize[],bool sync,const Queue & q=Queue ())
```

Комментарий исходника

```
@brief Run the OpenCL kernel

@param dims the work problem dimensions. It is the length of globalsize and localsize. It can be either 1, 2 or 3.
@param globalsize work items for each dimension. This value is passed to OpenCL without changes.
@param localsize work-group size for each dimension.
@param sync specify whether to wait for OpenCL computation to finish before return.
@param q command queue
```

<a id="sym-709559"></a>

## cv::ocl::Kernel::runTask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 528 · prototype

```
bool cv::ocl::Kernel::runTask(bool sync,const Queue & q=Queue ())
```

Реализация для этой записи пока не установлена.

<a id="sym-709560"></a>

## cv::ocl::Kernel::runProfiling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 535 · prototype

```
int64 cv::ocl::Kernel::runProfiling(int dims,size_t globalsize[],size_t localsize[],const Queue & q=Queue ())
```

Комментарий исходника

```
@brief Similar to synchronized run_() call with returning of kernel execution time

Separate OpenCL command queue may be used (with CL_QUEUE_PROFILING_ENABLE)
@return Execution time in nanoseconds or negative number on error
```

<a id="sym-709561"></a>

## cv::ocl::Kernel::workGroupSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 537 · prototype

```
size_t cv::ocl::Kernel::workGroupSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709562"></a>

## cv::ocl::Kernel::preferedWorkGroupSizeMultiple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 538 · prototype

```
size_t cv::ocl::Kernel::preferedWorkGroupSizeMultiple() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709563"></a>

## cv::ocl::Kernel::compileWorkGroupSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 539 · prototype

```
bool cv::ocl::Kernel::compileWorkGroupSize(size_t wsz[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-709564"></a>

## cv::ocl::Kernel::localMemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 540 · prototype

```
size_t cv::ocl::Kernel::localMemSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709565"></a>

## cv::ocl::Kernel::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 542 · prototype

```
void * cv::ocl::Kernel::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709566"></a>

## cv::ocl::Program::Program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 553 · prototype

```
cv::ocl::Program::Program(const ProgramSource & src,const String & buildflags,String & errmsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-709567"></a>

## cv::ocl::Program::Program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 555 · prototype

```
cv::ocl::Program::Program(const Program & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709568"></a>

## cv::ocl::Program::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 556 · prototype

```
Program & cv::ocl::Program::operator =(const Program & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709569"></a>

## cv::ocl::Program::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 558 · prototype

```
Program & cv::ocl::Program::operator =(Program && prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709570"></a>

## cv::ocl::Program::~Program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 559 · prototype

```
cv::ocl::Program::~Program()
```

Реализация для этой записи пока не установлена.

<a id="sym-709571"></a>

## cv::ocl::Program::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 561 · prototype

```
bool cv::ocl::Program::create(const ProgramSource & src,const String & buildflags,String & errmsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-709572"></a>

## cv::ocl::Program::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 564 · prototype

```
void * cv::ocl::Program::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709573"></a>

## cv::ocl::Program::getBinary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 575 · prototype

```
void cv::ocl::Program::getBinary(std::vector<char> & binary) const
```

Комментарий исходника

```
@brief Query device-specific program binary.

Returns RAW OpenCL executable binary without additional attachments.

@sa ProgramSource::fromBinary

@param[out] binary output buffer
```

<a id="sym-709574"></a>

## cv::ocl::Program::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 578 · function

```
Impl * cv::ocl::Program::getImpl() const
```

AST · строки 578–578

```
578 Возвращает (Impl*)p
```

<a id="sym-709575"></a>

## cv::ocl::Program::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 579 · function

```
bool cv::ocl::Program::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 579–579

```
579 Возвращает !p
```

<a id="sym-709576"></a>

## cv::ocl::Program::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 585 · prototype

```
CV_DEPRECATED bool cv::ocl::Program::read(const String & buf,const String & buildflags)
```

Комментарий исходника

```
TODO Remove this
```

<a id="sym-709577"></a>

## cv::ocl::Program::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 586 · prototype

```
CV_DEPRECATED bool cv::ocl::Program::write(String & buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-709578"></a>

## cv::ocl::Program::source

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 587 · prototype

```
CV_DEPRECATED const ProgramSource & cv::ocl::Program::source() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709579"></a>

## cv::ocl::Program::getPrefix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 588 · prototype

```
CV_DEPRECATED String cv::ocl::Program::getPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709580"></a>

## cv::ocl::Program::getPrefix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 589 · prototype

```
CV_DEPRECATED String cv::ocl::Program::getPrefix(const String & buildflags)
```

Реализация для этой записи пока не установлена.

<a id="sym-709581"></a>

## cv::ocl::ProgramSource::ProgramSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 600 · prototype

```
cv::ocl::ProgramSource::ProgramSource(const String & module,const String & name,const String & codeStr,const String & codeHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-709582"></a>

## cv::ocl::ProgramSource::ProgramSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 601 · prototype

```
cv::ocl::ProgramSource::ProgramSource(const String & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709583"></a>

## cv::ocl::ProgramSource::ProgramSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 602 · prototype

```
cv::ocl::ProgramSource::ProgramSource(const char * prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709584"></a>

## cv::ocl::ProgramSource::~ProgramSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 603 · prototype

```
cv::ocl::ProgramSource::~ProgramSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-709585"></a>

## cv::ocl::ProgramSource::ProgramSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 604 · prototype

```
cv::ocl::ProgramSource::ProgramSource(const ProgramSource & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709586"></a>

## cv::ocl::ProgramSource::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 605 · prototype

```
ProgramSource & cv::ocl::ProgramSource::operator =(const ProgramSource & prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709587"></a>

## cv::ocl::ProgramSource::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 607 · prototype

```
ProgramSource & cv::ocl::ProgramSource::operator =(ProgramSource && prog)
```

Реализация для этой записи пока не установлена.

<a id="sym-709588"></a>

## cv::ocl::ProgramSource::source

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 609 · prototype

```
const String & cv::ocl::ProgramSource::source() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709589"></a>

## cv::ocl::ProgramSource::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 610 · prototype

```
hash_t cv::ocl::ProgramSource::hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709590"></a>

## cv::ocl::ProgramSource::fromBinary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 627 · prototype

```
ProgramSource cv::ocl::ProgramSource::fromBinary(const String & module,const String & name,const unsigned char * binary,const size_t size,const cv::String & buildOptions=cv::String ())
```

Комментарий исходника

```
@brief Describe OpenCL program binary.
Do not call clCreateProgramWithBinary() and/or clBuildProgram().

Caller should guarantee binary buffer lifetime greater than ProgramSource object (and any of its copies).

This kind of binary is not portable between platforms in general - it is specific to OpenCL vendor / device / driver version.

@param module name of program owner module
@param name unique name of program (module+name is used as key for OpenCL program caching)
@param binary buffer address. See buffer lifetime requirement in description.
@param size buffer size
@param buildOptions additional program-related build options passed to clBuildProgram()
@return created ProgramSource object
```

<a id="sym-709591"></a>

## cv::ocl::ProgramSource::fromSPIR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 652 · prototype

```
ProgramSource cv::ocl::ProgramSource::fromSPIR(const String & module,const String & name,const unsigned char * binary,const size_t size,const cv::String & buildOptions=cv::String ())
```

Комментарий исходника

```
@brief Describe OpenCL program in SPIR format.
Do not call clCreateProgramWithBinary() and/or clBuildProgram().

Supports SPIR 1.2 by default (pass '-spir-std=X.Y' in buildOptions to override this behavior)

Caller should guarantee binary buffer lifetime greater than ProgramSource object (and any of its copies).

Programs in this format are portable between OpenCL implementations with 'khr_spir' extension:
https://www.khronos.org/registry/OpenCL/sdk/2.0/docs/man/xhtml/cl_khr_spir.html
(but they are not portable between different platforms: 32-bit / 64-bit)

Note: these programs can't support vendor specific extensions, like 'cl_intel_subgroups'.

@param module name of program owner module
@param name unique name of program (module+name is used as key for OpenCL program caching)
@param binary buffer address. See buffer lifetime requirement in description.
@param size buffer size
@param buildOptions additional program-related build options passed to clBuildProgram()
       (these options are added automatically: '-x spir' and '-spir-std=1.2')
@return created ProgramSource object.
```

<a id="sym-709592"></a>

## cv::ocl::ProgramSource::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 662 · function

```
Impl * cv::ocl::ProgramSource::getImpl() const
```

AST · строки 662–662

```
662 Возвращает (Impl*)p
```

<a id="sym-709593"></a>

## cv::ocl::ProgramSource::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 663 · function

```
bool cv::ocl::ProgramSource::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 663–663

```
663 Возвращает !p
```

<a id="sym-709594"></a>

## cv::ocl::PlatformInfo::PlatformInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 675 · prototype

```
cv::ocl::PlatformInfo::PlatformInfo(void * id)
```

Комментарий исходника

```
@param id pointer cl_platform_id (cl_platform_id*)
```

<a id="sym-709595"></a>

## cv::ocl::PlatformInfo::~PlatformInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 676 · prototype

```
cv::ocl::PlatformInfo::~PlatformInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-709596"></a>

## cv::ocl::PlatformInfo::PlatformInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 678 · prototype

```
cv::ocl::PlatformInfo::PlatformInfo(const PlatformInfo & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-709597"></a>

## cv::ocl::PlatformInfo::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 679 · prototype

```
PlatformInfo & cv::ocl::PlatformInfo::operator =(const PlatformInfo & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-709598"></a>

## cv::ocl::PlatformInfo::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 681 · prototype

```
PlatformInfo & cv::ocl::PlatformInfo::operator =(PlatformInfo && i)
```

Реализация для этой записи пока не установлена.

<a id="sym-709599"></a>

## cv::ocl::PlatformInfo::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 683 · prototype

```
String cv::ocl::PlatformInfo::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709600"></a>

## cv::ocl::PlatformInfo::vendor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 684 · prototype

```
String cv::ocl::PlatformInfo::vendor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709601"></a>

## cv::ocl::PlatformInfo::version

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 687 · prototype

```
String cv::ocl::PlatformInfo::version() const
```

Комментарий исходника

```
See CL_PLATFORM_VERSION
```

<a id="sym-709602"></a>

## cv::ocl::PlatformInfo::versionMajor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 688 · prototype

```
int cv::ocl::PlatformInfo::versionMajor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709603"></a>

## cv::ocl::PlatformInfo::versionMinor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 689 · prototype

```
int cv::ocl::PlatformInfo::versionMinor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709604"></a>

## cv::ocl::PlatformInfo::deviceNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 691 · prototype

```
int cv::ocl::PlatformInfo::deviceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709605"></a>

## cv::ocl::PlatformInfo::getDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 692 · prototype

```
void cv::ocl::PlatformInfo::getDevice(Device & device,int d) const
```

Реализация для этой записи пока не установлена.

<a id="sym-709606"></a>

## cv::ocl::PlatformInfo::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 695 · function

```
bool cv::ocl::PlatformInfo::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 695–695

```
695 Возвращает !p
```

<a id="sym-709607"></a>

## cv::ocl::convertTypeStr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 700 · prototype

```
CV_EXPORTS const char * cv::ocl::convertTypeStr(int sdepth,int ddepth,int cn,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-709608"></a>

## cv::ocl::typeToStr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 701 · prototype

```
CV_EXPORTS const char * cv::ocl::typeToStr(int t)
```

Реализация для этой записи пока не установлена.

<a id="sym-709609"></a>

## cv::ocl::memopTypeToStr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 702 · prototype

```
CV_EXPORTS const char * cv::ocl::memopTypeToStr(int t)
```

Реализация для этой записи пока не установлена.

<a id="sym-709610"></a>

## cv::ocl::vecopTypeToStr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 703 · prototype

```
CV_EXPORTS const char * cv::ocl::vecopTypeToStr(int t)
```

Реализация для этой записи пока не установлена.

<a id="sym-709611"></a>

## cv::ocl::getOpenCLErrorString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 704 · prototype

```
CV_EXPORTS const char * cv::ocl::getOpenCLErrorString(int errorCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-709612"></a>

## cv::ocl::kernelToStr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 705 · prototype

```
CV_EXPORTS String cv::ocl::kernelToStr(InputArray _kernel,int ddepth=-1,const char * name=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-709613"></a>

## cv::ocl::getPlatfomsInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 706 · prototype

```
CV_EXPORTS void cv::ocl::getPlatfomsInfo(std::vector<PlatformInfo> & platform_info)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0710.md#sym-709664)

<a id="sym-709614"></a>

## cv::ocl::predictOptimalVectorWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 721 · prototype

```
CV_EXPORTS int cv::ocl::predictOptimalVectorWidth(InputArray src1,InputArray src2=noArray (),InputArray src3=noArray (),InputArray src4=noArray (),InputArray src5=noArray (),InputArray src6=noArray (),InputArray src7=noArray (),InputArray src8=noArray (),InputArray src9=noArray (),OclVectorStrategy strat=OCL_VECTOR_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-709615"></a>

## cv::ocl::checkOptimalVectorWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 726 · prototype

```
CV_EXPORTS int cv::ocl::checkOptimalVectorWidth(const int * vectorWidths,InputArray src1,InputArray src2=noArray (),InputArray src3=noArray (),InputArray src4=noArray (),InputArray src5=noArray (),InputArray src6=noArray (),InputArray src7=noArray (),InputArray src8=noArray (),InputArray src9=noArray (),OclVectorStrategy strat=OCL_VECTOR_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-709616"></a>

## cv::ocl::predictOptimalVectorWidthMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 733 · prototype

```
CV_EXPORTS int cv::ocl::predictOptimalVectorWidthMax(InputArray src1,InputArray src2=noArray (),InputArray src3=noArray (),InputArray src4=noArray (),InputArray src5=noArray (),InputArray src6=noArray (),InputArray src7=noArray (),InputArray src8=noArray (),InputArray src9=noArray ())
```

Комментарий исходника

```
with OCL_VECTOR_MAX strategy
```

<a id="sym-709617"></a>

## cv::ocl::buildOptionsAddMatrixDescription

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 737 · prototype

```
CV_EXPORTS void cv::ocl::buildOptionsAddMatrixDescription(String & buildOptions,const String & name,InputArray _m)
```

Реализация для этой записи пока не установлена.

<a id="sym-709618"></a>

## cv::ocl::Image2D::Image2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 750 · prototype

```
cv::ocl::Image2D::Image2D(const UMat & src,bool norm=false,bool alias=false)
```

Комментарий исходника

```
@param src UMat object from which to get image properties and data
@param norm flag to enable the use of normalized channel data types
@param alias flag indicating that the image should alias the src UMat. If true, changes to the
image or src will be reflected in both objects.
```

<a id="sym-709619"></a>

## cv::ocl::Image2D::Image2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 751 · prototype

```
cv::ocl::Image2D::Image2D(const Image2D & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-709620"></a>

## cv::ocl::Image2D::~Image2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 752 · prototype

```
cv::ocl::Image2D::~Image2D()
```

Реализация для этой записи пока не установлена.

<a id="sym-709621"></a>

## cv::ocl::Image2D::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 754 · prototype

```
Image2D & cv::ocl::Image2D::operator =(const Image2D & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-709622"></a>

## cv::ocl::Image2D::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 756 · prototype

```
Image2D & cv::ocl::Image2D::operator =(Image2D &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-709623"></a>

## cv::ocl::Image2D::canCreateAlias

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 761 · prototype

```
bool cv::ocl::Image2D::canCreateAlias(const UMat & u)
```

Комментарий исходника

```
Indicates if creating an aliased image should succeed.
Depends on the underlying platform and the dimensions of the UMat.
```

<a id="sym-709624"></a>

## cv::ocl::Image2D::isFormatSupported

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 765 · prototype

```
bool cv::ocl::Image2D::isFormatSupported(int depth,int cn,bool norm)
```

Комментарий исходника

```
Indicates if the image format is supported.
```

<a id="sym-709625"></a>

## cv::ocl::Image2D::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 767 · prototype

```
void * cv::ocl::Image2D::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709626"></a>

## cv::ocl::Timer::Timer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 776 · prototype

```
cv::ocl::Timer::Timer(const Queue & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-709627"></a>

## cv::ocl::Timer::~Timer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 777 · prototype

```
cv::ocl::Timer::~Timer()
```

Реализация для этой записи пока не установлена.

<a id="sym-709628"></a>

## cv::ocl::Timer::start

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 778 · prototype

```
void cv::ocl::Timer::start()
```

Реализация для этой записи пока не установлена.

<a id="sym-709629"></a>

## cv::ocl::Timer::stop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 779 · prototype

```
void cv::ocl::Timer::stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-709630"></a>

## cv::ocl::Timer::durationNS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 781 · prototype

```
uint64 cv::ocl::Timer::durationNS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709631"></a>

## cv::ocl::Timer::Timer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 788 · prototype

```
cv::ocl::Timer::Timer(const Timer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-709632"></a>

## cv::ocl::Timer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 789 · prototype

```
Timer & cv::ocl::Timer::operator =(const Timer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-709633"></a>

## cv::ocl::getOpenCLAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 792 · prototype

```
CV_EXPORTS MatAllocator * cv::ocl::getOpenCLAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-709634"></a>

## cv::ocl::OpenCLExecutionContext::OpenCLExecutionContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 798 · prototype

```
cv::ocl::OpenCLExecutionContext::OpenCLExecutionContext()
```

Явное объявление · строки 798–798

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-709635"></a>

## cv::ocl::OpenCLExecutionContext::~OpenCLExecutionContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 799 · prototype

```
cv::ocl::OpenCLExecutionContext::~OpenCLExecutionContext()
```

Явное объявление · строки 799–799

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-709636"></a>

## cv::ocl::OpenCLExecutionContext::OpenCLExecutionContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 801 · prototype

```
cv::ocl::OpenCLExecutionContext::OpenCLExecutionContext(const OpenCLExecutionContext &)
```

Явное объявление · строки 801–801

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-709637"></a>

## cv::ocl::OpenCLExecutionContext::OpenCLExecutionContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 802 · prototype

```
cv::ocl::OpenCLExecutionContext::OpenCLExecutionContext(OpenCLExecutionContext &&)
```

Явное объявление · строки 802–802

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-709638"></a>

## cv::ocl::OpenCLExecutionContext::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 804 · prototype

```
OpenCLExecutionContext & cv::ocl::OpenCLExecutionContext::operator =(const OpenCLExecutionContext &)
```

Явное объявление · строки 804–804

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-709639"></a>

## cv::ocl::OpenCLExecutionContext::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 805 · prototype

```
OpenCLExecutionContext & cv::ocl::OpenCLExecutionContext::operator =(OpenCLExecutionContext &&)
```

Явное объявление · строки 805–805

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-709640"></a>

## cv::ocl::OpenCLExecutionContext::getContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 808 · prototype

```
Context & cv::ocl::OpenCLExecutionContext::getContext() const
```

Комментарий исходника

```
Get associated ocl::Context
```

<a id="sym-709641"></a>

## cv::ocl::OpenCLExecutionContext::getDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 810 · prototype

```
Device & cv::ocl::OpenCLExecutionContext::getDevice() const
```

Комментарий исходника

```
Get the single default associated ocl::Device
```

<a id="sym-709642"></a>

## cv::ocl::OpenCLExecutionContext::getQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 814 · prototype

```
Queue & cv::ocl::OpenCLExecutionContext::getQueue() const
```

Комментарий исходника

```
Get the single ocl::Queue that is associated with the ocl::Context and
 the single default ocl::Device
```

<a id="sym-709643"></a>

## cv::ocl::OpenCLExecutionContext::useOpenCL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 816 · prototype

```
bool cv::ocl::OpenCLExecutionContext::useOpenCL() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709644"></a>

## cv::ocl::OpenCLExecutionContext::setUseOpenCL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 817 · prototype

```
void cv::ocl::OpenCLExecutionContext::setUseOpenCL(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-709645"></a>

## cv::ocl::OpenCLExecutionContext::getCurrent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 825 · prototype

```
OpenCLExecutionContext & cv::ocl::OpenCLExecutionContext::getCurrent()
```

Комментарий исходника

```
Get OpenCL execution context of current thread.

Initialize OpenCL execution context if it is empty
- create new
- reuse context of the main thread (threadID = 0)
```

<a id="sym-709646"></a>

## cv::ocl::OpenCLExecutionContext::getCurrentRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 828 · prototype

```
OpenCLExecutionContext & cv::ocl::OpenCLExecutionContext::getCurrentRef()
```

Комментарий исходника

```
Get OpenCL execution context of current thread (can be empty)
```

<a id="sym-709647"></a>

## cv::ocl::OpenCLExecutionContext::bind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 836 · prototype

```
void cv::ocl::OpenCLExecutionContext::bind() const
```

Комментарий исходника

```
Bind this OpenCL execution context to current thread.

Context can't be empty.

@note clFinish is not called for queue of previous execution context
```

<a id="sym-709648"></a>

## cv::ocl::OpenCLExecutionContext::cloneWithNewQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 842 · prototype

```
OpenCLExecutionContext cv::ocl::OpenCLExecutionContext::cloneWithNewQueue(const ocl::Queue & q) const
```

Комментарий исходника

```
Creates new execution context with same OpenCV context and device

@param q OpenCL queue
```

<a id="sym-709649"></a>

## cv::ocl::OpenCLExecutionContext::cloneWithNewQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 844 · prototype

```
OpenCLExecutionContext cv::ocl::OpenCLExecutionContext::cloneWithNewQueue() const
```

Комментарий исходника

```
@overload
```

<a id="sym-709650"></a>

## cv::ocl::OpenCLExecutionContext::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 860 · prototype

```
OpenCLExecutionContext cv::ocl::OpenCLExecutionContext::create(const std::string & platformName,void * platformID,void * context,void * deviceID)
```

Комментарий исходника

```
@brief Creates OpenCL execution context
OpenCV will check if available OpenCL platform has platformName name,
then assign context to OpenCV.
The deviceID device will be used as target device and a new command queue will be created.

@note On success, ownership of one reference of the context and device is taken.
The caller should additionally call `clRetainContext` and/or `clRetainDevice`
to increase the reference count if it wishes to continue using them.

@param platformName name of OpenCL platform to attach, this string is used to check if platform is available to OpenCV at runtime
@param platformID ID of platform attached context was created for (cl_platform_id)
@param context OpenCL context to be attached to OpenCV (cl_context)
@param deviceID OpenCL device (cl_device_id)
```

<a id="sym-709651"></a>

## cv::ocl::OpenCLExecutionContext::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 868 · prototype

```
OpenCLExecutionContext cv::ocl::OpenCLExecutionContext::create(const Context & context,const Device & device,const ocl::Queue & queue)
```

Комментарий исходника

```
@brief Creates OpenCL execution context

@param context non-empty OpenCL context
@param device non-empty OpenCL device (must be a part of context)
@param queue non-empty OpenCL queue for provided context and device
```

<a id="sym-709652"></a>

## cv::ocl::OpenCLExecutionContext::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 870 · prototype

```
OpenCLExecutionContext cv::ocl::OpenCLExecutionContext::create(const Context & context,const Device & device)
```

Комментарий исходника

```
@overload
```

<a id="sym-709653"></a>

## cv::ocl::OpenCLExecutionContext::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 873 · function

```
bool cv::ocl::OpenCLExecutionContext::empty() const
```

Возвращает результат применения оператора ! к p.

AST · строки 873–873

```
873 Возвращает !p
```

<a id="sym-709654"></a>

## cv::ocl::OpenCLExecutionContext::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 874 · prototype

```
void cv::ocl::OpenCLExecutionContext::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-709655"></a>

## cv::ocl::OpenCLExecutionContextScope::OpenCLExecutionContextScope

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 883 · function

```
cv::ocl::OpenCLExecutionContextScope::OpenCLExecutionContextScope(const OpenCLExecutionContext & ctx)
```

AST · строки 883–888

```
885 Вызывает CV_Assert(!ctx.empty())
886 Записывает в ctx_ значение OpenCLExecutionContext::getCurrentRef()
887 Вызывает ctx.bind()
```

<a id="sym-709656"></a>

## cv::ocl::OpenCLExecutionContextScope::~OpenCLExecutionContextScope

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 890 · function

```
cv::ocl::OpenCLExecutionContextScope::~OpenCLExecutionContextScope()
```

AST · строки 890–896

```
892 Если (!ctx_.empty())
894   Вызывает ctx_.bind()
```

<a id="sym-709657"></a>

## cv::ocl::internal::isOpenCLForced

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 902 · prototype

```
CV_EXPORTS bool cv::ocl::internal::isOpenCLForced()
```

Реализация для этой записи пока не установлена.

<a id="sym-709658"></a>

## cv::ocl::internal::isPerformanceCheckBypassed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 905 · prototype

```
CV_EXPORTS bool cv::ocl::internal::isPerformanceCheckBypassed()
```

Реализация для этой записи пока не установлена.

<a id="sym-709659"></a>

## cv::ocl::internal::isCLBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl.hpp, строка 908 · prototype

```
CV_EXPORTS bool cv::ocl::internal::isCLBuffer(UMat & u)
```

Реализация для этой записи пока не установлена.

<a id="sym-709660"></a>

## cv::ocl::internal::ProgramEntry::operator ProgramSource&

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ocl_genbase.hpp, строка 62 · prototype

```
cv::ocl::internal::ProgramEntry::operator ProgramSource&() const
```

Реализация для этой записи пока не установлена.

<a id="sym-709661"></a>

## cv::ocl::isOpenCLActivated

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/ocl_defs.hpp, строка 17 · prototype

```
CV_EXPORTS bool cv::ocl::isOpenCLActivated()
```

Комментарий исходника

```
Call is similar to useOpenCL() but doesn't try to load OpenCL runtime or create OpenCL context
```

<a id="sym-709662"></a>

## cv::__anon8a29c7c00111::bytesToStringRepr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_info.hpp, строка 21 · function

```
std::string cv::__anon8a29c7c00111::bytesToStringRepr(size_t value)
```

AST · строки 21–49

```
23 Объявляет — size_t b = value % 1024;
24 Обновляет value операцией /= с 1024
26 Объявляет — size_t kb = value % 1024;
27 Обновляет value операцией /= с 1024
29 Объявляет — size_t mb = value % 1024;
30 Обновляет value операцией /= с 1024
32 Объявляет — size_t gb = value;
34 Объявляет — std::ostringstream stream;
36 Если (gb > 0)
37   Операция — stream << gb << " GB "
38 Если (mb > 0)
39   Операция — stream << mb << " MB "
40 Если (kb > 0)
41   Операция — stream << kb << " KB "
42 Если (b > 0)
43   Операция — stream << b << " B"
45 Объявляет — std::string s = stream.str();
46 Если (s[s.size() - 1] == ' ')
47   Записывает в s значение s.substr(0, s.size() - 1)
48 Возвращает s
```

<a id="sym-709663"></a>

## cv::__anon8a29c7c00111::getDeviceTypeString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_info.hpp, строка 51 · function

```
String cv::__anon8a29c7c00111::getDeviceTypeString(const cv::ocl::Device & device)
```

AST · строки 51–66

```
53 Если (device.type() == cv::ocl::Device::TYPE_CPU)
54   Возвращает "CPU"
57 Если (device.type() == cv::ocl::Device::TYPE_GPU)
58   Если (device.hostUnifiedMemory())
59     Возвращает "iGPU"
60   Иначе
61     Возвращает "dGPU"
65 Возвращает "unknown"
```

<a id="sym-709664"></a>

## cv::dumpOpenCLInformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_info.hpp, строка 69 · function

```
void cv::dumpOpenCLInformation()
```

AST · строки 69–208

```
71 Объявляет — using namespace cv::ocl;
73 Защищённый блок — try
75   Если (!haveOpenCL() || !useOpenCL())
77     Вызывает DUMP_MESSAGE_STDOUT("OpenCL is disabled")
78     Вызывает DUMP_CONFIG_PROPERTY("cv_ocl", "disabled")
79     Завершает вызов без значения
82   Объявляет — std::vector<PlatformInfo> platforms;
83   Вызывает cv::ocl::getPlatfomsInfo(platforms)
84   Если (platforms.empty())
86     Вызывает DUMP_MESSAGE_STDOUT("OpenCL is not available")
87     Вызывает DUMP_CONFIG_PROPERTY("cv_ocl", "not available")
88     Завершает вызов без значения
91   Вызывает DUMP_MESSAGE_STDOUT("OpenCL Platforms: ")
92   Цикл — for (size_t i = 0; i < platforms.size(); i++)
94     Объявляет — const PlatformInfo* platform = &platforms[i];
95     Вызывает DUMP_MESSAGE_STDOUT("    " << platform->name())
96     Объявляет — Device current_device;
97     Цикл — for (int j = 0; j < platform->deviceNumber(); j++)
99       Вызывает platform->getDevice(current_device, j)
100       Объявляет — String deviceTypeStr = getDeviceTypeString(current_device);
101       Вызывает DUMP_MESSAGE_STDOUT( "        " << deviceTypeStr << ": " << current_device.name() << " (" << current_device.version() << ")")
102       Вызывает DUMP_CONFIG_PROPERTY( cv::format("cv_ocl_platform_%d_device_%d", (int)i, j ), cv::format("(Platform=%s)(Type=%s)(Name=%s)(Version=%s)", platform->name().c_str(), deviceTypeStr.c_str(), current_device.name().c_str(), current_device.version().c_str()) )
107   Объявляет — const Device& device = Device::getDefault();
108   Если (!device.available())
109     Вызывает CV_Error(Error::OpenCLInitError, "OpenCL device is not available")
111   Вызывает DUMP_MESSAGE_STDOUT("Current OpenCL device: ")
113   Объявляет — String deviceTypeStr = getDeviceTypeString(device);
114   Вызывает DUMP_MESSAGE_STDOUT("    Type = " << deviceTypeStr)
115   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_deviceType", deviceTypeStr)
117   Вызывает DUMP_MESSAGE_STDOUT("    Name = " << device.name())
118   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_deviceName", device.name())
120   Вызывает DUMP_MESSAGE_STDOUT("    Version = " << device.version())
121   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_deviceVersion", device.version())
123   Вызывает DUMP_MESSAGE_STDOUT("    Driver version = " << device.driverVersion())
124   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_driverVersion", device.driverVersion())
126   Вызывает DUMP_MESSAGE_STDOUT("    Address bits = " << device.addressBits())
127   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_addressBits", device.addressBits())
129   Вызывает DUMP_MESSAGE_STDOUT("    Compute units = " << device.maxComputeUnits())
130   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_maxComputeUnits", device.maxComputeUnits())
132   Вызывает DUMP_MESSAGE_STDOUT("    Max work group size = " << device.maxWorkGroupSize())
133   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_maxWorkGroupSize", device.maxWorkGroupSize())
135   Объявляет — std::string localMemorySizeStr = bytesToStringRepr(device.localMemSize());
136   Вызывает DUMP_MESSAGE_STDOUT("    Local memory size = " << localMemorySizeStr)
137   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_localMemSize", device.localMemSize())
139   Объявляет — std::string maxMemAllocSizeStr = bytesToStringRepr(device.maxMemAllocSize());
140   Вызывает DUMP_MESSAGE_STDOUT("    Max memory allocation size = " << maxMemAllocSizeStr)
141   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_maxMemAllocSize", device.maxMemAllocSize())
143   Объявляет — const char* doubleSupportStr = device.doubleFPConfig() > 0 ? "Yes" : "No";
144   Вызывает DUMP_MESSAGE_STDOUT("    Double support = " << doubleSupportStr)
145   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_haveDoubleSupport", device.doubleFPConfig() > 0)
147   Объявляет — const char* halfSupportStr = device.halfFPConfig() > 0 ? "Yes" : "No";
148   Вызывает DUMP_MESSAGE_STDOUT("    Half support = " << halfSupportStr)
149   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_haveHalfSupport", device.halfFPConfig() > 0)
151   Объявляет — const char* isUnifiedMemoryStr = device.hostUnifiedMemory() ? "Yes" : "No";
152   Вызывает DUMP_MESSAGE_STDOUT("    Host unified memory = " << isUnifiedMemoryStr)
153   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_hostUnifiedMemory", device.hostUnifiedMemory())
155   Вызывает DUMP_MESSAGE_STDOUT("    Device extensions:")
156   Объявляет — String extensionsStr = device.extensions();
157   Объявляет — size_t pos = 0;
158   Цикл с условием — while (pos < extensionsStr.size())
160     Объявляет — size_t pos2 = extensionsStr.find(' ', pos);
161     Если (pos2 == String::npos)
162       Записывает в pos2 значение extensionsStr.size()
163     Если (pos2 > pos)
165       Объявляет — String extensionName = extensionsStr.substr(pos, pos2 - pos);
166       Вызывает DUMP_MESSAGE_STDOUT("        " << extensionName)
168     Записывает в pos значение pos2 + 1
170   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_extensions", extensionsStr)
172   Объявляет — const char* haveAmdBlasStr = haveAmdBlas() ? "Yes" : "No";
173   Вызывает DUMP_MESSAGE_STDOUT("    Has AMD Blas = " << haveAmdBlasStr)
174   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_AmdBlas", haveAmdBlas())
176   Объявляет — const char* haveAmdFftStr = haveAmdFft() ? "Yes" : "No";
177   Вызывает DUMP_MESSAGE_STDOUT("    Has AMD Fft = " << haveAmdFftStr)
178   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_AmdFft", haveAmdFft())
181   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width char = " << device.preferredVectorWidthChar())
182   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthChar", device.preferredVectorWidthChar())
184   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width short = " << device.preferredVectorWidthShort())
185   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthShort", device.preferredVectorWidthShort())
187   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width int = " << device.preferredVectorWidthInt())
188   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthInt", device.preferredVectorWidthInt())
190   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width long = " << device.preferredVectorWidthLong())
191   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthLong", device.preferredVectorWidthLong())
193   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width float = " << device.preferredVectorWidthFloat())
194   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthFloat", device.preferredVectorWidthFloat())
196   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width double = " << device.preferredVectorWidthDouble())
197   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthDouble", device.preferredVectorWidthDouble())
199   Вызывает DUMP_MESSAGE_STDOUT("    Preferred vector width half = " << device.preferredVectorWidthHalf())
200   Вызывает DUMP_CONFIG_PROPERTY("cv_ocl_current_preferredVectorWidthHalf", device.preferredVectorWidthHalf())
202   Обработчик исключения — catch (...)
204     Вызывает DUMP_MESSAGE_STDOUT("Exception. Can't dump OpenCL info")
205     Вызывает DUMP_MESSAGE_STDOUT("OpenCL device not available")
206     Вызывает DUMP_CONFIG_PROPERTY("cv_ocl", "not available")
```

<a id="sym-709665"></a>

## cv::ocl::svm::SVMCapabilities::SVMCapabilities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 31 · function

```
cv::ocl::svm::SVMCapabilities::SVMCapabilities(int capabilities=0)
```

AST · строки 31–31

```
31 Инициализирует — : value_(capabilities)
31 Пустое тело функции.
```

<a id="sym-709666"></a>

## cv::ocl::svm::SVMCapabilities::operator int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 32 · function

```
cv::ocl::svm::SVMCapabilities::operator int() const
```

Границы Ctags · строки 32–32

```
32 Возвращает value_
```

<a id="sym-709667"></a>

## cv::ocl::svm::SVMCapabilities::isNoSVMSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 34 · function

```
bool cv::ocl::svm::SVMCapabilities::isNoSVMSupport() const
```

Результат определяет оператор == для левого операнда value_ и правого операнда 0.

AST · строки 34–34

```
34 Возвращает value_ == 0
```

<a id="sym-709668"></a>

## cv::ocl::svm::SVMCapabilities::isSupportCoarseGrainBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 35 · function

```
bool cv::ocl::svm::SVMCapabilities::isSupportCoarseGrainBuffer() const
```

AST · строки 35–35

```
35 Возвращает (value_ & SVM_COARSE_GRAIN_BUFFER) != 0
```

<a id="sym-709669"></a>

## cv::ocl::svm::SVMCapabilities::isSupportFineGrainBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 36 · function

```
bool cv::ocl::svm::SVMCapabilities::isSupportFineGrainBuffer() const
```

AST · строки 36–36

```
36 Возвращает (value_ & SVM_FINE_GRAIN_BUFFER) != 0
```

<a id="sym-709670"></a>

## cv::ocl::svm::SVMCapabilities::isSupportFineGrainSystem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 37 · function

```
bool cv::ocl::svm::SVMCapabilities::isSupportFineGrainSystem() const
```

AST · строки 37–37

```
37 Возвращает (value_ & SVM_FINE_GRAIN_SYSTEM) != 0
```

<a id="sym-709671"></a>

## cv::ocl::svm::SVMCapabilities::isSupportAtomics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 38 · function

```
bool cv::ocl::svm::SVMCapabilities::isSupportAtomics() const
```

AST · строки 38–38

```
38 Возвращает (value_ & SVM_ATOMICS) != 0
```

<a id="sym-709672"></a>

## cv::ocl::svm::getSVMCapabilitites

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 41 · prototype

```
CV_EXPORTS const SVMCapabilities cv::ocl::svm::getSVMCapabilitites(const ocl::Context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-709673"></a>

## cv::ocl::svm::SVMFunctions::SVMFunctions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 55 · function

```
cv::ocl::svm::SVMFunctions::SVMFunctions()
```

AST · строки 55–62

```
56 Инициализирует — : fn_clSVMAlloc(NULL), fn_clSVMFree(NULL), fn_clSetKernelArgSVMPointer(NULL), /*fn_clSetKernelExecInfo(NULL),*/ /*fn_clEnqueueSVMFree(NULL),*/ fn_clEnqueueSVMMemcpy(NULL), fn_clEnqueueSVMMemFill(NULL), fn_clEnqueueSVMMap(NULL), fn_clEnqueueSVMUnmap(NULL)
60 Пустое тело функции.
```

<a id="sym-709674"></a>

## cv::ocl::svm::SVMFunctions::isValid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 64 · function

```
bool cv::ocl::svm::SVMFunctions::isValid() const
```

AST · строки 64–69

```
66 Возвращает fn_clSVMAlloc != NULL && fn_clSVMFree && fn_clSetKernelArgSVMPointer && /*fn_clSetKernelExecInfo && fn_clEnqueueSVMFree &&*/ fn_clEnqueueSVMMemcpy && fn_clEnqueueSVMMemFill && fn_clEnqueueSVMMap && fn_clEnqueueSVMUnmap
```

<a id="sym-709675"></a>

## cv::ocl::svm::getSVMFunctions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 73 · prototype

```
CV_EXPORTS const SVMFunctions * cv::ocl::svm::getSVMFunctions(const ocl::Context & context)
```

Комментарий исходника

```
We should guarantee that SVMFunctions lifetime is not less than context's lifetime
```

<a id="sym-709676"></a>

## cv::ocl::svm::useSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/opencl_svm.hpp, строка 75 · prototype

```
CV_EXPORTS bool cv::ocl::svm::useSVM(UMatUsageFlags usageFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-709677"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 284 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clBuildProgram)
```

Комментарий исходника

```
generated by parser_cl.py
```

<a id="sym-709678"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 285 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clCompileProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-709679"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 286 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709680"></a>

## cl_command_queue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 287 · prototype

```
CL_RUNTIME_EXPORT cl_command_queue(CL_API_CALL * clCreateCommandQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-709681"></a>

## cl_context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 288 · prototype

```
CL_RUNTIME_EXPORT cl_context(CL_API_CALL * clCreateContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-709682"></a>

## cl_context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 289 · prototype

```
CL_RUNTIME_EXPORT cl_context(CL_API_CALL * clCreateContextFromType)
```

Реализация для этой записи пока не установлена.

<a id="sym-709683"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 290 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-709684"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 291 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateImage2D)
```

Реализация для этой записи пока не установлена.

<a id="sym-709685"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 292 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateImage3D)
```

Реализация для этой записи пока не установлена.

<a id="sym-709686"></a>

## cl_kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 293 · prototype

```
CL_RUNTIME_EXPORT cl_kernel(CL_API_CALL * clCreateKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-709687"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 294 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clCreateKernelsInProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-709688"></a>

## cl_program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 295 · prototype

```
CL_RUNTIME_EXPORT cl_program(CL_API_CALL * clCreateProgramWithBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-709689"></a>

## cl_program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 296 · prototype

```
CL_RUNTIME_EXPORT cl_program(CL_API_CALL * clCreateProgramWithBuiltInKernels)
```

Реализация для этой записи пока не установлена.

<a id="sym-709690"></a>

## cl_program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 297 · prototype

```
CL_RUNTIME_EXPORT cl_program(CL_API_CALL * clCreateProgramWithSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-709691"></a>

## cl_sampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 298 · prototype

```
CL_RUNTIME_EXPORT cl_sampler(CL_API_CALL * clCreateSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-709692"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 299 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateSubBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709693"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 300 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clCreateSubDevices)
```

Реализация для этой записи пока не установлена.

<a id="sym-709694"></a>

## cl_event

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 301 · prototype

```
CL_RUNTIME_EXPORT cl_event(CL_API_CALL * clCreateUserEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-709695"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 302 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueBarrier)
```

Реализация для этой записи пока не установлена.

<a id="sym-709696"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 303 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueBarrierWithWaitList)
```

Реализация для этой записи пока не установлена.

<a id="sym-709697"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 304 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueCopyBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709698"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 305 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueCopyBufferRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-709699"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 306 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueCopyBufferToImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-709700"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 307 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueCopyImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-709701"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 308 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueCopyImageToBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709702"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 309 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueFillBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709703"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 310 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueFillImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-709704"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 313 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueMarker)
```

Реализация для этой записи пока не установлена.

<a id="sym-709705"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 314 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueMarkerWithWaitList)
```

Реализация для этой записи пока не установлена.

<a id="sym-709706"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 315 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueMigrateMemObjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-709707"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 316 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueNDRangeKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-709708"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 317 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueNativeKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-709709"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 318 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueReadBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709710"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 319 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueReadBufferRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-709711"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 320 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueReadImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-709712"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 321 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueTask)
```

Реализация для этой записи пока не установлена.

<a id="sym-709713"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 322 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueUnmapMemObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-709714"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 323 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueWaitForEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-709715"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 324 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueWriteBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709716"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 325 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueWriteBufferRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-709717"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 326 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueWriteImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-709718"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 327 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clFinish)
```

Реализация для этой записи пока не установлена.

<a id="sym-709719"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 328 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clFlush)
```

Реализация для этой записи пока не установлена.

<a id="sym-709720"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 329 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetCommandQueueInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709721"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 330 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetContextInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709722"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 331 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetDeviceIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-709723"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 332 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetDeviceInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709724"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 333 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetEventInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709725"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 334 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetEventProfilingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709726"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 337 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetImageInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709727"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 338 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetKernelArgInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709728"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 339 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetKernelInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709729"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 340 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetKernelWorkGroupInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709730"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 341 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetMemObjectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709731"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 342 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetPlatformIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-709732"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 343 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetPlatformInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709733"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 344 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetProgramBuildInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709734"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 345 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetProgramInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709735"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 346 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetSamplerInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709736"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 347 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetSupportedImageFormats)
```

Реализация для этой записи пока не установлена.

<a id="sym-709737"></a>

## cl_program

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 348 · prototype

```
CL_RUNTIME_EXPORT cl_program(CL_API_CALL * clLinkProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-709738"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 349 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseCommandQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-709739"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 350 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-709740"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 351 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-709741"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 352 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-709742"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 353 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-709743"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 354 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseMemObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-709744"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 355 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-709745"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 356 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clReleaseSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-709746"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 357 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainCommandQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-709747"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 358 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-709748"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 359 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-709749"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 360 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-709750"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 361 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-709751"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 362 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainMemObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-709752"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 363 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-709753"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 364 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clRetainSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-709754"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 365 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clSetEventCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-709755"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 366 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clSetKernelArg)
```

Реализация для этой записи пока не установлена.

<a id="sym-709756"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 367 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clSetMemObjectDestructorCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-709757"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 368 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clSetUserEventStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-709758"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 369 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clUnloadCompiler)
```

Реализация для этой записи пока не установлена.

<a id="sym-709759"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 370 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clUnloadPlatformCompiler)
```

Реализация для этой записи пока не установлена.

<a id="sym-709760"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core.hpp, строка 371 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clWaitForEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-709761"></a>

## clBuildProgram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 11 · function

```
cl_int clBuildProgram(cl_program p0,cl_uint p1,const cl_device_id * p2,const char * p3,void (CL_CALLBACK * p4)(cl_program,void *),void * p5)
```

Возвращает результат clBuildProgram_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–11

```
11 Возвращает clBuildProgram_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709762"></a>

## clCompileProgram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 14 · function

```
cl_int clCompileProgram(cl_program p0,cl_uint p1,const cl_device_id * p2,const char * p3,cl_uint p4,const cl_program * p5,const char ** p6,void (CL_CALLBACK * p7)(cl_program,void *),void * p8)
```

Возвращает результат clCompileProgram_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает clCompileProgram_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709763"></a>

## clCreateBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 17 · function

```
cl_mem clCreateBuffer(cl_context p0,cl_mem_flags p1,size_t p2,void * p3,cl_int * p4)
```

Возвращает результат clCreateBuffer_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает clCreateBuffer_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709764"></a>

## clCreateCommandQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 20 · function

```
cl_command_queue clCreateCommandQueue(cl_context p0,cl_device_id p1,cl_command_queue_properties p2,cl_int * p3)
```

Возвращает результат clCreateCommandQueue_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает clCreateCommandQueue_pfn(p0, p1, p2, p3)
```

<a id="sym-709765"></a>

## clCreateContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 23 · function

```
cl_context clCreateContext(const cl_context_properties * p0,cl_uint p1,const cl_device_id * p2,void (CL_CALLBACK * p3)(const char *,const void *,size_t,void *),void * p4,cl_int * p5)
```

Возвращает результат clCreateContext_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает clCreateContext_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709766"></a>

## clCreateContextFromType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 26 · function

```
cl_context clCreateContextFromType(const cl_context_properties * p0,cl_device_type p1,void (CL_CALLBACK * p2)(const char *,const void *,size_t,void *),void * p3,cl_int * p4)
```

Возвращает результат clCreateContextFromType_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает clCreateContextFromType_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709767"></a>

## clCreateImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 29 · function

```
cl_mem clCreateImage(cl_context p0,cl_mem_flags p1,const cl_image_format * p2,const cl_image_desc * p3,void * p4,cl_int * p5)
```

Возвращает результат clCreateImage_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает clCreateImage_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709768"></a>

## clCreateImage2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 32 · function

```
cl_mem clCreateImage2D(cl_context p0,cl_mem_flags p1,const cl_image_format * p2,size_t p3,size_t p4,size_t p5,void * p6,cl_int * p7)
```

Возвращает результат clCreateImage2D_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает clCreateImage2D_pfn(p0, p1, p2, p3, p4, p5, p6, p7)
```

<a id="sym-709769"></a>

## clCreateImage3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 35 · function

```
cl_mem clCreateImage3D(cl_context p0,cl_mem_flags p1,const cl_image_format * p2,size_t p3,size_t p4,size_t p5,size_t p6,size_t p7,void * p8,cl_int * p9)
```

Возвращает результат clCreateImage3D_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает clCreateImage3D_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
```

<a id="sym-709770"></a>

## clCreateKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 38 · function

```
cl_kernel clCreateKernel(cl_program p0,const char * p1,cl_int * p2)
```

Возвращает результат clCreateKernel_pfn с аргументами p0, p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает clCreateKernel_pfn(p0, p1, p2)
```

<a id="sym-709771"></a>

## clCreateKernelsInProgram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 41 · function

```
cl_int clCreateKernelsInProgram(cl_program p0,cl_uint p1,cl_kernel * p2,cl_uint * p3)
```

Возвращает результат clCreateKernelsInProgram_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает clCreateKernelsInProgram_pfn(p0, p1, p2, p3)
```

<a id="sym-709772"></a>

## clCreateProgramWithBinary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 44 · function

```
cl_program clCreateProgramWithBinary(cl_context p0,cl_uint p1,const cl_device_id * p2,const size_t * p3,const unsigned char ** p4,cl_int * p5,cl_int * p6)
```

Возвращает результат clCreateProgramWithBinary_pfn с аргументами p0, p1, p2, p3, p4, p5, p6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает clCreateProgramWithBinary_pfn(p0, p1, p2, p3, p4, p5, p6)
```

<a id="sym-709773"></a>

## clCreateProgramWithBuiltInKernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 47 · function

```
cl_program clCreateProgramWithBuiltInKernels(cl_context p0,cl_uint p1,const cl_device_id * p2,const char * p3,cl_int * p4)
```

Возвращает результат clCreateProgramWithBuiltInKernels_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает clCreateProgramWithBuiltInKernels_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709774"></a>

## clCreateProgramWithSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 50 · function

```
cl_program clCreateProgramWithSource(cl_context p0,cl_uint p1,const char ** p2,const size_t * p3,cl_int * p4)
```

Возвращает результат clCreateProgramWithSource_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает clCreateProgramWithSource_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709775"></a>

## clCreateSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 53 · function

```
cl_sampler clCreateSampler(cl_context p0,cl_bool p1,cl_addressing_mode p2,cl_filter_mode p3,cl_int * p4)
```

Возвращает результат clCreateSampler_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает clCreateSampler_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709776"></a>

## clCreateSubBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 56 · function

```
cl_mem clCreateSubBuffer(cl_mem p0,cl_mem_flags p1,cl_buffer_create_type p2,const void * p3,cl_int * p4)
```

Возвращает результат clCreateSubBuffer_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает clCreateSubBuffer_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709777"></a>

## clCreateSubDevices

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 59 · function

```
cl_int clCreateSubDevices(cl_device_id p0,const cl_device_partition_property * p1,cl_uint p2,cl_device_id * p3,cl_uint * p4)
```

Возвращает результат clCreateSubDevices_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает clCreateSubDevices_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709778"></a>

## clCreateUserEvent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 62 · function

```
cl_event clCreateUserEvent(cl_context p0,cl_int * p1)
```

Возвращает результат clCreateUserEvent_pfn с аргументами p0, p1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает clCreateUserEvent_pfn(p0, p1)
```

<a id="sym-709779"></a>

## clEnqueueBarrier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 65 · function

```
cl_int clEnqueueBarrier(cl_command_queue p0)
```

Возвращает результат clEnqueueBarrier_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает clEnqueueBarrier_pfn(p0)
```

<a id="sym-709780"></a>

## clEnqueueBarrierWithWaitList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 68 · function

```
cl_int clEnqueueBarrierWithWaitList(cl_command_queue p0,cl_uint p1,const cl_event * p2,cl_event * p3)
```

Возвращает результат clEnqueueBarrierWithWaitList_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает clEnqueueBarrierWithWaitList_pfn(p0, p1, p2, p3)
```

<a id="sym-709781"></a>

## clEnqueueCopyBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 71 · function

```
cl_int clEnqueueCopyBuffer(cl_command_queue p0,cl_mem p1,cl_mem p2,size_t p3,size_t p4,size_t p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueCopyBuffer_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает clEnqueueCopyBuffer_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709782"></a>

## clEnqueueCopyBufferRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 74 · function

```
cl_int clEnqueueCopyBufferRect(cl_command_queue p0,cl_mem p1,cl_mem p2,const size_t * p3,const size_t * p4,const size_t * p5,size_t p6,size_t p7,size_t p8,size_t p9,cl_uint p10,const cl_event * p11,cl_event * p12)
```

Возвращает результат clEnqueueCopyBufferRect_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает clEnqueueCopyBufferRect_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12)
```

<a id="sym-709783"></a>

## clEnqueueCopyBufferToImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 77 · function

```
cl_int clEnqueueCopyBufferToImage(cl_command_queue p0,cl_mem p1,cl_mem p2,size_t p3,const size_t * p4,const size_t * p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueCopyBufferToImage_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает clEnqueueCopyBufferToImage_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709784"></a>

## clEnqueueCopyImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 80 · function

```
cl_int clEnqueueCopyImage(cl_command_queue p0,cl_mem p1,cl_mem p2,const size_t * p3,const size_t * p4,const size_t * p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueCopyImage_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает clEnqueueCopyImage_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709785"></a>

## clEnqueueCopyImageToBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 83 · function

```
cl_int clEnqueueCopyImageToBuffer(cl_command_queue p0,cl_mem p1,cl_mem p2,const size_t * p3,const size_t * p4,size_t p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueCopyImageToBuffer_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает clEnqueueCopyImageToBuffer_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709786"></a>

## clEnqueueFillBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 86 · function

```
cl_int clEnqueueFillBuffer(cl_command_queue p0,cl_mem p1,const void * p2,size_t p3,size_t p4,size_t p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueFillBuffer_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает clEnqueueFillBuffer_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709787"></a>

## clEnqueueFillImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 89 · function

```
cl_int clEnqueueFillImage(cl_command_queue p0,cl_mem p1,const void * p2,const size_t * p3,const size_t * p4,cl_uint p5,const cl_event * p6,cl_event * p7)
```

Возвращает результат clEnqueueFillImage_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает clEnqueueFillImage_pfn(p0, p1, p2, p3, p4, p5, p6, p7)
```

<a id="sym-709788"></a>

## clEnqueueMapBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 92 · function

```
void * clEnqueueMapBuffer(cl_command_queue p0,cl_mem p1,cl_bool p2,cl_map_flags p3,size_t p4,size_t p5,cl_uint p6,const cl_event * p7,cl_event * p8,cl_int * p9)
```

Возвращает результат clEnqueueMapBuffer_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает clEnqueueMapBuffer_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
```

<a id="sym-709789"></a>

## clEnqueueMapImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 95 · function

```
void * clEnqueueMapImage(cl_command_queue p0,cl_mem p1,cl_bool p2,cl_map_flags p3,const size_t * p4,const size_t * p5,size_t * p6,size_t * p7,cl_uint p8,const cl_event * p9,cl_event * p10,cl_int * p11)
```

Возвращает результат clEnqueueMapImage_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает clEnqueueMapImage_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11)
```

<a id="sym-709790"></a>

## clEnqueueMarker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 98 · function

```
cl_int clEnqueueMarker(cl_command_queue p0,cl_event * p1)
```

Возвращает результат clEnqueueMarker_pfn с аргументами p0, p1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает clEnqueueMarker_pfn(p0, p1)
```

<a id="sym-709791"></a>

## clEnqueueMarkerWithWaitList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 101 · function

```
cl_int clEnqueueMarkerWithWaitList(cl_command_queue p0,cl_uint p1,const cl_event * p2,cl_event * p3)
```

Возвращает результат clEnqueueMarkerWithWaitList_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает clEnqueueMarkerWithWaitList_pfn(p0, p1, p2, p3)
```

<a id="sym-709792"></a>

## clEnqueueMigrateMemObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 104 · function

```
cl_int clEnqueueMigrateMemObjects(cl_command_queue p0,cl_uint p1,const cl_mem * p2,cl_mem_migration_flags p3,cl_uint p4,const cl_event * p5,cl_event * p6)
```

Возвращает результат clEnqueueMigrateMemObjects_pfn с аргументами p0, p1, p2, p3, p4, p5, p6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает clEnqueueMigrateMemObjects_pfn(p0, p1, p2, p3, p4, p5, p6)
```

<a id="sym-709793"></a>

## clEnqueueNDRangeKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 107 · function

```
cl_int clEnqueueNDRangeKernel(cl_command_queue p0,cl_kernel p1,cl_uint p2,const size_t * p3,const size_t * p4,const size_t * p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueNDRangeKernel_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает clEnqueueNDRangeKernel_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709794"></a>

## clEnqueueNativeKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 110 · function

```
cl_int clEnqueueNativeKernel(cl_command_queue p0,void (CL_CALLBACK * p1)(void *),void * p2,size_t p3,cl_uint p4,const cl_mem * p5,const void ** p6,cl_uint p7,const cl_event * p8,cl_event * p9)
```

Возвращает результат clEnqueueNativeKernel_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает clEnqueueNativeKernel_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
```

<a id="sym-709795"></a>

## clEnqueueReadBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 113 · function

```
cl_int clEnqueueReadBuffer(cl_command_queue p0,cl_mem p1,cl_bool p2,size_t p3,size_t p4,void * p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueReadBuffer_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает clEnqueueReadBuffer_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709796"></a>

## clEnqueueReadBufferRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 116 · function

```
cl_int clEnqueueReadBufferRect(cl_command_queue p0,cl_mem p1,cl_bool p2,const size_t * p3,const size_t * p4,const size_t * p5,size_t p6,size_t p7,size_t p8,size_t p9,void * p10,cl_uint p11,const cl_event * p12,cl_event * p13)
```

Возвращает результат clEnqueueReadBufferRect_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает clEnqueueReadBufferRect_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13)
```

<a id="sym-709797"></a>

## clEnqueueReadImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 119 · function

```
cl_int clEnqueueReadImage(cl_command_queue p0,cl_mem p1,cl_bool p2,const size_t * p3,const size_t * p4,size_t p5,size_t p6,void * p7,cl_uint p8,const cl_event * p9,cl_event * p10)
```

Возвращает результат clEnqueueReadImage_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает clEnqueueReadImage_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
```

<a id="sym-709798"></a>

## clEnqueueTask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 122 · function

```
cl_int clEnqueueTask(cl_command_queue p0,cl_kernel p1,cl_uint p2,const cl_event * p3,cl_event * p4)
```

Возвращает результат clEnqueueTask_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает clEnqueueTask_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709799"></a>

## clEnqueueUnmapMemObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 125 · function

```
cl_int clEnqueueUnmapMemObject(cl_command_queue p0,cl_mem p1,void * p2,cl_uint p3,const cl_event * p4,cl_event * p5)
```

Возвращает результат clEnqueueUnmapMemObject_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает clEnqueueUnmapMemObject_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709800"></a>

## clEnqueueWaitForEvents

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 128 · function

```
cl_int clEnqueueWaitForEvents(cl_command_queue p0,cl_uint p1,const cl_event * p2)
```

Возвращает результат clEnqueueWaitForEvents_pfn с аргументами p0, p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает clEnqueueWaitForEvents_pfn(p0, p1, p2)
```

<a id="sym-709801"></a>

## clEnqueueWriteBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 131 · function

```
cl_int clEnqueueWriteBuffer(cl_command_queue p0,cl_mem p1,cl_bool p2,size_t p3,size_t p4,const void * p5,cl_uint p6,const cl_event * p7,cl_event * p8)
```

Возвращает результат clEnqueueWriteBuffer_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает clEnqueueWriteBuffer_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709802"></a>

## clEnqueueWriteBufferRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 134 · function

```
cl_int clEnqueueWriteBufferRect(cl_command_queue p0,cl_mem p1,cl_bool p2,const size_t * p3,const size_t * p4,const size_t * p5,size_t p6,size_t p7,size_t p8,size_t p9,const void * p10,cl_uint p11,const cl_event * p12,cl_event * p13)
```

Возвращает результат clEnqueueWriteBufferRect_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает clEnqueueWriteBufferRect_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13)
```

<a id="sym-709803"></a>

## clEnqueueWriteImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 137 · function

```
cl_int clEnqueueWriteImage(cl_command_queue p0,cl_mem p1,cl_bool p2,const size_t * p3,const size_t * p4,size_t p5,size_t p6,const void * p7,cl_uint p8,const cl_event * p9,cl_event * p10)
```

Возвращает результат clEnqueueWriteImage_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает clEnqueueWriteImage_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10)
```

<a id="sym-709804"></a>

## clFinish

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 140 · function

```
cl_int clFinish(cl_command_queue p0)
```

Возвращает результат clFinish_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает clFinish_pfn(p0)
```

<a id="sym-709805"></a>

## clFlush

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 143 · function

```
cl_int clFlush(cl_command_queue p0)
```

Возвращает результат clFlush_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает clFlush_pfn(p0)
```

<a id="sym-709806"></a>

## clGetCommandQueueInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 146 · function

```
cl_int clGetCommandQueueInfo(cl_command_queue p0,cl_command_queue_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetCommandQueueInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает clGetCommandQueueInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709807"></a>

## clGetContextInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 149 · function

```
cl_int clGetContextInfo(cl_context p0,cl_context_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetContextInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает clGetContextInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709808"></a>

## clGetDeviceIDs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 152 · function

```
cl_int clGetDeviceIDs(cl_platform_id p0,cl_device_type p1,cl_uint p2,cl_device_id * p3,cl_uint * p4)
```

Возвращает результат clGetDeviceIDs_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает clGetDeviceIDs_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709809"></a>

## clGetDeviceInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 155 · function

```
cl_int clGetDeviceInfo(cl_device_id p0,cl_device_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetDeviceInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает clGetDeviceInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709810"></a>

## clGetEventInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 158 · function

```
cl_int clGetEventInfo(cl_event p0,cl_event_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetEventInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает clGetEventInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709811"></a>

## clGetEventProfilingInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 161 · function

```
cl_int clGetEventProfilingInfo(cl_event p0,cl_profiling_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetEventProfilingInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает clGetEventProfilingInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709812"></a>

## clGetExtensionFunctionAddress

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 164 · function

```
void * clGetExtensionFunctionAddress(const char * p0)
```

Возвращает результат clGetExtensionFunctionAddress_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает clGetExtensionFunctionAddress_pfn(p0)
```

<a id="sym-709813"></a>

## clGetExtensionFunctionAddressForPlatform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 167 · function

```
void * clGetExtensionFunctionAddressForPlatform(cl_platform_id p0,const char * p1)
```

Возвращает результат clGetExtensionFunctionAddressForPlatform_pfn с аргументами p0, p1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает clGetExtensionFunctionAddressForPlatform_pfn(p0, p1)
```

<a id="sym-709814"></a>

## clGetImageInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 170 · function

```
cl_int clGetImageInfo(cl_mem p0,cl_image_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetImageInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает clGetImageInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709815"></a>

## clGetKernelArgInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 173 · function

```
cl_int clGetKernelArgInfo(cl_kernel p0,cl_uint p1,cl_kernel_arg_info p2,size_t p3,void * p4,size_t * p5)
```

Возвращает результат clGetKernelArgInfo_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает clGetKernelArgInfo_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709816"></a>

## clGetKernelInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 176 · function

```
cl_int clGetKernelInfo(cl_kernel p0,cl_kernel_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetKernelInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает clGetKernelInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709817"></a>

## clGetKernelWorkGroupInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 179 · function

```
cl_int clGetKernelWorkGroupInfo(cl_kernel p0,cl_device_id p1,cl_kernel_work_group_info p2,size_t p3,void * p4,size_t * p5)
```

Возвращает результат clGetKernelWorkGroupInfo_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает clGetKernelWorkGroupInfo_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709818"></a>

## clGetMemObjectInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 182 · function

```
cl_int clGetMemObjectInfo(cl_mem p0,cl_mem_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetMemObjectInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает clGetMemObjectInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709819"></a>

## clGetPlatformIDs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 185 · function

```
cl_int clGetPlatformIDs(cl_uint p0,cl_platform_id * p1,cl_uint * p2)
```

Возвращает результат clGetPlatformIDs_pfn с аргументами p0, p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает clGetPlatformIDs_pfn(p0, p1, p2)
```

<a id="sym-709820"></a>

## clGetPlatformInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 188 · function

```
cl_int clGetPlatformInfo(cl_platform_id p0,cl_platform_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetPlatformInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает clGetPlatformInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709821"></a>

## clGetProgramBuildInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 191 · function

```
cl_int clGetProgramBuildInfo(cl_program p0,cl_device_id p1,cl_program_build_info p2,size_t p3,void * p4,size_t * p5)
```

Возвращает результат clGetProgramBuildInfo_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает clGetProgramBuildInfo_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709822"></a>

## clGetProgramInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 194 · function

```
cl_int clGetProgramInfo(cl_program p0,cl_program_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetProgramInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает clGetProgramInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709823"></a>

## clGetSamplerInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 197 · function

```
cl_int clGetSamplerInfo(cl_sampler p0,cl_sampler_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetSamplerInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает clGetSamplerInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709824"></a>

## clGetSupportedImageFormats

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 200 · function

```
cl_int clGetSupportedImageFormats(cl_context p0,cl_mem_flags p1,cl_mem_object_type p2,cl_uint p3,cl_image_format * p4,cl_uint * p5)
```

Возвращает результат clGetSupportedImageFormats_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает clGetSupportedImageFormats_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709825"></a>

## clLinkProgram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 203 · function

```
cl_program clLinkProgram(cl_context p0,cl_uint p1,const cl_device_id * p2,const char * p3,cl_uint p4,const cl_program * p5,void (CL_CALLBACK * p6)(cl_program,void *),void * p7,cl_int * p8)
```

Возвращает результат clLinkProgram_pfn с аргументами p0, p1, p2, p3, p4, p5, p6, p7, p8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает clLinkProgram_pfn(p0, p1, p2, p3, p4, p5, p6, p7, p8)
```

<a id="sym-709826"></a>

## clReleaseCommandQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 206 · function

```
cl_int clReleaseCommandQueue(cl_command_queue p0)
```

Возвращает результат clReleaseCommandQueue_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает clReleaseCommandQueue_pfn(p0)
```

<a id="sym-709827"></a>

## clReleaseContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 209 · function

```
cl_int clReleaseContext(cl_context p0)
```

Возвращает результат clReleaseContext_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает clReleaseContext_pfn(p0)
```

<a id="sym-709828"></a>

## clReleaseDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 212 · function

```
cl_int clReleaseDevice(cl_device_id p0)
```

Возвращает результат clReleaseDevice_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает clReleaseDevice_pfn(p0)
```

<a id="sym-709829"></a>

## clReleaseEvent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 215 · function

```
cl_int clReleaseEvent(cl_event p0)
```

Возвращает результат clReleaseEvent_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает clReleaseEvent_pfn(p0)
```

<a id="sym-709830"></a>

## clReleaseKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 218 · function

```
cl_int clReleaseKernel(cl_kernel p0)
```

Возвращает результат clReleaseKernel_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает clReleaseKernel_pfn(p0)
```

<a id="sym-709831"></a>

## clReleaseMemObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 221 · function

```
cl_int clReleaseMemObject(cl_mem p0)
```

Возвращает результат clReleaseMemObject_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает clReleaseMemObject_pfn(p0)
```

<a id="sym-709832"></a>

## clReleaseProgram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 224 · function

```
cl_int clReleaseProgram(cl_program p0)
```

Возвращает результат clReleaseProgram_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает clReleaseProgram_pfn(p0)
```

<a id="sym-709833"></a>

## clReleaseSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 227 · function

```
cl_int clReleaseSampler(cl_sampler p0)
```

Возвращает результат clReleaseSampler_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает clReleaseSampler_pfn(p0)
```

<a id="sym-709834"></a>

## clRetainCommandQueue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 230 · function

```
cl_int clRetainCommandQueue(cl_command_queue p0)
```

Возвращает результат clRetainCommandQueue_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает clRetainCommandQueue_pfn(p0)
```

<a id="sym-709835"></a>

## clRetainContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 233 · function

```
cl_int clRetainContext(cl_context p0)
```

Возвращает результат clRetainContext_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает clRetainContext_pfn(p0)
```

<a id="sym-709836"></a>

## clRetainDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 236 · function

```
cl_int clRetainDevice(cl_device_id p0)
```

Возвращает результат clRetainDevice_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает clRetainDevice_pfn(p0)
```

<a id="sym-709837"></a>

## clRetainEvent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 239 · function

```
cl_int clRetainEvent(cl_event p0)
```

Возвращает результат clRetainEvent_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает clRetainEvent_pfn(p0)
```

<a id="sym-709838"></a>

## clRetainKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 242 · function

```
cl_int clRetainKernel(cl_kernel p0)
```

Возвращает результат clRetainKernel_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает clRetainKernel_pfn(p0)
```

<a id="sym-709839"></a>

## clRetainMemObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 245 · function

```
cl_int clRetainMemObject(cl_mem p0)
```

Возвращает результат clRetainMemObject_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает clRetainMemObject_pfn(p0)
```

<a id="sym-709840"></a>

## clRetainProgram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 248 · function

```
cl_int clRetainProgram(cl_program p0)
```

Возвращает результат clRetainProgram_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает clRetainProgram_pfn(p0)
```

<a id="sym-709841"></a>

## clRetainSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 251 · function

```
cl_int clRetainSampler(cl_sampler p0)
```

Возвращает результат clRetainSampler_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает clRetainSampler_pfn(p0)
```

<a id="sym-709842"></a>

## clSetEventCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 254 · function

```
cl_int clSetEventCallback(cl_event p0,cl_int p1,void (CL_CALLBACK * p2)(cl_event,cl_int,void *),void * p3)
```

Возвращает результат clSetEventCallback_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает clSetEventCallback_pfn(p0, p1, p2, p3)
```

<a id="sym-709843"></a>

## clSetKernelArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 257 · function

```
cl_int clSetKernelArg(cl_kernel p0,cl_uint p1,size_t p2,const void * p3)
```

Возвращает результат clSetKernelArg_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает clSetKernelArg_pfn(p0, p1, p2, p3)
```

<a id="sym-709844"></a>

## clSetMemObjectDestructorCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 260 · function

```
cl_int clSetMemObjectDestructorCallback(cl_mem p0,void (CL_CALLBACK * p1)(cl_mem,void *),void * p2)
```

Возвращает результат clSetMemObjectDestructorCallback_pfn с аргументами p0, p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает clSetMemObjectDestructorCallback_pfn(p0, p1, p2)
```

<a id="sym-709845"></a>

## clSetUserEventStatus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 263 · function

```
cl_int clSetUserEventStatus(cl_event p0,cl_int p1)
```

Возвращает результат clSetUserEventStatus_pfn с аргументами p0, p1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает clSetUserEventStatus_pfn(p0, p1)
```

<a id="sym-709846"></a>

## clUnloadCompiler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 266 · function

```
cl_int clUnloadCompiler()
```

Возвращает результат clUnloadCompiler_pfn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает clUnloadCompiler_pfn()
```

<a id="sym-709847"></a>

## clUnloadPlatformCompiler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 269 · function

```
cl_int clUnloadPlatformCompiler(cl_platform_id p0)
```

Возвращает результат clUnloadPlatformCompiler_pfn с аргументами p0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает clUnloadPlatformCompiler_pfn(p0)
```

<a id="sym-709848"></a>

## clWaitForEvents

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_core_wrappers.hpp, строка 272 · function

```
cl_int clWaitForEvents(cl_uint p0,const cl_event * p1)
```

Возвращает результат clWaitForEvents_pfn с аргументами p0, p1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает clWaitForEvents_pfn(p0, p1)
```

<a id="sym-709849"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 51 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateFromGLBuffer)
```

Комментарий исходника

```
generated by parser_cl.py
```

<a id="sym-709850"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 52 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateFromGLRenderbuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709851"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 53 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateFromGLTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-709852"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 54 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateFromGLTexture2D)
```

Реализация для этой записи пока не установлена.

<a id="sym-709853"></a>

## cl_mem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 55 · prototype

```
CL_RUNTIME_EXPORT cl_mem(CL_API_CALL * clCreateFromGLTexture3D)
```

Реализация для этой записи пока не установлена.

<a id="sym-709854"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 56 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueAcquireGLObjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-709855"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 57 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueReleaseGLObjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-709856"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 58 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetGLContextInfoKHR)
```

Реализация для этой записи пока не установлена.

<a id="sym-709857"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 59 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetGLObjectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709858"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl.hpp, строка 60 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clGetGLTextureInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-709859"></a>

## clCreateFromGLBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 13 · function

```
cl_mem clCreateFromGLBuffer(cl_context p0,cl_mem_flags p1,cl_GLuint p2,int * p3)
```

Возвращает результат clCreateFromGLBuffer_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает clCreateFromGLBuffer_pfn(p0, p1, p2, p3)
```

<a id="sym-709860"></a>

## clCreateFromGLRenderbuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 16 · function

```
cl_mem clCreateFromGLRenderbuffer(cl_context p0,cl_mem_flags p1,cl_GLuint p2,cl_int * p3)
```

Возвращает результат clCreateFromGLRenderbuffer_pfn с аргументами p0, p1, p2, p3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает clCreateFromGLRenderbuffer_pfn(p0, p1, p2, p3)
```

<a id="sym-709861"></a>

## clCreateFromGLTexture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 19 · function

```
cl_mem clCreateFromGLTexture(cl_context p0,cl_mem_flags p1,cl_GLenum p2,cl_GLint p3,cl_GLuint p4,cl_int * p5)
```

Возвращает результат clCreateFromGLTexture_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает clCreateFromGLTexture_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709862"></a>

## clCreateFromGLTexture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 22 · function

```
cl_mem clCreateFromGLTexture2D(cl_context p0,cl_mem_flags p1,cl_GLenum p2,cl_GLint p3,cl_GLuint p4,cl_int * p5)
```

Возвращает результат clCreateFromGLTexture2D_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает clCreateFromGLTexture2D_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709863"></a>

## clCreateFromGLTexture3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 25 · function

```
cl_mem clCreateFromGLTexture3D(cl_context p0,cl_mem_flags p1,cl_GLenum p2,cl_GLint p3,cl_GLuint p4,cl_int * p5)
```

Возвращает результат clCreateFromGLTexture3D_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает clCreateFromGLTexture3D_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709864"></a>

## clEnqueueAcquireGLObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 28 · function

```
cl_int clEnqueueAcquireGLObjects(cl_command_queue p0,cl_uint p1,const cl_mem * p2,cl_uint p3,const cl_event * p4,cl_event * p5)
```

Возвращает результат clEnqueueAcquireGLObjects_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает clEnqueueAcquireGLObjects_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709865"></a>

## clEnqueueReleaseGLObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 31 · function

```
cl_int clEnqueueReleaseGLObjects(cl_command_queue p0,cl_uint p1,const cl_mem * p2,cl_uint p3,const cl_event * p4,cl_event * p5)
```

Возвращает результат clEnqueueReleaseGLObjects_pfn с аргументами p0, p1, p2, p3, p4, p5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает clEnqueueReleaseGLObjects_pfn(p0, p1, p2, p3, p4, p5)
```

<a id="sym-709866"></a>

## clGetGLContextInfoKHR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 34 · function

```
cl_int clGetGLContextInfoKHR(const cl_context_properties * p0,cl_gl_context_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetGLContextInfoKHR_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает clGetGLContextInfoKHR_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709867"></a>

## clGetGLObjectInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 37 · function

```
cl_int clGetGLObjectInfo(cl_mem p0,cl_gl_object_type * p1,cl_GLuint * p2)
```

Возвращает результат clGetGLObjectInfo_pfn с аргументами p0, p1, p2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает clGetGLObjectInfo_pfn(p0, p1, p2)
```

<a id="sym-709868"></a>

## clGetGLTextureInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/autogenerated/opencl_gl_wrappers.hpp, строка 40 · function

```
cl_int clGetGLTextureInfo(cl_mem p0,cl_gl_texture_info p1,size_t p2,void * p3,size_t * p4)
```

Возвращает результат clGetGLTextureInfo_pfn с аргументами p0, p1, p2, p3, p4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает clGetGLTextureInfo_pfn(p0, p1, p2, p3, p4)
```

<a id="sym-709869"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/opencl_svm_20.hpp, строка 32 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clSetKernelArgSVMPointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-709870"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/opencl_svm_20.hpp, строка 37 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueSVMMemcpy)
```

Комментарий исходника

```
extern CL_RUNTIME_EXPORT void* (CL_API_CALL *clSetKernelExecInfo)(cl_kernel kernel, cl_kernel_exec_info param_name, size_t param_value_size, const void* param_value);
extern CL_RUNTIME_EXPORT cl_int (CL_API_CALL *clEnqueueSVMFree)(cl_command_queue command_queue, cl_uint num_svm_pointers, void* svm_pointers[],
void (CL_CALLBACK *pfn_free_func)(cl_command_queue queue, cl_uint num_svm_pointers, void* svm_pointers[], void* user_data), void* user_data,
cl_uint num_events_in_wait_list, const cl_event* event_wait_list, cl_event* event);
```

<a id="sym-709871"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/opencl_svm_20.hpp, строка 39 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueSVMMemFill)
```

Реализация для этой записи пока не установлена.

<a id="sym-709872"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/opencl_svm_20.hpp, строка 41 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueSVMMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-709873"></a>

## cl_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opencl/runtime/opencl_svm_20.hpp, строка 43 · prototype

```
CL_RUNTIME_EXPORT cl_int(CL_API_CALL * clEnqueueSVMUnmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-709874"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 104 · prototype

```
cv::ogl::Buffer::Buffer()
```

Комментарий исходника

```
@brief The constructors.

Creates empty ogl::Buffer object, creates ogl::Buffer object from existed buffer ( abufId
parameter), allocates memory for ogl::Buffer object or copies from host/device memory.
```

<a id="sym-709875"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 113 · prototype

```
cv::ogl::Buffer::Buffer(int arows,int acols,int atype,unsigned int abufId,bool autoRelease=false)
```

Комментарий исходника

```
@overload
@param arows Number of rows in a 2D array.
@param acols Number of columns in a 2D array.
@param atype Array type ( CV_8UC1, ..., CV_64FC4 ). See Mat for details.
@param abufId Buffer object name.
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709876"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 121 · prototype

```
cv::ogl::Buffer::Buffer(Size asize,int atype,unsigned int abufId,bool autoRelease=false)
```

Комментарий исходника

```
@overload
@param asize 2D array size.
@param atype Array type ( CV_8UC1, ..., CV_64FC4 ). See Mat for details.
@param abufId Buffer object name.
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709877"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 130 · prototype

```
cv::ogl::Buffer::Buffer(int arows,int acols,int atype,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709949)

Комментарий исходника

```
@overload
@param arows Number of rows in a 2D array.
@param acols Number of columns in a 2D array.
@param atype Array type ( CV_8UC1, ..., CV_64FC4 ). See Mat for details.
@param target Buffer usage. See cv::ogl::Buffer::Target .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709878"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 138 · prototype

```
cv::ogl::Buffer::Buffer(Size asize,int atype,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709950)

Комментарий исходника

```
@overload
@param asize 2D array size.
@param atype Array type ( CV_8UC1, ..., CV_64FC4 ). See Mat for details.
@param target Buffer usage. See cv::ogl::Buffer::Target .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709879"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 145 · prototype

```
cv::ogl::Buffer::Buffer(InputArray arr,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

Комментарий исходника

```
@overload
@param arr Input array (host or device memory, it can be Mat , cuda::GpuMat or std::vector ).
@param target Buffer usage. See cv::ogl::Buffer::Target .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709880"></a>

## cv::ogl::Buffer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 155 · prototype

```
void cv::ogl::Buffer::create(int arows,int acols,int atype,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

Комментарий исходника

```
@brief Allocates memory for ogl::Buffer object.

@param arows Number of rows in a 2D array.
@param acols Number of columns in a 2D array.
@param atype Array type ( CV_8UC1, ..., CV_64FC4 ). See Mat for details.
@param target Buffer usage. See cv::ogl::Buffer::Target .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709881"></a>

## cv::ogl::Buffer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 163 · prototype

```
void cv::ogl::Buffer::create(Size asize,int atype,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709951)

Комментарий исходника

```
@overload
@param asize 2D array size.
@param atype Array type ( CV_8UC1, ..., CV_64FC4 ). See Mat for details.
@param target Buffer usage. See cv::ogl::Buffer::Target .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709882"></a>

## cv::ogl::Buffer::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 169 · prototype

```
void cv::ogl::Buffer::release()
```

Комментарий исходника

```
@brief Decrements the reference counter and destroys the buffer object if needed.

The function will call setAutoRelease(true) .
```

<a id="sym-709883"></a>

## cv::ogl::Buffer::setAutoRelease

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 180 · prototype

```
void cv::ogl::Buffer::setAutoRelease(bool flag)
```

Комментарий исходника

```
@brief Sets auto release mode.

The lifetime of the OpenGL object is tied to the lifetime of the context. If OpenGL context was
bound to a window it could be released at any time (user can close a window). If object's destructor
is called after destruction of the context it will cause an error. Thus ogl::Buffer doesn't destroy
OpenGL object in destructor by default (all OpenGL resources will be released with OpenGL context).
This function can force ogl::Buffer destructor to destroy OpenGL object.
@param flag Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709884"></a>

## cv::ogl::Buffer::copyFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 187 · prototype

```
void cv::ogl::Buffer::copyFrom(InputArray arr,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

Комментарий исходника

```
@brief Copies from host/device memory to OpenGL buffer.
@param arr Input array (host or device memory, it can be Mat , cuda::GpuMat or std::vector ).
@param target Buffer usage. See cv::ogl::Buffer::Target .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709885"></a>

## cv::ogl::Buffer::copyFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 190 · prototype

```
void cv::ogl::Buffer::copyFrom(InputArray arr,cuda::Stream & stream,Target target=ARRAY_BUFFER,bool autoRelease=false)
```

Комментарий исходника

```
@overload
```

<a id="sym-709886"></a>

## cv::ogl::Buffer::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 197 · prototype

```
void cv::ogl::Buffer::copyTo(OutputArray arr) const
```

Комментарий исходника

```
@brief Copies from OpenGL buffer to host/device memory or another OpenGL buffer object.

@param arr Destination array (host or device memory, can be Mat , cuda::GpuMat , std::vector or
ogl::Buffer ).
```

<a id="sym-709887"></a>

## cv::ogl::Buffer::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 200 · prototype

```
void cv::ogl::Buffer::copyTo(OutputArray arr,cuda::Stream & stream) const
```

Комментарий исходника

```
@overload
```

<a id="sym-709888"></a>

## cv::ogl::Buffer::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 207 · prototype

```
Buffer cv::ogl::Buffer::clone(Target target=ARRAY_BUFFER,bool autoRelease=false) const
```

Комментарий исходника

```
@brief Creates a full copy of the buffer object and the underlying data.

@param target Buffer usage for destination buffer.
@param autoRelease Auto release mode for destination buffer.
```

<a id="sym-709889"></a>

## cv::ogl::Buffer::bind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 213 · prototype

```
void cv::ogl::Buffer::bind(Target target) const
```

Комментарий исходника

```
@brief Binds OpenGL buffer to the specified buffer binding point.

@param target Binding point. See cv::ogl::Buffer::Target .
```

<a id="sym-709890"></a>

## cv::ogl::Buffer::unbind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 219 · prototype

```
void cv::ogl::Buffer::unbind(Target target)
```

Комментарий исходника

```
@brief Unbind any buffers from the specified binding point.

@param target Binding point. See cv::ogl::Buffer::Target .
```

<a id="sym-709891"></a>

## cv::ogl::Buffer::mapHost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 236 · prototype

```
Mat cv::ogl::Buffer::mapHost(Access access)
```

Комментарий исходника

```
@brief Maps OpenGL buffer to host memory.

mapHost maps to the client's address space the entire data store of the buffer object. The data can
then be directly read and/or written relative to the returned pointer, depending on the specified
access policy.

A mapped data store must be unmapped with ogl::Buffer::unmapHost before its buffer object is used.

This operation can lead to memory transfers between host and device.

Only one buffer object can be mapped at a time.
@param access Access policy, indicating whether it will be possible to read from, write to, or both
read from and write to the buffer object's mapped data store. The symbolic constant must be
ogl::Buffer::READ_ONLY , ogl::Buffer::WRITE_ONLY or ogl::Buffer::READ_WRITE .
```

<a id="sym-709892"></a>

## cv::ogl::Buffer::unmapHost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 240 · prototype

```
void cv::ogl::Buffer::unmapHost()
```

Комментарий исходника

```
@brief Unmaps OpenGL buffer.
```

<a id="sym-709893"></a>

## cv::ogl::Buffer::mapDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 243 · prototype

```
cuda::GpuMat cv::ogl::Buffer::mapDevice()
```

Комментарий исходника

```
! map to device memory (blocking)
```

<a id="sym-709894"></a>

## cv::ogl::Buffer::unmapDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 244 · prototype

```
void cv::ogl::Buffer::unmapDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-709895"></a>

## cv::ogl::Buffer::mapDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 252 · prototype

```
cuda::GpuMat cv::ogl::Buffer::mapDevice(cuda::Stream & stream)
```

Комментарий исходника

```
@brief Maps OpenGL buffer to CUDA device memory.

This operation doesn't copy data. Several buffer objects can be mapped to CUDA memory at a time.

A mapped data store must be unmapped with ogl::Buffer::unmapDevice before its buffer object is used.
```

<a id="sym-709896"></a>

## cv::ogl::Buffer::unmapDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 256 · prototype

```
void cv::ogl::Buffer::unmapDevice(cuda::Stream & stream)
```

Комментарий исходника

```
@brief Unmaps OpenGL buffer.
```

<a id="sym-709897"></a>

## cv::ogl::Buffer::rows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 258 · prototype

```
int cv::ogl::Buffer::rows() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709952)

<a id="sym-709898"></a>

## cv::ogl::Buffer::cols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 259 · prototype

```
int cv::ogl::Buffer::cols() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709953)

<a id="sym-709899"></a>

## cv::ogl::Buffer::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 260 · prototype

```
Size cv::ogl::Buffer::size() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709954)

<a id="sym-709900"></a>

## cv::ogl::Buffer::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 261 · prototype

```
bool cv::ogl::Buffer::empty() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709955)

<a id="sym-709901"></a>

## cv::ogl::Buffer::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 263 · prototype

```
int cv::ogl::Buffer::type() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709956)

<a id="sym-709902"></a>

## cv::ogl::Buffer::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 264 · prototype

```
int cv::ogl::Buffer::depth() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709957)

<a id="sym-709903"></a>

## cv::ogl::Buffer::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 265 · prototype

```
int cv::ogl::Buffer::channels() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709958)

<a id="sym-709904"></a>

## cv::ogl::Buffer::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 266 · prototype

```
int cv::ogl::Buffer::elemSize() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709959)

<a id="sym-709905"></a>

## cv::ogl::Buffer::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 267 · prototype

```
int cv::ogl::Buffer::elemSize1() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709960)

<a id="sym-709906"></a>

## cv::ogl::Buffer::bufId

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 270 · prototype

```
unsigned int cv::ogl::Buffer::bufId() const
```

Комментарий исходника

```
! get OpenGL opject id
```

<a id="sym-709907"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 301 · prototype

```
cv::ogl::Texture2D::Texture2D()
```

Комментарий исходника

```
@brief The constructors.

Creates empty ogl::Texture2D object, allocates memory for ogl::Texture2D object or copies from
host/device memory.
```

<a id="sym-709908"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 304 · prototype

```
cv::ogl::Texture2D::Texture2D(int arows,int acols,Format aformat,unsigned int atexId,bool autoRelease=false)
```

Комментарий исходника

```
@overload
```

<a id="sym-709909"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 307 · prototype

```
cv::ogl::Texture2D::Texture2D(Size asize,Format aformat,unsigned int atexId,bool autoRelease=false)
```

Комментарий исходника

```
@overload
```

<a id="sym-709910"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 315 · prototype

```
cv::ogl::Texture2D::Texture2D(int arows,int acols,Format aformat,bool autoRelease=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709961)

Комментарий исходника

```
@overload
@param arows Number of rows.
@param acols Number of columns.
@param aformat Image format. See cv::ogl::Texture2D::Format .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709911"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 322 · prototype

```
cv::ogl::Texture2D::Texture2D(Size asize,Format aformat,bool autoRelease=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709962)

Комментарий исходника

```
@overload
@param asize 2D array size.
@param aformat Image format. See cv::ogl::Texture2D::Format .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709912"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 328 · prototype

```
cv::ogl::Texture2D::Texture2D(InputArray arr,bool autoRelease=false)
```

Комментарий исходника

```
@overload
@param arr Input array (host or device memory, it can be Mat , cuda::GpuMat or ogl::Buffer ).
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709913"></a>

## cv::ogl::Texture2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 337 · prototype

```
void cv::ogl::Texture2D::create(int arows,int acols,Format aformat,bool autoRelease=false)
```

Комментарий исходника

```
@brief Allocates memory for ogl::Texture2D object.

@param arows Number of rows.
@param acols Number of columns.
@param aformat Image format. See cv::ogl::Texture2D::Format .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709914"></a>

## cv::ogl::Texture2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 343 · prototype

```
void cv::ogl::Texture2D::create(Size asize,Format aformat,bool autoRelease=false)
```

[Разбор связанной реализации](symbols-0710.md#sym-709963)

Комментарий исходника

```
@overload
@param asize 2D array size.
@param aformat Image format. See cv::ogl::Texture2D::Format .
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709915"></a>

## cv::ogl::Texture2D::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 349 · prototype

```
void cv::ogl::Texture2D::release()
```

Комментарий исходника

```
@brief Decrements the reference counter and destroys the texture object if needed.

The function will call setAutoRelease(true) .
```

<a id="sym-709916"></a>

## cv::ogl::Texture2D::setAutoRelease

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 361 · prototype

```
void cv::ogl::Texture2D::setAutoRelease(bool flag)
```

Комментарий исходника

```
@brief Sets auto release mode.

@param flag Auto release mode (if true, release will be called in object's destructor).

The lifetime of the OpenGL object is tied to the lifetime of the context. If OpenGL context was
bound to a window it could be released at any time (user can close a window). If object's destructor
is called after destruction of the context it will cause an error. Thus ogl::Texture2D doesn't
destroy OpenGL object in destructor by default (all OpenGL resources will be released with OpenGL
context). This function can force ogl::Texture2D destructor to destroy OpenGL object.
```

<a id="sym-709917"></a>

## cv::ogl::Texture2D::copyFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 368 · prototype

```
void cv::ogl::Texture2D::copyFrom(InputArray arr,bool autoRelease=false)
```

Комментарий исходника

```
@brief Copies from host/device memory to OpenGL texture.

@param arr Input array (host or device memory, it can be Mat , cuda::GpuMat or ogl::Buffer ).
@param autoRelease Auto release mode (if true, release will be called in object's destructor).
```

<a id="sym-709918"></a>

## cv::ogl::Texture2D::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 377 · prototype

```
void cv::ogl::Texture2D::copyTo(OutputArray arr,int ddepth=CV_32F,bool autoRelease=false) const
```

Комментарий исходника

```
@brief Copies from OpenGL texture to host/device memory or another OpenGL texture object.

@param arr Destination array (host or device memory, can be Mat , cuda::GpuMat , ogl::Buffer or
ogl::Texture2D ).
@param ddepth Destination depth.
@param autoRelease Auto release mode for destination buffer (if arr is OpenGL buffer or texture).
```

<a id="sym-709919"></a>

## cv::ogl::Texture2D::bind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 381 · prototype

```
void cv::ogl::Texture2D::bind() const
```

Комментарий исходника

```
@brief Binds texture to current active texture unit for GL_TEXTURE_2D target.
```

<a id="sym-709920"></a>

## cv::ogl::Texture2D::rows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 383 · prototype

```
int cv::ogl::Texture2D::rows() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709964)

<a id="sym-709921"></a>

## cv::ogl::Texture2D::cols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 384 · prototype

```
int cv::ogl::Texture2D::cols() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709965)

<a id="sym-709922"></a>

## cv::ogl::Texture2D::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 385 · prototype

```
Size cv::ogl::Texture2D::size() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709966)

<a id="sym-709923"></a>

## cv::ogl::Texture2D::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 386 · prototype

```
bool cv::ogl::Texture2D::empty() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709967)

<a id="sym-709924"></a>

## cv::ogl::Texture2D::format

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 388 · prototype

```
Format cv::ogl::Texture2D::format() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709968)

<a id="sym-709925"></a>

## cv::ogl::Texture2D::texId

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 391 · prototype

```
unsigned int cv::ogl::Texture2D::texId() const
```

Комментарий исходника

```
! get OpenGL opject id
```

<a id="sym-709926"></a>

## cv::ogl::Arrays::Arrays

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 411 · prototype

```
cv::ogl::Arrays::Arrays()
```

[Разбор связанной реализации](symbols-0710.md#sym-709969)

Комментарий исходника

```
@brief Default constructor
```

<a id="sym-709927"></a>

## cv::ogl::Arrays::setVertexArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 416 · prototype

```
void cv::ogl::Arrays::setVertexArray(InputArray vertex)
```

Комментарий исходника

```
@brief Sets an array of vertex coordinates.
@param vertex array with vertex coordinates, can be both host and device memory.
```

<a id="sym-709928"></a>

## cv::ogl::Arrays::resetVertexArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 420 · prototype

```
void cv::ogl::Arrays::resetVertexArray()
```

Комментарий исходника

```
@brief Resets vertex coordinates.
```

<a id="sym-709929"></a>

## cv::ogl::Arrays::setColorArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 425 · prototype

```
void cv::ogl::Arrays::setColorArray(InputArray color)
```

Комментарий исходника

```
@brief Sets an array of vertex colors.
@param color array with vertex colors, can be both host and device memory.
```

<a id="sym-709930"></a>

## cv::ogl::Arrays::resetColorArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 429 · prototype

```
void cv::ogl::Arrays::resetColorArray()
```

Комментарий исходника

```
@brief Resets vertex colors.
```

<a id="sym-709931"></a>

## cv::ogl::Arrays::setNormalArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 434 · prototype

```
void cv::ogl::Arrays::setNormalArray(InputArray normal)
```

Комментарий исходника

```
@brief Sets an array of vertex normals.
@param normal array with vertex normals, can be both host and device memory.
```

<a id="sym-709932"></a>

## cv::ogl::Arrays::resetNormalArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 438 · prototype

```
void cv::ogl::Arrays::resetNormalArray()
```

Комментарий исходника

```
@brief Resets vertex normals.
```

<a id="sym-709933"></a>

## cv::ogl::Arrays::setTexCoordArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 443 · prototype

```
void cv::ogl::Arrays::setTexCoordArray(InputArray texCoord)
```

Комментарий исходника

```
@brief Sets an array of vertex texture coordinates.
@param texCoord array with vertex texture coordinates, can be both host and device memory.
```

<a id="sym-709934"></a>

## cv::ogl::Arrays::resetTexCoordArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 447 · prototype

```
void cv::ogl::Arrays::resetTexCoordArray()
```

Комментарий исходника

```
@brief Resets vertex texture coordinates.
```

<a id="sym-709935"></a>

## cv::ogl::Arrays::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 451 · prototype

```
void cv::ogl::Arrays::release()
```

Комментарий исходника

```
@brief Releases all inner buffers.
```

<a id="sym-709936"></a>

## cv::ogl::Arrays::setAutoRelease

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 456 · prototype

```
void cv::ogl::Arrays::setAutoRelease(bool flag)
```

Комментарий исходника

```
@brief Sets auto release mode all inner buffers.
@param flag Auto release mode.
```

<a id="sym-709937"></a>

## cv::ogl::Arrays::bind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 460 · prototype

```
void cv::ogl::Arrays::bind() const
```

Комментарий исходника

```
@brief Binds all vertex arrays.
```

<a id="sym-709938"></a>

## cv::ogl::Arrays::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 464 · prototype

```
int cv::ogl::Arrays::size() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709970)

Комментарий исходника

```
@brief Returns the vertex count.
```

<a id="sym-709939"></a>

## cv::ogl::Arrays::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 465 · prototype

```
bool cv::ogl::Arrays::empty() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709971)

<a id="sym-709940"></a>

## cv::ogl::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 496 · prototype

```
CV_EXPORTS void cv::ogl::render(const Texture2D & tex,Rect_<double> wndRect=Rect_<double> (0.0,0.0,1.0,1.0),Rect_<double> texRect=Rect_<double> (0.0,0.0,1.0,1.0))
```

Комментарий исходника

```
@brief Render OpenGL texture or primitives.
@param tex Texture to draw.
@param wndRect Region of window, where to draw a texture (normalized coordinates).
@param texRect Region of texture to draw (normalized coordinates).
```

<a id="sym-709941"></a>

## cv::ogl::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 505 · prototype

```
CV_EXPORTS void cv::ogl::render(const Arrays & arr,int mode=POINTS,Scalar color=Scalar::all (255))
```

Комментарий исходника

```
@overload
@param arr Array of privitives vertices.
@param mode Render mode. One of cv::ogl::RenderModes
@param color Color for all vertices. Will be used if arr doesn't contain color array.
```

<a id="sym-709942"></a>

## cv::ogl::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 513 · prototype

```
CV_EXPORTS void cv::ogl::render(const Arrays & arr,InputArray indices,int mode=POINTS,Scalar color=Scalar::all (255))
```

Комментарий исходника

```
@overload
@param arr Array of privitives vertices.
@param indices Array of vertices indices (host or device memory).
@param mode Render mode. One of cv::ogl::RenderModes
@param color Color for all vertices. Will be used if arr doesn't contain color array.
```

<a id="sym-709943"></a>

## cv::ogl::ocl::initializeContextFromGL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 524 · prototype

```
CV_EXPORTS Context & cv::ogl::ocl::initializeContextFromGL()
```

Комментарий исходника

```
@brief Creates OpenCL context from GL.
@return Returns reference to OpenCL Context
```

<a id="sym-709944"></a>

## cv::ogl::convertToGLTexture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 532 · prototype

```
CV_EXPORTS void cv::ogl::convertToGLTexture2D(InputArray src,Texture2D & texture)
```

Комментарий исходника

```
@brief Converts InputArray to Texture2D object.
@param src     - source InputArray.
@param texture - destination Texture2D object.
```

<a id="sym-709945"></a>

## cv::ogl::convertFromGLTexture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 538 · prototype

```
CV_EXPORTS void cv::ogl::convertFromGLTexture2D(const Texture2D & texture,OutputArray dst)
```

Комментарий исходника

```
@brief Converts Texture2D object to OutputArray.
@param texture - source Texture2D object.
@param dst     - destination OutputArray.
```

<a id="sym-709946"></a>

## cv::ogl::mapGLBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 551 · prototype

```
CV_EXPORTS UMat cv::ogl::mapGLBuffer(const Buffer & buffer,AccessFlag accessFlags=ACCESS_READ|ACCESS_WRITE)
```

Комментарий исходника

```
@brief Maps Buffer object to process on CL side (convert to UMat).

Function creates CL buffer from GL one, and then constructs UMat that can be used
to process buffer data with OpenCV functions. Note that in current implementation
UMat constructed this way doesn't own corresponding GL buffer object, so it is
the user responsibility to close down CL/GL buffers relationships by explicitly
calling unmapGLBuffer() function.
@param buffer      - source Buffer object.
@param accessFlags - data access flags (ACCESS_READ|ACCESS_WRITE).
@return Returns UMat object
```

<a id="sym-709947"></a>

## cv::ogl::unmapGLBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 559 · prototype

```
CV_EXPORTS void cv::ogl::unmapGLBuffer(UMat & u)
```

Комментарий исходника

```
@brief Unmaps Buffer object (releases UMat, previously mapped from Buffer).

Function must be called explicitly by the user for each UMat previously constructed
by the call to mapGLBuffer() function.
@param u           - source UMat, created by mapGLBuffer().
```

<a id="sym-709948"></a>

## cv::cuda::setGlDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 572 · prototype

```
CV_EXPORTS void cv::cuda::setGlDevice(int device=0)
```

Комментарий исходника

```
@brief Sets a CUDA device and initializes it for the current thread with OpenGL interoperability.

This function should be explicitly called after OpenGL context creation and before any CUDA calls.
@param device System index of a CUDA device starting with 0.
@ingroup core_opengl
```

<a id="sym-709949"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 583 · function

```
cv::ogl::Buffer::Buffer(int arows,int acols,int atype,Target target,bool autoRelease)
```

Передаёт управление create с аргументами arows, acols, atype, target, autoRelease. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 583–586

```
585 Вызывает create(arows, acols, atype, target, autoRelease)
```

<a id="sym-709950"></a>

## cv::ogl::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 589 · function

```
cv::ogl::Buffer::Buffer(Size asize,int atype,Target target,bool autoRelease)
```

Передаёт управление create с аргументами asize, atype, target, autoRelease. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 589–592

```
591 Вызывает create(asize, atype, target, autoRelease)
```

<a id="sym-709951"></a>

## cv::ogl::Buffer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 595 · function

```
void cv::ogl::Buffer::create(Size asize,int atype,Target target,bool autoRelease)
```

Передаёт управление create с аргументами asize.height, asize.width, atype, target, autoRelease. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 595–598

```
597 Вызывает create(asize.height, asize.width, atype, target, autoRelease)
```

<a id="sym-709952"></a>

## cv::ogl::Buffer::rows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 601 · function

```
int cv::ogl::Buffer::rows() const
```

Границы Ctags · строки 601–604

```
603 Возвращает rows_
```

<a id="sym-709953"></a>

## cv::ogl::Buffer::cols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 607 · function

```
int cv::ogl::Buffer::cols() const
```

Границы Ctags · строки 607–610

```
609 Возвращает cols_
```

<a id="sym-709954"></a>

## cv::ogl::Buffer::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 613 · function

```
cv::Size cv::ogl::Buffer::size() const
```

Возвращает результат Size с аргументами cols_, rows_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 613–616

```
615 Возвращает Size(cols_, rows_)
```

<a id="sym-709955"></a>

## cv::ogl::Buffer::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 619 · function

```
bool cv::ogl::Buffer::empty() const
```

Границы Ctags · строки 619–622

```
621 Возвращает rows_ == 0 || cols_ == 0
```

<a id="sym-709956"></a>

## cv::ogl::Buffer::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 625 · function

```
int cv::ogl::Buffer::type() const
```

Границы Ctags · строки 625–628

```
627 Возвращает type_
```

<a id="sym-709957"></a>

## cv::ogl::Buffer::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 631 · function

```
int cv::ogl::Buffer::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами type_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 631–634

```
633 Возвращает CV_MAT_DEPTH(type_)
```

<a id="sym-709958"></a>

## cv::ogl::Buffer::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 637 · function

```
int cv::ogl::Buffer::channels() const
```

Возвращает результат CV_MAT_CN с аргументами type_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 637–640

```
639 Возвращает CV_MAT_CN(type_)
```

<a id="sym-709959"></a>

## cv::ogl::Buffer::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 643 · function

```
int cv::ogl::Buffer::elemSize() const
```

Возвращает результат CV_ELEM_SIZE с аргументами type_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 643–646

```
645 Возвращает CV_ELEM_SIZE(type_)
```

<a id="sym-709960"></a>

## cv::ogl::Buffer::elemSize1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 649 · function

```
int cv::ogl::Buffer::elemSize1() const
```

Возвращает результат CV_ELEM_SIZE1 с аргументами type_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 649–652

```
651 Возвращает CV_ELEM_SIZE1(type_)
```

<a id="sym-709961"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 657 · function

```
cv::ogl::Texture2D::Texture2D(int arows,int acols,Format aformat,bool autoRelease)
```

Передаёт управление create с аргументами arows, acols, aformat, autoRelease. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 657–660

```
659 Вызывает create(arows, acols, aformat, autoRelease)
```

<a id="sym-709962"></a>

## cv::ogl::Texture2D::Texture2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 663 · function

```
cv::ogl::Texture2D::Texture2D(Size asize,Format aformat,bool autoRelease)
```

Передаёт управление create с аргументами asize, aformat, autoRelease. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 663–666

```
665 Вызывает create(asize, aformat, autoRelease)
```

<a id="sym-709963"></a>

## cv::ogl::Texture2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 669 · function

```
void cv::ogl::Texture2D::create(Size asize,Format aformat,bool autoRelease)
```

Передаёт управление create с аргументами asize.height, asize.width, aformat, autoRelease. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 669–672

```
671 Вызывает create(asize.height, asize.width, aformat, autoRelease)
```

<a id="sym-709964"></a>

## cv::ogl::Texture2D::rows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 675 · function

```
int cv::ogl::Texture2D::rows() const
```

Границы Ctags · строки 675–678

```
677 Возвращает rows_
```

<a id="sym-709965"></a>

## cv::ogl::Texture2D::cols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 681 · function

```
int cv::ogl::Texture2D::cols() const
```

Границы Ctags · строки 681–684

```
683 Возвращает cols_
```

<a id="sym-709966"></a>

## cv::ogl::Texture2D::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 687 · function

```
cv::Size cv::ogl::Texture2D::size() const
```

Возвращает результат Size с аргументами cols_, rows_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 687–690

```
689 Возвращает Size(cols_, rows_)
```

<a id="sym-709967"></a>

## cv::ogl::Texture2D::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 693 · function

```
bool cv::ogl::Texture2D::empty() const
```

Границы Ctags · строки 693–696

```
695 Возвращает rows_ == 0 || cols_ == 0
```

<a id="sym-709968"></a>

## cv::ogl::Texture2D::format

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 699 · function

```
cv::ogl::Texture2D::Format cv::ogl::Texture2D::format() const
```

Границы Ctags · строки 699–702

```
701 Возвращает format_
```

<a id="sym-709969"></a>

## cv::ogl::Arrays::Arrays

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 707 · function

```
cv::ogl::Arrays::Arrays()
```

Границы Ctags · строки 707–709

```
708 Пустое тело функции.
```

<a id="sym-709970"></a>

## cv::ogl::Arrays::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 712 · function

```
int cv::ogl::Arrays::size() const
```

Границы Ctags · строки 712–715

```
714 Возвращает size_
```

<a id="sym-709971"></a>

## cv::ogl::Arrays::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/opengl.hpp, строка 718 · function

```
bool cv::ogl::Arrays::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

Границы Ctags · строки 718–721

```
720 Возвращает size_ == 0
```

<a id="sym-709972"></a>

## cv::internal::Matx_FastInvOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 76 · function

```
bool cv::internal::Matx_FastInvOp::operator ()(const Matx<_Tp,m,n> & a,Matx<_Tp,n,m> & b,int method) const
```

AST · строки 76–79

```
78 Возвращает invert(a, b, method) != 0
```

<a id="sym-709973"></a>

## cv::internal::Matx_FastInvOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 84 · function

```
bool cv::internal::Matx_FastInvOp::operator ()(const Matx<_Tp,m,m> & a,Matx<_Tp,m,m> & b,int method) const
```

AST · строки 84–103

```
86 Если (method == DECOMP_LU || method == DECOMP_CHOLESKY)
88   Объявляет — Matx<_Tp, m, m> temp = a;
91   Цикл — for (int i = 0; i < m; i++)
92     Записывает в b(i, i) значение (_Tp)1
94   Если (method == DECOMP_CHOLESKY)
95     Возвращает Cholesky(temp.val, m*sizeof(_Tp), m, b.val, m*sizeof(_Tp), m)
97   Возвращает LU(temp.val, m*sizeof(_Tp), m, b.val, m*sizeof(_Tp), m) != 0
99 Иначе
101   Возвращает invert(a, b, method) != 0
```

<a id="sym-709974"></a>

## cv::internal::Matx_FastInvOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 108 · function

```
bool cv::internal::Matx_FastInvOp::operator ()(const Matx<_Tp,2,2> & a,Matx<_Tp,2,2> & b,int) const
```

AST · строки 108–119

```
110 Объявляет — _Tp d = (_Tp)determinant(a);
111 Если (d == 0)
112   Возвращает false
113 Записывает в d значение 1/d
114 Записывает в b(1,1) значение a(0,0)*d
115 Записывает в b(0,0) значение a(1,1)*d
116 Записывает в b(0,1) значение -a(0,1)*d
117 Записывает в b(1,0) значение -a(1,0)*d
118 Возвращает true
```

<a id="sym-709975"></a>

## cv::internal::Matx_FastInvOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 124 · function

```
bool cv::internal::Matx_FastInvOp::operator ()(const Matx<_Tp,3,3> & a,Matx<_Tp,3,3> & b,int) const
```

AST · строки 124–142

```
126 Объявляет — _Tp d = (_Tp)determinant(a);
127 Если (d == 0)
128   Возвращает false
129 Записывает в d значение 1/d
130 Записывает в b(0,0) значение (a(1,1) * a(2,2) - a(1,2) * a(2,1)) * d
131 Записывает в b(0,1) значение (a(0,2) * a(2,1) - a(0,1) * a(2,2)) * d
132 Записывает в b(0,2) значение (a(0,1) * a(1,2) - a(0,2) * a(1,1)) * d
134 Записывает в b(1,0) значение (a(1,2) * a(2,0) - a(1,0) * a(2,2)) * d
135 Записывает в b(1,1) значение (a(0,0) * a(2,2) - a(0,2) * a(2,0)) * d
136 Записывает в b(1,2) значение (a(0,2) * a(1,0) - a(0,0) * a(1,2)) * d
138 Записывает в b(2,0) значение (a(1,0) * a(2,1) - a(1,1) * a(2,0)) * d
139 Записывает в b(2,1) значение (a(0,1) * a(2,0) - a(0,0) * a(2,1)) * d
140 Записывает в b(2,2) значение (a(0,0) * a(1,1) - a(0,1) * a(1,0)) * d
141 Возвращает true
```

<a id="sym-709976"></a>

## cv::internal::Matx_FastSolveOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 148 · function

```
bool cv::internal::Matx_FastSolveOp::operator ()(const Matx<_Tp,m,l> & a,const Matx<_Tp,m,n> & b,Matx<_Tp,l,n> & x,int method) const
```

Возвращает результат cv::solve с аргументами a, b, x, method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–152

```
151 Возвращает cv::solve(a, b, x, method)
```

<a id="sym-709977"></a>

## cv::internal::Matx_FastSolveOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 157 · function

```
bool cv::internal::Matx_FastSolveOp::operator ()(const Matx<_Tp,m,m> & a,const Matx<_Tp,m,n> & b,Matx<_Tp,m,n> & x,int method) const
```

AST · строки 157–173

```
160 Если (method == DECOMP_LU || method == DECOMP_CHOLESKY)
162   Объявляет — Matx<_Tp, m, m> temp = a;
163   Записывает в x значение b
164   Если ( method == DECOMP_CHOLESKY )
165     Возвращает Cholesky(temp.val, m*sizeof(_Tp), m, x.val, n*sizeof(_Tp), n)
167   Возвращает LU(temp.val, m*sizeof(_Tp), m, x.val, n*sizeof(_Tp), n) != 0
169 Иначе
171   Возвращает cv::solve(a, b, x, method)
```

<a id="sym-709978"></a>

## cv::internal::Matx_FastSolveOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 178 · function

```
bool cv::internal::Matx_FastSolveOp::operator ()(const Matx<_Tp,2,2> & a,const Matx<_Tp,2,1> & b,Matx<_Tp,2,1> & x,int) const
```

AST · строки 178–188

```
181 Объявляет — _Tp d = (_Tp)determinant(a);
182 Если (d == 0)
183   Возвращает false
184 Записывает в d значение 1/d
185 Записывает в x(0) значение (b(0)*a(1,1) - b(1)*a(0,1))*d
186 Записывает в x(1) значение (b(1)*a(0,0) - b(0)*a(1,0))*d
187 Возвращает true
```

<a id="sym-709979"></a>

## cv::internal::Matx_FastSolveOp::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 193 · function

```
bool cv::internal::Matx_FastSolveOp::operator ()(const Matx<_Tp,3,3> & a,const Matx<_Tp,3,1> & b,Matx<_Tp,3,1> & x,int) const
```

AST · строки 193–212

```
196 Объявляет — _Tp d = (_Tp)determinant(a);
197 Если (d == 0)
198   Возвращает false
199 Записывает в d значение 1/d
200 Записывает в x(0) значение d*(b(0)*(a(1,1)*a(2,2) - a(1,2)*a(2,1)) - a(0,1)*(b(1)*a(2,2) - a(1,2)*b(2)) + a(0,2)*(b(1)*a(2,1) - a(1,1)*b(2)))
204 Записывает в x(1) значение d*(a(0,0)*(b(1)*a(2,2) - a(1,2)*b(2)) - b(0)*(a(1,0)*a(2,2) - a(1,2)*a(2,0)) + a(0,2)*(a(1,0)*b(2) - b(1)*a(2,0)))
208 Записывает в x(2) значение d*(a(0,0)*(a(1,1)*b(2) - b(1)*a(2,1)) - a(0,1)*(a(1,0)*b(2) - b(1)*a(2,0)) + b(0)*(a(1,0)*a(2,1) - a(1,1)*a(2,0)))
211 Возвращает true
```

<a id="sym-709980"></a>

## cv::Matx::randu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 218 · function

```
Matx<_Tp,m,n> cv::Matx::randu(_Tp a,_Tp b)
```

AST · строки 218–223

```
220 Объявляет — Matx<_Tp,m,n> M;
221 Вызывает cv::randu(M, Scalar(a), Scalar(b))
222 Возвращает M
```

<a id="sym-709981"></a>

## cv::Matx::randn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 226 · function

```
Matx<_Tp,m,n> cv::Matx::randn(_Tp a,_Tp b)
```

AST · строки 226–231

```
228 Объявляет — Matx<_Tp,m,n> M;
229 Вызывает cv::randn(M, Scalar(a), Scalar(b))
230 Возвращает M
```

<a id="sym-709982"></a>

## cv::Matx::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 234 · function

```
Matx<_Tp,n,m> cv::Matx::inv(int method,bool * p_is_ok) const
```

AST · строки 234–240

```
236 Объявляет — Matx<_Tp, n, m> b;
237 Объявляет — bool ok = cv::internal::Matx_FastInvOp<_Tp, m, n>()(*this, b, method);
238 Если (p_is_ok)
238   Записывает в *p_is_ok значение ok
239 Возвращает ok ? b : Matx<_Tp, n, m>::zeros()
```

<a id="sym-709983"></a>

## cv::Matx::solve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 243 · function

```
Matx<_Tp,n,l> cv::Matx::solve(const Matx<_Tp,m,l> & rhs,int method) const
```

AST · строки 243–248

```
245 Объявляет — Matx<_Tp, n, l> x;
246 Объявляет — bool ok = cv::internal::Matx_FastSolveOp<_Tp, m, n, l>()(*this, rhs, x, method);
247 Возвращает ok ? x : Matx<_Tp, n, l>::zeros()
```

<a id="sym-709984"></a>

## cv::SVD::SVD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 334 · function

```
cv::SVD::SVD()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-709985"></a>

## cv::SVD::SVD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 335 · function

```
cv::SVD::SVD(InputArray m,int flags)
```

AST с фрагментами · строки 335–335

```
335 Фрагмент с неоднозначным синтаксисом — operator ()(m, flags)
335 Операция — ;
```

<a id="sym-709986"></a>

## cv::SVD::solveZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 336 · function

```
void cv::SVD::solveZ(InputArray m,OutputArray _dst)
```

AST · строки 336–343

```
338 Объявляет — Mat mtx = m.getMat();
339 Объявляет — SVD svd(mtx, (mtx.rows >= mtx.cols ? 0 : SVD::FULL_UV));
340 Вызывает _dst.create(svd.vt.cols, 1, svd.vt.type())
341 Объявляет — Mat dst = _dst.getMat();
342 Вызывает svd.vt.row(svd.vt.rows-1).reshape(1,svd.vt.cols).copyTo(dst)
```

<a id="sym-709987"></a>

## cv::SVD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 346 · function

```
void cv::SVD::compute(const Matx<_Tp,m,n> & a,Matx<_Tp,nm,1> & w,Matx<_Tp,m,nm> & u,Matx<_Tp,n,nm> & vt)
```

AST · строки 346–352

```
348 Вызывает CV_StaticAssert( nm == MIN(m, n), "Invalid size of output vector.")
349 Объявляет — Mat _a(a, false), _u(u, false), _w(w, false), _vt(vt, false);
350 Вызывает SVD::compute(_a, _w, _u, _vt)
351 Вызывает CV_Assert(_w.data == (uchar*)&w.val[0] && _u.data == (uchar*)&u.val[0] && _vt.data == (uchar*)&vt.val[0])
```

<a id="sym-709988"></a>

## cv::SVD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 355 · function

```
void cv::SVD::compute(const Matx<_Tp,m,n> & a,Matx<_Tp,nm,1> & w)
```

AST · строки 355–361

```
357 Вызывает CV_StaticAssert( nm == MIN(m, n), "Invalid size of output vector.")
358 Объявляет — Mat _a(a, false), _w(w, false);
359 Вызывает SVD::compute(_a, _w)
360 Вызывает CV_Assert(_w.data == (uchar*)&w.val[0])
```

<a id="sym-709989"></a>

## cv::SVD::backSubst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 364 · function

```
void cv::SVD::backSubst(const Matx<_Tp,nm,1> & w,const Matx<_Tp,m,nm> & u,const Matx<_Tp,n,nm> & vt,const Matx<_Tp,m,nb> & rhs,Matx<_Tp,n,nb> & dst)
```

AST · строки 364–372

```
368 Вызывает CV_StaticAssert( nm == MIN(m, n), "Invalid size of output vector.")
369 Объявляет — Mat _u(u, false), _w(w, false), _vt(vt, false), _rhs(rhs, false), _dst(dst, false);
370 Вызывает SVD::backSubst(_w, _u, _vt, _rhs, _dst)
371 Вызывает CV_Assert(_dst.data == (uchar*)&dst.val[0])
```

<a id="sym-709990"></a>

## cv::RNG::RNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 378 · function

```
cv::RNG::RNG()
```

AST · строки 378–378

```
378 Записывает в state значение 0xffffffff
```

<a id="sym-709991"></a>

## cv::RNG::RNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 379 · function

```
cv::RNG::RNG(uint64 _state)
```

AST · строки 379–379

```
379 Записывает в state значение _state ? _state : 0xffffffff
```

<a id="sym-709992"></a>

## cv::RNG::operator uchar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 381 · function

```
cv::RNG::operator uchar()
```

Границы Ctags · строки 381–381

```
381 Возвращает (uchar)next()
```

<a id="sym-709993"></a>

## cv::RNG::operator schar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 382 · function

```
cv::RNG::operator schar()
```

Границы Ctags · строки 382–382

```
382 Возвращает (schar)next()
```

<a id="sym-709994"></a>

## cv::RNG::operator ushort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 383 · function

```
cv::RNG::operator ushort()
```

Границы Ctags · строки 383–383

```
383 Возвращает (ushort)next()
```

<a id="sym-709995"></a>

## cv::RNG::operator short

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 384 · function

```
cv::RNG::operator short()
```

Границы Ctags · строки 384–384

```
384 Возвращает (short)next()
```

<a id="sym-709996"></a>

## cv::RNG::operator int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 385 · function

```
cv::RNG::operator int()
```

Границы Ctags · строки 385–385

```
385 Возвращает (int)next()
```

<a id="sym-709997"></a>

## cv::RNG::operator unsigned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 386 · function

```
cv::RNG::operator unsigned()
```

Возвращает результат next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 386–386

```
386 Возвращает next()
```

<a id="sym-709998"></a>

## cv::RNG::operator float

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 387 · function

```
cv::RNG::operator float()
```

Границы Ctags · строки 387–387

```
387 Возвращает next()*2.3283064365386962890625e-10f
```

<a id="sym-709999"></a>

## cv::RNG::operator double

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 388 · function

```
cv::RNG::operator double()
```

Границы Ctags · строки 388–388

```
388 Объявляет — unsigned t = next();
388 Возвращает (((uint64)t << 32) | next()) * 5.4210108624275221700372640043497e-20
```

<a id="sym-710000"></a>

## cv::RNG::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 390 · function

```
unsigned cv::RNG::operator ()(unsigned N)
```

AST · строки 390–390

```
390 Возвращает (unsigned)uniform(0,N)
```

