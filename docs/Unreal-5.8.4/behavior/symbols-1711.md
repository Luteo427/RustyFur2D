# Записи 1710001–1711000

[По модулям](README.md) · [Предыдущий том](symbols-1710.md) · [Следующий том](symbols-1712.md)

<a id="sym-1710001"></a>

## boost::numeric::ublas::scalar_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4491 · function

```
BOOST_UBLAS_INLINE scalar_matrix & boost::numeric::ublas::scalar_matrix::operator =(const scalar_matrix & m)
```

Границы Ctags · строки 4491–4496

```
4492 Записывает в size1_ значение m.size1_
4493 Записывает в size2_ значение m.size2_
4494 Записывает в value_ значение m.value_
4495 Возвращает *this
```

<a id="sym-1710002"></a>

## boost::numeric::ublas::scalar_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4498 · function

```
BOOST_UBLAS_INLINE scalar_matrix & boost::numeric::ublas::scalar_matrix::assign_temporary(scalar_matrix & m)
```

Границы Ctags · строки 4498–4501

```
4499 Вызывает swap (m)
4500 Возвращает *this
```

<a id="sym-1710003"></a>

## boost::numeric::ublas::scalar_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4505 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::scalar_matrix::swap(scalar_matrix & m)
```

AST · строки 4505–4511

```
4506 Если (this != &m)
4507   Вызывает std::swap (size1_, m.size1_)
4508   Вызывает std::swap (size2_, m.size2_)
4509   Вызывает std::swap (value_, m.value_)
```

<a id="sym-1710004"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4513 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(scalar_matrix & m1,scalar_matrix & m2)
```

AST · строки 4513–4515

```
4514 Вызывает m1.swap (m2)
```

<a id="sym-1710005"></a>

## boost::numeric::ublas::scalar_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4537 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::scalar_matrix::find1(int,size_type i,size_type j) const
```

AST · строки 4537–4539

```
4538 Возвращает const_iterator1 (*this, i, j)
```

<a id="sym-1710006"></a>

## boost::numeric::ublas::scalar_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4541 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::scalar_matrix::find2(int,size_type i,size_type j) const
```

AST · строки 4541–4543

```
4542 Возвращает const_iterator2 (*this, i, j)
```

<a id="sym-1710007"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4562 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::const_iterator1::const_iterator1()
```

AST · строки 4562–4563

```
4562 Инициализирует — : container_const_reference<scalar_matrix> (), it1_ (), it2_ ()
4563 Пустое тело функции.
```

<a id="sym-1710008"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4565 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::const_iterator1::const_iterator1(const scalar_matrix & m,const const_subiterator_type & it1,const const_subiterator_type & it2)
```

AST · строки 4565–4566

```
4565 Инициализирует — : container_const_reference<scalar_matrix> (m), it1_ (it1), it2_ (it2)
4566 Пустое тело функции.
```

<a id="sym-1710009"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4570 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::scalar_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 4570–4573

```
4571 Операция — ++ it1_
4572 Возвращает *this
```

<a id="sym-1710010"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4575 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::scalar_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 4575–4578

```
4576 Операция — -- it1_
4577 Возвращает *this
```

<a id="sym-1710011"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4580 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::scalar_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 4580–4583

```
4581 Обновляет it1_ операцией += с n
4582 Возвращает *this
```

<a id="sym-1710012"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4585 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::scalar_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 4585–4588

```
4586 Обновляет it1_ операцией -= с n
4587 Возвращает *this
```

<a id="sym-1710013"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4590 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::scalar_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 4590–4594

```
4591 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4592 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4593 Возвращает it1_ - it.it1_
```

<a id="sym-1710014"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4598 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_matrix::const_iterator1::operator *() const
```

AST · строки 4598–4602

```
4599 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
4600 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
4601 Возвращает (*this) () (index1 (), index2 ())
```

<a id="sym-1710015"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4604 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 4604–4606

```
4605 Возвращает *(*this + n)
```

<a id="sym-1710016"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4613 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::begin() const
```

AST · строки 4613–4616

```
4614 Объявляет — const scalar_matrix &m = (*this) ();
4615 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1710017"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4621 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::cbegin() const
```

AST · строки 4621–4623

```
4622 Возвращает begin ()
```

<a id="sym-1710018"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4628 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::end() const
```

AST · строки 4628–4631

```
4629 Объявляет — const scalar_matrix &m = (*this) ();
4630 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1710019"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4636 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::cend() const
```

AST · строки 4636–4638

```
4637 Возвращает end ()
```

<a id="sym-1710020"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4643 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::rbegin() const
```

AST · строки 4643–4645

```
4644 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710021"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4650 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::crbegin() const
```

AST · строки 4650–4652

```
4651 Возвращает rbegin ()
```

<a id="sym-1710022"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4657 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::rend() const
```

AST · строки 4657–4659

```
4658 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710023"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4664 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::const_iterator1::crend() const
```

AST · строки 4664–4666

```
4665 Возвращает rend ()
```

<a id="sym-1710024"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4671 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_matrix::const_iterator1::index1() const
```

AST · строки 4671–4673

```
4672 Возвращает it1_
```

<a id="sym-1710025"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4675 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_matrix::const_iterator1::index2() const
```

AST · строки 4675–4677

```
4676 Возвращает it2_
```

<a id="sym-1710026"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4681 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::scalar_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 4681–4686

```
4682 Вызывает container_const_reference<scalar_matrix>::assign (&it ())
4683 Записывает в it1_ значение it.it1_
4684 Записывает в it2_ значение it.it2_
4685 Возвращает *this
```

<a id="sym-1710027"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4690 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 4690–4694

```
4691 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4692 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4693 Возвращает it1_ == it.it1_
```

<a id="sym-1710028"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4696 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 4696–4700

```
4697 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4698 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4699 Возвращает it1_ < it.it1_
```

<a id="sym-1710029"></a>

## boost::numeric::ublas::scalar_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4711 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::scalar_matrix::begin1() const
```

AST · строки 4711–4713

```
4712 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710030"></a>

## boost::numeric::ublas::scalar_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4715 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::scalar_matrix::cbegin1() const
```

AST · строки 4715–4717

```
4716 Возвращает begin1 ()
```

<a id="sym-1710031"></a>

## boost::numeric::ublas::scalar_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4719 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::scalar_matrix::end1() const
```

AST · строки 4719–4721

```
4720 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1710032"></a>

## boost::numeric::ublas::scalar_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4723 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::scalar_matrix::cend1() const
```

AST · строки 4723–4725

```
4724 Возвращает end1 ()
```

<a id="sym-1710033"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4743 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::const_iterator2::const_iterator2()
```

AST · строки 4743–4744

```
4743 Инициализирует — : container_const_reference<scalar_matrix> (), it1_ (), it2_ ()
4744 Пустое тело функции.
```

<a id="sym-1710034"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4746 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::scalar_matrix::const_iterator2::const_iterator2(const scalar_matrix & m,const const_subiterator_type & it1,const const_subiterator_type & it2)
```

AST · строки 4746–4747

```
4746 Инициализирует — : container_const_reference<scalar_matrix> (m), it1_ (it1), it2_ (it2)
4747 Пустое тело функции.
```

<a id="sym-1710035"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4751 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::scalar_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 4751–4754

```
4752 Операция — ++ it2_
4753 Возвращает *this
```

<a id="sym-1710036"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4756 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::scalar_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 4756–4759

```
4757 Операция — -- it2_
4758 Возвращает *this
```

<a id="sym-1710037"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4761 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::scalar_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 4761–4764

```
4762 Обновляет it2_ операцией += с n
4763 Возвращает *this
```

<a id="sym-1710038"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4766 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::scalar_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 4766–4769

```
4767 Обновляет it2_ операцией -= с n
4768 Возвращает *this
```

<a id="sym-1710039"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4771 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::scalar_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 4771–4775

```
4772 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4773 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4774 Возвращает it2_ - it.it2_
```

<a id="sym-1710040"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4779 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_matrix::const_iterator2::operator *() const
```

AST · строки 4779–4783

```
4780 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
4781 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
4782 Возвращает (*this) () (index1 (), index2 ())
```

<a id="sym-1710041"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4785 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::scalar_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 4785–4787

```
4786 Возвращает *(*this + n)
```

<a id="sym-1710042"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4794 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::begin() const
```

AST · строки 4794–4797

```
4795 Объявляет — const scalar_matrix &m = (*this) ();
4796 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1710043"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4802 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::cbegin() const
```

AST · строки 4802–4804

```
4803 Возвращает begin ()
```

<a id="sym-1710044"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4809 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::end() const
```

AST · строки 4809–4812

```
4810 Объявляет — const scalar_matrix &m = (*this) ();
4811 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1710045"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4817 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::cend() const
```

AST · строки 4817–4819

```
4818 Возвращает end ()
```

<a id="sym-1710046"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4824 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::rbegin() const
```

AST · строки 4824–4826

```
4825 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710047"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4831 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::crbegin() const
```

AST · строки 4831–4833

```
4832 Возвращает rbegin ()
```

<a id="sym-1710048"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4838 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::rend() const
```

AST · строки 4838–4840

```
4839 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710049"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4845 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::const_iterator2::crend() const
```

AST · строки 4845–4847

```
4846 Возвращает rend ()
```

<a id="sym-1710050"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4852 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_matrix::const_iterator2::index1() const
```

AST · строки 4852–4854

```
4853 Возвращает it1_
```

<a id="sym-1710051"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4856 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::scalar_matrix::const_iterator2::index2() const
```

AST · строки 4856–4858

```
4857 Возвращает it2_
```

<a id="sym-1710052"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4862 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::scalar_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 4862–4867

```
4863 Вызывает container_const_reference<scalar_matrix>::assign (&it ())
4864 Записывает в it1_ значение it.it1_
4865 Записывает в it2_ значение it.it2_
4866 Возвращает *this
```

<a id="sym-1710053"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4871 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 4871–4875

```
4872 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4873 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4874 Возвращает it2_ == it.it2_
```

<a id="sym-1710054"></a>

## boost::numeric::ublas::scalar_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4877 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::scalar_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 4877–4881

```
4878 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
4879 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4880 Возвращает it2_ < it.it2_
```

<a id="sym-1710055"></a>

## boost::numeric::ublas::scalar_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4892 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::scalar_matrix::begin2() const
```

AST · строки 4892–4894

```
4893 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710056"></a>

## boost::numeric::ublas::scalar_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4896 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::scalar_matrix::cbegin2() const
```

AST · строки 4896–4898

```
4897 Возвращает begin2 ()
```

<a id="sym-1710057"></a>

## boost::numeric::ublas::scalar_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4900 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::scalar_matrix::end2() const
```

AST · строки 4900–4902

```
4901 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1710058"></a>

## boost::numeric::ublas::scalar_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4904 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::scalar_matrix::cend2() const
```

AST · строки 4904–4906

```
4905 Возвращает end2 ()
```

<a id="sym-1710059"></a>

## boost::numeric::ublas::scalar_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4911 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::rbegin1() const
```

AST · строки 4911–4913

```
4912 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710060"></a>

## boost::numeric::ublas::scalar_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4915 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::crbegin1() const
```

AST · строки 4915–4917

```
4916 Возвращает rbegin1 ()
```

<a id="sym-1710061"></a>

## boost::numeric::ublas::scalar_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4919 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::rend1() const
```

AST · строки 4919–4921

```
4920 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710062"></a>

## boost::numeric::ublas::scalar_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4923 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::scalar_matrix::crend1() const
```

AST · строки 4923–4925

```
4924 Возвращает rend1 ()
```

<a id="sym-1710063"></a>

## boost::numeric::ublas::scalar_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4928 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::rbegin2() const
```

AST · строки 4928–4930

```
4929 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710064"></a>

## boost::numeric::ublas::scalar_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4932 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::crbegin2() const
```

AST · строки 4932–4934

```
4933 Возвращает rbegin2 ()
```

<a id="sym-1710065"></a>

## boost::numeric::ublas::scalar_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4936 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::rend2() const
```

AST · строки 4936–4938

```
4937 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710066"></a>

## boost::numeric::ublas::scalar_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4940 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::scalar_matrix::crend2() const
```

AST · строки 4940–4942

```
4941 Возвращает rend2 ()
```

<a id="sym-1710067"></a>

## boost::numeric::ublas::scalar_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 4946 · function

```
void boost::numeric::ublas::scalar_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 4946–4964

```
4950 Объявляет — serialization::collection_size_type s1 (size1_);
4951 Объявляет — serialization::collection_size_type s2 (size2_);
4954 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
4958 Если (Archive::is_loading::value)
4959   Записывает в size1_ значение s1
4960   Записывает в size2_ значение s2
4963 Операция — ar & serialization::make_nvp("value", value_)
```

<a id="sym-1710068"></a>

## boost::numeric::ublas::c_matrix::c_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5018 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::c_matrix()
```

AST · строки 5018–5020

```
5018 Инициализирует — : size1_ (N), size2_ (M)
5019 Пустое тело функции.
```

<a id="sym-1710069"></a>

## boost::numeric::ublas::c_matrix::c_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5022 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::c_matrix(size_type size1,size_type size2)
```

AST · строки 5022–5026

```
5022 Инициализирует — : size1_ (size1), size2_ (size2)
5024 Если (size1_ > N || size2_ > M)
5025   Вызывает bad_size ().raise ()
```

<a id="sym-1710070"></a>

## boost::numeric::ublas::c_matrix::c_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5028 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::c_matrix(const c_matrix & m)
```

AST · строки 5028–5033

```
5028 Инициализирует — : size1_ (m.size1_), size2_ (m.size2_)
5030 Если (size1_ > N || size2_ > M)
5031   Вызывает bad_size ().raise ()
5032 Вызывает assign(m)
```

<a id="sym-1710071"></a>

## boost::numeric::ublas::c_matrix::c_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5036 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::c_matrix(const matrix_expression<AE> & ae)
```

AST · строки 5036–5041

```
5036 Инициализирует — : size1_ (ae ().size1 ()), size2_ (ae ().size2 ())
5038 Если (size1_ > N || size2_ > M)
5039   Вызывает bad_size ().raise ()
5040 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1710072"></a>

## boost::numeric::ublas::c_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5045 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::size1() const
```

AST · строки 5045–5047

```
5046 Возвращает size1_
```

<a id="sym-1710073"></a>

## boost::numeric::ublas::c_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5049 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::size2() const
```

AST · строки 5049–5051

```
5050 Возвращает size2_
```

<a id="sym-1710074"></a>

## boost::numeric::ublas::c_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5053 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::c_matrix::data() const
```

AST · строки 5053–5055

```
5054 Возвращает reinterpret_cast<const_pointer> (data_)
```

<a id="sym-1710075"></a>

## boost::numeric::ublas::c_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5057 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::c_matrix::data()
```

AST · строки 5057–5059

```
5058 Возвращает reinterpret_cast<pointer> (data_)
```

<a id="sym-1710076"></a>

## boost::numeric::ublas::c_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5063 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 5063–5082

```
5064 Если (size1 > N || size2 > M)
5065   Вызывает bad_size ().raise ()
5066 Если (preserve)
5067   Объявляет — self_type temporary (size1, size2);
5069   Объявляет — const size_type size1_min = (std::min) (size1, size1_);
5070   Объявляет — const size_type size2_min = (std::min) (size2, size2_);
5071   Цикл — for (size_type i = 0; i != size1_min; ++i)
5072     Цикл — for (size_type j = 0; j != size2_min; ++j)
5073       Записывает в temporary.data_[i][j] значение data_[i][j]
5076   Вызывает assign_temporary (temporary)
5078 Иначе
5079   Записывает в size1_ значение size1
5080   Записывает в size2_ значение size2
```

<a id="sym-1710077"></a>

## boost::numeric::ublas::c_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5086 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_matrix::operator () (size_type i,size_type j) const
```

AST · строки 5086–5090

```
5087 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
5088 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
5089 Возвращает data_ [i] [j]
```

<a id="sym-1710078"></a>

## boost::numeric::ublas::c_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5092 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::at_element(size_type i,size_type j)
```

AST · строки 5092–5096

```
5093 Вызывает BOOST_UBLAS_CHECK (i < size1_, bad_index ())
5094 Вызывает BOOST_UBLAS_CHECK (j < size2_, bad_index ())
5095 Возвращает data_ [i] [j]
```

<a id="sym-1710079"></a>

## boost::numeric::ublas::c_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5098 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::operator () (size_type i,size_type j)
```

AST · строки 5098–5100

```
5099 Возвращает at_element (i, j)
```

<a id="sym-1710080"></a>

## boost::numeric::ublas::c_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5104 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 5104–5106

```
5105 Возвращает (at_element (i, j) = t)
```

<a id="sym-1710081"></a>

## boost::numeric::ublas::c_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5110 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_matrix::clear()
```

AST · строки 5110–5113

```
5111 Цикл — for (size_type i = 0; i < size1_; ++ i)
5112   Вызывает std::fill (data_ [i], data_ [i] + size2_, value_type/*zero*/())
```

<a id="sym-1710082"></a>

## boost::numeric::ublas::c_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5120 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator =(c_matrix m)
```

Границы Ctags · строки 5120–5123

```
5121 Вызывает assign_temporary(m)
5122 Возвращает *this
```

<a id="sym-1710083"></a>

## boost::numeric::ublas::c_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5126 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator =(const c_matrix & m)
```

Границы Ctags · строки 5126–5132

```
5127 Записывает в size1_ значение m.size1_
5128 Записывает в size2_ значение m.size2_
5129 Цикл — for (size_type i = 0; i < m.size1_; ++ i)
5130   Вызывает std::copy (m.data_ [i], m.data_ [i] + m.size2_, data_ [i])
5131 Возвращает *this
```

<a id="sym-1710084"></a>

## boost::numeric::ublas::c_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5136 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 5136–5140

```
5137 Вызывает resize (m ().size1 (), m ().size2 (), false)
5138 Вызывает assign (m)
5139 Возвращает *this
```

<a id="sym-1710085"></a>

## boost::numeric::ublas::c_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5142 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::assign_temporary(c_matrix & m)
```

Границы Ctags · строки 5142–5145

```
5143 Вызывает swap (m)
5144 Возвращает *this
```

<a id="sym-1710086"></a>

## boost::numeric::ublas::c_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5148 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 5148–5151

```
5149 Объявляет — self_type temporary (ae);
5150 Возвращает assign_temporary (temporary)
```

<a id="sym-1710087"></a>

## boost::numeric::ublas::c_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5154 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 5154–5157

```
5155 Вызывает matrix_assign<scalar_assign> (*this, ae)
5156 Возвращает *this
```

<a id="sym-1710088"></a>

## boost::numeric::ublas::c_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5160 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 5160–5163

```
5161 Объявляет — self_type temporary (*this + ae);
5162 Возвращает assign_temporary (temporary)
```

<a id="sym-1710089"></a>

## boost::numeric::ublas::c_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5166 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 5166–5169

```
5167 Вызывает plus_assign (m)
5168 Возвращает *this
```

<a id="sym-1710090"></a>

## boost::numeric::ublas::c_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5172 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 5172–5175

```
5173 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
5174 Возвращает *this
```

<a id="sym-1710091"></a>

## boost::numeric::ublas::c_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5178 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 5178–5181

```
5179 Объявляет — self_type temporary (*this - ae);
5180 Возвращает assign_temporary (temporary)
```

<a id="sym-1710092"></a>

## boost::numeric::ublas::c_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5184 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 5184–5187

```
5185 Вызывает minus_assign (m)
5186 Возвращает *this
```

<a id="sym-1710093"></a>

## boost::numeric::ublas::c_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5190 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 5190–5193

```
5191 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
5192 Возвращает *this
```

<a id="sym-1710094"></a>

## boost::numeric::ublas::c_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5196 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 5196–5199

```
5197 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
5198 Возвращает *this
```

<a id="sym-1710095"></a>

## boost::numeric::ublas::c_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5202 · function

```
BOOST_UBLAS_INLINE c_matrix & boost::numeric::ublas::c_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 5202–5205

```
5203 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
5204 Возвращает *this
```

<a id="sym-1710096"></a>

## boost::numeric::ublas::c_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5209 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::c_matrix::swap(c_matrix & m)
```

AST · строки 5209–5218

```
5210 Если (this != &m)
5211   Вызывает BOOST_UBLAS_CHECK (size1_ == m.size1_, bad_size ())
5212   Вызывает BOOST_UBLAS_CHECK (size2_ == m.size2_, bad_size ())
5213   Вызывает std::swap (size1_, m.size1_)
5214   Вызывает std::swap (size2_, m.size2_)
5215   Цикл — for (size_type i = 0; i < size1_; ++ i)
5216     Вызывает std::swap_ranges (data_ [i], data_ [i] + size2_, m.data_ [i])
```

<a id="sym-1710097"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5220 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(c_matrix & m1,c_matrix & m2)
```

AST · строки 5220–5222

```
5221 Вызывает m1.swap (m2)
```

<a id="sym-1710098"></a>

## boost::numeric::ublas::c_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5249 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::c_matrix::find1(int,size_type i,size_type j) const
```

AST · строки 5249–5255

```
5250 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
5251   Возвращает const_iterator1 (*this, i, j)
5252   Ветка препроцессора — #else
5253     Возвращает const_iterator1 (*this, &data_ [i] [j])
```

<a id="sym-1710099"></a>

## boost::numeric::ublas::c_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5257 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::c_matrix::find1(int,size_type i,size_type j)
```

AST · строки 5257–5263

```
5258 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
5259   Возвращает iterator1 (*this, i, j)
5260   Ветка препроцессора — #else
5261     Возвращает iterator1 (*this, &data_ [i] [j])
```

<a id="sym-1710100"></a>

## boost::numeric::ublas::c_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5265 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::c_matrix::find2(int,size_type i,size_type j) const
```

AST · строки 5265–5271

```
5266 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
5267   Возвращает const_iterator2 (*this, i, j)
5268   Ветка препроцессора — #else
5269     Возвращает const_iterator2 (*this, &data_ [i] [j])
```

<a id="sym-1710101"></a>

## boost::numeric::ublas::c_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5273 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::c_matrix::find2(int,size_type i,size_type j)
```

AST · строки 5273–5279

```
5274 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
5275   Возвращает iterator2 (*this, i, j)
5276   Ветка препроцессора — #else
5277     Возвращает iterator2 (*this, &data_ [i] [j])
```

<a id="sym-1710102"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5298 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::const_iterator1::const_iterator1()
```

AST · строки 5298–5299

```
5298 Инициализирует — : container_const_reference<self_type> (), it_ ()
5299 Пустое тело функции.
```

<a id="sym-1710103"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5301 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::const_iterator1::const_iterator1(const self_type & m,const const_subiterator_type & it)
```

AST · строки 5301–5302

```
5301 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
5302 Пустое тело функции.
```

<a id="sym-1710104"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5304 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 5304–5305

```
5304 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
5305 Пустое тело функции.
```

<a id="sym-1710105"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5309 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::c_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 5309–5312

```
5310 Обновляет it_ операцией += с M
5311 Возвращает *this
```

<a id="sym-1710106"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5314 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::c_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 5314–5317

```
5315 Обновляет it_ операцией -= с M
5316 Возвращает *this
```

<a id="sym-1710107"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5319 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::c_matrix::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 5319–5322

```
5320 Обновляет it_ операцией += с n * M
5321 Возвращает *this
```

<a id="sym-1710108"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5324 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::c_matrix::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 5324–5327

```
5325 Обновляет it_ операцией -= с n * M
5326 Возвращает *this
```

<a id="sym-1710109"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5329 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::c_matrix::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 5329–5332

```
5330 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5331 Возвращает (it_ - it.it_) / M
```

<a id="sym-1710110"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5336 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_matrix::const_iterator1::operator *() const
```

AST · строки 5336–5340

```
5337 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5338 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5339 Возвращает *it_
```

<a id="sym-1710111"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5342 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_matrix::const_iterator1::operator [] (difference_type n) const
```

AST · строки 5342–5344

```
5343 Возвращает *(*this + n)
```

<a id="sym-1710112"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5351 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::begin() const
```

AST · строки 5351–5354

```
5352 Объявляет — const self_type &m = (*this) ();
5353 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1710113"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5359 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::cbegin() const
```

AST · строки 5359–5361

```
5360 Возвращает begin ()
```

<a id="sym-1710114"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5366 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::end() const
```

AST · строки 5366–5369

```
5367 Объявляет — const self_type &m = (*this) ();
5368 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1710115"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5374 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::cend() const
```

AST · строки 5374–5376

```
5375 Возвращает end ()
```

<a id="sym-1710116"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5381 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::rbegin() const
```

AST · строки 5381–5383

```
5382 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710117"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5388 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::crbegin() const
```

AST · строки 5388–5390

```
5389 Возвращает rbegin ()
```

<a id="sym-1710118"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5395 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::rend() const
```

AST · строки 5395–5397

```
5396 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710119"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5402 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::c_matrix::const_iterator1::crend() const
```

AST · строки 5402–5404

```
5403 Возвращает rend ()
```

<a id="sym-1710120"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5409 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::const_iterator1::index1() const
```

AST · строки 5409–5412

```
5410 Объявляет — const self_type &m = (*this) ();
5411 Возвращает (it_ - m.begin1 ().it_) / M
```

<a id="sym-1710121"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5414 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::const_iterator1::index2() const
```

AST · строки 5414–5417

```
5415 Объявляет — const self_type &m = (*this) ();
5416 Возвращает (it_ - m.begin1 ().it_) % M
```

<a id="sym-1710122"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5421 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::c_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 5421–5425

```
5422 Вызывает container_const_reference<self_type>::assign (&it ())
5423 Записывает в it_ значение it.it_
5424 Возвращает *this
```

<a id="sym-1710123"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5429 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 5429–5432

```
5430 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5431 Возвращает it_ == it.it_
```

<a id="sym-1710124"></a>

## boost::numeric::ublas::c_matrix::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5434 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 5434–5437

```
5435 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5436 Возвращает it_ < it.it_
```

<a id="sym-1710125"></a>

## boost::numeric::ublas::c_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5447 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::c_matrix::begin1() const
```

AST · строки 5447–5449

```
5448 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710126"></a>

## boost::numeric::ublas::c_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5451 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::c_matrix::cbegin1() const
```

AST · строки 5451–5453

```
5452 Возвращает begin1 ()
```

<a id="sym-1710127"></a>

## boost::numeric::ublas::c_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5455 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::c_matrix::end1() const
```

AST · строки 5455–5457

```
5456 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1710128"></a>

## boost::numeric::ublas::c_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5459 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::c_matrix::cend1() const
```

AST · строки 5459–5461

```
5460 Возвращает end1 ()
```

<a id="sym-1710129"></a>

## boost::numeric::ublas::c_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5480 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::iterator1::iterator1()
```

AST · строки 5480–5481

```
5480 Инициализирует — : container_reference<self_type> (), it_ ()
5481 Пустое тело функции.
```

<a id="sym-1710130"></a>

## boost::numeric::ublas::c_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5483 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::iterator1::iterator1(self_type & m,const subiterator_type & it)
```

AST · строки 5483–5484

```
5483 Инициализирует — : container_reference<self_type> (m), it_ (it)
5484 Пустое тело функции.
```

<a id="sym-1710131"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5488 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::c_matrix::iterator1::operator ++()
```

Границы Ctags · строки 5488–5491

```
5489 Обновляет it_ операцией += с M
5490 Возвращает *this
```

<a id="sym-1710132"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5493 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::c_matrix::iterator1::operator --()
```

Границы Ctags · строки 5493–5496

```
5494 Обновляет it_ операцией -= с M
5495 Возвращает *this
```

<a id="sym-1710133"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5498 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::c_matrix::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 5498–5501

```
5499 Обновляет it_ операцией += с n * M
5500 Возвращает *this
```

<a id="sym-1710134"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5503 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::c_matrix::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 5503–5506

```
5504 Обновляет it_ операцией -= с n * M
5505 Возвращает *this
```

