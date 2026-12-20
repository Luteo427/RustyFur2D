# Записи 1711001–1712000

[По модулям](README.md) · [Предыдущий том](symbols-1711.md) · [Следующий том](symbols-1713.md)

<a id="sym-1711001"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 762 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_column::const_iterator::operator *() const
```

AST · строки 762–765

```
763 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
764 Возвращает *it_
```

<a id="sym-1711002"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 767 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_column::const_iterator::operator [] (difference_type n) const
```

AST · строки 767–769

```
768 Возвращает *(*this + n)
```

<a id="sym-1711003"></a>

## boost::numeric::ublas::matrix_column::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 773 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_column::const_iterator::index() const
```

AST · строки 773–775

```
774 Возвращает it_.index1 ()
```

<a id="sym-1711004"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 779 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_column::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 779–783

```
780 Вызывает container_const_reference<self_type>::assign (&it ())
781 Записывает в it_ значение it.it_
782 Возвращает *this
```

<a id="sym-1711005"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 787 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_column::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 787–790

```
788 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
789 Возвращает it_ == it.it_
```

<a id="sym-1711006"></a>

## boost::numeric::ublas::matrix_column::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 792 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_column::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 792–795

```
793 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
794 Возвращает it_ < it.it_
```

<a id="sym-1711007"></a>

## boost::numeric::ublas::matrix_column::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 803 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column::begin() const
```

AST · строки 803–805

```
804 Возвращает find (0)
```

<a id="sym-1711008"></a>

## boost::numeric::ublas::matrix_column::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 807 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column::cbegin() const
```

AST · строки 807–809

```
808 Возвращает begin ()
```

<a id="sym-1711009"></a>

## boost::numeric::ublas::matrix_column::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 811 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column::end() const
```

AST · строки 811–813

```
812 Возвращает find (size ())
```

<a id="sym-1711010"></a>

## boost::numeric::ublas::matrix_column::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 815 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_column::cend() const
```

AST · строки 815–817

```
816 Возвращает end ()
```

<a id="sym-1711011"></a>

## boost::numeric::ublas::matrix_column::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 832 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column::iterator::iterator()
```

AST · строки 832–833

```
832 Инициализирует — : container_reference<self_type> (), it_ ()
833 Пустое тело функции.
```

<a id="sym-1711012"></a>

## boost::numeric::ublas::matrix_column::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 835 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_column::iterator::iterator(self_type & mc,const subiterator_type & it)
```

AST · строки 835–836

```
835 Инициализирует — : container_reference<self_type> (mc), it_ (it)
836 Пустое тело функции.
```

<a id="sym-1711013"></a>

## boost::numeric::ublas::matrix_column::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 840 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_column::iterator::operator ++()
```

Границы Ctags · строки 840–843

```
841 Операция — ++ it_
842 Возвращает *this
```

<a id="sym-1711014"></a>

## boost::numeric::ublas::matrix_column::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 845 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_column::iterator::operator --()
```

Границы Ctags · строки 845–848

```
846 Операция — -- it_
847 Возвращает *this
```

<a id="sym-1711015"></a>

## boost::numeric::ublas::matrix_column::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 850 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_column::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 850–853

```
851 Обновляет it_ операцией += с n
852 Возвращает *this
```

<a id="sym-1711016"></a>

## boost::numeric::ublas::matrix_column::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 855 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_column::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 855–858

```
856 Обновляет it_ операцией -= с n
857 Возвращает *this
```

<a id="sym-1711017"></a>

## boost::numeric::ublas::matrix_column::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 860 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_column::iterator::operator -(const iterator & it) const
```

AST · строки 860–863

```
861 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
862 Возвращает it_ - it.it_
```

<a id="sym-1711018"></a>

## boost::numeric::ublas::matrix_column::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 867 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column::iterator::operator *() const
```

AST · строки 867–870

```
868 Вызывает BOOST_UBLAS_CHECK (index () < (*this) ().size (), bad_index ())
869 Возвращает *it_
```

<a id="sym-1711019"></a>

## boost::numeric::ublas::matrix_column::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 872 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_column::iterator::operator [] (difference_type n) const
```

AST · строки 872–874

```
873 Возвращает *(*this + n)
```

<a id="sym-1711020"></a>

## boost::numeric::ublas::matrix_column::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 878 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_column::iterator::index() const
```

AST · строки 878–880

```
879 Возвращает it_.index1 ()
```

<a id="sym-1711021"></a>

## boost::numeric::ublas::matrix_column::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 884 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_column::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 884–888

```
885 Вызывает container_reference<self_type>::assign (&it ())
886 Записывает в it_ значение it.it_
887 Возвращает *this
```

<a id="sym-1711022"></a>

## boost::numeric::ublas::matrix_column::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 892 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_column::iterator::operator ==(const iterator & it) const
```

AST · строки 892–895

```
893 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
894 Возвращает it_ == it.it_
```

<a id="sym-1711023"></a>

## boost::numeric::ublas::matrix_column::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 897 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_column::iterator::operator <(const iterator & it) const
```

AST · строки 897–900

```
898 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
899 Возвращает it_ < it.it_
```

<a id="sym-1711024"></a>

## boost::numeric::ublas::matrix_column::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 910 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_column::begin()
```

AST · строки 910–912

```
911 Возвращает find (0)
```

<a id="sym-1711025"></a>

## boost::numeric::ublas::matrix_column::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 914 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_column::end()
```

AST · строки 914–916

```
915 Возвращает find (size ())
```

<a id="sym-1711026"></a>

## boost::numeric::ublas::matrix_column::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 923 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column::rbegin() const
```

AST · строки 923–925

```
924 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1711027"></a>

## boost::numeric::ublas::matrix_column::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 927 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column::crbegin() const
```

AST · строки 927–929

```
928 Возвращает rbegin ()
```

<a id="sym-1711028"></a>

## boost::numeric::ublas::matrix_column::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 931 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column::rend() const
```

AST · строки 931–933

```
932 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1711029"></a>

## boost::numeric::ublas::matrix_column::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 935 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_column::crend() const
```

AST · строки 935–937

```
936 Возвращает rend ()
```

<a id="sym-1711030"></a>

## boost::numeric::ublas::matrix_column::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 938 · function

```
reverse_iterator boost::numeric::ublas::matrix_column::rbegin()
```

AST · строки 938–940

```
939 Возвращает reverse_iterator (end ())
```

<a id="sym-1711031"></a>

## boost::numeric::ublas::matrix_column::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 942 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_column::rend()
```

AST · строки 942–944

```
943 Возвращает reverse_iterator (begin ())
```

<a id="sym-1711032"></a>

## boost::numeric::ublas::column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 954 · function

```
BOOST_UBLAS_INLINE matrix_column<M> boost::numeric::ublas::column(M & data,typename M::size_type j)
```

AST · строки 954–956

```
955 Возвращает matrix_column<M> (data, j)
```

<a id="sym-1711033"></a>

## boost::numeric::ublas::column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 959 · function

```
BOOST_UBLAS_INLINE const matrix_column<const M> boost::numeric::ublas::column(const M & data,typename M::size_type j)
```

AST · строки 959–961

```
960 Возвращает matrix_column<const M> (data, j)
```

<a id="sym-1711034"></a>

## boost::numeric::ublas::matrix_vector_range::matrix_vector_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1000 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_range::matrix_vector_range(matrix_type & data,const range_type & r1,const range_type & r2)
```

AST · строки 1000–1008

```
1000 Инициализирует — : data_ (data), r1_ (r1.preprocess (data.size1 ())), r2_ (r2.preprocess (data.size2 ()))
1001 Пустое тело функции.
```

<a id="sym-1711035"></a>

## boost::numeric::ublas::matrix_vector_range::start1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1012 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_range::start1() const
```

AST · строки 1012–1014

```
1013 Возвращает r1_.start ()
```

<a id="sym-1711036"></a>

## boost::numeric::ublas::matrix_vector_range::start2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1016 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_range::start2() const
```

AST · строки 1016–1018

```
1017 Возвращает r2_.start ()
```

<a id="sym-1711037"></a>

## boost::numeric::ublas::matrix_vector_range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1020 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_range::size() const
```

AST · строки 1020–1022

```
1021 Возвращает BOOST_UBLAS_SAME (r1_.size (), r2_.size ())
```

<a id="sym-1711038"></a>

## boost::numeric::ublas::matrix_vector_range::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1026 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_vector_range::data() const
```

Границы Ctags · строки 1026–1028

```
1027 Возвращает data_
```

<a id="sym-1711039"></a>

## boost::numeric::ublas::matrix_vector_range::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1030 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_vector_range::data()
```

Границы Ctags · строки 1030–1032

```
1031 Возвращает data_
```

<a id="sym-1711040"></a>

## boost::numeric::ublas::matrix_vector_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1037 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_range::operator () (size_type i) const
```

AST · строки 1037–1039

```
1038 Возвращает data_ (r1_ (i), r2_ (i))
```

<a id="sym-1711041"></a>

## boost::numeric::ublas::matrix_vector_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1041 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_range::operator () (size_type i)
```

AST · строки 1041–1043

```
1042 Возвращает data_ (r1_ (i), r2_ (i))
```

<a id="sym-1711042"></a>

## boost::numeric::ublas::matrix_vector_range::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1046 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_range::operator [] (size_type i) const
```

AST · строки 1046–1048

```
1047 Возвращает (*this) (i)
```

<a id="sym-1711043"></a>

## boost::numeric::ublas::matrix_vector_range::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1050 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_range::operator [] (size_type i)
```

AST · строки 1050–1052

```
1051 Возвращает (*this) (i)
```

<a id="sym-1711044"></a>

## boost::numeric::ublas::matrix_vector_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1055 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_range::operator () (size_type i) const
```

AST · строки 1055–1057

```
1056 Возвращает data_ (r1_ (i), r2_ (i))
```

<a id="sym-1711045"></a>

## boost::numeric::ublas::matrix_vector_range::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1060 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_range::operator [] (size_type i) const
```

AST · строки 1060–1062

```
1061 Возвращает (*this) (i)
```

<a id="sym-1711046"></a>

## boost::numeric::ublas::matrix_vector_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1067 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::operator =(const matrix_vector_range & mvr)
```

Границы Ctags с фрагментами · строки 1067–1071

```
1069 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (mvr))
1070 Возвращает *this
```

<a id="sym-1711047"></a>

## boost::numeric::ublas::matrix_vector_range::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1073 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::assign_temporary(matrix_vector_range & mvr)
```

Границы Ctags · строки 1073–1077

```
1075 Вызывает vector_assign<scalar_assign> (*this, mvr)
1076 Возвращает *this
```

<a id="sym-1711048"></a>

## boost::numeric::ublas::matrix_vector_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1080 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1080–1083

```
1081 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (ae))
1082 Возвращает *this
```

<a id="sym-1711049"></a>

## boost::numeric::ublas::matrix_vector_range::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1086 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1086–1089

```
1087 Вызывает vector_assign<scalar_assign> (*this, ae)
1088 Возвращает *this
```

<a id="sym-1711050"></a>

## boost::numeric::ublas::matrix_vector_range::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1092 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1092–1095

```
1093 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this + ae))
1094 Возвращает *this
```

<a id="sym-1711051"></a>

## boost::numeric::ublas::matrix_vector_range::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1098 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1098–1101

```
1099 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
1100 Возвращает *this
```

<a id="sym-1711052"></a>

## boost::numeric::ublas::matrix_vector_range::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1104 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1104–1107

```
1105 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this - ae))
1106 Возвращает *this
```

<a id="sym-1711053"></a>

## boost::numeric::ublas::matrix_vector_range::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1110 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1110–1113

```
1111 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
1112 Возвращает *this
```

<a id="sym-1711054"></a>

## boost::numeric::ublas::matrix_vector_range::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1116 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::operator *=(const AT & at)
```

Границы Ctags · строки 1116–1119

```
1117 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
1118 Возвращает *this
```

<a id="sym-1711055"></a>

## boost::numeric::ublas::matrix_vector_range::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1122 · function

```
BOOST_UBLAS_INLINE matrix_vector_range & boost::numeric::ublas::matrix_vector_range::operator /=(const AT & at)
```

Границы Ctags · строки 1122–1125

```
1123 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
1124 Возвращает *this
```

<a id="sym-1711056"></a>

## boost::numeric::ublas::matrix_vector_range::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1129 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_range::same_closure(const matrix_vector_range & mvr) const
```

AST · строки 1129–1131

```
1130 Возвращает (*this).data_.same_closure (mvr.data_)
```

<a id="sym-1711057"></a>

## boost::numeric::ublas::matrix_vector_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1135 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_range::operator ==(const matrix_vector_range & mvr) const
```

AST · строки 1135–1137

```
1136 Возвращает (*this).data_ == mvr.data_ && r1_ == mvr.r1_ && r2_ == mvr.r2_
```

<a id="sym-1711058"></a>

## boost::numeric::ublas::matrix_vector_range::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1141 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_vector_range::swap(matrix_vector_range mvr)
```

AST · строки 1141–1148

```
1142 Если (this != &mvr)
1143   Вызывает BOOST_UBLAS_CHECK (size () == mvr.size (), bad_size ())
1146   Вызывает vector_swap<scalar_swap> (*this, mvr)
```

<a id="sym-1711059"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1150 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_vector_range mvr1,matrix_vector_range mvr2)
```

AST · строки 1150–1152

```
1151 Вызывает mvr1.swap (mvr2)
```

<a id="sym-1711060"></a>

## boost::numeric::ublas::matrix_vector_range::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1168 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_range::find(size_type i) const
```

AST · строки 1168–1170

```
1169 Возвращает const_iterator (*this, r1_.begin () + i, r2_.begin () + i)
```

<a id="sym-1711061"></a>

## boost::numeric::ublas::matrix_vector_range::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1172 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_range::find(size_type i)
```

AST · строки 1172–1174

```
1173 Возвращает iterator (*this, r1_.begin () + i, r2_.begin () + i)
```

<a id="sym-1711062"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1192 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_range::const_iterator::const_iterator()
```

AST · строки 1192–1193

```
1192 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
1193 Пустое тело функции.
```

<a id="sym-1711063"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1195 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_range::const_iterator::const_iterator(const self_type & mvr,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 1195–1196

```
1195 Инициализирует — : container_const_reference<self_type> (mvr), it1_ (it1), it2_ (it2)
1196 Пустое тело функции.
```

<a id="sym-1711064"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1198 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_range::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 1198–1199

```
1198 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
1199 Пустое тело функции.
```

<a id="sym-1711065"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1203 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_range::const_iterator::operator ++()
```

Границы Ctags · строки 1203–1207

```
1204 Операция — ++ it1_
1205 Операция — ++ it2_
1206 Возвращает *this
```

<a id="sym-1711066"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1209 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_range::const_iterator::operator --()
```

Границы Ctags · строки 1209–1213

```
1210 Операция — -- it1_
1211 Операция — -- it2_
1212 Возвращает *this
```

<a id="sym-1711067"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1215 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_range::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1215–1219

```
1216 Обновляет it1_ операцией += с n
1217 Обновляет it2_ операцией += с n
1218 Возвращает *this
```

<a id="sym-1711068"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1221 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_range::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1221–1225

```
1222 Обновляет it1_ операцией -= с n
1223 Обновляет it2_ операцией -= с n
1224 Возвращает *this
```

<a id="sym-1711069"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1227 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_range::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 1227–1230

```
1228 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1229 Возвращает BOOST_UBLAS_SAME (it1_ - it.it1_, it2_ - it.it2_)
```

<a id="sym-1711070"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1234 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_range::const_iterator::operator *() const
```

AST · строки 1234–1237

```
1236 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711071"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1239 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_range::const_iterator::operator [] (difference_type n) const
```

AST · строки 1239–1241

```
1240 Возвращает *(*this + n)
```

<a id="sym-1711072"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1245 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_range::const_iterator::index() const
```

AST · строки 1245–1247

```
1246 Возвращает BOOST_UBLAS_SAME (it1_.index (), it2_.index ())
```

<a id="sym-1711073"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1251 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_range::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1251–1256

```
1252 Вызывает container_const_reference<self_type>::assign (&it ())
1253 Записывает в it1_ значение it.it1_
1254 Записывает в it2_ значение it.it2_
1255 Возвращает *this
```

<a id="sym-1711074"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1260 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_range::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1260–1263

```
1261 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1262 Возвращает it1_ == it.it1_ && it2_ == it.it2_
```

<a id="sym-1711075"></a>

## boost::numeric::ublas::matrix_vector_range::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1265 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_range::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 1265–1268

```
1266 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1267 Возвращает it1_ < it.it1_ && it2_ < it.it2_
```

<a id="sym-1711076"></a>

## boost::numeric::ublas::matrix_vector_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1276 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_range::begin() const
```

AST · строки 1276–1278

```
1277 Возвращает find (0)
```

<a id="sym-1711077"></a>

## boost::numeric::ublas::matrix_vector_range::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1280 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_range::cbegin() const
```

AST · строки 1280–1282

```
1281 Возвращает begin ()
```

<a id="sym-1711078"></a>

## boost::numeric::ublas::matrix_vector_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1284 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_range::end() const
```

AST · строки 1284–1286

```
1285 Возвращает find (size ())
```

<a id="sym-1711079"></a>

## boost::numeric::ublas::matrix_vector_range::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1288 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_range::cend() const
```

AST · строки 1288–1290

```
1289 Возвращает end ()
```

<a id="sym-1711080"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1308 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_range::iterator::iterator()
```

AST · строки 1308–1309

```
1308 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
1309 Пустое тело функции.
```

<a id="sym-1711081"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1311 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_range::iterator::iterator(self_type & mvr,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 1311–1312

```
1311 Инициализирует — : container_reference<self_type> (mvr), it1_ (it1), it2_ (it2)
1312 Пустое тело функции.
```

<a id="sym-1711082"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1316 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_range::iterator::operator ++()
```

Границы Ctags · строки 1316–1320

```
1317 Операция — ++ it1_
1318 Операция — ++ it2_
1319 Возвращает *this
```

<a id="sym-1711083"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1322 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_range::iterator::operator --()
```

Границы Ctags · строки 1322–1326

```
1323 Операция — -- it1_
1324 Операция — -- it2_
1325 Возвращает *this
```

<a id="sym-1711084"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1328 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_range::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1328–1332

```
1329 Обновляет it1_ операцией += с n
1330 Обновляет it2_ операцией += с n
1331 Возвращает *this
```

<a id="sym-1711085"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1334 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_range::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1334–1338

```
1335 Обновляет it1_ операцией -= с n
1336 Обновляет it2_ операцией -= с n
1337 Возвращает *this
```

<a id="sym-1711086"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1340 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_range::iterator::operator -(const iterator & it) const
```

AST · строки 1340–1343

```
1341 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1342 Возвращает BOOST_UBLAS_SAME (it1_ - it.it1_, it2_ - it.it2_)
```

<a id="sym-1711087"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1347 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_range::iterator::operator *() const
```

AST · строки 1347–1350

```
1349 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711088"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1352 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_range::iterator::operator [] (difference_type n) const
```

AST · строки 1352–1354

```
1353 Возвращает *(*this + n)
```

<a id="sym-1711089"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1358 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_range::iterator::index() const
```

AST · строки 1358–1360

```
1359 Возвращает BOOST_UBLAS_SAME (it1_.index (), it2_.index ())
```

<a id="sym-1711090"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1364 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_range::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 1364–1369

```
1365 Вызывает container_reference<self_type>::assign (&it ())
1366 Записывает в it1_ значение it.it1_
1367 Записывает в it2_ значение it.it2_
1368 Возвращает *this
```

<a id="sym-1711091"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1373 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_range::iterator::operator ==(const iterator & it) const
```

AST · строки 1373–1376

```
1374 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1375 Возвращает it1_ == it.it1_ && it2_ == it.it2_
```

<a id="sym-1711092"></a>

## boost::numeric::ublas::matrix_vector_range::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1378 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_range::iterator::operator <(const iterator & it) const
```

AST · строки 1378–1381

```
1379 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1380 Возвращает it1_ < it.it1_ && it2_ < it.it2_
```

<a id="sym-1711093"></a>

## boost::numeric::ublas::matrix_vector_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1391 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_range::begin()
```

AST · строки 1391–1393

```
1392 Возвращает find (0)
```

<a id="sym-1711094"></a>

## boost::numeric::ublas::matrix_vector_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1395 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_range::end()
```

AST · строки 1395–1397

```
1396 Возвращает find (size ())
```

<a id="sym-1711095"></a>

## boost::numeric::ublas::matrix_vector_range::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1404 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_range::rbegin() const
```

AST · строки 1404–1406

```
1405 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1711096"></a>

## boost::numeric::ublas::matrix_vector_range::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1408 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_range::crbegin() const
```

AST · строки 1408–1410

```
1409 Возвращает rbegin ()
```

<a id="sym-1711097"></a>

## boost::numeric::ublas::matrix_vector_range::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1412 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_range::rend() const
```

AST · строки 1412–1414

```
1413 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1711098"></a>

## boost::numeric::ublas::matrix_vector_range::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1416 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_range::crend() const
```

AST · строки 1416–1418

```
1417 Возвращает rend ()
```

<a id="sym-1711099"></a>

## boost::numeric::ublas::matrix_vector_range::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1420 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_vector_range::rbegin()
```

AST · строки 1420–1422

```
1421 Возвращает reverse_iterator (end ())
```

<a id="sym-1711100"></a>

## boost::numeric::ublas::matrix_vector_range::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1424 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_vector_range::rend()
```

AST · строки 1424–1426

```
1425 Возвращает reverse_iterator (begin ())
```

<a id="sym-1711101"></a>

## boost::numeric::ublas::matrix_vector_slice::matrix_vector_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1472 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_slice::matrix_vector_slice(matrix_type & data,const slice_type & s1,const slice_type & s2)
```

AST · строки 1472–1479

```
1472 Инициализирует — : data_ (data), s1_ (s1.preprocess (data.size1 ())), s2_ (s2.preprocess (data.size2 ()))
1473 Пустое тело функции.
```

<a id="sym-1711102"></a>

## boost::numeric::ublas::matrix_vector_slice::start1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1483 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_slice::start1() const
```

AST · строки 1483–1485

```
1484 Возвращает s1_.start ()
```

<a id="sym-1711103"></a>

## boost::numeric::ublas::matrix_vector_slice::start2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1487 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_slice::start2() const
```

AST · строки 1487–1489

```
1488 Возвращает s2_.start ()
```

<a id="sym-1711104"></a>

## boost::numeric::ublas::matrix_vector_slice::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1491 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_slice::stride1() const
```

AST · строки 1491–1493

```
1492 Возвращает s1_.stride ()
```

<a id="sym-1711105"></a>

## boost::numeric::ublas::matrix_vector_slice::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1495 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_slice::stride2() const
```

AST · строки 1495–1497

```
1496 Возвращает s2_.stride ()
```

<a id="sym-1711106"></a>

## boost::numeric::ublas::matrix_vector_slice::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1499 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_slice::size() const
```

AST · строки 1499–1501

```
1500 Возвращает BOOST_UBLAS_SAME (s1_.size (), s2_.size ())
```

<a id="sym-1711107"></a>

## boost::numeric::ublas::matrix_vector_slice::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1505 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_vector_slice::data() const
```

Границы Ctags · строки 1505–1507

```
1506 Возвращает data_
```

<a id="sym-1711108"></a>

## boost::numeric::ublas::matrix_vector_slice::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1509 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_vector_slice::data()
```

Границы Ctags · строки 1509–1511

```
1510 Возвращает data_
```

<a id="sym-1711109"></a>

## boost::numeric::ublas::matrix_vector_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1516 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_slice::operator () (size_type i) const
```

AST · строки 1516–1518

```
1517 Возвращает data_ (s1_ (i), s2_ (i))
```

<a id="sym-1711110"></a>

## boost::numeric::ublas::matrix_vector_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1520 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_slice::operator () (size_type i)
```

AST · строки 1520–1522

```
1521 Возвращает data_ (s1_ (i), s2_ (i))
```

<a id="sym-1711111"></a>

## boost::numeric::ublas::matrix_vector_slice::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1525 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_slice::operator [] (size_type i) const
```

AST · строки 1525–1527

```
1526 Возвращает (*this) (i)
```

<a id="sym-1711112"></a>

## boost::numeric::ublas::matrix_vector_slice::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1529 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_slice::operator [] (size_type i)
```

AST · строки 1529–1531

```
1530 Возвращает (*this) (i)
```

<a id="sym-1711113"></a>

## boost::numeric::ublas::matrix_vector_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1534 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_slice::operator () (size_type i) const
```

AST · строки 1534–1536

```
1535 Возвращает data_ (s1_ (i), s2_ (i))
```

<a id="sym-1711114"></a>

## boost::numeric::ublas::matrix_vector_slice::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1539 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_slice::operator [] (size_type i) const
```

AST · строки 1539–1541

```
1540 Возвращает (*this) (i)
```

<a id="sym-1711115"></a>

## boost::numeric::ublas::matrix_vector_slice::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1546 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::operator =(const matrix_vector_slice & mvs)
```

Границы Ctags с фрагментами · строки 1546–1550

```
1548 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (mvs))
1549 Возвращает *this
```

<a id="sym-1711116"></a>

## boost::numeric::ublas::matrix_vector_slice::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1552 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::assign_temporary(matrix_vector_slice & mvs)
```

Границы Ctags · строки 1552–1556

```
1554 Вызывает vector_assign<scalar_assign> (*this, mvs)
1555 Возвращает *this
```

<a id="sym-1711117"></a>

## boost::numeric::ublas::matrix_vector_slice::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1559 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1559–1562

```
1560 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (ae))
1561 Возвращает *this
```

<a id="sym-1711118"></a>

## boost::numeric::ublas::matrix_vector_slice::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1565 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1565–1568

```
1566 Вызывает vector_assign<scalar_assign> (*this, ae)
1567 Возвращает *this
```

<a id="sym-1711119"></a>

## boost::numeric::ublas::matrix_vector_slice::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1571 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1571–1574

```
1572 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this + ae))
1573 Возвращает *this
```

<a id="sym-1711120"></a>

## boost::numeric::ublas::matrix_vector_slice::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1577 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1577–1580

```
1578 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
1579 Возвращает *this
```

<a id="sym-1711121"></a>

## boost::numeric::ublas::matrix_vector_slice::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1583 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 1583–1586

```
1584 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this - ae))
1585 Возвращает *this
```

<a id="sym-1711122"></a>

## boost::numeric::ublas::matrix_vector_slice::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1589 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 1589–1592

```
1590 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
1591 Возвращает *this
```

<a id="sym-1711123"></a>

## boost::numeric::ublas::matrix_vector_slice::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1595 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::operator *=(const AT & at)
```

Границы Ctags · строки 1595–1598

```
1596 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
1597 Возвращает *this
```

<a id="sym-1711124"></a>

## boost::numeric::ublas::matrix_vector_slice::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1601 · function

```
BOOST_UBLAS_INLINE matrix_vector_slice & boost::numeric::ublas::matrix_vector_slice::operator /=(const AT & at)
```

Границы Ctags · строки 1601–1604

```
1602 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
1603 Возвращает *this
```

<a id="sym-1711125"></a>

## boost::numeric::ublas::matrix_vector_slice::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1608 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_slice::same_closure(const matrix_vector_slice & mvs) const
```

AST · строки 1608–1610

```
1609 Возвращает (*this).data_.same_closure (mvs.data_)
```

<a id="sym-1711126"></a>

## boost::numeric::ublas::matrix_vector_slice::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1614 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_slice::operator ==(const matrix_vector_slice & mvs) const
```

AST · строки 1614–1616

```
1615 Возвращает (*this).data_ == mvs.data_ && s1_ == mvs.s1_ && s2_ == mvs.s2_
```

<a id="sym-1711127"></a>

## boost::numeric::ublas::matrix_vector_slice::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1620 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_vector_slice::swap(matrix_vector_slice mvs)
```

AST · строки 1620–1627

```
1621 Если (this != &mvs)
1622   Вызывает BOOST_UBLAS_CHECK (size () == mvs.size (), bad_size ())
1625   Вызывает vector_swap<scalar_swap> (*this, mvs)
```

<a id="sym-1711128"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1629 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_vector_slice mvs1,matrix_vector_slice mvs2)
```

AST · строки 1629–1631

```
1630 Вызывает mvs1.swap (mvs2)
```

<a id="sym-1711129"></a>

## boost::numeric::ublas::matrix_vector_slice::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1647 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_slice::find(size_type i) const
```

AST · строки 1647–1649

```
1648 Возвращает const_iterator (*this, s1_.begin () + i, s2_.begin () + i)
```

<a id="sym-1711130"></a>

## boost::numeric::ublas::matrix_vector_slice::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1651 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_slice::find(size_type i)
```

AST · строки 1651–1653

```
1652 Возвращает iterator (*this, s1_.begin () + i, s2_.begin () + i)
```

<a id="sym-1711131"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1673 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_slice::const_iterator::const_iterator()
```

AST · строки 1673–1674

```
1673 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
1674 Пустое тело функции.
```