<a id="sym-1710135"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5508 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::c_matrix::iterator1::operator -(const iterator1 & it) const
```

AST · строки 5508–5511

```
5509 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5510 Возвращает (it_ - it.it_) / M
```

<a id="sym-1710136"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5515 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::iterator1::operator *() const
```

AST · строки 5515–5519

```
5516 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5517 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5518 Возвращает *it_
```

<a id="sym-1710137"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5521 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::iterator1::operator [] (difference_type n) const
```

AST · строки 5521–5523

```
5522 Возвращает *(*this + n)
```

<a id="sym-1710138"></a>

## boost::numeric::ublas::c_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5530 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::c_matrix::iterator1::begin() const
```

AST · строки 5530–5533

```
5531 Объявляет — self_type &m = (*this) ();
5532 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1710139"></a>

## boost::numeric::ublas::c_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5538 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::c_matrix::iterator1::end() const
```

AST · строки 5538–5541

```
5539 Объявляет — self_type &m = (*this) ();
5540 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1710140"></a>

## boost::numeric::ublas::c_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5546 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::c_matrix::iterator1::rbegin() const
```

AST · строки 5546–5548

```
5547 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1710141"></a>

## boost::numeric::ublas::c_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5553 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::c_matrix::iterator1::rend() const
```

AST · строки 5553–5555

```
5554 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1710142"></a>

## boost::numeric::ublas::c_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5560 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::iterator1::index1() const
```

AST · строки 5560–5563

```
5561 Объявляет — const self_type &m = (*this) ();
5562 Возвращает (it_ - m.begin1 ().it_) / M
```

<a id="sym-1710143"></a>

## boost::numeric::ublas::c_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5565 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::iterator1::index2() const
```

AST · строки 5565–5568

```
5566 Объявляет — const self_type &m = (*this) ();
5567 Возвращает (it_ - m.begin1 ().it_) % M
```

<a id="sym-1710144"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5572 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::c_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 5572–5576

```
5573 Вызывает container_reference<self_type>::assign (&it ())
5574 Записывает в it_ значение it.it_
5575 Возвращает *this
```

<a id="sym-1710145"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5580 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 5580–5583

```
5581 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5582 Возвращает it_ == it.it_
```

<a id="sym-1710146"></a>

## boost::numeric::ublas::c_matrix::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5585 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::iterator1::operator <(const iterator1 & it) const
```

AST · строки 5585–5588

```
5586 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5587 Возвращает it_ < it.it_
```

<a id="sym-1710147"></a>

## boost::numeric::ublas::c_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5598 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::c_matrix::begin1()
```

AST · строки 5598–5600

```
5599 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710148"></a>

## boost::numeric::ublas::c_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5602 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::c_matrix::end1()
```

AST · строки 5602–5604

```
5603 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1710149"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5622 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::const_iterator2::const_iterator2()
```

AST · строки 5622–5623

```
5622 Инициализирует — : container_const_reference<self_type> (), it_ ()
5623 Пустое тело функции.
```

<a id="sym-1710150"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5625 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::const_iterator2::const_iterator2(const self_type & m,const const_subiterator_type & it)
```

AST · строки 5625–5626

```
5625 Инициализирует — : container_const_reference<self_type> (m), it_ (it)
5626 Пустое тело функции.
```

<a id="sym-1710151"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5628 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 5628–5629

```
5628 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
5629 Пустое тело функции.
```

<a id="sym-1710152"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5633 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::c_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 5633–5636

```
5634 Операция — ++ it_
5635 Возвращает *this
```

<a id="sym-1710153"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5638 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::c_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 5638–5641

```
5639 Операция — -- it_
5640 Возвращает *this
```

<a id="sym-1710154"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5643 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::c_matrix::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 5643–5646

```
5644 Обновляет it_ операцией += с n
5645 Возвращает *this
```

<a id="sym-1710155"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5648 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::c_matrix::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 5648–5651

```
5649 Обновляет it_ операцией -= с n
5650 Возвращает *this
```

<a id="sym-1710156"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5653 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::c_matrix::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 5653–5656

```
5654 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5655 Возвращает it_ - it.it_
```

<a id="sym-1710157"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5660 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_matrix::const_iterator2::operator *() const
```

AST · строки 5660–5664

```
5661 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5662 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5663 Возвращает *it_
```

<a id="sym-1710158"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5666 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::c_matrix::const_iterator2::operator [] (difference_type n) const
```

AST · строки 5666–5668

```
5667 Возвращает *(*this + n)
```

<a id="sym-1710159"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5675 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::begin() const
```

AST · строки 5675–5678

```
5676 Объявляет — const self_type &m = (*this) ();
5677 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1710160"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5683 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::cbegin() const
```

AST · строки 5683–5685

```
5684 Возвращает begin ()
```

<a id="sym-1710161"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5690 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::end() const
```

AST · строки 5690–5693

```
5691 Объявляет — const self_type &m = (*this) ();
5692 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1710162"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5698 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::cend() const
```

AST · строки 5698–5700

```
5699 Возвращает end ()
```

<a id="sym-1710163"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5705 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::rbegin() const
```

AST · строки 5705–5707

```
5706 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710164"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5712 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::crbegin() const
```

AST · строки 5712–5714

```
5713 Возвращает rbegin ()
```

<a id="sym-1710165"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5719 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::rend() const
```

AST · строки 5719–5721

```
5720 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710166"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5726 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::c_matrix::const_iterator2::crend() const
```

AST · строки 5726–5728

```
5727 Возвращает rend ()
```

<a id="sym-1710167"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5733 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::const_iterator2::index1() const
```

AST · строки 5733–5736

```
5734 Объявляет — const self_type &m = (*this) ();
5735 Возвращает (it_ - m.begin2 ().it_) / M
```

<a id="sym-1710168"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5738 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::const_iterator2::index2() const
```

AST · строки 5738–5741

```
5739 Объявляет — const self_type &m = (*this) ();
5740 Возвращает (it_ - m.begin2 ().it_) % M
```

<a id="sym-1710169"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5745 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::c_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 5745–5749

```
5746 Вызывает container_const_reference<self_type>::assign (&it ())
5747 Записывает в it_ значение it.it_
5748 Возвращает *this
```

<a id="sym-1710170"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5753 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 5753–5756

```
5754 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5755 Возвращает it_ == it.it_
```

<a id="sym-1710171"></a>

## boost::numeric::ublas::c_matrix::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5758 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 5758–5761

```
5759 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5760 Возвращает it_ < it.it_
```

<a id="sym-1710172"></a>

## boost::numeric::ublas::c_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5771 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::c_matrix::begin2() const
```

AST · строки 5771–5773

```
5772 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710173"></a>

## boost::numeric::ublas::c_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5775 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::c_matrix::cbegin2() const
```

AST · строки 5775–5777

```
5776 Возвращает begin2 ()
```

<a id="sym-1710174"></a>

## boost::numeric::ublas::c_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5779 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::c_matrix::end2() const
```

AST · строки 5779–5781

```
5780 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1710175"></a>

## boost::numeric::ublas::c_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5783 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::c_matrix::cend2() const
```

AST · строки 5783–5785

```
5784 Возвращает end2 ()
```

<a id="sym-1710176"></a>

## boost::numeric::ublas::c_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5803 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::iterator2::iterator2()
```

AST · строки 5803–5804

```
5803 Инициализирует — : container_reference<self_type> (), it_ ()
5804 Пустое тело функции.
```

<a id="sym-1710177"></a>

## boost::numeric::ublas::c_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5806 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::c_matrix::iterator2::iterator2(self_type & m,const subiterator_type & it)
```

AST · строки 5806–5807

```
5806 Инициализирует — : container_reference<self_type> (m), it_ (it)
5807 Пустое тело функции.
```

<a id="sym-1710178"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5811 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::c_matrix::iterator2::operator ++()
```

Границы Ctags · строки 5811–5814

```
5812 Операция — ++ it_
5813 Возвращает *this
```

<a id="sym-1710179"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5816 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::c_matrix::iterator2::operator --()
```

Границы Ctags · строки 5816–5819

```
5817 Операция — -- it_
5818 Возвращает *this
```

<a id="sym-1710180"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5821 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::c_matrix::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 5821–5824

```
5822 Обновляет it_ операцией += с n
5823 Возвращает *this
```

<a id="sym-1710181"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5826 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::c_matrix::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 5826–5829

```
5827 Обновляет it_ операцией -= с n
5828 Возвращает *this
```

<a id="sym-1710182"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5831 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::c_matrix::iterator2::operator -(const iterator2 & it) const
```

AST · строки 5831–5834

```
5832 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5833 Возвращает it_ - it.it_
```

<a id="sym-1710183"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5838 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::iterator2::operator *() const
```

AST · строки 5838–5842

```
5839 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
5840 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
5841 Возвращает *it_
```

<a id="sym-1710184"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5844 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::c_matrix::iterator2::operator [] (difference_type n) const
```

AST · строки 5844–5846

```
5845 Возвращает *(*this + n)
```

<a id="sym-1710185"></a>

## boost::numeric::ublas::c_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5853 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::c_matrix::iterator2::begin() const
```

AST · строки 5853–5856

```
5854 Объявляет — self_type &m = (*this) ();
5855 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1710186"></a>

## boost::numeric::ublas::c_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5861 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::c_matrix::iterator2::end() const
```

AST · строки 5861–5864

```
5862 Объявляет — self_type &m = (*this) ();
5863 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1710187"></a>

## boost::numeric::ublas::c_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5869 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::c_matrix::iterator2::rbegin() const
```

AST · строки 5869–5871

```
5870 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1710188"></a>

## boost::numeric::ublas::c_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5876 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::c_matrix::iterator2::rend() const
```

AST · строки 5876–5878

```
5877 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1710189"></a>

## boost::numeric::ublas::c_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5883 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::iterator2::index1() const
```

AST · строки 5883–5886

```
5884 Объявляет — const self_type &m = (*this) ();
5885 Возвращает (it_ - m.begin2 ().it_) / M
```

<a id="sym-1710190"></a>

## boost::numeric::ublas::c_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5888 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::c_matrix::iterator2::index2() const
```

AST · строки 5888–5891

```
5889 Объявляет — const self_type &m = (*this) ();
5890 Возвращает (it_ - m.begin2 ().it_) % M
```

<a id="sym-1710191"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5895 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::c_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 5895–5899

```
5896 Вызывает container_reference<self_type>::assign (&it ())
5897 Записывает в it_ значение it.it_
5898 Возвращает *this
```

<a id="sym-1710192"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5903 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 5903–5906

```
5904 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5905 Возвращает it_ == it.it_
```

<a id="sym-1710193"></a>

## boost::numeric::ublas::c_matrix::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5908 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::c_matrix::iterator2::operator <(const iterator2 & it) const
```

AST · строки 5908–5911

```
5909 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
5910 Возвращает it_ < it.it_
```

<a id="sym-1710194"></a>

## boost::numeric::ublas::c_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5921 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::c_matrix::begin2()
```

AST · строки 5921–5923

```
5922 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710195"></a>

## boost::numeric::ublas::c_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5925 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::c_matrix::end2()
```

AST · строки 5925–5927

```
5926 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1710196"></a>

## boost::numeric::ublas::c_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5932 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::c_matrix::rbegin1() const
```

AST · строки 5932–5934

```
5933 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710197"></a>

## boost::numeric::ublas::c_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5936 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::c_matrix::crbegin1() const
```

AST · строки 5936–5938

```
5937 Возвращает rbegin1 ()
```

<a id="sym-1710198"></a>

## boost::numeric::ublas::c_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5940 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::c_matrix::rend1() const
```

AST · строки 5940–5942

```
5941 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710199"></a>

## boost::numeric::ublas::c_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5944 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::c_matrix::crend1() const
```

AST · строки 5944–5946

```
5945 Возвращает rend1 ()
```

<a id="sym-1710200"></a>

## boost::numeric::ublas::c_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5949 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::c_matrix::rbegin1()
```

AST · строки 5949–5951

```
5950 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1710201"></a>

## boost::numeric::ublas::c_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5953 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::c_matrix::rend1()
```

AST · строки 5953–5955

```
5954 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1710202"></a>

## boost::numeric::ublas::c_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5958 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::c_matrix::rbegin2() const
```

AST · строки 5958–5960

```
5959 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710203"></a>

## boost::numeric::ublas::c_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5962 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::c_matrix::crbegin2() const
```

AST · строки 5962–5964

```
5963 Возвращает rbegin2 ()
```

<a id="sym-1710204"></a>

## boost::numeric::ublas::c_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5966 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::c_matrix::rend2() const
```

AST · строки 5966–5968

```
5967 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710205"></a>

## boost::numeric::ublas::c_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5970 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::c_matrix::crend2() const
```

AST · строки 5970–5972

```
5971 Возвращает rend2 ()
```

<a id="sym-1710206"></a>

## boost::numeric::ublas::c_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5975 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::c_matrix::rbegin2()
```

AST · строки 5975–5977

```
5976 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1710207"></a>

## boost::numeric::ublas::c_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5979 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::c_matrix::rend2()
```

AST · строки 5979–5981

```
5980 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1710208"></a>

## boost::numeric::ublas::c_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix.hpp, строка 5985 · function

```
void boost::numeric::ublas::c_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 5985–6003

```
5989 Объявляет — serialization::collection_size_type s1 (size1_);
5990 Объявляет — serialization::collection_size_type s2 (size2_);
5993 Операция — ar & serialization::make_nvp("size1",s1) & serialization::make_nvp("size2",s2)
5997 Если (Archive::is_loading::value)
5998   Записывает в size1_ значение s1
5999   Записывает в size2_ значение s2
6002 Объявляет — ar & serialization::make_array(data_, N);
```

<a id="sym-1710209"></a>

## boost::numeric::ublas::matrix_reference::matrix_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 49 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_reference::matrix_reference(referred_type & e)
```

AST · строки 49–50

```
49 Инициализирует — : e_ (e)
50 Пустое тело функции.
```

<a id="sym-1710210"></a>

## boost::numeric::ublas::matrix_reference::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 54 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_reference::size1() const
```

AST · строки 54–56

```
55 Возвращает e_.size1 ()
```

<a id="sym-1710211"></a>

## boost::numeric::ublas::matrix_reference::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 58 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_reference::size2() const
```

AST · строки 58–60

```
59 Возвращает e_.size2 ()
```

<a id="sym-1710212"></a>

## boost::numeric::ublas::matrix_reference::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 65 · function

```
BOOST_UBLAS_INLINE const referred_type & boost::numeric::ublas::matrix_reference::expression() const
```

Границы Ctags · строки 65–67

```
66 Возвращает e_
```

<a id="sym-1710213"></a>

## boost::numeric::ublas::matrix_reference::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 69 · function

```
BOOST_UBLAS_INLINE referred_type & boost::numeric::ublas::matrix_reference::expression()
```

Границы Ctags · строки 69–71

```
70 Возвращает e_
```

<a id="sym-1710214"></a>

## boost::numeric::ublas::matrix_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 77 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_reference::operator () (size_type i,size_type j) const
```

AST · строки 77–79

```
78 Возвращает expression () (i, j)
```

<a id="sym-1710215"></a>

## boost::numeric::ublas::matrix_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 81 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_reference::operator () (size_type i,size_type j)
```

AST · строки 81–83

```
82 Возвращает expression () (i, j)
```

<a id="sym-1710216"></a>

## boost::numeric::ublas::matrix_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 93 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_reference::operator () (size_type i) const
```

AST · строки 93–95

```
94 Возвращает expression () (i)
```

<a id="sym-1710217"></a>

## boost::numeric::ublas::matrix_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 97 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_reference::operator () (size_type i)
```

AST · строки 97–99

```
98 Возвращает expression () (i)
```

<a id="sym-1710218"></a>

## boost::numeric::ublas::matrix_reference::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 102 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_reference::operator () (size_type i) const
```

AST · строки 102–104

```
103 Возвращает expression () (i)
```

<a id="sym-1710219"></a>

## boost::numeric::ublas::matrix_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 110 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::operator =(const matrix_reference & m)
```

Границы Ctags с фрагментами · строки 110–113

```
111 Вызывает expression ().operator = (m)
112 Возвращает *this
```

<a id="sym-1710220"></a>

## boost::numeric::ublas::matrix_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 116 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 116–119

```
117 Вызывает expression ().operator = (ae)
118 Возвращает *this
```

<a id="sym-1710221"></a>

## boost::numeric::ublas::matrix_reference::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 122 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 122–125

```
123 Вызывает expression ().assign (ae)
124 Возвращает *this
```

<a id="sym-1710222"></a>

## boost::numeric::ublas::matrix_reference::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 128 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 128–131

```
129 Вызывает expression ().operator += (ae)
130 Возвращает *this
```

<a id="sym-1710223"></a>

## boost::numeric::ublas::matrix_reference::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 134 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 134–137

```
135 Вызывает expression ().plus_assign (ae)
136 Возвращает *this
```

<a id="sym-1710224"></a>

## boost::numeric::ublas::matrix_reference::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 140 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 140–143

```
141 Вызывает expression ().operator -= (ae)
142 Возвращает *this
```

<a id="sym-1710225"></a>

## boost::numeric::ublas::matrix_reference::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 146 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 146–149

```
147 Вызывает expression ().minus_assign (ae)
148 Возвращает *this
```

<a id="sym-1710226"></a>

## boost::numeric::ublas::matrix_reference::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 152 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::operator *=(const AT & at)
```

Границы Ctags с фрагментами · строки 152–155

```
153 Вызывает expression ().operator *= (at)
154 Возвращает *this
```

<a id="sym-1710227"></a>

## boost::numeric::ublas::matrix_reference::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 158 · function

```
BOOST_UBLAS_INLINE matrix_reference & boost::numeric::ublas::matrix_reference::operator /=(const AT & at)
```

Границы Ctags с фрагментами · строки 158–161

```
159 Вызывает expression ().operator /= (at)
160 Возвращает *this
```

<a id="sym-1710228"></a>

## boost::numeric::ublas::matrix_reference::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 165 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_reference::swap(matrix_reference & m)
```

AST · строки 165–167

```
166 Вызывает expression ().swap (m.expression ())
```

<a id="sym-1710229"></a>

## boost::numeric::ublas::matrix_reference::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 171 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_reference::same_closure(const matrix_reference & mr) const
```

AST · строки 171–173

```
172 Возвращает &(*this).e_ == &mr.e_
```

<a id="sym-1710230"></a>

## boost::numeric::ublas::matrix_reference::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 187 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_reference::find1(int rank,size_type i,size_type j) const
```

AST · строки 187–189

```
188 Возвращает expression ().find1 (rank, i, j)
```

<a id="sym-1710231"></a>

## boost::numeric::ublas::matrix_reference::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 191 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_reference::find1(int rank,size_type i,size_type j)
```

AST · строки 191–193

```
192 Возвращает expression ().find1 (rank, i, j)
```

<a id="sym-1710232"></a>

## boost::numeric::ublas::matrix_reference::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 195 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_reference::find2(int rank,size_type i,size_type j) const
```

AST · строки 195–197

```
196 Возвращает expression ().find2 (rank, i, j)
```

<a id="sym-1710233"></a>

## boost::numeric::ublas::matrix_reference::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 199 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_reference::find2(int rank,size_type i,size_type j)
```

AST · строки 199–201

```
200 Возвращает expression ().find2 (rank, i, j)
```

<a id="sym-1710234"></a>

## boost::numeric::ublas::matrix_reference::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 206 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_reference::begin1() const
```

AST · строки 206–208

```
207 Возвращает expression ().begin1 ()
```

<a id="sym-1710235"></a>

## boost::numeric::ublas::matrix_reference::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 210 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_reference::cbegin1() const
```

AST · строки 210–212

```
211 Возвращает begin1 ()
```

<a id="sym-1710236"></a>

## boost::numeric::ublas::matrix_reference::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 214 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_reference::end1() const
```

AST · строки 214–216

```
215 Возвращает expression ().end1 ()
```

<a id="sym-1710237"></a>

## boost::numeric::ublas::matrix_reference::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 218 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_reference::cend1() const
```

AST · строки 218–220

```
219 Возвращает end1 ()
```

<a id="sym-1710238"></a>

## boost::numeric::ublas::matrix_reference::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 223 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_reference::begin1()
```

AST · строки 223–225

```
224 Возвращает expression ().begin1 ()
```

<a id="sym-1710239"></a>

## boost::numeric::ublas::matrix_reference::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 227 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_reference::end1()
```

AST · строки 227–229

```
228 Возвращает expression ().end1 ()
```

<a id="sym-1710240"></a>

## boost::numeric::ublas::matrix_reference::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 232 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_reference::begin2() const
```

AST · строки 232–234

```
233 Возвращает expression ().begin2 ()
```

<a id="sym-1710241"></a>

## boost::numeric::ublas::matrix_reference::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 236 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_reference::cbegin2() const
```

AST · строки 236–238

```
237 Возвращает begin2 ()
```

<a id="sym-1710242"></a>

## boost::numeric::ublas::matrix_reference::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 240 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_reference::end2() const
```

AST · строки 240–242

```
241 Возвращает expression ().end2 ()
```

<a id="sym-1710243"></a>

## boost::numeric::ublas::matrix_reference::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 244 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_reference::cend2() const
```

AST · строки 244–246

```
245 Возвращает end2 ()
```

<a id="sym-1710244"></a>

## boost::numeric::ublas::matrix_reference::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 249 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_reference::begin2()
```

AST · строки 249–251

```
250 Возвращает expression ().begin2 ()
```

<a id="sym-1710245"></a>

## boost::numeric::ublas::matrix_reference::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 253 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_reference::end2()
```

AST · строки 253–255

```
254 Возвращает expression ().end2 ()
```

<a id="sym-1710246"></a>

## boost::numeric::ublas::matrix_reference::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 262 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_reference::rbegin1() const
```

AST · строки 262–264

```
263 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710247"></a>

## boost::numeric::ublas::matrix_reference::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 266 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_reference::crbegin1() const
```

AST · строки 266–268

```
267 Возвращает rbegin1 ()
```

<a id="sym-1710248"></a>

## boost::numeric::ublas::matrix_reference::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 270 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_reference::rend1() const
```

AST · строки 270–272

```
271 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710249"></a>

## boost::numeric::ublas::matrix_reference::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 274 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_reference::crend1() const
```

AST · строки 274–276

```
275 Возвращает rend1 ()
```

<a id="sym-1710250"></a>

## boost::numeric::ublas::matrix_reference::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 279 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_reference::rbegin1()
```

AST · строки 279–281

```
280 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1710251"></a>

## boost::numeric::ublas::matrix_reference::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 283 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_reference::rend1()
```

AST · строки 283–285

```
284 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1710252"></a>

## boost::numeric::ublas::matrix_reference::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 291 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_reference::rbegin2() const
```

AST · строки 291–293

```
292 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710253"></a>

## boost::numeric::ublas::matrix_reference::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 295 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_reference::crbegin2() const
```

AST · строки 295–297

```
296 Возвращает rbegin2 ()
```

<a id="sym-1710254"></a>

## boost::numeric::ublas::matrix_reference::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 299 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_reference::rend2() const
```

AST · строки 299–301

```
300 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710255"></a>

## boost::numeric::ublas::matrix_reference::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 303 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_reference::crend2() const
```

AST · строки 303–305

```
304 Возвращает rend2 ()
```

<a id="sym-1710256"></a>

## boost::numeric::ublas::matrix_reference::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 308 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_reference::rbegin2()
```

AST · строки 308–310

```
309 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1710257"></a>

## boost::numeric::ublas::matrix_reference::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 312 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_reference::rend2()
```

AST · строки 312–314

```
313 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1710258"></a>

## boost::numeric::ublas::vector_matrix_binary::vector_matrix_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 349 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::vector_matrix_binary(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 349–350

```
349 Инициализирует — : e1_ (e1), e2_ (e2)
350 Пустое тело функции.
```

<a id="sym-1710259"></a>

## boost::numeric::ublas::vector_matrix_binary::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 354 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_matrix_binary::size1() const
```

AST · строки 354–356

```
355 Возвращает e1_.size ()
```

<a id="sym-1710260"></a>

## boost::numeric::ublas::vector_matrix_binary::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 358 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_matrix_binary::size2() const
```

AST · строки 358–360

```
359 Возвращает e2_.size ()
```

<a id="sym-1710261"></a>

## boost::numeric::ublas::vector_matrix_binary::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 365 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::vector_matrix_binary::expression1() const
```

Границы Ctags · строки 365–367

```
366 Возвращает e1_
```

<a id="sym-1710262"></a>

## boost::numeric::ublas::vector_matrix_binary::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 369 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::vector_matrix_binary::expression2() const
```

Границы Ctags · строки 369–371

```
370 Возвращает e2_
```

<a id="sym-1710263"></a>

## boost::numeric::ublas::vector_matrix_binary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 376 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_matrix_binary::operator () (size_type i,size_type j) const
```

AST · строки 376–378

```
377 Возвращает functor_type::apply (e1_ (i), e2_ (j))
```

<a id="sym-1710264"></a>

## boost::numeric::ublas::vector_matrix_binary::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 384 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_matrix_binary::same_closure(const vector_matrix_binary & vmb) const
```

AST · строки 384–387

```
385 Возвращает (*this).expression1 ().same_closure (vmb.expression1 ()) && (*this).expression2 ().same_closure (vmb.expression2 ())
```

<a id="sym-1710265"></a>

## boost::numeric::ublas::vector_matrix_binary::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 414 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_matrix_binary::find1(int rank,size_type i,size_type j) const
```

AST с фрагментами · строки 414–432

```
415 Объявляет — const_subiterator1_type it1 (e1_.find (i));
416 Объявляет — const_subiterator1_type it1_end (e1_.find (size1 ()));
417 Объявляет — const_subiterator2_type it2 (e2_.find (j));
418 Объявляет — const_subiterator2_type it2_end (e2_.find (size2 ()));
419 Если (it2 == it2_end || (rank == 1 && (it2.index () != j || *it2 == typename E2::value_type/*zero*/())))
420   Записывает в it1 значение it1_end
421   Записывает в it2 значение it2_end
423 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
424   Возвращает const_iterator1 (*this, it1.index (), it2.index ())
425   Ветка препроцессора — #else
426     Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
427       Возвращает const_iterator1 (*this, it1, it2, it2 != it2_end ? *it2 : typename E2::value_type/*zero*/())
428       Ветка препроцессора — #else
429         Возвращает const_iterator1 (*this, it1, it2)
```

<a id="sym-1710266"></a>

## boost::numeric::ublas::vector_matrix_binary::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 434 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_matrix_binary::find2(int rank,size_type i,size_type j) const
```

AST с фрагментами · строки 434–452

```
435 Объявляет — const_subiterator2_type it2 (e2_.find (j));
436 Объявляет — const_subiterator2_type it2_end (e2_.find (size2 ()));
437 Объявляет — const_subiterator1_type it1 (e1_.find (i));
438 Объявляет — const_subiterator1_type it1_end (e1_.find (size1 ()));
439 Если (it1 == it1_end || (rank == 1 && (it1.index () != i || *it1 == typename E1::value_type/*zero*/())))
440   Записывает в it2 значение it2_end
441   Записывает в it1 значение it1_end
443 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
444   Возвращает const_iterator2 (*this, it1.index (), it2.index ())
445   Ветка препроцессора — #else
446     Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
447       Возвращает const_iterator2 (*this, it1, it2, it1 != it1_end ? *it1 : typename E1::value_type/*zero*/())
448       Ветка препроцессора — #else
449         Возвращает const_iterator2 (*this, it1, it2)
```

<a id="sym-1710267"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 477 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1()
```

AST · строки 477–478

```
477 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ (), t2_ ()
478 Пустое тело функции.
```

<a id="sym-1710268"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 480 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1(const self_type & vmb,const const_subiterator1_type & it1,const const_subiterator2_type & it2,value_type t2)
```

AST · строки 480–481

```
480 Инициализирует — : container_const_reference<self_type> (vmb), it1_ (it1), it2_ (it2), t2_ (t2)
481 Пустое тело функции.
```

<a id="sym-1710269"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 484 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1()
```

AST · строки 484–485

```
484 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
485 Пустое тело функции.
```

<a id="sym-1710270"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 487 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator1::const_iterator1(const self_type & vmb,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 487–488

```
487 Инициализирует — : container_const_reference<self_type> (vmb), it1_ (it1), it2_ (it2)
488 Пустое тело функции.
```

<a id="sym-1710271"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 493 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator ++()
```

Границы Ctags · строки 493–496

```
494 Операция — ++ it1_
495 Возвращает *this
```

<a id="sym-1710272"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 498 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator --()
```

Границы Ctags · строки 498–501

```
499 Операция — -- it1_
500 Возвращает *this
```

<a id="sym-1710273"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 503 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 503–506

```
504 Обновляет it1_ операцией += с n
505 Возвращает *this
```

<a id="sym-1710274"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 508 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 508–511

```
509 Обновляет it1_ операцией -= с n
510 Возвращает *this
```

<a id="sym-1710275"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 513 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 513–517

```
514 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
515 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
516 Возвращает it1_ - it.it1_
```

<a id="sym-1710276"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 521 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator *() const
```

AST · строки 521–527

```
522 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
523   Возвращает functor_type::apply (*it1_, t2_)
524   Ветка препроцессора — #else
525     Возвращает functor_type::apply (*it1_, *it2_)
```

<a id="sym-1710277"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 529 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator [] (difference_type n) const
```

AST · строки 529–531

```
530 Возвращает *(*this + n)
```

<a id="sym-1710278"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 538 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::begin() const
```

AST · строки 538–540

```
539 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710279"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 545 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::cbegin() const
```

AST · строки 545–547

```
546 Возвращает begin ()
```

<a id="sym-1710280"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 552 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::end() const
```

AST · строки 552–554

```
553 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710281"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 559 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::cend() const
```

AST · строки 559–561

```
560 Возвращает end ()
```

<a id="sym-1710282"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 566 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::rbegin() const
```

AST · строки 566–568

```
567 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710283"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 573 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::crbegin() const
```

AST · строки 573–575

```
574 Возвращает rbegin ()
```

<a id="sym-1710284"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 580 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::rend() const
```

AST · строки 580–582

```
581 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710285"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 587 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::const_iterator1::crend() const
```

AST · строки 587–589

```
588 Возвращает rend ()
```

<a id="sym-1710286"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 594 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_matrix_binary::const_iterator1::index1() const
```

AST · строки 594–596

```
595 Возвращает it1_.index ()
```

<a id="sym-1710287"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 598 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_matrix_binary::const_iterator1::index2() const
```

AST · строки 598–600

```
599 Возвращает it2_.index ()
```

<a id="sym-1710288"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 604 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 604–612

```
605 Вызывает container_const_reference<self_type>::assign (&it ())
606 Записывает в it1_ значение it.it1_
607 Записывает в it2_ значение it.it2_
608 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
609   Записывает в t2_ значение it.t2_
611 Возвращает *this
```

<a id="sym-1710289"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 616 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 616–620

```
617 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
618 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
619 Возвращает it1_ == it.it1_
```

<a id="sym-1710290"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 622 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_matrix_binary::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 622–626

```
623 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
624 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
625 Возвращает it1_ < it.it1_
```

<a id="sym-1710291"></a>

## boost::numeric::ublas::vector_matrix_binary::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 642 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_matrix_binary::begin1() const
```

AST · строки 642–644

```
643 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710292"></a>

## boost::numeric::ublas::vector_matrix_binary::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 646 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_matrix_binary::cbegin1() const
```

AST · строки 646–648

```
647 Возвращает begin1 ()
```

<a id="sym-1710293"></a>

## boost::numeric::ublas::vector_matrix_binary::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 650 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_matrix_binary::end1() const
```

AST · строки 650–652

```
651 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710294"></a>

## boost::numeric::ublas::vector_matrix_binary::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::vector_matrix_binary::cend1() const
```

AST · строки 654–656

```
655 Возвращает end1 ()
```

<a id="sym-1710295"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 678 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2()
```

AST · строки 678–679

```
678 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ (), t1_ ()
679 Пустое тело функции.
```

<a id="sym-1710296"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 681 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2(const self_type & vmb,const const_subiterator1_type & it1,const const_subiterator2_type & it2,value_type t1)
```

AST · строки 681–682

```
681 Инициализирует — : container_const_reference<self_type> (vmb), it1_ (it1), it2_ (it2), t1_ (t1)
682 Пустое тело функции.
```

<a id="sym-1710297"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 685 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2()
```

AST · строки 685–686

```
685 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
686 Пустое тело функции.
```

<a id="sym-1710298"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 688 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::vector_matrix_binary::const_iterator2::const_iterator2(const self_type & vmb,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 688–689

```
688 Инициализирует — : container_const_reference<self_type> (vmb), it1_ (it1), it2_ (it2)
689 Пустое тело функции.
```

<a id="sym-1710299"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 694 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator ++()
```

Границы Ctags · строки 694–697

```
695 Операция — ++ it2_
696 Возвращает *this
```

<a id="sym-1710300"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 699 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator --()
```

Границы Ctags · строки 699–702

```
700 Операция — -- it2_
701 Возвращает *this
```

<a id="sym-1710301"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 704 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 704–707

```
705 Обновляет it2_ операцией += с n
706 Возвращает *this
```

<a id="sym-1710302"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 709 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 709–712

```
710 Обновляет it2_ операцией -= с n
711 Возвращает *this
```

<a id="sym-1710303"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 714 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 714–718

```
715 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure(it ()), external_logic ())
716 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
717 Возвращает it2_ - it.it2_
```

<a id="sym-1710304"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 722 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator *() const
```

AST · строки 722–728

```
723 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
724   Возвращает functor_type::apply (t1_, *it2_)
725   Ветка препроцессора — #else
726     Возвращает functor_type::apply (*it1_, *it2_)
```

<a id="sym-1710305"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 730 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator [] (difference_type n) const
```

AST · строки 730–732

```
731 Возвращает *(*this + n)
```

<a id="sym-1710306"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 739 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::begin() const
```

AST · строки 739–741

```
740 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710307"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 746 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::cbegin() const
```

AST · строки 746–748

```
747 Возвращает begin ()
```

<a id="sym-1710308"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 753 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::end() const
```

AST · строки 753–755

```
754 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710309"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 760 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::cend() const
```

AST · строки 760–762

```
761 Возвращает end ()
```

<a id="sym-1710310"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 767 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::rbegin() const
```

AST · строки 767–769

```
768 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710311"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 774 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::crbegin() const
```

AST · строки 774–776

```
775 Возвращает rbegin ()
```

<a id="sym-1710312"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 781 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::rend() const
```

AST · строки 781–783

```
782 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710313"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 788 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::const_iterator2::crend() const
```

AST · строки 788–790

```
789 Возвращает rend ()
```

<a id="sym-1710314"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 795 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_matrix_binary::const_iterator2::index1() const
```

AST · строки 795–797

```
796 Возвращает it1_.index ()
```

<a id="sym-1710315"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 799 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::vector_matrix_binary::const_iterator2::index2() const
```

AST · строки 799–801

```
800 Возвращает it2_.index ()
```

<a id="sym-1710316"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 805 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 805–813

```
806 Вызывает container_const_reference<self_type>::assign (&it ())
807 Записывает в it1_ значение it.it1_
808 Записывает в it2_ значение it.it2_
809 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
810   Записывает в t1_ значение it.t1_
812 Возвращает *this
```

<a id="sym-1710317"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 817 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 817–821

```
818 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure( it ()), external_logic ())
819 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
820 Возвращает it2_ == it.it2_
```

<a id="sym-1710318"></a>

## boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 823 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::vector_matrix_binary::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 823–827

```
824 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
825 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
826 Возвращает it2_ < it.it2_
```

<a id="sym-1710319"></a>

## boost::numeric::ublas::vector_matrix_binary::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 843 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_matrix_binary::begin2() const
```

AST · строки 843–845

```
844 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710320"></a>

## boost::numeric::ublas::vector_matrix_binary::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 847 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_matrix_binary::cbegin2() const
```

AST · строки 847–849

```
848 Возвращает begin2 ()
```

<a id="sym-1710321"></a>

## boost::numeric::ublas::vector_matrix_binary::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 851 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_matrix_binary::end2() const
```

AST · строки 851–853

```
852 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710322"></a>

## boost::numeric::ublas::vector_matrix_binary::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 855 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::vector_matrix_binary::cend2() const
```

AST · строки 855–857

```
856 Возвращает end2 ()
```

<a id="sym-1710323"></a>

## boost::numeric::ublas::vector_matrix_binary::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 862 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::rbegin1() const
```

AST · строки 862–864

```
863 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710324"></a>

## boost::numeric::ublas::vector_matrix_binary::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 866 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::crbegin1() const
```

AST · строки 866–868

```
867 Возвращает rbegin1 ()
```

<a id="sym-1710325"></a>

## boost::numeric::ublas::vector_matrix_binary::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 870 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::rend1() const
```

AST · строки 870–872

```
871 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710326"></a>

## boost::numeric::ublas::vector_matrix_binary::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 874 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::vector_matrix_binary::crend1() const
```

AST · строки 874–876

```
875 Возвращает rend1 ()
```

<a id="sym-1710327"></a>

## boost::numeric::ublas::vector_matrix_binary::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 878 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::rbegin2() const
```

AST · строки 878–880

```
879 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710328"></a>

## boost::numeric::ublas::vector_matrix_binary::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 882 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::crbegin2() const
```

AST · строки 882–884

```
883 Возвращает rbegin2 ()
```

<a id="sym-1710329"></a>

## boost::numeric::ublas::vector_matrix_binary::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 886 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::rend2() const
```

AST · строки 886–888

```
887 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710330"></a>