<a id="sym-1711132"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1676 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_slice::const_iterator::const_iterator(const self_type & mvs,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 1676–1677

```
1676 Инициализирует — : container_const_reference<self_type> (mvs), it1_ (it1), it2_ (it2)
1677 Пустое тело функции.
```

<a id="sym-1711133"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1679 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_slice::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 1679–1680

```
1679 Инициализирует — : // ISSUE vector:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
1680 Пустое тело функции.
```

<a id="sym-1711134"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1684 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_slice::const_iterator::operator ++()
```

Границы Ctags · строки 1684–1688

```
1685 Операция — ++ it1_
1686 Операция — ++ it2_
1687 Возвращает *this
```

<a id="sym-1711135"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1690 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_slice::const_iterator::operator --()
```

Границы Ctags · строки 1690–1694

```
1691 Операция — -- it1_
1692 Операция — -- it2_
1693 Возвращает *this
```

<a id="sym-1711136"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1696 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_slice::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1696–1700

```
1697 Обновляет it1_ операцией += с n
1698 Обновляет it2_ операцией += с n
1699 Возвращает *this
```

<a id="sym-1711137"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1702 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_slice::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1702–1706

```
1703 Обновляет it1_ операцией -= с n
1704 Обновляет it2_ операцией -= с n
1705 Возвращает *this
```

<a id="sym-1711138"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1708 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_slice::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 1708–1711

```
1709 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1710 Возвращает BOOST_UBLAS_SAME (it1_ - it.it1_, it2_ - it.it2_)
```

<a id="sym-1711139"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1715 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_slice::const_iterator::operator *() const
```

AST · строки 1715–1718

```
1717 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711140"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1720 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_slice::const_iterator::operator [] (difference_type n) const
```

AST · строки 1720–1722

```
1721 Возвращает *(*this + n)
```

<a id="sym-1711141"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1726 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_slice::const_iterator::index() const
```

AST · строки 1726–1728

```
1727 Возвращает BOOST_UBLAS_SAME (it1_.index (), it2_.index ())
```

<a id="sym-1711142"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1732 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_slice::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 1732–1737

```
1733 Вызывает container_const_reference<self_type>::assign (&it ())
1734 Записывает в it1_ значение it.it1_
1735 Записывает в it2_ значение it.it2_
1736 Возвращает *this
```

<a id="sym-1711143"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1741 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_slice::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 1741–1744

```
1742 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1743 Возвращает it1_ == it.it1_ && it2_ == it.it2_
```

<a id="sym-1711144"></a>

## boost::numeric::ublas::matrix_vector_slice::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1746 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_slice::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 1746–1749

```
1747 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1748 Возвращает it1_ < it.it1_ && it2_ < it.it2_
```

<a id="sym-1711145"></a>

## boost::numeric::ublas::matrix_vector_slice::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1757 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_slice::begin() const
```

AST · строки 1757–1759

```
1758 Возвращает find (0)
```

<a id="sym-1711146"></a>

## boost::numeric::ublas::matrix_vector_slice::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1761 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_slice::cbegin() const
```

AST · строки 1761–1763

```
1762 Возвращает begin ()
```

<a id="sym-1711147"></a>

## boost::numeric::ublas::matrix_vector_slice::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1765 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_slice::end() const
```

AST · строки 1765–1767

```
1766 Возвращает find (size ())
```

<a id="sym-1711148"></a>

## boost::numeric::ublas::matrix_vector_slice::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1769 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_slice::cend() const
```

AST · строки 1769–1771

```
1770 Возвращает end ()
```

<a id="sym-1711149"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1789 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_slice::iterator::iterator()
```

AST · строки 1789–1790

```
1789 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
1790 Пустое тело функции.
```

<a id="sym-1711150"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1792 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_slice::iterator::iterator(self_type & mvs,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 1792–1793

```
1792 Инициализирует — : container_reference<self_type> (mvs), it1_ (it1), it2_ (it2)
1793 Пустое тело функции.
```

<a id="sym-1711151"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1797 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_slice::iterator::operator ++()
```

Границы Ctags · строки 1797–1801

```
1798 Операция — ++ it1_
1799 Операция — ++ it2_
1800 Возвращает *this
```

<a id="sym-1711152"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1803 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_slice::iterator::operator --()
```

Границы Ctags · строки 1803–1807

```
1804 Операция — -- it1_
1805 Операция — -- it2_
1806 Возвращает *this
```

<a id="sym-1711153"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1809 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_slice::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 1809–1813

```
1810 Обновляет it1_ операцией += с n
1811 Обновляет it2_ операцией += с n
1812 Возвращает *this
```

<a id="sym-1711154"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1815 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_slice::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 1815–1819

```
1816 Обновляет it1_ операцией -= с n
1817 Обновляет it2_ операцией -= с n
1818 Возвращает *this
```

<a id="sym-1711155"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1821 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_slice::iterator::operator -(const iterator & it) const
```

AST · строки 1821–1824

```
1822 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1823 Возвращает BOOST_UBLAS_SAME (it1_ - it.it1_, it2_ - it.it2_)
```

<a id="sym-1711156"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1828 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_slice::iterator::operator *() const
```

AST · строки 1828–1831

```
1830 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711157"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1833 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_slice::iterator::operator [] (difference_type n) const
```

AST · строки 1833–1835

```
1834 Возвращает *(*this + n)
```

<a id="sym-1711158"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1839 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_slice::iterator::index() const
```

AST · строки 1839–1841

```
1840 Возвращает BOOST_UBLAS_SAME (it1_.index (), it2_.index ())
```

<a id="sym-1711159"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1845 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_slice::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 1845–1850

```
1846 Вызывает container_reference<self_type>::assign (&it ())
1847 Записывает в it1_ значение it.it1_
1848 Записывает в it2_ значение it.it2_
1849 Возвращает *this
```

<a id="sym-1711160"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1854 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_slice::iterator::operator ==(const iterator & it) const
```

AST · строки 1854–1857

```
1855 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1856 Возвращает it1_ == it.it1_ && it2_ == it.it2_
```

<a id="sym-1711161"></a>

## boost::numeric::ublas::matrix_vector_slice::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1859 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_slice::iterator::operator <(const iterator & it) const
```

AST · строки 1859–1862

```
1860 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
1861 Возвращает it1_ < it.it1_ && it2_ < it.it2_
```

<a id="sym-1711162"></a>

## boost::numeric::ublas::matrix_vector_slice::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1872 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_slice::begin()
```

AST · строки 1872–1874

```
1873 Возвращает find (0)
```

<a id="sym-1711163"></a>

## boost::numeric::ublas::matrix_vector_slice::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1876 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_slice::end()
```

AST · строки 1876–1878

```
1877 Возвращает find (size ())
```

<a id="sym-1711164"></a>

## boost::numeric::ublas::matrix_vector_slice::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1885 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_slice::rbegin() const
```

AST · строки 1885–1887

```
1886 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1711165"></a>

## boost::numeric::ublas::matrix_vector_slice::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1889 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_slice::crbegin() const
```

AST · строки 1889–1891

```
1890 Возвращает rbegin ()
```

<a id="sym-1711166"></a>

## boost::numeric::ublas::matrix_vector_slice::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1893 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_slice::rend() const
```

AST · строки 1893–1895

```
1894 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1711167"></a>

## boost::numeric::ublas::matrix_vector_slice::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1897 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_slice::crend() const
```

AST · строки 1897–1899

```
1898 Возвращает rend ()
```

<a id="sym-1711168"></a>

## boost::numeric::ublas::matrix_vector_slice::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1901 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_vector_slice::rbegin()
```

AST · строки 1901–1903

```
1902 Возвращает reverse_iterator (end ())
```

<a id="sym-1711169"></a>

## boost::numeric::ublas::matrix_vector_slice::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1905 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_vector_slice::rend()
```

AST · строки 1905–1907

```
1906 Возвращает reverse_iterator (begin ())
```

<a id="sym-1711170"></a>

## boost::numeric::ublas::matrix_vector_indirect::matrix_vector_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1953 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::matrix_vector_indirect(matrix_type & data,size_type size)
```

AST · строки 1953–1954

```
1953 Инициализирует — : data_ (data), ia1_ (size), ia2_ (size)
1954 Пустое тело функции.
```

<a id="sym-1711171"></a>

## boost::numeric::ublas::matrix_vector_indirect::matrix_vector_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1956 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::matrix_vector_indirect(matrix_type & data,const indirect_array_type & ia1,const indirect_array_type & ia2)
```

AST · строки 1956–1960

```
1956 Инициализирует — : data_ (data), ia1_ (ia1), ia2_ (ia2)
1957 Пустое тело функции.
```

<a id="sym-1711172"></a>

## boost::numeric::ublas::matrix_vector_indirect::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1964 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_indirect::size() const
```

AST · строки 1964–1966

```
1965 Возвращает BOOST_UBLAS_SAME (ia1_.size (), ia2_.size ())
```

<a id="sym-1711173"></a>

## boost::numeric::ublas::matrix_vector_indirect::indirect1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1968 · function

```
BOOST_UBLAS_INLINE const indirect_array_type & boost::numeric::ublas::matrix_vector_indirect::indirect1() const
```

Границы Ctags · строки 1968–1970

```
1969 Возвращает ia1_
```

<a id="sym-1711174"></a>

## boost::numeric::ublas::matrix_vector_indirect::indirect1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1972 · function

```
BOOST_UBLAS_INLINE indirect_array_type & boost::numeric::ublas::matrix_vector_indirect::indirect1()
```

Границы Ctags · строки 1972–1974

```
1973 Возвращает ia1_
```

<a id="sym-1711175"></a>

## boost::numeric::ublas::matrix_vector_indirect::indirect2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1976 · function

```
BOOST_UBLAS_INLINE const indirect_array_type & boost::numeric::ublas::matrix_vector_indirect::indirect2() const
```

Границы Ctags · строки 1976–1978

```
1977 Возвращает ia2_
```

<a id="sym-1711176"></a>

## boost::numeric::ublas::matrix_vector_indirect::indirect2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1980 · function

```
BOOST_UBLAS_INLINE indirect_array_type & boost::numeric::ublas::matrix_vector_indirect::indirect2()
```

Границы Ctags · строки 1980–1982

```
1981 Возвращает ia2_
```

<a id="sym-1711177"></a>

## boost::numeric::ublas::matrix_vector_indirect::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1986 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_vector_indirect::data() const
```

Границы Ctags · строки 1986–1988

```
1987 Возвращает data_
```

<a id="sym-1711178"></a>

## boost::numeric::ublas::matrix_vector_indirect::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1990 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_vector_indirect::data()
```

Границы Ctags · строки 1990–1992

```
1991 Возвращает data_
```

<a id="sym-1711179"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 1997 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_indirect::operator () (size_type i) const
```

AST · строки 1997–1999

```
1998 Возвращает data_ (ia1_ (i), ia2_ (i))
```

<a id="sym-1711180"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2001 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_indirect::operator () (size_type i)
```

AST · строки 2001–2003

```
2002 Возвращает data_ (ia1_ (i), ia2_ (i))
```

<a id="sym-1711181"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2006 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_indirect::operator [] (size_type i) const
```

AST · строки 2006–2008

```
2007 Возвращает (*this) (i)
```

<a id="sym-1711182"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2010 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_indirect::operator [] (size_type i)
```

AST · строки 2010–2012

```
2011 Возвращает (*this) (i)
```

<a id="sym-1711183"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2015 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_indirect::operator () (size_type i) const
```

AST · строки 2015–2017

```
2016 Возвращает data_ (ia1_ (i), ia2_ (i))
```

<a id="sym-1711184"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2020 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_indirect::operator [] (size_type i) const
```

AST · строки 2020–2022

```
2021 Возвращает (*this) (i)
```

<a id="sym-1711185"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2027 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::operator =(const matrix_vector_indirect & mvi)
```

Границы Ctags с фрагментами · строки 2027–2031

```
2029 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (mvi))
2030 Возвращает *this
```

<a id="sym-1711186"></a>

## boost::numeric::ublas::matrix_vector_indirect::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2033 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::assign_temporary(matrix_vector_indirect & mvi)
```

Границы Ctags · строки 2033–2037

```
2035 Вызывает vector_assign<scalar_assign> (*this, mvi)
2036 Возвращает *this
```

<a id="sym-1711187"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2040 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::operator =(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 2040–2043

```
2041 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (ae))
2042 Возвращает *this
```

<a id="sym-1711188"></a>

## boost::numeric::ublas::matrix_vector_indirect::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2046 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2046–2049

```
2047 Вызывает vector_assign<scalar_assign> (*this, ae)
2048 Возвращает *this
```

<a id="sym-1711189"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2052 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::operator +=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 2052–2055

```
2053 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this + ae))
2054 Возвращает *this
```

<a id="sym-1711190"></a>

## boost::numeric::ublas::matrix_vector_indirect::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2058 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::plus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2058–2061

```
2059 Вызывает vector_assign<scalar_plus_assign> (*this, ae)
2060 Возвращает *this
```

<a id="sym-1711191"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2064 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::operator -=(const vector_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 2064–2067

```
2065 Вызывает vector_assign<scalar_assign> (*this, typename vector_temporary_traits<M>::type (*this - ae))
2066 Возвращает *this
```

<a id="sym-1711192"></a>

## boost::numeric::ublas::matrix_vector_indirect::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2070 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::minus_assign(const vector_expression<AE> & ae)
```

Границы Ctags · строки 2070–2073

```
2071 Вызывает vector_assign<scalar_minus_assign> (*this, ae)
2072 Возвращает *this
```

<a id="sym-1711193"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2076 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::operator *=(const AT & at)
```

Границы Ctags · строки 2076–2079

```
2077 Вызывает vector_assign_scalar<scalar_multiplies_assign> (*this, at)
2078 Возвращает *this
```

<a id="sym-1711194"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2082 · function

```
BOOST_UBLAS_INLINE matrix_vector_indirect & boost::numeric::ublas::matrix_vector_indirect::operator /=(const AT & at)
```

Границы Ctags · строки 2082–2085

```
2083 Вызывает vector_assign_scalar<scalar_divides_assign> (*this, at)
2084 Возвращает *this
```

<a id="sym-1711195"></a>

## boost::numeric::ublas::matrix_vector_indirect::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2089 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_indirect::same_closure(const matrix_vector_indirect & mvi) const
```

AST · строки 2089–2091

```
2090 Возвращает (*this).data_.same_closure (mvi.data_)
```

<a id="sym-1711196"></a>

## boost::numeric::ublas::matrix_vector_indirect::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2095 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_indirect::operator ==(const matrix_vector_indirect & mvi) const
```

AST · строки 2095–2097

```
2096 Возвращает (*this).data_ == mvi.data_ && ia1_ == mvi.ia1_ && ia2_ == mvi.ia2_
```

<a id="sym-1711197"></a>

## boost::numeric::ublas::matrix_vector_indirect::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2101 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_vector_indirect::swap(matrix_vector_indirect mvi)
```

AST · строки 2101–2108

```
2102 Если (this != &mvi)
2103   Вызывает BOOST_UBLAS_CHECK (size () == mvi.size (), bad_size ())
2106   Вызывает vector_swap<scalar_swap> (*this, mvi)
```

<a id="sym-1711198"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2110 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_vector_indirect mvi1,matrix_vector_indirect mvi2)
```

AST · строки 2110–2112

```
2111 Вызывает mvi1.swap (mvi2)
```

<a id="sym-1711199"></a>

## boost::numeric::ublas::matrix_vector_indirect::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2128 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_indirect::find(size_type i) const
```

AST · строки 2128–2130

```
2129 Возвращает const_iterator (*this, ia1_.begin () + i, ia2_.begin () + i)
```

<a id="sym-1711200"></a>

## boost::numeric::ublas::matrix_vector_indirect::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2132 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_indirect::find(size_type i)
```

AST · строки 2132–2134

```
2133 Возвращает iterator (*this, ia1_.begin () + i, ia2_.begin () + i)
```

<a id="sym-1711201"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2154 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::const_iterator::const_iterator()
```

AST · строки 2154–2155

```
2154 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
2155 Пустое тело функции.
```

<a id="sym-1711202"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2157 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::const_iterator::const_iterator(const self_type & mvi,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 2157–2158

```
2157 Инициализирует — : container_const_reference<self_type> (mvi), it1_ (it1), it2_ (it2)
2158 Пустое тело функции.
```

<a id="sym-1711203"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2160 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::const_iterator::const_iterator(const typename self_type::iterator & it)
```

AST · строки 2160–2161

```
2160 Инициализирует — : // ISSUE self_type:: stops VC8 using std::iterator here container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
2161 Пустое тело функции.
```

<a id="sym-1711204"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2165 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator ++()
```

Границы Ctags · строки 2165–2169

```
2166 Операция — ++ it1_
2167 Операция — ++ it2_
2168 Возвращает *this
```

<a id="sym-1711205"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2171 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator --()
```

Границы Ctags · строки 2171–2175

```
2172 Операция — -- it1_
2173 Операция — -- it2_
2174 Возвращает *this
```

<a id="sym-1711206"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2177 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 2177–2181

```
2178 Обновляет it1_ операцией += с n
2179 Обновляет it2_ операцией += с n
2180 Возвращает *this
```

<a id="sym-1711207"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2183 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 2183–2187

```
2184 Обновляет it1_ операцией -= с n
2185 Обновляет it2_ операцией -= с n
2186 Возвращает *this
```

<a id="sym-1711208"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2189 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator -(const const_iterator & it) const
```

AST · строки 2189–2192

```
2190 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2191 Возвращает BOOST_UBLAS_SAME (it1_ - it.it1_, it2_ - it.it2_)
```

<a id="sym-1711209"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2196 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator *() const
```

AST · строки 2196–2199

```
2198 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711210"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2201 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator [] (difference_type n) const
```

AST · строки 2201–2203

```
2202 Возвращает *(*this + n)
```

<a id="sym-1711211"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2207 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_indirect::const_iterator::index() const
```

AST · строки 2207–2209

```
2208 Возвращает BOOST_UBLAS_SAME (it1_.index (), it2_.index ())
```

<a id="sym-1711212"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2213 · function

```
BOOST_UBLAS_INLINE const_iterator & boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator =(const const_iterator & it)
```

Границы Ctags · строки 2213–2218

```
2214 Вызывает container_const_reference<self_type>::assign (&it ())
2215 Записывает в it1_ значение it.it1_
2216 Записывает в it2_ значение it.it2_
2217 Возвращает *this
```

<a id="sym-1711213"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2222 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator ==(const const_iterator & it) const
```

AST · строки 2222–2225

```
2223 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2224 Возвращает it1_ == it.it1_ && it2_ == it.it2_
```

<a id="sym-1711214"></a>

## boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2227 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_indirect::const_iterator::operator <(const const_iterator & it) const
```

AST · строки 2227–2230

```
2228 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2229 Возвращает it1_ < it.it1_ && it2_ < it.it2_
```

<a id="sym-1711215"></a>

## boost::numeric::ublas::matrix_vector_indirect::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2238 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_indirect::begin() const
```

AST · строки 2238–2240

```
2239 Возвращает find (0)
```

<a id="sym-1711216"></a>

## boost::numeric::ublas::matrix_vector_indirect::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2242 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_indirect::cbegin() const
```

AST · строки 2242–2244

```
2243 Возвращает begin ()
```

<a id="sym-1711217"></a>

## boost::numeric::ublas::matrix_vector_indirect::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2246 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_indirect::end() const
```

AST · строки 2246–2248

```
2247 Возвращает find (size ())
```

<a id="sym-1711218"></a>

## boost::numeric::ublas::matrix_vector_indirect::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2250 · function

```
BOOST_UBLAS_INLINE const_iterator boost::numeric::ublas::matrix_vector_indirect::cend() const
```

AST · строки 2250–2252

```
2251 Возвращает end ()
```

<a id="sym-1711219"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2270 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::iterator::iterator()
```

AST · строки 2270–2271

```
2270 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
2271 Пустое тело функции.
```

<a id="sym-1711220"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2273 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_vector_indirect::iterator::iterator(self_type & mvi,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 2273–2274

```
2273 Инициализирует — : container_reference<self_type> (mvi), it1_ (it1), it2_ (it2)
2274 Пустое тело функции.
```

<a id="sym-1711221"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2278 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_indirect::iterator::operator ++()
```

Границы Ctags · строки 2278–2282

```
2279 Операция — ++ it1_
2280 Операция — ++ it2_
2281 Возвращает *this
```

<a id="sym-1711222"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2284 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_indirect::iterator::operator --()
```

Границы Ctags · строки 2284–2288

```
2285 Операция — -- it1_
2286 Операция — -- it2_
2287 Возвращает *this
```

<a id="sym-1711223"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2290 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_indirect::iterator::operator +=(difference_type n)
```

Границы Ctags · строки 2290–2294

```
2291 Обновляет it1_ операцией += с n
2292 Обновляет it2_ операцией += с n
2293 Возвращает *this
```

<a id="sym-1711224"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2296 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_indirect::iterator::operator -=(difference_type n)
```

Границы Ctags · строки 2296–2300

```
2297 Обновляет it1_ операцией -= с n
2298 Обновляет it2_ операцией -= с n
2299 Возвращает *this
```

<a id="sym-1711225"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2302 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_vector_indirect::iterator::operator -(const iterator & it) const
```

AST · строки 2302–2305

```
2303 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2304 Возвращает BOOST_UBLAS_SAME (it1_ - it.it1_, it2_ - it.it2_)
```

<a id="sym-1711226"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2309 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_indirect::iterator::operator *() const
```

AST · строки 2309–2312

```
2311 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711227"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2314 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_vector_indirect::iterator::operator [] (difference_type n) const
```

AST · строки 2314–2316

```
2315 Возвращает *(*this + n)
```

<a id="sym-1711228"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2320 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_vector_indirect::iterator::index() const
```

AST · строки 2320–2322

```
2321 Возвращает BOOST_UBLAS_SAME (it1_.index (), it2_.index ())
```

<a id="sym-1711229"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2326 · function

```
BOOST_UBLAS_INLINE iterator & boost::numeric::ublas::matrix_vector_indirect::iterator::operator =(const iterator & it)
```

Границы Ctags · строки 2326–2331

```
2327 Вызывает container_reference<self_type>::assign (&it ())
2328 Записывает в it1_ значение it.it1_
2329 Записывает в it2_ значение it.it2_
2330 Возвращает *this
```

<a id="sym-1711230"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2335 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_indirect::iterator::operator ==(const iterator & it) const
```

AST · строки 2335–2338

```
2336 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2337 Возвращает it1_ == it.it1_ && it2_ == it.it2_
```

<a id="sym-1711231"></a>

## boost::numeric::ublas::matrix_vector_indirect::iterator::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2340 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_vector_indirect::iterator::operator <(const iterator & it) const
```

AST · строки 2340–2343

```
2341 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2342 Возвращает it1_ < it.it1_ && it2_ < it.it2_
```

<a id="sym-1711232"></a>

## boost::numeric::ublas::matrix_vector_indirect::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2353 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_indirect::begin()
```

AST · строки 2353–2355

```
2354 Возвращает find (0)
```

<a id="sym-1711233"></a>

## boost::numeric::ublas::matrix_vector_indirect::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2357 · function

```
BOOST_UBLAS_INLINE iterator boost::numeric::ublas::matrix_vector_indirect::end()
```

AST · строки 2357–2359

```
2358 Возвращает find (size ())
```

<a id="sym-1711234"></a>

## boost::numeric::ublas::matrix_vector_indirect::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2366 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_indirect::rbegin() const
```

AST · строки 2366–2368

```
2367 Возвращает const_reverse_iterator (end ())
```

<a id="sym-1711235"></a>

## boost::numeric::ublas::matrix_vector_indirect::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2370 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_indirect::crbegin() const
```

AST · строки 2370–2372

```
2371 Возвращает rbegin ()
```

<a id="sym-1711236"></a>

## boost::numeric::ublas::matrix_vector_indirect::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2374 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_indirect::rend() const
```

AST · строки 2374–2376

```
2375 Возвращает const_reverse_iterator (begin ())
```

<a id="sym-1711237"></a>

## boost::numeric::ublas::matrix_vector_indirect::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2378 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator boost::numeric::ublas::matrix_vector_indirect::crend() const
```

AST · строки 2378–2380

```
2379 Возвращает rend ()
```

<a id="sym-1711238"></a>

## boost::numeric::ublas::matrix_vector_indirect::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2382 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_vector_indirect::rbegin()
```

AST · строки 2382–2384

```
2383 Возвращает reverse_iterator (end ())
```

<a id="sym-1711239"></a>

## boost::numeric::ublas::matrix_vector_indirect::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2386 · function

```
BOOST_UBLAS_INLINE reverse_iterator boost::numeric::ublas::matrix_vector_indirect::rend()
```

AST · строки 2386–2388

```
2387 Возвращает reverse_iterator (begin ())
```

<a id="sym-1711240"></a>

## boost::numeric::ublas::matrix_range::matrix_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2434 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::matrix_range(matrix_type & data,const range_type & r1,const range_type & r2)
```

AST · строки 2434–2441

```
2434 Инициализирует — : data_ (data), r1_ (r1.preprocess (data.size1 ())), r2_ (r2.preprocess (data.size2 ()))
2435 Пустое тело функции.
```

<a id="sym-1711241"></a>

## boost::numeric::ublas::matrix_range::matrix_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2443 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::matrix_range(const matrix_closure_type & data,const range_type & r1,const range_type & r2,int)
```

AST · строки 2443–2450

```
2443 Инициализирует — : data_ (data), r1_ (r1.preprocess (data.size1 ())), r2_ (r2.preprocess (data.size2 ()))
2444 Пустое тело функции.
```

<a id="sym-1711242"></a>

## boost::numeric::ublas::matrix_range::start1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2454 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::start1() const
```

AST · строки 2454–2456

```
2455 Возвращает r1_.start ()
```

<a id="sym-1711243"></a>

## boost::numeric::ublas::matrix_range::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2458 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::size1() const
```

AST · строки 2458–2460

```
2459 Возвращает r1_.size ()
```

<a id="sym-1711244"></a>

## boost::numeric::ublas::matrix_range::start2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2462 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::start2() const
```

AST · строки 2462–2464

```
2463 Возвращает r2_.start ()
```

<a id="sym-1711245"></a>

## boost::numeric::ublas::matrix_range::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2466 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::size2() const
```

AST · строки 2466–2468

```
2467 Возвращает r2_.size ()
```

<a id="sym-1711246"></a>

## boost::numeric::ublas::matrix_range::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2472 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_range::data() const
```

Границы Ctags · строки 2472–2474

```
2473 Возвращает data_
```

<a id="sym-1711247"></a>

## boost::numeric::ublas::matrix_range::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2476 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_range::data()
```

Границы Ctags · строки 2476–2478

```
2477 Возвращает data_
```

<a id="sym-1711248"></a>

## boost::numeric::ublas::matrix_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2483 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_range::operator () (size_type i,size_type j) const
```

AST · строки 2483–2485

```
2484 Возвращает data_ (r1_ (i), r2_ (j))
```

<a id="sym-1711249"></a>

## boost::numeric::ublas::matrix_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2487 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_range::operator () (size_type i,size_type j)
```

AST · строки 2487–2489

```
2488 Возвращает data_ (r1_ (i), r2_ (j))
```

<a id="sym-1711250"></a>

## boost::numeric::ublas::matrix_range::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2492 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_range::operator () (size_type i,size_type j) const
```

AST · строки 2492–2494

```
2493 Возвращает data_ (r1_ (i), r2_ (j))
```

<a id="sym-1711251"></a>

## boost::numeric::ublas::matrix_range::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2501 · function

```
BOOST_UBLAS_INLINE matrix_range<matrix_type> boost::numeric::ublas::matrix_range::project(const range_type & r1,const range_type & r2) const
```

AST · строки 2501–2503

```
2502 Возвращает matrix_range<matrix_type> (data_, r1_.compose (r1.preprocess (data_.size1 ())), r2_.compose (r2.preprocess (data_.size2 ())), 0)
```

<a id="sym-1711252"></a>

## boost::numeric::ublas::matrix_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2507 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::operator =(const matrix_range & mr)
```

Границы Ctags · строки 2507–2510

```
2508 Вызывает matrix_assign<scalar_assign> (*this, mr)
2509 Возвращает *this
```

<a id="sym-1711253"></a>

## boost::numeric::ublas::matrix_range::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2512 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::assign_temporary(matrix_range & mr)
```

Границы Ctags · строки 2512–2514

```
2513 Возвращает *this = mr
```

<a id="sym-1711254"></a>

## boost::numeric::ublas::matrix_range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2517 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 2517–2520

```
2518 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (ae))
2519 Возвращает *this
```

<a id="sym-1711255"></a>

## boost::numeric::ublas::matrix_range::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2523 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2523–2526

```
2524 Вызывает matrix_assign<scalar_assign> (*this, ae)
2525 Возвращает *this
```

<a id="sym-1711256"></a>

## boost::numeric::ublas::matrix_range::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2529 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 2529–2532

```
2530 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (*this + ae))
2531 Возвращает *this
```

<a id="sym-1711257"></a>

## boost::numeric::ublas::matrix_range::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2535 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2535–2538

```
2536 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
2537 Возвращает *this
```

<a id="sym-1711258"></a>

## boost::numeric::ublas::matrix_range::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2541 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 2541–2544

```
2542 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (*this - ae))
2543 Возвращает *this
```

<a id="sym-1711259"></a>

## boost::numeric::ublas::matrix_range::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2547 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 2547–2550

```
2548 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
2549 Возвращает *this
```

<a id="sym-1711260"></a>

## boost::numeric::ublas::matrix_range::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2553 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::operator *=(const AT & at)
```

Границы Ctags · строки 2553–2556

```
2554 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
2555 Возвращает *this
```

<a id="sym-1711261"></a>

## boost::numeric::ublas::matrix_range::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2559 · function

```
BOOST_UBLAS_INLINE matrix_range & boost::numeric::ublas::matrix_range::operator /=(const AT & at)
```

Границы Ctags · строки 2559–2562

```
2560 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
2561 Возвращает *this
```

<a id="sym-1711262"></a>

## boost::numeric::ublas::matrix_range::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2566 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::same_closure(const matrix_range & mr) const
```

AST · строки 2566–2568

```
2567 Возвращает (*this).data_.same_closure (mr.data_)
```

<a id="sym-1711263"></a>

## boost::numeric::ublas::matrix_range::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2572 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::operator ==(const matrix_range & mr) const
```

AST · строки 2572–2574

```
2573 Возвращает (*this).data_ == (mr.data_) && r1_ == mr.r1_ && r2_ == mr.r2_
```

<a id="sym-1711264"></a>

## boost::numeric::ublas::matrix_range::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2578 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_range::swap(matrix_range mr)
```

AST · строки 2578–2584

```
2579 Если (this != &mr)
2580   Вызывает BOOST_UBLAS_CHECK (size1 () == mr.size1 (), bad_size ())
2581   Вызывает BOOST_UBLAS_CHECK (size2 () == mr.size2 (), bad_size ())
2582   Вызывает matrix_swap<scalar_swap> (*this, mr)
```

<a id="sym-1711265"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2586 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_range mr1,matrix_range mr2)
```

AST · строки 2586–2588

```
2587 Вызывает mr1.swap (mr2)
```

<a id="sym-1711266"></a>

## boost::numeric::ublas::matrix_range::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2624 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_range::find1(int rank,size_type i,size_type j) const
```

AST · строки 2624–2631

```
2625 Объявляет — const_subiterator1_type it1 (data_.find1 (rank, start1 () + i, start2 () + j));
2626 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2627   Возвращает const_iterator1 (*this, it1.index1 (), it1.index2 ())
2628   Ветка препроцессора — #else
2629     Возвращает const_iterator1 (*this, it1)
```

<a id="sym-1711267"></a>

## boost::numeric::ublas::matrix_range::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2633 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_range::find1(int rank,size_type i,size_type j)
```

AST · строки 2633–2640

```
2634 Объявляет — subiterator1_type it1 (data_.find1 (rank, start1 () + i, start2 () + j));
2635 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2636   Возвращает iterator1 (*this, it1.index1 (), it1.index2 ())
2637   Ветка препроцессора — #else
2638     Возвращает iterator1 (*this, it1)
```

<a id="sym-1711268"></a>

## boost::numeric::ublas::matrix_range::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2642 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_range::find2(int rank,size_type i,size_type j) const
```

AST · строки 2642–2649

```
2643 Объявляет — const_subiterator2_type it2 (data_.find2 (rank, start1 () + i, start2 () + j));
2644 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2645   Возвращает const_iterator2 (*this, it2.index1 (), it2.index2 ())
2646   Ветка препроцессора — #else
2647     Возвращает const_iterator2 (*this, it2)
```

<a id="sym-1711269"></a>

## boost::numeric::ublas::matrix_range::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2651 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_range::find2(int rank,size_type i,size_type j)
```

AST · строки 2651–2658

```
2652 Объявляет — subiterator2_type it2 (data_.find2 (rank, start1 () + i, start2 () + j));
2653 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
2654   Возвращает iterator2 (*this, it2.index1 (), it2.index2 ())
2655   Ветка препроцессора — #else
2656     Возвращает iterator2 (*this, it2)
```

<a id="sym-1711270"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2676 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::const_iterator1::const_iterator1()
```

AST · строки 2676–2677

```
2676 Инициализирует — : container_const_reference<self_type> (), it_ ()
2677 Пустое тело функции.
```

<a id="sym-1711271"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2679 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::const_iterator1::const_iterator1(const self_type & mr,const const_subiterator1_type & it)
```

AST · строки 2679–2680

```
2679 Инициализирует — : container_const_reference<self_type> (mr), it_ (it)
2680 Пустое тело функции.
```

<a id="sym-1711272"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2682 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 2682–2683

```
2682 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
2683 Пустое тело функции.
```

<a id="sym-1711273"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2687 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_range::const_iterator1::operator ++()
```

Границы Ctags · строки 2687–2690

```
2688 Операция — ++ it_
2689 Возвращает *this
```

<a id="sym-1711274"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2692 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_range::const_iterator1::operator --()
```

Границы Ctags · строки 2692–2695

```
2693 Операция — -- it_
2694 Возвращает *this
```

<a id="sym-1711275"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2697 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_range::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 2697–2700

```
2698 Обновляет it_ операцией += с n
2699 Возвращает *this
```

<a id="sym-1711276"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2702 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_range::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 2702–2705

```
2703 Обновляет it_ операцией -= с n
2704 Возвращает *this
```

<a id="sym-1711277"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2707 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_range::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 2707–2710

```
2708 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2709 Возвращает it_ - it.it_
```

<a id="sym-1711278"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2714 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_range::const_iterator1::operator *() const
```

AST · строки 2714–2716

```
2715 Возвращает *it_
```

<a id="sym-1711279"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2718 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_range::const_iterator1::operator [] (difference_type n) const
```

AST · строки 2718–2720

```
2719 Возвращает *(*this + n)
```

<a id="sym-1711280"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2727 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::begin() const
```

AST · строки 2727–2730

```
2728 Объявляет — const self_type &mr = (*this) ();
2729 Возвращает mr.find2 (1, index1 (), 0)
```

<a id="sym-1711281"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2735 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::cbegin() const
```

AST · строки 2735–2737

```
2736 Возвращает begin ()
```

<a id="sym-1711282"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2742 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::end() const
```

AST · строки 2742–2745

```
2743 Объявляет — const self_type &mr = (*this) ();
2744 Возвращает mr.find2 (1, index1 (), mr.size2 ())
```

<a id="sym-1711283"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2750 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::cend() const
```

AST · строки 2750–2752

```
2751 Возвращает end ()
```

<a id="sym-1711284"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2757 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::rbegin() const
```

AST · строки 2757–2759

```
2758 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1711285"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2764 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::crbegin() const
```

AST · строки 2764–2766

```
2765 Возвращает rbegin ()
```

<a id="sym-1711286"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2771 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::rend() const
```

AST · строки 2771–2773

```
2772 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1711287"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2778 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_range::const_iterator1::crend() const
```

AST · строки 2778–2780

```
2779 Возвращает rend ()
```

<a id="sym-1711288"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2785 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::const_iterator1::index1() const
```

AST · строки 2785–2787

```
2786 Возвращает it_.index1 () - (*this) ().start1 ()
```

<a id="sym-1711289"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2789 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::const_iterator1::index2() const
```

AST · строки 2789–2791

```
2790 Возвращает it_.index2 () - (*this) ().start2 ()
```

<a id="sym-1711290"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2795 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_range::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 2795–2799

```
2796 Вызывает container_const_reference<self_type>::assign (&it ())
2797 Записывает в it_ значение it.it_
2798 Возвращает *this
```

<a id="sym-1711291"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2803 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 2803–2806

```
2804 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2805 Возвращает it_ == it.it_
```

<a id="sym-1711292"></a>

## boost::numeric::ublas::matrix_range::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2808 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 2808–2811

```
2809 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2810 Возвращает it_ < it.it_
```

<a id="sym-1711293"></a>

## boost::numeric::ublas::matrix_range::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2819 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_range::begin1() const
```

AST · строки 2819–2821

```
2820 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711294"></a>

## boost::numeric::ublas::matrix_range::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2823 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_range::cbegin1() const
```

AST · строки 2823–2825

```
2824 Возвращает begin1 ()
```

<a id="sym-1711295"></a>

## boost::numeric::ublas::matrix_range::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2827 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_range::end1() const
```

AST · строки 2827–2829

```
2828 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1711296"></a>

## boost::numeric::ublas::matrix_range::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2831 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_range::cend1() const
```

AST · строки 2831–2833

```
2832 Возвращает end1 ()
```

<a id="sym-1711297"></a>

## boost::numeric::ublas::matrix_range::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2850 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::iterator1::iterator1()
```

AST · строки 2850–2851

```
2850 Инициализирует — : container_reference<self_type> (), it_ ()
2851 Пустое тело функции.
```

<a id="sym-1711298"></a>

## boost::numeric::ublas::matrix_range::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2853 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::iterator1::iterator1(self_type & mr,const subiterator1_type & it)
```

AST · строки 2853–2854

```
2853 Инициализирует — : container_reference<self_type> (mr), it_ (it)
2854 Пустое тело функции.
```

<a id="sym-1711299"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2858 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_range::iterator1::operator ++()
```

Границы Ctags · строки 2858–2861

```
2859 Операция — ++ it_
2860 Возвращает *this
```

<a id="sym-1711300"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2863 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_range::iterator1::operator --()
```

Границы Ctags · строки 2863–2866

```
2864 Операция — -- it_
2865 Возвращает *this
```

<a id="sym-1711301"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2868 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_range::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 2868–2871

```
2869 Обновляет it_ операцией += с n
2870 Возвращает *this
```

<a id="sym-1711302"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2873 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_range::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 2873–2876

```
2874 Обновляет it_ операцией -= с n
2875 Возвращает *this
```

<a id="sym-1711303"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2878 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_range::iterator1::operator -(const iterator1 & it) const
```

AST · строки 2878–2881

```
2879 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2880 Возвращает it_ - it.it_
```

<a id="sym-1711304"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2885 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_range::iterator1::operator *() const
```

AST · строки 2885–2887

```
2886 Возвращает *it_
```

<a id="sym-1711305"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2889 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_range::iterator1::operator [] (difference_type n) const
```

AST · строки 2889–2891

```
2890 Возвращает *(*this + n)
```

<a id="sym-1711306"></a>

## boost::numeric::ublas::matrix_range::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2898 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix_range::iterator1::begin() const
```

AST · строки 2898–2901

```
2899 Объявляет — self_type &mr = (*this) ();
2900 Возвращает mr.find2 (1, index1 (), 0)
```

<a id="sym-1711307"></a>

## boost::numeric::ublas::matrix_range::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2906 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix_range::iterator1::end() const
```

AST · строки 2906–2909

```
2907 Объявляет — self_type &mr = (*this) ();
2908 Возвращает mr.find2 (1, index1 (), mr.size2 ())
```

<a id="sym-1711308"></a>

## boost::numeric::ublas::matrix_range::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2914 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix_range::iterator1::rbegin() const
```

AST · строки 2914–2916

```
2915 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1711309"></a>

## boost::numeric::ublas::matrix_range::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2921 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix_range::iterator1::rend() const
```

AST · строки 2921–2923

```
2922 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1711310"></a>

## boost::numeric::ublas::matrix_range::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2928 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::iterator1::index1() const
```

AST · строки 2928–2930

```
2929 Возвращает it_.index1 () - (*this) ().start1 ()
```

<a id="sym-1711311"></a>

## boost::numeric::ublas::matrix_range::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2932 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::iterator1::index2() const
```

AST · строки 2932–2934

```
2933 Возвращает it_.index2 () - (*this) ().start2 ()
```

<a id="sym-1711312"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2938 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_range::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 2938–2942

```
2939 Вызывает container_reference<self_type>::assign (&it ())
2940 Записывает в it_ значение it.it_
2941 Возвращает *this
```

<a id="sym-1711313"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2946 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 2946–2949

```
2947 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2948 Возвращает it_ == it.it_
```

<a id="sym-1711314"></a>

## boost::numeric::ublas::matrix_range::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2951 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::iterator1::operator <(const iterator1 & it) const
```

AST · строки 2951–2954

```
2952 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
2953 Возвращает it_ < it.it_
```

<a id="sym-1711315"></a>

## boost::numeric::ublas::matrix_range::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2964 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_range::begin1()
```

AST · строки 2964–2966

```
2965 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711316"></a>

## boost::numeric::ublas::matrix_range::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2968 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_range::end1()
```

AST · строки 2968–2970

```
2969 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1711317"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2987 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::const_iterator2::const_iterator2()
```

AST · строки 2987–2988

```
2987 Инициализирует — : container_const_reference<self_type> (), it_ ()
2988 Пустое тело функции.
```

<a id="sym-1711318"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2990 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::const_iterator2::const_iterator2(const self_type & mr,const const_subiterator2_type & it)
```

AST · строки 2990–2991

```
2990 Инициализирует — : container_const_reference<self_type> (mr), it_ (it)
2991 Пустое тело функции.
```

<a id="sym-1711319"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2993 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 2993–2994

```
2993 Инициализирует — : container_const_reference<self_type> (it ()), it_ (it.it_)
2994 Пустое тело функции.
```

<a id="sym-1711320"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 2998 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_range::const_iterator2::operator ++()
```

Границы Ctags · строки 2998–3001

```
2999 Операция — ++ it_
3000 Возвращает *this
```

<a id="sym-1711321"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3003 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_range::const_iterator2::operator --()
```

Границы Ctags · строки 3003–3006

```
3004 Операция — -- it_
3005 Возвращает *this
```

<a id="sym-1711322"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3008 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_range::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 3008–3011

```
3009 Обновляет it_ операцией += с n
3010 Возвращает *this
```

<a id="sym-1711323"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3013 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_range::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 3013–3016

```
3014 Обновляет it_ операцией -= с n
3015 Возвращает *this
```

<a id="sym-1711324"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3018 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_range::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 3018–3021

```
3019 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3020 Возвращает it_ - it.it_
```

<a id="sym-1711325"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3025 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_range::const_iterator2::operator *() const
```

AST · строки 3025–3027

```
3026 Возвращает *it_
```

<a id="sym-1711326"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3029 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_range::const_iterator2::operator [] (difference_type n) const
```

AST · строки 3029–3031

```
3030 Возвращает *(*this + n)
```

<a id="sym-1711327"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3038 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::begin() const
```

AST · строки 3038–3041

```
3039 Объявляет — const self_type &mr = (*this) ();
3040 Возвращает mr.find1 (1, 0, index2 ())
```

<a id="sym-1711328"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3046 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::cbegin() const
```

AST · строки 3046–3048

```
3047 Возвращает begin ()
```

<a id="sym-1711329"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3053 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::end() const
```

AST · строки 3053–3056

```
3054 Объявляет — const self_type &mr = (*this) ();
3055 Возвращает mr.find1 (1, mr.size1 (), index2 ())
```

<a id="sym-1711330"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3061 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::cend() const
```

AST · строки 3061–3063

```
3062 Возвращает end ()
```

<a id="sym-1711331"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3068 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::rbegin() const
```

AST · строки 3068–3070

```
3069 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1711332"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3075 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::crbegin() const
```

AST · строки 3075–3077

```
3076 Возвращает rbegin ()
```

<a id="sym-1711333"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3082 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::rend() const
```

AST · строки 3082–3084

```
3083 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1711334"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3089 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_range::const_iterator2::crend() const
```

AST · строки 3089–3091

```
3090 Возвращает rend ()
```

<a id="sym-1711335"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3096 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::const_iterator2::index1() const
```

AST · строки 3096–3098

```
3097 Возвращает it_.index1 () - (*this) ().start1 ()
```

<a id="sym-1711336"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3100 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::const_iterator2::index2() const
```

AST · строки 3100–3102

```
3101 Возвращает it_.index2 () - (*this) ().start2 ()
```

<a id="sym-1711337"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3106 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_range::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 3106–3110

```
3107 Вызывает container_const_reference<self_type>::assign (&it ())
3108 Записывает в it_ значение it.it_
3109 Возвращает *this
```

<a id="sym-1711338"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3114 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 3114–3117

```
3115 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3116 Возвращает it_ == it.it_
```

<a id="sym-1711339"></a>

## boost::numeric::ublas::matrix_range::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3119 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 3119–3122

```
3120 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3121 Возвращает it_ < it.it_
```

<a id="sym-1711340"></a>

## boost::numeric::ublas::matrix_range::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3130 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_range::begin2() const
```

AST · строки 3130–3132

```
3131 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711341"></a>

## boost::numeric::ublas::matrix_range::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3134 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_range::cbegin2() const
```

AST · строки 3134–3136

```
3135 Возвращает begin2 ()
```

<a id="sym-1711342"></a>

## boost::numeric::ublas::matrix_range::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3138 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_range::end2() const
```

AST · строки 3138–3140

```
3139 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1711343"></a>

## boost::numeric::ublas::matrix_range::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3142 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_range::cend2() const
```

AST · строки 3142–3144

```
3143 Возвращает end2 ()
```

<a id="sym-1711344"></a>

## boost::numeric::ublas::matrix_range::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3161 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::iterator2::iterator2()
```

AST · строки 3161–3162

```
3161 Инициализирует — : container_reference<self_type> (), it_ ()
3162 Пустое тело функции.
```

<a id="sym-1711345"></a>

## boost::numeric::ublas::matrix_range::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3164 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_range::iterator2::iterator2(self_type & mr,const subiterator2_type & it)
```

AST · строки 3164–3165

```
3164 Инициализирует — : container_reference<self_type> (mr), it_ (it)
3165 Пустое тело функции.
```

<a id="sym-1711346"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3169 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_range::iterator2::operator ++()
```

Границы Ctags · строки 3169–3172

```
3170 Операция — ++ it_
3171 Возвращает *this
```

<a id="sym-1711347"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3174 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_range::iterator2::operator --()
```

Границы Ctags · строки 3174–3177

```
3175 Операция — -- it_
3176 Возвращает *this
```

<a id="sym-1711348"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3179 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_range::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 3179–3182

```
3180 Обновляет it_ операцией += с n
3181 Возвращает *this
```

<a id="sym-1711349"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3184 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_range::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 3184–3187

```
3185 Обновляет it_ операцией -= с n
3186 Возвращает *this
```

<a id="sym-1711350"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3189 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_range::iterator2::operator -(const iterator2 & it) const
```

AST · строки 3189–3192

```
3190 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3191 Возвращает it_ - it.it_
```

<a id="sym-1711351"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3196 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_range::iterator2::operator *() const
```

AST · строки 3196–3198

```
3197 Возвращает *it_
```

<a id="sym-1711352"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3200 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_range::iterator2::operator [] (difference_type n) const
```

AST · строки 3200–3202

```
3201 Возвращает *(*this + n)
```

<a id="sym-1711353"></a>

## boost::numeric::ublas::matrix_range::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3209 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix_range::iterator2::begin() const
```

AST · строки 3209–3212

```
3210 Объявляет — self_type &mr = (*this) ();
3211 Возвращает mr.find1 (1, 0, index2 ())
```

<a id="sym-1711354"></a>

## boost::numeric::ublas::matrix_range::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3217 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix_range::iterator2::end() const
```

AST · строки 3217–3220

```
3218 Объявляет — self_type &mr = (*this) ();
3219 Возвращает mr.find1 (1, mr.size1 (), index2 ())
```

<a id="sym-1711355"></a>

## boost::numeric::ublas::matrix_range::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3225 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix_range::iterator2::rbegin() const
```

AST · строки 3225–3227

```
3226 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1711356"></a>

## boost::numeric::ublas::matrix_range::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3232 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix_range::iterator2::rend() const
```

AST · строки 3232–3234

```
3233 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1711357"></a>

## boost::numeric::ublas::matrix_range::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3239 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::iterator2::index1() const
```

AST · строки 3239–3241

```
3240 Возвращает it_.index1 () - (*this) ().start1 ()
```

<a id="sym-1711358"></a>

## boost::numeric::ublas::matrix_range::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3243 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_range::iterator2::index2() const
```

AST · строки 3243–3245

```
3244 Возвращает it_.index2 () - (*this) ().start2 ()
```

<a id="sym-1711359"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3249 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_range::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 3249–3253

```
3250 Вызывает container_reference<self_type>::assign (&it ())
3251 Записывает в it_ значение it.it_
3252 Возвращает *this
```

<a id="sym-1711360"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3257 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 3257–3260

```
3258 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3259 Возвращает it_ == it.it_
```

<a id="sym-1711361"></a>

## boost::numeric::ublas::matrix_range::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3262 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_range::iterator2::operator <(const iterator2 & it) const
```

AST · строки 3262–3265

```
3263 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3264 Возвращает it_ < it.it_
```

<a id="sym-1711362"></a>

## boost::numeric::ublas::matrix_range::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3275 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_range::begin2()
```

AST · строки 3275–3277

```
3276 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711363"></a>

## boost::numeric::ublas::matrix_range::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3279 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_range::end2()
```

AST · строки 3279–3281

```
3280 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1711364"></a>

## boost::numeric::ublas::matrix_range::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3286 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_range::rbegin1() const
```

AST · строки 3286–3288

```
3287 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1711365"></a>

## boost::numeric::ublas::matrix_range::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3290 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_range::crbegin1() const
```

AST · строки 3290–3292

```
3291 Возвращает rbegin1 ()
```

<a id="sym-1711366"></a>

## boost::numeric::ublas::matrix_range::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3294 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_range::rend1() const
```

AST · строки 3294–3296

```
3295 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1711367"></a>

## boost::numeric::ublas::matrix_range::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3298 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_range::crend1() const
```

AST · строки 3298–3300

```
3299 Возвращает rend1 ()
```

<a id="sym-1711368"></a>

## boost::numeric::ublas::matrix_range::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3303 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_range::rbegin1()
```

AST · строки 3303–3305

```
3304 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1711369"></a>

## boost::numeric::ublas::matrix_range::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3307 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_range::rend1()
```

AST · строки 3307–3309

```
3308 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1711370"></a>

## boost::numeric::ublas::matrix_range::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3312 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_range::rbegin2() const
```

AST · строки 3312–3314

```
3313 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1711371"></a>

## boost::numeric::ublas::matrix_range::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3316 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_range::crbegin2() const
```

AST · строки 3316–3318

```
3317 Возвращает rbegin2 ()
```

<a id="sym-1711372"></a>

## boost::numeric::ublas::matrix_range::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3320 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_range::rend2() const
```

AST · строки 3320–3322

```
3321 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1711373"></a>

## boost::numeric::ublas::matrix_range::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3324 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_range::crend2() const
```

AST · строки 3324–3326

```
3325 Возвращает rend2 ()
```

<a id="sym-1711374"></a>

## boost::numeric::ublas::matrix_range::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3329 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_range::rbegin2()
```

AST · строки 3329–3331

```
3330 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1711375"></a>

## boost::numeric::ublas::matrix_range::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3333 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_range::rend2()
```

AST · строки 3333–3335

```
3334 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1711376"></a>

## boost::numeric::ublas::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3346 · function

```
BOOST_UBLAS_INLINE matrix_range<M> boost::numeric::ublas::subrange(M & data,typename M::size_type start1,typename M::size_type stop1,typename M::size_type start2,typename M::size_type stop2)
```

AST · строки 3346–3349

```
3347 Операция — typedef basic_range<typename M::size_type, typename M::difference_type> range_type;
3348 Возвращает matrix_range<M> (data, range_type (start1, stop1), range_type (start2, stop2))
```

<a id="sym-1711377"></a>

## boost::numeric::ublas::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3352 · function

```
BOOST_UBLAS_INLINE matrix_range<const M> boost::numeric::ublas::subrange(const M & data,typename M::size_type start1,typename M::size_type stop1,typename M::size_type start2,typename M::size_type stop2)
```

AST · строки 3352–3355

```
3353 Операция — typedef basic_range<typename M::size_type, typename M::difference_type> range_type;
3354 Возвращает matrix_range<const M> (data, range_type (start1, stop1), range_type (start2, stop2))
```

<a id="sym-1711378"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3360 · function

```
BOOST_UBLAS_INLINE matrix_range<M> boost::numeric::ublas::project(M & data,const typename matrix_range<M>::range_type & r1,const typename matrix_range<M>::range_type & r2)
```

AST · строки 3360–3362

```
3361 Возвращает matrix_range<M> (data, r1, r2)
```

<a id="sym-1711379"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3365 · function

```
BOOST_UBLAS_INLINE const matrix_range<const M> boost::numeric::ublas::project(const M & data,const typename matrix_range<M>::range_type & r1,const typename matrix_range<M>::range_type & r2)
```

AST · строки 3365–3368

```
3367 Возвращает matrix_range<const M> (data, r1, r2)
```

<a id="sym-1711380"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3371 · function

```
BOOST_UBLAS_INLINE matrix_range<M> boost::numeric::ublas::project(matrix_range<M> & data,const typename matrix_range<M>::range_type & r1,const typename matrix_range<M>::range_type & r2)
```

AST · строки 3371–3373

```
3372 Возвращает data.project (r1, r2)
```

<a id="sym-1711381"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3376 · function

```
BOOST_UBLAS_INLINE const matrix_range<M> boost::numeric::ublas::project(const matrix_range<M> & data,const typename matrix_range<M>::range_type & r1,const typename matrix_range<M>::range_type & r2)
```

AST · строки 3376–3378

```
3377 Возвращает data.project (r1, r2)
```

<a id="sym-1711382"></a>

## boost::numeric::ublas::matrix_slice::matrix_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3426 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::matrix_slice(matrix_type & data,const slice_type & s1,const slice_type & s2)
```

AST · строки 3426–3433

```
3426 Инициализирует — : data_ (data), s1_ (s1.preprocess (data.size1 ())), s2_ (s2.preprocess (data.size2 ()))
3427 Пустое тело функции.
```

<a id="sym-1711383"></a>

## boost::numeric::ublas::matrix_slice::matrix_slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3435 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::matrix_slice(const matrix_closure_type & data,const slice_type & s1,const slice_type & s2,int)
```

AST · строки 3435–3442

```
3435 Инициализирует — : data_ (data), s1_ (s1.preprocess (data.size1 ())), s2_ (s2.preprocess (data.size2 ()))
3436 Пустое тело функции.
```

<a id="sym-1711384"></a>

## boost::numeric::ublas::matrix_slice::start1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3446 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::start1() const
```

AST · строки 3446–3448

```
3447 Возвращает s1_.start ()
```

<a id="sym-1711385"></a>

## boost::numeric::ublas::matrix_slice::start2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3450 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::start2() const
```

AST · строки 3450–3452

```
3451 Возвращает s2_.start ()
```

<a id="sym-1711386"></a>

## boost::numeric::ublas::matrix_slice::stride1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3454 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_slice::stride1() const
```

AST · строки 3454–3456

```
3455 Возвращает s1_.stride ()
```

<a id="sym-1711387"></a>

## boost::numeric::ublas::matrix_slice::stride2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3458 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_slice::stride2() const
```

AST · строки 3458–3460

```
3459 Возвращает s2_.stride ()
```

<a id="sym-1711388"></a>

## boost::numeric::ublas::matrix_slice::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3462 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::size1() const
```

AST · строки 3462–3464

```
3463 Возвращает s1_.size ()
```

<a id="sym-1711389"></a>

## boost::numeric::ublas::matrix_slice::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3466 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::size2() const
```

AST · строки 3466–3468

```
3467 Возвращает s2_.size ()
```

<a id="sym-1711390"></a>

## boost::numeric::ublas::matrix_slice::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3472 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_slice::data() const
```

Границы Ctags · строки 3472–3474

```
3473 Возвращает data_
```

<a id="sym-1711391"></a>

## boost::numeric::ublas::matrix_slice::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3476 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_slice::data()
```

Границы Ctags · строки 3476–3478

```
3477 Возвращает data_
```

<a id="sym-1711392"></a>

## boost::numeric::ublas::matrix_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3483 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_slice::operator () (size_type i,size_type j) const
```

AST · строки 3483–3485

```
3484 Возвращает data_ (s1_ (i), s2_ (j))
```

<a id="sym-1711393"></a>

## boost::numeric::ublas::matrix_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3487 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_slice::operator () (size_type i,size_type j)
```

AST · строки 3487–3489

```
3488 Возвращает data_ (s1_ (i), s2_ (j))
```

<a id="sym-1711394"></a>

## boost::numeric::ublas::matrix_slice::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3492 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_slice::operator () (size_type i,size_type j) const
```

AST · строки 3492–3494

```
3493 Возвращает data_ (s1_ (i), s2_ (j))
```

<a id="sym-1711395"></a>

## boost::numeric::ublas::matrix_slice::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3501 · function

```
BOOST_UBLAS_INLINE matrix_slice<matrix_type> boost::numeric::ublas::matrix_slice::project(const range_type & r1,const range_type & r2) const
```

AST · строки 3501–3503

```
3502 Возвращает matrix_slice<matrix_type> (data_, s1_.compose (r1.preprocess (data_.size1 ())), s2_.compose (r2.preprocess (data_.size2 ())), 0)
```

<a id="sym-1711396"></a>

## boost::numeric::ublas::matrix_slice::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3505 · function

```
BOOST_UBLAS_INLINE matrix_slice<matrix_type> boost::numeric::ublas::matrix_slice::project(const slice_type & s1,const slice_type & s2) const
```

AST · строки 3505–3507

```
3506 Возвращает matrix_slice<matrix_type> (data_, s1_.compose (s1.preprocess (data_.size1 ())), s2_.compose (s2.preprocess (data_.size2 ())), 0)
```

<a id="sym-1711397"></a>

## boost::numeric::ublas::matrix_slice::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3511 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::operator =(const matrix_slice & ms)
```

Границы Ctags · строки 3511–3514

```
3512 Вызывает matrix_assign<scalar_assign> (*this, ms)
3513 Возвращает *this
```

<a id="sym-1711398"></a>

## boost::numeric::ublas::matrix_slice::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3516 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::assign_temporary(matrix_slice & ms)
```

Границы Ctags · строки 3516–3518

```
3517 Возвращает *this = ms
```

<a id="sym-1711399"></a>

## boost::numeric::ublas::matrix_slice::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3521 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 3521–3524

```
3522 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (ae))
3523 Возвращает *this
```

<a id="sym-1711400"></a>

## boost::numeric::ublas::matrix_slice::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3527 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3527–3530

```
3528 Вызывает matrix_assign<scalar_assign> (*this, ae)
3529 Возвращает *this
```

<a id="sym-1711401"></a>

## boost::numeric::ublas::matrix_slice::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3533 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 3533–3536

```
3534 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (*this + ae))
3535 Возвращает *this
```

<a id="sym-1711402"></a>

## boost::numeric::ublas::matrix_slice::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3539 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3539–3542

```
3540 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
3541 Возвращает *this
```

<a id="sym-1711403"></a>

## boost::numeric::ublas::matrix_slice::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3545 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 3545–3548

```
3546 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (*this - ae))
3547 Возвращает *this
```

<a id="sym-1711404"></a>

## boost::numeric::ublas::matrix_slice::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3551 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3551–3554

```
3552 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
3553 Возвращает *this
```

<a id="sym-1711405"></a>

## boost::numeric::ublas::matrix_slice::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3557 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::operator *=(const AT & at)
```

Границы Ctags · строки 3557–3560

```
3558 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
3559 Возвращает *this
```

<a id="sym-1711406"></a>

## boost::numeric::ublas::matrix_slice::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3563 · function

```
BOOST_UBLAS_INLINE matrix_slice & boost::numeric::ublas::matrix_slice::operator /=(const AT & at)
```

Границы Ctags · строки 3563–3566

```
3564 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
3565 Возвращает *this
```

<a id="sym-1711407"></a>

## boost::numeric::ublas::matrix_slice::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3570 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::same_closure(const matrix_slice & ms) const
```

AST · строки 3570–3572

```
3571 Возвращает (*this).data_.same_closure (ms.data_)
```

<a id="sym-1711408"></a>

## boost::numeric::ublas::matrix_slice::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3576 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::operator ==(const matrix_slice & ms) const
```

AST · строки 3576–3578

```
3577 Возвращает (*this).data_ == ms.data_ && s1_ == ms.s1_ && s2_ == ms.s2_
```

<a id="sym-1711409"></a>

## boost::numeric::ublas::matrix_slice::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3582 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_slice::swap(matrix_slice ms)
```

AST · строки 3582–3588

```
3583 Если (this != &ms)
3584   Вызывает BOOST_UBLAS_CHECK (size1 () == ms.size1 (), bad_size ())
3585   Вызывает BOOST_UBLAS_CHECK (size2 () == ms.size2 (), bad_size ())
3586   Вызывает matrix_swap<scalar_swap> (*this, ms)
```

<a id="sym-1711410"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3590 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_slice ms1,matrix_slice ms2)
```

AST · строки 3590–3592

```
3591 Вызывает ms1.swap (ms2)
```

<a id="sym-1711411"></a>

## boost::numeric::ublas::matrix_slice::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3625 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_slice::find1(int,size_type i,size_type j) const
```

AST · строки 3625–3631

```
3626 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3627   Возвращает const_iterator1 (*this, i, j)
3628   Ветка препроцессора — #else
3629     Возвращает const_iterator1 (*this, s1_.begin () + i, s2_.begin () + j)
```

<a id="sym-1711412"></a>

## boost::numeric::ublas::matrix_slice::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3633 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_slice::find1(int,size_type i,size_type j)
```

AST · строки 3633–3639

```
3634 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3635   Возвращает iterator1 (*this, i, j)
3636   Ветка препроцессора — #else
3637     Возвращает iterator1 (*this, s1_.begin () + i, s2_.begin () + j)
```

<a id="sym-1711413"></a>

## boost::numeric::ublas::matrix_slice::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3641 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_slice::find2(int,size_type i,size_type j) const
```

AST · строки 3641–3647

```
3642 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3643   Возвращает const_iterator2 (*this, i, j)
3644   Ветка препроцессора — #else
3645     Возвращает const_iterator2 (*this, s1_.begin () + i, s2_.begin () + j)
```

<a id="sym-1711414"></a>

## boost::numeric::ublas::matrix_slice::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3649 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_slice::find2(int,size_type i,size_type j)
```

AST · строки 3649–3655

```
3650 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
3651   Возвращает iterator2 (*this, i, j)
3652   Ветка препроцессора — #else
3653     Возвращает iterator2 (*this, s1_.begin () + i, s2_.begin () + j)
```

<a id="sym-1711415"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3674 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::const_iterator1::const_iterator1()
```

AST · строки 3674–3675

```
3674 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
3675 Пустое тело функции.
```