## boost::numeric::ublas::vector_matrix_binary::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 890 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::vector_matrix_binary::crend2() const
```

AST · строки 890–892

```
891 Возвращает rend2 ()
```

<a id="sym-1710331"></a>

## boost::numeric::ublas::outer_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 914 · function

```
BOOST_UBLAS_INLINE typename vector_matrix_binary_traits<E1,E2,scalar_multiplies<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::outer_prod(const vector_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 914–919

```
916 Вызывает BOOST_STATIC_ASSERT (E1::complexity == 0 && E2::complexity == 0)
917 Операция — typedef typename vector_matrix_binary_traits<E1, E2, scalar_multiplies<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
918 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710332"></a>

## boost::numeric::ublas::matrix_unary1::matrix_unary1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 947 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary1::matrix_unary1(const expression_type & e)
```

AST · строки 947–948

```
947 Инициализирует — : e_ (e)
948 Пустое тело функции.
```

<a id="sym-1710333"></a>

## boost::numeric::ublas::matrix_unary1::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 952 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary1::size1() const
```

AST · строки 952–954

```
953 Возвращает e_.size1 ()
```

<a id="sym-1710334"></a>

## boost::numeric::ublas::matrix_unary1::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 956 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary1::size2() const
```

AST · строки 956–958

```
957 Возвращает e_.size2 ()
```

<a id="sym-1710335"></a>

## boost::numeric::ublas::matrix_unary1::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 963 · function

```
BOOST_UBLAS_INLINE const expression_closure_type & boost::numeric::ublas::matrix_unary1::expression() const
```

Границы Ctags · строки 963–965

```
964 Возвращает e_
```

<a id="sym-1710336"></a>

## boost::numeric::ublas::matrix_unary1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 970 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary1::operator () (size_type i,size_type j) const
```

AST · строки 970–972

```
971 Возвращает functor_type::apply (e_ (i, j))
```

<a id="sym-1710337"></a>

## boost::numeric::ublas::matrix_unary1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 976 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary1::operator () (size_type i) const
```

AST · строки 976–978

```
977 Возвращает functor_type::apply (e_ (i))
```

<a id="sym-1710338"></a>

## boost::numeric::ublas::matrix_unary1::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 983 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary1::same_closure(const matrix_unary1 & mu1) const
```

AST · строки 983–985

```
984 Возвращает (*this).expression ().same_closure (mu1.expression ())
```

<a id="sym-1710339"></a>

## boost::numeric::ublas::matrix_unary1::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1010 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary1::find1(int rank,size_type i,size_type j) const
```

AST · строки 1010–1017

```
1011 Объявляет — const_subiterator1_type it1 (e_.find1 (rank, i, j));
1012 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1013   Возвращает const_iterator1 (*this, it1.index1 (), it1.index2 ())
1014   Ветка препроцессора — #else
1015     Возвращает const_iterator1 (*this, it1)
```

<a id="sym-1710340"></a>

## boost::numeric::ublas::matrix_unary1::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1019 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary1::find2(int rank,size_type i,size_type j) const
```

AST · строки 1019–1026

```
1020 Объявляет — const_subiterator2_type it2 (e_.find2 (rank, i, j));
1021 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1022   Возвращает const_iterator2 (*this, it2.index1 (), it2.index2 ())
1023   Ветка препроцессора — #else
1024     Возвращает const_iterator2 (*this, it2)
```

<a id="sym-1710341"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1048 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary1::const_iterator1::const_iterator1()
```

AST · строки 1048–1049

```
1048 Инициализирует — : container_const_reference<self_type> (), it_ ()
1049 Пустое тело функции.
```

<a id="sym-1710342"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1051 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary1::const_iterator1::const_iterator1(const self_type & mu,const const_subiterator1_type & it)
```

AST · строки 1051–1052

```
1051 Инициализирует — : container_const_reference<self_type> (mu), it_ (it)
1052 Пустое тело функции.
```

<a id="sym-1710343"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1056 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary1::const_iterator1::operator ++()
```

Границы Ctags · строки 1056–1059

```
1057 Операция — ++ it_
1058 Возвращает *this
```

<a id="sym-1710344"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1061 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary1::const_iterator1::operator --()
```

Границы Ctags · строки 1061–1064

```
1062 Операция — -- it_
1063 Возвращает *this
```

<a id="sym-1710345"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1066 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary1::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1066–1069

```
1067 Обновляет it_ операцией += с n
1068 Возвращает *this
```

<a id="sym-1710346"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1071 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary1::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1071–1074

```
1072 Обновляет it_ операцией -= с n
1073 Возвращает *this
```

<a id="sym-1710347"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1076 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_unary1::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1076–1079

```
1077 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1078 Возвращает it_ - it.it_
```

<a id="sym-1710348"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1083 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary1::const_iterator1::operator *() const
```

AST · строки 1083–1085

```
1084 Возвращает functor_type::apply (*it_)
```

<a id="sym-1710349"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1087 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary1::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1087–1089

```
1088 Возвращает *(*this + n)
```

<a id="sym-1710350"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1096 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::begin() const
```

AST · строки 1096–1098

```
1097 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710351"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1103 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::cbegin() const
```

AST · строки 1103–1105

```
1104 Возвращает begin ()
```

<a id="sym-1710352"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1110 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::end() const
```

AST · строки 1110–1112

```
1111 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710353"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1117 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::cend() const
```

AST · строки 1117–1119

```
1118 Возвращает end ()
```

<a id="sym-1710354"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1124 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::rbegin() const
```

AST · строки 1124–1126

```
1125 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710355"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1131 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::crbegin() const
```

AST · строки 1131–1133

```
1132 Возвращает rbegin ()
```

<a id="sym-1710356"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1138 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::rend() const
```

AST · строки 1138–1140

```
1139 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710357"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1145 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::const_iterator1::crend() const
```

AST · строки 1145–1147

```
1146 Возвращает rend ()
```

<a id="sym-1710358"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1152 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary1::const_iterator1::index1() const
```

AST · строки 1152–1154

```
1153 Возвращает it_.index1 ()
```

<a id="sym-1710359"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1156 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary1::const_iterator1::index2() const
```

AST · строки 1156–1158

```
1157 Возвращает it_.index2 ()
```

<a id="sym-1710360"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1162 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary1::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1162–1166

```
1163 Вызывает container_const_reference<self_type>::assign (&it ())
1164 Записывает в it_ значение it.it_
1165 Возвращает *this
```

<a id="sym-1710361"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1170 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary1::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1170–1173

```
1171 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1172 Возвращает it_ == it.it_
```

<a id="sym-1710362"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1175 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary1::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1175–1178

```
1176 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1177 Возвращает it_ < it.it_
```

<a id="sym-1710363"></a>

## boost::numeric::ublas::matrix_unary1::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1186 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary1::begin1() const
```

AST · строки 1186–1188

```
1187 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710364"></a>

## boost::numeric::ublas::matrix_unary1::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1190 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary1::cbegin1() const
```

AST · строки 1190–1192

```
1191 Возвращает begin1 ()
```

<a id="sym-1710365"></a>

## boost::numeric::ublas::matrix_unary1::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1194 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary1::end1() const
```

AST · строки 1194–1196

```
1195 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710366"></a>

## boost::numeric::ublas::matrix_unary1::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1198 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary1::cend1() const
```

AST · строки 1198–1200

```
1199 Возвращает end1 ()
```

<a id="sym-1710367"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1219 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary1::const_iterator2::const_iterator2()
```

AST · строки 1219–1220

```
1219 Инициализирует — : container_const_reference<self_type> (), it_ ()
1220 Пустое тело функции.
```

<a id="sym-1710368"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1222 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary1::const_iterator2::const_iterator2(const self_type & mu,const const_subiterator2_type & it)
```

AST · строки 1222–1223

```
1222 Инициализирует — : container_const_reference<self_type> (mu), it_ (it)
1223 Пустое тело функции.
```

<a id="sym-1710369"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1227 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary1::const_iterator2::operator ++()
```

Границы Ctags · строки 1227–1230

```
1228 Операция — ++ it_
1229 Возвращает *this
```

<a id="sym-1710370"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1232 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary1::const_iterator2::operator --()
```

Границы Ctags · строки 1232–1235

```
1233 Операция — -- it_
1234 Возвращает *this
```

<a id="sym-1710371"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1237 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary1::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1237–1240

```
1238 Обновляет it_ операцией += с n
1239 Возвращает *this
```

<a id="sym-1710372"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1242 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary1::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1242–1245

```
1243 Обновляет it_ операцией -= с n
1244 Возвращает *this
```

<a id="sym-1710373"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1247 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_unary1::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 1247–1250

```
1248 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1249 Возвращает it_ - it.it_
```

<a id="sym-1710374"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1254 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary1::const_iterator2::operator *() const
```

AST · строки 1254–1256

```
1255 Возвращает functor_type::apply (*it_)
```

<a id="sym-1710375"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1258 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary1::const_iterator2::operator [] (difference_type n) const
```

AST · строки 1258–1260

```
1259 Возвращает *(*this + n)
```

<a id="sym-1710376"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1267 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::begin() const
```

AST · строки 1267–1269

```
1268 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710377"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1274 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::cbegin() const
```

AST · строки 1274–1276

```
1275 Возвращает begin ()
```

<a id="sym-1710378"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1281 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::end() const
```

AST · строки 1281–1283

```
1282 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710379"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1288 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::cend() const
```

AST · строки 1288–1290

```
1289 Возвращает end ()
```

<a id="sym-1710380"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1295 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::rbegin() const
```

AST · строки 1295–1297

```
1296 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710381"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1302 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::crbegin() const
```

AST · строки 1302–1304

```
1303 Возвращает rbegin ()
```

<a id="sym-1710382"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1309 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::rend() const
```

AST · строки 1309–1311

```
1310 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710383"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1316 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::const_iterator2::crend() const
```

AST · строки 1316–1318

```
1317 Возвращает rend ()
```

<a id="sym-1710384"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1323 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary1::const_iterator2::index1() const
```

AST · строки 1323–1325

```
1324 Возвращает it_.index1 ()
```

<a id="sym-1710385"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1327 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary1::const_iterator2::index2() const
```

AST · строки 1327–1329

```
1328 Возвращает it_.index2 ()
```

<a id="sym-1710386"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1333 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary1::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 1333–1337

```
1334 Вызывает container_const_reference<self_type>::assign (&it ())
1335 Записывает в it_ значение it.it_
1336 Возвращает *this
```

<a id="sym-1710387"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1341 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary1::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 1341–1344

```
1342 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1343 Возвращает it_ == it.it_
```

<a id="sym-1710388"></a>

## boost::numeric::ublas::matrix_unary1::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1346 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary1::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 1346–1349

```
1347 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1348 Возвращает it_ < it.it_
```

<a id="sym-1710389"></a>

## boost::numeric::ublas::matrix_unary1::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1357 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary1::begin2() const
```

AST · строки 1357–1359

```
1358 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710390"></a>

## boost::numeric::ublas::matrix_unary1::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1361 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary1::cbegin2() const
```

AST · строки 1361–1363

```
1362 Возвращает begin2 ()
```

<a id="sym-1710391"></a>

## boost::numeric::ublas::matrix_unary1::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1365 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary1::end2() const
```

AST · строки 1365–1367

```
1366 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710392"></a>

## boost::numeric::ublas::matrix_unary1::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1369 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary1::cend2() const
```

AST · строки 1369–1371

```
1370 Возвращает end2 ()
```

<a id="sym-1710393"></a>

## boost::numeric::ublas::matrix_unary1::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1376 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::rbegin1() const
```

AST · строки 1376–1378

```
1377 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710394"></a>

## boost::numeric::ublas::matrix_unary1::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1380 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::crbegin1() const
```

AST · строки 1380–1382

```
1381 Возвращает rbegin1 ()
```

<a id="sym-1710395"></a>

## boost::numeric::ublas::matrix_unary1::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1384 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::rend1() const
```

AST · строки 1384–1386

```
1385 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710396"></a>

## boost::numeric::ublas::matrix_unary1::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1388 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary1::crend1() const
```

AST · строки 1388–1390

```
1389 Возвращает rend1 ()
```

<a id="sym-1710397"></a>

## boost::numeric::ublas::matrix_unary1::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1393 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::rbegin2() const
```

AST · строки 1393–1395

```
1394 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710398"></a>

## boost::numeric::ublas::matrix_unary1::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1397 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::crbegin2() const
```

AST · строки 1397–1399

```
1398 Возвращает rbegin2 ()
```

<a id="sym-1710399"></a>

## boost::numeric::ublas::matrix_unary1::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1401 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::rend2() const
```

AST · строки 1401–1403

```
1402 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710400"></a>

## boost::numeric::ublas::matrix_unary1::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1405 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary1::crend2() const
```

AST · строки 1405–1407

```
1406 Возвращает rend2 ()
```

<a id="sym-1710401"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1427 · function

```
BOOST_UBLAS_INLINE typename matrix_unary1_traits<E,scalar_negate<typename E::value_type>>::result_type boost::numeric::ublas::operator -(const matrix_expression<E> & e)
```

AST · строки 1427–1430

```
1428 Операция — typedef typename matrix_unary1_traits<E, scalar_negate<typename E::value_type> >::expression_type expression_type;
1429 Возвращает expression_type (e ())
```

<a id="sym-1710402"></a>

## boost::numeric::ublas::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1436 · function

```
BOOST_UBLAS_INLINE typename matrix_unary1_traits<E,scalar_conj<typename E::value_type>>::result_type boost::numeric::ublas::conj(const matrix_expression<E> & e)
```

AST · строки 1436–1439

```
1437 Операция — typedef typename matrix_unary1_traits<E, scalar_conj<typename E::value_type> >::expression_type expression_type;
1438 Возвращает expression_type (e ())
```

<a id="sym-1710403"></a>

## boost::numeric::ublas::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1445 · function

```
BOOST_UBLAS_INLINE typename matrix_unary1_traits<E,scalar_real<typename E::value_type>>::result_type boost::numeric::ublas::real(const matrix_expression<E> & e)
```

AST · строки 1445–1448

```
1446 Операция — typedef typename matrix_unary1_traits<E, scalar_real<typename E::value_type> >::expression_type expression_type;
1447 Возвращает expression_type (e ())
```

<a id="sym-1710404"></a>

## boost::numeric::ublas::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1454 · function

```
BOOST_UBLAS_INLINE typename matrix_unary1_traits<E,scalar_imag<typename E::value_type>>::result_type boost::numeric::ublas::imag(const matrix_expression<E> & e)
```

AST · строки 1454–1457

```
1455 Операция — typedef typename matrix_unary1_traits<E, scalar_imag<typename E::value_type> >::expression_type expression_type;
1456 Возвращает expression_type (e ())
```

<a id="sym-1710405"></a>

## boost::numeric::ublas::matrix_unary2::matrix_unary2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1500 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary2::matrix_unary2(expression_type & e)
```

AST · строки 1500–1501

```
1500 Инициализирует — : e_ (e)
1501 Пустое тело функции.
```

<a id="sym-1710406"></a>

## boost::numeric::ublas::matrix_unary2::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1505 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary2::size1() const
```

AST · строки 1505–1507

```
1506 Возвращает e_.size2 ()
```

<a id="sym-1710407"></a>

## boost::numeric::ublas::matrix_unary2::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1509 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary2::size2() const
```

AST · строки 1509–1511

```
1510 Возвращает e_.size1 ()
```

<a id="sym-1710408"></a>

## boost::numeric::ublas::matrix_unary2::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1516 · function

```
BOOST_UBLAS_INLINE const expression_closure_type & boost::numeric::ublas::matrix_unary2::expression() const
```

Границы Ctags · строки 1516–1518

```
1517 Возвращает e_
```

<a id="sym-1710409"></a>

## boost::numeric::ublas::matrix_unary2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1523 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary2::operator () (size_type i,size_type j) const
```

AST · строки 1523–1525

```
1524 Возвращает functor_type::apply (e_ (j, i))
```

<a id="sym-1710410"></a>

## boost::numeric::ublas::matrix_unary2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1527 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_unary2::operator () (size_type i,size_type j)
```

AST · строки 1527–1530

```
1528 Вызывает BOOST_STATIC_ASSERT ((boost::is_same<functor_type, scalar_identity<value_type > >::value))
1529 Возвращает e_ (j, i)
```

<a id="sym-1710411"></a>

## boost::numeric::ublas::matrix_unary2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1534 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary2::operator () (size_type i) const
```

AST · строки 1534–1536

```
1535 Возвращает functor_type::apply (e_ (i))
```

<a id="sym-1710412"></a>

## boost::numeric::ublas::matrix_unary2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1538 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_unary2::operator () (size_type i)
```

AST · строки 1538–1541

```
1539 Вызывает BOOST_STATIC_ASSERT ((boost::is_same<functor_type, scalar_identity<value_type > >::value))
1540 Возвращает e_ (i)
```

<a id="sym-1710413"></a>

## boost::numeric::ublas::matrix_unary2::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1545 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary2::same_closure(const matrix_unary2 & mu2) const
```

AST · строки 1545–1547

```
1546 Возвращает (*this).expression ().same_closure (mu2.expression ())
```

<a id="sym-1710414"></a>

## boost::numeric::ublas::matrix_unary2::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1572 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary2::find1(int rank,size_type i,size_type j) const
```

AST · строки 1572–1579

```
1573 Объявляет — const_subiterator1_type it1 (e_.find2 (rank, j, i));
1574 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1575   Возвращает const_iterator1 (*this, it1.index2 (), it1.index1 ())
1576   Ветка препроцессора — #else
1577     Возвращает const_iterator1 (*this, it1)
```

<a id="sym-1710415"></a>

## boost::numeric::ublas::matrix_unary2::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1581 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary2::find2(int rank,size_type i,size_type j) const
```

AST · строки 1581–1588

```
1582 Объявляет — const_subiterator2_type it2 (e_.find1 (rank, j, i));
1583 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
1584   Возвращает const_iterator2 (*this, it2.index2 (), it2.index1 ())
1585   Ветка препроцессора — #else
1586     Возвращает const_iterator2 (*this, it2)
```

<a id="sym-1710416"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1610 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary2::const_iterator1::const_iterator1()
```

AST · строки 1610–1611

```
1610 Инициализирует — : container_const_reference<self_type> (), it_ ()
1611 Пустое тело функции.
```

<a id="sym-1710417"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1613 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary2::const_iterator1::const_iterator1(const self_type & mu,const const_subiterator1_type & it)
```

AST · строки 1613–1614

```
1613 Инициализирует — : container_const_reference<self_type> (mu), it_ (it)
1614 Пустое тело функции.
```

<a id="sym-1710418"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1618 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary2::const_iterator1::operator ++()
```

Границы Ctags · строки 1618–1621

```
1619 Операция — ++ it_
1620 Возвращает *this
```

<a id="sym-1710419"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1623 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary2::const_iterator1::operator --()
```

Границы Ctags · строки 1623–1626

```
1624 Операция — -- it_
1625 Возвращает *this
```

<a id="sym-1710420"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1628 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary2::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 1628–1631

```
1629 Обновляет it_ операцией += с n
1630 Возвращает *this
```

<a id="sym-1710421"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1633 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary2::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 1633–1636

```
1634 Обновляет it_ операцией -= с n
1635 Возвращает *this
```

<a id="sym-1710422"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1638 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_unary2::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 1638–1641

```
1639 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1640 Возвращает it_ - it.it_
```

<a id="sym-1710423"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1645 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary2::const_iterator1::operator *() const
```

AST · строки 1645–1647

```
1646 Возвращает functor_type::apply (*it_)
```

<a id="sym-1710424"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1649 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary2::const_iterator1::operator [] (difference_type n) const
```

AST · строки 1649–1651

```
1650 Возвращает *(*this + n)
```

<a id="sym-1710425"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1658 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::begin() const
```

AST · строки 1658–1660

```
1659 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710426"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1665 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::cbegin() const
```

AST · строки 1665–1667

```
1666 Возвращает begin ()
```

<a id="sym-1710427"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1672 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::end() const
```

AST · строки 1672–1674

```
1673 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710428"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1679 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::cend() const
```

AST · строки 1679–1681

```
1680 Возвращает end ()
```

<a id="sym-1710429"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1686 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::rbegin() const
```

AST · строки 1686–1688

```
1687 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710430"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1693 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::crbegin() const
```

AST · строки 1693–1695

```
1694 Возвращает rbegin ()
```

<a id="sym-1710431"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1700 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::rend() const
```

AST · строки 1700–1702

```
1701 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710432"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1707 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::const_iterator1::crend() const
```

AST · строки 1707–1709

```
1708 Возвращает rend ()
```

<a id="sym-1710433"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1714 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary2::const_iterator1::index1() const
```

AST · строки 1714–1716

```
1715 Возвращает it_.index2 ()
```

<a id="sym-1710434"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1718 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary2::const_iterator1::index2() const
```

AST · строки 1718–1720

```
1719 Возвращает it_.index1 ()
```

<a id="sym-1710435"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1724 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_unary2::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 1724–1728

```
1725 Вызывает container_const_reference<self_type>::assign (&it ())
1726 Записывает в it_ значение it.it_
1727 Возвращает *this
```

<a id="sym-1710436"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1732 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary2::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 1732–1735

```
1733 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1734 Возвращает it_ == it.it_
```

<a id="sym-1710437"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1737 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary2::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 1737–1740

```
1738 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1739 Возвращает it_ < it.it_
```

<a id="sym-1710438"></a>

## boost::numeric::ublas::matrix_unary2::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1748 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary2::begin1() const
```

AST · строки 1748–1750

```
1749 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710439"></a>

## boost::numeric::ublas::matrix_unary2::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1752 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary2::cbegin1() const
```

AST · строки 1752–1754

```
1753 Возвращает begin1 ()
```

<a id="sym-1710440"></a>

## boost::numeric::ublas::matrix_unary2::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1756 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary2::end1() const
```

AST · строки 1756–1758

```
1757 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710441"></a>

## boost::numeric::ublas::matrix_unary2::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1760 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_unary2::cend1() const
```

AST · строки 1760–1762

```
1761 Возвращает end1 ()
```

<a id="sym-1710442"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1781 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary2::const_iterator2::const_iterator2()
```

AST · строки 1781–1782

```
1781 Инициализирует — : container_const_reference<self_type> (), it_ ()
1782 Пустое тело функции.
```

<a id="sym-1710443"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1784 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_unary2::const_iterator2::const_iterator2(const self_type & mu,const const_subiterator2_type & it)
```

AST · строки 1784–1785

```
1784 Инициализирует — : container_const_reference<self_type> (mu), it_ (it)
1785 Пустое тело функции.
```

<a id="sym-1710444"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1789 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary2::const_iterator2::operator ++()
```

Границы Ctags · строки 1789–1792

```
1790 Операция — ++ it_
1791 Возвращает *this
```

<a id="sym-1710445"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1794 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary2::const_iterator2::operator --()
```

Границы Ctags · строки 1794–1797

```
1795 Операция — -- it_
1796 Возвращает *this
```

<a id="sym-1710446"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1799 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary2::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 1799–1802

```
1800 Обновляет it_ операцией += с n
1801 Возвращает *this
```

<a id="sym-1710447"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1804 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary2::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 1804–1807

```
1805 Обновляет it_ операцией -= с n
1806 Возвращает *this
```

<a id="sym-1710448"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1809 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_unary2::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 1809–1812

```
1810 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1811 Возвращает it_ - it.it_
```

<a id="sym-1710449"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1816 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary2::const_iterator2::operator *() const
```

AST · строки 1816–1818

```
1817 Возвращает functor_type::apply (*it_)
```

<a id="sym-1710450"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1820 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_unary2::const_iterator2::operator [] (difference_type n) const
```

AST · строки 1820–1822

```
1821 Возвращает *(*this + n)
```

<a id="sym-1710451"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1829 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::begin() const
```

AST · строки 1829–1831

```
1830 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710452"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1836 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::cbegin() const
```

AST · строки 1836–1838

```
1837 Возвращает begin ()
```

<a id="sym-1710453"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1843 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::end() const
```

AST · строки 1843–1845

```
1844 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710454"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1850 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::cend() const
```

AST · строки 1850–1852

```
1851 Возвращает end ()
```

<a id="sym-1710455"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1857 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::rbegin() const
```

AST · строки 1857–1859

```
1858 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710456"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1864 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::crbegin() const
```

AST · строки 1864–1866

```
1865 Возвращает rbegin ()
```

<a id="sym-1710457"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1871 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::rend() const
```

AST · строки 1871–1873

```
1872 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710458"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1878 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::const_iterator2::crend() const
```

AST · строки 1878–1880

```
1879 Возвращает rend ()
```

<a id="sym-1710459"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1885 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary2::const_iterator2::index1() const
```

AST · строки 1885–1887

```
1886 Возвращает it_.index2 ()
```

<a id="sym-1710460"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1889 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_unary2::const_iterator2::index2() const
```

AST · строки 1889–1891

```
1890 Возвращает it_.index1 ()
```

<a id="sym-1710461"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1895 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_unary2::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 1895–1899

```
1896 Вызывает container_const_reference<self_type>::assign (&it ())
1897 Записывает в it_ значение it.it_
1898 Возвращает *this
```

<a id="sym-1710462"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1903 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary2::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 1903–1906

```
1904 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1905 Возвращает it_ == it.it_
```

<a id="sym-1710463"></a>

## boost::numeric::ublas::matrix_unary2::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1908 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_unary2::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 1908–1911

```
1909 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1910 Возвращает it_ < it.it_
```

<a id="sym-1710464"></a>

## boost::numeric::ublas::matrix_unary2::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1919 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary2::begin2() const
```

AST · строки 1919–1921

```
1920 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710465"></a>

## boost::numeric::ublas::matrix_unary2::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1923 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary2::cbegin2() const
```

AST · строки 1923–1925

```
1924 Возвращает begin2 ()
```

<a id="sym-1710466"></a>

## boost::numeric::ublas::matrix_unary2::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1927 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary2::end2() const
```

AST · строки 1927–1929

```
1928 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710467"></a>

## boost::numeric::ublas::matrix_unary2::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1931 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_unary2::cend2() const
```

AST · строки 1931–1933

```
1932 Возвращает end2 ()
```

<a id="sym-1710468"></a>

## boost::numeric::ublas::matrix_unary2::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1938 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::rbegin1() const
```

AST · строки 1938–1940

```
1939 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710469"></a>

## boost::numeric::ublas::matrix_unary2::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1942 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::crbegin1() const
```

AST · строки 1942–1944

```
1943 Возвращает rbegin1 ()
```

<a id="sym-1710470"></a>

## boost::numeric::ublas::matrix_unary2::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1946 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::rend1() const
```

AST · строки 1946–1948

```
1947 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710471"></a>

## boost::numeric::ublas::matrix_unary2::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1950 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_unary2::crend1() const
```

AST · строки 1950–1952

```
1951 Возвращает rend1 ()
```

<a id="sym-1710472"></a>

## boost::numeric::ublas::matrix_unary2::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1955 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::rbegin2() const
```

AST · строки 1955–1957

```
1956 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710473"></a>

## boost::numeric::ublas::matrix_unary2::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1959 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::crbegin2() const
```

AST · строки 1959–1961

```
1960 Возвращает rbegin2 ()
```

<a id="sym-1710474"></a>

## boost::numeric::ublas::matrix_unary2::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1963 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::rend2() const
```

AST · строки 1963–1965

```
1964 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710475"></a>

## boost::numeric::ublas::matrix_unary2::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1967 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_unary2::crend2() const
```

AST · строки 1967–1969

```
1968 Возвращает rend2 ()
```

<a id="sym-1710476"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1989 · function

```
BOOST_UBLAS_INLINE typename matrix_unary2_traits<const E,scalar_identity<typename E::value_type>>::result_type boost::numeric::ublas::trans(const matrix_expression<E> & e)
```

AST · строки 1989–1992

```
1990 Операция — typedef typename matrix_unary2_traits<const E, scalar_identity<typename E::value_type> >::expression_type expression_type;
1991 Возвращает expression_type (e ())
```

<a id="sym-1710477"></a>

## boost::numeric::ublas::trans

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 1996 · function

```
BOOST_UBLAS_INLINE typename matrix_unary2_traits<E,scalar_identity<typename E::value_type>>::result_type boost::numeric::ublas::trans(matrix_expression<E> & e)
```

AST · строки 1996–1999

```
1997 Операция — typedef typename matrix_unary2_traits<E, scalar_identity<typename E::value_type> >::expression_type expression_type;
1998 Возвращает expression_type (e ())
```

<a id="sym-1710478"></a>

## boost::numeric::ublas::herm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2005 · function

```
BOOST_UBLAS_INLINE typename matrix_unary2_traits<E,scalar_conj<typename E::value_type>>::result_type boost::numeric::ublas::herm(const matrix_expression<E> & e)
```

AST · строки 2005–2008

```
2006 Операция — typedef typename matrix_unary2_traits<E, scalar_conj<typename E::value_type> >::expression_type expression_type;
2007 Возвращает expression_type (e ())
```

<a id="sym-1710479"></a>

## boost::numeric::ublas::matrix_binary::matrix_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2038 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary::matrix_binary(const E1 & e1,const E2 & e2)
```

AST · строки 2038–2039

```
2038 Инициализирует — : e1_ (e1), e2_ (e2)
2039 Пустое тело функции.
```

<a id="sym-1710480"></a>

## boost::numeric::ublas::matrix_binary::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2043 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary::size1() const
```

AST · строки 2043–2045

```
2044 Возвращает BOOST_UBLAS_SAME (e1_.size1 (), e2_.size1 ())
```

<a id="sym-1710481"></a>

## boost::numeric::ublas::matrix_binary::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2047 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary::size2() const
```

AST · строки 2047–2049

```
2048 Возвращает BOOST_UBLAS_SAME (e1_.size2 (), e2_.size2 ())
```

<a id="sym-1710482"></a>

## boost::numeric::ublas::matrix_binary::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2054 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::matrix_binary::expression1() const
```

Границы Ctags · строки 2054–2056

```
2055 Возвращает e1_
```

<a id="sym-1710483"></a>

## boost::numeric::ublas::matrix_binary::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2058 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::matrix_binary::expression2() const
```

Границы Ctags · строки 2058–2060

```
2059 Возвращает e2_
```

<a id="sym-1710484"></a>

## boost::numeric::ublas::matrix_binary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2065 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary::operator () (size_type i,size_type j) const
```

AST · строки 2065–2067

```
2066 Возвращает functor_type::apply (e1_ (i, j), e2_ (i, j))
```

<a id="sym-1710485"></a>

## boost::numeric::ublas::matrix_binary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2071 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary::operator () (size_type i) const
```

AST · строки 2071–2073

```
2072 Возвращает functor_type::apply (e1_ (i), e2_ (i))
```

<a id="sym-1710486"></a>

## boost::numeric::ublas::matrix_binary::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2077 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary::same_closure(const matrix_binary & mb) const
```

AST · строки 2077–2080

```
2078 Возвращает (*this).expression1 ().same_closure (mb.expression1 ()) && (*this).expression2 ().same_closure (mb.expression2 ())
```

<a id="sym-1710487"></a>

## boost::numeric::ublas::matrix_binary::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2111 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary::find1(int rank,size_type i,size_type j) const
```

AST с фрагментами · строки 2111–2125

```
2112 Объявляет — const_iterator11_type it11 (e1_.find1 (rank, i, j));
2113 Объявляет — const_iterator11_type it11_end (e1_.find1 (rank, size1 (), j));
2114 Объявляет — const_iterator21_type it21 (e2_.find1 (rank, i, j));
2115 Объявляет — const_iterator21_type it21_end (e2_.find1 (rank, size1 (), j));
2116 Вызывает BOOST_UBLAS_CHECK (rank == 0 || it11 == it11_end || it11.index2 () == j, internal_logic ())
2117 Обновляет BOOST_UBLAS_CHECK (rank == 0 || it21 == it21_end || it21.index2 () == j, internal_logic ()) операцией i = с (std::min) (it11 != it11_end ? it11.index1 () : size1 (), it21 != it21_end ? it21.index1 () : size1 ())
2120 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2121   Возвращает const_iterator1 (*this, i, j)
2122   Ветка препроцессора — #else
2123     Возвращает const_iterator1 (*this, i, j, it11, it11_end, it21, it21_end)
```

<a id="sym-1710488"></a>

## boost::numeric::ublas::matrix_binary::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2127 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary::find2(int rank,size_type i,size_type j) const
```

AST с фрагментами · строки 2127–2141

```
2128 Объявляет — const_iterator12_type it12 (e1_.find2 (rank, i, j));
2129 Объявляет — const_iterator12_type it12_end (e1_.find2 (rank, i, size2 ()));
2130 Объявляет — const_iterator22_type it22 (e2_.find2 (rank, i, j));
2131 Объявляет — const_iterator22_type it22_end (e2_.find2 (rank, i, size2 ()));
2132 Вызывает BOOST_UBLAS_CHECK (rank == 0 || it12 == it12_end || it12.index1 () == i, internal_logic ())
2133 Обновляет BOOST_UBLAS_CHECK (rank == 0 || it22 == it22_end || it22.index1 () == i, internal_logic ()) операцией j = с (std::min) (it12 != it12_end ? it12.index2 () : size2 (), it22 != it22_end ? it22.index2 () : size2 ())
2136 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2137   Возвращает const_iterator2 (*this, i, j)
2138   Ветка препроцессора — #else
2139     Возвращает const_iterator2 (*this, i, j, it12, it12_end, it22, it22_end)
```

<a id="sym-1710489"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2165 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary::const_iterator1::const_iterator1()
```

AST · строки 2165–2166

```
2165 Инициализирует — : container_const_reference<self_type> (), i_ (), j_ (), it1_ (), it1_end_ (), it2_ (), it2_end_ ()
2166 Пустое тело функции.
```

<a id="sym-1710490"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2168 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary::const_iterator1::const_iterator1(const self_type & mb,size_type i,size_type j,const const_iterator11_type & it1,const const_iterator11_type & it1_end,const const_iterator21_type & it2,const const_iterator21_type & it2_end)
```

AST · строки 2168–2171

```
2170 Инициализирует — : container_const_reference<self_type> (mb), i_ (i), j_ (j), it1_ (it1), it1_end_ (it1_end), it2_ (it2), it2_end_ (it2_end)
2171 Пустое тело функции.
```

<a id="sym-1710491"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2176 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::increment(dense_random_access_iterator_tag)
```

AST · строки 2176–2178

```
2177 Операция — ++ i_
2177 Операция — ++ it1_
2177 Операция — ++ it2_
```

<a id="sym-1710492"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2180 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::decrement(dense_random_access_iterator_tag)
```

AST · строки 2180–2182

```
2181 Операция — -- i_
2181 Операция — -- it1_
2181 Операция — -- it2_
```

<a id="sym-1710493"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2184 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::increment(dense_random_access_iterator_tag,difference_type n)
```

AST · строки 2184–2186

```
2185 Обновляет i_ операцией += с n
2185 Обновляет it1_ операцией += с n
2185 Обновляет it2_ операцией += с n
```

<a id="sym-1710494"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2188 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::decrement(dense_random_access_iterator_tag,difference_type n)
```

AST · строки 2188–2190

```
2189 Обновляет i_ операцией -= с n
2189 Обновляет it1_ операцией -= с n
2189 Обновляет it2_ операцией -= с n
```

<a id="sym-1710495"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2192 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_binary::const_iterator1::dereference(dense_random_access_iterator_tag) const
```

AST · строки 2192–2194

```
2193 Возвращает functor_type::apply (*it1_, *it2_)
```

<a id="sym-1710496"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2198 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::increment(packed_random_access_iterator_tag)
```

AST · строки 2198–2206

```
2199 Если (it1_ != it1_end_)
2200   Если (it1_.index1 () <= i_)
2201     Операция — ++ it1_
2202 Если (it2_ != it2_end_)
2203   Если (it2_.index1 () <= i_)
2204     Операция — ++ it2_
2205 Операция — ++ i_
```

<a id="sym-1710497"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2208 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::decrement(packed_random_access_iterator_tag)
```

AST · строки 2208–2216

```
2209 Если (it1_ != it1_end_)
2210   Если (i_ <= it1_.index1 ())
2211     Операция — -- it1_
2212 Если (it2_ != it2_end_)
2213   Если (i_ <= it2_.index1 ())
2214     Операция — -- it2_
2215 Операция — -- i_
```

<a id="sym-1710498"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2218 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::increment(packed_random_access_iterator_tag,difference_type n)
```

AST · строки 2218–2227

```
2219 Цикл с условием — while (n > 0)
2220   Вызывает increment (packed_random_access_iterator_tag ())
2221   Операция — --n
2223 Цикл с условием — while (n < 0)
2224   Вызывает decrement (packed_random_access_iterator_tag ())
2225   Операция — ++n
```

<a id="sym-1710499"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2229 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::decrement(packed_random_access_iterator_tag,difference_type n)
```

AST · строки 2229–2238

```
2230 Цикл с условием — while (n > 0)
2231   Вызывает decrement (packed_random_access_iterator_tag ())
2232   Операция — --n
2234 Цикл с условием — while (n < 0)
2235   Вызывает increment (packed_random_access_iterator_tag ())
2236   Операция — ++n
```

<a id="sym-1710500"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2240 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_binary::const_iterator1::dereference(packed_random_access_iterator_tag) const
```

AST с фрагментами · строки 2240–2254

```
2241 Объявляет — typename E1::value_type t1 = typename E1::value_type/*zero*/();
2242 Если (it1_ != it1_end_)
2243   Вызывает BOOST_UBLAS_CHECK (it1_.index2 () == j_, internal_logic ())
2244   Если (it1_.index1 () == i_)
2245     Записывает в t1 значение *it1_
2247 Объявляет — typename E2::value_type t2 = typename E2::value_type/*zero*/();
2248 Если (it2_ != it2_end_)
2249   Вызывает BOOST_UBLAS_CHECK (it2_.index2 () == j_, internal_logic ())
2250   Если (it2_.index1 () == i_)
2251     Записывает в t2 значение *it2_
2253 Возвращает functor_type::apply (t1, t2)
```

<a id="sym-1710501"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2258 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::increment(sparse_bidirectional_iterator_tag)
```

AST · строки 2258–2274

```
2259 Объявляет — size_type index1 = (*this) ().size1 ();
2260 Если (it1_ != it1_end_)
2261   Если (it1_.index1 () <= i_)
2262     Операция — ++ it1_
2263   Если (it1_ != it1_end_)
2264     Записывает в index1 значение it1_.index1 ()
2266 Объявляет — size_type index2 = (*this) ().size1 ();
2267 Если (it2_ != it2_end_)
2268   Если (it2_.index1 () <= i_)
2269     Операция — ++ it2_
2270 Если (it2_ != it2_end_)
2271   Записывает в index2 значение it2_.index1 ()
2273 Записывает в i_ значение (std::min) (index1, index2)
```

<a id="sym-1710502"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2276 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::decrement(sparse_bidirectional_iterator_tag)
```

AST · строки 2276–2292

```
2277 Объявляет — size_type index1 = (*this) ().size1 ();
2278 Если (it1_ != it1_end_)
2279   Если (i_ <= it1_.index1 ())
2280     Операция — -- it1_
2281   Если (it1_ != it1_end_)
2282     Записывает в index1 значение it1_.index1 ()
2284 Объявляет — size_type index2 = (*this) ().size1 ();
2285 Если (it2_ != it2_end_)
2286   Если (i_ <= it2_.index1 ())
2287     Операция — -- it2_
2288   Если (it2_ != it2_end_)
2289     Записывает в index2 значение it2_.index1 ()
2291 Записывает в i_ значение (std::max) (index1, index2)
```

<a id="sym-1710503"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2294 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::increment(sparse_bidirectional_iterator_tag,difference_type n)
```

AST · строки 2294–2303

```
2295 Цикл с условием — while (n > 0)
2296   Вызывает increment (sparse_bidirectional_iterator_tag ())
2297   Операция — --n
2299 Цикл с условием — while (n < 0)
2300   Вызывает decrement (sparse_bidirectional_iterator_tag ())
2301   Операция — ++n
```

<a id="sym-1710504"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2305 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator1::decrement(sparse_bidirectional_iterator_tag,difference_type n)
```

AST · строки 2305–2314

```
2306 Цикл с условием — while (n > 0)
2307   Вызывает decrement (sparse_bidirectional_iterator_tag ())
2308   Операция — --n
2310 Цикл с условием — while (n < 0)
2311   Вызывает increment (sparse_bidirectional_iterator_tag ())
2312   Операция — ++n
```

<a id="sym-1710505"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2316 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_binary::const_iterator1::dereference(sparse_bidirectional_iterator_tag) const
```

AST с фрагментами · строки 2316–2330

```
2317 Объявляет — typename E1::value_type t1 = typename E1::value_type/*zero*/();
2318 Если (it1_ != it1_end_)
2319   Вызывает BOOST_UBLAS_CHECK (it1_.index2 () == j_, internal_logic ())
2320   Если (it1_.index1 () == i_)
2321     Записывает в t1 значение *it1_
2323 Объявляет — typename E2::value_type t2 = typename E2::value_type/*zero*/();
2324 Если (it2_ != it2_end_)
2325   Вызывает BOOST_UBLAS_CHECK (it2_.index2 () == j_, internal_logic ())
2326   Если (it2_.index1 () == i_)
2327     Записывает в t2 значение *it2_
2329 Возвращает functor_type::apply (t1, t2)
```

<a id="sym-1710506"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2335 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary::const_iterator1::operator ++()
```

Границы Ctags · строки 2335–2338

```
2336 Вызывает increment (iterator_category ())
2337 Возвращает *this
```

<a id="sym-1710507"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2340 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary::const_iterator1::operator --()
```

Границы Ctags · строки 2340–2343

```
2341 Вызывает decrement (iterator_category ())
2342 Возвращает *this
```

<a id="sym-1710508"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2345 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 2345–2348

```
2346 Вызывает increment (iterator_category (), n)
2347 Возвращает *this
```

<a id="sym-1710509"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2350 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 2350–2353

```
2351 Вызывает decrement (iterator_category (), n)
2352 Возвращает *this
```

<a id="sym-1710510"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2355 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_binary::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 2355–2359

```
2356 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2357 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), external_logic ())
2358 Возвращает index1 () - it.index1 ()
```

<a id="sym-1710511"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2363 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary::const_iterator1::operator *() const
```

AST · строки 2363–2365

```
2364 Возвращает dereference (iterator_category ())
```

<a id="sym-1710512"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2367 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary::const_iterator1::operator [] (difference_type n) const
```

AST · строки 2367–2369

```
2368 Возвращает *(*this + n)
```

<a id="sym-1710513"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2376 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::begin() const
```

AST · строки 2376–2378

```
2377 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710514"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2383 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::cbegin() const
```

AST · строки 2383–2385

```
2384 Возвращает begin ()
```

<a id="sym-1710515"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2390 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::end() const
```

AST · строки 2390–2392

```
2391 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710516"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2397 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::cend() const
```

AST · строки 2397–2399

```
2398 Возвращает end ()
```

<a id="sym-1710517"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2404 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::rbegin() const
```

AST · строки 2404–2406

```
2405 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710518"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2411 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::crbegin() const
```

AST · строки 2411–2413

```
2412 Возвращает rbegin ()
```

<a id="sym-1710519"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2418 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::rend() const
```

AST · строки 2418–2420

```
2419 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710520"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2425 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary::const_iterator1::crend() const
```

AST · строки 2425–2427

```
2426 Возвращает rend ()
```

<a id="sym-1710521"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2432 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary::const_iterator1::index1() const
```

AST · строки 2432–2434

```
2433 Возвращает i_
```

<a id="sym-1710522"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2436 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary::const_iterator1::index2() const
```

AST · строки 2436–2441

```
2440 Возвращает j_
```

<a id="sym-1710523"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2445 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 2445–2454

```
2446 Вызывает container_const_reference<self_type>::assign (&it ())
2447 Записывает в i_ значение it.i_
2448 Записывает в j_ значение it.j_
2449 Записывает в it1_ значение it.it1_
2450 Записывает в it1_end_ значение it.it1_end_
2451 Записывает в it2_ значение it.it2_
2452 Записывает в it2_end_ значение it.it2_end_
2453 Возвращает *this
```

<a id="sym-1710524"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2458 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 2458–2462

```
2459 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2460 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), external_logic ())
2461 Возвращает index1 () == it.index1 ()
```

<a id="sym-1710525"></a>

## boost::numeric::ublas::matrix_binary::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2464 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 2464–2468

```
2465 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2466 Вызывает BOOST_UBLAS_CHECK (index2 () == it.index2 (), external_logic ())
2467 Возвращает index1 () < it.index1 ()
```

<a id="sym-1710526"></a>

## boost::numeric::ublas::matrix_binary::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2481 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary::begin1() const
```

AST · строки 2481–2483

```
2482 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710527"></a>

## boost::numeric::ublas::matrix_binary::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2485 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary::cbegin1() const
```

AST · строки 2485–2487

```
2486 Возвращает begin1 ()
```

<a id="sym-1710528"></a>

## boost::numeric::ublas::matrix_binary::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2489 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary::end1() const
```

AST · строки 2489–2491

```
2490 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710529"></a>

## boost::numeric::ublas::matrix_binary::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2493 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary::cend1() const
```

AST · строки 2493–2495

```
2494 Возвращает end1 ()
```

<a id="sym-1710530"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2516 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary::const_iterator2::const_iterator2()
```

AST · строки 2516–2517

```
2516 Инициализирует — : container_const_reference<self_type> (), i_ (), j_ (), it1_ (), it1_end_ (), it2_ (), it2_end_ ()
2517 Пустое тело функции.
```