<a id="sym-1711416"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3677 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::const_iterator1::const_iterator1(const self_type & ms,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 3677–3678

```
3677 Инициализирует — : container_const_reference<self_type> (ms), it1_ (it1), it2_ (it2)
3678 Пустое тело функции.
```

<a id="sym-1711417"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3680 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 3680–3681

```
3680 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
3681 Пустое тело функции.
```

<a id="sym-1711418"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3685 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_slice::const_iterator1::operator ++()
```

Границы Ctags · строки 3685–3688

```
3686 Операция — ++ it1_
3687 Возвращает *this
```

<a id="sym-1711419"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3690 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_slice::const_iterator1::operator --()
```

Границы Ctags · строки 3690–3693

```
3691 Операция — -- it1_
3692 Возвращает *this
```

<a id="sym-1711420"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3695 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_slice::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 3695–3698

```
3696 Обновляет it1_ операцией += с n
3697 Возвращает *this
```

<a id="sym-1711421"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3700 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_slice::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 3700–3703

```
3701 Обновляет it1_ операцией -= с n
3702 Возвращает *this
```

<a id="sym-1711422"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3705 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_slice::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 3705–3709

```
3706 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3707 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
3708 Возвращает it1_ - it.it1_
```

<a id="sym-1711423"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3713 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_slice::const_iterator1::operator *() const
```

AST · строки 3713–3716

```
3715 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711424"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3718 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_slice::const_iterator1::operator [] (difference_type n) const
```

AST · строки 3718–3720

```
3719 Возвращает *(*this + n)
```

<a id="sym-1711425"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3727 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::begin() const
```

AST · строки 3727–3729

```
3728 Возвращает const_iterator2 ((*this) (), it1_, it2_ ().begin ())
```

<a id="sym-1711426"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3734 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::cbegin() const
```

AST · строки 3734–3736

```
3735 Возвращает begin ()
```

<a id="sym-1711427"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3741 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::end() const
```

AST · строки 3741–3743

```
3742 Возвращает const_iterator2 ((*this) (), it1_, it2_ ().end ())
```

<a id="sym-1711428"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3748 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::cend() const
```

AST · строки 3748–3750

```
3749 Возвращает end ()
```

<a id="sym-1711429"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3755 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::rbegin() const
```

AST · строки 3755–3757

```
3756 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1711430"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3762 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::crbegin() const
```

AST · строки 3762–3764

```
3763 Возвращает rbegin ()
```

<a id="sym-1711431"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3769 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::rend() const
```

AST · строки 3769–3771

```
3770 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1711432"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3776 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_slice::const_iterator1::crend() const
```

AST · строки 3776–3778

```
3777 Возвращает rend ()
```

<a id="sym-1711433"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3783 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::const_iterator1::index1() const
```

AST · строки 3783–3785

```
3784 Возвращает it1_.index ()
```

<a id="sym-1711434"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3787 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::const_iterator1::index2() const
```

AST · строки 3787–3789

```
3788 Возвращает it2_.index ()
```

<a id="sym-1711435"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3793 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_slice::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 3793–3798

```
3794 Вызывает container_const_reference<self_type>::assign (&it ())
3795 Записывает в it1_ значение it.it1_
3796 Записывает в it2_ значение it.it2_
3797 Возвращает *this
```

<a id="sym-1711436"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3802 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 3802–3806

```
3803 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3804 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
3805 Возвращает it1_ == it.it1_
```

<a id="sym-1711437"></a>

## boost::numeric::ublas::matrix_slice::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3808 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 3808–3812

```
3809 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3810 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
3811 Возвращает it1_ < it.it1_
```

<a id="sym-1711438"></a>

## boost::numeric::ublas::matrix_slice::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3821 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_slice::begin1() const
```

AST · строки 3821–3823

```
3822 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711439"></a>

## boost::numeric::ublas::matrix_slice::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3825 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_slice::cbegin1() const
```

AST · строки 3825–3827

```
3826 Возвращает begin1 ()
```

<a id="sym-1711440"></a>

## boost::numeric::ublas::matrix_slice::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3829 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_slice::end1() const
```

AST · строки 3829–3831

```
3830 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1711441"></a>

## boost::numeric::ublas::matrix_slice::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3833 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_slice::cend1() const
```

AST · строки 3833–3835

```
3834 Возвращает end1 ()
```

<a id="sym-1711442"></a>

## boost::numeric::ublas::matrix_slice::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3852 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::iterator1::iterator1()
```

AST · строки 3852–3853

```
3852 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
3853 Пустое тело функции.
```

<a id="sym-1711443"></a>

## boost::numeric::ublas::matrix_slice::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3855 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::iterator1::iterator1(self_type & ms,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 3855–3856

```
3855 Инициализирует — : container_reference<self_type> (ms), it1_ (it1), it2_ (it2)
3856 Пустое тело функции.
```

<a id="sym-1711444"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3860 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_slice::iterator1::operator ++()
```

Границы Ctags · строки 3860–3863

```
3861 Операция — ++ it1_
3862 Возвращает *this
```

<a id="sym-1711445"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3865 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_slice::iterator1::operator --()
```

Границы Ctags · строки 3865–3868

```
3866 Операция — -- it1_
3867 Возвращает *this
```

<a id="sym-1711446"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3870 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_slice::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 3870–3873

```
3871 Обновляет it1_ операцией += с n
3872 Возвращает *this
```

<a id="sym-1711447"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3875 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_slice::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 3875–3878

```
3876 Обновляет it1_ операцией -= с n
3877 Возвращает *this
```

<a id="sym-1711448"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3880 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_slice::iterator1::operator -(const iterator1 & it) const
```

AST · строки 3880–3884

```
3881 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3882 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
3883 Возвращает it1_ - it.it1_
```

<a id="sym-1711449"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3888 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_slice::iterator1::operator *() const
```

AST · строки 3888–3891

```
3890 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711450"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3893 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_slice::iterator1::operator [] (difference_type n) const
```

AST · строки 3893–3895

```
3894 Возвращает *(*this + n)
```

<a id="sym-1711451"></a>

## boost::numeric::ublas::matrix_slice::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3902 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix_slice::iterator1::begin() const
```

AST · строки 3902–3904

```
3903 Возвращает iterator2 ((*this) (), it1_, it2_ ().begin ())
```

<a id="sym-1711452"></a>

## boost::numeric::ublas::matrix_slice::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3909 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix_slice::iterator1::end() const
```

AST · строки 3909–3911

```
3910 Возвращает iterator2 ((*this) (), it1_, it2_ ().end ())
```

<a id="sym-1711453"></a>

## boost::numeric::ublas::matrix_slice::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3916 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix_slice::iterator1::rbegin() const
```

AST · строки 3916–3918

```
3917 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1711454"></a>

## boost::numeric::ublas::matrix_slice::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3923 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix_slice::iterator1::rend() const
```

AST · строки 3923–3925

```
3924 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1711455"></a>

## boost::numeric::ublas::matrix_slice::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3930 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::iterator1::index1() const
```

AST · строки 3930–3932

```
3931 Возвращает it1_.index ()
```

<a id="sym-1711456"></a>

## boost::numeric::ublas::matrix_slice::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3934 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::iterator1::index2() const
```

AST · строки 3934–3936

```
3935 Возвращает it2_.index ()
```

<a id="sym-1711457"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3940 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_slice::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 3940–3945

```
3941 Вызывает container_reference<self_type>::assign (&it ())
3942 Записывает в it1_ значение it.it1_
3943 Записывает в it2_ значение it.it2_
3944 Возвращает *this
```

<a id="sym-1711458"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3949 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 3949–3953

```
3950 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3951 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
3952 Возвращает it1_ == it.it1_
```

<a id="sym-1711459"></a>

## boost::numeric::ublas::matrix_slice::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3955 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::iterator1::operator <(const iterator1 & it) const
```

AST · строки 3955–3959

```
3956 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
3957 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
3958 Возвращает it1_ < it.it1_
```

<a id="sym-1711460"></a>

## boost::numeric::ublas::matrix_slice::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3970 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_slice::begin1()
```

AST · строки 3970–3972

```
3971 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711461"></a>

## boost::numeric::ublas::matrix_slice::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3974 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_slice::end1()
```

AST · строки 3974–3976

```
3975 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1711462"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3993 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::const_iterator2::const_iterator2()
```

AST · строки 3993–3994

```
3993 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
3994 Пустое тело функции.
```

<a id="sym-1711463"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3996 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::const_iterator2::const_iterator2(const self_type & ms,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 3996–3997

```
3996 Инициализирует — : container_const_reference<self_type> (ms), it1_ (it1), it2_ (it2)
3997 Пустое тело функции.
```

<a id="sym-1711464"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 3999 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 3999–4000

```
3999 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
4000 Пустое тело функции.
```

<a id="sym-1711465"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4004 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_slice::const_iterator2::operator ++()
```

Границы Ctags · строки 4004–4007

```
4005 Операция — ++ it2_
4006 Возвращает *this
```

<a id="sym-1711466"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4009 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_slice::const_iterator2::operator --()
```

Границы Ctags · строки 4009–4012

```
4010 Операция — -- it2_
4011 Возвращает *this
```

<a id="sym-1711467"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4014 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_slice::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 4014–4017

```
4015 Обновляет it2_ операцией += с n
4016 Возвращает *this
```

<a id="sym-1711468"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4019 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_slice::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 4019–4022

```
4020 Обновляет it2_ операцией -= с n
4021 Возвращает *this
```

<a id="sym-1711469"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4024 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_slice::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 4024–4028

```
4025 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4026 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4027 Возвращает it2_ - it.it2_
```

<a id="sym-1711470"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4032 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_slice::const_iterator2::operator *() const
```

AST · строки 4032–4035

```
4034 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711471"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4037 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_slice::const_iterator2::operator [] (difference_type n) const
```

AST · строки 4037–4039

```
4038 Возвращает *(*this + n)
```

<a id="sym-1711472"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4046 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::begin() const
```

AST · строки 4046–4048

```
4047 Возвращает const_iterator1 ((*this) (), it1_ ().begin (), it2_)
```

<a id="sym-1711473"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4053 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::cbegin() const
```

AST · строки 4053–4055

```
4054 Возвращает begin ()
```

<a id="sym-1711474"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4060 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::end() const
```

AST · строки 4060–4062

```
4061 Возвращает const_iterator1 ((*this) (), it1_ ().end (), it2_)
```

<a id="sym-1711475"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4067 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::cend() const
```

AST · строки 4067–4069

```
4068 Возвращает end ()
```

<a id="sym-1711476"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4074 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::rbegin() const
```

AST · строки 4074–4076

```
4075 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1711477"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4081 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::crbegin() const
```

AST · строки 4081–4083

```
4082 Возвращает rbegin ()
```

<a id="sym-1711478"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4088 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::rend() const
```

AST · строки 4088–4090

```
4089 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1711479"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4095 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_slice::const_iterator2::crend() const
```

AST · строки 4095–4097

```
4096 Возвращает rend ()
```

<a id="sym-1711480"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4102 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::const_iterator2::index1() const
```

AST · строки 4102–4104

```
4103 Возвращает it1_.index ()
```

<a id="sym-1711481"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4106 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::const_iterator2::index2() const
```

AST · строки 4106–4108

```
4107 Возвращает it2_.index ()
```

<a id="sym-1711482"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4112 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_slice::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 4112–4117

```
4113 Вызывает container_const_reference<self_type>::assign (&it ())
4114 Записывает в it1_ значение it.it1_
4115 Записывает в it2_ значение it.it2_
4116 Возвращает *this
```

<a id="sym-1711483"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4121 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 4121–4125

```
4122 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4123 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4124 Возвращает it2_ == it.it2_
```

<a id="sym-1711484"></a>

## boost::numeric::ublas::matrix_slice::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4127 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 4127–4131

```
4128 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4129 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4130 Возвращает it2_ < it.it2_
```

<a id="sym-1711485"></a>

## boost::numeric::ublas::matrix_slice::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4140 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_slice::begin2() const
```

AST · строки 4140–4142

```
4141 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711486"></a>

## boost::numeric::ublas::matrix_slice::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4144 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_slice::cbegin2() const
```

AST · строки 4144–4146

```
4145 Возвращает begin2 ()
```

<a id="sym-1711487"></a>

## boost::numeric::ublas::matrix_slice::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4148 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_slice::end2() const
```

AST · строки 4148–4150

```
4149 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1711488"></a>

## boost::numeric::ublas::matrix_slice::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4152 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_slice::cend2() const
```

AST · строки 4152–4154

```
4153 Возвращает end2 ()
```

<a id="sym-1711489"></a>

## boost::numeric::ublas::matrix_slice::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4171 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::iterator2::iterator2()
```

AST · строки 4171–4172

```
4171 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
4172 Пустое тело функции.
```

<a id="sym-1711490"></a>

## boost::numeric::ublas::matrix_slice::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4174 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_slice::iterator2::iterator2(self_type & ms,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 4174–4175

```
4174 Инициализирует — : container_reference<self_type> (ms), it1_ (it1), it2_ (it2)
4175 Пустое тело функции.
```

<a id="sym-1711491"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4179 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_slice::iterator2::operator ++()
```

Границы Ctags · строки 4179–4182

```
4180 Операция — ++ it2_
4181 Возвращает *this
```

<a id="sym-1711492"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4184 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_slice::iterator2::operator --()
```

Границы Ctags · строки 4184–4187

```
4185 Операция — -- it2_
4186 Возвращает *this
```

<a id="sym-1711493"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4189 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_slice::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 4189–4192

```
4190 Обновляет it2_ операцией += с n
4191 Возвращает *this
```

<a id="sym-1711494"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4194 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_slice::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 4194–4197

```
4195 Обновляет it2_ операцией -= с n
4196 Возвращает *this
```

<a id="sym-1711495"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4199 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_slice::iterator2::operator -(const iterator2 & it) const
```

AST · строки 4199–4203

```
4200 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4201 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4202 Возвращает it2_ - it.it2_
```

<a id="sym-1711496"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4207 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_slice::iterator2::operator *() const
```

AST · строки 4207–4210

```
4209 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711497"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4212 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_slice::iterator2::operator [] (difference_type n) const
```

AST · строки 4212–4214

```
4213 Возвращает *(*this + n)
```

<a id="sym-1711498"></a>

## boost::numeric::ublas::matrix_slice::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4221 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix_slice::iterator2::begin() const
```

AST · строки 4221–4223

```
4222 Возвращает iterator1 ((*this) (), it1_ ().begin (), it2_)
```

<a id="sym-1711499"></a>

## boost::numeric::ublas::matrix_slice::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4228 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix_slice::iterator2::end() const
```

AST · строки 4228–4230

```
4229 Возвращает iterator1 ((*this) (), it1_ ().end (), it2_)
```

<a id="sym-1711500"></a>

## boost::numeric::ublas::matrix_slice::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4235 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix_slice::iterator2::rbegin() const
```

AST · строки 4235–4237

```
4236 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1711501"></a>

## boost::numeric::ublas::matrix_slice::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4242 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix_slice::iterator2::rend() const
```

AST · строки 4242–4244

```
4243 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1711502"></a>

## boost::numeric::ublas::matrix_slice::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4249 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::iterator2::index1() const
```

AST · строки 4249–4251

```
4250 Возвращает it1_.index ()
```

<a id="sym-1711503"></a>

## boost::numeric::ublas::matrix_slice::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4253 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_slice::iterator2::index2() const
```

AST · строки 4253–4255

```
4254 Возвращает it2_.index ()
```

<a id="sym-1711504"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4259 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_slice::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 4259–4264

```
4260 Вызывает container_reference<self_type>::assign (&it ())
4261 Записывает в it1_ значение it.it1_
4262 Записывает в it2_ значение it.it2_
4263 Возвращает *this
```

<a id="sym-1711505"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4268 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 4268–4272

```
4269 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4270 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4271 Возвращает it2_ == it.it2_
```

<a id="sym-1711506"></a>

## boost::numeric::ublas::matrix_slice::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4274 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_slice::iterator2::operator <(const iterator2 & it) const
```

AST · строки 4274–4278

```
4275 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4276 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
4277 Возвращает it2_ < it.it2_
```

<a id="sym-1711507"></a>

## boost::numeric::ublas::matrix_slice::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4289 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_slice::begin2()
```

AST · строки 4289–4291

```
4290 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711508"></a>

## boost::numeric::ublas::matrix_slice::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4293 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_slice::end2()
```

AST · строки 4293–4295

```
4294 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1711509"></a>

## boost::numeric::ublas::matrix_slice::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4300 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_slice::rbegin1() const
```

AST · строки 4300–4302

```
4301 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1711510"></a>

## boost::numeric::ublas::matrix_slice::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4304 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_slice::crbegin1() const
```

AST · строки 4304–4306

```
4305 Возвращает rbegin1 ()
```

<a id="sym-1711511"></a>

## boost::numeric::ublas::matrix_slice::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4308 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_slice::rend1() const
```

AST · строки 4308–4310

```
4309 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1711512"></a>

## boost::numeric::ublas::matrix_slice::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4312 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_slice::crend1() const
```

AST · строки 4312–4314

```
4313 Возвращает rend1 ()
```

<a id="sym-1711513"></a>

## boost::numeric::ublas::matrix_slice::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4317 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_slice::rbegin1()
```

AST · строки 4317–4319

```
4318 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1711514"></a>

## boost::numeric::ublas::matrix_slice::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4321 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_slice::rend1()
```

AST · строки 4321–4323

```
4322 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1711515"></a>

## boost::numeric::ublas::matrix_slice::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4326 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_slice::rbegin2() const
```

AST · строки 4326–4328

```
4327 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1711516"></a>

## boost::numeric::ublas::matrix_slice::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4330 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_slice::crbegin2() const
```

AST · строки 4330–4332

```
4331 Возвращает rbegin2 ()
```

<a id="sym-1711517"></a>

## boost::numeric::ublas::matrix_slice::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4334 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_slice::rend2() const
```

AST · строки 4334–4336

```
4335 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1711518"></a>

## boost::numeric::ublas::matrix_slice::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4338 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_slice::crend2() const
```

AST · строки 4338–4340

```
4339 Возвращает rend2 ()
```

<a id="sym-1711519"></a>

## boost::numeric::ublas::matrix_slice::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4343 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_slice::rbegin2()
```

AST · строки 4343–4345

```
4344 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1711520"></a>

## boost::numeric::ublas::matrix_slice::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4347 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_slice::rend2()
```

AST · строки 4347–4349

```
4348 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1711521"></a>

## boost::numeric::ublas::subslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4360 · function

```
BOOST_UBLAS_INLINE matrix_slice<M> boost::numeric::ublas::subslice(M & data,typename M::size_type start1,typename M::difference_type stride1,typename M::size_type size1,typename M::size_type start2,typename M::difference_type stride2,typename M::size_type size2)
```

AST · строки 4360–4363

```
4361 Операция — typedef basic_slice<typename M::size_type, typename M::difference_type> slice_type;
4362 Возвращает matrix_slice<M> (data, slice_type (start1, stride1, size1), slice_type (start2, stride2, size2))
```

<a id="sym-1711522"></a>

## boost::numeric::ublas::subslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4366 · function

```
BOOST_UBLAS_INLINE matrix_slice<const M> boost::numeric::ublas::subslice(const M & data,typename M::size_type start1,typename M::difference_type stride1,typename M::size_type size1,typename M::size_type start2,typename M::difference_type stride2,typename M::size_type size2)
```

AST · строки 4366–4369

```
4367 Операция — typedef basic_slice<typename M::size_type, typename M::difference_type> slice_type;
4368 Возвращает matrix_slice<const M> (data, slice_type (start1, stride1, size1), slice_type (start2, stride2, size2))
```

<a id="sym-1711523"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4374 · function

```
BOOST_UBLAS_INLINE matrix_slice<M> boost::numeric::ublas::project(M & data,const typename matrix_slice<M>::slice_type & s1,const typename matrix_slice<M>::slice_type & s2)
```

AST · строки 4374–4376

```
4375 Возвращает matrix_slice<M> (data, s1, s2)
```

<a id="sym-1711524"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4379 · function

```
BOOST_UBLAS_INLINE const matrix_slice<const M> boost::numeric::ublas::project(const M & data,const typename matrix_slice<M>::slice_type & s1,const typename matrix_slice<M>::slice_type & s2)
```

AST · строки 4379–4382

```
4381 Возвращает matrix_slice<const M> (data, s1, s2)
```

<a id="sym-1711525"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4386 · function

```
BOOST_UBLAS_INLINE matrix_slice<M> boost::numeric::ublas::project(matrix_slice<M> & data,const typename matrix_range<M>::range_type & r1,const typename matrix_range<M>::range_type & r2)
```

AST · строки 4386–4388

```
4387 Возвращает data.project (r1, r2)
```

<a id="sym-1711526"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4391 · function

```
BOOST_UBLAS_INLINE const matrix_slice<M> boost::numeric::ublas::project(const matrix_slice<M> & data,const typename matrix_range<M>::range_type & r1,const typename matrix_range<M>::range_type & r2)
```

AST · строки 4391–4393

```
4392 Возвращает data.project (r1, r2)
```

<a id="sym-1711527"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4396 · function

```
BOOST_UBLAS_INLINE matrix_slice<M> boost::numeric::ublas::project(matrix_slice<M> & data,const typename matrix_slice<M>::slice_type & s1,const typename matrix_slice<M>::slice_type & s2)
```

AST · строки 4396–4398

```
4397 Возвращает data.project (s1, s2)
```

<a id="sym-1711528"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4401 · function

```
BOOST_UBLAS_INLINE const matrix_slice<M> boost::numeric::ublas::project(const matrix_slice<M> & data,const typename matrix_slice<M>::slice_type & s1,const typename matrix_slice<M>::slice_type & s2)
```

AST · строки 4401–4403

```
4402 Возвращает data.project (s1, s2)
```

<a id="sym-1711529"></a>

## boost::numeric::ublas::matrix_indirect::matrix_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4472 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::matrix_indirect(matrix_type & data,size_type size1,size_type size2)
```

AST · строки 4472–4473

```
4472 Инициализирует — : data_ (data), ia1_ (size1), ia2_ (size2)
4473 Пустое тело функции.
```

<a id="sym-1711530"></a>

## boost::numeric::ublas::matrix_indirect::matrix_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4475 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::matrix_indirect(matrix_type & data,const indirect_array_type & ia1,const indirect_array_type & ia2)
```

AST · строки 4475–4476

```
4475 Инициализирует — : data_ (data), ia1_ (ia1.preprocess (data.size1 ())), ia2_ (ia2.preprocess (data.size2 ()))
4476 Пустое тело функции.
```

<a id="sym-1711531"></a>

## boost::numeric::ublas::matrix_indirect::matrix_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4478 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::matrix_indirect(const matrix_closure_type & data,const indirect_array_type & ia1,const indirect_array_type & ia2,int)
```

AST · строки 4478–4479

```
4478 Инициализирует — : data_ (data), ia1_ (ia1.preprocess (data.size1 ())), ia2_ (ia2.preprocess (data.size2 ()))
4479 Пустое тело функции.
```

<a id="sym-1711532"></a>

## boost::numeric::ublas::matrix_indirect::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4483 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::size1() const
```

AST · строки 4483–4485

```
4484 Возвращает ia1_.size ()
```

<a id="sym-1711533"></a>

## boost::numeric::ublas::matrix_indirect::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4487 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::size2() const
```

AST · строки 4487–4489

```
4488 Возвращает ia2_.size ()
```

<a id="sym-1711534"></a>

## boost::numeric::ublas::matrix_indirect::indirect1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4491 · function

```
BOOST_UBLAS_INLINE const indirect_array_type & boost::numeric::ublas::matrix_indirect::indirect1() const
```

Границы Ctags · строки 4491–4493

```
4492 Возвращает ia1_
```

<a id="sym-1711535"></a>

## boost::numeric::ublas::matrix_indirect::indirect1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4495 · function

```
BOOST_UBLAS_INLINE indirect_array_type & boost::numeric::ublas::matrix_indirect::indirect1()
```

Границы Ctags · строки 4495–4497

```
4496 Возвращает ia1_
```

<a id="sym-1711536"></a>

## boost::numeric::ublas::matrix_indirect::indirect2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4499 · function

```
BOOST_UBLAS_INLINE const indirect_array_type & boost::numeric::ublas::matrix_indirect::indirect2() const
```

Границы Ctags · строки 4499–4501

```
4500 Возвращает ia2_
```

<a id="sym-1711537"></a>

## boost::numeric::ublas::matrix_indirect::indirect2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4503 · function

```
BOOST_UBLAS_INLINE indirect_array_type & boost::numeric::ublas::matrix_indirect::indirect2()
```

Границы Ctags · строки 4503–4505

```
4504 Возвращает ia2_
```

<a id="sym-1711538"></a>

## boost::numeric::ublas::matrix_indirect::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4509 · function

```
BOOST_UBLAS_INLINE const matrix_closure_type & boost::numeric::ublas::matrix_indirect::data() const
```

Границы Ctags · строки 4509–4511

```
4510 Возвращает data_
```

<a id="sym-1711539"></a>

## boost::numeric::ublas::matrix_indirect::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4513 · function

```
BOOST_UBLAS_INLINE matrix_closure_type & boost::numeric::ublas::matrix_indirect::data()
```

Границы Ctags · строки 4513–4515

```
4514 Возвращает data_
```

<a id="sym-1711540"></a>

## boost::numeric::ublas::matrix_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4520 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_indirect::operator () (size_type i,size_type j) const
```

AST · строки 4520–4522

```
4521 Возвращает data_ (ia1_ (i), ia2_ (j))
```

<a id="sym-1711541"></a>

## boost::numeric::ublas::matrix_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4524 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_indirect::operator () (size_type i,size_type j)
```

AST · строки 4524–4526

```
4525 Возвращает data_ (ia1_ (i), ia2_ (j))
```

<a id="sym-1711542"></a>

## boost::numeric::ublas::matrix_indirect::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4529 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_indirect::operator () (size_type i,size_type j) const
```

AST · строки 4529–4531

```
4530 Возвращает data_ (ia1_ (i), ia2_ (j))
```

<a id="sym-1711543"></a>

## boost::numeric::ublas::matrix_indirect::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4538 · function

```
BOOST_UBLAS_INLINE matrix_indirect<matrix_type,indirect_array_type> boost::numeric::ublas::matrix_indirect::project(const range_type & r1,const range_type & r2) const
```

AST · строки 4538–4540

```
4539 Возвращает matrix_indirect<matrix_type, indirect_array_type> (data_, ia1_.compose (r1.preprocess (data_.size1 ())), ia2_.compose (r2.preprocess (data_.size2 ())), 0)
```

<a id="sym-1711544"></a>

## boost::numeric::ublas::matrix_indirect::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4542 · function

```
BOOST_UBLAS_INLINE matrix_indirect<matrix_type,indirect_array_type> boost::numeric::ublas::matrix_indirect::project(const slice_type & s1,const slice_type & s2) const
```

AST · строки 4542–4544

```
4543 Возвращает matrix_indirect<matrix_type, indirect_array_type> (data_, ia1_.compose (s1.preprocess (data_.size1 ())), ia2_.compose (s2.preprocess (data_.size2 ())), 0)
```

<a id="sym-1711545"></a>

## boost::numeric::ublas::matrix_indirect::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4546 · function

```
BOOST_UBLAS_INLINE matrix_indirect<matrix_type,indirect_array_type> boost::numeric::ublas::matrix_indirect::project(const indirect_array_type & ia1,const indirect_array_type & ia2) const
```

AST · строки 4546–4548

```
4547 Возвращает matrix_indirect<matrix_type, indirect_array_type> (data_, ia1_.compose (ia1.preprocess (data_.size1 ())), ia2_.compose (ia2.preprocess (data_.size2 ())), 0)
```

<a id="sym-1711546"></a>

## boost::numeric::ublas::matrix_indirect::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4552 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::operator =(const matrix_indirect & mi)
```

Границы Ctags · строки 4552–4555

```
4553 Вызывает matrix_assign<scalar_assign> (*this, mi)
4554 Возвращает *this
```

<a id="sym-1711547"></a>

## boost::numeric::ublas::matrix_indirect::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4557 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::assign_temporary(matrix_indirect & mi)
```

Границы Ctags · строки 4557–4559

```
4558 Возвращает *this = mi
```

<a id="sym-1711548"></a>

## boost::numeric::ublas::matrix_indirect::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4562 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 4562–4565

```
4563 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (ae))
4564 Возвращает *this
```

<a id="sym-1711549"></a>

## boost::numeric::ublas::matrix_indirect::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4568 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4568–4571

```
4569 Вызывает matrix_assign<scalar_assign> (*this, ae)
4570 Возвращает *this
```

<a id="sym-1711550"></a>

## boost::numeric::ublas::matrix_indirect::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4574 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 4574–4577

```
4575 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (*this + ae))
4576 Возвращает *this
```

<a id="sym-1711551"></a>

## boost::numeric::ublas::matrix_indirect::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4580 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4580–4583

```
4581 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
4582 Возвращает *this
```

<a id="sym-1711552"></a>

## boost::numeric::ublas::matrix_indirect::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4586 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags с фрагментами · строки 4586–4589

```
4587 Вызывает matrix_assign<scalar_assign> (*this, typename matrix_temporary_traits<M>::type (*this - ae))
4588 Возвращает *this
```

<a id="sym-1711553"></a>

## boost::numeric::ublas::matrix_indirect::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4592 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 4592–4595

```
4593 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
4594 Возвращает *this
```

<a id="sym-1711554"></a>

## boost::numeric::ublas::matrix_indirect::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4598 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::operator *=(const AT & at)
```

Границы Ctags · строки 4598–4601

```
4599 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
4600 Возвращает *this
```

<a id="sym-1711555"></a>

## boost::numeric::ublas::matrix_indirect::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4604 · function

```
BOOST_UBLAS_INLINE matrix_indirect & boost::numeric::ublas::matrix_indirect::operator /=(const AT & at)
```

Границы Ctags · строки 4604–4607

```
4605 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
4606 Возвращает *this
```

<a id="sym-1711556"></a>

## boost::numeric::ublas::matrix_indirect::same_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4611 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::same_closure(const matrix_indirect & mi) const
```

AST · строки 4611–4613

```
4612 Возвращает (*this).data_.same_closure (mi.data_)
```

<a id="sym-1711557"></a>

## boost::numeric::ublas::matrix_indirect::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4617 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::operator ==(const matrix_indirect & mi) const
```

AST · строки 4617–4619

```
4618 Возвращает (*this).data_ == mi.data_ && ia1_ == mi.ia1_ && ia2_ == mi.ia2_
```

<a id="sym-1711558"></a>

## boost::numeric::ublas::matrix_indirect::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4623 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::matrix_indirect::swap(matrix_indirect mi)
```

AST · строки 4623–4629

```
4624 Если (this != &mi)
4625   Вызывает BOOST_UBLAS_CHECK (size1 () == mi.size1 (), bad_size ())
4626   Вызывает BOOST_UBLAS_CHECK (size2 () == mi.size2 (), bad_size ())
4627   Вызывает matrix_swap<scalar_swap> (*this, mi)
```

<a id="sym-1711559"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4631 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(matrix_indirect mi1,matrix_indirect mi2)
```

AST · строки 4631–4633

```
4632 Вызывает mi1.swap (mi2)
```

<a id="sym-1711560"></a>

## boost::numeric::ublas::matrix_indirect::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4665 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_indirect::find1(int,size_type i,size_type j) const
```

AST · строки 4665–4671

```
4666 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4667   Возвращает const_iterator1 (*this, i, j)
4668   Ветка препроцессора — #else
4669     Возвращает const_iterator1 (*this, ia1_.begin () + i, ia2_.begin () + j)
```

<a id="sym-1711561"></a>

## boost::numeric::ublas::matrix_indirect::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4673 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_indirect::find1(int,size_type i,size_type j)
```

AST · строки 4673–4679

```
4674 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4675   Возвращает iterator1 (*this, i, j)
4676   Ветка препроцессора — #else
4677     Возвращает iterator1 (*this, ia1_.begin () + i, ia2_.begin () + j)
```

<a id="sym-1711562"></a>

## boost::numeric::ublas::matrix_indirect::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4681 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_indirect::find2(int,size_type i,size_type j) const
```

AST · строки 4681–4687

```
4682 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4683   Возвращает const_iterator2 (*this, i, j)
4684   Ветка препроцессора — #else
4685     Возвращает const_iterator2 (*this, ia1_.begin () + i, ia2_.begin () + j)
```

<a id="sym-1711563"></a>

## boost::numeric::ublas::matrix_indirect::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4689 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_indirect::find2(int,size_type i,size_type j)
```

AST · строки 4689–4695

```
4690 Ветка препроцессора — #ifdef BOOST_UBLAS_USE_INDEXED_ITERATOR
4691   Возвращает iterator2 (*this, i, j)
4692   Ветка препроцессора — #else
4693     Возвращает iterator2 (*this, ia1_.begin () + i, ia2_.begin () + j)
```

<a id="sym-1711564"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4714 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::const_iterator1::const_iterator1()
```

AST · строки 4714–4715

```
4714 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
4715 Пустое тело функции.
```

<a id="sym-1711565"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4717 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::const_iterator1::const_iterator1(const self_type & mi,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 4717–4718

```
4717 Инициализирует — : container_const_reference<self_type> (mi), it1_ (it1), it2_ (it2)
4718 Пустое тело функции.
```

<a id="sym-1711566"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4720 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 4720–4721

```
4720 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
4721 Пустое тело функции.
```

<a id="sym-1711567"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4725 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_indirect::const_iterator1::operator ++()
```

Границы Ctags · строки 4725–4728

```
4726 Операция — ++ it1_
4727 Возвращает *this
```

<a id="sym-1711568"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4730 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_indirect::const_iterator1::operator --()
```

Границы Ctags · строки 4730–4733

```
4731 Операция — -- it1_
4732 Возвращает *this
```

<a id="sym-1711569"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4735 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_indirect::const_iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 4735–4738

```
4736 Обновляет it1_ операцией += с n
4737 Возвращает *this
```

<a id="sym-1711570"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4740 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_indirect::const_iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 4740–4743

```
4741 Обновляет it1_ операцией -= с n
4742 Возвращает *this
```

<a id="sym-1711571"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4745 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_indirect::const_iterator1::operator -(const const_iterator1 & it) const
```

AST · строки 4745–4749

```
4746 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4747 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4748 Возвращает it1_ - it.it1_
```

<a id="sym-1711572"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4753 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_indirect::const_iterator1::operator *() const
```

AST · строки 4753–4756

```
4755 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711573"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4758 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_indirect::const_iterator1::operator [] (difference_type n) const
```

AST · строки 4758–4760

```
4759 Возвращает *(*this + n)
```

<a id="sym-1711574"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4767 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::begin() const
```

AST · строки 4767–4769

```
4768 Возвращает const_iterator2 ((*this) (), it1_, it2_ ().begin ())
```

<a id="sym-1711575"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4774 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::cbegin() const
```

AST · строки 4774–4776

```
4775 Возвращает begin ()
```

<a id="sym-1711576"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4781 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::end() const
```

AST · строки 4781–4783

```
4782 Возвращает const_iterator2 ((*this) (), it1_, it2_ ().end ())
```

<a id="sym-1711577"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4788 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::cend() const
```

AST · строки 4788–4790

```
4789 Возвращает end ()
```

<a id="sym-1711578"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4795 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::rbegin() const
```

AST · строки 4795–4797

```
4796 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1711579"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4802 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::crbegin() const
```

AST · строки 4802–4804

```
4803 Возвращает rbegin ()
```

<a id="sym-1711580"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4809 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::rend() const
```

AST · строки 4809–4811

```
4810 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1711581"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4816 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::const_iterator1::crend() const
```

AST · строки 4816–4818

```
4817 Возвращает rend ()
```

<a id="sym-1711582"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4823 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::const_iterator1::index1() const
```

AST · строки 4823–4825

```
4824 Возвращает it1_.index ()
```

<a id="sym-1711583"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4827 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::const_iterator1::index2() const
```

AST · строки 4827–4829

```
4828 Возвращает it2_.index ()
```

<a id="sym-1711584"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4833 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::matrix_indirect::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 4833–4838

```
4834 Вызывает container_const_reference<self_type>::assign (&it ())
4835 Записывает в it1_ значение it.it1_
4836 Записывает в it2_ значение it.it2_
4837 Возвращает *this
```

<a id="sym-1711585"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4842 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 4842–4846

```
4843 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4844 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4845 Возвращает it1_ == it.it1_
```

<a id="sym-1711586"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4848 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::const_iterator1::operator <(const const_iterator1 & it) const
```

AST · строки 4848–4852

```
4849 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4850 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4851 Возвращает it1_ < it.it1_
```

<a id="sym-1711587"></a>

## boost::numeric::ublas::matrix_indirect::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4861 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_indirect::begin1() const
```

AST · строки 4861–4863

```
4862 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711588"></a>

## boost::numeric::ublas::matrix_indirect::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4865 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_indirect::cbegin1() const
```

AST · строки 4865–4867

```
4866 Возвращает begin1 ()
```

<a id="sym-1711589"></a>

## boost::numeric::ublas::matrix_indirect::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4869 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_indirect::end1() const
```

AST · строки 4869–4871

```
4870 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1711590"></a>

## boost::numeric::ublas::matrix_indirect::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4873 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::matrix_indirect::cend1() const
```

AST · строки 4873–4875

```
4874 Возвращает end1 ()
```

<a id="sym-1711591"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4892 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::iterator1::iterator1()
```

AST · строки 4892–4893

```
4892 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
4893 Пустое тело функции.
```

<a id="sym-1711592"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4895 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::iterator1::iterator1(self_type & mi,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 4895–4896

```
4895 Инициализирует — : container_reference<self_type> (mi), it1_ (it1), it2_ (it2)
4896 Пустое тело функции.
```

<a id="sym-1711593"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4900 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_indirect::iterator1::operator ++()
```

Границы Ctags · строки 4900–4903

```
4901 Операция — ++ it1_
4902 Возвращает *this
```

<a id="sym-1711594"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4905 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_indirect::iterator1::operator --()
```

Границы Ctags · строки 4905–4908

```
4906 Операция — -- it1_
4907 Возвращает *this
```

<a id="sym-1711595"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4910 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_indirect::iterator1::operator +=(difference_type n)
```

Границы Ctags · строки 4910–4913

```
4911 Обновляет it1_ операцией += с n
4912 Возвращает *this
```

<a id="sym-1711596"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4915 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_indirect::iterator1::operator -=(difference_type n)
```

Границы Ctags · строки 4915–4918

```
4916 Обновляет it1_ операцией -= с n
4917 Возвращает *this
```

<a id="sym-1711597"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4920 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_indirect::iterator1::operator -(const iterator1 & it) const
```

AST · строки 4920–4924

```
4921 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4922 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4923 Возвращает it1_ - it.it1_
```

<a id="sym-1711598"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4928 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_indirect::iterator1::operator *() const
```

AST · строки 4928–4931

```
4930 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711599"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4933 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_indirect::iterator1::operator [] (difference_type n) const
```

AST · строки 4933–4935

```
4934 Возвращает *(*this + n)
```

<a id="sym-1711600"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4942 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix_indirect::iterator1::begin() const
```

AST · строки 4942–4944

```
4943 Возвращает iterator2 ((*this) (), it1_, it2_ ().begin ())
```

<a id="sym-1711601"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4949 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::matrix_indirect::iterator1::end() const
```

AST · строки 4949–4951

```
4950 Возвращает iterator2 ((*this) (), it1_, it2_ ().end ())
```

<a id="sym-1711602"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4956 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix_indirect::iterator1::rbegin() const
```

AST · строки 4956–4958

```
4957 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1711603"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4963 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::matrix_indirect::iterator1::rend() const
```

AST · строки 4963–4965

```
4964 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1711604"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4970 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::iterator1::index1() const
```

AST · строки 4970–4972

```
4971 Возвращает it1_.index ()
```

<a id="sym-1711605"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4974 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::iterator1::index2() const
```

AST · строки 4974–4976

```
4975 Возвращает it2_.index ()
```

<a id="sym-1711606"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4980 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::matrix_indirect::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 4980–4985

```
4981 Вызывает container_reference<self_type>::assign (&it ())
4982 Записывает в it1_ значение it.it1_
4983 Записывает в it2_ значение it.it2_
4984 Возвращает *this
```

<a id="sym-1711607"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4989 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 4989–4993

```
4990 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4991 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4992 Возвращает it1_ == it.it1_
```

<a id="sym-1711608"></a>

## boost::numeric::ublas::matrix_indirect::iterator1::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 4995 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::iterator1::operator <(const iterator1 & it) const
```

AST · строки 4995–4999

```
4996 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
4997 Вызывает BOOST_UBLAS_CHECK (it2_ == it.it2_, external_logic ())
4998 Возвращает it1_ < it.it1_
```

<a id="sym-1711609"></a>

## boost::numeric::ublas::matrix_indirect::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5010 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_indirect::begin1()
```

AST · строки 5010–5012

```
5011 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711610"></a>

## boost::numeric::ublas::matrix_indirect::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5014 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::matrix_indirect::end1()
```

AST · строки 5014–5016

```
5015 Возвращает find1 (0, size1 (), 0)
```

<a id="sym-1711611"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5033 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::const_iterator2::const_iterator2()
```

AST · строки 5033–5034

```
5033 Инициализирует — : container_const_reference<self_type> (), it1_ (), it2_ ()
5034 Пустое тело функции.
```

<a id="sym-1711612"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5036 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::const_iterator2::const_iterator2(const self_type & mi,const const_subiterator1_type & it1,const const_subiterator2_type & it2)
```

AST · строки 5036–5037

```
5036 Инициализирует — : container_const_reference<self_type> (mi), it1_ (it1), it2_ (it2)
5037 Пустое тело функции.
```

<a id="sym-1711613"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5039 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 5039–5040

```
5039 Инициализирует — : container_const_reference<self_type> (it ()), it1_ (it.it1_), it2_ (it.it2_)
5040 Пустое тело функции.
```

<a id="sym-1711614"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5044 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_indirect::const_iterator2::operator ++()
```

Границы Ctags · строки 5044–5047

```
5045 Операция — ++ it2_
5046 Возвращает *this
```

<a id="sym-1711615"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5049 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_indirect::const_iterator2::operator --()
```

Границы Ctags · строки 5049–5052

```
5050 Операция — -- it2_
5051 Возвращает *this
```

<a id="sym-1711616"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5054 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_indirect::const_iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 5054–5057

```
5055 Обновляет it2_ операцией += с n
5056 Возвращает *this
```

<a id="sym-1711617"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5059 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_indirect::const_iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 5059–5062

```
5060 Обновляет it2_ операцией -= с n
5061 Возвращает *this
```

<a id="sym-1711618"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5064 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_indirect::const_iterator2::operator -(const const_iterator2 & it) const
```

AST · строки 5064–5068

```
5065 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5066 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5067 Возвращает it2_ - it.it2_
```

<a id="sym-1711619"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5072 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_indirect::const_iterator2::operator *() const
```

AST · строки 5072–5075

```
5074 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711620"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5077 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::matrix_indirect::const_iterator2::operator [] (difference_type n) const
```

AST · строки 5077–5079

```
5078 Возвращает *(*this + n)
```

<a id="sym-1711621"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5086 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::begin() const
```

AST · строки 5086–5088

```
5087 Возвращает const_iterator1 ((*this) (), it1_ ().begin (), it2_)
```

<a id="sym-1711622"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5093 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::cbegin() const
```

AST · строки 5093–5095

```
5094 Возвращает begin ()
```

<a id="sym-1711623"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5100 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::end() const
```

AST · строки 5100–5102

```
5101 Возвращает const_iterator1 ((*this) (), it1_ ().end (), it2_)
```

<a id="sym-1711624"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5107 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::cend() const
```

AST · строки 5107–5109

```
5108 Возвращает end ()
```

<a id="sym-1711625"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5114 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::rbegin() const
```

AST · строки 5114–5116

```
5115 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1711626"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5121 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::crbegin() const
```

AST · строки 5121–5123

```
5122 Возвращает rbegin ()
```

<a id="sym-1711627"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5128 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::rend() const
```

AST · строки 5128–5130

```
5129 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1711628"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5135 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::const_iterator2::crend() const
```

AST · строки 5135–5137

```
5136 Возвращает rend ()
```

<a id="sym-1711629"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5142 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::const_iterator2::index1() const
```

AST · строки 5142–5144

```
5143 Возвращает it1_.index ()
```

<a id="sym-1711630"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5146 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::const_iterator2::index2() const
```

AST · строки 5146–5148

```
5147 Возвращает it2_.index ()
```

<a id="sym-1711631"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5152 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::matrix_indirect::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 5152–5157

```
5153 Вызывает container_const_reference<self_type>::assign (&it ())
5154 Записывает в it1_ значение it.it1_
5155 Записывает в it2_ значение it.it2_
5156 Возвращает *this
```

<a id="sym-1711632"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5161 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 5161–5165

```
5162 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5163 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5164 Возвращает it2_ == it.it2_
```

<a id="sym-1711633"></a>

## boost::numeric::ublas::matrix_indirect::const_iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5167 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::const_iterator2::operator <(const const_iterator2 & it) const
```

AST · строки 5167–5171

```
5168 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5169 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5170 Возвращает it2_ < it.it2_
```

<a id="sym-1711634"></a>

## boost::numeric::ublas::matrix_indirect::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5180 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_indirect::begin2() const
```

AST · строки 5180–5182

```
5181 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711635"></a>

## boost::numeric::ublas::matrix_indirect::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5184 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_indirect::cbegin2() const
```

AST · строки 5184–5186

```
5185 Возвращает begin2 ()
```

<a id="sym-1711636"></a>

## boost::numeric::ublas::matrix_indirect::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5188 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_indirect::end2() const
```

AST · строки 5188–5190

```
5189 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1711637"></a>

## boost::numeric::ublas::matrix_indirect::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5192 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::matrix_indirect::cend2() const
```

AST · строки 5192–5194

```
5193 Возвращает end2 ()
```

<a id="sym-1711638"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5211 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::iterator2::iterator2()
```

AST · строки 5211–5212

```
5211 Инициализирует — : container_reference<self_type> (), it1_ (), it2_ ()
5212 Пустое тело функции.
```

<a id="sym-1711639"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5214 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::matrix_indirect::iterator2::iterator2(self_type & mi,const subiterator1_type & it1,const subiterator2_type & it2)
```

AST · строки 5214–5215

```
5214 Инициализирует — : container_reference<self_type> (mi), it1_ (it1), it2_ (it2)
5215 Пустое тело функции.
```

<a id="sym-1711640"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5219 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_indirect::iterator2::operator ++()
```

Границы Ctags · строки 5219–5222

```
5220 Операция — ++ it2_
5221 Возвращает *this
```

<a id="sym-1711641"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5224 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_indirect::iterator2::operator --()
```

Границы Ctags · строки 5224–5227

```
5225 Операция — -- it2_
5226 Возвращает *this
```

<a id="sym-1711642"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5229 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_indirect::iterator2::operator +=(difference_type n)
```

Границы Ctags · строки 5229–5232

```
5230 Обновляет it2_ операцией += с n
5231 Возвращает *this
```

<a id="sym-1711643"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5234 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_indirect::iterator2::operator -=(difference_type n)
```

Границы Ctags · строки 5234–5237

```
5235 Обновляет it2_ операцией -= с n
5236 Возвращает *this
```

<a id="sym-1711644"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5239 · function

```
BOOST_UBLAS_INLINE difference_type boost::numeric::ublas::matrix_indirect::iterator2::operator -(const iterator2 & it) const
```

AST · строки 5239–5243

```
5240 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5241 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5242 Возвращает it2_ - it.it2_
```

<a id="sym-1711645"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5247 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_indirect::iterator2::operator *() const
```

AST · строки 5247–5250

```
5249 Возвращает (*this) ().data_ (*it1_, *it2_)
```

<a id="sym-1711646"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5252 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::matrix_indirect::iterator2::operator [] (difference_type n) const
```

AST · строки 5252–5254

```
5253 Возвращает *(*this + n)
```

<a id="sym-1711647"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5261 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix_indirect::iterator2::begin() const
```

AST · строки 5261–5263

```
5262 Возвращает iterator1 ((*this) (), it1_ ().begin (), it2_)
```

<a id="sym-1711648"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5268 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::matrix_indirect::iterator2::end() const
```

AST · строки 5268–5270

```
5269 Возвращает iterator1 ((*this) (), it1_ ().end (), it2_)
```

<a id="sym-1711649"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5275 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix_indirect::iterator2::rbegin() const
```

AST · строки 5275–5277

```
5276 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1711650"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5282 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::matrix_indirect::iterator2::rend() const
```

AST · строки 5282–5284

```
5283 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1711651"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5289 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::iterator2::index1() const
```

AST · строки 5289–5291

```
5290 Возвращает it1_.index ()
```

<a id="sym-1711652"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5293 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::matrix_indirect::iterator2::index2() const
```

AST · строки 5293–5295

```
5294 Возвращает it2_.index ()
```

<a id="sym-1711653"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5299 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::matrix_indirect::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 5299–5304

```
5300 Вызывает container_reference<self_type>::assign (&it ())
5301 Записывает в it1_ значение it.it1_
5302 Записывает в it2_ значение it.it2_
5303 Возвращает *this
```

<a id="sym-1711654"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5308 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 5308–5312

```
5309 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5310 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5311 Возвращает it2_ == it.it2_
```

<a id="sym-1711655"></a>

## boost::numeric::ublas::matrix_indirect::iterator2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5314 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::matrix_indirect::iterator2::operator <(const iterator2 & it) const
```

AST · строки 5314–5318

```
5315 Вызывает BOOST_UBLAS_CHECK ((*this) ().same_closure (it ()), external_logic ())
5316 Вызывает BOOST_UBLAS_CHECK (it1_ == it.it1_, external_logic ())
5317 Возвращает it2_ < it.it2_
```

<a id="sym-1711656"></a>

## boost::numeric::ublas::matrix_indirect::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5329 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_indirect::begin2()
```

AST · строки 5329–5331

```
5330 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711657"></a>

## boost::numeric::ublas::matrix_indirect::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5333 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::matrix_indirect::end2()
```

AST · строки 5333–5335

```
5334 Возвращает find2 (0, 0, size2 ())
```

<a id="sym-1711658"></a>

## boost::numeric::ublas::matrix_indirect::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5340 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::rbegin1() const
```

AST · строки 5340–5342

```
5341 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1711659"></a>

## boost::numeric::ublas::matrix_indirect::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5344 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::crbegin1() const
```

AST · строки 5344–5346

```
5345 Возвращает rbegin1 ()
```

<a id="sym-1711660"></a>

## boost::numeric::ublas::matrix_indirect::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5348 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::rend1() const
```

AST · строки 5348–5350

```
5349 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1711661"></a>

## boost::numeric::ublas::matrix_indirect::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5352 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::matrix_indirect::crend1() const
```

AST · строки 5352–5354

```
5353 Возвращает rend1 ()
```

<a id="sym-1711662"></a>

## boost::numeric::ublas::matrix_indirect::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5357 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_indirect::rbegin1()
```

AST · строки 5357–5359

```
5358 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1711663"></a>

## boost::numeric::ublas::matrix_indirect::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5361 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::matrix_indirect::rend1()
```

AST · строки 5361–5363

```
5362 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1711664"></a>

## boost::numeric::ublas::matrix_indirect::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5366 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::rbegin2() const
```

AST · строки 5366–5368

```
5367 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1711665"></a>

## boost::numeric::ublas::matrix_indirect::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5370 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::crbegin2() const
```

AST · строки 5370–5372

```
5371 Возвращает rbegin2 ()
```

<a id="sym-1711666"></a>

## boost::numeric::ublas::matrix_indirect::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5374 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::rend2() const
```

AST · строки 5374–5376

```
5375 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1711667"></a>

## boost::numeric::ublas::matrix_indirect::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5378 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::matrix_indirect::crend2() const
```

AST · строки 5378–5380

```
5379 Возвращает rend2 ()
```

<a id="sym-1711668"></a>

## boost::numeric::ublas::matrix_indirect::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5383 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_indirect::rbegin2()
```

AST · строки 5383–5385

```
5384 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1711669"></a>

## boost::numeric::ublas::matrix_indirect::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5387 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::matrix_indirect::rend2()
```

AST · строки 5387–5389

```
5388 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1711670"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5400 · function

```
BOOST_UBLAS_INLINE matrix_indirect<M,indirect_array<A>> boost::numeric::ublas::project(M & data,const indirect_array<A> & ia1,const indirect_array<A> & ia2)
```

AST · строки 5400–5402

```
5401 Возвращает matrix_indirect<M, indirect_array<A> > (data, ia1, ia2)
```

<a id="sym-1711671"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5405 · function

```
BOOST_UBLAS_INLINE const matrix_indirect<const M,indirect_array<A>> boost::numeric::ublas::project(const M & data,const indirect_array<A> & ia1,const indirect_array<A> & ia2)
```

AST · строки 5405–5408

```
5407 Возвращает matrix_indirect<const M, indirect_array<A> > (data, ia1, ia2)
```

<a id="sym-1711672"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5411 · function

```
BOOST_UBLAS_INLINE matrix_indirect<M,IA> boost::numeric::ublas::project(matrix_indirect<M,IA> & data,const typename matrix_indirect<M,IA>::range_type & r1,const typename matrix_indirect<M,IA>::range_type & r2)
```

AST · строки 5411–5413

```
5412 Возвращает data.project (r1, r2)
```

<a id="sym-1711673"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5416 · function

```
BOOST_UBLAS_INLINE const matrix_indirect<M,IA> boost::numeric::ublas::project(const matrix_indirect<M,IA> & data,const typename matrix_indirect<M,IA>::range_type & r1,const typename matrix_indirect<M,IA>::range_type & r2)
```

AST · строки 5416–5418

```
5417 Возвращает data.project (r1, r2)
```

<a id="sym-1711674"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5421 · function

```
BOOST_UBLAS_INLINE matrix_indirect<M,IA> boost::numeric::ublas::project(matrix_indirect<M,IA> & data,const typename matrix_indirect<M,IA>::slice_type & s1,const typename matrix_indirect<M,IA>::slice_type & s2)
```

AST · строки 5421–5423

```
5422 Возвращает data.project (s1, s2)
```

<a id="sym-1711675"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5426 · function

```
BOOST_UBLAS_INLINE const matrix_indirect<M,IA> boost::numeric::ublas::project(const matrix_indirect<M,IA> & data,const typename matrix_indirect<M,IA>::slice_type & s1,const typename matrix_indirect<M,IA>::slice_type & s2)
```

AST · строки 5426–5428

```
5427 Возвращает data.project (s1, s2)
```

<a id="sym-1711676"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5431 · function

```
BOOST_UBLAS_INLINE matrix_indirect<M,indirect_array<A>> boost::numeric::ublas::project(matrix_indirect<M,indirect_array<A>> & data,const indirect_array<A> & ia1,const indirect_array<A> & ia2)
```

AST · строки 5431–5433

```
5432 Возвращает data.project (ia1, ia2)
```

<a id="sym-1711677"></a>

## boost::numeric::ublas::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_proxy.hpp, строка 5436 · function

```
BOOST_UBLAS_INLINE const matrix_indirect<M,indirect_array<A>> boost::numeric::ublas::project(const matrix_indirect<M,indirect_array<A>> & data,const indirect_array<A> & ia1,const indirect_array<A> & ia2)
```

AST · строки 5436–5438

```
5437 Возвращает data.project (ia1, ia2)
```

<a id="sym-1711678"></a>

## boost::numeric::ublas::sparse_matrix_element::get_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 42 · function

```
void boost::numeric::ublas::sparse_matrix_element::get_d() const
```

AST · строки 42–48

```
43 Объявляет — const_pointer p = (*this) ().find_element (i_, j_);
44 Если (p)
45   Записывает в d_ значение *p
46 Иначе
47   Записывает в d_ значение value_type/*zero*/()
```

<a id="sym-1711679"></a>

## boost::numeric::ublas::sparse_matrix_element::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 50 · function

```
void boost::numeric::ublas::sparse_matrix_element::set(const value_type & s) const
```

AST · строки 50–56

```
51 Объявляет — pointer p = (*this) ().find_element (i_, j_);
52 Если (!p)
53   Вызывает (*this) ().insert_element (i_, j_, s)
54 Иначе
55   Записывает в *p значение s
```

<a id="sym-1711680"></a>

## boost::numeric::ublas::sparse_matrix_element::sparse_matrix_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 61 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_matrix_element::sparse_matrix_element(matrix_type & m,size_type i,size_type j)
```

AST · строки 61–63

```
61 Инициализирует — : container_reference<matrix_type> (m), i_ (i), j_ (j)
62 Пустое тело функции.
```

<a id="sym-1711681"></a>

## boost::numeric::ublas::sparse_matrix_element::sparse_matrix_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 65 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_matrix_element::sparse_matrix_element(const sparse_matrix_element & p)
```

AST · строки 65–66

```
65 Инициализирует — : container_reference<matrix_type> (p), i_ (p.i_), j_ (p.j_)
66 Пустое тело функции.
```

<a id="sym-1711682"></a>

## boost::numeric::ublas::sparse_matrix_element::~sparse_matrix_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 68 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_matrix_element::~sparse_matrix_element()
```

AST · строки 68–69

```
68 Пустое тело функции.
```

<a id="sym-1711683"></a>

## boost::numeric::ublas::sparse_matrix_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 73 · function

```
BOOST_UBLAS_INLINE sparse_matrix_element & boost::numeric::ublas::sparse_matrix_element::operator =(const sparse_matrix_element & p)
```

Границы Ctags · строки 73–78

```
75 Вызывает p.get_d ()
76 Вызывает set (p.d_)
77 Возвращает *this
```

<a id="sym-1711684"></a>

## boost::numeric::ublas::sparse_matrix_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 81 · function

```
BOOST_UBLAS_INLINE sparse_matrix_element & boost::numeric::ublas::sparse_matrix_element::operator =(const D & d)
```

Границы Ctags · строки 81–84

```
82 Вызывает set (d)
83 Возвращает *this
```

<a id="sym-1711685"></a>

## boost::numeric::ublas::sparse_matrix_element::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 87 · function

```
BOOST_UBLAS_INLINE sparse_matrix_element & boost::numeric::ublas::sparse_matrix_element::operator +=(const D & d)
```

Границы Ctags · строки 87–92

```
88 Вызывает get_d ()
89 Обновляет d_ операцией += с d
90 Вызывает set (d_)
91 Возвращает *this
```

<a id="sym-1711686"></a>

## boost::numeric::ublas::sparse_matrix_element::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 95 · function

```
BOOST_UBLAS_INLINE sparse_matrix_element & boost::numeric::ublas::sparse_matrix_element::operator -=(const D & d)
```

Границы Ctags · строки 95–100

```
96 Вызывает get_d ()
97 Обновляет d_ операцией -= с d
98 Вызывает set (d_)
99 Возвращает *this
```

<a id="sym-1711687"></a>

## boost::numeric::ublas::sparse_matrix_element::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 103 · function

```
BOOST_UBLAS_INLINE sparse_matrix_element & boost::numeric::ublas::sparse_matrix_element::operator *=(const D & d)
```

Границы Ctags · строки 103–108

```
104 Вызывает get_d ()
105 Обновляет d_ операцией *= с d
106 Вызывает set (d_)
107 Возвращает *this
```

<a id="sym-1711688"></a>

## boost::numeric::ublas::sparse_matrix_element::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 111 · function

```
BOOST_UBLAS_INLINE sparse_matrix_element & boost::numeric::ublas::sparse_matrix_element::operator /=(const D & d)
```

Границы Ctags · строки 111–116

```
112 Вызывает get_d ()
113 Обновляет d_ операцией /= с d
114 Вызывает set (d_)
115 Возвращает *this
```

<a id="sym-1711689"></a>

## boost::numeric::ublas::sparse_matrix_element::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 121 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::sparse_matrix_element::operator ==(const D & d) const
```

AST · строки 121–124

```
122 Вызывает get_d ()
123 Возвращает d_ == d
```

<a id="sym-1711690"></a>

## boost::numeric::ublas::sparse_matrix_element::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 127 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::sparse_matrix_element::operator !=(const D & d) const
```

AST · строки 127–130

```
128 Вызывает get_d ()
129 Возвращает d_ != d
```

<a id="sym-1711691"></a>

## boost::numeric::ublas::sparse_matrix_element::operator const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 134 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::sparse_matrix_element::operator const_reference() const
```

Границы Ctags · строки 134–137

```
135 Вызывает get_d ()
136 Возвращает d_
```

<a id="sym-1711692"></a>

## boost::numeric::ublas::sparse_matrix_element::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 141 · function

```
BOOST_UBLAS_INLINE value_type & boost::numeric::ublas::sparse_matrix_element::ref() const
```

Границы Ctags · строки 141–147

```
142 Объявляет — const pointer p = (*this) ().find_element (i_, j_);
143 Если (!p)
144   Возвращает (*this) ().insert_element (i_, j_, value_type/*zero*/())
145 Иначе
146   Возвращает *p
```

<a id="sym-1711693"></a>

## boost::numeric::ublas::detail::element_reference::get_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 162 · function

```
reference boost::numeric::ublas::detail::element_reference::get_reference(const sparse_matrix_element<V> & sve)
```

AST · строки 162–165

```
164 Возвращает sve.ref ()
```

<a id="sym-1711694"></a>

## boost::numeric::ublas::type_traits::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 185 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::real(const_reference t)
```

AST · строки 185–187

```
186 Возвращает type_traits<element_type>::real (t)
```

<a id="sym-1711695"></a>

## boost::numeric::ublas::type_traits::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 190 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::imag(const_reference t)
```

AST · строки 190–192

```
191 Возвращает type_traits<element_type>::imag (t)
```

<a id="sym-1711696"></a>

## boost::numeric::ublas::type_traits::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 195 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::type_traits::conj(const_reference t)
```

AST · строки 195–197

```
196 Возвращает type_traits<element_type>::conj (t)
```

<a id="sym-1711697"></a>

## boost::numeric::ublas::type_traits::type_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 201 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::type_abs(const_reference t)
```

AST · строки 201–203

```
202 Возвращает type_traits<element_type>::type_abs (t)
```

<a id="sym-1711698"></a>

## boost::numeric::ublas::type_traits::type_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 206 · function

```
BOOST_UBLAS_INLINE value_type boost::numeric::ublas::type_traits::type_sqrt(const_reference t)
```

AST · строки 206–208

```
207 Возвращает type_traits<element_type>::type_sqrt (t)
```

<a id="sym-1711699"></a>

## boost::numeric::ublas::type_traits::norm_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 212 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_1(const_reference t)
```

AST · строки 212–214

```
213 Возвращает type_traits<element_type>::norm_1 (t)
```

<a id="sym-1711700"></a>

## boost::numeric::ublas::type_traits::norm_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 217 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_2(const_reference t)
```

AST · строки 217–219

```
218 Возвращает type_traits<element_type>::norm_2 (t)
```

<a id="sym-1711701"></a>

## boost::numeric::ublas::type_traits::norm_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 222 · function

```
BOOST_UBLAS_INLINE real_type boost::numeric::ublas::type_traits::norm_inf(const_reference t)
```

AST · строки 222–224

```
223 Возвращает type_traits<element_type>::norm_inf (t)
```

<a id="sym-1711702"></a>

## boost::numeric::ublas::type_traits::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 228 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::type_traits::equals(const_reference t1,const_reference t2)
```

AST · строки 228–230

```
229 Возвращает type_traits<element_type>::equals (t1, t2)
```

<a id="sym-1711703"></a>

## boost::numeric::ublas::mapped_matrix::mapped_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 299 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::mapped_matrix()
```

AST · строки 299–301

```
299 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), data_ ()
301 Пустое тело функции.
```

<a id="sym-1711704"></a>

## boost::numeric::ublas::mapped_matrix::mapped_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 303 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::mapped_matrix(size_type size1,size_type size2,size_type non_zeros=0)
```

AST · строки 303–307

```
303 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ ()
306 Вызывает detail::map_reserve (data (), restrict_capacity (non_zeros))
```

<a id="sym-1711705"></a>

## boost::numeric::ublas::mapped_matrix::mapped_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 309 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::mapped_matrix(const mapped_matrix & m)
```

AST · строки 309–311

```
309 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), data_ (m.data_)
311 Пустое тело функции.
```

<a id="sym-1711706"></a>

## boost::numeric::ublas::mapped_matrix::mapped_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 314 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::mapped_matrix(const matrix_expression<AE> & ae,size_type non_zeros=0)
```

AST · строки 314–319

```
314 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), data_ ()
317 Вызывает detail::map_reserve (data (), restrict_capacity (non_zeros))
318 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1711707"></a>

## boost::numeric::ublas::mapped_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 323 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::size1() const
```

AST · строки 323–325

```
324 Возвращает size1_
```

<a id="sym-1711708"></a>

## boost::numeric::ublas::mapped_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 327 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::size2() const
```

AST · строки 327–329

```
328 Возвращает size2_
```

<a id="sym-1711709"></a>

## boost::numeric::ublas::mapped_matrix::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 331 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::nnz_capacity() const
```

AST · строки 331–333

```
332 Возвращает detail::map_capacity (data ())
```

<a id="sym-1711710"></a>

## boost::numeric::ublas::mapped_matrix::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 335 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::nnz() const
```

AST · строки 335–337

```
336 Возвращает data (). size ()
```

<a id="sym-1711711"></a>

## boost::numeric::ublas::mapped_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 341 · function

```
BOOST_UBLAS_INLINE const array_type & boost::numeric::ublas::mapped_matrix::data() const
```

Границы Ctags · строки 341–343

```
342 Возвращает data_
```

<a id="sym-1711712"></a>

## boost::numeric::ublas::mapped_matrix::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 345 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::mapped_matrix::data()
```

Границы Ctags · строки 345–347

```
346 Возвращает data_
```

<a id="sym-1711713"></a>

## boost::numeric::ublas::mapped_matrix::restrict_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 352 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::restrict_capacity(size_type non_zeros) const
```

AST · строки 352–358

```
355 Если (size1_ > 0 && non_zeros / size1_ >= size2_)
356   Записывает в non_zeros значение size1_ * size2_
357 Возвращает non_zeros
```

<a id="sym-1711714"></a>

## boost::numeric::ublas::mapped_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 361 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 361–367

```
363 Вызывает BOOST_UBLAS_CHECK (!preserve, internal_logic ())
364 Записывает в size1_ значение size1
365 Записывает в size2_ значение size2
366 Вызывает data ().clear ()
```

<a id="sym-1711715"></a>

## boost::numeric::ublas::mapped_matrix::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 371 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_matrix::reserve(size_type non_zeros,bool=true)
```

AST · строки 371–373

```
372 Вызывает detail::map_reserve (data (), restrict_capacity (non_zeros))
```

<a id="sym-1711716"></a>

## boost::numeric::ublas::mapped_matrix::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 377 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::mapped_matrix::find_element(size_type i,size_type j)
```

AST · строки 377–379

```
378 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i, j))
```

<a id="sym-1711717"></a>

## boost::numeric::ublas::mapped_matrix::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 381 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::mapped_matrix::find_element(size_type i,size_type j) const
```

AST · строки 381–388

```
382 Объявляет — const size_type element = layout_type::element (i, size1_, j, size2_);
383 Объявляет — const_subiterator_type it (data ().find (element));
384 Если (it == data ().end ())
385   Возвращает 0
386 Вызывает BOOST_UBLAS_CHECK ((*it).first == element, internal_logic ())
387 Возвращает &(*it).second
```

<a id="sym-1711718"></a>

## boost::numeric::ublas::mapped_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 392 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_matrix::operator () (size_type i,size_type j) const
```

AST · строки 392–399

```
393 Объявляет — const size_type element = layout_type::element (i, size1_, j, size2_);
394 Объявляет — const_subiterator_type it (data ().find (element));
395 Если (it == data ().end ())
396   Возвращает zero_
397 Вызывает BOOST_UBLAS_CHECK ((*it).first == element, internal_logic ())
398 Возвращает (*it).second
```

<a id="sym-1711719"></a>

## boost::numeric::ublas::mapped_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 401 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_matrix::operator () (size_type i,size_type j)
```

AST с фрагментами · строки 401–410

```
402 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_MATRIX_SPARSE
403   Объявляет — const size_type element = layout_type::element (i, size1_, j, size2_);
404   Объявляет — std::pair<subiterator_type, bool> ii (data ().insert (typename array_type::value_type (element, value_type/*zero*/())));
405   Вызывает BOOST_UBLAS_CHECK ((ii.first)->first == element, internal_logic ())
406   Возвращает (ii.first)->second
407   Ветка препроцессора — #else
408     Возвращает reference (*this, i, j)
```

<a id="sym-1711720"></a>

## boost::numeric::ublas::mapped_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 414 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST с фрагментами · строки 414–422

```
415 Вызывает BOOST_UBLAS_CHECK (!find_element (i, j), bad_index ())
416 Объявляет — const size_type element = layout_type::element (i, size1_, j, size2_);
417 Объявляет — std::pair<subiterator_type, bool> ii (data ().insert (typename array_type::value_type (element, t)));
418 Вызывает BOOST_UBLAS_CHECK ((ii.first)->first == element, internal_logic ())
419 Если (!ii.second)
420   Записывает в (ii.first)->second значение t
421 Возвращает (ii.first)->second
```

<a id="sym-1711721"></a>

## boost::numeric::ublas::mapped_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 424 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_matrix::erase_element(size_type i,size_type j)
```

AST · строки 424–429

```
425 Объявляет — subiterator_type it = data ().find (layout_type::element (i, size1_, j, size2_));
426 Если (it == data ().end ())
427   Завершает вызов без значения
428 Вызывает data ().erase (it)
```

<a id="sym-1711722"></a>

## boost::numeric::ublas::mapped_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 433 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_matrix::clear()
```

AST · строки 433–435

```
434 Вызывает data ().clear ()
```

<a id="sym-1711723"></a>

## boost::numeric::ublas::mapped_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 439 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator =(const mapped_matrix & m)
```

Границы Ctags · строки 439–446

```
440 Если (this != &m)
441   Записывает в size1_ значение m.size1_
442   Записывает в size2_ значение m.size2_
443   Записывает в data () значение m.data ()
445 Возвращает *this
```