<a id="sym-1710531"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2519 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary::const_iterator2::const_iterator2(const self_type & mb,size_type i,size_type j,const const_iterator12_type & it1,const const_iterator12_type & it1_end,const const_iterator22_type & it2,const const_iterator22_type & it2_end)
```

AST · строки 2519–2522

```
2521 Инициализирует — : container_const_reference<self_type> (mb), i_ (i), j_ (j), it1_ (it1), it1_end_ (it1_end), it2_ (it2), it2_end_ (it2_end)
2522 Пустое тело функции.
```

<a id="sym-1710532"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2527 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::increment(dense_random_access_iterator_tag)
```

AST · строки 2527–2529

```
2528 Операция — ++ j_
2528 Операция — ++ it1_
2528 Операция — ++ it2_
```

<a id="sym-1710533"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2531 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::decrement(dense_random_access_iterator_tag)
```

AST · строки 2531–2533

```
2532 Операция — -- j_
2532 Операция — -- it1_
2532 Операция — -- it2_
```

<a id="sym-1710534"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2535 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::increment(dense_random_access_iterator_tag,difference_type n)
```

AST · строки 2535–2537

```
2536 Обновляет j_ операцией += с n
2536 Обновляет it1_ операцией += с n
2536 Обновляет it2_ операцией += с n
```

<a id="sym-1710535"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2539 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::decrement(dense_random_access_iterator_tag,difference_type n)
```

AST · строки 2539–2541

```
2540 Обновляет j_ операцией -= с n
2540 Обновляет it1_ операцией -= с n
2540 Обновляет it2_ операцией -= с n
```

<a id="sym-1710536"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2543 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_binary::const_iterator2::dereference(dense_random_access_iterator_tag) const
```

AST · строки 2543–2545

```
2544 Возвращает functor_type::apply (*it1_, *it2_)
```

<a id="sym-1710537"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2549 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::increment(packed_random_access_iterator_tag)
```

AST · строки 2549–2557

```
2550 Если (it1_ != it1_end_)
2551   Если (it1_.index2 () <= j_)
2552     Операция — ++ it1_
2553 Если (it2_ != it2_end_)
2554   Если (it2_.index2 () <= j_)
2555     Операция — ++ it2_
2556 Операция — ++ j_
```

<a id="sym-1710538"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2559 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::decrement(packed_random_access_iterator_tag)
```

AST · строки 2559–2567

```
2560 Если (it1_ != it1_end_)
2561   Если (j_ <= it1_.index2 ())
2562     Операция — -- it1_
2563 Если (it2_ != it2_end_)
2564   Если (j_ <= it2_.index2 ())
2565     Операция — -- it2_
2566 Операция — -- j_
```

<a id="sym-1710539"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2569 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::increment(packed_random_access_iterator_tag,difference_type n)
```

AST · строки 2569–2578

```
2570 Цикл с условием — while (n > 0)
2571   Вызывает increment (packed_random_access_iterator_tag ())
2572   Операция — --n
2574 Цикл с условием — while (n < 0)
2575   Вызывает decrement (packed_random_access_iterator_tag ())
2576   Операция — ++n
```

<a id="sym-1710540"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2580 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::decrement(packed_random_access_iterator_tag,difference_type n)
```

AST · строки 2580–2589

```
2581 Цикл с условием — while (n > 0)
2582   Вызывает decrement (packed_random_access_iterator_tag ())
2583   Операция — --n
2585 Цикл с условием — while (n < 0)
2586   Вызывает increment (packed_random_access_iterator_tag ())
2587   Операция — ++n
```

<a id="sym-1710541"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2591 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_binary::const_iterator2::dereference(packed_random_access_iterator_tag) const
```

AST с фрагментами · строки 2591–2605

```
2592 Объявляет — typename E1::value_type t1 = typename E1::value_type/*zero*/();
2593 Если (it1_ != it1_end_)
2594   Вызывает BOOST_UBLAS_CHECK (it1_.index1 () == i_, internal_logic ())
2595   Если (it1_.index2 () == j_)
2596     Записывает в t1 значение *it1_
2598 Объявляет — typename E2::value_type t2 = typename E2::value_type/*zero*/();
2599 Если (it2_ != it2_end_)
2600   Вызывает BOOST_UBLAS_CHECK (it2_.index1 () == i_, internal_logic ())
2601   Если (it2_.index2 () == j_)
2602     Записывает в t2 значение *it2_
2604 Возвращает functor_type::apply (t1, t2)
```

<a id="sym-1710542"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2609 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::increment(sparse_bidirectional_iterator_tag)
```

AST · строки 2609–2625

```
2610 Объявляет — size_type index1 = (*this) ().size2 ();
2611 Если (it1_ != it1_end_)
2612   Если (it1_.index2 () <= j_)
2613     Операция — ++ it1_
2614   Если (it1_ != it1_end_)
2615     Записывает в index1 значение it1_.index2 ()
2617 Объявляет — size_type index2 = (*this) ().size2 ();
2618 Если (it2_ != it2_end_)
2619   Если (it2_.index2 () <= j_)
2620     Операция — ++ it2_
2621   Если (it2_ != it2_end_)
2622     Записывает в index2 значение it2_.index2 ()
2624 Записывает в j_ значение (std::min) (index1, index2)
```

<a id="sym-1710543"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2627 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::decrement(sparse_bidirectional_iterator_tag)
```

AST · строки 2627–2643

```
2628 Объявляет — size_type index1 = (*this) ().size2 ();
2629 Если (it1_ != it1_end_)
2630   Если (j_ <= it1_.index2 ())
2631     Операция — -- it1_
2632   Если (it1_ != it1_end_)
2633     Записывает в index1 значение it1_.index2 ()
2635 Объявляет — size_type index2 = (*this) ().size2 ();
2636 Если (it2_ != it2_end_)
2637   Если (j_ <= it2_.index2 ())
2638     Операция — -- it2_
2639   Если (it2_ != it2_end_)
2640     Записывает в index2 значение it2_.index2 ()
2642 Записывает в j_ значение (std::max) (index1, index2)
```

<a id="sym-1710544"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2645 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::increment(sparse_bidirectional_iterator_tag,difference_type n)
```

AST · строки 2645–2654

```
2646 Цикл с условием — while (n > 0)
2647   Вызывает increment (sparse_bidirectional_iterator_tag ())
2648   Операция — --n
2650 Цикл с условием — while (n < 0)
2651   Вызывает decrement (sparse_bidirectional_iterator_tag ())
2652   Операция — ++n
```

<a id="sym-1710545"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2656 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_binary::const_iterator2::decrement(sparse_bidirectional_iterator_tag,difference_type n)
```

AST · строки 2656–2665

```
2657 Цикл с условием — while (n > 0)
2658   Вызывает decrement (sparse_bidirectional_iterator_tag ())
2659   Операция — --n
2661 Цикл с условием — while (n < 0)
2662   Вызывает increment (sparse_bidirectional_iterator_tag ())
2663   Операция — ++n
```

<a id="sym-1710546"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2667 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_binary::const_iterator2::dereference(sparse_bidirectional_iterator_tag) const
```

AST с фрагментами · строки 2667–2681

```
2668 Объявляет — typename E1::value_type t1 = typename E1::value_type/*zero*/();
2669 Если (it1_ != it1_end_)
2670   Вызывает BOOST_UBLAS_CHECK (it1_.index1 () == i_, internal_logic ())
2671   Если (it1_.index2 () == j_)
2672     Записывает в t1 значение *it1_
2674 Объявляет — typename E2::value_type t2 = typename E2::value_type/*zero*/();
2675 Если (it2_ != it2_end_)
2676   Вызывает BOOST_UBLAS_CHECK (it2_.index1 () == i_, internal_logic ())
2677   Если (it2_.index2 () == j_)
2678     Записывает в t2 значение *it2_
2680 Возвращает functor_type::apply (t1, t2)
```

<a id="sym-1710547"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2686 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary::const_iterator2::operator ++()
```

Границы Ctags · строки 2686–2689

```
2687 Вызывает increment (iterator_category ())
2688 Возвращает *this
```

<a id="sym-1710548"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2691 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary::const_iterator2::operator --()
```

Границы Ctags · строки 2691–2694

```
2692 Вызывает decrement (iterator_category ())
2693 Возвращает *this
```

<a id="sym-1710549"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2696 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 2696–2699

```
2697 Вызывает increment (iterator_category (), n)
2698 Возвращает *this
```

<a id="sym-1710550"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2701 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 2701–2704

```
2702 Вызывает decrement (iterator_category (), n)
2703 Возвращает *this
```

<a id="sym-1710551"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2706 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_binary::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 2706–2710

```
2707 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2708 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), external_logic ())
2709 Возвращает index2 () - it.index2 ()
```

<a id="sym-1710552"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2714 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary::const_iterator2::operator *() const
```

AST · строки 2714–2716

```
2715 Возвращает dereference (iterator_category ())
```

<a id="sym-1710553"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2718 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary::const_iterator2::operator [] (difference_type n) const
```

AST · строки 2718–2720

```
2719 Возвращает *(*this + n)
```

<a id="sym-1710554"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2727 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::begin() const
```

AST · строки 2727–2729

```
2728 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710555"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2734 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::cbegin() const
```

AST · строки 2734–2736

```
2735 Возвращает begin ()
```

<a id="sym-1710556"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2741 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::end() const
```

AST · строки 2741–2743

```
2742 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710557"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2748 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::cend() const
```

AST · строки 2748–2750

```
2749 Возвращает end ()
```

<a id="sym-1710558"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2755 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::rbegin() const
```

AST · строки 2755–2757

```
2756 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710559"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2762 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::crbegin() const
```

AST · строки 2762–2764

```
2763 Возвращает rbegin ()
```

<a id="sym-1710560"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2769 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::rend() const
```

AST · строки 2769–2771

```
2770 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710561"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2776 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary::const_iterator2::crend() const
```

AST · строки 2776–2778

```
2777 Возвращает rend ()
```

<a id="sym-1710562"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2783 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary::const_iterator2::index1() const
```

AST · строки 2783–2788

```
2787 Возвращает i_
```

<a id="sym-1710563"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2790 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary::const_iterator2::index2() const
```

AST · строки 2790–2792

```
2791 Возвращает j_
```

<a id="sym-1710564"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2796 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 2796–2805

```
2797 Вызывает container_const_reference<self_type>::assign (&it ())
2798 Записывает в i_ значение it.i_
2799 Записывает в j_ значение it.j_
2800 Записывает в it1_ значение it.it1_
2801 Записывает в it1_end_ значение it.it1_end_
2802 Записывает в it2_ значение it.it2_
2803 Записывает в it2_end_ значение it.it2_end_
2804 Возвращает *this
```

<a id="sym-1710565"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2809 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 2809–2813

```
2810 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2811 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), external_logic ())
2812 Возвращает index2 () == it.index2 ()
```

<a id="sym-1710566"></a>

## boost::numeric::ublas::matrix_binary::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2815 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 2815–2819

```
2816 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2817 Вызывает BOOST_UBLAS_CHECK (index1 () == it.index1 (), external_logic ())
2818 Возвращает index2 () < it.index2 ()
```

<a id="sym-1710567"></a>

## boost::numeric::ublas::matrix_binary::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2832 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary::begin2() const
```

AST · строки 2832–2834

```
2833 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710568"></a>

## boost::numeric::ublas::matrix_binary::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2836 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary::cbegin2() const
```

AST · строки 2836–2838

```
2837 Возвращает begin2 ()
```

<a id="sym-1710569"></a>

## boost::numeric::ublas::matrix_binary::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2840 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary::end2() const
```

AST · строки 2840–2842

```
2841 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710570"></a>

## boost::numeric::ublas::matrix_binary::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2844 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary::cend2() const
```

AST · строки 2844–2846

```
2845 Возвращает end2 ()
```

<a id="sym-1710571"></a>

## boost::numeric::ublas::matrix_binary::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2851 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary::rbegin1() const
```

AST · строки 2851–2853

```
2852 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710572"></a>

## boost::numeric::ublas::matrix_binary::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2855 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary::crbegin1() const
```

AST · строки 2855–2857

```
2856 Возвращает rbegin1 ()
```

<a id="sym-1710573"></a>

## boost::numeric::ublas::matrix_binary::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2859 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary::rend1() const
```

AST · строки 2859–2861

```
2860 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710574"></a>

## boost::numeric::ublas::matrix_binary::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2863 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary::crend1() const
```

AST · строки 2863–2865

```
2864 Возвращает rend1 ()
```

<a id="sym-1710575"></a>

## boost::numeric::ublas::matrix_binary::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2868 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary::rbegin2() const
```

AST · строки 2868–2870

```
2869 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710576"></a>

## boost::numeric::ublas::matrix_binary::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2872 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary::crbegin2() const
```

AST · строки 2872–2874

```
2873 Возвращает rbegin2 ()
```

<a id="sym-1710577"></a>

## boost::numeric::ublas::matrix_binary::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2876 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary::rend2() const
```

AST · строки 2876–2878

```
2877 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710578"></a>

## boost::numeric::ublas::matrix_binary::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2880 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary::crend2() const
```

AST · строки 2880–2882

```
2881 Возвращает rend2 ()
```

<a id="sym-1710579"></a>

## boost::numeric::ublas::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2904 · function

```
BOOST_UBLAS_INLINE typename matrix_binary_traits<E1,E2,scalar_plus<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::operator +(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 2904–2909

```
2906 Операция — typedef typename matrix_binary_traits<E1, E2, scalar_plus<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
2908 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710580"></a>

## boost::numeric::ublas::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2916 · function

```
BOOST_UBLAS_INLINE typename matrix_binary_traits<E1,E2,scalar_minus<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::operator -(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 2916–2921

```
2918 Операция — typedef typename matrix_binary_traits<E1, E2, scalar_minus<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
2920 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710581"></a>

## boost::numeric::ublas::element_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2928 · function

```
BOOST_UBLAS_INLINE typename matrix_binary_traits<E1,E2,scalar_multiplies<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::element_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 2928–2933

```
2930 Операция — typedef typename matrix_binary_traits<E1, E2, scalar_multiplies<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
2932 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710582"></a>

## boost::numeric::ublas::element_div

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2940 · function

```
BOOST_UBLAS_INLINE typename matrix_binary_traits<E1,E2,scalar_divides<typename E1::value_type,typename E2::value_type>>::result_type boost::numeric::ublas::element_div(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 2940–2945

```
2942 Операция — typedef typename matrix_binary_traits<E1, E2, scalar_divides<typename E1::value_type, typename E2::value_type> >::expression_type expression_type;
2944 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710583"></a>

## boost::numeric::ublas::matrix_binary_scalar1::matrix_binary_scalar1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2973 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar1::matrix_binary_scalar1(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 2973–2974

```
2973 Инициализирует — : e1_ (e1), e2_ (e2)
2974 Пустое тело функции.
```

<a id="sym-1710584"></a>

## boost::numeric::ublas::matrix_binary_scalar1::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2978 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar1::size1() const
```

AST · строки 2978–2980

```
2979 Возвращает e2_.size1 ()
```

<a id="sym-1710585"></a>

## boost::numeric::ublas::matrix_binary_scalar1::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2982 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar1::size2() const
```

AST · строки 2982–2984

```
2983 Возвращает e2_.size2 ()
```

<a id="sym-1710586"></a>

## boost::numeric::ublas::matrix_binary_scalar1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2989 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar1::operator () (size_type i,size_type j) const
```

AST · строки 2989–2991

```
2990 Возвращает functor_type::apply (expression1_type (e1_), e2_ (i, j))
```

<a id="sym-1710587"></a>

## boost::numeric::ublas::matrix_binary_scalar1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 2995 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar1::operator () (size_type i) const
```

AST · строки 2995–2997

```
2996 Возвращает functor_type::apply (expression1_type (e1_), e2_ (i))
```

<a id="sym-1710588"></a>

## boost::numeric::ublas::matrix_binary_scalar1::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3001 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar1::same_closure(const matrix_binary_scalar1 & mbs1) const
```

AST · строки 3001–3004

```
3002 Возвращает &e1_ == &(mbs1.e1_) && (*this).e2_.same_closure (mbs1.e2_)
```

<a id="sym-1710589"></a>

## boost::numeric::ublas::matrix_binary_scalar1::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3030 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::find1(int rank,size_type i,size_type j) const
```

AST · строки 3030–3037

```
3031 Объявляет — const_iterator21_type it21 (e2_.find1 (rank, i, j));
3032 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3033   Возвращает const_iterator1 (*this, it21.index1 (), it21.index2 ())
3034   Ветка препроцессора — #else
3035     Возвращает const_iterator1 (*this, const_subiterator1_type (e1_), it21)
```

<a id="sym-1710590"></a>

## boost::numeric::ublas::matrix_binary_scalar1::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3039 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::find2(int rank,size_type i,size_type j) const
```

AST · строки 3039–3046

```
3040 Объявляет — const_iterator22_type it22 (e2_.find2 (rank, i, j));
3041 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3042   Возвращает const_iterator2 (*this, it22.index1 (), it22.index2 ())
3043   Ветка препроцессора — #else
3044     Возвращает const_iterator2 (*this, const_subiterator1_type (e1_), it22)
```

<a id="sym-1710591"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3068 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::const_iterator1()
```

AST · строки 3068–3069

```
3068 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
3069 Пустое тело функции.
```

<a id="sym-1710592"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3071 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::const_iterator1(const self_type & mbs,const const_subiterator1_type & it1,const const_iterator21_type & it2)
```

AST · строки 3071–3072

```
3071 Инициализирует — : container_const_reference<self_type> (mbs), it1_ (it1), it2_ (it2)
3072 Пустое тело функции.
```

<a id="sym-1710593"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3076 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator ++()
```

Границы Ctags · строки 3076–3079

```
3077 Операция — ++ it2_
3078 Возвращает *this
```

<a id="sym-1710594"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3081 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator --()
```

Границы Ctags · строки 3081–3084

```
3082 Операция — -- it2_
3083 Возвращает *this
```

<a id="sym-1710595"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3086 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 3086–3089

```
3087 Обновляет it2_ операцией += с n
3088 Возвращает *this
```

<a id="sym-1710596"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3091 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 3091–3094

```
3092 Обновляет it2_ операцией -= с n
3093 Возвращает *this
```

<a id="sym-1710597"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3096 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 3096–3101

```
3097 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3100 Возвращает it2_ - it.it2_
```

<a id="sym-1710598"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3105 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator *() const
```

AST · строки 3105–3107

```
3106 Возвращает functor_type::apply (it1_, *it2_)
```

<a id="sym-1710599"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3109 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator [] (difference_type n) const
```

AST · строки 3109–3111

```
3110 Возвращает *(*this + n)
```

<a id="sym-1710600"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3118 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::begin() const
```

AST · строки 3118–3120

```
3119 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710601"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3125 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::cbegin() const
```

AST · строки 3125–3127

```
3126 Возвращает begin ()
```

<a id="sym-1710602"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3132 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::end() const
```

AST · строки 3132–3134

```
3133 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710603"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3139 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::cend() const
```

AST · строки 3139–3141

```
3140 Возвращает end ()
```

<a id="sym-1710604"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3146 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::rbegin() const
```

AST · строки 3146–3148

```
3147 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710605"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3153 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::crbegin() const
```

AST · строки 3153–3155

```
3154 Возвращает rbegin ()
```

<a id="sym-1710606"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3160 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::rend() const
```

AST · строки 3160–3162

```
3161 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710607"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3167 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::crend() const
```

AST · строки 3167–3169

```
3168 Возвращает rend ()
```

<a id="sym-1710608"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3174 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::index1() const
```

AST · строки 3174–3176

```
3175 Возвращает it2_.index1 ()
```

<a id="sym-1710609"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3178 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::index2() const
```

AST · строки 3178–3180

```
3179 Возвращает it2_.index2 ()
```

<a id="sym-1710610"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3184 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 3184–3189

```
3185 Вызывает container_const_reference<self_type>::assign (&it ())
3186 Записывает в it1_ значение it.it1_
3187 Записывает в it2_ значение it.it2_
3188 Возвращает *this
```

<a id="sym-1710611"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3193 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 3193–3198

```
3194 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3197 Возвращает it2_ == it.it2_
```

<a id="sym-1710612"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3200 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar1::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 3200–3205

```
3201 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3204 Возвращает it2_ < it.it2_
```

<a id="sym-1710613"></a>

## boost::numeric::ublas::matrix_binary_scalar1::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3214 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::begin1() const
```

AST · строки 3214–3216

```
3215 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710614"></a>

## boost::numeric::ublas::matrix_binary_scalar1::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3218 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::cbegin1() const
```

AST · строки 3218–3220

```
3219 Возвращает begin1 ()
```

<a id="sym-1710615"></a>

## boost::numeric::ublas::matrix_binary_scalar1::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3222 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::end1() const
```

AST · строки 3222–3224

```
3223 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710616"></a>

## boost::numeric::ublas::matrix_binary_scalar1::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3226 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::cend1() const
```

AST · строки 3226–3228

```
3227 Возвращает end1 ()
```

<a id="sym-1710617"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3247 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::const_iterator2()
```

AST · строки 3247–3248

```
3247 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
3248 Пустое тело функции.
```

<a id="sym-1710618"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3250 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::const_iterator2(const self_type & mbs,const const_subiterator1_type & it1,const const_iterator22_type & it2)
```

AST · строки 3250–3251

```
3250 Инициализирует — : container_const_reference<self_type> (mbs), it1_ (it1), it2_ (it2)
3251 Пустое тело функции.
```

<a id="sym-1710619"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3255 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator ++()
```

Границы Ctags · строки 3255–3258

```
3256 Операция — ++ it2_
3257 Возвращает *this
```

<a id="sym-1710620"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3260 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator --()
```

Границы Ctags · строки 3260–3263

```
3261 Операция — -- it2_
3262 Возвращает *this
```

<a id="sym-1710621"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3265 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 3265–3268

```
3266 Обновляет it2_ операцией += с n
3267 Возвращает *this
```

<a id="sym-1710622"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3270 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 3270–3273

```
3271 Обновляет it2_ операцией -= с n
3272 Возвращает *this
```

<a id="sym-1710623"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3275 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 3275–3280

```
3276 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3279 Возвращает it2_ - it.it2_
```

<a id="sym-1710624"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3284 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator *() const
```

AST · строки 3284–3286

```
3285 Возвращает functor_type::apply (it1_, *it2_)
```

<a id="sym-1710625"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3288 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator [] (difference_type n) const
```

AST · строки 3288–3290

```
3289 Возвращает *(*this + n)
```

<a id="sym-1710626"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3297 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::begin() const
```

AST · строки 3297–3299

```
3298 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710627"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3304 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::cbegin() const
```

AST · строки 3304–3306

```
3305 Возвращает begin ()
```

<a id="sym-1710628"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3311 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::end() const
```

AST · строки 3311–3313

```
3312 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710629"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3318 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::cend() const
```

AST · строки 3318–3320

```
3319 Возвращает end ()
```

<a id="sym-1710630"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3325 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::rbegin() const
```

AST · строки 3325–3327

```
3326 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710631"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3332 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::crbegin() const
```

AST · строки 3332–3334

```
3333 Возвращает rbegin ()
```

<a id="sym-1710632"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3339 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::rend() const
```

AST · строки 3339–3341

```
3340 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710633"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3346 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::crend() const
```

AST · строки 3346–3348

```
3347 Возвращает rend ()
```

<a id="sym-1710634"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3353 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::index1() const
```

AST · строки 3353–3355

```
3354 Возвращает it2_.index1 ()
```

<a id="sym-1710635"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3357 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::index2() const
```

AST · строки 3357–3359

```
3358 Возвращает it2_.index2 ()
```

<a id="sym-1710636"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3363 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 3363–3368

```
3364 Вызывает container_const_reference<self_type>::assign (&it ())
3365 Записывает в it1_ значение it.it1_
3366 Записывает в it2_ значение it.it2_
3367 Возвращает *this
```

<a id="sym-1710637"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3372 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 3372–3377

```
3373 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3376 Возвращает it2_ == it.it2_
```

<a id="sym-1710638"></a>

## boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3379 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar1::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 3379–3384

```
3380 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3383 Возвращает it2_ < it.it2_
```

<a id="sym-1710639"></a>

## boost::numeric::ublas::matrix_binary_scalar1::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3393 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::begin2() const
```

AST · строки 3393–3395

```
3394 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710640"></a>

## boost::numeric::ublas::matrix_binary_scalar1::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3397 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::cbegin2() const
```

AST · строки 3397–3399

```
3398 Возвращает begin2 ()
```

<a id="sym-1710641"></a>

## boost::numeric::ublas::matrix_binary_scalar1::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3401 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::end2() const
```

AST · строки 3401–3403

```
3402 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710642"></a>

## boost::numeric::ublas::matrix_binary_scalar1::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3405 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar1::cend2() const
```

AST · строки 3405–3407

```
3406 Возвращает end2 ()
```

<a id="sym-1710643"></a>

## boost::numeric::ublas::matrix_binary_scalar1::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3412 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::rbegin1() const
```

AST · строки 3412–3414

```
3413 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710644"></a>

## boost::numeric::ublas::matrix_binary_scalar1::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3416 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::crbegin1() const
```

AST · строки 3416–3418

```
3417 Возвращает rbegin1 ()
```

<a id="sym-1710645"></a>

## boost::numeric::ublas::matrix_binary_scalar1::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3420 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::rend1() const
```

AST · строки 3420–3422

```
3421 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710646"></a>

## boost::numeric::ublas::matrix_binary_scalar1::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3424 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar1::crend1() const
```

AST · строки 3424–3426

```
3425 Возвращает rend1 ()
```

<a id="sym-1710647"></a>

## boost::numeric::ublas::matrix_binary_scalar1::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3429 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::rbegin2() const
```

AST · строки 3429–3431

```
3430 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710648"></a>

## boost::numeric::ublas::matrix_binary_scalar1::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3433 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::crbegin2() const
```

AST · строки 3433–3435

```
3434 Возвращает rbegin2 ()
```

<a id="sym-1710649"></a>

## boost::numeric::ublas::matrix_binary_scalar1::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3437 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::rend2() const
```

AST · строки 3437–3439

```
3438 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710650"></a>

## boost::numeric::ublas::matrix_binary_scalar1::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3441 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar1::crend2() const
```

AST · строки 3441–3443

```
3442 Возвращает rend2 ()
```

<a id="sym-1710651"></a>

## boost::numeric::ublas::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3466 · function

```
boost::numeric::ublas::operator *(const T1 & e1,const matrix_expression<E2> & e2)
```

AST · строки 3466–3470

```
3468 Операция — typedef typename matrix_binary_scalar1_traits<const T1, E2, scalar_multiplies<T1, typename E2::value_type> >::expression_type expression_type;
3469 Возвращает expression_type (e1, e2 ())
```

<a id="sym-1710652"></a>

## boost::numeric::ublas::matrix_binary_scalar2::matrix_binary_scalar2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3502 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar2::matrix_binary_scalar2(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 3502–3503

```
3502 Инициализирует — : e1_ (e1), e2_ (e2)
3503 Пустое тело функции.
```

<a id="sym-1710653"></a>

## boost::numeric::ublas::matrix_binary_scalar2::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3507 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar2::size1() const
```

AST · строки 3507–3509

```
3508 Возвращает e1_.size1 ()
```

<a id="sym-1710654"></a>

## boost::numeric::ublas::matrix_binary_scalar2::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3511 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar2::size2() const
```

AST · строки 3511–3513

```
3512 Возвращает e1_.size2 ()
```

<a id="sym-1710655"></a>

## boost::numeric::ublas::matrix_binary_scalar2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3518 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar2::operator () (size_type i,size_type j) const
```

AST · строки 3518–3520

```
3519 Возвращает functor_type::apply (e1_ (i, j), expression2_type (e2_))
```

<a id="sym-1710656"></a>

## boost::numeric::ublas::matrix_binary_scalar2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3523 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar2::operator () (size_type i) const
```

AST · строки 3523–3525

```
3524 Возвращает functor_type::apply (e1_ (i), expression2_type (e2_))
```

<a id="sym-1710657"></a>

## boost::numeric::ublas::matrix_binary_scalar2::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3529 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar2::same_closure(const matrix_binary_scalar2 & mbs2) const
```