<a id="sym-1711724"></a>

## boost::numeric::ublas::mapped_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 449 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 449–453

```
450 Вызывает resize (m ().size1 (), m ().size2 (), false)
451 Вызывает assign (m)
452 Возвращает *this
```

<a id="sym-1711725"></a>

## boost::numeric::ublas::mapped_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 455 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::assign_temporary(mapped_matrix & m)
```

Границы Ctags · строки 455–458

```
456 Вызывает swap (m)
457 Возвращает *this
```

<a id="sym-1711726"></a>

## boost::numeric::ublas::mapped_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 461 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 461–464

```
462 Объявляет — self_type temporary (ae, detail::map_capacity (data ()));
463 Возвращает assign_temporary (temporary)
```

<a id="sym-1711727"></a>

## boost::numeric::ublas::mapped_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 467 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 467–470

```
468 Вызывает matrix_assign<scalar_assign> (*this, ae)
469 Возвращает *this
```

<a id="sym-1711728"></a>

## boost::numeric::ublas::mapped_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 473 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 473–476

```
474 Объявляет — self_type temporary (*this + ae, detail::map_capacity (data ()));
475 Возвращает assign_temporary (temporary)
```

<a id="sym-1711729"></a>

## boost::numeric::ublas::mapped_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 479 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 479–482

```
480 Вызывает plus_assign (m)
481 Возвращает *this
```

<a id="sym-1711730"></a>

## boost::numeric::ublas::mapped_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 485 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 485–488

```
486 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
487 Возвращает *this
```

<a id="sym-1711731"></a>

## boost::numeric::ublas::mapped_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 491 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 491–494

```
492 Объявляет — self_type temporary (*this - ae, detail::map_capacity (data ()));
493 Возвращает assign_temporary (temporary)
```

<a id="sym-1711732"></a>

## boost::numeric::ublas::mapped_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 497 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 497–500

```
498 Вызывает minus_assign (m)
499 Возвращает *this
```

<a id="sym-1711733"></a>

## boost::numeric::ublas::mapped_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 503 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 503–506

```
504 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
505 Возвращает *this
```

<a id="sym-1711734"></a>

## boost::numeric::ublas::mapped_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 509 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 509–512

```
510 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
511 Возвращает *this
```

<a id="sym-1711735"></a>

## boost::numeric::ublas::mapped_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 515 · function

```
BOOST_UBLAS_INLINE mapped_matrix & boost::numeric::ublas::mapped_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 515–518

```
516 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
517 Возвращает *this
```

<a id="sym-1711736"></a>

## boost::numeric::ublas::mapped_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 522 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_matrix::swap(mapped_matrix & m)
```

AST · строки 522–528

```
523 Если (this != &m)
524   Вызывает std::swap (size1_, m.size1_)
525   Вызывает std::swap (size2_, m.size2_)
526   Вызывает data ().swap (m.data ())
```

<a id="sym-1711737"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 530 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(mapped_matrix & m1,mapped_matrix & m2)
```

AST · строки 530–532

```
531 Вызывает m1.swap (m2)
```

<a id="sym-1711738"></a>

## boost::numeric::ublas::mapped_matrix::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 541 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_matrix::at_element(size_type i,size_type j)
```

AST · строки 541–547

```
542 Объявляет — const size_type element = layout_type::element (i, size1_, j, size2_);
543 Объявляет — subiterator_type it (data ().find (element));
544 Вызывает BOOST_UBLAS_CHECK (it != data ().end(), bad_index ())
545 Вызывает BOOST_UBLAS_CHECK ((*it).first == element, internal_logic ())
546 Возвращает it->second
```

<a id="sym-1711739"></a>

## boost::numeric::ublas::mapped_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 561 · function

```
const_iterator1 boost::numeric::ublas::mapped_matrix::find1(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 561–588

```
562 Объявляет — const_subiterator_type it (data ().lower_bound (layout_type::address (i, size1_, j, size2_)));
563 Объявляет — const_subiterator_type it_end (data ().end ());
564 Объявляет — size_type index1 = size_type (-1);
565 Объявляет — size_type index2 = size_type (-1);
566 Цикл с условием — while (rank == 1 && it != it_end)
567   Записывает в index1 значение layout_type::index_i ((*it).first, size1_, size2_)
568   Записывает в index2 значение layout_type::index_j ((*it).first, size1_, size2_)
569   Если (direction > 0)
570     Если ((index1 >= i && index2 == j) || (i >= size1_))
571       Выходит из ближайшего цикла или switch — break;
572     Операция — ++ i
573   Иначе
574     Если ((index1 <= i && index2 == j) || (i == 0))
575       Выходит из ближайшего цикла или switch — break;
576     Операция — -- i
578   Записывает в it значение data ().lower_bound (layout_type::address (i, size1_, j, size2_))
580 Если (rank == 1 && index2 != j)
581   Если (direction > 0)
582     Записывает в i значение size1_
583   Иначе
584     Записывает в i значение 0
585   Записывает в rank значение 0
587 Возвращает const_iterator1 (*this, rank, i, j, it)
```

<a id="sym-1711740"></a>

## boost::numeric::ublas::mapped_matrix::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 590 · function

```
iterator1 boost::numeric::ublas::mapped_matrix::find1(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 590–617

```
591 Объявляет — subiterator_type it (data ().lower_bound (layout_type::address (i, size1_, j, size2_)));
592 Объявляет — subiterator_type it_end (data ().end ());
593 Объявляет — size_type index1 = size_type (-1);
594 Объявляет — size_type index2 = size_type (-1);
595 Цикл с условием — while (rank == 1 && it != it_end)
596   Записывает в index1 значение layout_type::index_i ((*it).first, size1_, size2_)
597   Записывает в index2 значение layout_type::index_j ((*it).first, size1_, size2_)
598   Если (direction > 0)
599     Если ((index1 >= i && index2 == j) || (i >= size1_))
600       Выходит из ближайшего цикла или switch — break;
601     Операция — ++ i
602   Иначе
603     Если ((index1 <= i && index2 == j) || (i == 0))
604       Выходит из ближайшего цикла или switch — break;
605     Операция — -- i
607   Записывает в it значение data ().lower_bound (layout_type::address (i, size1_, j, size2_))
609 Если (rank == 1 && index2 != j)
610   Если (direction > 0)
611     Записывает в i значение size1_
612   Иначе
613     Записывает в i значение 0
614   Записывает в rank значение 0
616 Возвращает iterator1 (*this, rank, i, j, it)
```

<a id="sym-1711741"></a>

## boost::numeric::ublas::mapped_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 619 · function

```
const_iterator2 boost::numeric::ublas::mapped_matrix::find2(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 619–646

```
620 Объявляет — const_subiterator_type it (data ().lower_bound (layout_type::address (i, size1_, j, size2_)));
621 Объявляет — const_subiterator_type it_end (data ().end ());
622 Объявляет — size_type index1 = size_type (-1);
623 Объявляет — size_type index2 = size_type (-1);
624 Цикл с условием — while (rank == 1 && it != it_end)
625   Записывает в index1 значение layout_type::index_i ((*it).first, size1_, size2_)
626   Записывает в index2 значение layout_type::index_j ((*it).first, size1_, size2_)
627   Если (direction > 0)
628     Если ((index2 >= j && index1 == i) || (j >= size2_))
629       Выходит из ближайшего цикла или switch — break;
630     Операция — ++ j
631   Иначе
632     Если ((index2 <= j && index1 == i) || (j == 0))
633       Выходит из ближайшего цикла или switch — break;
634     Операция — -- j
636   Записывает в it значение data ().lower_bound (layout_type::address (i, size1_, j, size2_))
638 Если (rank == 1 && index1 != i)
639   Если (direction > 0)
640     Записывает в j значение size2_
641   Иначе
642     Записывает в j значение 0
643   Записывает в rank значение 0
645 Возвращает const_iterator2 (*this, rank, i, j, it)
```

<a id="sym-1711742"></a>

## boost::numeric::ublas::mapped_matrix::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 648 · function

```
iterator2 boost::numeric::ublas::mapped_matrix::find2(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 648–675

```
649 Объявляет — subiterator_type it (data ().lower_bound (layout_type::address (i, size1_, j, size2_)));
650 Объявляет — subiterator_type it_end (data ().end ());
651 Объявляет — size_type index1 = size_type (-1);
652 Объявляет — size_type index2 = size_type (-1);
653 Цикл с условием — while (rank == 1 && it != it_end)
654   Записывает в index1 значение layout_type::index_i ((*it).first, size1_, size2_)
655   Записывает в index2 значение layout_type::index_j ((*it).first, size1_, size2_)
656   Если (direction > 0)
657     Если ((index2 >= j && index1 == i) || (j >= size2_))
658       Выходит из ближайшего цикла или switch — break;
659     Операция — ++ j
660   Иначе
661     Если ((index2 <= j && index1 == i) || (j == 0))
662       Выходит из ближайшего цикла или switch — break;
663     Операция — -- j
665   Записывает в it значение data ().lower_bound (layout_type::address (i, size1_, j, size2_))
667 Если (rank == 1 && index1 != i)
668   Если (direction > 0)
669     Записывает в j значение size2_
670   Иначе
671     Записывает в j значение 0
672   Записывает в rank значение 0
674 Возвращает iterator2 (*this, rank, i, j, it)
```

<a id="sym-1711743"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 693 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::const_iterator1::const_iterator1()
```

AST · строки 693–694

```
693 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), it_ ()
694 Пустое тело функции.
```

<a id="sym-1711744"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 696 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::const_iterator1::const_iterator1(const self_type & m,int rank,size_type i,size_type j,const const_subiterator_type & it)
```

AST · строки 696–697

```
696 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), it_ (it)
697 Пустое тело функции.
```

<a id="sym-1711745"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 699 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 699–700

```
699 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), it_ (it.it_)
700 Пустое тело функции.
```

<a id="sym-1711746"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 704 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::mapped_matrix::const_iterator1::operator ++()
```

Границы Ctags · строки 704–710

```
705 Если (rank_ == 1 && layout_type::fast_i ())
706   Операция — ++ it_
707 Иначе
708   Записывает в *this значение (*this) ().find1 (rank_, index1 () + 1, j_, 1)
709 Возвращает *this
```

<a id="sym-1711747"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 712 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::mapped_matrix::const_iterator1::operator --()
```

Границы Ctags · строки 712–718

```
713 Если (rank_ == 1 && layout_type::fast_i ())
714   Операция — -- it_
715 Иначе
716   Записывает в *this значение (*this) ().find1 (rank_, index1 () - 1, j_, -1)
717 Возвращает *this
```

<a id="sym-1711748"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 722 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_matrix::const_iterator1::operator *() const
```

AST · строки 722–730

```
723 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
724 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
725 Если (rank_ == 1)
726   Возвращает (*it_).second
727 Иначе
728   Возвращает (*this) () (i_, j_)
```

<a id="sym-1711749"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 737 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::begin() const
```

AST · строки 737–740

```
738 Объявляет — const self_type &m = (*this) ();
739 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1711750"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 745 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::cbegin() const
```

AST · строки 745–747

```
746 Возвращает begin ()
```

<a id="sym-1711751"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 752 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::end() const
```

AST · строки 752–755

```
753 Объявляет — const self_type &m = (*this) ();
754 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1711752"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 760 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::cend() const
```

AST · строки 760–762

```
761 Возвращает end ()
```

<a id="sym-1711753"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 767 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::rbegin() const
```

AST · строки 767–769

```
768 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1711754"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 774 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::crbegin() const
```

AST · строки 774–776

```
775 Возвращает rbegin ()
```

<a id="sym-1711755"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 781 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::rend() const
```

AST · строки 781–783

```
782 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1711756"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 788 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::const_iterator1::crend() const
```

AST · строки 788–790

```
789 Возвращает rend ()
```

<a id="sym-1711757"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 795 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::const_iterator1::index1() const
```

AST · строки 795–804

```
796 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
797 Если (rank_ == 1)
798   Объявляет — const self_type &m = (*this) ();
799   Вызывает BOOST_UBLAS_CHECK (layout_type::index_i ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size1 (), bad_index ())
800   Возвращает layout_type::index_i ((*it_).first, m.size1 (), m.size2 ())
801 Иначе
802   Возвращает i_
```

<a id="sym-1711758"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 806 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::const_iterator1::index2() const
```

AST · строки 806–814

```
807 Если (rank_ == 1)
808   Объявляет — const self_type &m = (*this) ();
809   Вызывает BOOST_UBLAS_CHECK (layout_type::index_j ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size2 (), bad_index ())
810   Возвращает layout_type::index_j ((*it_).first, m.size1 (), m.size2 ())
811 Иначе
812   Возвращает j_
```

<a id="sym-1711759"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 818 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::mapped_matrix::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 818–825

```
819 Вызывает container_const_reference<self_type>::assign (&it ())
820 Записывает в rank_ значение it.rank_
821 Записывает в i_ значение it.i_
822 Записывает в j_ значение it.j_
823 Записывает в it_ значение it.it_
824 Возвращает *this
```

<a id="sym-1711760"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 829 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_matrix::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 829–837

```
830 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
832 Если (rank_ == 1 || it.rank_ == 1)
833   Возвращает it_ == it.it_
834 Иначе
835   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711761"></a>

## boost::numeric::ublas::mapped_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 847 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_matrix::begin1() const
```

AST · строки 847–849

```
848 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711762"></a>

## boost::numeric::ublas::mapped_matrix::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 851 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_matrix::cbegin1() const
```

AST · строки 851–853

```
852 Возвращает begin1 ()
```

<a id="sym-1711763"></a>

## boost::numeric::ublas::mapped_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 855 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_matrix::end1() const
```

AST · строки 855–857

```
856 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1711764"></a>

## boost::numeric::ublas::mapped_matrix::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 859 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_matrix::cend1() const
```

AST · строки 859–861

```
860 Возвращает end1 ()
```

<a id="sym-1711765"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 878 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::iterator1::iterator1()
```

AST · строки 878–879

```
878 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), it_ ()
879 Пустое тело функции.
```

<a id="sym-1711766"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 881 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::iterator1::iterator1(self_type & m,int rank,size_type i,size_type j,const subiterator_type & it)
```

AST · строки 881–882

```
881 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), it_ (it)
882 Пустое тело функции.
```

<a id="sym-1711767"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 886 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::mapped_matrix::iterator1::operator ++()
```

Границы Ctags · строки 886–892

```
887 Если (rank_ == 1 && layout_type::fast_i ())
888   Операция — ++ it_
889 Иначе
890   Записывает в *this значение (*this) ().find1 (rank_, index1 () + 1, j_, 1)
891 Возвращает *this
```

<a id="sym-1711768"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 894 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::mapped_matrix::iterator1::operator --()
```

Границы Ctags · строки 894–900

```
895 Если (rank_ == 1 && layout_type::fast_i ())
896   Операция — -- it_
897 Иначе
898   Записывает в *this значение (*this) ().find1 (rank_, index1 () - 1, j_, -1)
899 Возвращает *this
```

<a id="sym-1711769"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 904 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_matrix::iterator1::operator *() const
```

AST · строки 904–912

```
905 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
906 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
907 Если (rank_ == 1)
908   Возвращает (*it_).second
909 Иначе
910   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1711770"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 919 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::mapped_matrix::iterator1::begin() const
```

AST · строки 919–922

```
920 Объявляет — self_type &m = (*this) ();
921 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1711771"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 927 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::mapped_matrix::iterator1::end() const
```

AST · строки 927–930

```
928 Объявляет — self_type &m = (*this) ();
929 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1711772"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 935 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::mapped_matrix::iterator1::rbegin() const
```

AST · строки 935–937

```
936 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1711773"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 942 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::mapped_matrix::iterator1::rend() const
```

AST · строки 942–944

```
943 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1711774"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 949 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::iterator1::index1() const
```

AST · строки 949–958

```
950 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
951 Если (rank_ == 1)
952   Объявляет — const self_type &m = (*this) ();
953   Вызывает BOOST_UBLAS_CHECK (layout_type::index_i ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size1 (), bad_index ())
954   Возвращает layout_type::index_i ((*it_).first, m.size1 (), m.size2 ())
955 Иначе
956   Возвращает i_
```

<a id="sym-1711775"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 960 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::iterator1::index2() const
```

AST · строки 960–968

```
961 Если (rank_ == 1)
962   Объявляет — const self_type &m = (*this) ();
963   Вызывает BOOST_UBLAS_CHECK (layout_type::index_j ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size2 (), bad_index ())
964   Возвращает layout_type::index_j ((*it_).first, m.size1 (), m.size2 ())
965 Иначе
966   Возвращает j_
```

<a id="sym-1711776"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 972 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::mapped_matrix::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 972–979

```
973 Вызывает container_reference<self_type>::assign (&it ())
974 Записывает в rank_ значение it.rank_
975 Записывает в i_ значение it.i_
976 Записывает в j_ значение it.j_
977 Записывает в it_ значение it.it_
978 Возвращает *this
```

<a id="sym-1711777"></a>

## boost::numeric::ublas::mapped_matrix::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 983 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_matrix::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 983–991

```
984 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
986 Если (rank_ == 1 || it.rank_ == 1)
987   Возвращает it_ == it.it_
988 Иначе
989   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711778"></a>

## boost::numeric::ublas::mapped_matrix::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1003 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::mapped_matrix::begin1()
```

AST · строки 1003–1005

```
1004 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711779"></a>

## boost::numeric::ublas::mapped_matrix::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1007 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::mapped_matrix::end1()
```

AST · строки 1007–1009

```
1008 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1711780"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1026 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::const_iterator2::const_iterator2()
```

AST · строки 1026–1027

```
1026 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), it_ ()
1027 Пустое тело функции.
```

<a id="sym-1711781"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1029 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::const_iterator2::const_iterator2(const self_type & m,int rank,size_type i,size_type j,const const_subiterator_type & it)
```

AST · строки 1029–1030

```
1029 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), it_ (it)
1030 Пустое тело функции.
```

<a id="sym-1711782"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1032 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 1032–1033

```
1032 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), it_ (it.it_)
1033 Пустое тело функции.
```

<a id="sym-1711783"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1037 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::mapped_matrix::const_iterator2::operator ++()
```

Границы Ctags · строки 1037–1043

```
1038 Если (rank_ == 1 && layout_type::fast_j ())
1039   Операция — ++ it_
1040 Иначе
1041   Записывает в *this значение (*this) ().find2 (rank_, i_, index2 () + 1, 1)
1042 Возвращает *this
```

<a id="sym-1711784"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1045 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::mapped_matrix::const_iterator2::operator --()
```

Границы Ctags · строки 1045–1051

```
1046 Если (rank_ == 1 && layout_type::fast_j ())
1047   Операция — -- it_
1048 Иначе
1049   Записывает в *this значение (*this) ().find2 (rank_, i_, index2 () - 1, -1)
1050 Возвращает *this
```

<a id="sym-1711785"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1055 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_matrix::const_iterator2::operator *() const
```

AST · строки 1055–1063

```
1056 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1057 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1058 Если (rank_ == 1)
1059   Возвращает (*it_).second
1060 Иначе
1061   Возвращает (*this) () (i_, j_)
```

<a id="sym-1711786"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1070 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::begin() const
```

AST · строки 1070–1073

```
1071 Объявляет — const self_type &m = (*this) ();
1072 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1711787"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1078 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::cbegin() const
```

AST · строки 1078–1080

```
1079 Возвращает begin ()
```

<a id="sym-1711788"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1085 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::end() const
```

AST · строки 1085–1088

```
1086 Объявляет — const self_type &m = (*this) ();
1087 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1711789"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1093 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::cend() const
```

AST · строки 1093–1095

```
1094 Возвращает end ()
```

<a id="sym-1711790"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1100 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::rbegin() const
```

AST · строки 1100–1102

```
1101 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1711791"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1107 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::crbegin() const
```

AST · строки 1107–1109

```
1108 Возвращает rbegin ()
```

<a id="sym-1711792"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1114 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::rend() const
```

AST · строки 1114–1116

```
1115 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1711793"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1121 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::const_iterator2::crend() const
```

AST · строки 1121–1123

```
1122 Возвращает rend ()
```

<a id="sym-1711794"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1128 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::const_iterator2::index1() const
```

AST · строки 1128–1136

```
1129 Если (rank_ == 1)
1130   Объявляет — const self_type &m = (*this) ();
1131   Вызывает BOOST_UBLAS_CHECK (layout_type::index_i ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size1 (), bad_index ())
1132   Возвращает layout_type::index_i ((*it_).first, m.size1 (), m.size2 ())
1133 Иначе
1134   Возвращает i_
```

<a id="sym-1711795"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1138 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::const_iterator2::index2() const
```

AST · строки 1138–1147

```
1139 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
1140 Если (rank_ == 1)
1141   Объявляет — const self_type &m = (*this) ();
1142   Вызывает BOOST_UBLAS_CHECK (layout_type::index_j ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size2 (), bad_index ())
1143   Возвращает layout_type::index_j ((*it_).first, m.size1 (), m.size2 ())
1144 Иначе
1145   Возвращает j_
```

<a id="sym-1711796"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1151 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::mapped_matrix::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 1151–1158

```
1152 Вызывает container_const_reference<self_type>::assign (&it ())
1153 Записывает в rank_ значение it.rank_
1154 Записывает в i_ значение it.i_
1155 Записывает в j_ значение it.j_
1156 Записывает в it_ значение it.it_
1157 Возвращает *this
```

<a id="sym-1711797"></a>

## boost::numeric::ublas::mapped_matrix::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1162 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_matrix::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 1162–1170

```
1163 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1165 Если (rank_ == 1 || it.rank_ == 1)
1166   Возвращает it_ == it.it_
1167 Иначе
1168   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711798"></a>

## boost::numeric::ublas::mapped_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1180 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_matrix::begin2() const
```

AST · строки 1180–1182

```
1181 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711799"></a>

## boost::numeric::ublas::mapped_matrix::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1184 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_matrix::cbegin2() const
```

AST · строки 1184–1186

```
1185 Возвращает begin2 ()
```

<a id="sym-1711800"></a>

## boost::numeric::ublas::mapped_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1188 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_matrix::end2() const
```

AST · строки 1188–1190

```
1189 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1711801"></a>

## boost::numeric::ublas::mapped_matrix::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1192 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_matrix::cend2() const
```

AST · строки 1192–1194

```
1193 Возвращает end2 ()
```

<a id="sym-1711802"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1211 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::iterator2::iterator2()
```

AST · строки 1211–1212

```
1211 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), it_ ()
1212 Пустое тело функции.
```

<a id="sym-1711803"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1214 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_matrix::iterator2::iterator2(self_type & m,int rank,size_type i,size_type j,const subiterator_type & it)
```

AST · строки 1214–1215

```
1214 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), it_ (it)
1215 Пустое тело функции.
```

<a id="sym-1711804"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1219 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::mapped_matrix::iterator2::operator ++()
```

Границы Ctags · строки 1219–1225

```
1220 Если (rank_ == 1 && layout_type::fast_j ())
1221   Операция — ++ it_
1222 Иначе
1223   Записывает в *this значение (*this) ().find2 (rank_, i_, index2 () + 1, 1)
1224 Возвращает *this
```

<a id="sym-1711805"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1227 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::mapped_matrix::iterator2::operator --()
```

Границы Ctags · строки 1227–1233

```
1228 Если (rank_ == 1 && layout_type::fast_j ())
1229   Операция — -- it_
1230 Иначе
1231   Записывает в *this значение (*this) ().find2 (rank_, i_, index2 () - 1, -1)
1232 Возвращает *this
```

<a id="sym-1711806"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1237 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_matrix::iterator2::operator *() const
```

AST · строки 1237–1245

```
1238 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
1239 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
1240 Если (rank_ == 1)
1241   Возвращает (*it_).second
1242 Иначе
1243   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1711807"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1252 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::mapped_matrix::iterator2::begin() const
```

AST · строки 1252–1255

```
1253 Объявляет — self_type &m = (*this) ();
1254 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1711808"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1260 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::mapped_matrix::iterator2::end() const
```

AST · строки 1260–1263

```
1261 Объявляет — self_type &m = (*this) ();
1262 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1711809"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1268 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::mapped_matrix::iterator2::rbegin() const
```

AST · строки 1268–1270

```
1269 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1711810"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1275 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::mapped_matrix::iterator2::rend() const
```

AST · строки 1275–1277

```
1276 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1711811"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1282 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::iterator2::index1() const
```

AST · строки 1282–1290

```
1283 Если (rank_ == 1)
1284   Объявляет — const self_type &m = (*this) ();
1285   Вызывает BOOST_UBLAS_CHECK (layout_type::index_i ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size1 (), bad_index ())
1286   Возвращает layout_type::index_i ((*it_).first, m.size1 (), m.size2 ())
1287 Иначе
1288   Возвращает i_
```

<a id="sym-1711812"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1292 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_matrix::iterator2::index2() const
```

AST · строки 1292–1301

```
1293 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
1294 Если (rank_ == 1)
1295   Объявляет — const self_type &m = (*this) ();
1296   Вызывает BOOST_UBLAS_CHECK (layout_type::index_j ((*it_).first, m.size1 (), m.size2 ()) < (*this) ().size2 (), bad_index ())
1297   Возвращает layout_type::index_j ((*it_).first, m.size1 (), m.size2 ())
1298 Иначе
1299   Возвращает j_
```

<a id="sym-1711813"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1305 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::mapped_matrix::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 1305–1312

```
1306 Вызывает container_reference<self_type>::assign (&it ())
1307 Записывает в rank_ значение it.rank_
1308 Записывает в i_ значение it.i_
1309 Записывает в j_ значение it.j_
1310 Записывает в it_ значение it.it_
1311 Возвращает *this
```

<a id="sym-1711814"></a>

## boost::numeric::ublas::mapped_matrix::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1316 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_matrix::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 1316–1324

```
1317 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
1319 Если (rank_ == 1 || it.rank_ == 1)
1320   Возвращает it_ == it.it_
1321 Иначе
1322   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711815"></a>

## boost::numeric::ublas::mapped_matrix::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1336 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::mapped_matrix::begin2()
```

AST · строки 1336–1338

```
1337 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711816"></a>

## boost::numeric::ublas::mapped_matrix::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1340 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::mapped_matrix::end2()
```

AST · строки 1340–1342

```
1341 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1711817"></a>

## boost::numeric::ublas::mapped_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1347 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::rbegin1() const
```

AST · строки 1347–1349

```
1348 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1711818"></a>

## boost::numeric::ublas::mapped_matrix::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1351 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::crbegin1() const
```

AST · строки 1351–1353

```
1352 Возвращает rbegin1 ()
```

<a id="sym-1711819"></a>

## boost::numeric::ublas::mapped_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1355 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::rend1() const
```

AST · строки 1355–1357

```
1356 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1711820"></a>

## boost::numeric::ublas::mapped_matrix::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1359 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_matrix::crend1() const
```

AST · строки 1359–1361

```
1360 Возвращает rend1 ()
```

<a id="sym-1711821"></a>

## boost::numeric::ublas::mapped_matrix::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1364 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::mapped_matrix::rbegin1()
```

AST · строки 1364–1366

```
1365 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1711822"></a>

## boost::numeric::ublas::mapped_matrix::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1368 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::mapped_matrix::rend1()
```

AST · строки 1368–1370

```
1369 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1711823"></a>

## boost::numeric::ublas::mapped_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1373 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::rbegin2() const
```

AST · строки 1373–1375

```
1374 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1711824"></a>

## boost::numeric::ublas::mapped_matrix::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1377 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::crbegin2() const
```

AST · строки 1377–1379

```
1378 Возвращает rbegin2 ()
```

<a id="sym-1711825"></a>

## boost::numeric::ublas::mapped_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1381 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::rend2() const
```

AST · строки 1381–1383

```
1382 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1711826"></a>

## boost::numeric::ublas::mapped_matrix::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1385 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_matrix::crend2() const
```

AST · строки 1385–1387

```
1386 Возвращает rend2 ()
```

<a id="sym-1711827"></a>

## boost::numeric::ublas::mapped_matrix::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1390 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::mapped_matrix::rbegin2()
```

AST · строки 1390–1392

```
1391 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1711828"></a>

## boost::numeric::ublas::mapped_matrix::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1394 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::mapped_matrix::rend2()
```

AST · строки 1394–1396

```
1395 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1711829"></a>

## boost::numeric::ublas::mapped_matrix::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1400 · function

```
void boost::numeric::ublas::mapped_matrix::serialize(Archive & ar,const unsigned int)
```

AST · строки 1400–1410

```
1401 Объявляет — serialization::collection_size_type s1 (size1_);
1402 Объявляет — serialization::collection_size_type s2 (size2_);
1403 Операция — ar & serialization::make_nvp("size1",s1)
1404 Операция — ar & serialization::make_nvp("size2",s2)
1405 Если (Archive::is_loading::value)
1406   Записывает в size1_ значение s1
1407   Записывает в size2_ значение s2
1409 Операция — ar & serialization::make_nvp("data", data_)
```

<a id="sym-1711830"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1458 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector()
```

AST · строки 1458–1462

```
1458 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), data_ ()
1461 Записывает в data_ [layout_type::size_M (size1_, size2_)] значение vector_data_value_type ()
```

<a id="sym-1711831"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1464 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector(size_type size1,size_type size2,size_type=0)
```

AST · строки 1464–1468

```
1464 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), data_ ()
1467 Записывает в data_ [layout_type::size_M (size1_, size2_)] значение vector_data_value_type ()
```

<a id="sym-1711832"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1470 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector(const mapped_vector_of_mapped_vector & m)
```

AST · строки 1470–1472

```
1470 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), data_ (m.data_)
1472 Пустое тело функции.
```

<a id="sym-1711833"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1475 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::mapped_vector_of_mapped_vector(const matrix_expression<AE> & ae,size_type=0)
```

AST · строки 1475–1480

```
1475 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), data_ ()
1478 Записывает в data_ [layout_type::size_M (size1_, size2_)] значение vector_data_value_type ()
1479 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1711834"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1484 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::size1() const
```

AST · строки 1484–1486

```
1485 Возвращает size1_
```

<a id="sym-1711835"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1488 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::size2() const
```

AST · строки 1488–1490

```
1489 Возвращает size2_
```

<a id="sym-1711836"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1492 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::nnz_capacity() const
```

AST · строки 1492–1497

```
1493 Объявляет — size_type non_zeros = 0;
1494 Цикл — for (vector_const_subiterator_type itv = data_ ().begin (); itv != data_ ().end (); ++ itv)
1495   Обновляет non_zeros операцией += с detail::map_capacity (*itv)
1496 Возвращает non_zeros
```

<a id="sym-1711837"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1499 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::nnz() const
```

AST · строки 1499–1504

```
1500 Объявляет — size_type filled = 0;
1501 Цикл — for (vector_const_subiterator_type itv = data_ ().begin (); itv != data_ ().end (); ++ itv)
1502   Обновляет filled операцией += с (*itv).size ()
1503 Возвращает filled
```

<a id="sym-1711838"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1508 · function

```
BOOST_UBLAS_INLINE const_array_type & boost::numeric::ublas::mapped_vector_of_mapped_vector::data() const
```

Границы Ctags · строки 1508–1510

```
1509 Возвращает data_
```

<a id="sym-1711839"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1512 · function

```
BOOST_UBLAS_INLINE array_type & boost::numeric::ublas::mapped_vector_of_mapped_vector::data()
```

Границы Ctags · строки 1512–1514

```
1513 Возвращает data_
```

<a id="sym-1711840"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1518 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector_of_mapped_vector::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 1518–1525

```
1520 Вызывает BOOST_UBLAS_CHECK (!preserve, internal_logic ())
1521 Записывает в size1_ значение size1
1522 Записывает в size2_ значение size2
1523 Вызывает data ().clear ()
1524 Записывает в data () [layout_type::size_M (size1_, size2_)] значение vector_data_value_type ()
```

<a id="sym-1711841"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1529 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::mapped_vector_of_mapped_vector::find_element(size_type i,size_type j)
```

AST · строки 1529–1531

```
1530 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i, j))
```

<a id="sym-1711842"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1533 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::mapped_vector_of_mapped_vector::find_element(size_type i,size_type j) const
```

AST · строки 1533–1545

```
1534 Объявляет — const size_type element1 = layout_type::index_M (i, j);
1535 Объявляет — const size_type element2 = layout_type::index_m (i, j);
1536 Объявляет — vector_const_subiterator_type itv (data ().find (element1));
1537 Если (itv == data ().end ())
1538   Возвращает 0
1539 Вызывает BOOST_UBLAS_CHECK ((*itv).first == element1, internal_logic ())
1540 Объявляет — const_subiterator_type it ((*itv).second.find (element2));
1541 Если (it == (*itv).second.end ())
1542   Возвращает 0
1543 Вызывает BOOST_UBLAS_CHECK ((*it).first == element2, internal_logic ())
1544 Возвращает &(*it).second
```