AST · строки 3529–3532

```
3530 Возвращает (*this).e1_.same_closure (mbs2.e1_) && &e2_ == &(mbs2.e2_)
```

<a id="sym-1710658"></a>

## boost::numeric::ublas::matrix_binary_scalar2::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3558 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::find1(int rank,size_type i,size_type j) const
```

AST · строки 3558–3565

```
3559 Объявляет — const_iterator11_type it11 (e1_.find1 (rank, i, j));
3560 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3561   Возвращает const_iterator1 (*this, it11.index1 (), it11.index2 ())
3562   Ветка препроцессора — #else
3563     Возвращает const_iterator1 (*this, it11, const_subiterator2_type (e2_))
```

<a id="sym-1710659"></a>

## boost::numeric::ublas::matrix_binary_scalar2::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3567 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::find2(int rank,size_type i,size_type j) const
```

AST · строки 3567–3574

```
3568 Объявляет — const_iterator12_type it12 (e1_.find2 (rank, i, j));
3569 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3570   Возвращает const_iterator2 (*this, it12.index1 (), it12.index2 ())
3571   Ветка препроцессора — #else
3572     Возвращает const_iterator2 (*this, it12, const_subiterator2_type (e2_))
```

<a id="sym-1710660"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3596 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::const_iterator1()
```

AST · строки 3596–3597

```
3596 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
3597 Пустое тело функции.
```

<a id="sym-1710661"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3599 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::const_iterator1(const self_type & mbs,const const_iterator11_type & it1,const const_subiterator2_type & it2)
```

AST · строки 3599–3600

```
3599 Инициализирует — : container_const_reference<self_type> (mbs), it1_ (it1), it2_ (it2)
3600 Пустое тело функции.
```

<a id="sym-1710662"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3604 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator ++()
```

Границы Ctags · строки 3604–3607

```
3605 Операция — ++ it1_
3606 Возвращает *this
```

<a id="sym-1710663"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3609 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator --()
```

Границы Ctags · строки 3609–3612

```
3610 Операция — -- it1_
3611 Возвращает *this
```

<a id="sym-1710664"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3614 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 3614–3617

```
3615 Обновляет it1_ операцией += с n
3616 Возвращает *this
```

<a id="sym-1710665"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3619 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 3619–3622

```
3620 Обновляет it1_ операцией -= с n
3621 Возвращает *this
```

<a id="sym-1710666"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3624 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 3624–3629

```
3625 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3628 Возвращает it1_ - it.it1_
```

<a id="sym-1710667"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3633 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator *() const
```

AST · строки 3633–3635

```
3634 Возвращает functor_type::apply (*it1_, it2_)
```

<a id="sym-1710668"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3637 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator [] (difference_type n) const
```

AST · строки 3637–3639

```
3638 Возвращает *(*this + n)
```

<a id="sym-1710669"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3646 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::begin() const
```

AST · строки 3646–3648

```
3647 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710670"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3653 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::cbegin() const
```

AST · строки 3653–3655

```
3654 Возвращает begin ()
```

<a id="sym-1710671"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3660 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::end() const
```

AST · строки 3660–3662

```
3661 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710672"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3667 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::cend() const
```

AST · строки 3667–3669

```
3668 Возвращает end ()
```

<a id="sym-1710673"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3674 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::rbegin() const
```

AST · строки 3674–3676

```
3675 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710674"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3681 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::crbegin() const
```

AST · строки 3681–3683

```
3682 Возвращает rbegin ()
```

<a id="sym-1710675"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3688 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::rend() const
```

AST · строки 3688–3690

```
3689 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710676"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3695 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::crend() const
```

AST · строки 3695–3697

```
3696 Возвращает rend ()
```

<a id="sym-1710677"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3702 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::index1() const
```

AST · строки 3702–3704

```
3703 Возвращает it1_.index1 ()
```

<a id="sym-1710678"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3706 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::index2() const
```

AST · строки 3706–3708

```
3707 Возвращает it1_.index2 ()
```

<a id="sym-1710679"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3712 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 3712–3717

```
3713 Вызывает container_const_reference<self_type>::assign (&it ())
3714 Записывает в it1_ значение it.it1_
3715 Записывает в it2_ значение it.it2_
3716 Возвращает *this
```

<a id="sym-1710680"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3721 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 3721–3726

```
3722 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3725 Возвращает it1_ == it.it1_
```

<a id="sym-1710681"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3728 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar2::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 3728–3733

```
3729 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3732 Возвращает it1_ < it.it1_
```

<a id="sym-1710682"></a>

## boost::numeric::ublas::matrix_binary_scalar2::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3742 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::begin1() const
```

AST · строки 3742–3744

```
3743 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710683"></a>

## boost::numeric::ublas::matrix_binary_scalar2::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3746 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::cbegin1() const
```

AST · строки 3746–3748

```
3747 Возвращает begin1 ()
```

<a id="sym-1710684"></a>

## boost::numeric::ublas::matrix_binary_scalar2::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3750 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::end1() const
```

AST · строки 3750–3752

```
3751 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710685"></a>

## boost::numeric::ublas::matrix_binary_scalar2::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3754 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::cend1() const
```

AST · строки 3754–3756

```
3755 Возвращает end1 ()
```

<a id="sym-1710686"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3775 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::const_iterator2()
```

AST · строки 3775–3776

```
3775 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
3776 Пустое тело функции.
```

<a id="sym-1710687"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3778 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::const_iterator2(const self_type & mbs,const const_iterator12_type & it1,const const_subiterator2_type & it2)
```

AST · строки 3778–3779

```
3778 Инициализирует — : container_const_reference<self_type> (mbs), it1_ (it1), it2_ (it2)
3779 Пустое тело функции.
```

<a id="sym-1710688"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3783 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator ++()
```

Границы Ctags · строки 3783–3786

```
3784 Операция — ++ it1_
3785 Возвращает *this
```

<a id="sym-1710689"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3788 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator --()
```

Границы Ctags · строки 3788–3791

```
3789 Операция — -- it1_
3790 Возвращает *this
```

<a id="sym-1710690"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3793 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 3793–3796

```
3794 Обновляет it1_ операцией += с n
3795 Возвращает *this
```

<a id="sym-1710691"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3798 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 3798–3801

```
3799 Обновляет it1_ операцией -= с n
3800 Возвращает *this
```

<a id="sym-1710692"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3803 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 3803–3808

```
3804 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3807 Возвращает it1_ - it.it1_
```

<a id="sym-1710693"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3812 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator *() const
```

AST · строки 3812–3814

```
3813 Возвращает functor_type::apply (*it1_, it2_)
```

<a id="sym-1710694"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3816 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator [] (difference_type n) const
```

AST · строки 3816–3818

```
3817 Возвращает *(*this + n)
```

<a id="sym-1710695"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3825 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::begin() const
```

AST · строки 3825–3827

```
3826 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710696"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3832 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::cbegin() const
```

AST · строки 3832–3834

```
3833 Возвращает begin ()
```

<a id="sym-1710697"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3839 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::end() const
```

AST · строки 3839–3841

```
3840 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710698"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3846 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::cend() const
```

AST · строки 3846–3848

```
3847 Возвращает end ()
```

<a id="sym-1710699"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3853 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::rbegin() const
```

AST · строки 3853–3855

```
3854 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710700"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3860 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::crbegin() const
```

AST · строки 3860–3862

```
3861 Возвращает rbegin ()
```

<a id="sym-1710701"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3867 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::rend() const
```

AST · строки 3867–3869

```
3868 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710702"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3874 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::crend() const
```

AST · строки 3874–3876

```
3875 Возвращает rend ()
```

<a id="sym-1710703"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3881 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::index1() const
```

AST · строки 3881–3883

```
3882 Возвращает it1_.index1 ()
```

<a id="sym-1710704"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3885 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::index2() const
```

AST · строки 3885–3887

```
3886 Возвращает it1_.index2 ()
```

<a id="sym-1710705"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3891 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 3891–3896

```
3892 Вызывает container_const_reference<self_type>::assign (&it ())
3893 Записывает в it1_ значение it.it1_
3894 Записывает в it2_ значение it.it2_
3895 Возвращает *this
```

<a id="sym-1710706"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3900 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 3900–3905

```
3901 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3904 Возвращает it1_ == it.it1_
```

<a id="sym-1710707"></a>

## boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3907 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_binary_scalar2::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 3907–3912

```
3908 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3911 Возвращает it1_ < it.it1_
```

<a id="sym-1710708"></a>

## boost::numeric::ublas::matrix_binary_scalar2::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3921 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::begin2() const
```

AST · строки 3921–3923

```
3922 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710709"></a>

## boost::numeric::ublas::matrix_binary_scalar2::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3925 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::cbegin2() const
```

AST · строки 3925–3927

```
3926 Возвращает begin2 ()
```

<a id="sym-1710710"></a>

## boost::numeric::ublas::matrix_binary_scalar2::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3929 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::end2() const
```

AST · строки 3929–3931

```
3930 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710711"></a>

## boost::numeric::ublas::matrix_binary_scalar2::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3933 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_binary_scalar2::cend2() const
```

AST · строки 3933–3935

```
3934 Возвращает end2 ()
```

<a id="sym-1710712"></a>

## boost::numeric::ublas::matrix_binary_scalar2::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3940 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::rbegin1() const
```

AST · строки 3940–3942

```
3941 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710713"></a>

## boost::numeric::ublas::matrix_binary_scalar2::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3944 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::crbegin1() const
```

AST · строки 3944–3946

```
3945 Возвращает rbegin1 ()
```

<a id="sym-1710714"></a>

## boost::numeric::ublas::matrix_binary_scalar2::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3948 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::rend1() const
```

AST · строки 3948–3950

```
3949 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710715"></a>

## boost::numeric::ublas::matrix_binary_scalar2::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3952 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_binary_scalar2::crend1() const
```

AST · строки 3952–3954

```
3953 Возвращает rend1 ()
```

<a id="sym-1710716"></a>

## boost::numeric::ublas::matrix_binary_scalar2::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3957 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::rbegin2() const
```

AST · строки 3957–3959

```
3958 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710717"></a>

## boost::numeric::ublas::matrix_binary_scalar2::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3961 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::crbegin2() const
```

AST · строки 3961–3963

```
3962 Возвращает rbegin2 ()
```

<a id="sym-1710718"></a>

## boost::numeric::ublas::matrix_binary_scalar2::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3965 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::rend2() const
```

AST · строки 3965–3967

```
3966 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710719"></a>

## boost::numeric::ublas::matrix_binary_scalar2::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3969 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_binary_scalar2::crend2() const
```

AST · строки 3969–3971

```
3970 Возвращает rend2 ()
```

<a id="sym-1710720"></a>

## boost::numeric::ublas::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 3994 · function

```
boost::numeric::ublas::operator *(const matrix_expression<E1> & e1,const T2 & e2)
```

AST · строки 3994–3998

```
3996 Операция — typedef typename matrix_binary_scalar2_traits<E1, const T2, scalar_multiplies<typename E1::value_type, T2> >::expression_type expression_type;
3997 Возвращает expression_type (e1 (), e2)
```

<a id="sym-1710721"></a>

## boost::numeric::ublas::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4006 · function

```
boost::numeric::ublas::operator /(const matrix_expression<E1> & e1,const T2 & e2)
```

AST · строки 4006–4010

```
4008 Операция — typedef typename matrix_binary_scalar2_traits<E1, const T2, scalar_divides<typename E1::value_type, T2> >::expression_type expression_type;
4009 Возвращает expression_type (e1 (), e2)
```

<a id="sym-1710722"></a>

## boost::numeric::ublas::matrix_vector_binary1::matrix_vector_binary1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4043 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary1::matrix_vector_binary1(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 4043–4044

```
4043 Инициализирует — : e1_ (e1), e2_ (e2)
4044 Пустое тело функции.
```

<a id="sym-1710723"></a>

## boost::numeric::ublas::matrix_vector_binary1::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4048 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_binary1::size() const
```

AST · строки 4048–4050

```
4049 Возвращает e1_.size1 ()
```

<a id="sym-1710724"></a>

## boost::numeric::ublas::matrix_vector_binary1::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4055 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::matrix_vector_binary1::expression1() const
```

Границы Ctags · строки 4055–4057

```
4056 Возвращает e1_
```

<a id="sym-1710725"></a>

## boost::numeric::ublas::matrix_vector_binary1::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4059 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::matrix_vector_binary1::expression2() const
```

Границы Ctags · строки 4059–4061

```
4060 Возвращает e2_
```

<a id="sym-1710726"></a>

## boost::numeric::ublas::matrix_vector_binary1::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4066 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_binary1::operator () (size_type i) const
```

AST · строки 4066–4068

```
4067 Возвращает functor_type::apply (e1_, e2_, i)
```

<a id="sym-1710727"></a>

## boost::numeric::ublas::matrix_vector_binary1::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4072 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_binary1::same_closure(const matrix_vector_binary1 & mvb1) const
```

AST · строки 4072–4075

```
4073 Возвращает (*this).expression1 ().same_closure (mvb1.expression1 ()) && (*this).expression2 ().same_closure (mvb1.expression2 ())
```

<a id="sym-1710728"></a>

## boost::numeric::ublas::matrix_vector_binary1::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4094 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary1::find(size_type i) const
```

AST · строки 4094–4101

```
4095 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4096   Объявляет — const_subiterator1_type it1 (e1_.find1 (0, i, 0));
4097   Возвращает const_iterator (*this, it1.index1 ())
4098   Ветка препроцессора — #else
4099     Возвращает const_iterator (*this, e1_.find1 (0, i, 0))
```

<a id="sym-1710729"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4121 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator()
```

AST · строки 4121–4122

```
4121 Инициализирует — : container_const_reference<self_type> (), it1_ (), e2_begin_ (), e2_end_ ()
4122 Пустое тело функции.
```

<a id="sym-1710730"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4124 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator(const self_type & mvb,const const_subiterator1_type & it1)
```

AST · строки 4124–4125

```
4124 Инициализирует — : container_const_reference<self_type> (mvb), it1_ (it1), e2_begin_ (mvb.expression2 ().begin ()), e2_end_ (mvb.expression2 ().end ())
4125 Пустое тело функции.
```

<a id="sym-1710731"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4128 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator()
```

AST · строки 4128–4129

```
4128 Инициализирует — : container_const_reference<self_type> (), it1_ ()
4129 Пустое тело функции.
```

<a id="sym-1710732"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4131 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary1::const_iterator::const_iterator(const self_type & mvb,const const_subiterator1_type & it1)
```

AST · строки 4131–4132

```
4131 Инициализирует — : container_const_reference<self_type> (mvb), it1_ (it1)
4132 Пустое тело функции.
```

<a id="sym-1710733"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4138 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_vector_binary1::const_iterator::dereference(dense_random_access_iterator_tag) const
```

AST с фрагментами · строки 4138–4160

```
4139 Объявляет — const self_type &mvb = (*this) ();
4140 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
4141   Возвращает mvb (index ())
4142   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
4143     Объявляет — difference_type size = BOOST_UBLAS_SAME (mvb.expression1 ().size2 (), mvb.expression2 ().size ());
4144     Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4145       Возвращает functor_type::apply (size, it1_.begin (), e2_begin_)
4146       Ветка препроцессора — #else
4147         Возвращает functor_type::apply (size, it1_.begin (), mvb.expression2 ().begin ())
4149     Ветка препроцессора — #else
4150       Объявляет — difference_type size = BOOST_UBLAS_SAME (mvb.expression1 ().size2 (), mvb.expression2 ().size ());
4151       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
4151         Операция — 
4152       Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4153         Возвращает functor_type::apply (size, it1_.begin (), e2_begin_)
4154         Ветка препроцессора — #else
4155           Возвращает functor_type::apply (size, it1_.begin (), mvb.expression2 ().begin ())
4157       Объявляет — else return mvb (index ());
```

<a id="sym-1710734"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4164 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_vector_binary1::const_iterator::dereference(packed_random_access_iterator_tag) const
```

AST · строки 4164–4178

```
4165 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4166   Возвращает functor_type::apply (it1_.begin (), it1_.end (), e2_begin_, e2_end_)
4167   Ветка препроцессора — #else
4168     Объявляет — const self_type &mvb = (*this) ();
4169     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
4170       Возвращает functor_type::apply (it1_.begin (), it1_.end (), mvb.expression2 ().begin (), mvb.expression2 ().end ())
4172       Ветка препроцессора — #else
4173         Возвращает functor_type::apply (boost::numeric::ublas::begin (it1_, iterator1_tag ()), boost::numeric::ublas::end (it1_, iterator1_tag ()), mvb.expression2 ().begin (), mvb.expression2 ().end ())
```

<a id="sym-1710735"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4182 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_vector_binary1::const_iterator::dereference(sparse_bidirectional_iterator_tag) const
```

AST · строки 4182–4196

```
4183 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4184   Возвращает functor_type::apply (it1_.begin (), it1_.end (), e2_begin_, e2_end_, sparse_bidirectional_iterator_tag ())
4185   Ветка препроцессора — #else
4186     Объявляет — const self_type &mvb = (*this) ();
4187     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
4188       Возвращает functor_type::apply (it1_.begin (), it1_.end (), mvb.expression2 ().begin (), mvb.expression2 ().end (), sparse_bidirectional_iterator_tag ())
4190       Ветка препроцессора — #else
4191         Возвращает functor_type::apply (boost::numeric::ublas::begin (it1_, iterator1_tag ()), boost::numeric::ublas::end (it1_, iterator1_tag ()), mvb.expression2 ().begin (), mvb.expression2 ().end (), sparse_bidirectional_iterator_tag ())
```

<a id="sym-1710736"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4201 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator ++()
```

Границы Ctags · строки 4201–4204

```
4202 Операция — ++ it1_
4203 Возвращает *this
```

<a id="sym-1710737"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4206 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator --()
```

Границы Ctags · строки 4206–4209

```
4207 Операция — -- it1_
4208 Возвращает *this
```

<a id="sym-1710738"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4211 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 4211–4214

```
4212 Обновляет it1_ операцией += с n
4213 Возвращает *this
```

<a id="sym-1710739"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4216 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 4216–4219

```
4217 Обновляет it1_ операцией -= с n
4218 Возвращает *this
```

<a id="sym-1710740"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4221 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 4221–4224

```
4222 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4223 Возвращает it1_ - it.it1_
```

<a id="sym-1710741"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4228 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator *() const
```

AST · строки 4228–4230

```
4229 Возвращает dereference (iterator_category ())
```

<a id="sym-1710742"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4232 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator [] (difference_type n) const
```

AST · строки 4232–4234

```
4233 Возвращает *(*this + n)
```

<a id="sym-1710743"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4238 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_binary1::const_iterator::index() const
```

AST · строки 4238–4240

```
4239 Возвращает it1_.index1 ()
```

<a id="sym-1710744"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4244 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 4244–4252

```
4245 Вызывает container_const_reference<self_type>::assign (&it ())
4246 Записывает в it1_ значение it.it1_
4247 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4248   Записывает в e2_begin_ значение it.e2_begin_
4249   Записывает в e2_end_ значение it.e2_end_
4251 Возвращает *this
```

<a id="sym-1710745"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4256 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 4256–4259

```
4257 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4258 Возвращает it1_ == it.it1_
```

<a id="sym-1710746"></a>

## boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4261 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_binary1::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 4261–4264

```
4262 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4263 Возвращает it1_ < it.it1_
```

<a id="sym-1710747"></a>

## boost::numeric::ublas::matrix_vector_binary1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4277 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary1::begin() const
```

AST · строки 4277–4279

```
4278 Возвращает find (0)
```

<a id="sym-1710748"></a>

## boost::numeric::ublas::matrix_vector_binary1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4281 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary1::cbegin() const
```

AST · строки 4281–4283

```
4282 Возвращает begin ()
```

<a id="sym-1710749"></a>

## boost::numeric::ublas::matrix_vector_binary1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4285 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary1::end() const
```

AST · строки 4285–4287

```
4286 Возвращает find (size ())
```

<a id="sym-1710750"></a>

## boost::numeric::ublas::matrix_vector_binary1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4289 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary1::cend() const
```

AST · строки 4289–4291

```
4290 Возвращает end ()
```

<a id="sym-1710751"></a>

## boost::numeric::ublas::matrix_vector_binary1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4297 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary1::rbegin() const
```

AST · строки 4297–4299

```
4298 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1710752"></a>

## boost::numeric::ublas::matrix_vector_binary1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4301 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary1::crbegin() const
```

AST · строки 4301–4303

```
4302 Возвращает rbegin ()
```

<a id="sym-1710753"></a>

## boost::numeric::ublas::matrix_vector_binary1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4305 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary1::rend() const
```

AST · строки 4305–4307

```
4306 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1710754"></a>

## boost::numeric::ublas::matrix_vector_binary1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4309 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary1::crend() const
```

AST · строки 4309–4311

```
4310 Возвращает rend ()
```

<a id="sym-1710755"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4335 · function

```
BOOST_UBLAS_INLINE typename matrix_vector_binary1_traits<typename E1::value_type,E1,typename E2::value_type,E2>::result_type boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,unknown_storage_tag,row_major_tag)
```

AST · строки 4335–4342

```
4339 Операция — typedef typename matrix_vector_binary1_traits<typename E1::value_type, E1, typename E2::value_type, E2>::expression_type expression_type;
4341 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710756"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4349 · function

```
BOOST_UBLAS_INLINE typename matrix_vector_binary1_traits<typename E1::value_type,E1,typename E2::value_type,E2>::result_type boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 4349–4357

```
4351 Вызывает BOOST_STATIC_ASSERT (E2::complexity == 0)
4352 Операция — typedef typename matrix_vector_binary1_traits<typename E1::value_type, E1, typename E2::value_type, E2>::storage_category storage_category;
4354 Операция — typedef typename matrix_vector_binary1_traits<typename E1::value_type, E1, typename E2::value_type, E2>::orientation_category orientation_category;
4356 Возвращает prod (e1, e2, storage_category (), orientation_category ())
```

<a id="sym-1710757"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4363 · function

```
boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,unknown_storage_tag,row_major_tag)
```

AST · строки 4363–4370

```
4367 Операция — typedef typename matrix_vector_binary1_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::expression_type expression_type;
4369 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710758"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4377 · function

```
boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 4377–4385

```
4379 Вызывает BOOST_STATIC_ASSERT (E2::complexity == 0)
4380 Операция — typedef typename matrix_vector_binary1_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::storage_category storage_category;
4382 Операция — typedef typename matrix_vector_binary1_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::orientation_category orientation_category;
4384 Возвращает prec_prod (e1, e2, storage_category (), orientation_category ())
```

<a id="sym-1710759"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4390 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v)
```

AST · строки 4390–4394

```
4393 Возвращает v.assign (prod (e1, e2))
```

<a id="sym-1710760"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4399 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2,V & v)
```

AST · строки 4399–4403

```
4402 Возвращает v.assign (prec_prod (e1, e2))
```

<a id="sym-1710761"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4408 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 4408–4411

```
4410 Возвращает V (prod (e1, e2))
```

<a id="sym-1710762"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4416 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const vector_expression<E2> & e2)
```

AST · строки 4416–4419

```
4418 Возвращает V (prec_prod (e1, e2))
```

<a id="sym-1710763"></a>

## boost::numeric::ublas::matrix_vector_binary2::matrix_vector_binary2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4449 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary2::matrix_vector_binary2(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 4449–4450

```
4449 Инициализирует — : e1_ (e1), e2_ (e2)
4450 Пустое тело функции.
```

<a id="sym-1710764"></a>

## boost::numeric::ublas::matrix_vector_binary2::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4454 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_binary2::size() const
```

AST · строки 4454–4456

```
4455 Возвращает e2_.size2 ()
```

<a id="sym-1710765"></a>

## boost::numeric::ublas::matrix_vector_binary2::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4461 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::matrix_vector_binary2::expression1() const
```

Границы Ctags · строки 4461–4463

```
4462 Возвращает e1_
```

<a id="sym-1710766"></a>

## boost::numeric::ublas::matrix_vector_binary2::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4465 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::matrix_vector_binary2::expression2() const
```

Границы Ctags · строки 4465–4467

```
4466 Возвращает e2_
```

<a id="sym-1710767"></a>

## boost::numeric::ublas::matrix_vector_binary2::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4472 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_binary2::operator () (size_type j) const
```

AST · строки 4472–4474

```
4473 Возвращает functor_type::apply (e1_, e2_, j)
```

<a id="sym-1710768"></a>

## boost::numeric::ublas::matrix_vector_binary2::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4478 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_binary2::same_closure(const matrix_vector_binary2 & mvb2) const
```

AST · строки 4478–4481

```
4479 Возвращает (*this).expression1 ().same_closure (mvb2.expression1 ()) && (*this).expression2 ().same_closure (mvb2.expression2 ())
```

<a id="sym-1710769"></a>

## boost::numeric::ublas::matrix_vector_binary2::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4500 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary2::find(size_type j) const
```

AST · строки 4500–4507

```
4501 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4502   Объявляет — const_subiterator2_type it2 (e2_.find2 (0, 0, j));
4503   Возвращает const_iterator (*this, it2.index2 ())
4504   Ветка препроцессора — #else
4505     Возвращает const_iterator (*this, e2_.find2 (0, 0, j))
```

<a id="sym-1710770"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4527 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator()
```

AST · строки 4527–4528

```
4527 Инициализирует — : container_const_reference<self_type> (), it2_ (), e1_begin_ (), e1_end_ ()
4528 Пустое тело функции.
```

<a id="sym-1710771"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4530 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator(const self_type & mvb,const const_subiterator2_type & it2)
```

AST · строки 4530–4531

```
4530 Инициализирует — : container_const_reference<self_type> (mvb), it2_ (it2), e1_begin_ (mvb.expression1 ().begin ()), e1_end_ (mvb.expression1 ().end ())
4531 Пустое тело функции.
```

<a id="sym-1710772"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4534 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator()
```

AST · строки 4534–4535

```
4534 Инициализирует — : container_const_reference<self_type> (), it2_ ()
4535 Пустое тело функции.
```

<a id="sym-1710773"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4537 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_binary2::const_iterator::const_iterator(const self_type & mvb,const const_subiterator2_type & it2)
```

AST · строки 4537–4538

```
4537 Инициализирует — : container_const_reference<self_type> (mvb), it2_ (it2)
4538 Пустое тело функции.
```

<a id="sym-1710774"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4544 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_vector_binary2::const_iterator::dereference(dense_random_access_iterator_tag) const
```

AST с фрагментами · строки 4544–4566

```
4545 Объявляет — const self_type &mvb = (*this) ();
4546 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
4547   Возвращает mvb (index ())
4548   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
4549     Объявляет — difference_type size = BOOST_UBLAS_SAME (mvb.expression2 ().size1 (), mvb.expression1 ().size ());
4550     Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4551       Возвращает functor_type::apply (size, e1_begin_, it2_.begin ())
4552       Ветка препроцессора — #else
4553         Возвращает functor_type::apply (size, mvb.expression1 ().begin (), it2_.begin ())
4555     Ветка препроцессора — #else
4556       Объявляет — difference_type size = BOOST_UBLAS_SAME (mvb.expression2 ().size1 (), mvb.expression1 ().size ());
4557       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
4557         Операция — 
4558       Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4559         Возвращает functor_type::apply (size, e1_begin_, it2_.begin ())
4560         Ветка препроцессора — #else
4561           Возвращает functor_type::apply (size, mvb.expression1 ().begin (), it2_.begin ())
4563       Объявляет — else return mvb (index ());
```

<a id="sym-1710775"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4570 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_vector_binary2::const_iterator::dereference(packed_random_access_iterator_tag) const
```

AST · строки 4570–4584

```
4571 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4572   Возвращает functor_type::apply (e1_begin_, e1_end_, it2_.begin (), it2_.end ())
4573   Ветка препроцессора — #else
4574     Объявляет — const self_type &mvb = (*this) ();
4575     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
4576       Возвращает functor_type::apply (mvb.expression1 ().begin (), mvb.expression1 ().end (), it2_.begin (), it2_.end ())
4578       Ветка препроцессора — #else
4579         Возвращает functor_type::apply (mvb.expression1 ().begin (), mvb.expression1 ().end (), boost::numeric::ublas::begin (it2_, iterator2_tag ()), boost::numeric::ublas::end (it2_, iterator2_tag ()))
```

<a id="sym-1710776"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4588 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_vector_binary2::const_iterator::dereference(sparse_bidirectional_iterator_tag) const
```

AST · строки 4588–4602

```
4589 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4590   Возвращает functor_type::apply (e1_begin_, e1_end_, it2_.begin (), it2_.end (), sparse_bidirectional_iterator_tag ())
4591   Ветка препроцессора — #else
4592     Объявляет — const self_type &mvb = (*this) ();
4593     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
4594       Возвращает functor_type::apply (mvb.expression1 ().begin (), mvb.expression1 ().end (), it2_.begin (), it2_.end (), sparse_bidirectional_iterator_tag ())
4596       Ветка препроцессора — #else
4597         Возвращает functor_type::apply (mvb.expression1 ().begin (), mvb.expression1 ().end (), boost::numeric::ublas::begin (it2_, iterator2_tag ()), boost::numeric::ublas::end (it2_, iterator2_tag ()), sparse_bidirectional_iterator_tag ())
```

<a id="sym-1710777"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4607 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator ++()
```

Границы Ctags · строки 4607–4610

```
4608 Операция — ++ it2_
4609 Возвращает *this
```

<a id="sym-1710778"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4612 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator --()
```

Границы Ctags · строки 4612–4615

```
4613 Операция — -- it2_
4614 Возвращает *this
```

<a id="sym-1710779"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4617 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 4617–4620

```
4618 Обновляет it2_ операцией += с n
4619 Возвращает *this
```

<a id="sym-1710780"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4622 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 4622–4625

```
4623 Обновляет it2_ операцией -= с n
4624 Возвращает *this
```

<a id="sym-1710781"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4627 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 4627–4630

```
4628 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4629 Возвращает it2_ - it.it2_
```

<a id="sym-1710782"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4634 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator *() const
```

AST · строки 4634–4636

```
4635 Возвращает dereference (iterator_category ())
```

<a id="sym-1710783"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4638 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator [] (difference_type n) const
```

AST · строки 4638–4640

```
4639 Возвращает *(*this + n)
```

<a id="sym-1710784"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4644 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_binary2::const_iterator::index() const
```

AST · строки 4644–4646

```
4645 Возвращает it2_.index2 ()
```

<a id="sym-1710785"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4650 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 4650–4658

```
4651 Вызывает container_const_reference<self_type>::assign (&it ())
4652 Записывает в it2_ значение it.it2_
4653 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
4654   Записывает в e1_begin_ значение it.e1_begin_
4655   Записывает в e1_end_ значение it.e1_end_
4657 Возвращает *this
```

<a id="sym-1710786"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4662 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 4662–4665

```
4663 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4664 Возвращает it2_ == it.it2_
```

<a id="sym-1710787"></a>

## boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4667 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_binary2::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 4667–4670

```
4668 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4669 Возвращает it2_ < it.it2_
```

<a id="sym-1710788"></a>

## boost::numeric::ublas::matrix_vector_binary2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4683 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary2::begin() const
```

AST · строки 4683–4685

```
4684 Возвращает find (0)
```

<a id="sym-1710789"></a>

## boost::numeric::ublas::matrix_vector_binary2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4687 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary2::cbegin() const
```

AST · строки 4687–4689

```
4688 Возвращает begin ()
```

<a id="sym-1710790"></a>

## boost::numeric::ublas::matrix_vector_binary2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4691 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary2::end() const
```

AST · строки 4691–4693

```
4692 Возвращает find (size ())
```

<a id="sym-1710791"></a>

## boost::numeric::ublas::matrix_vector_binary2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4695 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_binary2::cend() const
```

AST · строки 4695–4697

```
4696 Возвращает end ()
```

<a id="sym-1710792"></a>

## boost::numeric::ublas::matrix_vector_binary2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4703 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary2::rbegin() const
```

AST · строки 4703–4705

```
4704 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1710793"></a>

## boost::numeric::ublas::matrix_vector_binary2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4707 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary2::crbegin() const
```

AST · строки 4707–4709

```
4708 Возвращает rbegin ()
```

<a id="sym-1710794"></a>

## boost::numeric::ublas::matrix_vector_binary2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4711 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary2::rend() const
```

AST · строки 4711–4713

```
4712 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1710795"></a>

## boost::numeric::ublas::matrix_vector_binary2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4715 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_binary2::crend() const
```

AST · строки 4715–4717

```
4716 Возвращает rend ()
```

<a id="sym-1710796"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4741 · function

```
BOOST_UBLAS_INLINE typename matrix_vector_binary2_traits<typename E1::value_type,E1,typename E2::value_type,E2>::result_type boost::numeric::ublas::prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,unknown_storage_tag,column_major_tag)
```

AST · строки 4741–4748

```
4745 Операция — typedef typename matrix_vector_binary2_traits<typename E1::value_type, E1, typename E2::value_type, E2>::expression_type expression_type;
4747 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710797"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4755 · function

```
BOOST_UBLAS_INLINE typename matrix_vector_binary2_traits<typename E1::value_type,E1,typename E2::value_type,E2>::result_type boost::numeric::ublas::prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 4755–4763

```
4757 Вызывает BOOST_STATIC_ASSERT (E1::complexity == 0)
4758 Операция — typedef typename matrix_vector_binary2_traits<typename E1::value_type, E1, typename E2::value_type, E2>::storage_category storage_category;
4760 Операция — typedef typename matrix_vector_binary2_traits<typename E1::value_type, E1, typename E2::value_type, E2>::orientation_category orientation_category;
4762 Возвращает prod (e1, e2, storage_category (), orientation_category ())
```

<a id="sym-1710798"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4769 · function

```
boost::numeric::ublas::prec_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,unknown_storage_tag,column_major_tag)
```

AST · строки 4769–4776

```
4773 Операция — typedef typename matrix_vector_binary2_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::expression_type expression_type;
4775 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710799"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4783 · function

```
boost::numeric::ublas::prec_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 4783–4791

```
4785 Вызывает BOOST_STATIC_ASSERT (E1::complexity == 0)
4786 Операция — typedef typename matrix_vector_binary2_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::storage_category storage_category;
4788 Операция — typedef typename matrix_vector_binary2_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::orientation_category orientation_category;
4790 Возвращает prec_prod (e1, e2, storage_category (), orientation_category ())
```

<a id="sym-1710800"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4796 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v)
```

AST · строки 4796–4800

```
4799 Возвращает v.assign (prod (e1, e2))
```

<a id="sym-1710801"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4805 · function

```
BOOST_UBLAS_INLINE V & boost::numeric::ublas::prec_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2,V & v)
```

AST · строки 4805–4809

```
4808 Возвращает v.assign (prec_prod (e1, e2))
```

<a id="sym-1710802"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4814 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 4814–4817

```
4816 Возвращает V (prod (e1, e2))
```

<a id="sym-1710803"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4822 · function

```
BOOST_UBLAS_INLINE V boost::numeric::ublas::prec_prod(const vector_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 4822–4825

```
4824 Возвращает V (prec_prod (e1, e2))
```

<a id="sym-1710804"></a>

## boost::numeric::ublas::matrix_matrix_binary::matrix_matrix_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4858 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::matrix_matrix_binary(const expression1_type & e1,const expression2_type & e2)
```

AST · строки 4858–4859

```
4858 Инициализирует — : e1_ (e1), e2_ (e2)
4859 Пустое тело функции.
```

<a id="sym-1710805"></a>

## boost::numeric::ublas::matrix_matrix_binary::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4863 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_matrix_binary::size1() const
```

AST · строки 4863–4865

```
4864 Возвращает e1_.size1 ()
```

<a id="sym-1710806"></a>

## boost::numeric::ublas::matrix_matrix_binary::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4867 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_matrix_binary::size2() const
```

AST · строки 4867–4869

```
4868 Возвращает e2_.size2 ()
```

<a id="sym-1710807"></a>

## boost::numeric::ublas::matrix_matrix_binary::expression1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4874 · function

```
BOOST_UBLAS_INLINE const expression1_closure_type & boost::numeric::ublas::matrix_matrix_binary::expression1() const
```

Границы Ctags · строки 4874–4876

```
4875 Возвращает e1_
```

<a id="sym-1710808"></a>

## boost::numeric::ublas::matrix_matrix_binary::expression2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4878 · function

```
BOOST_UBLAS_INLINE const expression2_closure_type & boost::numeric::ublas::matrix_matrix_binary::expression2() const
```

Границы Ctags · строки 4878–4880

```
4879 Возвращает e2_
```

<a id="sym-1710809"></a>

## boost::numeric::ublas::matrix_matrix_binary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4885 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_matrix_binary::operator () (size_type i,size_type j) const
```

AST · строки 4885–4887

```
4886 Возвращает functor_type::apply (e1_, e2_, i, j)
```

<a id="sym-1710810"></a>

## boost::numeric::ublas::matrix_matrix_binary::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4891 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_matrix_binary::operator () (size_type i) const
```

AST · строки 4891–4893

```
4892 Возвращает functor_type::apply (e1_, e2_, i)
```

<a id="sym-1710811"></a>

## boost::numeric::ublas::matrix_matrix_binary::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4897 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_matrix_binary::same_closure(const matrix_matrix_binary & mmb) const
```

AST · строки 4897–4900

```
4898 Возвращает (*this).expression1 ().same_closure (mmb.expression1 ()) && (*this).expression2 ().same_closure (mmb.expression2 ())
```

<a id="sym-1710812"></a>

## boost::numeric::ublas::matrix_matrix_binary::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4929 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_matrix_binary::find1(int,size_type i,size_type j) const
```

AST · строки 4929–4941

```
4932 Объявляет — const_iterator11_type it11 (e1_.find1 (0, i, 0));
4933 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4934   Возвращает const_iterator1 (*this, it11.index1 (), j)
4935   Ветка препроцессора — #else
4938     Объявляет — const_iterator22_type it22 (e2_.find2 (0, 0, j));
4939     Возвращает const_iterator1 (*this, it11, it22)
```

<a id="sym-1710813"></a>

## boost::numeric::ublas::matrix_matrix_binary::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4943 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_matrix_binary::find2(int,size_type i,size_type j) const
```

AST · строки 4943–4955

```
4946 Объявляет — const_iterator22_type it22 (e2_.find2 (0, 0, j));
4947 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4948   Возвращает const_iterator2 (*this, i, it22.index2 ())
4949   Ветка препроцессора — #else
4952     Объявляет — const_iterator11_type it11 (e1_.find1 (0, i, 0));
4953     Возвращает const_iterator2 (*this, it11, it22)
```

<a id="sym-1710814"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4978 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1()
```

AST · строки 4978–4979

```
4978 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ (), it2_begin_ (), it2_end_ ()
4979 Пустое тело функции.
```

<a id="sym-1710815"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4981 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1(const self_type & mmb,const const_iterator11_type & it1,const const_iterator22_type & it2)
```

AST · строки 4981–4982

```
4981 Инициализирует — : container_const_reference<self_type> (mmb), it1_ (it1), it2_ (it2), it2_begin_ (it2.begin ()), it2_end_ (it2.end ())
4982 Пустое тело функции.
```

<a id="sym-1710816"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4985 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1()
```

AST · строки 4985–4986

```
4985 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
4986 Пустое тело функции.
```

<a id="sym-1710817"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4988 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator1::const_iterator1(const self_type & mmb,const const_iterator11_type & it1,const const_iterator22_type & it2)
```

AST · строки 4988–4989

```
4988 Инициализирует — : container_const_reference<self_type> (mmb), it1_ (it1), it2_ (it2)
4989 Пустое тело функции.
```

<a id="sym-1710818"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 4995 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_matrix_binary::const_iterator1::dereference(dense_random_access_iterator_tag) const
```

AST с фрагментами · строки 4995–5017

```
4996 Объявляет — const self_type &mmb = (*this) ();
4997 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
4998   Возвращает mmb (index1 (), index2 ())
4999   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
5000     Объявляет — difference_type size = BOOST_UBLAS_SAME (mmb.expression1 ().size2 (), mmb.expression2 ().size1 ());
5001     Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5002       Возвращает functor_type::apply (size, it1_.begin (), it2_begin_)
5003       Ветка препроцессора — #else
5004         Возвращает functor_type::apply (size, it1_.begin (), it2_.begin ())
5006     Ветка препроцессора — #else
5007       Объявляет — difference_type size = BOOST_UBLAS_SAME (mmb.expression1 ().size2 (), mmb.expression2 ().size1 ());
5008       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
5008         Операция — 
5009       Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5010         Возвращает functor_type::apply (size, it1_.begin (), it2_begin_)
5011         Ветка препроцессора — #else
5012           Возвращает functor_type::apply (size, it1_.begin (), it2_.begin ())
5014       Объявляет — else return mmb (index1 (), index2 ());
```

<a id="sym-1710819"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5021 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_matrix_binary::const_iterator1::dereference(packed_random_access_iterator_tag) const
```

AST · строки 5021–5036

```
5022 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5023   Возвращает functor_type::apply (it1_.begin (), it1_.end (), it2_begin_, it2_end_, packed_random_access_iterator_tag ())
5025   Ветка препроцессора — #else
5026     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
5027       Возвращает functor_type::apply (it1_.begin (), it1_.end (), it2_.begin (), it2_.end (), packed_random_access_iterator_tag ())
5029       Ветка препроцессора — #else
5030         Возвращает functor_type::apply (boost::numeric::ublas::begin (it1_, iterator1_tag ()), boost::numeric::ublas::end (it1_, iterator1_tag ()), boost::numeric::ublas::begin (it2_, iterator2_tag ()), boost::numeric::ublas::end (it2_, iterator2_tag ()), packed_random_access_iterator_tag ())
```

<a id="sym-1710820"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5040 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_matrix_binary::const_iterator1::dereference(sparse_bidirectional_iterator_tag) const
```

AST · строки 5040–5055

```
5041 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5042   Возвращает functor_type::apply (it1_.begin (), it1_.end (), it2_begin_, it2_end_, sparse_bidirectional_iterator_tag ())
5044   Ветка препроцессора — #else
5045     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
5046       Возвращает functor_type::apply (it1_.begin (), it1_.end (), it2_.begin (), it2_.end (), sparse_bidirectional_iterator_tag ())
5048       Ветка препроцессора — #else
5049         Возвращает functor_type::apply (boost::numeric::ublas::begin (it1_, iterator1_tag ()), boost::numeric::ublas::end (it1_, iterator1_tag ()), boost::numeric::ublas::begin (it2_, iterator2_tag ()), boost::numeric::ublas::end (it2_, iterator2_tag ()), sparse_bidirectional_iterator_tag ())
```

<a id="sym-1710821"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5060 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator ++()
```

Границы Ctags · строки 5060–5063

```
5061 Операция — ++ it1_
5062 Возвращает *this
```

<a id="sym-1710822"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5065 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator --()
```

Границы Ctags · строки 5065–5068

```
5066 Операция — -- it1_
5067 Возвращает *this
```

<a id="sym-1710823"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5070 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 5070–5073

```
5071 Обновляет it1_ операцией += с n
5072 Возвращает *this
```

<a id="sym-1710824"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5075 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 5075–5078

```
5076 Обновляет it1_ операцией -= с n
5077 Возвращает *this
```

<a id="sym-1710825"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5080 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 5080–5084

```
5081 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5082 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
5083 Возвращает it1_ - it.it1_
```

<a id="sym-1710826"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5088 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator *() const
```

AST · строки 5088–5090

```
5089 Возвращает dereference (iterator_category ())
```

<a id="sym-1710827"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5092 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator [] (difference_type n) const
```

AST · строки 5092–5094

```
5093 Возвращает *(*this + n)
```

<a id="sym-1710828"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5101 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::begin() const
```

AST · строки 5101–5103

```
5102 Возвращает (*this) ().find2 (1, index1 (), 0)
```

<a id="sym-1710829"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5108 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::cbegin() const
```

AST · строки 5108–5110

```
5109 Возвращает begin ()
```

<a id="sym-1710830"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5115 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::end() const
```

AST · строки 5115–5117

```
5116 Возвращает (*this) ().find2 (1, index1 (), (*this) ().size2 ())
```

<a id="sym-1710831"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5122 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::cend() const
```

AST · строки 5122–5124

```
5123 Возвращает end ()
```

<a id="sym-1710832"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5129 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::rbegin() const
```

AST · строки 5129–5131

```
5130 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1710833"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5136 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::crbegin() const
```

AST · строки 5136–5138

```
5137 Возвращает rbegin ()
```

<a id="sym-1710834"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5143 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::rend() const
```

AST · строки 5143–5145

```
5144 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1710835"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5150 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::const_iterator1::crend() const
```

AST · строки 5150–5152

```
5151 Возвращает rend ()
```

<a id="sym-1710836"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5157 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_matrix_binary::const_iterator1::index1() const
```

AST · строки 5157–5159

```
5158 Возвращает it1_.index1 ()
```

<a id="sym-1710837"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5161 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_matrix_binary::const_iterator1::index2() const
```

AST · строки 5161–5163

```
5162 Возвращает it2_.index2 ()
```

<a id="sym-1710838"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5167 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 5167–5176

```
5168 Вызывает container_const_reference<self_type>::assign (&it ())
5169 Записывает в it1_ значение it.it1_
5170 Записывает в it2_ значение it.it2_
5171 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5172   Записывает в it2_begin_ значение it.it2_begin_
5173   Записывает в it2_end_ значение it.it2_end_
5175 Возвращает *this
```

<a id="sym-1710839"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5180 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 5180–5184

```
5181 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5182 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
5183 Возвращает it1_ == it.it1_
```

<a id="sym-1710840"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5186 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_matrix_binary::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 5186–5190

```
5187 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5188 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
5189 Возвращает it1_ < it.it1_
```

<a id="sym-1710841"></a>

## boost::numeric::ublas::matrix_matrix_binary::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5204 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_matrix_binary::begin1() const
```

AST · строки 5204–5206

```
5205 Возвращает find1 (0, 0, 0)
```

<a id="sym-1710842"></a>

## boost::numeric::ublas::matrix_matrix_binary::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5208 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_matrix_binary::cbegin1() const
```

AST · строки 5208–5210

```
5209 Возвращает begin1 ()
```

<a id="sym-1710843"></a>

## boost::numeric::ublas::matrix_matrix_binary::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5212 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_matrix_binary::end1() const
```

AST · строки 5212–5214

```
5213 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1710844"></a>

## boost::numeric::ublas::matrix_matrix_binary::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5216 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_matrix_binary::cend1() const
```

AST · строки 5216–5218

```
5217 Возвращает end1 ()
```

<a id="sym-1710845"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5240 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2()
```

AST · строки 5240–5241

```
5240 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ (), it1_begin_ (), it1_end_ ()
5241 Пустое тело функции.
```

<a id="sym-1710846"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5243 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2(const self_type & mmb,const const_iterator11_type & it1,const const_iterator22_type & it2)
```

AST · строки 5243–5244

```
5243 Инициализирует — : container_const_reference<self_type> (mmb), it1_ (it1), it2_ (it2), it1_begin_ (it1.begin ()), it1_end_ (it1.end ())
5244 Пустое тело функции.
```

<a id="sym-1710847"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5247 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2()
```

AST · строки 5247–5248

```
5247 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
5248 Пустое тело функции.
```

<a id="sym-1710848"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5250 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_matrix_binary::const_iterator2::const_iterator2(const self_type & mmb,const const_iterator11_type & it1,const const_iterator22_type & it2)
```

AST · строки 5250–5251

```
5250 Инициализирует — : container_const_reference<self_type> (mmb), it1_ (it1), it2_ (it2)
5251 Пустое тело функции.
```

<a id="sym-1710849"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5257 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_matrix_binary::const_iterator2::dereference(dense_random_access_iterator_tag) const
```

AST с фрагментами · строки 5257–5279

```
5258 Объявляет — const self_type &mmb = (*this) ();
5259 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXING
5260   Возвращает mmb (index1 (), index2 ())
5261   Ветка препроцессора — #elif BOOST_UBLAS_USE_ITERATING
5262     Объявляет — difference_type size = BOOST_UBLAS_SAME (mmb.expression1 ().size2 (), mmb.expression2 ().size1 ());
5263     Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5264       Возвращает functor_type::apply (size, it1_begin_, it2_.begin ())
5265       Ветка препроцессора — #else
5266         Возвращает functor_type::apply (size, it1_.begin (), it2_.begin ())
5268     Ветка препроцессора — #else
5269       Объявляет — difference_type size = BOOST_UBLAS_SAME (mmb.expression1 ().size2 (), mmb.expression2 ().size1 ());
5270       Если (size >= BOOST_UBLAS_ITERATOR_THRESHOLD)
5270         Операция — 
5271       Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5272         Возвращает functor_type::apply (size, it1_begin_, it2_.begin ())
5273         Ветка препроцессора — #else
5274           Возвращает functor_type::apply (size, it1_.begin (), it2_.begin ())
5276       Объявляет — else return mmb (index1 (), index2 ());
```

<a id="sym-1710850"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5283 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_matrix_binary::const_iterator2::dereference(packed_random_access_iterator_tag) const
```

AST · строки 5283–5298

```
5284 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5285   Возвращает functor_type::apply (it1_begin_, it1_end_, it2_.begin (), it2_.end (), packed_random_access_iterator_tag ())
5287   Ветка препроцессора — #else
5288     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
5289       Возвращает functor_type::apply (it1_.begin (), it1_.end (), it2_.begin (), it2_.end (), packed_random_access_iterator_tag ())
5291       Ветка препроцессора — #else
5292         Возвращает functor_type::apply (boost::numeric::ublas::begin (it1_, iterator1_tag ()), boost::numeric::ublas::end (it1_, iterator1_tag ()), boost::numeric::ublas::begin (it2_, iterator2_tag ()), boost::numeric::ublas::end (it2_, iterator2_tag ()), packed_random_access_iterator_tag ())
```

<a id="sym-1710851"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5302 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::matrix_matrix_binary::const_iterator2::dereference(sparse_bidirectional_iterator_tag) const
```

AST · строки 5302–5317

```
5303 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5304   Возвращает functor_type::apply (it1_begin_, it1_end_, it2_.begin (), it2_.end (), sparse_bidirectional_iterator_tag ())
5306   Ветка препроцессора — #else
5307     Ветка препроцессора — #ifndef BOOST_UBLAS_NO_NESTED_CLASS_RELATION
5308       Возвращает functor_type::apply (it1_.begin (), it1_.end (), it2_.begin (), it2_.end (), sparse_bidirectional_iterator_tag ())
5310       Ветка препроцессора — #else
5311         Возвращает functor_type::apply (boost::numeric::ublas::begin (it1_, iterator1_tag ()), boost::numeric::ublas::end (it1_, iterator1_tag ()), boost::numeric::ublas::begin (it2_, iterator2_tag ()), boost::numeric::ublas::end (it2_, iterator2_tag ()), sparse_bidirectional_iterator_tag ())
```

<a id="sym-1710852"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5322 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator ++()
```

Границы Ctags · строки 5322–5325

```
5323 Операция — ++ it2_
5324 Возвращает *this
```

<a id="sym-1710853"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5327 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator --()
```

Границы Ctags · строки 5327–5330

```
5328 Операция — -- it2_
5329 Возвращает *this
```

<a id="sym-1710854"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5332 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 5332–5335

```
5333 Обновляет it2_ операцией += с n
5334 Возвращает *this
```

<a id="sym-1710855"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5337 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 5337–5340

```
5338 Обновляет it2_ операцией -= с n
5339 Возвращает *this
```

<a id="sym-1710856"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5342 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 5342–5346

```
5343 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5344 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5345 Возвращает it2_ - it.it2_
```

<a id="sym-1710857"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5350 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator *() const
```

AST · строки 5350–5352

```
5351 Возвращает dereference (iterator_category ())
```

<a id="sym-1710858"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5354 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator [] (difference_type n) const
```

AST · строки 5354–5356

```
5355 Возвращает *(*this + n)
```

<a id="sym-1710859"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5363 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::begin() const
```

AST · строки 5363–5365

```
5364 Возвращает (*this) ().find1 (1, 0, index2 ())
```

<a id="sym-1710860"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5370 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::cbegin() const
```

AST · строки 5370–5372

```
5371 Возвращает begin ()
```

<a id="sym-1710861"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5377 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::end() const
```

AST · строки 5377–5379

```
5378 Возвращает (*this) ().find1 (1, (*this) ().size1 (), index2 ())
```

<a id="sym-1710862"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5384 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::cend() const
```

AST · строки 5384–5386

```
5385 Возвращает end ()
```

<a id="sym-1710863"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5391 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::rbegin() const
```

AST · строки 5391–5393

```
5392 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1710864"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5398 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::crbegin() const
```

AST · строки 5398–5400

```
5399 Возвращает rbegin ()
```

<a id="sym-1710865"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5405 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::rend() const
```

AST · строки 5405–5407

```
5406 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1710866"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5412 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::const_iterator2::crend() const
```

AST · строки 5412–5414

```
5413 Возвращает rend ()
```

<a id="sym-1710867"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5419 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_matrix_binary::const_iterator2::index1() const
```

AST · строки 5419–5421

```
5420 Возвращает it1_.index1 ()
```

<a id="sym-1710868"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5423 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_matrix_binary::const_iterator2::index2() const
```

AST · строки 5423–5425

```
5424 Возвращает it2_.index2 ()
```

<a id="sym-1710869"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5429 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 5429–5438

```
5430 Вызывает container_const_reference<self_type>::assign (&it ())
5431 Записывает в it1_ значение it.it1_
5432 Записывает в it2_ значение it.it2_
5433 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INVARIANT_HOISTING
5434   Записывает в it1_begin_ значение it.it1_begin_
5435   Записывает в it1_end_ значение it.it1_end_
5437 Возвращает *this
```

<a id="sym-1710870"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5442 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 5442–5446

```
5443 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5444 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5445 Возвращает it2_ == it.it2_
```

<a id="sym-1710871"></a>

## boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5448 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_matrix_binary::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 5448–5452

```
5449 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5450 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5451 Возвращает it2_ < it.it2_
```

<a id="sym-1710872"></a>

## boost::numeric::ublas::matrix_matrix_binary::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5466 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_matrix_binary::begin2() const
```

AST · строки 5466–5468

```
5467 Возвращает find2 (0, 0, 0)
```

<a id="sym-1710873"></a>

## boost::numeric::ublas::matrix_matrix_binary::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5470 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_matrix_binary::cbegin2() const
```

AST · строки 5470–5472

```
5471 Возвращает begin2 ()
```

<a id="sym-1710874"></a>

## boost::numeric::ublas::matrix_matrix_binary::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5474 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_matrix_binary::end2() const
```

AST · строки 5474–5476

```
5475 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1710875"></a>

## boost::numeric::ublas::matrix_matrix_binary::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5478 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_matrix_binary::cend2() const
```

AST · строки 5478–5480

```
5479 Возвращает end2 ()
```

<a id="sym-1710876"></a>

## boost::numeric::ublas::matrix_matrix_binary::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5485 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::rbegin1() const
```

AST · строки 5485–5487

```
5486 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1710877"></a>

## boost::numeric::ublas::matrix_matrix_binary::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5489 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::crbegin1() const
```

AST · строки 5489–5491

```
5490 Возвращает rbegin1 ()
```

<a id="sym-1710878"></a>

## boost::numeric::ublas::matrix_matrix_binary::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5493 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::rend1() const
```

AST · строки 5493–5495

```
5494 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1710879"></a>