<a id="sym-1711843"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1549 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_vector_of_mapped_vector::operator () (size_type i,size_type j) const
```

AST · строки 1549–1561

```
1550 Объявляет — const size_type element1 = layout_type::index_M (i, j);
1551 Объявляет — const size_type element2 = layout_type::index_m (i, j);
1552 Объявляет — vector_const_subiterator_type itv (data ().find (element1));
1553 Если (itv == data ().end ())
1554   Возвращает zero_
1555 Вызывает BOOST_UBLAS_CHECK ((*itv).first == element1, internal_logic ())
1556 Объявляет — const_subiterator_type it ((*itv).second.find (element2));
1557 Если (it == (*itv).second.end ())
1558   Возвращает zero_
1559 Вызывает BOOST_UBLAS_CHECK ((*itv).first == element1, internal_logic ())
1560 Возвращает (*it).second
```

<a id="sym-1711844"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1563 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_vector_of_mapped_vector::operator () (size_type i,size_type j)
```

AST с фрагментами · строки 1563–1574

```
1564 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_MATRIX_SPARSE
1565   Объявляет — const size_type element1 = layout_type::index_M (i, j);
1566   Объявляет — const size_type element2 = layout_type::index_m (i, j);
1567   Объявляет — vector_data_value_type& vd (data () [element1]);
1568   Объявляет — std::pair<subiterator_type, bool> ii (vd.insert (typename array_type::value_type::second_type::value_type (element2, value_type/*zero*/())));
1569   Вызывает BOOST_UBLAS_CHECK ((ii.first)->first == element2, internal_logic ())
1570   Возвращает (ii.first)->second
1571   Ветка препроцессора — #else
1572     Возвращает reference (*this, i, j)
```

<a id="sym-1711845"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1578 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_vector_of_mapped_vector::insert_element(size_type i,size_type j,const_reference t)
```

AST с фрагментами · строки 1578–1589

```
1579 Вызывает BOOST_UBLAS_CHECK (!find_element (i, j), bad_index ())
1580 Объявляет — const size_type element1 = layout_type::index_M (i, j);
1581 Объявляет — const size_type element2 = layout_type::index_m (i, j);
1583 Объявляет — vector_data_value_type& vd (data () [element1]);
1584 Объявляет — std::pair<subiterator_type, bool> ii (vd.insert (typename vector_data_value_type::value_type (element2, t)));
1585 Вызывает BOOST_UBLAS_CHECK ((ii.first)->first == element2, internal_logic ())
1586 Если (!ii.second)
1587   Записывает в (ii.first)->second значение t
1588 Возвращает (ii.first)->second
```

<a id="sym-1711846"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1591 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector_of_mapped_vector::erase_element(size_type i,size_type j)
```

AST · строки 1591–1599

```
1592 Объявляет — vector_subiterator_type itv (data ().find (layout_type::index_M (i, j)));
1593 Если (itv == data ().end ())
1594   Завершает вызов без значения
1595 Объявляет — subiterator_type it ((*itv).second.find (layout_type::index_m (i, j)));
1596 Если (it == (*itv).second.end ())
1597   Завершает вызов без значения
1598 Вызывает (*itv).second.erase (it)
```

<a id="sym-1711847"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1603 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector_of_mapped_vector::clear()
```

AST · строки 1603–1606

```
1604 Вызывает data ().clear ()
1605 Записывает в data_ [layout_type::size_M (size1_, size2_)] значение vector_data_value_type ()
```

<a id="sym-1711848"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1610 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator =(const mapped_vector_of_mapped_vector & m)
```

Границы Ctags · строки 1610–1617

```
1611 Если (this != &m)
1612   Записывает в size1_ значение m.size1_
1613   Записывает в size2_ значение m.size2_
1614   Записывает в data () значение m.data ()
1616 Возвращает *this
```

<a id="sym-1711849"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1620 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 1620–1624

```
1621 Вызывает resize (m ().size1 (), m ().size2 (), false)
1622 Вызывает assign (m)
1623 Возвращает *this
```

<a id="sym-1711850"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1626 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::assign_temporary(mapped_vector_of_mapped_vector & m)
```

Границы Ctags · строки 1626–1629

```
1627 Вызывает swap (m)
1628 Возвращает *this
```

<a id="sym-1711851"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1632 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1632–1635

```
1633 Объявляет — self_type temporary (ae);
1634 Возвращает assign_temporary (temporary)
```

<a id="sym-1711852"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1638 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1638–1641

```
1639 Вызывает matrix_assign<scalar_assign> (*this, ae)
1640 Возвращает *this
```

<a id="sym-1711853"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1644 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1644–1647

```
1645 Объявляет — self_type temporary (*this + ae);
1646 Возвращает assign_temporary (temporary)
```

<a id="sym-1711854"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1650 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 1650–1653

```
1651 Вызывает plus_assign (m)
1652 Возвращает *this
```

<a id="sym-1711855"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1656 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1656–1659

```
1657 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
1658 Возвращает *this
```

<a id="sym-1711856"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1662 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1662–1665

```
1663 Объявляет — self_type temporary (*this - ae);
1664 Возвращает assign_temporary (temporary)
```

<a id="sym-1711857"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1668 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 1668–1671

```
1669 Вызывает minus_assign (m)
1670 Возвращает *this
```

<a id="sym-1711858"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1674 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 1674–1677

```
1675 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
1676 Возвращает *this
```

<a id="sym-1711859"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1680 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator *=(const AT & at)
```

Границы Ctags · строки 1680–1683

```
1681 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
1682 Возвращает *this
```

<a id="sym-1711860"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1686 · function

```
BOOST_UBLAS_INLINE mapped_vector_of_mapped_vector & boost::numeric::ublas::mapped_vector_of_mapped_vector::operator /=(const AT & at)
```

Границы Ctags · строки 1686–1689

```
1687 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
1688 Возвращает *this
```

<a id="sym-1711861"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1693 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::mapped_vector_of_mapped_vector::swap(mapped_vector_of_mapped_vector & m)
```

AST · строки 1693–1699

```
1694 Если (this != &m)
1695   Вызывает std::swap (size1_, m.size1_)
1696   Вызывает std::swap (size2_, m.size2_)
1697   Вызывает data ().swap (m.data ())
```

<a id="sym-1711862"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1701 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(mapped_vector_of_mapped_vector & m1,mapped_vector_of_mapped_vector & m2)
```

AST · строки 1701–1703

```
1702 Вызывает m1.swap (m2)
```

<a id="sym-1711863"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::at_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1714 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::mapped_vector_of_mapped_vector::at_element(size_type i,size_type j)
```

AST · строки 1714–1725

```
1715 Объявляет — const size_type element1 = layout_type::index_M (i, j);
1716 Объявляет — const size_type element2 = layout_type::index_m (i, j);
1717 Объявляет — vector_subiterator_type itv (data ().find (element1));
1718 Вызывает BOOST_UBLAS_CHECK (itv != data ().end(), bad_index ())
1719 Вызывает BOOST_UBLAS_CHECK ((*itv).first == element1, internal_logic ())
1720 Объявляет — subiterator_type it ((*itv).second.find (element2));
1721 Вызывает BOOST_UBLAS_CHECK (it != (*itv).second.end (), bad_index ())
1722 Вызывает BOOST_UBLAS_CHECK ((*it).first == element2, internal_logic ())
1724 Возвращает it->second
```

<a id="sym-1711864"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1739 · function

```
const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::find1(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 1739–1786

```
1740 Вызывает BOOST_UBLAS_CHECK (data ().begin () != data ().end (), internal_logic ())
1741 Цикл — for (;;)
1742   Объявляет — vector_const_subiterator_type itv (data ().lower_bound (layout_type::index_M (i, j)));
1743   Объявляет — vector_const_subiterator_type itv_end (data ().end ());
1744   Если (itv == itv_end)
1745     Возвращает const_iterator1 (*this, rank, i, j, itv_end, (*(-- itv)).second.end ())
1747   Объявляет — const_subiterator_type it ((*itv).second.lower_bound (layout_type::index_m (i, j)));
1748   Объявляет — const_subiterator_type it_end ((*itv).second.end ());
1749   Если (rank == 0)
1751     Объявляет — size_type M = itv->first;
1752     Объявляет — size_type m;
1753     Если (it != it_end)
1754       Записывает в m значение it->first
1755     Иначе
1756       Записывает в m значение layout_type::size_m(size1_, size2_)
1758     Объявляет — size_type first_i = layout_type::index_M(M,m);
1759     Возвращает const_iterator1 (*this, rank, first_i, j, itv, it)
1761   Если (it != it_end && (*it).first == layout_type::index_m (i, j))
1762     Возвращает const_iterator1 (*this, rank, i, j, itv, it)
1763   Если (direction > 0)
1764     Если (layout_type::fast_i ())
1765       Если (it == it_end)
1766         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
1767       Записывает в i значение (*it).first
1768     Иначе
1769       Если (i >= size1_)
1770         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
1771       Операция — ++ i
1773   Иначе
1774     Если (layout_type::fast_i ())
1775       Если (it == (*itv).second.begin ())
1776         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
1777       Операция — -- it
1778       Записывает в i значение (*it).first
1779     Иначе
1780       Если (i == 0)
1781         Возвращает const_iterator1 (*this, rank, i, j, itv, it)
1782       Операция — -- i
```

<a id="sym-1711865"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::find1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1788 · function

```
iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::find1(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 1788–1835

```
1789 Вызывает BOOST_UBLAS_CHECK (data ().begin () != data ().end (), internal_logic ())
1790 Цикл — for (;;)
1791   Объявляет — vector_subiterator_type itv (data ().lower_bound (layout_type::index_M (i, j)));
1792   Объявляет — vector_subiterator_type itv_end (data ().end ());
1793   Если (itv == itv_end)
1794     Возвращает iterator1 (*this, rank, i, j, itv_end, (*(-- itv)).second.end ())
1796   Объявляет — subiterator_type it ((*itv).second.lower_bound (layout_type::index_m (i, j)));
1797   Объявляет — subiterator_type it_end ((*itv).second.end ());
1798   Если (rank == 0)
1800     Объявляет — size_type M = itv->first;
1801     Объявляет — size_type m;
1802     Если (it != it_end)
1803       Записывает в m значение it->first
1804     Иначе
1805       Записывает в m значение layout_type::size_m(size1_, size2_)
1807     Объявляет — size_type first_i = layout_type::index_M(M,m);
1808     Возвращает iterator1 (*this, rank, first_i, j, itv, it)
1810   Если (it != it_end && (*it).first == layout_type::index_m (i, j))
1811     Возвращает iterator1 (*this, rank, i, j, itv, it)
1812   Если (direction > 0)
1813     Если (layout_type::fast_i ())
1814       Если (it == it_end)
1815         Возвращает iterator1 (*this, rank, i, j, itv, it)
1816       Записывает в i значение (*it).first
1817     Иначе
1818       Если (i >= size1_)
1819         Возвращает iterator1 (*this, rank, i, j, itv, it)
1820       Операция — ++ i
1822   Иначе
1823     Если (layout_type::fast_i ())
1824       Если (it == (*itv).second.begin ())
1825         Возвращает iterator1 (*this, rank, i, j, itv, it)
1826       Операция — -- it
1827       Записывает в i значение (*it).first
1828     Иначе
1829       Если (i == 0)
1830         Возвращает iterator1 (*this, rank, i, j, itv, it)
1831       Операция — -- i
```

<a id="sym-1711866"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1837 · function

```
const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::find2(int rank,size_type i,size_type j,int direction=1) const
```

AST · строки 1837–1884

```
1838 Вызывает BOOST_UBLAS_CHECK (data ().begin () != data ().end (), internal_logic ())
1839 Цикл — for (;;)
1840   Объявляет — vector_const_subiterator_type itv (data ().lower_bound (layout_type::index_M (i, j)));
1841   Объявляет — vector_const_subiterator_type itv_end (data ().end ());
1842   Если (itv == itv_end)
1843     Возвращает const_iterator2 (*this, rank, i, j, itv_end, (*(-- itv)).second.end ())
1845   Объявляет — const_subiterator_type it ((*itv).second.lower_bound (layout_type::index_m (i, j)));
1846   Объявляет — const_subiterator_type it_end ((*itv).second.end ());
1847   Если (rank == 0)
1849     Объявляет — size_type M = itv->first;
1850     Объявляет — size_type m;
1851     Если (it != it_end)
1852       Записывает в m значение it->first
1853     Иначе
1854       Записывает в m значение layout_type::size_m(size1_, size2_)
1856     Объявляет — size_type first_j = layout_type::index_m(M,m);
1857     Возвращает const_iterator2 (*this, rank, i, first_j, itv, it)
1859   Если (it != it_end && (*it).first == layout_type::index_m (i, j))
1860     Возвращает const_iterator2 (*this, rank, i, j, itv, it)
1861   Если (direction > 0)
1862     Если (layout_type::fast_j ())
1863       Если (it == it_end)
1864         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
1865       Записывает в j значение (*it).first
1866     Иначе
1867       Если (j >= size2_)
1868         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
1869       Операция — ++ j
1871   Иначе
1872     Если (layout_type::fast_j ())
1873       Если (it == (*itv).second.begin ())
1874         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
1875       Операция — -- it
1876       Записывает в j значение (*it).first
1877     Иначе
1878       Если (j == 0)
1879         Возвращает const_iterator2 (*this, rank, i, j, itv, it)
1880       Операция — -- j
```

<a id="sym-1711867"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::find2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1886 · function

```
iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::find2(int rank,size_type i,size_type j,int direction=1)
```

AST · строки 1886–1933

```
1887 Вызывает BOOST_UBLAS_CHECK (data ().begin () != data ().end (), internal_logic ())
1888 Цикл — for (;;)
1889   Объявляет — vector_subiterator_type itv (data ().lower_bound (layout_type::index_M (i, j)));
1890   Объявляет — vector_subiterator_type itv_end (data ().end ());
1891   Если (itv == itv_end)
1892     Возвращает iterator2 (*this, rank, i, j, itv_end, (*(-- itv)).second.end ())
1894   Объявляет — subiterator_type it ((*itv).second.lower_bound (layout_type::index_m (i, j)));
1895   Объявляет — subiterator_type it_end ((*itv).second.end ());
1896   Если (rank == 0)
1898     Объявляет — size_type M = itv->first;
1899     Объявляет — size_type m;
1900     Если (it != it_end)
1901       Записывает в m значение it->first
1902     Иначе
1903       Записывает в m значение layout_type::size_m(size1_, size2_)
1905     Объявляет — size_type first_j = layout_type::index_m(M,m);
1906     Возвращает iterator2 (*this, rank, i, first_j, itv, it)
1908   Если (it != it_end && (*it).first == layout_type::index_m (i, j))
1909     Возвращает iterator2 (*this, rank, i, j, itv, it)
1910   Если (direction > 0)
1911     Если (layout_type::fast_j ())
1912       Если (it == it_end)
1913         Возвращает iterator2 (*this, rank, i, j, itv, it)
1914       Записывает в j значение (*it).first
1915     Иначе
1916       Если (j >= size2_)
1917         Возвращает iterator2 (*this, rank, i, j, itv, it)
1918       Операция — ++ j
1920   Иначе
1921     Если (layout_type::fast_j ())
1922       Если (it == (*itv).second.begin ())
1923         Возвращает iterator2 (*this, rank, i, j, itv, it)
1924       Операция — -- it
1925       Записывает в j значение (*it).first
1926     Иначе
1927       Если (j == 0)
1928         Возвращает iterator2 (*this, rank, i, j, itv, it)
1929       Операция — -- j
```

<a id="sym-1711868"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1950 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::const_iterator1()
```

AST · строки 1950–1951

```
1950 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
1951 Пустое тело функции.
```

<a id="sym-1711869"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1953 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::const_iterator1(const self_type & m,int rank,size_type i,size_type j,const vector_const_subiterator_type & itv,const const_subiterator_type & it)
```

AST · строки 1953–1954

```
1953 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
1954 Пустое тело функции.
```

<a id="sym-1711870"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::const_iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1956 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::const_iterator1(const iterator1 & it)
```

AST · строки 1956–1957

```
1956 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
1957 Пустое тело функции.
```

<a id="sym-1711871"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1961 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator ++()
```

Границы Ctags · строки 1961–1981

```
1962 Если (rank_ == 1 && layout_type::fast_i ())
1963   Операция — ++ it_
1964 Иначе
1965   Объявляет — const self_type &m = (*this) ();
1966   Если (rank_ == 0)
1967     Операция — ++ itv_
1968     Записывает в i_ значение itv_->first
1969   Иначе
1970     Записывает в i_ значение index1 () + 1
1972   Если (rank_ == 1 && ++ itv_ == m.end1 ().itv_)
1973     Записывает в *this значение m.find1 (rank_, i_, j_, 1)
1974   Иначе
1974     Если (rank_ == 1)
1975       Записывает в it_ значение (*itv_).second.begin ()
1976       Если (it_ == (*itv_).second.end () || index2 () != j_)
1977         Записывает в *this значение m.find1 (rank_, i_, j_, 1)
1980 Возвращает *this
```

<a id="sym-1711872"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 1983 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator --()
```

Границы Ctags · строки 1983–2004

```
1984 Если (rank_ == 1 && layout_type::fast_i ())
1985   Операция — -- it_
1986 Иначе
1987   Объявляет — const self_type &m = (*this) ();
1988   Если (rank_ == 0)
1989     Операция — -- itv_
1990     Записывает в i_ значение itv_->first
1991   Иначе
1992     Записывает в i_ значение index1 () - 1
1995   Если (rank_ == 1 && -- itv_ == m.end1 ().itv_)
1996     Записывает в *this значение m.find1 (rank_, i_, j_, -1)
1997   Иначе
1997     Если (rank_ == 1)
1998       Записывает в it_ значение (*itv_).second.begin ()
1999       Если (it_ == (*itv_).second.end () || index2 () != j_)
2000         Записывает в *this значение m.find1 (rank_, i_, j_, -1)
2003 Возвращает *this
```

<a id="sym-1711873"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2008 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator *() const
```

AST · строки 2008–2016

```
2009 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2010 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2011 Если (rank_ == 1)
2012   Возвращает (*it_).second
2013 Иначе
2014   Возвращает (*this) () (i_, j_)
```

<a id="sym-1711874"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2023 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::begin() const
```

AST · строки 2023–2026

```
2024 Объявляет — const self_type &m = (*this) ();
2025 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1711875"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2031 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::cbegin() const
```

AST · строки 2031–2033

```
2032 Возвращает begin ()
```

<a id="sym-1711876"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2038 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::end() const
```

AST · строки 2038–2041

```
2039 Объявляет — const self_type &m = (*this) ();
2040 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1711877"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2046 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::cend() const
```

AST · строки 2046–2048

```
2047 Возвращает end ()
```

<a id="sym-1711878"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2053 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::rbegin() const
```

AST · строки 2053–2055

```
2054 Возвращает const_reverse_iterator2 (end ())
```

<a id="sym-1711879"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2060 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::crbegin() const
```

AST · строки 2060–2062

```
2061 Возвращает rbegin ()
```

<a id="sym-1711880"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2067 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::rend() const
```

AST · строки 2067–2069

```
2068 Возвращает const_reverse_iterator2 (begin ())
```

<a id="sym-1711881"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2074 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::crend() const
```

AST · строки 2074–2076

```
2075 Возвращает rend ()
```

<a id="sym-1711882"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2081 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::index1() const
```

AST · строки 2081–2089

```
2082 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
2083 Если (rank_ == 1)
2084   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*itv_).first, (*it_).first) < (*this) ().size1 (), bad_index ())
2085   Возвращает layout_type::index_M ((*itv_).first, (*it_).first)
2086 Иначе
2087   Возвращает i_
```

<a id="sym-1711883"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2091 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::index2() const
```

AST · строки 2091–2098

```
2092 Если (rank_ == 1)
2093   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*itv_).first, (*it_).first) < (*this) ().size2 (), bad_index ())
2094   Возвращает layout_type::index_m ((*itv_).first, (*it_).first)
2095 Иначе
2096   Возвращает j_
```

<a id="sym-1711884"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2102 · function

```
BOOST_UBLAS_INLINE const_iterator1 & boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator =(const const_iterator1 & it)
```

Границы Ctags · строки 2102–2110

```
2103 Вызывает container_const_reference<self_type>::assign (&it ())
2104 Записывает в rank_ значение it.rank_
2105 Записывает в i_ значение it.i_
2106 Записывает в j_ значение it.j_
2107 Записывает в itv_ значение it.itv_
2108 Записывает в it_ значение it.it_
2109 Возвращает *this
```

<a id="sym-1711885"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2114 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator1::operator ==(const const_iterator1 & it) const
```

AST · строки 2114–2122

```
2115 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2117 Если (rank_ == 1 || it.rank_ == 1)
2118   Возвращает it_ == it.it_
2119 Иначе
2120   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711886"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2133 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::begin1() const
```

AST · строки 2133–2135

```
2134 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711887"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::cbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2137 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::cbegin1() const
```

AST · строки 2137–2139

```
2138 Возвращает begin1 ()
```

<a id="sym-1711888"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2141 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::end1() const
```

AST · строки 2141–2143

```
2142 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1711889"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::cend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2145 · function

```
BOOST_UBLAS_INLINE const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::cend1() const
```

AST · строки 2145–2147

```
2146 Возвращает end1 ()
```

<a id="sym-1711890"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2164 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::iterator1()
```

AST · строки 2164–2165

```
2164 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
2165 Пустое тело функции.
```

<a id="sym-1711891"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::iterator1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2167 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::iterator1(self_type & m,int rank,size_type i,size_type j,const vector_subiterator_type & itv,const subiterator_type & it)
```

AST · строки 2167–2168

```
2167 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
2168 Пустое тело функции.
```

<a id="sym-1711892"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2172 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator ++()
```

Границы Ctags · строки 2172–2192

```
2173 Если (rank_ == 1 && layout_type::fast_i ())
2174   Операция — ++ it_
2175 Иначе
2176   Объявляет — self_type &m = (*this) ();
2177   Если (rank_ == 0)
2178     Операция — ++ itv_
2179     Записывает в i_ значение itv_->first
2180   Иначе
2181     Записывает в i_ значение index1 () + 1
2183   Если (rank_ == 1 && ++ itv_ == m.end1 ().itv_)
2184     Записывает в *this значение m.find1 (rank_, i_, j_, 1)
2185   Иначе
2185     Если (rank_ == 1)
2186       Записывает в it_ значение (*itv_).second.begin ()
2187       Если (it_ == (*itv_).second.end () || index2 () != j_)
2188         Записывает в *this значение m.find1 (rank_, i_, j_, 1)
2191 Возвращает *this
```

<a id="sym-1711893"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2194 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator --()
```

Границы Ctags · строки 2194–2215

```
2195 Если (rank_ == 1 && layout_type::fast_i ())
2196   Операция — -- it_
2197 Иначе
2198   Объявляет — self_type &m = (*this) ();
2199   Если (rank_ == 0)
2200     Операция — -- itv_
2201     Записывает в i_ значение itv_->first
2202   Иначе
2203     Записывает в i_ значение index1 () - 1
2206   Если (rank_ == 1 && -- itv_ == m.end1 ().itv_)
2207     Записывает в *this значение m.find1 (rank_, i_, j_, -1)
2208   Иначе
2208     Если (rank_ == 1)
2209       Записывает в it_ значение (*itv_).second.begin ()
2210       Если (it_ == (*itv_).second.end () || index2 () != j_)
2211         Записывает в *this значение m.find1 (rank_, i_, j_, -1)
2214 Возвращает *this
```

<a id="sym-1711894"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2219 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator *() const
```

AST · строки 2219–2227

```
2220 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2221 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2222 Если (rank_ == 1)
2223   Возвращает (*it_).second
2224 Иначе
2225   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1711895"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2234 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::begin() const
```

AST · строки 2234–2237

```
2235 Объявляет — self_type &m = (*this) ();
2236 Возвращает m.find2 (1, index1 (), 0)
```

<a id="sym-1711896"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2242 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::end() const
```

AST · строки 2242–2245

```
2243 Объявляет — self_type &m = (*this) ();
2244 Возвращает m.find2 (1, index1 (), m.size2 ())
```

<a id="sym-1711897"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2250 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::rbegin() const
```

AST · строки 2250–2252

```
2251 Возвращает reverse_iterator2 (end ())
```

<a id="sym-1711898"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2257 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::rend() const
```

AST · строки 2257–2259

```
2258 Возвращает reverse_iterator2 (begin ())
```

<a id="sym-1711899"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2264 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::index1() const
```

AST · строки 2264–2272

```
2265 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find1 (0, (*this) ().size1 (), j_), bad_index ())
2266 Если (rank_ == 1)
2267   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*itv_).first, (*it_).first) < (*this) ().size1 (), bad_index ())
2268   Возвращает layout_type::index_M ((*itv_).first, (*it_).first)
2269 Иначе
2270   Возвращает i_
```

<a id="sym-1711900"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2274 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::index2() const
```

AST · строки 2274–2281

```
2275 Если (rank_ == 1)
2276   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*itv_).first, (*it_).first) < (*this) ().size2 (), bad_index ())
2277   Возвращает layout_type::index_m ((*itv_).first, (*it_).first)
2278 Иначе
2279   Возвращает j_
```

<a id="sym-1711901"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2285 · function

```
BOOST_UBLAS_INLINE iterator1 & boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator =(const iterator1 & it)
```

Границы Ctags · строки 2285–2293

```
2286 Вызывает container_reference<self_type>::assign (&it ())
2287 Записывает в rank_ значение it.rank_
2288 Записывает в i_ значение it.i_
2289 Записывает в j_ значение it.j_
2290 Записывает в itv_ значение it.itv_
2291 Записывает в it_ значение it.it_
2292 Возвращает *this
```

<a id="sym-1711902"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2297 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator1::operator ==(const iterator1 & it) const
```

AST · строки 2297–2305

```
2298 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2300 Если (rank_ == 1 || it.rank_ == 1)
2301   Возвращает it_ == it.it_
2302 Иначе
2303   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711903"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::begin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2318 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::begin1()
```

AST · строки 2318–2320

```
2319 Возвращает find1 (0, 0, 0)
```

<a id="sym-1711904"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::end1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2322 · function

```
BOOST_UBLAS_INLINE iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::end1()
```

AST · строки 2322–2324

```
2323 Возвращает find1 (0, size1_, 0)
```

<a id="sym-1711905"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2341 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::const_iterator2()
```

AST · строки 2341–2342

```
2341 Инициализирует — : container_const_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
2342 Пустое тело функции.
```

<a id="sym-1711906"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2344 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::const_iterator2(const self_type & m,int rank,size_type i,size_type j,const vector_const_subiterator_type & itv,const const_subiterator_type & it)
```

AST · строки 2344–2345

```
2344 Инициализирует — : container_const_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
2345 Пустое тело функции.
```

<a id="sym-1711907"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::const_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2347 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::const_iterator2(const iterator2 & it)
```

AST · строки 2347–2348

```
2347 Инициализирует — : container_const_reference<self_type> (it ()), rank_ (it.rank_), i_ (it.i_), j_ (it.j_), itv_ (it.itv_), it_ (it.it_)
2348 Пустое тело функции.
```

<a id="sym-1711908"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2352 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator ++()
```

Границы Ctags · строки 2352–2372

```
2353 Если (rank_ == 1 && layout_type::fast_j ())
2354   Операция — ++ it_
2355 Иначе
2356   Объявляет — const self_type &m = (*this) ();
2357   Если (rank_ == 0)
2358     Операция — ++ itv_
2359     Записывает в j_ значение itv_->first
2360   Иначе
2361     Записывает в j_ значение index2 () + 1
2363   Если (rank_ == 1 && ++ itv_ == m.end2 ().itv_)
2364     Записывает в *this значение m.find2 (rank_, i_, j_, 1)
2365   Иначе
2365     Если (rank_ == 1)
2366       Записывает в it_ значение (*itv_).second.begin ()
2367       Если (it_ == (*itv_).second.end () || index1 () != i_)
2368         Записывает в *this значение m.find2 (rank_, i_, j_, 1)
2371 Возвращает *this
```

<a id="sym-1711909"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2374 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator --()
```

Границы Ctags · строки 2374–2395

```
2375 Если (rank_ == 1 && layout_type::fast_j ())
2376   Операция — -- it_
2377 Иначе
2378   Объявляет — const self_type &m = (*this) ();
2379   Если (rank_ == 0)
2380     Операция — -- itv_
2381     Записывает в j_ значение itv_->first
2382   Иначе
2383     Записывает в j_ значение index2 () - 1
2386   Если (rank_ == 1 && -- itv_ == m.end2 ().itv_)
2387     Записывает в *this значение m.find2 (rank_, i_, j_, -1)
2388   Иначе
2388     Если (rank_ == 1)
2389       Записывает в it_ значение (*itv_).second.begin ()
2390       Если (it_ == (*itv_).second.end () || index1 () != i_)
2391         Записывает в *this значение m.find2 (rank_, i_, j_, -1)
2394 Возвращает *this
```

<a id="sym-1711910"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2399 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator *() const
```

AST · строки 2399–2407

```
2400 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2401 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2402 Если (rank_ == 1)
2403   Возвращает (*it_).second
2404 Иначе
2405   Возвращает (*this) () (i_, j_)
```

<a id="sym-1711911"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2414 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::begin() const
```

AST · строки 2414–2417

```
2415 Объявляет — const self_type &m = (*this) ();
2416 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1711912"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2422 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::cbegin() const
```

AST · строки 2422–2424

```
2423 Возвращает begin ()
```

<a id="sym-1711913"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2429 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::end() const
```

AST · строки 2429–2432

```
2430 Объявляет — const self_type &m = (*this) ();
2431 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1711914"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2437 · function

```
BOOST_UBLAS_INLINE typename self_type::const_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::cend() const
```

AST · строки 2437–2439

```
2438 Возвращает end ()
```

<a id="sym-1711915"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2444 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::rbegin() const
```

AST · строки 2444–2446

```
2445 Возвращает const_reverse_iterator1 (end ())
```

<a id="sym-1711916"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2451 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::crbegin() const
```

AST · строки 2451–2453

```
2452 Возвращает rbegin ()
```

<a id="sym-1711917"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2458 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::rend() const
```

AST · строки 2458–2460

```
2459 Возвращает const_reverse_iterator1 (begin ())
```

<a id="sym-1711918"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2465 · function

```
BOOST_UBLAS_INLINE typename self_type::const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::crend() const
```

AST · строки 2465–2467

```
2466 Возвращает rend ()
```

<a id="sym-1711919"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2472 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::index1() const
```

AST · строки 2472–2479

```
2473 Если (rank_ == 1)
2474   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*itv_).first, (*it_).first) < (*this) ().size1 (), bad_index ())
2475   Возвращает layout_type::index_M ((*itv_).first, (*it_).first)
2476 Иначе
2477   Возвращает i_
```

<a id="sym-1711920"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2481 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::index2() const
```

AST · строки 2481–2489

```
2482 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
2483 Если (rank_ == 1)
2484   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*itv_).first, (*it_).first) < (*this) ().size2 (), bad_index ())
2485   Возвращает layout_type::index_m ((*itv_).first, (*it_).first)
2486 Иначе
2487   Возвращает j_
```

<a id="sym-1711921"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2493 · function

```
BOOST_UBLAS_INLINE const_iterator2 & boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator =(const const_iterator2 & it)
```

Границы Ctags · строки 2493–2501

```
2494 Вызывает container_const_reference<self_type>::assign (&it ())
2495 Записывает в rank_ значение it.rank_
2496 Записывает в i_ значение it.i_
2497 Записывает в j_ значение it.j_
2498 Записывает в itv_ значение it.itv_
2499 Записывает в it_ значение it.it_
2500 Возвращает *this
```

<a id="sym-1711922"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2505 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_vector_of_mapped_vector::const_iterator2::operator ==(const const_iterator2 & it) const
```

AST · строки 2505–2513

```
2506 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2508 Если (rank_ == 1 || it.rank_ == 1)
2509   Возвращает it_ == it.it_
2510 Иначе
2511   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711923"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2524 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::begin2() const
```

AST · строки 2524–2526

```
2525 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711924"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::cbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2528 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::cbegin2() const
```

AST · строки 2528–2530

```
2529 Возвращает begin2 ()
```

<a id="sym-1711925"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2532 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::end2() const
```

AST · строки 2532–2534

```
2533 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1711926"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::cend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2536 · function

```
BOOST_UBLAS_INLINE const_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::cend2() const
```