## boost::numeric::ublas::matrix_matrix_binary::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5497 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_matrix_binary::crend1() const
```

AST · строки 5497–5499

```
5498 Возвращает rend1 ()
```

<a id="sym-1710880"></a>

## boost::numeric::ublas::matrix_matrix_binary::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5502 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::rbegin2() const
```

AST · строки 5502–5504

```
5503 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1710881"></a>

## boost::numeric::ublas::matrix_matrix_binary::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5506 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::crbegin2() const
```

AST · строки 5506–5508

```
5507 Возвращает rbegin2 ()
```

<a id="sym-1710882"></a>

## boost::numeric::ublas::matrix_matrix_binary::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5510 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::rend2() const
```

AST · строки 5510–5512

```
5511 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1710883"></a>

## boost::numeric::ublas::matrix_matrix_binary::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5514 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_matrix_binary::crend2() const
```

AST · строки 5514–5516

```
5515 Возвращает rend2 ()
```

<a id="sym-1710884"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5540 · function

```
BOOST_UBLAS_INLINE typename matrix_matrix_binary_traits<typename E1::value_type,E1,typename E2::value_type,E2>::result_type boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,unknown_storage_tag,unknown_orientation_tag)
```

AST · строки 5540–5547

```
5544 Операция — typedef typename matrix_matrix_binary_traits<typename E1::value_type, E1, typename E2::value_type, E2>::expression_type expression_type;
5546 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710885"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5554 · function

```
BOOST_UBLAS_INLINE typename matrix_matrix_binary_traits<typename E1::value_type,E1,typename E2::value_type,E2>::result_type boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 5554–5562

```
5556 Вызывает BOOST_STATIC_ASSERT (E1::complexity == 0 && E2::complexity == 0)
5557 Операция — typedef typename matrix_matrix_binary_traits<typename E1::value_type, E1, typename E2::value_type, E2>::storage_category storage_category;
5559 Операция — typedef typename matrix_matrix_binary_traits<typename E1::value_type, E1, typename E2::value_type, E2>::orientation_category orientation_category;
5561 Возвращает prod (e1, e2, storage_category (), orientation_category ())
```

<a id="sym-1710886"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5568 · function

```
boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,unknown_storage_tag,unknown_orientation_tag)
```

AST · строки 5568–5575

```
5572 Операция — typedef typename matrix_matrix_binary_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::expression_type expression_type;
5574 Возвращает expression_type (e1 (), e2 ())
```

<a id="sym-1710887"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5582 · function

```
boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 5582–5590

```
5584 Вызывает BOOST_STATIC_ASSERT (E1::complexity == 0 && E2::complexity == 0)
5585 Операция — typedef typename matrix_matrix_binary_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::storage_category storage_category;
5587 Операция — typedef typename matrix_matrix_binary_traits<typename type_traits<typename E1::value_type>::precision_type, E1, typename type_traits<typename E2::value_type>::precision_type, E2>::orientation_category orientation_category;
5589 Возвращает prec_prod (e1, e2, storage_category (), orientation_category ())
```

<a id="sym-1710888"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5595 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m)
```

AST · строки 5595–5599

```
5598 Возвращает m.assign (prod (e1, e2))
```

<a id="sym-1710889"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5604 · function

```
BOOST_UBLAS_INLINE M & boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2,M & m)
```

AST · строки 5604–5608

```
5607 Возвращает m.assign (prec_prod (e1, e2))
```

<a id="sym-1710890"></a>

## boost::numeric::ublas::prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5613 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 5613–5616

```
5615 Возвращает M (prod (e1, e2))
```

<a id="sym-1710891"></a>

## boost::numeric::ublas::prec_prod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5621 · function

```
BOOST_UBLAS_INLINE M boost::numeric::ublas::prec_prod(const matrix_expression<E1> & e1,const matrix_expression<E2> & e2)
```

AST · строки 5621–5624

```
5623 Возвращает M (prec_prod (e1, e2))
```

<a id="sym-1710892"></a>

## boost::numeric::ublas::matrix_scalar_unary::matrix_scalar_unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5637 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_scalar_unary::matrix_scalar_unary(const expression_type & e)
```

AST · строки 5637–5638

```
5637 Инициализирует — : e_ (e)
5638 Пустое тело функции.
```

<a id="sym-1710893"></a>

## boost::numeric::ublas::matrix_scalar_unary::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5643 · function

```
BOOST_UBLAS_INLINE const expression_closure_type & boost::numeric::ublas::matrix_scalar_unary::expression() const
```

Границы Ctags · строки 5643–5645

```
5644 Возвращает e_
```

<a id="sym-1710894"></a>

## boost::numeric::ublas::matrix_scalar_unary::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5649 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_scalar_unary::operator value_type() const
```

Границы Ctags · строки 5649–5651

```
5650 Возвращает functor_type::apply (e_)
```

<a id="sym-1710895"></a>

## boost::numeric::ublas::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5670 · function

```
BOOST_UBLAS_INLINE typename matrix_scalar_unary_traits<E,matrix_norm_1<E>>::result_type boost::numeric::ublas::norm_1(const matrix_expression<E> & e)
```

AST · строки 5670–5673

```
5671 Операция — typedef typename matrix_scalar_unary_traits<E, matrix_norm_1<E> >::expression_type expression_type;
5672 Возвращает expression_type (e ())
```

<a id="sym-1710896"></a>

## boost::numeric::ublas::norm_frobenius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5678 · function

```
BOOST_UBLAS_INLINE typename matrix_scalar_unary_traits<E,matrix_norm_frobenius<E>>::result_type boost::numeric::ublas::norm_frobenius(const matrix_expression<E> & e)
```

AST · строки 5678–5681

```
5679 Операция — typedef typename matrix_scalar_unary_traits<E, matrix_norm_frobenius<E> >::expression_type expression_type;
5680 Возвращает expression_type (e ())
```

<a id="sym-1710897"></a>

## boost::numeric::ublas::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_expression.hpp, строка 5686 · function

```
BOOST_UBLAS_INLINE typename matrix_scalar_unary_traits<E,matrix_norm_inf<E>>::result_type boost::numeric::ublas::norm_inf(const matrix_expression<E> & e)
```

AST · строки 5686–5689

```
5687 Операция — typedef typename matrix_scalar_unary_traits<E, matrix_norm_inf<E> >::expression_type expression_type;
5688 Возвращает expression_type (e ())
```

<a id="sym-1710898"></a>

## boost::numeric::ublas::matrix_row::matrix_row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 54 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row::matrix_row(matrix_type & data,size_type i)
```

AST · строки 54–58

```
54 Инициализирует — : data_ (data), i_ (i)
55 Пустое тело функции.
```

<a id="sym-1710899"></a>

## boost::numeric::ublas::matrix_row::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 62 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_row::size() const
```

AST · строки 62–64

```
63 Возвращает data_.size2 ()
```

<a id="sym-1710900"></a>

## boost::numeric::ublas::matrix_row::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 66 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_row::index() const
```

AST · строки 66–68

```
67 Возвращает i_
```

<a id="sym-1710901"></a>

## boost::numeric::ublas::matrix_row::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 72 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_row::data() const
```

Границы Ctags · строки 72–74

```
73 Возвращает data_
```

<a id="sym-1710902"></a>

## boost::numeric::ublas::matrix_row::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 76 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_row::data()
```

Границы Ctags · строки 76–78

```
77 Возвращает data_
```

<a id="sym-1710903"></a>

## boost::numeric::ublas::matrix_row::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 83 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_row::operator () (size_type j) const
```

AST · строки 83–85

```
84 Возвращает data_ (i_, j)
```

<a id="sym-1710904"></a>

## boost::numeric::ublas::matrix_row::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 87 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row::operator () (size_type j)
```

AST · строки 87–89

```
88 Возвращает data_ (i_, j)
```

<a id="sym-1710905"></a>

## boost::numeric::ublas::matrix_row::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 92 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_row::operator [] (size_type j) const
```

AST · строки 92–94

```
93 Возвращает (*this) (j)
```

<a id="sym-1710906"></a>

## boost::numeric::ublas::matrix_row::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 96 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row::operator [] (size_type j)
```

AST · строки 96–98

```
97 Возвращает (*this) (j)
```

<a id="sym-1710907"></a>

## boost::numeric::ublas::matrix_row::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 101 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row::operator () (size_type j) const
```

AST · строки 101–103

```
102 Возвращает data_ (i_, j)
```

<a id="sym-1710908"></a>

## boost::numeric::ublas::matrix_row::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 106 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row::operator [] (size_type j) const
```

AST · строки 106–108

```
107 Возвращает (*this) (j)
```

<a id="sym-1710909"></a>

## boost::numeric::ublas::matrix_row::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 113 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::operator =(const matrix_row & mr)
```

Границы Ctags с фрагментами · строки 113–117

```
115 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (mr))
116 Возвращает *this
```

<a id="sym-1710910"></a>

## boost::numeric::ublas::matrix_row::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 119 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::assign_temporary(matrix_row & mr)
```

Границы Ctags · строки 119–123

```
121 Вызывает vector_assign<scalar_assign> (*this, mr)
122 Возвращает *this
```

<a id="sym-1710911"></a>

## boost::numeric::ublas::matrix_row::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 126 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 126–129

```
127 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (ae))
128 Возвращает *this
```

<a id="sym-1710912"></a>

## boost::numeric::ublas::matrix_row::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 132 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 132–135

```
133 Вызывает vector_assign<scalar_assign> (*this, ae)
134 Возвращает *this
```

<a id="sym-1710913"></a>

## boost::numeric::ublas::matrix_row::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 138 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 138–141

```
139 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this + ae))
140 Возвращает *this
```

<a id="sym-1710914"></a>

## boost::numeric::ublas::matrix_row::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 144 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 144–147

```
145 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
146 Возвращает *this
```

<a id="sym-1710915"></a>

## boost::numeric::ublas::matrix_row::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 150 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 150–153

```
151 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this - ae))
152 Возвращает *this
```

<a id="sym-1710916"></a>

## boost::numeric::ublas::matrix_row::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 156 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 156–159

```
157 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
158 Возвращает *this
```

<a id="sym-1710917"></a>

## boost::numeric::ublas::matrix_row::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 162 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::operator *=(const AT & at)
```

Границы Ctags · строки 162–165

```
163 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
164 Возвращает *this
```

<a id="sym-1710918"></a>

## boost::numeric::ublas::matrix_row::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 168 · function

```
BOOST_UBLAS_INLINE matrix_row & boost::numeric::ublas::matrix_row::operator /=(const AT & at)
```

Границы Ctags · строки 168–171

```
169 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
170 Возвращает *this
```

<a id="sym-1710919"></a>

## boost::numeric::ublas::matrix_row::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 175 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_row::same_closure(const matrix_row & mr) const
```

AST · строки 175–177

```
176 Возвращает (*this).data_.same_closure (mr.data_)
```

<a id="sym-1710920"></a>

## boost::numeric::ublas::matrix_row::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 181 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_row::operator ==(const matrix_row & mr) const
```

AST · строки 181–183

```
182 Возвращает (*this).data_ == mr.data_ && index () == mr.index ()
```

<a id="sym-1710921"></a>

## boost::numeric::ublas::matrix_row::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 187 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_row::swap(matrix_row mr)
```

AST · строки 187–194

```
188 Если (this != &mr)
189   Вызывает BOOST_UBLAS_CHECK (size () == mr.size (), bad_size ())
192   Вызывает vector_swap<scalar_swap> (*this, mr)
```

<a id="sym-1710922"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 196 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_row mr1,matrix_row mr2)
```

AST · строки 196–198

```
197 Вызывает mr1.swap (mr2)
```

<a id="sym-1710923"></a>

## boost::numeric::ublas::matrix_row::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 220 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row::find(size_type j) const
```

AST · строки 220–227

```
221 Объявляет — const_subiterator_type it2 (data_.find2 (1, i_, j));
222 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
223   Возвращает const_iterator (*this, it2.index2 ())
224   Ветка препроцессора — #else
225     Возвращает const_iterator (*this, it2)
```

<a id="sym-1710924"></a>

## boost::numeric::ublas::matrix_row::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 229 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_row::find(size_type j)
```

AST · строки 229–236

```
230 Объявляет — subiterator_type it2 (data_.find2 (1, i_, j));
231 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
232   Возвращает iterator (*this, it2.index2 ())
233   Ветка препроцессора — #else
234     Возвращает iterator (*this, it2)
```

<a id="sym-1710925"></a>

## boost::numeric::ublas::matrix_row::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 251 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row::const_iterator::const_iterator()
```

AST · строки 251–252

```
251 Инициализирует — : container_const_reference<self_type> (), it_ ()
252 Пустое тело функции.
```

<a id="sym-1710926"></a>

## boost::numeric::ublas::matrix_row::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 254 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row::const_iterator::const_iterator(const self_type & mr,const const_subiterator_type & it)
```

AST · строки 254–255

```
254 Инициализирует — : container_const_reference<self_type> (mr), it_ (it)
255 Пустое тело функции.
```

<a id="sym-1710927"></a>

## boost::numeric::ublas::matrix_row::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 257 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 257–258

```
257 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
258 Пустое тело функции.
```

<a id="sym-1710928"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 262 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_row::const_iterator::operator ++()
```

Границы Ctags · строки 262–265

```
263 Операция — ++ it_
264 Возвращает *this
```

<a id="sym-1710929"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 267 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_row::const_iterator::operator --()
```

Границы Ctags · строки 267–270

```
268 Операция — -- it_
269 Возвращает *this
```

<a id="sym-1710930"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 272 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_row::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 272–275

```
273 Обновляет it_ операцией += с n
274 Возвращает *this
```

<a id="sym-1710931"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 277 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_row::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 277–280

```
278 Обновляет it_ операцией -= с n
279 Возвращает *this
```

<a id="sym-1710932"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 282 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_row::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 282–285

```
283 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
284 Возвращает it_ - it.it_
```

<a id="sym-1710933"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 289 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_row::const_iterator::operator *() const
```

AST · строки 289–292

```
290 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
291 Возвращает *it_
```

<a id="sym-1710934"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 294 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_row::const_iterator::operator [] (difference_type n) const
```

AST · строки 294–296

```
295 Возвращает *(*this + n)
```

<a id="sym-1710935"></a>

## boost::numeric::ublas::matrix_row::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 300 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_row::const_iterator::index() const
```

AST · строки 300–302

```
301 Возвращает it_.index2 ()
```

<a id="sym-1710936"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 306 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_row::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 306–310

```
307 Вызывает container_const_reference<self_type>::assign (&it ())
308 Записывает в it_ значение it.it_
309 Возвращает *this
```

<a id="sym-1710937"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 314 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_row::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 314–317

```
315 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
316 Возвращает it_ == it.it_
```

<a id="sym-1710938"></a>

## boost::numeric::ublas::matrix_row::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 319 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_row::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 319–322

```
320 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
321 Возвращает it_ < it.it_
```

<a id="sym-1710939"></a>

## boost::numeric::ublas::matrix_row::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 330 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row::begin() const
```

AST · строки 330–332

```
331 Возвращает find (0)
```

<a id="sym-1710940"></a>

## boost::numeric::ublas::matrix_row::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 334 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row::cbegin() const
```

AST · строки 334–336

```
335 Возвращает begin ()
```

<a id="sym-1710941"></a>

## boost::numeric::ublas::matrix_row::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 338 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row::end() const
```

AST · строки 338–340

```
339 Возвращает find (size ())
```

<a id="sym-1710942"></a>

## boost::numeric::ublas::matrix_row::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 342 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_row::cend() const
```

AST · строки 342–344

```
343 Возвращает end ()
```

<a id="sym-1710943"></a>

## boost::numeric::ublas::matrix_row::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 359 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row::iterator::iterator()
```

AST · строки 359–360

```
359 Инициализирует — : container_reference<self_type> (), it_ ()
360 Пустое тело функции.
```

<a id="sym-1710944"></a>

## boost::numeric::ublas::matrix_row::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 362 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_row::iterator::iterator(self_type & mr,const subiterator_type & it)
```

AST · строки 362–363

```
362 Инициализирует — : container_reference<self_type> (mr), it_ (it)
363 Пустое тело функции.
```

<a id="sym-1710945"></a>

## boost::numeric::ublas::matrix_row::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 367 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_row::iterator::operator ++()
```

Границы Ctags · строки 367–370

```
368 Операция — ++ it_
369 Возвращает *this
```

<a id="sym-1710946"></a>

## boost::numeric::ublas::matrix_row::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 372 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_row::iterator::operator --()
```

Границы Ctags · строки 372–375

```
373 Операция — -- it_
374 Возвращает *this
```

<a id="sym-1710947"></a>

## boost::numeric::ublas::matrix_row::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 377 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_row::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 377–380

```
378 Обновляет it_ операцией += с n
379 Возвращает *this
```

<a id="sym-1710948"></a>

## boost::numeric::ublas::matrix_row::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 382 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_row::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 382–385

```
383 Обновляет it_ операцией -= с n
384 Возвращает *this
```

<a id="sym-1710949"></a>

## boost::numeric::ublas::matrix_row::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 387 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_row::iterator::operator -(const iterator & it) const
```

AST · строки 387–390

```
388 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
389 Возвращает it_ - it.it_
```

<a id="sym-1710950"></a>

## boost::numeric::ublas::matrix_row::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 394 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row::iterator::operator *() const
```

AST · строки 394–397

```
395 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
396 Возвращает *it_
```

<a id="sym-1710951"></a>

## boost::numeric::ublas::matrix_row::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 399 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_row::iterator::operator [] (difference_type n) const
```

AST · строки 399–401

```
400 Возвращает *(*this + n)
```

<a id="sym-1710952"></a>

## boost::numeric::ublas::matrix_row::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 405 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_row::iterator::index() const
```

AST · строки 405–407

```
406 Возвращает it_.index2 ()
```

<a id="sym-1710953"></a>

## boost::numeric::ublas::matrix_row::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 411 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_row::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 411–415

```
412 Вызывает container_reference<self_type>::assign (&it ())
413 Записывает в it_ значение it.it_
414 Возвращает *this
```

<a id="sym-1710954"></a>

## boost::numeric::ublas::matrix_row::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 419 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_row::iterator::operator ==(const iterator & it) const
```

AST · строки 419–422

```
420 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
421 Возвращает it_ == it.it_
```

<a id="sym-1710955"></a>

## boost::numeric::ublas::matrix_row::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 424 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_row::iterator::operator <(const iterator & it) const
```

AST · строки 424–427

```
425 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
426 Возвращает it_ < it.it_
```

<a id="sym-1710956"></a>

## boost::numeric::ublas::matrix_row::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 437 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_row::begin()
```

AST · строки 437–439

```
438 Возвращает find (0)
```

<a id="sym-1710957"></a>

## boost::numeric::ublas::matrix_row::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 441 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_row::end()
```

AST · строки 441–443

```
442 Возвращает find (size ())
```

<a id="sym-1710958"></a>

## boost::numeric::ublas::matrix_row::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 450 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row::rbegin() const
```

AST · строки 450–452

```
451 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1710959"></a>

## boost::numeric::ublas::matrix_row::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 454 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row::crbegin() const
```

AST · строки 454–456

```
455 Возвращает rbegin ()
```

<a id="sym-1710960"></a>

## boost::numeric::ublas::matrix_row::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 458 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row::rend() const
```

AST · строки 458–460

```
459 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1710961"></a>

## boost::numeric::ublas::matrix_row::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 462 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_row::crend() const
```

AST · строки 462–464

```
463 Возвращает rend ()
```

<a id="sym-1710962"></a>

## boost::numeric::ublas::matrix_row::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 466 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_row::rbegin()
```

AST · строки 466–468

```
467 Возвращает reverse_iterator (end ())
```

<a id="sym-1710963"></a>

## boost::numeric::ublas::matrix_row::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 470 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_row::rend()
```

AST · строки 470–472

```
471 Возвращает reverse_iterator (begin ())
```

<a id="sym-1710964"></a>

## boost::numeric::ublas::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 482 · function

```
BOOST_UBLAS_INLINE matrix_row<M> boost::numeric::ublas::row(M & data,typename M::size_type i)
```

AST · строки 482–484

```
483 Возвращает matrix_row<M> (data, i)
```

<a id="sym-1710965"></a>

## boost::numeric::ublas::row

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 487 · function

```
BOOST_UBLAS_INLINE const matrix_row<const M> boost::numeric::ublas::row(const M & data,typename M::size_type i)
```

AST · строки 487–489

```
488 Возвращает matrix_row<const M> (data, i)
```

<a id="sym-1710966"></a>

## boost::numeric::ublas::matrix_column::matrix_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 527 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column::matrix_column(matrix_type & data,size_type j)
```

AST · строки 527–531

```
527 Инициализирует — : data_ (data), j_ (j)
528 Пустое тело функции.
```

<a id="sym-1710967"></a>

## boost::numeric::ublas::matrix_column::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 535 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_column::size() const
```

AST · строки 535–537

```
536 Возвращает data_.size1 ()
```

<a id="sym-1710968"></a>

## boost::numeric::ublas::matrix_column::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 539 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_column::index() const
```

AST · строки 539–541

```
540 Возвращает j_
```

<a id="sym-1710969"></a>

## boost::numeric::ublas::matrix_column::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 545 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_column::data() const
```

Границы Ctags · строки 545–547

```
546 Возвращает data_
```

<a id="sym-1710970"></a>

## boost::numeric::ublas::matrix_column::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 549 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_column::data()
```

Границы Ctags · строки 549–551

```
550 Возвращает data_
```

<a id="sym-1710971"></a>

## boost::numeric::ublas::matrix_column::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 556 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_column::operator () (size_type i) const
```

AST · строки 556–558

```
557 Возвращает data_ (i, j_)
```

<a id="sym-1710972"></a>

## boost::numeric::ublas::matrix_column::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 560 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column::operator () (size_type i)
```

AST · строки 560–562

```
561 Возвращает data_ (i, j_)
```

<a id="sym-1710973"></a>

## boost::numeric::ublas::matrix_column::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 565 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_column::operator [] (size_type i) const
```

AST · строки 565–567

```
566 Возвращает (*this) (i)
```

<a id="sym-1710974"></a>

## boost::numeric::ublas::matrix_column::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 569 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column::operator [] (size_type i)
```

AST · строки 569–571

```
570 Возвращает (*this) (i)
```

<a id="sym-1710975"></a>

## boost::numeric::ublas::matrix_column::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 574 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column::operator () (size_type i) const
```

AST · строки 574–576

```
575 Возвращает data_ (i, j_)
```

<a id="sym-1710976"></a>

## boost::numeric::ublas::matrix_column::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 579 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column::operator [] (size_type i) const
```

AST · строки 579–581

```
580 Возвращает (*this) (i)
```

<a id="sym-1710977"></a>

## boost::numeric::ublas::matrix_column::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 586 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::operator =(const matrix_column & mc)
```

Границы Ctags с фрагментами · строки 586–590

```
588 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (mc))
589 Возвращает *this
```

<a id="sym-1710978"></a>

## boost::numeric::ublas::matrix_column::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 592 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::assign_temporary(matrix_column & mc)
```

Границы Ctags · строки 592–596

```
594 Вызывает vector_assign<scalar_assign> (*this, mc)
595 Возвращает *this
```

<a id="sym-1710979"></a>

## boost::numeric::ublas::matrix_column::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 599 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 599–602

```
600 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (ae))
601 Возвращает *this
```

<a id="sym-1710980"></a>

## boost::numeric::ublas::matrix_column::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 605 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 605–608

```
606 Вызывает vector_assign<scalar_assign> (*this, ae)
607 Возвращает *this
```

<a id="sym-1710981"></a>

## boost::numeric::ublas::matrix_column::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 611 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 611–614

```
612 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this + ae))
613 Возвращает *this
```

<a id="sym-1710982"></a>

## boost::numeric::ublas::matrix_column::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 617 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 617–620

```
618 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
619 Возвращает *this
```

<a id="sym-1710983"></a>

## boost::numeric::ublas::matrix_column::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 623 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 623–626

```
624 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this - ae))
625 Возвращает *this
```

<a id="sym-1710984"></a>

## boost::numeric::ublas::matrix_column::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 629 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 629–632

```
630 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
631 Возвращает *this
```

<a id="sym-1710985"></a>

## boost::numeric::ublas::matrix_column::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 635 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::operator *=(const AT & at)
```

Границы Ctags · строки 635–638

```
636 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
637 Возвращает *this
```

<a id="sym-1710986"></a>

## boost::numeric::ublas::matrix_column::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 641 · function

```
BOOST_UBLAS_INLINE matrix_column & boost::numeric::ublas::matrix_column::operator /=(const AT & at)
```

Границы Ctags · строки 641–644

```
642 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
643 Возвращает *this
```

<a id="sym-1710987"></a>

## boost::numeric::ublas::matrix_column::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 648 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_column::same_closure(const matrix_column & mc) const
```

AST · строки 648–650

```
649 Возвращает (*this).data_.same_closure (mc.data_)
```

<a id="sym-1710988"></a>

## boost::numeric::ublas::matrix_column::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 654 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_column::operator ==(const matrix_column & mc) const
```

AST · строки 654–656

```
655 Возвращает (*this).data_ == mc.data_ && index () == mc.index ()
```

<a id="sym-1710989"></a>

## boost::numeric::ublas::matrix_column::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 660 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_column::swap(matrix_column mc)
```

AST · строки 660–667

```
661 Если (this != &mc)
662   Вызывает BOOST_UBLAS_CHECK (size () == mc.size (), bad_size ())
665   Вызывает vector_swap<scalar_swap> (*this, mc)
```

<a id="sym-1710990"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 669 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_column mc1,matrix_column mc2)
```

AST · строки 669–671

```
670 Вызывает mc1.swap (mc2)
```

<a id="sym-1710991"></a>

## boost::numeric::ublas::matrix_column::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 693 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column::find(size_type i) const
```

AST · строки 693–700

```
694 Объявляет — const_subiterator_type it1 (data_.find1 (1, i, j_));
695 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
696   Возвращает const_iterator (*this, it1.index1 ())
697   Ветка препроцессора — #else
698     Возвращает const_iterator (*this, it1)
```

<a id="sym-1710992"></a>

## boost::numeric::ublas::matrix_column::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 702 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_column::find(size_type i)
```

AST · строки 702–709

```
703 Объявляет — subiterator_type it1 (data_.find1 (1, i, j_));
704 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
705   Возвращает iterator (*this, it1.index1 ())
706   Ветка препроцессора — #else
707     Возвращает iterator (*this, it1)
```

<a id="sym-1710993"></a>

## boost::numeric::ublas::matrix_column::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 724 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column::const_iterator::const_iterator()
```

AST · строки 724–725

```
724 Инициализирует — : container_const_reference<self_type> (), it_ ()
725 Пустое тело функции.
```

<a id="sym-1710994"></a>

## boost::numeric::ublas::matrix_column::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 727 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column::const_iterator::const_iterator(const self_type & mc,const const_subiterator_type & it)
```

AST · строки 727–728

```
727 Инициализирует — : container_const_reference<self_type> (mc), it_ (it)
728 Пустое тело функции.
```

<a id="sym-1710995"></a>

## boost::numeric::ublas::matrix_column::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 730 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 730–731

```
730 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it_ (it.it_)
731 Пустое тело функции.
```

<a id="sym-1710996"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 735 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_column::const_iterator::operator ++()
```

Границы Ctags · строки 735–738

```
736 Операция — ++ it_
737 Возвращает *this
```

<a id="sym-1710997"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 740 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_column::const_iterator::operator --()
```

Границы Ctags · строки 740–743

```
741 Операция — -- it_
742 Возвращает *this
```

<a id="sym-1710998"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 745 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_column::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 745–748

```
746 Обновляет it_ операцией += с n
747 Возвращает *this
```

<a id="sym-1710999"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 750 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_column::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 750–753

```
751 Обновляет it_ операцией -= с n
752 Возвращает *this
```

<a id="sym-1711000"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 755 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_column::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 755–758

```
756 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
757 Возвращает it_ - it.it_
```