AST · строки 2536–2538

```
2537 Возвращает end2 ()
```

<a id="sym-1711927"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2555 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::iterator2()
```

AST · строки 2555–2556

```
2555 Инициализирует — : container_reference<self_type> (), rank_ (), i_ (), j_ (), itv_ (), it_ ()
2556 Пустое тело функции.
```

<a id="sym-1711928"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2558 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::iterator2(self_type & m,int rank,size_type i,size_type j,const vector_subiterator_type & itv,const subiterator_type & it)
```

AST · строки 2558–2559

```
2558 Инициализирует — : container_reference<self_type> (m), rank_ (rank), i_ (i), j_ (j), itv_ (itv), it_ (it)
2559 Пустое тело функции.
```

<a id="sym-1711929"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2563 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator ++()
```

Границы Ctags · строки 2563–2583

```
2564 Если (rank_ == 1 && layout_type::fast_j ())
2565   Операция — ++ it_
2566 Иначе
2567   Объявляет — self_type &m = (*this) ();
2568   Если (rank_ == 0)
2569     Операция — ++ itv_
2570     Записывает в j_ значение itv_->first
2571   Иначе
2572     Записывает в j_ значение index2 () + 1
2574   Если (rank_ == 1 && ++ itv_ == m.end2 ().itv_)
2575     Записывает в *this значение m.find2 (rank_, i_, j_, 1)
2576   Иначе
2576     Если (rank_ == 1)
2577       Записывает в it_ значение (*itv_).second.begin ()
2578       Если (it_ == (*itv_).second.end () || index1 () != i_)
2579         Записывает в *this значение m.find2 (rank_, i_, j_, 1)
2582 Возвращает *this
```

<a id="sym-1711930"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2585 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator --()
```

Границы Ctags · строки 2585–2606

```
2586 Если (rank_ == 1 && layout_type::fast_j ())
2587   Операция — -- it_
2588 Иначе
2589   Объявляет — self_type &m = (*this) ();
2590   Если (rank_ == 0)
2591     Операция — -- itv_
2592     Записывает в j_ значение itv_->first
2593   Иначе
2594     Записывает в j_ значение index2 () - 1
2597   Если (rank_ == 1 && -- itv_ == m.end2 ().itv_)
2598     Записывает в *this значение m.find2 (rank_, i_, j_, -1)
2599   Иначе
2599     Если (rank_ == 1)
2600       Записывает в it_ значение (*itv_).second.begin ()
2601       Если (it_ == (*itv_).second.end () || index1 () != i_)
2602         Записывает в *this значение m.find2 (rank_, i_, j_, -1)
2605 Возвращает *this
```

<a id="sym-1711931"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2610 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator *() const
```

AST · строки 2610–2618

```
2611 Вызывает BOOST_UBLAS_CHECK (index1 () < (*this) ().size1 (), bad_index ())
2612 Вызывает BOOST_UBLAS_CHECK (index2 () < (*this) ().size2 (), bad_index ())
2613 Если (rank_ == 1)
2614   Возвращает (*it_).second
2615 Иначе
2616   Возвращает (*this) ().at_element (i_, j_)
```

<a id="sym-1711932"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2625 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::begin() const
```

AST · строки 2625–2628

```
2626 Объявляет — self_type &m = (*this) ();
2627 Возвращает m.find1 (1, 0, index2 ())
```

<a id="sym-1711933"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2633 · function

```
BOOST_UBLAS_INLINE typename self_type::iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::end() const
```

AST · строки 2633–2636

```
2634 Объявляет — self_type &m = (*this) ();
2635 Возвращает m.find1 (1, m.size1 (), index2 ())
```

<a id="sym-1711934"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2641 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::rbegin() const
```

AST · строки 2641–2643

```
2642 Возвращает reverse_iterator1 (end ())
```

<a id="sym-1711935"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2648 · function

```
BOOST_UBLAS_INLINE typename self_type::reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::rend() const
```

AST · строки 2648–2650

```
2649 Возвращает reverse_iterator1 (begin ())
```

<a id="sym-1711936"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::index1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2655 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::index1() const
```

AST · строки 2655–2662

```
2656 Если (rank_ == 1)
2657   Вызывает BOOST_UBLAS_CHECK (layout_type::index_M ((*itv_).first, (*it_).first) < (*this) ().size1 (), bad_index ())
2658   Возвращает layout_type::index_M ((*itv_).first, (*it_).first)
2659 Иначе
2660   Возвращает i_
```

<a id="sym-1711937"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::index2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2664 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::index2() const
```

AST · строки 2664–2672

```
2665 Вызывает BOOST_UBLAS_CHECK (*this != (*this) ().find2 (0, i_, (*this) ().size2 ()), bad_index ())
2666 Если (rank_ == 1)
2667   Вызывает BOOST_UBLAS_CHECK (layout_type::index_m ((*itv_).first, (*it_).first) < (*this) ().size2 (), bad_index ())
2668   Возвращает layout_type::index_m ((*itv_).first, (*it_).first)
2669 Иначе
2670   Возвращает j_
```

<a id="sym-1711938"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2676 · function

```
BOOST_UBLAS_INLINE iterator2 & boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator =(const iterator2 & it)
```

Границы Ctags · строки 2676–2684

```
2677 Вызывает container_reference<self_type>::assign (&it ())
2678 Записывает в rank_ значение it.rank_
2679 Записывает в i_ значение it.i_
2680 Записывает в j_ значение it.j_
2681 Записывает в itv_ значение it.itv_
2682 Записывает в it_ значение it.it_
2683 Возвращает *this
```

<a id="sym-1711939"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2688 · function

```
BOOST_UBLAS_INLINE bool boost::numeric::ublas::mapped_vector_of_mapped_vector::iterator2::operator ==(const iterator2 & it) const
```

AST · строки 2688–2696

```
2689 Вызывает BOOST_UBLAS_CHECK (&(*this) () == &it (), external_logic ())
2691 Если (rank_ == 1 || it.rank_ == 1)
2692   Возвращает it_ == it.it_
2693 Иначе
2694   Возвращает i_ == it.i_ && j_ == it.j_
```

<a id="sym-1711940"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::begin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2709 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::begin2()
```

AST · строки 2709–2711

```
2710 Возвращает find2 (0, 0, 0)
```

<a id="sym-1711941"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::end2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2713 · function

```
BOOST_UBLAS_INLINE iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::end2()
```

AST · строки 2713–2715

```
2714 Возвращает find2 (0, 0, size2_)
```

<a id="sym-1711942"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2720 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin1() const
```

AST · строки 2720–2722

```
2721 Возвращает const_reverse_iterator1 (end1 ())
```

<a id="sym-1711943"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::crbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2724 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::crbegin1() const
```

AST · строки 2724–2726

```
2725 Возвращает rbegin1 ()
```

<a id="sym-1711944"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2728 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::rend1() const
```

AST · строки 2728–2730

```
2729 Возвращает const_reverse_iterator1 (begin1 ())
```

<a id="sym-1711945"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::crend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2732 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::crend1() const
```

AST · строки 2732–2734

```
2733 Возвращает rend1 ()
```

<a id="sym-1711946"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2737 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin1()
```

AST · строки 2737–2739

```
2738 Возвращает reverse_iterator1 (end1 ())
```

<a id="sym-1711947"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rend1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2741 · function

```
BOOST_UBLAS_INLINE reverse_iterator1 boost::numeric::ublas::mapped_vector_of_mapped_vector::rend1()
```

AST · строки 2741–2743

```
2742 Возвращает reverse_iterator1 (begin1 ())
```

<a id="sym-1711948"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2746 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin2() const
```

AST · строки 2746–2748

```
2747 Возвращает const_reverse_iterator2 (end2 ())
```

<a id="sym-1711949"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::crbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2750 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::crbegin2() const
```

AST · строки 2750–2752

```
2751 Возвращает rbegin2 ()
```

<a id="sym-1711950"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2754 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::rend2() const
```

AST · строки 2754–2756

```
2755 Возвращает const_reverse_iterator2 (begin2 ())
```

<a id="sym-1711951"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::crend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2758 · function

```
BOOST_UBLAS_INLINE const_reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::crend2() const
```

AST · строки 2758–2760

```
2759 Возвращает rend2 ()
```

<a id="sym-1711952"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2763 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::rbegin2()
```

AST · строки 2763–2765

```
2764 Возвращает reverse_iterator2 (end2 ())
```

<a id="sym-1711953"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::rend2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2767 · function

```
BOOST_UBLAS_INLINE reverse_iterator2 boost::numeric::ublas::mapped_vector_of_mapped_vector::rend2()
```

AST · строки 2767–2769

```
2768 Возвращает reverse_iterator2 (begin2 ())
```

<a id="sym-1711954"></a>

## boost::numeric::ublas::mapped_vector_of_mapped_vector::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2773 · function

```
void boost::numeric::ublas::mapped_vector_of_mapped_vector::serialize(Archive & ar,const unsigned int)
```

AST · строки 2773–2783

```
2774 Объявляет — serialization::collection_size_type s1 (size1_);
2775 Объявляет — serialization::collection_size_type s2 (size2_);
2776 Операция — ar & serialization::make_nvp("size1",s1)
2777 Операция — ar & serialization::make_nvp("size2",s2)
2778 Если (Archive::is_loading::value)
2779   Записывает в size1_ значение s1
2780   Записывает в size2_ значение s2
2782 Операция — ar & serialization::make_nvp("data", data_)
```

<a id="sym-1711955"></a>

## boost::numeric::ublas::compressed_matrix::compressed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2836 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::compressed_matrix()
```

AST · строки 2836–2843

```
2836 Инициализирует — : matrix_container<self_type> (), size1_ (0), size2_ (0), capacity_ (restrict_capacity (0)), filled1_ (1), filled2_ (0), index1_data_ (layout_type::size_M (size1_, size2_) + 1), index2_data_ (capacity_), value_data_ (capacity_)
2841 Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
2842 Вызывает storage_invariants ()
```

<a id="sym-1711956"></a>

## boost::numeric::ublas::compressed_matrix::compressed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2845 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::compressed_matrix(size_type size1,size_type size2,size_type non_zeros=0)
```

AST · строки 2845–2852

```
2845 Инициализирует — : matrix_container<self_type> (), size1_ (size1), size2_ (size2), capacity_ (restrict_capacity (non_zeros)), filled1_ (1), filled2_ (0), index1_data_ (layout_type::size_M (size1_, size2_) + 1), index2_data_ (capacity_), value_data_ (capacity_)
2850 Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
2851 Вызывает storage_invariants ()
```

<a id="sym-1711957"></a>

## boost::numeric::ublas::compressed_matrix::compressed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2854 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::compressed_matrix(const compressed_matrix & m)
```

AST · строки 2854–2860

```
2854 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1_), size2_ (m.size2_), capacity_ (m.capacity_), filled1_ (m.filled1_), filled2_ (m.filled2_), index1_data_ (m.index1_data_), index2_data_ (m.index2_data_), value_data_ (m.value_data_)
2859 Вызывает storage_invariants ()
```

<a id="sym-1711958"></a>

## boost::numeric::ublas::compressed_matrix::compressed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2863 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::compressed_matrix(const coordinate_matrix<T,L,IB,IA,TA> & m)
```

AST · строки 2863–2884

```
2863 Инициализирует — : matrix_container<self_type> (), size1_ (m.size1()), size2_ (m.size2()), index1_data_ (layout_type::size_M (size1_, size2_) + 1)
2868 Вызывает m.sort()
2869 Вызывает reserve(m.nnz(), false)
2870 Записывает в filled2_ значение m.nnz()
2871 Объявляет — const_subiterator_type i_start = m.index1_data().begin();
2872 Объявляет — const_subiterator_type i_end = (i_start + filled2_);
2873 Объявляет — const_subiterator_type i = i_start;
2874 Объявляет — size_type r = 1;
2875 Цикл — for (; (r < layout_type::size_M (size1_, size2_)) && (i != i_end); ++r)
2876   Записывает в i значение std::lower_bound(i, i_end, r)
2877   Записывает в index1_data_[r] значение k_based( i - i_start )
2879 Записывает в filled1_ значение r + 1
2880 Вызывает std::copy( m.index2_data().begin(), m.index2_data().begin() + filled2_, index2_data_.begin())
2881 Вызывает std::copy( m.value_data().begin(), m.value_data().begin() + filled2_, value_data_.begin())
2882 Записывает в index1_data_ [filled1_ - 1] значение k_based(filled2_)
2883 Вызывает storage_invariants ()
```

<a id="sym-1711959"></a>

## boost::numeric::ublas::compressed_matrix::compressed_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2888 · function

```
BOOST_UBLAS_INLINE boost::numeric::ublas::compressed_matrix::compressed_matrix(const matrix_expression<AE> & ae,size_type non_zeros=0)
```

AST · строки 2888–2897

```
2888 Инициализирует — : matrix_container<self_type> (), size1_ (ae ().size1 ()), size2_ (ae ().size2 ()), capacity_ (restrict_capacity (non_zeros)), filled1_ (1), filled2_ (0), index1_data_ (layout_type::size_M (ae ().size1 (), ae ().size2 ()) + 1), index2_data_ (capacity_), value_data_ (capacity_)
2894 Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
2895 Вызывает storage_invariants ()
2896 Вызывает matrix_assign<scalar_assign> (*this, ae)
```

<a id="sym-1711960"></a>

## boost::numeric::ublas::compressed_matrix::size1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2901 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::size1() const
```

AST · строки 2901–2903

```
2902 Возвращает size1_
```

<a id="sym-1711961"></a>

## boost::numeric::ublas::compressed_matrix::size2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2905 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::size2() const
```

AST · строки 2905–2907

```
2906 Возвращает size2_
```

<a id="sym-1711962"></a>

## boost::numeric::ublas::compressed_matrix::nnz_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2909 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::nnz_capacity() const
```

AST · строки 2909–2911

```
2910 Возвращает capacity_
```

<a id="sym-1711963"></a>

## boost::numeric::ublas::compressed_matrix::nnz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2913 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::nnz() const
```

AST · строки 2913–2915

```
2914 Возвращает filled2_
```

<a id="sym-1711964"></a>

## boost::numeric::ublas::compressed_matrix::index_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2919 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::index_base()
```

AST · строки 2919–2921

```
2920 Возвращает IB
```

<a id="sym-1711965"></a>

## boost::numeric::ublas::compressed_matrix::filled1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2923 · function

```
BOOST_UBLAS_INLINE array_size_type boost::numeric::ublas::compressed_matrix::filled1() const
```

AST · строки 2923–2925

```
2924 Возвращает filled1_
```

<a id="sym-1711966"></a>

## boost::numeric::ublas::compressed_matrix::filled2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2927 · function

```
BOOST_UBLAS_INLINE array_size_type boost::numeric::ublas::compressed_matrix::filled2() const
```

AST · строки 2927–2929

```
2928 Возвращает filled2_
```

<a id="sym-1711967"></a>

## boost::numeric::ublas::compressed_matrix::index1_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2931 · function

```
BOOST_UBLAS_INLINE const index_array_type & boost::numeric::ublas::compressed_matrix::index1_data() const
```

Границы Ctags · строки 2931–2933

```
2932 Возвращает index1_data_
```

<a id="sym-1711968"></a>

## boost::numeric::ublas::compressed_matrix::index2_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2935 · function

```
BOOST_UBLAS_INLINE const index_array_type & boost::numeric::ublas::compressed_matrix::index2_data() const
```

Границы Ctags · строки 2935–2937

```
2936 Возвращает index2_data_
```

<a id="sym-1711969"></a>

## boost::numeric::ublas::compressed_matrix::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2939 · function

```
BOOST_UBLAS_INLINE const value_array_type & boost::numeric::ublas::compressed_matrix::value_data() const
```

Границы Ctags · строки 2939–2941

```
2940 Возвращает value_data_
```

<a id="sym-1711970"></a>

## boost::numeric::ublas::compressed_matrix::set_filled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2943 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::set_filled(const array_size_type & filled1,const array_size_type & filled2)
```

AST · строки 2943–2947

```
2944 Записывает в filled1_ значение filled1
2945 Записывает в filled2_ значение filled2
2946 Вызывает storage_invariants ()
```

<a id="sym-1711971"></a>

## boost::numeric::ublas::compressed_matrix::index1_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2949 · function

```
BOOST_UBLAS_INLINE index_array_type & boost::numeric::ublas::compressed_matrix::index1_data()
```

Границы Ctags · строки 2949–2951

```
2950 Возвращает index1_data_
```

<a id="sym-1711972"></a>

## boost::numeric::ublas::compressed_matrix::index2_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2953 · function

```
BOOST_UBLAS_INLINE index_array_type & boost::numeric::ublas::compressed_matrix::index2_data()
```

Границы Ctags · строки 2953–2955

```
2954 Возвращает index2_data_
```

<a id="sym-1711973"></a>

## boost::numeric::ublas::compressed_matrix::value_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2957 · function

```
BOOST_UBLAS_INLINE value_array_type & boost::numeric::ublas::compressed_matrix::value_data()
```

Границы Ctags · строки 2957–2959

```
2958 Возвращает value_data_
```

<a id="sym-1711974"></a>

## boost::numeric::ublas::compressed_matrix::complete_index1_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2961 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::complete_index1_data()
```

AST · строки 2961–2966

```
2962 Цикл с условием — while (filled1_ <= layout_type::size_M (size1_, size2_))
2963   Записывает в this->index1_data_ [filled1_] значение k_based (filled2_)
2964   Операция — ++ this->filled1_
```

<a id="sym-1711975"></a>

## boost::numeric::ublas::compressed_matrix::restrict_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2971 · function

```
BOOST_UBLAS_INLINE size_type boost::numeric::ublas::compressed_matrix::restrict_capacity(size_type non_zeros) const
```

AST · строки 2971–2978

```
2972 Записывает в non_zeros значение (std::max) (non_zeros, (std::min) (size1_, size2_))
2975 Если (size1_ > 0 && non_zeros / size1_ >= size2_)
2976   Записывает в non_zeros значение size1_ * size2_
2977 Возвращает non_zeros
```

<a id="sym-1711976"></a>

## boost::numeric::ublas::compressed_matrix::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2981 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::resize(size_type size1,size_type size2,bool preserve=true)
```

AST · строки 2981–2994

```
2983 Вызывает BOOST_UBLAS_CHECK (!preserve, internal_logic ())
2984 Записывает в size1_ значение size1
2985 Записывает в size2_ значение size2
2986 Записывает в capacity_ значение restrict_capacity (capacity_)
2987 Записывает в filled1_ значение 1
2988 Записывает в filled2_ значение 0
2989 Вызывает index1_data_.resize (layout_type::size_M (size1_, size2_) + 1)
2990 Вызывает index2_data_.resize (capacity_)
2991 Вызывает value_data_.resize (capacity_)
2992 Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
2993 Вызывает storage_invariants ()
```

<a id="sym-1711977"></a>

## boost::numeric::ublas::compressed_matrix::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 2998 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::reserve(size_type non_zeros,bool preserve=true)
```

AST · строки 2998–3013

```
2999 Записывает в capacity_ значение restrict_capacity (non_zeros)
3000 Если (preserve)
3001   Вызывает index2_data_.resize (capacity_, size_type ())
3002   Вызывает value_data_.resize (capacity_, value_type ())
3003   Записывает в filled2_ значение (std::min) (capacity_, filled2_)
3005 Иначе
3006   Вызывает index2_data_.resize (capacity_)
3007   Вызывает value_data_.resize (capacity_)
3008   Записывает в filled1_ значение 1
3009   Записывает в filled2_ значение 0
3010   Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
3012 Вызывает storage_invariants ()
```

<a id="sym-1711978"></a>

## boost::numeric::ublas::compressed_matrix::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3017 · function

```
BOOST_UBLAS_INLINE pointer boost::numeric::ublas::compressed_matrix::find_element(size_type i,size_type j)
```

AST · строки 3017–3019

```
3018 Возвращает const_cast<pointer> (const_cast<const self_type&>(*this).find_element (i, j))
```

<a id="sym-1711979"></a>

## boost::numeric::ublas::compressed_matrix::find_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3021 · function

```
BOOST_UBLAS_INLINE const_pointer boost::numeric::ublas::compressed_matrix::find_element(size_type i,size_type j) const
```

AST · строки 3021–3033

```
3022 Объявляет — size_type element1 (layout_type::index_M (i, j));
3023 Объявляет — size_type element2 (layout_type::index_m (i, j));
3024 Если (filled1_ <= element1 + 1)
3025   Возвращает 0
3026 Объявляет — vector_const_subiterator_type itv (index1_data_.begin () + element1);
3027 Объявляет — const_subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3028 Объявляет — const_subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3029 Объявляет — const_subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (element2), std::less<size_type> ()));
3030 Если (it == it_end || *it != k_based (element2))
3031   Возвращает 0
3032 Возвращает &value_data_ [it - index2_data_.begin ()]
```

<a id="sym-1711980"></a>

## boost::numeric::ublas::compressed_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3037 · function

```
BOOST_UBLAS_INLINE const_reference boost::numeric::ublas::compressed_matrix::operator () (size_type i,size_type j) const
```

AST · строки 3037–3043

```
3038 Объявляет — const_pointer p = find_element (i, j);
3039 Если (p)
3040   Возвращает *p
3041 Иначе
3042   Возвращает zero_
```

<a id="sym-1711981"></a>

## boost::numeric::ublas::compressed_matrix::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3045 · function

```
BOOST_UBLAS_INLINE reference boost::numeric::ublas::compressed_matrix::operator () (size_type i,size_type j)
```

AST · строки 3045–3059

```
3046 Ветка препроцессора — #ifndef BOOST_UBLAS_STRICT_MATRIX_SPARSE
3047   Объявляет — size_type element1 (layout_type::index_M (i, j));
3048   Объявляет — size_type element2 (layout_type::index_m (i, j));
3049   Если (filled1_ <= element1 + 1)
3050     Возвращает insert_element (i, j, value_type/*zero*/())
3051   Объявляет — pointer p = find_element (i, j);
3052   Если (p)
3053     Возвращает *p
3054   Иначе
3055     Возвращает insert_element (i, j, value_type/*zero*/())
3056   Ветка препроцессора — #else
3057     Возвращает reference (*this, i, j)
```

<a id="sym-1711982"></a>

## boost::numeric::ublas::compressed_matrix::insert_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3063 · function

```
BOOST_UBLAS_INLINE true_reference boost::numeric::ublas::compressed_matrix::insert_element(size_type i,size_type j,const_reference t)
```

AST · строки 3063–3093

```
3064 Вызывает BOOST_UBLAS_CHECK (!find_element (i, j), bad_index ())
3065 Если (filled2_ >= capacity_)
3066   Вызывает reserve (2 * filled2_, true)
3067 Вызывает BOOST_UBLAS_CHECK (filled2_ < capacity_, internal_logic ())
3068 Объявляет — size_type element1 = layout_type::index_M (i, j);
3069 Объявляет — size_type element2 = layout_type::index_m (i, j);
3070 Цикл с условием — while (filled1_ <= element1 + 1)
3071   Записывает в index1_data_ [filled1_] значение k_based (filled2_)
3072   Операция — ++ filled1_
3074 Объявляет — vector_subiterator_type itv (index1_data_.begin () + element1);
3075 Объявляет — subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3076 Объявляет — subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3077 Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (element2), std::less<size_type> ()));
3078 Объявляет — typename std::iterator_traits<subiterator_type>::difference_type n = it - index2_data_.begin ();
3079 Вызывает BOOST_UBLAS_CHECK (it == it_end || *it != k_based (element2), internal_logic ())
3080 Операция — ++ filled2_
3081 Записывает в it значение index2_data_.begin () + n
3082 Вызывает std::copy_backward (it, index2_data_.begin () + filled2_ - 1, index2_data_.begin () + filled2_)
3083 Записывает в *it значение k_based (element2)
3084 Объявляет — typename value_array_type::iterator itt (value_data_.begin () + n);
3085 Вызывает std::copy_backward (itt, value_data_.begin () + filled2_ - 1, value_data_.begin () + filled2_)
3086 Записывает в *itt значение t
3087 Цикл с условием — while (element1 + 1 < filled1_)
3088   Операция — ++ index1_data_ [element1 + 1]
3089   Операция — ++ element1
3091 Вызывает storage_invariants ()
3092 Возвращает *itt
```

<a id="sym-1711983"></a>

## boost::numeric::ublas::compressed_matrix::erase_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3095 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::erase_element(size_type i,size_type j)
```

AST · строки 3095–3120

```
3096 Объявляет — size_type element1 = layout_type::index_M (i, j);
3097 Объявляет — size_type element2 = layout_type::index_m (i, j);
3098 Если (element1 + 1 >= filled1_)
3099   Завершает вызов без значения
3100 Объявляет — vector_subiterator_type itv (index1_data_.begin () + element1);
3101 Объявляет — subiterator_type it_begin (index2_data_.begin () + zero_based (*itv));
3102 Объявляет — subiterator_type it_end (index2_data_.begin () + zero_based (*(itv + 1)));
3103 Объявляет — subiterator_type it (detail::lower_bound (it_begin, it_end, k_based (element2), std::less<size_type> ()));
3104 Если (it != it_end && *it == k_based (element2))
3105   Объявляет — typename std::iterator_traits<subiterator_type>::difference_type n = it - index2_data_.begin ();
3106   Вызывает std::copy (it + 1, index2_data_.begin () + filled2_, it)
3107   Объявляет — typename value_array_type::iterator itt (value_data_.begin () + n);
3108   Вызывает std::copy (itt + 1, value_data_.begin () + filled2_, itt)
3109   Операция — -- filled2_
3110   Цикл с условием — while (index1_data_ [filled1_ - 2] > k_based (filled2_))
3111     Записывает в index1_data_ [filled1_ - 1] значение 0
3112     Операция — -- filled1_
3114   Цикл с условием — while (element1 + 1 < filled1_)
3115     Операция — -- index1_data_ [element1 + 1]
3116     Операция — ++ element1
3119 Вызывает storage_invariants ()
```

<a id="sym-1711984"></a>

## boost::numeric::ublas::compressed_matrix::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3124 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::clear()
```

AST · строки 3124–3129

```
3125 Записывает в filled1_ значение 1
3126 Записывает в filled2_ значение 0
3127 Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
3128 Вызывает storage_invariants ()
```

<a id="sym-1711985"></a>

## boost::numeric::ublas::compressed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3133 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator =(const compressed_matrix & m)
```

Границы Ctags · строки 3133–3146

```
3134 Если (this != &m)
3135   Записывает в size1_ значение m.size1_
3136   Записывает в size2_ значение m.size2_
3137   Записывает в capacity_ значение m.capacity_
3138   Записывает в filled1_ значение m.filled1_
3139   Записывает в filled2_ значение m.filled2_
3140   Записывает в index1_data_ значение m.index1_data_
3141   Записывает в index2_data_ значение m.index2_data_
3142   Записывает в value_data_ значение m.value_data_
3144 Вызывает storage_invariants ()
3145 Возвращает *this
```

<a id="sym-1711986"></a>

## boost::numeric::ublas::compressed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3149 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator =(const matrix_container<C> & m)
```

Границы Ctags · строки 3149–3153

```
3150 Вызывает resize (m ().size1 (), m ().size2 (), false)
3151 Вызывает assign (m)
3152 Возвращает *this
```

<a id="sym-1711987"></a>

## boost::numeric::ublas::compressed_matrix::assign_temporary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3155 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::assign_temporary(compressed_matrix & m)
```

Границы Ctags · строки 3155–3158

```
3156 Вызывает swap (m)
3157 Возвращает *this
```

<a id="sym-1711988"></a>

## boost::numeric::ublas::compressed_matrix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3161 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator =(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3161–3164

```
3162 Объявляет — self_type temporary (ae, capacity_);
3163 Возвращает assign_temporary (temporary)
```

<a id="sym-1711989"></a>

## boost::numeric::ublas::compressed_matrix::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3167 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3167–3170

```
3168 Вызывает matrix_assign<scalar_assign> (*this, ae)
3169 Возвращает *this
```

<a id="sym-1711990"></a>

## boost::numeric::ublas::compressed_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3173 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator +=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3173–3176

```
3174 Объявляет — self_type temporary (*this + ae, capacity_);
3175 Возвращает assign_temporary (temporary)
```

<a id="sym-1711991"></a>

## boost::numeric::ublas::compressed_matrix::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3179 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator +=(const matrix_container<C> & m)
```

Границы Ctags · строки 3179–3182

```
3180 Вызывает plus_assign (m)
3181 Возвращает *this
```

<a id="sym-1711992"></a>

## boost::numeric::ublas::compressed_matrix::plus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3185 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::plus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3185–3188

```
3186 Вызывает matrix_assign<scalar_plus_assign> (*this, ae)
3187 Возвращает *this
```

<a id="sym-1711993"></a>

## boost::numeric::ublas::compressed_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3191 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator -=(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3191–3194

```
3192 Объявляет — self_type temporary (*this - ae, capacity_);
3193 Возвращает assign_temporary (temporary)
```

<a id="sym-1711994"></a>

## boost::numeric::ublas::compressed_matrix::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3197 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator -=(const matrix_container<C> & m)
```

Границы Ctags · строки 3197–3200

```
3198 Вызывает minus_assign (m)
3199 Возвращает *this
```

<a id="sym-1711995"></a>

## boost::numeric::ublas::compressed_matrix::minus_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3203 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::minus_assign(const matrix_expression<AE> & ae)
```

Границы Ctags · строки 3203–3206

```
3204 Вызывает matrix_assign<scalar_minus_assign> (*this, ae)
3205 Возвращает *this
```

<a id="sym-1711996"></a>

## boost::numeric::ublas::compressed_matrix::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3209 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator *=(const AT & at)
```

Границы Ctags · строки 3209–3212

```
3210 Вызывает matrix_assign_scalar<scalar_multiplies_assign> (*this, at)
3211 Возвращает *this
```

<a id="sym-1711997"></a>

## boost::numeric::ublas::compressed_matrix::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3215 · function

```
BOOST_UBLAS_INLINE compressed_matrix & boost::numeric::ublas::compressed_matrix::operator /=(const AT & at)
```

Границы Ctags · строки 3215–3218

```
3216 Вызывает matrix_assign_scalar<scalar_divides_assign> (*this, at)
3217 Возвращает *this
```

<a id="sym-1711998"></a>

## boost::numeric::ublas::compressed_matrix::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3222 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::swap(compressed_matrix & m)
```

AST · строки 3222–3234

```
3223 Если (this != &m)
3224   Вызывает std::swap (size1_, m.size1_)
3225   Вызывает std::swap (size2_, m.size2_)
3226   Вызывает std::swap (capacity_, m.capacity_)
3227   Вызывает std::swap (filled1_, m.filled1_)
3228   Вызывает std::swap (filled2_, m.filled2_)
3229   Вызывает index1_data_.swap (m.index1_data_)
3230   Вызывает index2_data_.swap (m.index2_data_)
3231   Вызывает value_data_.swap (m.value_data_)
3233 Вызывает storage_invariants ()
```

<a id="sym-1711999"></a>

## boost::numeric::ublas::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3236 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::swap(compressed_matrix & m1,compressed_matrix & m2)
```

AST · строки 3236–3238

```
3237 Вызывает m1.swap (m2)
```

<a id="sym-1712000"></a>

## boost::numeric::ublas::compressed_matrix::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/numeric/ublas/matrix_sparse.hpp, строка 3242 · function

```
BOOST_UBLAS_INLINE void boost::numeric::ublas::compressed_matrix::push_back(size_type i,size_type j,const_reference t)
```

AST · строки 3242–3261

```
3243 Если (filled2_ >= capacity_)
3244   Вызывает reserve (2 * filled2_, true)
3245 Вызывает BOOST_UBLAS_CHECK (filled2_ < capacity_, internal_logic ())
3246 Объявляет — size_type element1 = layout_type::index_M (i, j);
3247 Объявляет — size_type element2 = layout_type::index_m (i, j);
3248 Цикл с условием — while (filled1_ < element1 + 2)
3249   Записывает в index1_data_ [filled1_] значение k_based (filled2_)
3250   Операция — ++ filled1_
3253 Вызывает BOOST_UBLAS_CHECK ((filled1_ == element1 + 2 && (filled2_ == zero_based (index1_data_ [filled1_ - 2]) || index2_data_ [filled2_ - 1] < k_based (element2))), external_logic ())
3256 Операция — ++ filled2_
3257 Записывает в index1_data_ [filled1_ - 1] значение k_based (filled2_)
3258 Записывает в index2_data_ [filled2_ - 1] значение k_based (element2)
3259 Записывает в value_data_ [filled2_ - 1] значение t
3260 Вызывает storage_invariants ()
```

