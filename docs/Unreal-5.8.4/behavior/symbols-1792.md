# Записи 1791001–1792000

[По модулям](README.md) · [Предыдущий том](symbols-1791.md) · [Следующий том](symbols-1793.md)

<a id="sym-1791001"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 718 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setZero(NoChange_t,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791002"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 719 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setZero(Index rows,NoChange_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791003"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 722 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setOnes(Index size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791004"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 723 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setOnes(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791005"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 724 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setOnes(NoChange_t,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791006"></a>

## Eigen::PlainObjectBase::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 725 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setOnes(Index rows,NoChange_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791007"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 728 · prototype

```
Derived & Eigen::PlainObjectBase::setRandom(Index size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791008"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 729 · prototype

```
Derived & Eigen::PlainObjectBase::setRandom(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791009"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 730 · prototype

```
Derived & Eigen::PlainObjectBase::setRandom(NoChange_t,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791010"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 731 · prototype

```
Derived & Eigen::PlainObjectBase::setRandom(Index rows,NoChange_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791011"></a>

## Eigen::PlainObjectBase::_resize_to_match

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 747 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_resize_to_match(const EigenBase<OtherDerived> & other)
```

AST · строки 747–757

```
749 Ветка препроцессора — #ifdef EIGEN_NO_AUTOMATIC_RESIZING
750   Вызывает eigen_assert((this->size()==0 || (IsVectorAtCompileTime ? (this->size() == other.size()) : (rows() == other.rows() && cols() == other.cols()))) && "Size mismatch. Automatic resizing is disabled because EIGEN_NO_AUTOMATIC_RESIZING is defined")
753   Вызывает EIGEN_ONLY_USED_FOR_DEBUG(other)
754   Ветка препроцессора — #else
755     Вызывает resizeLike(other)
```

<a id="sym-1791012"></a>

## Eigen::PlainObjectBase::_set

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 777 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::_set(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 777–781

```
779 Вызывает internal::call_assignment(this->derived(), other.derived())
780 Возвращает this->derived()
```

<a id="sym-1791013"></a>

## Eigen::PlainObjectBase::_set_noalias

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 790 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::_set_noalias(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 790–799

```
797 Вызывает internal::call_assignment_no_alias(this->derived(), other.derived(), internal::assign_op<Scalar,typename OtherDerived::Scalar>())
798 Возвращает this->derived()
```

<a id="sym-1791014"></a>

## Eigen::PlainObjectBase::_init2

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 803 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init2(Index rows,Index cols,typename internal::enable_if<Base::SizeAtCompileTime!=2,T0>::type * =0)
```

AST с фрагментами · строки 803–811

```
805 Объявляет — const bool t0_is_integer_alike = internal::is_valid_index_type<T0>::value;
806 Объявляет — const bool t1_is_integer_alike = internal::is_valid_index_type<T1>::value;
807 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT(t0_is_integer_alike && t1_is_integer_alike, FLOATING_POINT_ARGUMENT_PASSED__INTEGER_WAS_EXPECTED)
810 Вызывает resize(rows,cols)
```

<a id="sym-1791015"></a>

## Eigen::PlainObjectBase::_init2

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 815 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init2(const T0 & val0,const T1 & val1,typename internal::enable_if<Base::SizeAtCompileTime==2,T0>::type * =0)
```

AST с фрагментами · строки 815–820

```
817 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(PlainObjectBase, 2) m_storage.data()[0] значение Scalar(val0)
819 Записывает в m_storage.data()[1] значение Scalar(val1)
```

<a id="sym-1791016"></a>

## Eigen::PlainObjectBase::_init2

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 824 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init2(const Index & val0,const Index & val1,typename internal::enable_if<(!internal::is_same<Index,Scalar>::value)&& (internal::is_same<T0,Index>::value)&& (internal::is_same<T1,Index>::value)&& Base::SizeAtCompileTime==2,T1>::type * =0)
```

AST с фрагментами · строки 824–833

```
830 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(PlainObjectBase, 2) m_storage.data()[0] значение Scalar(val0)
832 Записывает в m_storage.data()[1] значение Scalar(val1)
```

<a id="sym-1791017"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 839 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(Index size,typename internal::enable_if<(Base::SizeAtCompileTime!=1||!internal::is_convertible<T,Scalar>::value)&& ((!internal::is_same<typename internal::traits<Derived>::XprKind,ArrayXpr>::value||Base::SizeAtCompileTime==Dynamic)),T>::type * =0)
```

AST с фрагментами · строки 839–848

```
843 Объявляет — const bool is_integer_alike = internal::is_valid_index_type<T>::value;
844 Вызывает EIGEN_UNUSED_VARIABLE(is_integer_alike)
845 Вызывает EIGEN_STATIC_ASSERT(is_integer_alike, FLOATING_POINT_ARGUMENT_PASSED__INTEGER_WAS_EXPECTED)
847 Вызывает resize(size)
```

<a id="sym-1791018"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 853 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const Scalar & val0,typename internal::enable_if<Base::SizeAtCompileTime==1&& internal::is_convertible<T,Scalar>::value,T>::type * =0)
```

AST с фрагментами · строки 853–857

```
855 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(PlainObjectBase, 1) m_storage.data()[0] значение val0
```

<a id="sym-1791019"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 862 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const Index & val0,typename internal::enable_if<(!internal::is_same<Index,Scalar>::value)&& (internal::is_same<Index,T>::value)&& Base::SizeAtCompileTime==1&& internal::is_convertible<T,Scalar>::value,T * >::type * =0)
```

AST с фрагментами · строки 862–870

```
868 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(PlainObjectBase, 1) m_storage.data()[0] значение Scalar(val0)
```

<a id="sym-1791020"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 875 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const Scalar * data)
```

AST · строки 875–877

```
876 Вызывает this->_set_noalias(ConstMapType(data))
```

<a id="sym-1791021"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 882 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const DenseBase<OtherDerived> & other)
```

Передаёт управление this->_set_noalias с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 882–884

```
883 Вызывает this->_set_noalias(other)
```

<a id="sym-1791022"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 889 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const Derived & other)
```

Передаёт управление this->_set_noalias с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 889–891

```
890 Вызывает this->_set_noalias(other)
```

<a id="sym-1791023"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 896 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const EigenBase<OtherDerived> & other)
```

AST · строки 896–898

```
897 Записывает в this->derived() значение other
```

<a id="sym-1791024"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 902 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const ReturnByValue<OtherDerived> & other)
```

AST · строки 902–906

```
904 Вызывает resize(other.rows(), other.cols())
905 Вызывает other.evalTo(this->derived())
```

<a id="sym-1791025"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 910 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const RotationBase<OtherDerived,ColsAtCompileTime> & r)
```

AST · строки 910–913

```
912 Записывает в this->derived() значение r
```

<a id="sym-1791026"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 918 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const Scalar & val0,typename internal::enable_if<Base::SizeAtCompileTime!=Dynamic && Base::SizeAtCompileTime!=1&& internal::is_convertible<T,Scalar>::value && internal::is_same<typename internal::traits<Derived>::XprKind,ArrayXpr>::value,T>::type * =0)
```

Передаёт управление Base::setConstant с аргументами val0. Сам вызов записан как отдельная инструкция.

AST · строки 918–925

```
924 Вызывает Base::setConstant(val0)
```

<a id="sym-1791027"></a>

## Eigen::PlainObjectBase::_init1

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 930 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_init1(const Index & val0,typename internal::enable_if<(!internal::is_same<Index,Scalar>::value)&& (internal::is_same<Index,T>::value)&& Base::SizeAtCompileTime!=Dynamic && Base::SizeAtCompileTime!=1&& internal::is_convertible<T,Scalar>::value && internal::is_same<typename internal::traits<Derived>::XprKind,ArrayXpr>::value,T * >::type * =0)
```

Передаёт управление Base::setConstant с аргументами val0. Сам вызов записан как отдельная инструкция.

AST · строки 930–939

```
938 Вызывает Base::setConstant(val0)
```

<a id="sym-1791028"></a>

## Eigen::PlainObjectBase::swap

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 953 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::swap(DenseBase<OtherDerived> & other)
```

AST · строки 953–957

```
955 Операция — enum { SwapPointers = internal::is_same<Derived, OtherDerived>::value && Base::SizeAtCompileTime==Dynamic }
956 Вызывает internal::matrix_swap_impl<Derived, OtherDerived, bool(SwapPointers)>::run(this->derived(), other.derived())
```

<a id="sym-1791029"></a>

## Eigen::PlainObjectBase::swap

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 964 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::swap(DenseBase<OtherDerived> const & other)
```

AST · строки 964–965

```
965 Вызывает Base::swap(other.derived())
```

<a id="sym-1791030"></a>

## Eigen::PlainObjectBase::_check_template_params

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 968 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::_check_template_params()
```

Текст тела в диапазоне Ctags · строки 968–980

```
970 Строка реализации — EIGEN_STATIC_ASSERT((EIGEN_IMPLIES(MaxRowsAtCompileTime==1 && MaxColsAtCompileTime!=1, (int(Options)&RowMajor)==RowMajor)
971 Строка реализации — && EIGEN_IMPLIES(MaxColsAtCompileTime==1 && MaxRowsAtCompileTime!=1, (int(Options)&RowMajor)==0)
972 Строка реализации — && ((RowsAtCompileTime == Dynamic) || (RowsAtCompileTime >= 0))
973 Строка реализации — && ((ColsAtCompileTime == Dynamic) || (ColsAtCompileTime >= 0))
974 Строка реализации — && ((MaxRowsAtCompileTime == Dynamic) || (MaxRowsAtCompileTime >= 0))
975 Строка реализации — && ((MaxColsAtCompileTime == Dynamic) || (MaxColsAtCompileTime >= 0))
976 Строка реализации — && (MaxRowsAtCompileTime == RowsAtCompileTime || RowsAtCompileTime==Dynamic)
977 Строка реализации — && (MaxColsAtCompileTime == ColsAtCompileTime || ColsAtCompileTime==Dynamic)
978 Строка реализации — && (Options & (DontAlign|RowMajor)) == Options),
979 Строка реализации — INVALID_MATRIX_TEMPLATE_PARAMETERS)
```

<a id="sym-1791031"></a>

## Eigen::internal::conservative_resize_like_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 1007 · function

```
void Eigen::internal::conservative_resize_like_impl::run(DenseBase<Derived> & _this,Index rows,Index cols)
```

AST с фрагментами · строки 1007–1028

```
1009 Если (_this.rows() == rows && _this.cols() == cols)
1009   Завершает вызов без значения
1010 Вызывает EIGEN_STATIC_ASSERT_DYNAMIC_SIZE(Derived)
1012 Если ( IsRelocatable && (( Derived::IsRowMajor && _this.cols() == cols) || // row-major and we change only the number of rows (!Derived::IsRowMajor && _this.rows() == rows) ))
1016   Вызывает internal::check_rows_cols_for_overflow<Derived::MaxSizeAtCompileTime>::run(rows, cols)
1017   Вызывает _this.derived().m_storage.conservativeResize(rows*cols,rows,cols)
1019 Иначе
1022   Объявляет — Derived tmp(rows,cols);
1023   Объявляет — const Index common_rows = numext::mini(rows, _this.rows());
1024   Объявляет — const Index common_cols = numext::mini(cols, _this.cols());
1025   Записывает в tmp.block(0,0,common_rows,common_cols) значение _this.block(0,0,common_rows,common_cols)
1026   Вызывает _this.derived().swap(tmp)
```

<a id="sym-1791032"></a>

## Eigen::internal::conservative_resize_like_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 1030 · function

```
void Eigen::internal::conservative_resize_like_impl::run(DenseBase<Derived> & _this,const DenseBase<OtherDerived> & other)
```

AST с фрагментами · строки 1030–1063

```
1032 Если (_this.rows() == other.rows() && _this.cols() == other.cols())
1032   Завершает вызов без значения
1039 Вызывает EIGEN_STATIC_ASSERT_DYNAMIC_SIZE(Derived)
1040 Вызывает EIGEN_STATIC_ASSERT_DYNAMIC_SIZE(OtherDerived)
1042 Если ( IsRelocatable && (( Derived::IsRowMajor && _this.cols() == other.cols()) || // row-major and we change only the number of rows (!Derived::IsRowMajor && _this.rows() == other.rows()) ))
1046   Объявляет — const Index new_rows = other.rows() - _this.rows();
1047   Объявляет — const Index new_cols = other.cols() - _this.cols();
1048   Вызывает _this.derived().m_storage.conservativeResize(other.size(),other.rows(),other.cols())
1049   Если (new_rows>0)
1050     Записывает в _this.bottomRightCorner(new_rows, other.cols()) значение other.bottomRows(new_rows)
1051   Иначе
1051     Если (new_cols>0)
1052       Записывает в _this.bottomRightCorner(other.rows(), new_cols) значение other.rightCols(new_cols)
1054 Иначе
1057   Объявляет — Derived tmp(other);
1058   Объявляет — const Index common_rows = numext::mini(tmp.rows(), _this.rows());
1059   Объявляет — const Index common_cols = numext::mini(tmp.cols(), _this.cols());
1060   Записывает в tmp.block(0,0,common_rows,common_cols) значение _this.block(0,0,common_rows,common_cols)
1061   Вызывает _this.derived().swap(tmp)
```

<a id="sym-1791033"></a>

## Eigen::internal::conservative_resize_like_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 1076 · function

```
void Eigen::internal::conservative_resize_like_impl::run(DenseBase<Derived> & _this,Index size)
```

AST · строки 1076–1084

```
1078 Объявляет — const Index new_rows = Derived::RowsAtCompileTime==1 ? 1 : size;
1079 Объявляет — const Index new_cols = Derived::RowsAtCompileTime==1 ? size : 1;
1080 Если (IsRelocatable)
1081   Вызывает _this.derived().m_storage.conservativeResize(size,new_rows,new_cols)
1082 Иначе
1083   Вызывает Base::run(_this.derived(), new_rows, new_cols)
```

<a id="sym-1791034"></a>

## Eigen::internal::conservative_resize_like_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 1086 · function

```
void Eigen::internal::conservative_resize_like_impl::run(DenseBase<Derived> & _this,const DenseBase<OtherDerived> & other)
```

AST · строки 1086–1101

```
1088 Если (_this.rows() == other.rows() && _this.cols() == other.cols())
1088   Завершает вызов без значения
1090 Объявляет — const Index num_new_elements = other.size() - _this.size();
1092 Объявляет — const Index new_rows = Derived::RowsAtCompileTime==1 ? 1 : other.rows();
1093 Объявляет — const Index new_cols = Derived::RowsAtCompileTime==1 ? other.cols() : 1;
1094 Если (IsRelocatable)
1095   Вызывает _this.derived().m_storage.conservativeResize(other.size(),new_rows,new_cols)
1096 Иначе
1097   Вызывает Base::run(_this.derived(), new_rows, new_cols)
1099 Если (num_new_elements > 0)
1100   Записывает в _this.tail(num_new_elements) значение other.tail(num_new_elements)
```

<a id="sym-1791035"></a>

## Eigen::internal::matrix_swap_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 1108 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::matrix_swap_impl::run(MatrixTypeA & a,MatrixTypeB & b)
```

AST · строки 1108–1111

```
1110 Вызывает a.base().swap(b)
```

<a id="sym-1791036"></a>

## Eigen::internal::matrix_swap_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 1118 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::matrix_swap_impl::run(MatrixTypeA & a,MatrixTypeB & b)
```

AST · строки 1118–1121

```
1120 Вызывает static_cast<typename MatrixTypeA::Base&>(a).m_storage.swap(static_cast<typename MatrixTypeB::Base&>(b).m_storage)
```

<a id="sym-1791037"></a>

## Eigen::Product::Product

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Product::Product(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 94–99

```
94 Инициализирует — : m_lhs(lhs), m_rhs(rhs)
96 Вызывает eigen_assert(lhs.cols() == rhs.rows() && "invalid matrix product" && "if you wanted a coeff-wise or a dot product use the respective explicit functions")
```

<a id="sym-1791038"></a>

## Eigen::Product::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 102 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::Product::rows() const
```

Возвращает результат m_lhs.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–102

```
102 Возвращает m_lhs.rows()
```

<a id="sym-1791039"></a>

## Eigen::Product::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 104 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::Product::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–104

```
104 Возвращает m_rhs.cols()
```

<a id="sym-1791040"></a>

## Eigen::Product::lhs

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const LhsNestedCleaned & Eigen::Product::lhs() const
```

Границы Ctags · строки 107–107

```
107 Возвращает m_lhs
```

<a id="sym-1791041"></a>

## Eigen::Product::rhs

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 109 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const RhsNestedCleaned & Eigen::Product::rhs() const
```

Границы Ctags · строки 109–109

```
109 Возвращает m_rhs
```

<a id="sym-1791042"></a>

## Eigen::internal::dense_product_base::operator const Scalar

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 135 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::dense_product_base::operator const Scalar() const
```

Границы Ctags · строки 135–138

```
137 Возвращает internal::evaluator<ProductXpr>(derived()).coeff(0,0)
```

<a id="sym-1791043"></a>

## Eigen::ProductImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::ProductImpl::coeff(Index row,Index col) const
```

AST · строки 170–176

```
172 Вызывает EIGEN_STATIC_ASSERT(EnableCoeff, THIS_METHOD_IS_ONLY_FOR_INNER_OR_LAZY_PRODUCTS)
173 Вызывает eigen_assert( (Option==LazyProduct) || (this->rows() == 1 && this->cols() == 1) )
175 Возвращает internal::evaluator<Derived>(derived()).coeff(row,col)
```

<a id="sym-1791044"></a>

## Eigen::ProductImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Product.h, строка 178 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::ProductImpl::coeff(Index i) const
```

AST · строки 178–184

```
180 Вызывает EIGEN_STATIC_ASSERT(EnableCoeff, THIS_METHOD_IS_ONLY_FOR_INNER_OR_LAZY_PRODUCTS)
181 Вызывает eigen_assert( (Option==LazyProduct) || (this->rows() == 1 && this->cols() == 1) )
183 Возвращает internal::evaluator<Derived>(derived()).coeff(i)
```

<a id="sym-1791045"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 35 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1791046"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 58 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Границы Ctags · строки 58–60

```
60 Пустое тело функции.
```

<a id="sym-1791047"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Границы Ctags · строки 71–75

```
75 Пустое тело функции.
```

<a id="sym-1791048"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 107–125

```
108 Инициализирует — : m_result(xpr.rows(), xpr.cols())
110 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
124 Вызывает generic_product_impl<Lhs, Rhs, LhsShape, RhsShape, ProductTag>::evalTo(m_result, xpr.lhs(), xpr.rhs())
```

<a id="sym-1791049"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 141 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 141–149

```
143 Объявляет — Index dstRows = src.rows();
144 Объявляет — Index dstCols = src.cols();
145 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
146   Вызывает dst.resize(dstRows, dstCols)
148 Вызывает generic_product_impl<Lhs, Rhs>::evalTo(dst, src.lhs(), src.rhs())
```

<a id="sym-1791050"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 159 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::add_assign_op<Scalar,Scalar> &)
```

AST · строки 159–164

```
161 Вызывает eigen_assert(dst.rows() == src.rows() && dst.cols() == src.cols())
163 Вызывает generic_product_impl<Lhs, Rhs>::addTo(dst, src.lhs(), src.rhs())
```

<a id="sym-1791051"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 174 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::sub_assign_op<Scalar,Scalar> &)
```

AST · строки 174–179

```
176 Вызывает eigen_assert(dst.rows() == src.rows() && dst.cols() == src.cols())
178 Вызывает generic_product_impl<Lhs, Rhs>::subTo(dst, src.lhs(), src.rhs())
```

<a id="sym-1791052"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 194 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const AssignFunc & func)
```

AST · строки 194–197

```
196 Вызывает call_assignment_no_alias(dst, (src.lhs().functor().m_other * src.rhs().lhs())*src.rhs().rhs(), func)
```

<a id="sym-1791053"></a>

## Eigen::internal::assignment_from_xpr_op_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 221 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::assignment_from_xpr_op_product::run(DstXprType & dst,const SrcXprType & src,const InitialFunc &)
```

AST · строки 221–225

```
223 Вызывает call_assignment_no_alias(dst, src.lhs(), Func1())
224 Вызывает call_assignment_no_alias(dst, src.rhs(), Func2())
```

<a id="sym-1791054"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 235 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT(assign_op,scalar_sum_op,add_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-496)

<a id="sym-1791055"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 236 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT(add_assign_op,scalar_sum_op,add_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-496)

<a id="sym-1791056"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 237 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT(sub_assign_op,scalar_sum_op,sub_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-496)

<a id="sym-1791057"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 239 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT(assign_op,scalar_difference_op,sub_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-496)

<a id="sym-1791058"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 240 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT(add_assign_op,scalar_difference_op,sub_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-496)

<a id="sym-1791059"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 241 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_XPR_OP_PRODUCT(sub_assign_op,scalar_difference_op,add_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-496)

<a id="sym-1791060"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 249 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 249–252

```
251 Записывает в dst.coeffRef(0,0) значение (lhs.transpose().cwiseProduct(rhs)).sum()
```

<a id="sym-1791061"></a>

## Eigen::internal::generic_product_impl::addTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 255 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::addTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 255–258

```
257 Обновляет dst.coeffRef(0,0) операцией += с (lhs.transpose().cwiseProduct(rhs)).sum()
```

<a id="sym-1791062"></a>

## Eigen::internal::generic_product_impl::subTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 261 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::subTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 261–262

```
262 Обновляет dst.coeffRef(0,0) операцией -= с (lhs.transpose().cwiseProduct(rhs)).sum()
```

<a id="sym-1791063"></a>

## Eigen::internal::outer_product_selector_run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 272 · function

```
void EIGEN_DEVICE_FUNC Eigen::internal::outer_product_selector_run(Dst & dst,const Lhs & lhs,const Rhs & rhs,const Func & func,const false_type &)
```

AST · строки 272–281

```
274 Объявляет — evaluator<Rhs> rhsEval(rhs);
275 Вызывает ei_declare_local_nested_eval(Lhs,lhs,Rhs::SizeAtCompileTime,actual_lhs)
278 Объявляет — const Index cols = dst.cols();
279 Цикл — for (Index j=0; j<cols; ++j)
280   Вызывает func(dst.col(j), rhsEval.coeff(Index(0),j) * actual_lhs)
```

<a id="sym-1791064"></a>

## Eigen::internal::outer_product_selector_run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 285 · function

```
void EIGEN_DEVICE_FUNC Eigen::internal::outer_product_selector_run(Dst & dst,const Lhs & lhs,const Rhs & rhs,const Func & func,const true_type &)
```

AST · строки 285–294

```
287 Объявляет — evaluator<Lhs> lhsEval(lhs);
288 Вызывает ei_declare_local_nested_eval(Rhs,rhs,Lhs::SizeAtCompileTime,actual_rhs)
291 Объявляет — const Index rows = dst.rows();
292 Цикл — for (Index i=0; i<rows; ++i)
293   Вызывает func(dst.row(i), lhsEval.coeff(i,Index(0)) * actual_rhs)
```

<a id="sym-1791065"></a>

## Eigen::internal::generic_product_impl::set::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 303 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::set::operator ()(const Dst & dst,const Src & src) const
```

AST · строки 303–303

```
303 Записывает в dst.const_cast_derived() значение src
```

<a id="sym-1791066"></a>

## Eigen::internal::generic_product_impl::add::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 304 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::add::operator ()(const Dst & dst,const Src & src) const
```

AST · строки 304–304

```
304 Обновляет dst.const_cast_derived() операцией += с src
```

<a id="sym-1791067"></a>

## Eigen::internal::generic_product_impl::sub::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 305 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::sub::operator ()(const Dst & dst,const Src & src) const
```

AST · строки 305–305

```
305 Обновляет dst.const_cast_derived() операцией -= с src
```

<a id="sym-1791068"></a>

## Eigen::internal::generic_product_impl::adds::adds

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 308 · function

```
Eigen::internal::generic_product_impl::adds::adds(const Scalar & s)
```

AST · строки 308–308

```
308 Инициализирует — : m_scale(s)
308 Пустое тело функции.
```

<a id="sym-1791069"></a>

## Eigen::internal::generic_product_impl::adds::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 309 · function

```
void EIGEN_DEVICE_FUNC Eigen::internal::generic_product_impl::adds::operator ()(const Dst & dst,const Src & src) const
```

AST · строки 309–311

```
310 Обновляет dst.const_cast_derived() операцией += с m_scale * src
```

<a id="sym-1791070"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 315 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 315–318

```
317 Вызывает internal::outer_product_selector_run(dst, lhs, rhs, set(), is_row_major<Dst>())
```

<a id="sym-1791071"></a>

## Eigen::internal::generic_product_impl::addTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 321 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::addTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 321–324

```
323 Вызывает internal::outer_product_selector_run(dst, lhs, rhs, add(), is_row_major<Dst>())
```

<a id="sym-1791072"></a>

## Eigen::internal::generic_product_impl::subTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 327 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::subTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 327–330

```
329 Вызывает internal::outer_product_selector_run(dst, lhs, rhs, sub(), is_row_major<Dst>())
```

<a id="sym-1791073"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 333 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::scaleAndAddTo(Dst & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 333–336

```
335 Вызывает internal::outer_product_selector_run(dst, lhs, rhs, adds(alpha), is_row_major<Dst>())
```

<a id="sym-1791074"></a>

## Eigen::internal::generic_product_impl_base::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 348 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl_base::evalTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 348–349

```
349 Вызывает dst.setZero()
349 Вызывает scaleAndAddTo(dst, lhs, rhs, Scalar(1))
```

<a id="sym-1791075"></a>

## Eigen::internal::generic_product_impl_base::addTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 352 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl_base::addTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 352–353

```
353 Вызывает scaleAndAddTo(dst,lhs, rhs, Scalar(1))
```

<a id="sym-1791076"></a>

## Eigen::internal::generic_product_impl_base::subTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 356 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl_base::subTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 356–357

```
357 Вызывает scaleAndAddTo(dst, lhs, rhs, Scalar(-1))
```

<a id="sym-1791077"></a>

## Eigen::internal::generic_product_impl_base::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 360 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl_base::scaleAndAddTo(Dst & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

Передаёт управление Derived::scaleAndAddTo с аргументами dst,lhs,rhs,alpha. Сам вызов записан как отдельная инструкция.

AST · строки 360–361

```
361 Вызывает Derived::scaleAndAddTo(dst,lhs,rhs,alpha)
```

<a id="sym-1791078"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 376 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 376–389

```
379 Если (lhs.rows() == 1 && rhs.cols() == 1)
380   Обновляет dst.coeffRef(0,0) операцией += с alpha * lhs.row(0).conjugate().dot(rhs.col(0))
381   Завершает вызов без значения
383 Объявляет — LhsNested actual_lhs(lhs);
384 Объявляет — RhsNested actual_rhs(rhs);
385 Вызывает internal::gemv_dense_selector<Side, (int(MatrixType::Flags)&RowMajorBit) ? RowMajor : ColMajor, bool(internal::blas_traits<MatrixType>::HasUsableDirectAccess) >::run(actual_lhs, actual_rhs, dst, alpha)
```

<a id="sym-1791079"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 398 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 398–403

```
402 Вызывает call_assignment_no_alias(dst, lhs.lazyProduct(rhs), internal::assign_op<typename Dst::Scalar,Scalar>())
```

<a id="sym-1791080"></a>

## Eigen::internal::generic_product_impl::addTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 406 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::addTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 406–410

```
409 Вызывает call_assignment_no_alias(dst, lhs.lazyProduct(rhs), internal::add_assign_op<typename Dst::Scalar,Scalar>())
```

<a id="sym-1791081"></a>

## Eigen::internal::generic_product_impl::subTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 413 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::subTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 413–417

```
416 Вызывает call_assignment_no_alias(dst, lhs.lazyProduct(rhs), internal::sub_assign_op<typename Dst::Scalar,Scalar>())
```

<a id="sym-1791082"></a>

## Eigen::internal::generic_product_impl::eval_dynamic

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 435 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::eval_dynamic(Dst & dst,const Lhs & lhs,const Rhs & rhs,const Func & func)
```

AST с фрагментами · строки 435–452

```
437 Операция — enum { HasScalarFactor = blas_traits<Lhs>::HasScalarFactor || blas_traits<Rhs>::HasScalarFactor, ConjLhs = blas_traits<Lhs>::NeedToConjugate, ConjRhs = blas_traits<Rhs>::NeedToConjugate }
444 Объявляет — Scalar actualAlpha = combine_scalar_factors<Scalar>(lhs, rhs);
446 Вызывает eval_dynamic_impl(dst, blas_traits<Lhs>::extract(lhs).template conjugateIf<ConjLhs>(), blas_traits<Rhs>::extract(rhs).template conjugateIf<ConjRhs>(), func, actualAlpha, typename conditional<HasScalarFactor,true_type,false_type>::type())
```

<a id="sym-1791083"></a>

## Eigen::internal::generic_product_impl::eval_dynamic_impl

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 458 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::eval_dynamic_impl(Dst & dst,const LhsT & lhs,const RhsT & rhs,const Func & func,const Scalar & s,false_type)
```

AST · строки 458–463

```
460 Вызывает EIGEN_UNUSED_VARIABLE(s)
461 Вызывает eigen_internal_assert(s==Scalar(1))
462 Вызывает call_restricted_packet_assignment_no_alias(dst, lhs.lazyProduct(rhs), func)
```

<a id="sym-1791084"></a>

## Eigen::internal::generic_product_impl::eval_dynamic_impl

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 467 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::eval_dynamic_impl(Dst & dst,const LhsT & lhs,const RhsT & rhs,const Func & func,const Scalar & s,true_type)
```

AST · строки 467–470

```
469 Вызывает call_restricted_packet_assignment_no_alias(dst, s * lhs.lazyProduct(rhs), func)
```

<a id="sym-1791085"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 499 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 499–522

```
500 Инициализирует — : m_lhs(xpr.lhs()), m_rhs(xpr.rhs()), m_lhsImpl(m_lhs), // FIXME the creation of the evaluator objects should result in a no-op, but check that! m_rhsImpl(m_rhs), // Moreover, they are only useful for the packet path, so we could completely disable them when not needed, // or perhaps declare them on the fly on the packet method... We have experiment to check what's best. m_innerDim(xpr.lhs().cols())
507 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(NumTraits<Scalar>::MulCost)
508 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(NumTraits<Scalar>::AddCost)
509 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
510 Ветка препроцессора — #if 0
511   Операция — std::cerr << "LhsOuterStrideBytes=  " << LhsOuterStrideBytes << "\n"
512   Операция — std::cerr << "RhsOuterStrideBytes=  " << RhsOuterStrideBytes << "\n"
513   Операция — std::cerr << "LhsAlignment=         " << LhsAlignment << "\n"
514   Операция — std::cerr << "RhsAlignment=         " << RhsAlignment << "\n"
515   Операция — std::cerr << "CanVectorizeLhs=      " << CanVectorizeLhs << "\n"
516   Операция — std::cerr << "CanVectorizeRhs=      " << CanVectorizeRhs << "\n"
517   Операция — std::cerr << "CanVectorizeInner=    " << CanVectorizeInner << "\n"
518   Операция — std::cerr << "EvalToRowMajor=       " << EvalToRowMajor << "\n"
519   Операция — std::cerr << "Alignment=            " << Alignment << "\n"
520   Операция — std::cerr << "Flags=                " << Flags << "\n"
```

<a id="sym-1791086"></a>

## Eigen::internal::product_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 604 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CoeffReturnType Eigen::internal::product_evaluator::coeff(Index row,Index col) const
```

AST · строки 604–607

```
606 Возвращает (m_lhs.row(row).transpose().cwiseProduct( m_rhs.col(col) )).sum()
```

<a id="sym-1791087"></a>

## Eigen::internal::product_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 614 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CoeffReturnType Eigen::internal::product_evaluator::coeff(Index index) const
```

AST · строки 614–619

```
616 Объявляет — const Index row = (RowsAtCompileTime == 1 || MaxRowsAtCompileTime==1) ? 0 : index;
617 Объявляет — const Index col = (RowsAtCompileTime == 1 || MaxRowsAtCompileTime==1) ? index : 0;
618 Возвращает (m_lhs.row(row).transpose().cwiseProduct( m_rhs.col(col) )).sum()
```

<a id="sym-1791088"></a>

## Eigen::internal::product_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 623 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const PacketType Eigen::internal::product_evaluator::packet(Index row,Index col) const
```

AST · строки 623–631

```
625 Объявляет — PacketType res;
626 Операция — typedef etor_product_packet_impl<bool(int(Flags)&RowMajorBit) ? RowMajor : ColMajor, Unroll ? int(InnerSize) : Dynamic, LhsEtorType, RhsEtorType, PacketType, LoadMode> PacketImpl;
629 Вызывает PacketImpl::run(row, col, m_lhsImpl, m_rhsImpl, m_innerDim, res)
630 Возвращает res
```

<a id="sym-1791089"></a>

## Eigen::internal::product_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 635 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const PacketType Eigen::internal::product_evaluator::packet(Index index) const
```

AST · строки 635–640

```
637 Объявляет — const Index row = (RowsAtCompileTime == 1 || MaxRowsAtCompileTime==1) ? 0 : index;
638 Объявляет — const Index col = (RowsAtCompileTime == 1 || MaxRowsAtCompileTime==1) ? index : 0;
639 Возвращает packet<LoadMode,PacketType>(row,col)
```

<a id="sym-1791090"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 664 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 664–666

```
665 Инициализирует — : Base(BaseProduct(xpr.lhs(),xpr.rhs()))
666 Пустое тело функции.
```

<a id="sym-1791091"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 676 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index row,Index col,const Lhs & lhs,const Rhs & rhs,Index innerDim,Packet & res)
```

AST · строки 676–680

```
678 Вызывает etor_product_packet_impl<RowMajor, UnrollingIndex-1, Lhs, Rhs, Packet, LoadMode>::run(row, col, lhs, rhs, innerDim, res)
679 Записывает в res значение pmadd(pset1<Packet>(lhs.coeff(row, Index(UnrollingIndex-1))), rhs.template packet<LoadMode,Packet>(Index(UnrollingIndex-1), col), res)
```

<a id="sym-1791092"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 686 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index row,Index col,const Lhs & lhs,const Rhs & rhs,Index innerDim,Packet & res)
```

AST · строки 686–690

```
688 Вызывает etor_product_packet_impl<ColMajor, UnrollingIndex-1, Lhs, Rhs, Packet, LoadMode>::run(row, col, lhs, rhs, innerDim, res)
689 Записывает в res значение pmadd(lhs.template packet<LoadMode,Packet>(row, Index(UnrollingIndex-1)), pset1<Packet>(rhs.coeff(Index(UnrollingIndex-1), col)), res)
```

<a id="sym-1791093"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 696 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index row,Index col,const Lhs & lhs,const Rhs & rhs,Index,Packet & res)
```

AST · строки 696–699

```
698 Записывает в res значение pmul(pset1<Packet>(lhs.coeff(row, Index(0))),rhs.template packet<LoadMode,Packet>(Index(0), col))
```

<a id="sym-1791094"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 705 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index row,Index col,const Lhs & lhs,const Rhs & rhs,Index,Packet & res)
```

AST · строки 705–708

```
707 Записывает в res значение pmul(lhs.template packet<LoadMode,Packet>(row, Index(0)), pset1<Packet>(rhs.coeff(Index(0), col)))
```

<a id="sym-1791095"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 714 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index,Index,const Lhs &,const Rhs &,Index,Packet & res)
```

AST с фрагментами · строки 714–717

```
716 Записывает в res значение pset1<Packet>(typename unpacket_traits<Packet>::type(0))
```

<a id="sym-1791096"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 723 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index,Index,const Lhs &,const Rhs &,Index,Packet & res)
```

AST с фрагментами · строки 723–726

```
725 Записывает в res значение pset1<Packet>(typename unpacket_traits<Packet>::type(0))
```

<a id="sym-1791097"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 732 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index row,Index col,const Lhs & lhs,const Rhs & rhs,Index innerDim,Packet & res)
```

AST с фрагментами · строки 732–737

```
734 Записывает в res значение pset1<Packet>(typename unpacket_traits<Packet>::type(0))
735 Цикл — for(Index i = 0; i < innerDim; ++i)
736   Записывает в res значение pmadd(pset1<Packet>(lhs.coeff(row, i)), rhs.template packet<LoadMode,Packet>(i, col), res)
```

<a id="sym-1791098"></a>

## Eigen::internal::etor_product_packet_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 743 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::etor_product_packet_impl::run(Index row,Index col,const Lhs & lhs,const Rhs & rhs,Index innerDim,Packet & res)
```

AST с фрагментами · строки 743–748

```
745 Записывает в res значение pset1<Packet>(typename unpacket_traits<Packet>::type(0))
746 Цикл — for(Index i = 0; i < innerDim; ++i)
747   Записывает в res значение pmadd(lhs.template packet<LoadMode,Packet>(row, i), pset1<Packet>(rhs.coeff(i, col)), res)
```

<a id="sym-1791099"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 767 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 767–771

```
769 Вызывает triangular_product_impl<Lhs::Mode,true,typename Lhs::MatrixType,false,Rhs, Rhs::ColsAtCompileTime==1> ::run(dst, lhs.nestedExpression(), rhs, alpha)
```

<a id="sym-1791100"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 781 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 781–784

```
783 Вызывает triangular_product_impl<Rhs::Mode,false,Lhs,Lhs::RowsAtCompileTime==1, typename Rhs::MatrixType, false>::run(dst, lhs, rhs.nestedExpression(), alpha)
```

<a id="sym-1791101"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 803 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 803–806

```
805 Вызывает selfadjoint_product_impl<typename Lhs::MatrixType,Lhs::Mode,false,Rhs,0,Rhs::IsVectorAtCompileTime>::run(dst, lhs.nestedExpression(), rhs, alpha)
```

<a id="sym-1791102"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 816 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 816–819

```
818 Вызывает selfadjoint_product_impl<Lhs,0,Lhs::IsVectorAtCompileTime,typename Rhs::MatrixType,Rhs::Mode,false>::run(dst, lhs, rhs.nestedExpression(), alpha)
```

<a id="sym-1791103"></a>

## Eigen::internal::diagonal_product_evaluator_base::diagonal_product_evaluator_base

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 862 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::diagonal_product_evaluator_base::diagonal_product_evaluator_base(const MatrixType & mat,const DiagonalType & diag)
```

Границы Ctags · строки 862–867

```
865 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(NumTraits<Scalar>::MulCost)
866 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1791104"></a>

## Eigen::internal::diagonal_product_evaluator_base::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 869 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::diagonal_product_evaluator_base::coeff(Index idx) const
```

AST · строки 869–875

```
871 Если (AsScalarProduct)
872   Возвращает m_diagImpl.coeff(0) * m_matImpl.coeff(idx)
873 Иначе
874   Возвращает m_diagImpl.coeff(idx) * m_matImpl.coeff(idx)
```

<a id="sym-1791105"></a>

## Eigen::internal::diagonal_product_evaluator_base::packet_impl

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 879 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::diagonal_product_evaluator_base::packet_impl(Index row,Index col,Index id,internal::true_type) const
```

AST · строки 879–883

```
881 Возвращает internal::pmul(m_matImpl.template packet<LoadMode,PacketType>(row, col), internal::pset1<PacketType>(m_diagImpl.coeff(id)))
```

<a id="sym-1791106"></a>

## Eigen::internal::diagonal_product_evaluator_base::packet_impl

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 886 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::diagonal_product_evaluator_base::packet_impl(Index row,Index col,Index id,internal::false_type) const
```

AST · строки 886–894

```
888 Операция — enum { InnerSize = (MatrixType::Flags & RowMajorBit) ? MatrixType::ColsAtCompileTime : MatrixType::RowsAtCompileTime, DiagonalPacketLoadMode = EIGEN_PLAIN_ENUM_MIN(LoadMode,((InnerSize%16) == 0) ? int(Aligned16) : int(evaluator<DiagonalType>::Alignment)) // FIXME hardcoded 16!! }
892 Возвращает internal::pmul(m_matImpl.template packet<LoadMode,PacketType>(row, col), m_diagImpl.template packet<DiagonalPacketLoadMode,PacketType>(id))
```

<a id="sym-1791107"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 918 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

Границы Ctags · строки 918–921

```
920 Пустое тело функции.
```

<a id="sym-1791108"></a>

## Eigen::internal::product_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 923 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::product_evaluator::coeff(Index row,Index col) const
```

AST · строки 923–926

```
925 Возвращает m_diagImpl.coeff(row) * m_matImpl.coeff(row, col)
```

<a id="sym-1791109"></a>

## Eigen::internal::product_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 930 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::product_evaluator::packet(Index row,Index col) const
```

AST с фрагментами · строки 930–936

```
934 Возвращает this->template packet_impl<LoadMode,PacketType>(row,col, row, typename internal::conditional<int(StorageOrder)==RowMajor, internal::true_type, internal::false_type>::type())
```

<a id="sym-1791110"></a>

## Eigen::internal::product_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 939 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::product_evaluator::packet(Index idx) const
```

AST · строки 939–942

```
941 Возвращает packet<LoadMode,PacketType>(int(StorageOrder)==ColMajor?idx:0,int(StorageOrder)==ColMajor?0:idx)
```

<a id="sym-1791111"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 962 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

Границы Ctags · строки 962–965

```
964 Пустое тело функции.
```

<a id="sym-1791112"></a>

## Eigen::internal::product_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 967 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::product_evaluator::coeff(Index row,Index col) const
```

AST · строки 967–970

```
969 Возвращает m_matImpl.coeff(row, col) * m_diagImpl.coeff(col)
```

<a id="sym-1791113"></a>

## Eigen::internal::product_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 974 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::product_evaluator::packet(Index row,Index col) const
```

AST с фрагментами · строки 974–978

```
976 Возвращает this->template packet_impl<LoadMode,PacketType>(row,col, col, typename internal::conditional<int(StorageOrder)==ColMajor, internal::true_type, internal::false_type>::type())
```

<a id="sym-1791114"></a>

## Eigen::internal::product_evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 981 · function

```
EIGEN_STRONG_INLINE PacketType Eigen::internal::product_evaluator::packet(Index idx) const
```

AST · строки 981–984

```
983 Возвращает packet<LoadMode,PacketType>(int(StorageOrder)==ColMajor?idx:0,int(StorageOrder)==ColMajor?0:idx)
```

<a id="sym-1791115"></a>

## Eigen::internal::permutation_matrix_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1007 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::permutation_matrix_product::run(Dest & dst,const PermutationType & perm,const ExpressionType & xpr)
```

AST · строки 1007–1054

```
1009 Объявляет — MatrixType mat(xpr);
1010 Объявляет — const Index n = Side==OnTheLeft ? mat.rows() : mat.cols();
1014 Если (is_same_dense(dst, mat))
1017   Объявляет — Matrix<bool,PermutationType::RowsAtCompileTime,1,0,PermutationType::MaxRowsAtCompileTime> mask(perm.size());
1018   Вызывает mask.fill(false)
1019   Объявляет — Index r = 0;
1020   Цикл с условием — while(r < perm.size())
1023     Цикл с условием — while(r<perm.size() && mask[r])
1023       Операция — r++
1024     Если (r>=perm.size())
1025       Выходит из ближайшего цикла или switch — break;
1027     Объявляет — Index k0 = r++;
1028     Объявляет — Index kPrev = k0;
1029     Записывает в mask.coeffRef(k0) значение true
1030     Цикл — for(Index k=perm.indices().coeff(k0); k!=k0; k=perm.indices().coeff(k))
1032       Вызывает Block<Dest, Side==OnTheLeft ? 1 : Dest::RowsAtCompileTime, Side==OnTheRight ? 1 : Dest::ColsAtCompileTime>(dst, k) .swap(Block<Dest, Side==OnTheLeft ? 1 : Dest::RowsAtCompileTime, Side==OnTheRight ? 1 : Dest::ColsAtCompileTime> (dst,((Side==OnTheLeft) ^ Transposed) ? k0 : kPrev))
1036       Записывает в mask.coeffRef(k) значение true
1037       Записывает в kPrev значение k
1041 Иначе
1043   Цикл — for(Index i = 0; i < n; ++i)
1045     Записывает в Block<Dest, Side==OnTheLeft ? 1 : Dest::RowsAtCompileTime, Side==OnTheRight ? 1 : Dest::ColsAtCompileTime> (dst, ((Side==OnTheLeft) ^ Transposed) ? perm.indices().coeff(i) : i) значение Block<const MatrixTypeCleaned,Side==OnTheLeft ? 1 : MatrixTypeCleaned::RowsAtCompileTime,Side==OnTheRight ? 1 : MatrixTypeCleaned::ColsAtCompileTime> (mat, ((Side==OnTheRight) ^ Transposed) ? perm.indices().coeff(i) : i)
```

<a id="sym-1791116"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1061 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1061–1064

```
1063 Вызывает permutation_matrix_product<Rhs, OnTheLeft, false, MatrixShape>::run(dst, lhs, rhs)
```

<a id="sym-1791117"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1071 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1071–1074

```
1073 Вызывает permutation_matrix_product<Lhs, OnTheRight, false, MatrixShape>::run(dst, rhs, lhs)
```

<a id="sym-1791118"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1081 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Inverse<Lhs> & lhs,const Rhs & rhs)
```

AST · строки 1081–1084

```
1083 Вызывает permutation_matrix_product<Rhs, OnTheLeft, true, MatrixShape>::run(dst, lhs.nestedExpression(), rhs)
```

<a id="sym-1791119"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1091 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Inverse<Rhs> & rhs)
```

AST · строки 1091–1094

```
1093 Вызывает permutation_matrix_product<Lhs, OnTheRight, true, MatrixShape>::run(dst, rhs.nestedExpression(), lhs)
```

<a id="sym-1791120"></a>

## Eigen::internal::transposition_matrix_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1115 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::transposition_matrix_product::run(Dest & dst,const TranspositionType & tr,const ExpressionType & xpr)
```

AST · строки 1115–1131

```
1117 Объявляет — MatrixType mat(xpr);
1118 Операция — typedef typename TranspositionType::StorageIndex StorageIndex;
1119 Объявляет — const Index size = tr.size();
1120 Объявляет — StorageIndex j = 0;
1122 Если (!is_same_dense(dst,mat))
1123   Записывает в dst значение mat
1125 Цикл — for(Index k=(Transposed?size-1:0) ; Transposed?k>=0:k<size ; Transposed?--k:++k)
1126   Если (Index(j=tr.coeff(k))!=k)
1128     Если (Side==OnTheLeft)
1128       Вызывает dst.row(k).swap(dst.row(j))
1129     Иначе
1129       Если (Side==OnTheRight)
1129         Вызывает dst.col(k).swap(dst.col(j))
```

<a id="sym-1791121"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1138 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1138–1141

```
1140 Вызывает transposition_matrix_product<Rhs, OnTheLeft, false, MatrixShape>::run(dst, lhs, rhs)
```

<a id="sym-1791122"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1148 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1148–1151

```
1150 Вызывает transposition_matrix_product<Lhs, OnTheRight, false, MatrixShape>::run(dst, rhs, lhs)
```

<a id="sym-1791123"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1159 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Transpose<Lhs> & lhs,const Rhs & rhs)
```

AST · строки 1159–1162

```
1161 Вызывает transposition_matrix_product<Rhs, OnTheLeft, true, MatrixShape>::run(dst, lhs.nestedExpression(), rhs)
```

<a id="sym-1791124"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/ProductEvaluators.h, строка 1169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Transpose<Rhs> & rhs)
```

AST · строки 1169–1172

```
1171 Вызывает transposition_matrix_product<Lhs, OnTheRight, true, MatrixShape>::run(dst, rhs.nestedExpression(), lhs)
```

<a id="sym-1791125"></a>

## Eigen::internal::scalar_random_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 18 · function

```
Eigen::internal::scalar_random_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_random_op) const
```

Границы Ctags · строки 18–19

```
19 Возвращает random<Scalar>()
```

<a id="sym-1791126"></a>

## Eigen::DenseBase::Random

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 56 · function

```
const typename DenseBase<Derived>::RandomReturnType Eigen::DenseBase::Random(Index rows,Index cols)
```

AST · строки 56–59

```
58 Возвращает NullaryExpr(rows, cols, internal::scalar_random_op<Scalar>())
```

<a id="sym-1791127"></a>

## Eigen::DenseBase::Random

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 87 · function

```
const typename DenseBase<Derived>::RandomReturnType Eigen::DenseBase::Random(Index size)
```

AST · строки 87–90

```
89 Возвращает NullaryExpr(size, internal::scalar_random_op<Scalar>())
```

<a id="sym-1791128"></a>

## Eigen::DenseBase::Random

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 113 · function

```
const typename DenseBase<Derived>::RandomReturnType Eigen::DenseBase::Random()
```

AST · строки 113–116

```
115 Возвращает NullaryExpr(RowsAtCompileTime, ColsAtCompileTime, internal::scalar_random_op<Scalar>())
```

<a id="sym-1791129"></a>

## Eigen::DenseBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 131 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::setRandom()
```

Границы Ctags · строки 131–134

```
133 Возвращает *this = Random(rows(), cols())
```

<a id="sym-1791130"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 151 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setRandom(Index newSize)
```

AST · строки 151–155

```
153 Вызывает resize(newSize)
154 Возвращает setRandom()
```

<a id="sym-1791131"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 174 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setRandom(Index rows,Index cols)
```

AST · строки 174–178

```
176 Вызывает resize(rows, cols)
177 Возвращает setRandom()
```

<a id="sym-1791132"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 193 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setRandom(NoChange_t,Index cols)
```

AST · строки 193–196

```
195 Возвращает setRandom(rows(), cols)
```

<a id="sym-1791133"></a>

## Eigen::PlainObjectBase::setRandom

Source/ThirdParty/Eigen/Eigen/src/Core/Random.h, строка 211 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::setRandom(Index rows,NoChange_t)
```

AST · строки 211–214

```
213 Возвращает setRandom(rows, cols())
```

<a id="sym-1791134"></a>

## Eigen::internal::redux_traits::debug

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 71 · function

```
void Eigen::internal::redux_traits::debug()
```

AST с фрагментами · строки 71–88

```
73 Операция — std::cerr << "Xpr: " << typeid(typename Evaluator::XprType).name() << std::endl
74 Вызывает std::cerr.setf(std::ios::hex, std::ios::basefield)
75 Вызывает EIGEN_DEBUG_VAR(Evaluator::Flags)
76 Вызывает std::cerr.unsetf(std::ios::hex)
77 Вызывает EIGEN_DEBUG_VAR(InnerMaxSize)
78 Вызывает EIGEN_DEBUG_VAR(OuterMaxSize)
79 Вызывает EIGEN_DEBUG_VAR(SliceVectorizedWork)
80 Вызывает EIGEN_DEBUG_VAR(PacketSize)
81 Вызывает EIGEN_DEBUG_VAR(MightVectorize)
82 Вызывает EIGEN_DEBUG_VAR(MayLinearVectorize)
83 Вызывает EIGEN_DEBUG_VAR(MaySliceVectorize)
84 Операция — std::cerr << "Traversal" << " = " << Traversal << " (" << demangle_traversal(Traversal) << ")" << std::endl
85 Вызывает EIGEN_DEBUG_VAR(UnrollingLimit)
86 Операция — std::cerr << "Unrolling" << " = " << Unrolling << " (" << demangle_unrolling(Unrolling) << ")" << std::endl
87 Операция — std::cerr << std::endl
```

<a id="sym-1791135"></a>

## Eigen::internal::redux_novec_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 108 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::redux_novec_unroller::run(const Evaluator & eval,const Func & func)
```

AST · строки 108–112

```
110 Возвращает func(redux_novec_unroller<Func, Evaluator, Start, HalfLength>::run(eval,func), redux_novec_unroller<Func, Evaluator, Start+HalfLength, Length-HalfLength>::run(eval,func))
```

<a id="sym-1791136"></a>

## Eigen::internal::redux_novec_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 126 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::redux_novec_unroller::run(const Evaluator & eval,const Func &)
```

Возвращает результат eval.coeffByOuterInner с аргументами outer, inner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает eval.coeffByOuterInner(outer, inner)
```

<a id="sym-1791137"></a>

## Eigen::internal::redux_novec_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::redux_novec_unroller::run(const Evaluator &,const Func &)
```

Возвращает результат Scalar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает Scalar()
```

<a id="sym-1791138"></a>

## Eigen::internal::redux_vec_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketType Eigen::internal::redux_vec_unroller::run(const Evaluator & eval,const Func & func)
```

AST · строки 150–160

```
152 Операция — enum { PacketSize = unpacket_traits<PacketType>::size, HalfLength = Length/2 }
157 Возвращает func.packetOp( redux_vec_unroller<Func, Evaluator, Start, HalfLength>::template run<PacketType>(eval,func), redux_vec_unroller<Func, Evaluator, Start+HalfLength, Length-HalfLength>::template run<PacketType>(eval,func) )
```

<a id="sym-1791139"></a>

## Eigen::internal::redux_vec_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 168 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketType Eigen::internal::redux_vec_unroller::run(const Evaluator & eval,const Func &)
```

AST · строки 168–178

```
170 Операция — enum { PacketSize = unpacket_traits<PacketType>::size, index = Start * PacketSize, outer = index / int(Evaluator::InnerSizeAtCompileTime), inner = index % int(Evaluator::InnerSizeAtCompileTime), alignment = Evaluator::Alignment }
177 Возвращает eval.template packetByOuterInner<alignment,PacketType>(outer, inner)
```

<a id="sym-1791140"></a>

## Eigen::internal::redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 198 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::redux_impl::run(const Evaluator & eval,const Func & func,const XprType & xpr)
```

AST · строки 198–209

```
200 Вызывает eigen_assert(xpr.rows()>0 && xpr.cols()>0 && "you are using an empty matrix")
201 Объявляет — Scalar res;
202 Записывает в res значение eval.coeffByOuterInner(0, 0)
203 Цикл — for(Index i = 1; i < xpr.innerSize(); ++i)
204   Записывает в res значение func(res, eval.coeffByOuterInner(0, i))
205 Цикл — for(Index i = 1; i < xpr.outerSize(); ++i)
206   Цикл — for(Index j = 0; j < xpr.innerSize(); ++j)
207     Записывает в res значение func(res, eval.coeffByOuterInner(i, j))
208 Возвращает res
```

<a id="sym-1791141"></a>

## Eigen::internal::redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 220 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::redux_impl::run(const Evaluator & eval,const Func & func,const XprType &)
```

Возвращает результат Base::run с аргументами eval,func. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает Base::run(eval,func)
```

<a id="sym-1791142"></a>

## Eigen::internal::redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 233 · function

```
Scalar Eigen::internal::redux_impl::run(const Evaluator & eval,const Func & func,const XprType & xpr)
```

AST · строки 233–282

```
235 Объявляет — const Index size = xpr.size();
237 Объявляет — const Index packetSize = redux_traits<Func, Evaluator>::PacketSize;
238 Объявляет — const int packetAlignment = unpacket_traits<PacketScalar>::alignment;
239 Операция — enum { alignment0 = (bool(Evaluator::Flags & DirectAccessBit) && bool(packet_traits<Scalar>::AlignedOnScalar)) ? int(packetAlignment) : int(Unaligned), alignment = EIGEN_PLAIN_ENUM_MAX(alignment0, Evaluator::Alignment) }
243 Объявляет — const Index alignedStart = internal::first_default_aligned(xpr);
244 Объявляет — const Index alignedSize2 = ((size-alignedStart)/(2*packetSize))*(2*packetSize);
245 Объявляет — const Index alignedSize = ((size-alignedStart)/(packetSize))*(packetSize);
246 Объявляет — const Index alignedEnd2 = alignedStart + alignedSize2;
247 Объявляет — const Index alignedEnd = alignedStart + alignedSize;
248 Объявляет — Scalar res;
249 Если (alignedSize)
251   Объявляет — PacketScalar packet_res0 = eval.template packet<alignment,PacketScalar>(alignedStart);
252   Если (alignedSize>packetSize)
254     Объявляет — PacketScalar packet_res1 = eval.template packet<alignment,PacketScalar>(alignedStart+packetSize);
255     Цикл — for(Index index = alignedStart + 2*packetSize; index < alignedEnd2; index += 2*packetSize)
257       Записывает в packet_res0 значение func.packetOp(packet_res0, eval.template packet<alignment,PacketScalar>(index))
258       Записывает в packet_res1 значение func.packetOp(packet_res1, eval.template packet<alignment,PacketScalar>(index+packetSize))
261     Записывает в packet_res0 значение func.packetOp(packet_res0,packet_res1)
262     Если (alignedEnd>alignedEnd2)
263       Записывает в packet_res0 значение func.packetOp(packet_res0, eval.template packet<alignment,PacketScalar>(alignedEnd2))
265   Записывает в res значение func.predux(packet_res0)
267   Цикл — for(Index index = 0; index < alignedStart; ++index)
268     Записывает в res значение func(res,eval.coeff(index))
270   Цикл — for(Index index = alignedEnd; index < size; ++index)
271     Записывает в res значение func(res,eval.coeff(index))
273 Иначе
276   Записывает в res значение eval.coeff(0)
277   Цикл — for(Index index = 1; index < size; ++index)
278     Записывает в res значение func(res,eval.coeff(index))
281 Возвращает res
```

<a id="sym-1791143"></a>

## Eigen::internal::redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 293 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::redux_impl::run(const Evaluator & eval,const Func & func,const XprType & xpr)
```

AST · строки 293–322

```
295 Вызывает eigen_assert(xpr.rows()>0 && xpr.cols()>0 && "you are using an empty matrix")
296 Объявляет — const Index innerSize = xpr.innerSize();
297 Объявляет — const Index outerSize = xpr.outerSize();
298 Операция — enum { packetSize = redux_traits<Func, Evaluator>::PacketSize }
301 Объявляет — const Index packetedInnerSize = ((innerSize)/packetSize)*packetSize;
302 Объявляет — Scalar res;
303 Если (packetedInnerSize)
305   Объявляет — PacketType packet_res = eval.template packet<Unaligned,PacketType>(0,0);
306   Цикл — for(Index j=0; j<outerSize; ++j)
307     Цикл — for(Index i=(j==0?packetSize:0); i<packetedInnerSize; i+=Index(packetSize))
308       Записывает в packet_res значение func.packetOp(packet_res, eval.template packetByOuterInner<Unaligned,PacketType>(j,i))
310   Записывает в res значение func.predux(packet_res)
311   Цикл — for(Index j=0; j<outerSize; ++j)
312     Цикл — for(Index i=packetedInnerSize; i<innerSize; ++i)
313       Записывает в res значение func(res, eval.coeffByOuterInner(j,i))
315 Иначе
318   Записывает в res значение redux_impl<Func, Evaluator, DefaultTraversal, NoUnrolling>::run(eval, func, xpr)
321 Возвращает res
```

<a id="sym-1791144"></a>

## Eigen::internal::redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 339 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::redux_impl::run(const Evaluator & eval,const Func & func,const XprType & xpr)
```

AST с фрагментами · строки 339–352

```
341 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(xpr)
342 Вызывает eigen_assert(xpr.rows()>0 && xpr.cols()>0 && "you are using an empty matrix")
343 Если (VectorizedSize > 0)
344   Объявляет — Scalar res = func.predux(redux_vec_unroller<Func, Evaluator, 0, Size / PacketSize>::template run<PacketType>(eval,func));
345   Если (VectorizedSize != Size)
346     Записывает в res значение func(res,redux_novec_unroller<Func, Evaluator, VectorizedSize, Size-VectorizedSize>::run(eval,func))
347   Возвращает res
349 Иначе
350   Возвращает redux_novec_unroller<Func, Evaluator, 0, Size>::run(eval,func)
```

<a id="sym-1791145"></a>

## Eigen::internal::redux_evaluator::redux_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 363 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::redux_evaluator::redux_evaluator(const XprType & xpr)
```

AST · строки 363–363

```
363 Инициализирует — : Base(xpr)
363 Пустое тело функции.
```

<a id="sym-1791146"></a>

## Eigen::internal::redux_evaluator::coeffByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 380 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::redux_evaluator::coeffByOuterInner(Index outer,Index inner) const
```

Возвращает результат Base::coeff с аргументами IsRowMajor ? outer : inner, IsRowMajor ? inner : outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–381

```
381 Возвращает Base::coeff(IsRowMajor ? outer : inner, IsRowMajor ? inner : outer)
```

<a id="sym-1791147"></a>

## Eigen::internal::redux_evaluator::packetByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 385 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketType Eigen::internal::redux_evaluator::packetByOuterInner(Index outer,Index inner) const
```

AST · строки 385–386

```
386 Возвращает Base::template packet<LoadMode,PacketType>(IsRowMajor ? outer : inner, IsRowMajor ? inner : outer)
```

<a id="sym-1791148"></a>

## Eigen::DenseBase::redux

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 409 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::DenseBase::redux(const Func & func) const
```

AST · строки 409–419

```
411 Вызывает eigen_assert(this->rows()>0 && this->cols()>0 && "you are using an empty matrix")
413 Операция — typedef typename internal::redux_evaluator<Derived> ThisEvaluator;
414 Объявляет — ThisEvaluator thisEval(derived());
418 Возвращает internal::redux_impl<Func, ThisEvaluator>::run(thisEval, func, derived())
```

<a id="sym-1791149"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 431 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff() const
```

AST · строки 431–434

```
433 Возвращает derived().redux(Eigen::internal::scalar_min_op<Scalar,Scalar, NaNPropagation>())
```

<a id="sym-1791150"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 446 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff() const
```

AST · строки 446–449

```
448 Возвращает derived().redux(Eigen::internal::scalar_max_op<Scalar,Scalar, NaNPropagation>())
```

<a id="sym-1791151"></a>

## Eigen::DenseBase::sum

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 459 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::DenseBase::sum() const
```

AST · строки 459–470

```
461 Если (SizeAtCompileTime==0)
462   Возвращает Scalar(0)
463 Иначе
465   Если (SizeAtCompileTime==Dynamic)
466     Если (size()==0)
467       Возвращает Scalar(0)
468   Возвращает derived().redux(Eigen::internal::scalar_sum_op<Scalar,Scalar>())
```

<a id="sym-1791152"></a>

## Eigen::DenseBase::mean

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 478 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::DenseBase::mean() const
```

AST · строки 478–488

```
480 Ветка препроцессора — #ifdef __INTEL_COMPILER
481   Операция — #pragma warning push
482   Операция — #pragma warning ( disable : 2259 )
484 Возвращает Scalar(derived().redux(Eigen::internal::scalar_sum_op<Scalar,Scalar>())) / Scalar(this->size())
485 Ветка препроцессора — #ifdef __INTEL_COMPILER
486   Операция — #pragma warning pop
```

<a id="sym-1791153"></a>

## Eigen::DenseBase::prod

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 499 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::DenseBase::prod() const
```

AST · строки 499–504

```
501 Если (SizeAtCompileTime==0 || (SizeAtCompileTime==Dynamic && size()==0))
502   Возвращает Scalar(1)
503 Возвращает derived().redux(Eigen::internal::scalar_product_op<Scalar>())
```

<a id="sym-1791154"></a>

## Eigen::MatrixBase::trace

Source/ThirdParty/Eigen/Eigen/src/Core/Redux.h, строка 514 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::traits<Derived>::Scalar Eigen::MatrixBase::trace() const
```

AST · строки 514–517

```
516 Возвращает derived().diagonal().sum()
```

<a id="sym-1791155"></a>

## Eigen::RefBase::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 68 · function

```
Eigen::RefBase::EIGEN_DENSE_PUBLIC_INTERFACE(RefBase)
```

Границы Ctags · строки 68–73

```
72 Возвращает StrideType::InnerStrideAtCompileTime != 0 ? m_stride.inner() : 1
```

<a id="sym-1791156"></a>

## Eigen::RefBase::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::RefBase::outerStride() const
```

AST · строки 75–81

```
77 Возвращает StrideType::OuterStrideAtCompileTime != 0 ? m_stride.outer() : IsVectorAtCompileTime ? this->size() : int(Flags)&RowMajorBit ? this->cols() : this->rows()
```

<a id="sym-1791157"></a>

## Eigen::RefBase::RefBase

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 83 · function

```
EIGEN_DEVICE_FUNC Eigen::RefBase::RefBase()
```

Границы Ctags · строки 83–88

```
88 Пустое тело функции.
```

<a id="sym-1791158"></a>

## Eigen::RefBase::resolveInnerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::RefBase::resolveInnerStride(Index inner)
```

AST · строки 97–99

```
98 Возвращает inner == 0 ? 1 : inner
```

<a id="sym-1791159"></a>

## Eigen::RefBase::resolveOuterStride

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 102 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::RefBase::resolveOuterStride(Index inner,Index outer,Index rows,Index cols,bool isVectorAtCompileTime,bool isRowMajor)
```

AST · строки 102–104

```
103 Возвращает outer == 0 ? isVectorAtCompileTime ? inner * rows * cols : isRowMajor ? inner * cols : inner * rows : outer
```

<a id="sym-1791160"></a>

## Eigen::RefBase::construct

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 109 · function

```
EIGEN_DEVICE_FUNC bool Eigen::RefBase::construct(Expression & expr)
```

AST с фрагментами · строки 109–205

```
113 Вызывает EIGEN_STATIC_ASSERT( EIGEN_PREDICATE_SAME_MATRIX_SIZE(PlainObjectType, Expression) // If it is a vector, the transpose sizes might match. || ( PlainObjectType::IsVectorAtCompileTime && ((int(PlainObjectType::RowsAtCompileTime)==Eigen::Dynamic || int(Expression::ColsAtCompileTime)==Eigen::Dynamic || int(PlainObjectType::RowsAtCompileTime)==int(Expression::ColsAtCompileTime)) && (int(PlainObjectType::ColsAtCompileTime)==Eigen::Dynamic || int(Expression::RowsAtCompileTime)==Eigen::Dynamic || int(PlainObjectType::ColsAtCompileTime)==int(Expression::RowsAtCompileTime)))), YOU_MIXED_MATRICES_OF_DIFFERENT_SIZES )
127 Объявляет — Index rows = expr.rows();
128 Объявляет — Index cols = expr.cols();
129 Если (PlainObjectType::RowsAtCompileTime==1)
131   Вызывает eigen_assert(expr.rows()==1 || expr.cols()==1)
132   Записывает в rows значение 1
133   Записывает в cols значение expr.size()
135 Иначе
135   Если (PlainObjectType::ColsAtCompileTime==1)
137     Вызывает eigen_assert(expr.rows()==1 || expr.cols()==1)
138     Записывает в rows значение expr.size()
139     Записывает в cols значение 1
142 Вызывает eigen_assert( (PlainObjectType::RowsAtCompileTime == Dynamic) || (PlainObjectType::RowsAtCompileTime == rows))
144 Вызывает eigen_assert( (PlainObjectType::ColsAtCompileTime == Dynamic) || (PlainObjectType::ColsAtCompileTime == cols))
149 Объявляет — const bool transpose = PlainObjectType::IsVectorAtCompileTime && (rows != expr.rows());
151 Объявляет — const bool row_major = ((PlainObjectType::Flags)&RowMajorBit) != 0;
152 Объявляет — const bool expr_row_major = (Expression::Flags&RowMajorBit) != 0;
153 Объявляет — const bool storage_differs = (row_major != expr_row_major);
155 Объявляет — const bool swap_stride = (transpose != storage_differs);
158 Объявляет — const Index expr_inner_actual = resolveInnerStride(expr.innerStride());
159 Объявляет — const Index expr_outer_actual = resolveOuterStride(expr_inner_actual, expr.outerStride(), expr.rows(), expr.cols(), Expression::IsVectorAtCompileTime != 0, expr_row_major);
168 Объявляет — const bool row_vector = (rows == 1);
169 Объявляет — const bool col_vector = (cols == 1);
170 Объявляет — const Index inner_stride = ( (!row_major && row_vector) || (row_major && col_vector) ) ? ( StrideType::InnerStrideAtCompileTime > 0 ? Index(StrideType::InnerStrideAtCompileTime) : 1) : swap_stride ? expr_outer_actual : expr_inner_actual;
177 Объявляет — const Index outer_stride = ( (!row_major && col_vector) || (row_major && row_vector) ) ? ( StrideType::OuterStrideAtCompileTime > 0 ? Index(StrideType::OuterStrideAtCompileTime) : rows * cols * inner_stride) : swap_stride ? expr_inner_actual : expr_outer_actual;
183 Объявляет — const bool inner_valid = (StrideType::InnerStrideAtCompileTime == Dynamic) || (resolveInnerStride(Index(StrideType::InnerStrideAtCompileTime)) == inner_stride);
185 Если (!inner_valid)
186   Возвращает false
189 Объявляет — const bool outer_valid = (StrideType::OuterStrideAtCompileTime == Dynamic) || (resolveOuterStride( inner_stride, Index(StrideType::OuterStrideAtCompileTime), rows, cols, PlainObjectType::IsVectorAtCompileTime != 0, row_major) == outer_stride);
196 Если (!outer_valid)
197   Возвращает false
200 Операция — ::new (static_cast<Base*>(this)) Base(expr.data(), rows, cols)
201 Операция — ::new (&m_stride) StrideBase( (StrideType::OuterStrideAtCompileTime == 0) ? 0 : outer_stride, (StrideType::InnerStrideAtCompileTime == 0) ? 0 : inner_stride )
204 Возвращает true
```

<a id="sym-1791161"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 287 · prototype

```
EIGEN_DEVICE_FUNC Eigen::Ref::Ref(const PlainObjectBase<Derived> & expr,typename internal::enable_if<bool (Traits::template match<Derived>::MatchAtCompileTime),Derived>::type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791162"></a>

## Eigen::Ref::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 292 · function

```
Eigen::Ref::EIGEN_DENSE_PUBLIC_INTERFACE(Ref)
```

Границы Ctags с фрагментами · строки 292–305

```
300 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<Derived>::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
302 Объявляет — const bool success = Base::construct(expr.derived());
303 Вызывает EIGEN_UNUSED_VARIABLE(success)
304 Вызывает eigen_assert(success)
```

<a id="sym-1791163"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 307 · function

```
EIGEN_DEVICE_FUNC Eigen::Ref::Ref(const DenseBase<Derived> & expr,typename internal::enable_if<bool (Traits::template match<Derived>::MatchAtCompileTime),Derived>::type * =0)
```

AST с фрагментами · строки 307–322

```
315 Вызывает EIGEN_STATIC_ASSERT(bool(internal::is_lvalue<Derived>::value), THIS_EXPRESSION_IS_NOT_A_LVALUE__IT_IS_READ_ONLY)
316 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<Derived>::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
317 Вызывает EIGEN_STATIC_ASSERT(!Derived::IsPlainObjectBase,THIS_EXPRESSION_IS_NOT_A_LVALUE__IT_IS_READ_ONLY)
319 Объявляет — const bool success = Base::construct(expr.const_cast_derived());
320 Вызывает EIGEN_UNUSED_VARIABLE(success)
321 Вызывает eigen_assert(success)
```

<a id="sym-1791164"></a>

## Eigen::Ref::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 336 · function

```
Eigen::Ref::EIGEN_DENSE_PUBLIC_INTERFACE(Ref)
```

Границы Ctags с фрагментами · строки 336–346

```
345 Вызывает construct(expr.derived(), typename Traits::template match<Derived>::type())
```

<a id="sym-1791165"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 348 · function

```
EIGEN_DEVICE_FUNC Eigen::Ref::Ref(const Ref & other)
```

Границы Ctags · строки 348–350

```
348 Пустое тело функции.
```

<a id="sym-1791166"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 353 · function

```
EIGEN_DEVICE_FUNC Eigen::Ref::Ref(const RefBase<OtherRef> & other)
```

AST с фрагментами · строки 353–355

```
354 Вызывает construct(other.derived(), typename Traits::template match<OtherRef>::type())
```

<a id="sym-1791167"></a>

## Eigen::Ref::construct

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 360 · function

```
EIGEN_DEVICE_FUNC void Eigen::Ref::construct(const Expression & expr,internal::true_type)
```

AST · строки 360–366

```
363 Если (!Base::construct(expr))
364   Вызывает construct(expr, internal::false_type())
```

<a id="sym-1791168"></a>

## Eigen::Ref::construct

Source/ThirdParty/Eigen/Eigen/src/Core/Ref.h, строка 369 · function

```
EIGEN_DEVICE_FUNC void Eigen::Ref::construct(const Expression & expr,internal::false_type)
```

AST · строки 369–373

```
371 Вызывает internal::call_assignment_no_alias(m_object,expr,internal::assign_op<Scalar,Scalar>())
372 Вызывает Base::construct(m_object)
```

<a id="sym-1791169"></a>

## Eigen::Replicate::Replicate

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 74 · function

```
EIGEN_DEVICE_FUNC Eigen::Replicate::Replicate(const OriginalMatrixType & matrix)
```

AST с фрагментами · строки 74–80

```
75 Инициализирует — : m_matrix(matrix), m_rowFactor(RowFactor), m_colFactor(ColFactor)
77 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename internal::remove_const<MatrixType>::type,OriginalMatrixType>::value), THE_MATRIX_OR_EXPRESSION_THAT_YOU_PASSED_DOES_NOT_HAVE_THE_EXPECTED_TYPE)
79 Вызывает eigen_assert(RowFactor!=Dynamic && ColFactor!=Dynamic)
```

<a id="sym-1791170"></a>

## Eigen::Replicate::Replicate

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 84 · function

```
EIGEN_DEVICE_FUNC Eigen::Replicate::Replicate(const OriginalMatrixType & matrix,Index rowFactor,Index colFactor)
```

AST с фрагментами · строки 84–89

```
85 Инициализирует — : m_matrix(matrix), m_rowFactor(rowFactor), m_colFactor(colFactor)
87 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename internal::remove_const<MatrixType>::type,OriginalMatrixType>::value), THE_MATRIX_OR_EXPRESSION_THAT_YOU_PASSED_DOES_NOT_HAVE_THE_EXPECTED_TYPE)
```

<a id="sym-1791171"></a>

## Eigen::Replicate::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 92 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Replicate::rows() const
```

AST · строки 92–92

```
92 Возвращает m_matrix.rows() * m_rowFactor.value()
```

<a id="sym-1791172"></a>

## Eigen::Replicate::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Replicate::cols() const
```

AST · строки 94–94

```
94 Возвращает m_matrix.cols() * m_colFactor.value()
```

<a id="sym-1791173"></a>

## Eigen::Replicate::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 97 · function

```
EIGEN_DEVICE_FUNC const _MatrixTypeNested & Eigen::Replicate::nestedExpression() const
```

Границы Ctags · строки 97–100

```
99 Возвращает m_matrix
```

<a id="sym-1791174"></a>

## Eigen::DenseBase::replicate

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 119 · function

```
EIGEN_DEVICE_FUNC const Replicate<Derived,RowFactor,ColFactor> Eigen::DenseBase::replicate() const
```

AST · строки 119–122

```
121 Возвращает Replicate<Derived,RowFactor,ColFactor>(derived())
```

<a id="sym-1791175"></a>

## Eigen::VectorwiseOp::replicate

Source/ThirdParty/Eigen/Eigen/src/Core/Replicate.h, строка 134 · function

```
EIGEN_DEVICE_FUNC const typename VectorwiseOp<ExpressionType,Direction>::ReplicateReturnType Eigen::VectorwiseOp::replicate(Index factor) const
```

AST с фрагментами · строки 134–138

```
136 Возвращает typename VectorwiseOp<ExpressionType,Direction>::ReplicateReturnType (_expression(),Direction==Vertical?factor:1,Direction==Horizontal?factor:1)
```

<a id="sym-1791176"></a>

## Eigen::Reshaped::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 104 · function

```
Reshaped Eigen::Reshaped::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(Reshaped)
```

Границы Ctags с фрагментами · строки 104–114

```
112 Вызывает EIGEN_STATIC_ASSERT(RowsAtCompileTime!=Dynamic && ColsAtCompileTime!=Dynamic,THIS_METHOD_IS_ONLY_FOR_FIXED_SIZE)
113 Вызывает eigen_assert(Rows * Cols == xpr.rows() * xpr.cols())
```

<a id="sym-1791177"></a>

## Eigen::Reshaped::Reshaped

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 119 · function

```
EIGEN_DEVICE_FUNC Eigen::Reshaped::Reshaped(XprType & xpr,Index reshapeRows,Index reshapeCols)
```

AST · строки 119–126

```
121 Инициализирует — : Impl(xpr, reshapeRows, reshapeCols)
123 Вызывает eigen_assert((RowsAtCompileTime==Dynamic || RowsAtCompileTime==reshapeRows) && (ColsAtCompileTime==Dynamic || ColsAtCompileTime==reshapeCols))
125 Вызывает eigen_assert(reshapeRows * reshapeCols == xpr.rows() * xpr.cols())
```

<a id="sym-1791178"></a>

## Eigen::ReshapedImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 138 · function

```
Eigen::ReshapedImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(ReshapedImpl)
```

Границы Ctags · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-1791179"></a>

## Eigen::ReshapedImpl::ReshapedImpl

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 140 · function

```
EIGEN_DEVICE_FUNC Eigen::ReshapedImpl::ReshapedImpl(XprType & xpr,Index reshapeRows,Index reshapeCols)
```

Границы Ctags · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-1791180"></a>

## Eigen::internal::ReshapedImpl_dense::ReshapedImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 166 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::ReshapedImpl_dense::ReshapedImpl_dense(XprType & xpr)
```

AST · строки 166–168

```
167 Инициализирует — : m_xpr(xpr), m_rows(Rows), m_cols(Cols)
168 Пустое тело функции.
```

<a id="sym-1791181"></a>

## Eigen::internal::ReshapedImpl_dense::ReshapedImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 173 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::ReshapedImpl_dense::ReshapedImpl_dense(XprType & xpr,Index nRows,Index nCols)
```

AST · строки 173–175

```
174 Инициализирует — : m_xpr(xpr), m_rows(nRows), m_cols(nCols)
175 Пустое тело функции.
```

<a id="sym-1791182"></a>

## Eigen::internal::ReshapedImpl_dense::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 177 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::ReshapedImpl_dense::rows() const
```

AST · строки 177–177

```
177 Возвращает m_rows
```

<a id="sym-1791183"></a>

## Eigen::internal::ReshapedImpl_dense::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 178 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::ReshapedImpl_dense::cols() const
```

AST · строки 178–178

```
178 Возвращает m_cols
```

<a id="sym-1791184"></a>

## Eigen::internal::ReshapedImpl_dense::data

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 182 · prototype

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::internal::ReshapedImpl_dense::data() const
```

Комментарий исходника

```
\sa MapBase::data()
```

<a id="sym-1791185"></a>

## Eigen::internal::ReshapedImpl_dense::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 183 · prototype

```
EIGEN_DEVICE_FUNC Index Eigen::internal::ReshapedImpl_dense::innerStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791186"></a>

## Eigen::internal::ReshapedImpl_dense::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 184 · prototype

```
EIGEN_DEVICE_FUNC Index Eigen::internal::ReshapedImpl_dense::outerStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791187"></a>

## Eigen::internal::ReshapedImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 190 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<XprType>::type & Eigen::internal::ReshapedImpl_dense::nestedExpression() const
```

AST · строки 190–190

```
190 Возвращает m_xpr
```

<a id="sym-1791188"></a>

## Eigen::internal::ReshapedImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 195 · function

```
EIGEN_DEVICE_FUNC typename internal::remove_reference<XprType>::type & Eigen::internal::ReshapedImpl_dense::nestedExpression()
```

AST · строки 195–195

```
195 Возвращает m_xpr
```

<a id="sym-1791189"></a>

## Eigen::internal::ReshapedImpl_dense::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 216 · function

```
ReshapedType Eigen::internal::ReshapedImpl_dense::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(ReshapedImpl_dense)
```

Границы Ctags · строки 216–223

```
223 Пустое тело функции.
```

<a id="sym-1791190"></a>

## Eigen::internal::ReshapedImpl_dense::ReshapedImpl_dense

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 228 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::ReshapedImpl_dense::ReshapedImpl_dense(XprType & xpr,Index nRows,Index nCols)
```

AST · строки 228–231

```
229 Инициализирует — : Base(xpr.data(), nRows, nCols), m_xpr(xpr)
231 Пустое тело функции.
```

<a id="sym-1791191"></a>

## Eigen::internal::ReshapedImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 234 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<XprTypeNested>::type & Eigen::internal::ReshapedImpl_dense::nestedExpression() const
```

Границы Ctags · строки 234–237

```
236 Возвращает m_xpr
```

<a id="sym-1791192"></a>

## Eigen::internal::ReshapedImpl_dense::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 240 · function

```
EIGEN_DEVICE_FUNC XprType & Eigen::internal::ReshapedImpl_dense::nestedExpression()
```

Границы Ctags · строки 240–240

```
240 Возвращает m_xpr
```

<a id="sym-1791193"></a>

## Eigen::internal::ReshapedImpl_dense::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 244 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::ReshapedImpl_dense::innerStride() const
```

Возвращает результат m_xpr.innerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает m_xpr.innerStride()
```

<a id="sym-1791194"></a>

## Eigen::internal::ReshapedImpl_dense::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 251 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::ReshapedImpl_dense::outerStride() const
```

AST · строки 251–254

```
253 Возвращает ((Flags&RowMajorBit)==RowMajorBit) ? this->cols() : this->rows()
```

<a id="sym-1791195"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 297 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Передаёт управление EIGEN_INTERNAL_CHECK_COST_VALUE с аргументами CoeffReadCost. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 297–300

```
299 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1791196"></a>

## Eigen::internal::reshaped_evaluator::reshaped_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 317 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::reshaped_evaluator::reshaped_evaluator(const XprType & xpr)
```

Передаёт управление EIGEN_INTERNAL_CHECK_COST_VALUE с аргументами CoeffReadCost. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 317–320

```
319 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1791197"></a>

## Eigen::internal::reshaped_evaluator::index_remap

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 327 · function

```
RowCol Eigen::internal::reshaped_evaluator::index_remap(Index rowId,Index colId) const
```

AST · строки 327–341

```
329 Если (Order==ColMajor)
331   Объявляет — const Index nth_elem_idx = colId * m_xpr.rows() + rowId;
332   Возвращает RowCol(nth_elem_idx % m_xpr.nestedExpression().rows(), nth_elem_idx / m_xpr.nestedExpression().rows())
335 Иначе
337   Объявляет — const Index nth_elem_idx = colId + rowId * m_xpr.cols();
338   Возвращает RowCol(nth_elem_idx / m_xpr.nestedExpression().cols(), nth_elem_idx % m_xpr.nestedExpression().cols())
```

<a id="sym-1791198"></a>

## Eigen::internal::reshaped_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 344 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::reshaped_evaluator::coeffRef(Index rowId,Index colId)
```

Границы Ctags с фрагментами · строки 344–349

```
346 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT_LVALUE(XprType) const
347 Объявляет — RowCol row_col = index_remap(rowId, colId);
348 Возвращает m_argImpl.coeffRef(row_col.first, row_col.second)
```

<a id="sym-1791199"></a>

## Eigen::internal::reshaped_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 352 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::internal::reshaped_evaluator::coeffRef(Index rowId,Index colId) const
```

Границы Ctags · строки 352–356

```
354 Объявляет — const RowCol row_col = index_remap(rowId, colId);
355 Возвращает m_argImpl.coeffRef(row_col.first, row_col.second)
```

<a id="sym-1791200"></a>

## Eigen::internal::reshaped_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 359 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CoeffReturnType Eigen::internal::reshaped_evaluator::coeff(Index rowId,Index colId) const
```

AST · строки 359–363

```
361 Объявляет — const RowCol row_col = index_remap(rowId, colId);
362 Возвращает m_argImpl.coeff(row_col.first, row_col.second)
```

<a id="sym-1791201"></a>

## Eigen::internal::reshaped_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 366 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::internal::reshaped_evaluator::coeffRef(Index index)
```

Границы Ctags с фрагментами · строки 366–373

```
368 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT_LVALUE(XprType) const
369 Объявляет — RowCol row_col = index_remap(Rows == 1 ? 0 : index, Rows == 1 ? index : 0);
371 Возвращает m_argImpl.coeffRef(row_col.first, row_col.second)
```

<a id="sym-1791202"></a>

## Eigen::internal::reshaped_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 376 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::internal::reshaped_evaluator::coeffRef(Index index) const
```

Границы Ctags · строки 376–381

```
378 Объявляет — const RowCol row_col = index_remap(Rows == 1 ? 0 : index, Rows == 1 ? index : 0);
380 Возвращает m_argImpl.coeffRef(row_col.first, row_col.second)
```

<a id="sym-1791203"></a>

## Eigen::internal::reshaped_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 384 · function

```
EIGEN_DEVICE_FUNC const CoeffReturnType Eigen::internal::reshaped_evaluator::coeff(Index index) const
```

AST · строки 384–389

```
386 Объявляет — const RowCol row_col = index_remap(Rows == 1 ? 0 : index, Rows == 1 ? index : 0);
388 Возвращает m_argImpl.coeff(row_col.first, row_col.second)
```

<a id="sym-1791204"></a>

## Eigen::internal::reshaped_evaluator::reshaped_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Reshaped.h, строка 442 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::reshaped_evaluator::reshaped_evaluator(const XprType & xpr)
```

Границы Ctags · строки 442–447

```
446 Вызывает eigen_assert(((internal::UIntPtr(xpr.data()) % EIGEN_PLAIN_ENUM_MAX(1,evaluator<XprType>::Alignment)) == 0) && "data is not aligned")
```

<a id="sym-1791205"></a>

## Eigen::ReturnByValue::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 57 · function

```
Eigen::ReturnByValue::EIGEN_DENSE_PUBLIC_INTERFACE(ReturnByValue)
```

Границы Ctags · строки 57–62

```
62 Вызывает static_cast<const Derived*>(this)->evalTo(dst)
```

<a id="sym-1791206"></a>

## Eigen::ReturnByValue::rows

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ReturnByValue::rows() const
```

Границы Ctags · строки 64–64

```
64 Возвращает static_cast<const Derived*>(this)->rows()
```

<a id="sym-1791207"></a>

## Eigen::ReturnByValue::cols

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ReturnByValue::cols() const
```

Границы Ctags · строки 66–66

```
66 Возвращает static_cast<const Derived*>(this)->cols()
```

<a id="sym-1791208"></a>

## Eigen::ReturnByValue::Unusable::Unusable

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 71 · function

```
Eigen::ReturnByValue::Unusable::Unusable(const Unusable &)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1791209"></a>

## Eigen::ReturnByValue::Unusable::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 72 · function

```
Unusable & Eigen::ReturnByValue::Unusable::operator =(const Unusable &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 72–72

```
72 Возвращает *this
```

<a id="sym-1791210"></a>

## Eigen::ReturnByValue::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 74 · function

```
const Unusable & Eigen::ReturnByValue::coeff(Index) const
```

Границы Ctags · строки 74–74

```
74 Возвращает *reinterpret_cast<const Unusable*>(this)
```

<a id="sym-1791211"></a>

## Eigen::ReturnByValue::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 75 · function

```
const Unusable & Eigen::ReturnByValue::coeff(Index,Index) const
```

Границы Ctags · строки 75–75

```
75 Возвращает *reinterpret_cast<const Unusable*>(this)
```

<a id="sym-1791212"></a>

## Eigen::ReturnByValue::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 76 · function

```
Unusable & Eigen::ReturnByValue::coeffRef(Index)
```

Границы Ctags · строки 76–76

```
76 Возвращает *reinterpret_cast<Unusable*>(this)
```

<a id="sym-1791213"></a>

## Eigen::ReturnByValue::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 77 · function

```
Unusable & Eigen::ReturnByValue::coeffRef(Index,Index)
```

Границы Ctags · строки 77–77

```
77 Возвращает *reinterpret_cast<Unusable*>(this)
```

<a id="sym-1791214"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 84 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator =(const ReturnByValue<OtherDerived> & other)
```

Границы Ctags · строки 84–88

```
86 Вызывает other.evalTo(derived())
87 Возвращает derived()
```

<a id="sym-1791215"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/ReturnByValue.h, строка 104 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType & xpr)
```

Границы Ctags · строки 104–109

```
107 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
108 Вызывает xpr.evalTo(m_result)
```

<a id="sym-1791216"></a>

## Eigen::internal::reverse_packet_cond::run

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 39 · function

```
PacketType Eigen::internal::reverse_packet_cond::run(const PacketType & x)
```

Возвращает результат preverse с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает preverse(x)
```

<a id="sym-1791217"></a>

## Eigen::internal::reverse_packet_cond::run

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 44 · function

```
PacketType Eigen::internal::reverse_packet_cond::run(const PacketType & x)
```

AST · строки 44–44

```
44 Возвращает x
```

<a id="sym-1791218"></a>

## Eigen::Reverse::Reverse

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 88 · function

```
EIGEN_DEVICE_FUNC Eigen::Reverse::Reverse(const MatrixType & matrix)
```

Границы Ctags · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1791219"></a>

## Eigen::Reverse::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 90 · function

```
Eigen::Reverse::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(Reverse)
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–93

```
93 Возвращает m_matrix.rows()
```

<a id="sym-1791220"></a>

## Eigen::Reverse::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 95 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Reverse::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–95

```
95 Возвращает m_matrix.cols()
```

<a id="sym-1791221"></a>

## Eigen::Reverse::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 97 · function

```
EIGEN_DEVICE_FUNC Index Eigen::Reverse::innerStride() const
```

AST · строки 97–100

```
99 Возвращает -m_matrix.innerStride()
```

<a id="sym-1791222"></a>

## Eigen::Reverse::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 103 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename MatrixType::Nested>::type & Eigen::Reverse::nestedExpression() const
```

AST · строки 103–106

```
105 Возвращает m_matrix
```

<a id="sym-1791223"></a>

## Eigen::DenseBase::reverse

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 120 · function

```
EIGEN_DEVICE_FUNC typename DenseBase<Derived>::ReverseReturnType Eigen::DenseBase::reverse()
```

AST · строки 120–123

```
122 Возвращает ReverseReturnType(derived())
```

<a id="sym-1791224"></a>

## Eigen::DenseBase::reverseInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 141 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::reverseInPlace()
```

AST · строки 141–163

```
143 Если (cols()>rows())
145   Объявляет — Index half = cols()/2;
146   Вызывает leftCols(half).swap(rightCols(half).reverse())
147   Если ((cols()%2)==1)
149     Объявляет — Index half2 = rows()/2;
150     Вызывает col(half).head(half2).swap(col(half).tail(half2).reverse())
153 Иначе
155   Объявляет — Index half = rows()/2;
156   Вызывает topRows(half).swap(bottomRows(half).reverse())
157   Если ((rows()%2)==1)
159     Объявляет — Index half2 = cols()/2;
160     Вызывает row(half).head(half2).swap(row(half).tail(half2).reverse())
```

<a id="sym-1791225"></a>

## Eigen::internal::vectorwise_reverse_inplace_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 174 · function

```
void Eigen::internal::vectorwise_reverse_inplace_impl::run(ExpressionType & xpr)
```

AST · строки 174–180

```
176 Объявляет — const int HalfAtCompileTime = ExpressionType::RowsAtCompileTime==Dynamic?Dynamic:ExpressionType::RowsAtCompileTime/2;
177 Объявляет — Index half = xpr.rows()/2;
178 Вызывает xpr.topRows(fix<HalfAtCompileTime>(half)) .swap(xpr.bottomRows(fix<HalfAtCompileTime>(half)).colwise().reverse())
```

<a id="sym-1791226"></a>

## Eigen::internal::vectorwise_reverse_inplace_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 187 · function

```
void Eigen::internal::vectorwise_reverse_inplace_impl::run(ExpressionType & xpr)
```

AST · строки 187–193

```
189 Объявляет — const int HalfAtCompileTime = ExpressionType::ColsAtCompileTime==Dynamic?Dynamic:ExpressionType::ColsAtCompileTime/2;
190 Объявляет — Index half = xpr.cols()/2;
191 Вызывает xpr.leftCols(fix<HalfAtCompileTime>(half)) .swap(xpr.rightCols(fix<HalfAtCompileTime>(half)).rowwise().reverse())
```

<a id="sym-1791227"></a>

## Eigen::VectorwiseOp::reverseInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/Reverse.h, строка 210 · function

```
EIGEN_DEVICE_FUNC void Eigen::VectorwiseOp::reverseInPlace()
```

AST · строки 210–213

```
212 Вызывает internal::vectorwise_reverse_inplace_impl<Direction>::run(m_matrix)
```

<a id="sym-1791228"></a>

## Eigen::Select::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 58 · function

```
Eigen::Select::EIGEN_DENSE_PUBLIC_INTERFACE(Select)
```

Границы Ctags · строки 58–68

```
66 Вызывает eigen_assert(m_condition.rows() == m_then.rows() && m_condition.rows() == m_else.rows())
67 Вызывает eigen_assert(m_condition.cols() == m_then.cols() && m_condition.cols() == m_else.cols())
```

<a id="sym-1791229"></a>

## Eigen::Select::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Select::rows() const
```

Возвращает результат m_condition.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает m_condition.rows()
```

<a id="sym-1791230"></a>

## Eigen::Select::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 73 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Select::cols() const
```

Возвращает результат m_condition.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает m_condition.cols()
```

<a id="sym-1791231"></a>

## Eigen::Select::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 76 · function

```
EIGEN_DEVICE_FUNC const Scalar Eigen::Select::coeff(Index i,Index j) const
```

AST · строки 76–82

```
78 Если (m_condition.coeff(i,j))
79   Возвращает m_then.coeff(i,j)
80 Иначе
81   Возвращает m_else.coeff(i,j)
```

<a id="sym-1791232"></a>

## Eigen::Select::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 85 · function

```
EIGEN_DEVICE_FUNC const Scalar Eigen::Select::coeff(Index i) const
```

AST · строки 85–91

```
87 Если (m_condition.coeff(i))
88   Возвращает m_then.coeff(i)
89 Иначе
90   Возвращает m_else.coeff(i)
```

<a id="sym-1791233"></a>

## Eigen::Select::conditionMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 93 · function

```
EIGEN_DEVICE_FUNC const ConditionMatrixType & Eigen::Select::conditionMatrix() const
```

Границы Ctags · строки 93–96

```
95 Возвращает m_condition
```

<a id="sym-1791234"></a>

## Eigen::Select::thenMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 98 · function

```
EIGEN_DEVICE_FUNC const ThenMatrixType & Eigen::Select::thenMatrix() const
```

Границы Ctags · строки 98–101

```
100 Возвращает m_then
```

<a id="sym-1791235"></a>

## Eigen::Select::elseMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 103 · function

```
EIGEN_DEVICE_FUNC const ElseMatrixType & Eigen::Select::elseMatrix() const
```

Границы Ctags · строки 103–106

```
105 Возвращает m_else
```

<a id="sym-1791236"></a>

## Eigen::DenseBase::select

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 126 · function

```
EIGEN_DEVICE_FUNC const Select<Derived,ThenDerived,ElseDerived> Eigen::DenseBase::select(const DenseBase<ThenDerived> & thenMatrix,const DenseBase<ElseDerived> & elseMatrix) const
```

AST · строки 126–130

```
129 Возвращает Select<Derived,ThenDerived,ElseDerived>(derived(), thenMatrix.derived(), elseMatrix.derived())
```

<a id="sym-1791237"></a>

## Eigen::DenseBase::select

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 140 · function

```
EIGEN_DEVICE_FUNC const Select<Derived,ThenDerived,typename ThenDerived::ConstantReturnType> Eigen::DenseBase::select(const DenseBase<ThenDerived> & thenMatrix,const typename ThenDerived::Scalar & elseScalar) const
```

AST · строки 140–145

```
143 Возвращает Select<Derived,ThenDerived,typename ThenDerived::ConstantReturnType>( derived(), thenMatrix.derived(), ThenDerived::Constant(rows(),cols(),elseScalar))
```

<a id="sym-1791238"></a>

## Eigen::DenseBase::select

Source/ThirdParty/Eigen/Eigen/src/Core/Select.h, строка 155 · function

```
EIGEN_DEVICE_FUNC const Select<Derived,typename ElseDerived::ConstantReturnType,ElseDerived> Eigen::DenseBase::select(const typename ElseDerived::Scalar & thenScalar,const DenseBase<ElseDerived> & elseMatrix) const
```

AST · строки 155–160

```
158 Возвращает Select<Derived,typename ElseDerived::ConstantReturnType,ElseDerived>( derived(), ElseDerived::Constant(rows(),cols(),thenScalar), elseMatrix.derived())
```

<a id="sym-1791239"></a>

## Eigen::SelfAdjointView::SelfAdjointView

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 74 · function

```
EIGEN_DEVICE_FUNC Eigen::SelfAdjointView::SelfAdjointView(MatrixType & matrix)
```

AST · строки 74–77

```
74 Инициализирует — : m_matrix(matrix)
76 Вызывает EIGEN_STATIC_ASSERT(UpLo==Lower || UpLo==Upper,SELFADJOINTVIEW_ACCEPTS_UPPER_AND_LOWER_MODE_ONLY)
```

<a id="sym-1791240"></a>

## Eigen::SelfAdjointView::rows

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::SelfAdjointView::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает m_matrix.rows()
```

<a id="sym-1791241"></a>

## Eigen::SelfAdjointView::cols

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 82 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::SelfAdjointView::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает m_matrix.cols()
```

<a id="sym-1791242"></a>

## Eigen::SelfAdjointView::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 84 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::SelfAdjointView::outerStride() const
```

Возвращает результат m_matrix.outerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает m_matrix.outerStride()
```

<a id="sym-1791243"></a>

## Eigen::SelfAdjointView::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::SelfAdjointView::innerStride() const
```

Возвращает результат m_matrix.innerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает m_matrix.innerStride()
```

<a id="sym-1791244"></a>

## Eigen::SelfAdjointView::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 92 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::SelfAdjointView::coeff(Index row,Index col) const
```

AST · строки 92–96

```
94 Вызывает Base::check_coordinates_internal(row, col)
95 Возвращает m_matrix.coeff(row, col)
```

<a id="sym-1791245"></a>

## Eigen::SelfAdjointView::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 102 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::SelfAdjointView::coeffRef(Index row,Index col)
```

Границы Ctags · строки 102–107

```
104 Вызывает EIGEN_STATIC_ASSERT_LVALUE(SelfAdjointView)
105 Вызывает Base::check_coordinates_internal(row, col)
106 Возвращает m_matrix.coeffRef(row, col)
```

<a id="sym-1791246"></a>

## Eigen::SelfAdjointView::_expression

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 111 · function

```
EIGEN_DEVICE_FUNC const MatrixTypeNestedCleaned & Eigen::SelfAdjointView::_expression() const
```

Границы Ctags · строки 111–111

```
111 Возвращает m_matrix
```

<a id="sym-1791247"></a>

## Eigen::SelfAdjointView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 114 · function

```
EIGEN_DEVICE_FUNC const MatrixTypeNestedCleaned & Eigen::SelfAdjointView::nestedExpression() const
```

Границы Ctags · строки 114–114

```
114 Возвращает m_matrix
```

<a id="sym-1791248"></a>

## Eigen::SelfAdjointView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 116 · function

```
EIGEN_DEVICE_FUNC MatrixTypeNestedCleaned & Eigen::SelfAdjointView::nestedExpression()
```

Границы Ctags · строки 116–116

```
116 Возвращает m_matrix
```

<a id="sym-1791249"></a>

## Eigen::SelfAdjointView::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 122 · function

```
EIGEN_DEVICE_FUNC const Product<SelfAdjointView,OtherDerived> Eigen::SelfAdjointView::operator *(const MatrixBase<OtherDerived> & rhs) const
```

AST · строки 122–125

```
124 Возвращает Product<SelfAdjointView,OtherDerived>(*this, rhs.derived())
```

<a id="sym-1791250"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 131 · function

```
EIGEN_DEVICE_FUNC const Product<OtherDerived,SelfAdjointView> Eigen::operator *(const MatrixBase<OtherDerived> & lhs,const SelfAdjointView & rhs)
```

AST · строки 131–134

```
133 Возвращает Product<OtherDerived,SelfAdjointView>(lhs.derived(),rhs)
```

<a id="sym-1791251"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 138 · function

```
EIGEN_DEVICE_FUNC const SelfAdjointView<const EIGEN_SCALAR_BINARYOP_EXPR_RETURN_TYPE (Scalar,MatrixType,product),UpLo> Eigen::operator *(const Scalar & s,const SelfAdjointView & mat)
```

AST · строки 138–141

```
140 Возвращает (s*mat.nestedExpression()).template selfadjointView<UpLo>()
```

<a id="sym-1791252"></a>

## Eigen::SelfAdjointView::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 155 · prototype

```
EIGEN_DEVICE_FUNC SelfAdjointView & Eigen::SelfAdjointView::rankUpdate(const MatrixBase<DerivedU> & u,const MatrixBase<DerivedV> & v,const Scalar & alpha=Scalar (1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1791253"></a>

## Eigen::SelfAdjointView::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 169 · prototype

```
EIGEN_DEVICE_FUNC SelfAdjointView & Eigen::SelfAdjointView::rankUpdate(const MatrixBase<DerivedU> & u,const Scalar & alpha=Scalar (1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1791254"></a>

## Eigen::SelfAdjointView::triangularView

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 186 · function

```
EIGEN_DEVICE_FUNC typename internal::conditional<(TriMode & (Upper|Lower))==(UpLo & (Upper|Lower)),TriangularView<MatrixType,TriMode>,TriangularView<typename MatrixType::AdjointReturnType,TriMode>>::type Eigen::SelfAdjointView::triangularView() const
```

AST с фрагментами · строки 186–193

```
188 Объявляет — typename internal::conditional<(TriMode&(Upper|Lower))==(UpLo&(Upper|Lower)), MatrixType&, typename MatrixType::ConstTransposeReturnType>::type tmp1(m_matrix);
189 Объявляет — typename internal::conditional<(TriMode&(Upper|Lower))==(UpLo&(Upper|Lower)), MatrixType&, typename MatrixType::AdjointReturnType>::type tmp2(tmp1);
190 Возвращает typename internal::conditional<(TriMode&(Upper|Lower))==(UpLo&(Upper|Lower)), TriangularView<MatrixType,TriMode>, TriangularView<typename MatrixType::AdjointReturnType,TriMode> >::type(tmp2)
```

<a id="sym-1791255"></a>

## Eigen::SelfAdjointView::conjugate

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 198 · function

```
EIGEN_DEVICE_FUNC const ConjugateReturnType Eigen::SelfAdjointView::conjugate() const
```

AST · строки 198–199

```
199 Возвращает ConjugateReturnType(m_matrix.conjugate())
```

<a id="sym-1791256"></a>

## Eigen::SelfAdjointView::conjugateIf

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 207 · function

```
EIGEN_DEVICE_FUNC typename internal::conditional<Cond,ConjugateReturnType,ConstSelfAdjointView>::type Eigen::SelfAdjointView::conjugateIf() const
```

AST · строки 207–211

```
209 Операция — typedef typename internal::conditional<Cond,ConjugateReturnType,ConstSelfAdjointView>::type ReturnType;
210 Возвращает ReturnType(m_matrix.template conjugateIf<Cond>())
```

<a id="sym-1791257"></a>

## Eigen::SelfAdjointView::adjoint

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 216 · function

```
EIGEN_DEVICE_FUNC const AdjointReturnType Eigen::SelfAdjointView::adjoint() const
```

AST · строки 216–217

```
217 Возвращает AdjointReturnType(m_matrix.adjoint())
```

<a id="sym-1791258"></a>

## Eigen::SelfAdjointView::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 222 · function

```
EIGEN_DEVICE_FUNC TransposeReturnType Eigen::SelfAdjointView::transpose()
```

AST с фрагментами · строки 222–227

```
224 Вызывает EIGEN_STATIC_ASSERT_LVALUE(MatrixType)
225 Объявляет — typename MatrixType::TransposeReturnType tmp(m_matrix);
226 Возвращает TransposeReturnType(tmp)
```

<a id="sym-1791259"></a>

## Eigen::SelfAdjointView::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 232 · function

```
EIGEN_DEVICE_FUNC const ConstTransposeReturnType Eigen::SelfAdjointView::transpose() const
```

AST · строки 232–235

```
234 Возвращает ConstTransposeReturnType(m_matrix.transpose())
```

<a id="sym-1791260"></a>

## Eigen::SelfAdjointView::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 243 · function

```
EIGEN_DEVICE_FUNC typename MatrixType::ConstDiagonalReturnType Eigen::SelfAdjointView::diagonal() const
```

AST с фрагментами · строки 243–246

```
245 Возвращает typename MatrixType::ConstDiagonalReturnType(m_matrix)
```

<a id="sym-1791261"></a>

## Eigen::SelfAdjointView::llt

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 250 · prototype

```
const LLT<PlainObject,UpLo> Eigen::SelfAdjointView::llt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791262"></a>

## Eigen::SelfAdjointView::ldlt

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 251 · prototype

```
const LDLT<PlainObject,UpLo> Eigen::SelfAdjointView::ldlt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791263"></a>

## Eigen::SelfAdjointView::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 261 · prototype

```
EIGEN_DEVICE_FUNC EigenvaluesReturnType Eigen::SelfAdjointView::eigenvalues() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-1797.md#sym-1796258)

<a id="sym-1791264"></a>

## Eigen::SelfAdjointView::operatorNorm

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 263 · prototype

```
EIGEN_DEVICE_FUNC RealScalar Eigen::SelfAdjointView::operatorNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791265"></a>

## Eigen::internal::triangular_dense_assignment_kernel::triangular_dense_assignment_kernel

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 310 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::triangular_dense_assignment_kernel::triangular_dense_assignment_kernel(DstEvaluatorType & dst,const SrcEvaluatorType & src,const Functor & func,DstXprType & dstExpr)
```

Границы Ctags · строки 310–312

```
312 Пустое тело функции.
```

<a id="sym-1791266"></a>

## Eigen::internal::triangular_dense_assignment_kernel::assignCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 314 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_dense_assignment_kernel::assignCoeff(Index row,Index col)
```

AST · строки 314–320

```
316 Вызывает eigen_internal_assert(row!=col)
317 Объявляет — Scalar tmp = m_src.coeff(row,col);
318 Вызывает m_functor.assignCoeff(m_dst.coeffRef(row,col), tmp)
319 Вызывает m_functor.assignCoeff(m_dst.coeffRef(col,row), numext::conj(tmp))
```

<a id="sym-1791267"></a>

## Eigen::internal::triangular_dense_assignment_kernel::assignDiagonalCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 322 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_dense_assignment_kernel::assignDiagonalCoeff(Index id)
```

Передаёт управление Base::assignCoeff с аргументами id,id. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает Base::assignCoeff(id,id)
```

<a id="sym-1791268"></a>

## Eigen::internal::triangular_dense_assignment_kernel::assignOppositeCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 327 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_dense_assignment_kernel::assignOppositeCoeff(Index,Index)
```

Передаёт управление eigen_internal_assert с аргументами false && "should never be called". Сам вызов записан как отдельная инструкция.

AST · строки 327–328

```
328 Вызывает eigen_internal_assert(false && "should never be called")
```

<a id="sym-1791269"></a>

## Eigen::MatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 341 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::ConstSelfAdjointViewReturnType::Type Eigen::MatrixBase::selfadjointView() const
```

AST с фрагментами · строки 341–344

```
343 Возвращает typename ConstSelfAdjointViewReturnType<UpLo>::Type(derived())
```

<a id="sym-1791270"></a>

## Eigen::MatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/Core/SelfAdjointView.h, строка 358 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::SelfAdjointViewReturnType::Type Eigen::MatrixBase::selfadjointView()
```

AST с фрагментами · строки 358–361

```
360 Возвращает typename SelfAdjointViewReturnType<UpLo>::Type(derived())
```

<a id="sym-1791271"></a>

## Eigen::DenseBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/SelfCwiseBinaryOp.h, строка 18 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator *=(const Scalar & other)
```

Границы Ctags · строки 18–22

```
20 Вызывает internal::call_assignment(this->derived(), PlainObject::Constant(rows(),cols(),other), internal::mul_assign_op<Scalar,Scalar>())
21 Возвращает derived()
```

<a id="sym-1791272"></a>

## Eigen::ArrayBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/SelfCwiseBinaryOp.h, строка 25 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator +=(const Scalar & other)
```

Границы Ctags · строки 25–29

```
27 Вызывает internal::call_assignment(this->derived(), PlainObject::Constant(rows(),cols(),other), internal::add_assign_op<Scalar,Scalar>())
28 Возвращает derived()
```

<a id="sym-1791273"></a>

## Eigen::ArrayBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/SelfCwiseBinaryOp.h, строка 32 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::ArrayBase::operator -=(const Scalar & other)
```

Границы Ctags · строки 32–36

```
34 Вызывает internal::call_assignment(this->derived(), PlainObject::Constant(rows(),cols(),other), internal::sub_assign_op<Scalar,Scalar>())
35 Возвращает derived()
```

<a id="sym-1791274"></a>

## Eigen::DenseBase::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/SelfCwiseBinaryOp.h, строка 39 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::DenseBase::operator /=(const Scalar & other)
```

Границы Ctags · строки 39–43

```
41 Вызывает internal::call_assignment(this->derived(), PlainObject::Constant(rows(),cols(),other), internal::div_assign_op<Scalar,Scalar>())
42 Возвращает derived()
```

<a id="sym-1791275"></a>

## Eigen::Solve::Solve

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 68 · function

```
Eigen::Solve::Solve(const Decomposition & dec,const RhsType & rhs)
```

AST · строки 68–70

```
69 Инициализирует — : m_dec(dec), m_rhs(rhs)
70 Пустое тело функции.
```

<a id="sym-1791276"></a>

## Eigen::Solve::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 72 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Solve::rows() const
```

Возвращает результат m_dec.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–72

```
72 Возвращает m_dec.cols()
```

<a id="sym-1791277"></a>

## Eigen::Solve::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 73 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Solve::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает m_rhs.cols()
```

<a id="sym-1791278"></a>

## Eigen::Solve::dec

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 75 · function

```
EIGEN_DEVICE_FUNC const Decomposition & Eigen::Solve::dec() const
```

Границы Ctags · строки 75–75

```
75 Возвращает m_dec
```

<a id="sym-1791279"></a>

## Eigen::Solve::rhs

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 76 · function

```
EIGEN_DEVICE_FUNC const RhsType & Eigen::Solve::rhs() const
```

Границы Ctags · строки 76–76

```
76 Возвращает m_rhs
```

<a id="sym-1791280"></a>

## Eigen::SolveImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 98 · prototype

```
Scalar Eigen::SolveImpl::coeff(Index row,Index col) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791281"></a>

## Eigen::SolveImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 99 · prototype

```
Scalar Eigen::SolveImpl::coeff(Index i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791282"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 123 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const SolveType & solve)
```

Границы Ctags · строки 123–128

```
126 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
127 Вызывает solve.dec()._solve_impl(solve.rhs(), m_result)
```

<a id="sym-1791283"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 140 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 140–148

```
142 Объявляет — Index dstRows = src.rows();
143 Объявляет — Index dstCols = src.cols();
144 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
145   Вызывает dst.resize(dstRows, dstCols)
147 Вызывает src.dec()._solve_impl(src.rhs(), dst)
```

<a id="sym-1791284"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 156 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 156–164

```
158 Объявляет — Index dstRows = src.rows();
159 Объявляет — Index dstCols = src.cols();
160 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
161   Вызывает dst.resize(dstRows, dstCols)
163 Вызывает src.dec().nestedExpression().template _solve_impl_transposed<false>(src.rhs(), dst)
```

<a id="sym-1791285"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/Solve.h, строка 173 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 173–181

```
175 Объявляет — Index dstRows = src.rows();
176 Объявляет — Index dstCols = src.cols();
177 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
178   Вызывает dst.resize(dstRows, dstCols)
180 Вызывает src.dec().nestedExpression().nestedExpression().template _solve_impl_transposed<true>(src.rhs(), dst)
```

<a id="sym-1791286"></a>

## Eigen::internal::triangular_solver_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 57 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_solver_selector::run(const Lhs & lhs,Rhs & rhs)
```

AST · строки 57–77

```
59 Объявляет — ActualLhsType actualLhs = LhsProductTraits::extract(lhs);
63 Объявляет — bool useRhsDirectly = Rhs::InnerStrideAtCompileTime==1 || rhs.innerStride()==1;
65 Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar,actualRhs,rhs.size(), (useRhsDirectly ? rhs.data() : 0))
68 Если (!useRhsDirectly)
69   Записывает в MappedRhs(actualRhs,rhs.size()) значение rhs
71 Вызывает triangular_solve_vector<LhsScalar, RhsScalar, Index, Side, Mode, LhsProductTraits::NeedToConjugate, (int(Lhs::Flags) & RowMajorBit) ? RowMajor : ColMajor> ::run(actualLhs.cols(), actualLhs.data(), actualLhs.outerStride(), actualRhs)
75 Если (!useRhsDirectly)
76   Записывает в rhs значение MappedRhs(actualRhs, rhs.size())
```

<a id="sym-1791287"></a>

## Eigen::internal::triangular_solver_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 88 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_solver_selector::run(const Lhs & lhs,Rhs & rhs)
```

AST · строки 88–103

```
90 Объявляет — typename internal::add_const_on_value_type<ActualLhsType>::type actualLhs = LhsProductTraits::extract(lhs);
92 Объявляет — const Index size = lhs.rows();
93 Объявляет — const Index othersize = Side==OnTheLeft? rhs.cols() : rhs.rows();
95 Операция — typedef internal::gemm_blocking_space<(Rhs::Flags&RowMajorBit) ? RowMajor : ColMajor,Scalar,Scalar, Rhs::MaxRowsAtCompileTime, Rhs::MaxColsAtCompileTime, Lhs::MaxRowsAtCompileTime,4> BlockingType;
98 Объявляет — BlockingType blocking(rhs.rows(), rhs.cols(), size, 1, false);
100 Вызывает triangular_solve_matrix<Scalar,Index,Side,Mode,LhsProductTraits::NeedToConjugate,(int(Lhs::Flags) & RowMajorBit) ? RowMajor : ColMajor, (Rhs::Flags&RowMajorBit) ? RowMajor : ColMajor, Rhs::InnerStrideAtCompileTime> ::run(size, othersize, &actualLhs.coeffRef(0,0), actualLhs.outerStride(), &rhs.coeffRef(0,0), rhs.innerStride(), rhs.outerStride(), blocking)
```

<a id="sym-1791288"></a>

## Eigen::internal::triangular_solver_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 121 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_solver_unroller::run(const Lhs & lhs,Rhs & rhs)
```

AST · строки 121–131

```
123 Если (LoopIndex>0)
124   Обновляет rhs.coeffRef(DiagIndex) операцией -= с lhs.row(DiagIndex).template segment<LoopIndex>(StartIndex).transpose() .cwiseProduct(rhs.template segment<LoopIndex>(StartIndex)).sum()
127 Если (!(Mode & UnitDiag))
128   Обновляет rhs.coeffRef(DiagIndex) операцией /= с lhs.coeff(DiagIndex,DiagIndex)
130 Вызывает triangular_solver_unroller<Lhs,Rhs,Mode,LoopIndex+1,Size>::run(lhs,rhs)
```

<a id="sym-1791289"></a>

## Eigen::internal::triangular_solver_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 136 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_solver_unroller::run(const Lhs &,Rhs &)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1791290"></a>

## Eigen::internal::triangular_solver_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 141 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_solver_selector::run(const Lhs & lhs,Rhs & rhs)
```

AST · строки 141–142

```
142 Вызывает triangular_solver_unroller<Lhs,Rhs,Mode,0,Rhs::SizeAtCompileTime>::run(lhs,rhs)
```

<a id="sym-1791291"></a>

## Eigen::internal::triangular_solver_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 147 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_solver_selector::run(const Lhs & lhs,Rhs & rhs)
```

AST · строки 147–155

```
149 Объявляет — Transpose<const Lhs> trLhs(lhs);
150 Объявляет — Transpose<Rhs> trRhs(rhs);
152 Вызывает triangular_solver_unroller<Transpose<const Lhs>,Transpose<Rhs>, ((Mode&Upper)==Upper ? Lower : Upper) | (Mode&UnitDiag), 0,Rhs::SizeAtCompileTime>::run(trLhs,trRhs)
```

<a id="sym-1791292"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 167 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::solveInPlace(const MatrixBase<OtherDerived> & _other) const
```

AST · строки 167–186

```
169 Объявляет — OtherDerived& other = _other.const_cast_derived();
170 Вызывает eigen_assert( derived().cols() == derived().rows() && ((Side==OnTheLeft && derived().cols() == other.rows()) || (Side==OnTheRight && derived().cols() == other.cols())) )
171 Вызывает eigen_assert((!(int(Mode) & int(ZeroDiag))) && bool(int(Mode) & (int(Upper) | int(Lower))))
173 Если (derived().cols() == 0)
174   Завершает вызов без значения
176 Операция — enum { copy = (internal::traits<OtherDerived>::Flags & RowMajorBit) && OtherDerived::IsVectorAtCompileTime && OtherDerived::SizeAtCompileTime!=1}
177 Операция — typedef typename internal::conditional<copy, typename internal::plain_matrix_type_column_major<OtherDerived>::type, OtherDerived&>::type OtherCopy;
179 Объявляет — OtherCopy otherCopy(other);
181 Вызывает internal::triangular_solver_selector<MatrixType, typename internal::remove_reference<OtherCopy>::type, Side, Mode>::run(derived().nestedExpression(), otherCopy)
184 Если (copy)
185   Записывает в other значение otherCopy
```

<a id="sym-1791293"></a>

## Eigen::TriangularViewImpl::solve

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 191 · function

```
const internal::triangular_solve_retval<Side,TriangularView<Derived,Mode>,Other> Eigen::TriangularViewImpl::solve(const MatrixBase<Other> & other) const
```

AST · строки 191–194

```
193 Возвращает internal::triangular_solve_retval<Side,TriangularViewType,Other>(derived(), other.derived())
```

<a id="sym-1791294"></a>

## Eigen::internal::triangular_solve_retval::triangular_solve_retval

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 212 · function

```
Eigen::internal::triangular_solve_retval::triangular_solve_retval(const TriangularType & tri,const Rhs & rhs)
```

AST · строки 212–214

```
213 Инициализирует — : m_triangularMatrix(tri), m_rhs(rhs)
214 Пустое тело функции.
```

<a id="sym-1791295"></a>

## Eigen::internal::triangular_solve_retval::rows

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 216 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::triangular_solve_retval::rows() const
```

Возвращает результат m_rhs.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–216

```
216 Возвращает m_rhs.rows()
```

<a id="sym-1791296"></a>

## Eigen::internal::triangular_solve_retval::cols

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 217 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::triangular_solve_retval::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–217

```
217 Возвращает m_rhs.cols()
```

<a id="sym-1791297"></a>

## Eigen::internal::triangular_solve_retval::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/SolveTriangular.h, строка 219 · function

```
void Eigen::internal::triangular_solve_retval::evalTo(Dest & dst) const
```

AST · строки 219–224

```
221 Если (!is_same_dense(dst,m_rhs))
222   Записывает в dst значение m_rhs
223 Вызывает m_triangularMatrix.template solveInPlace<Side>(dst)
```

<a id="sym-1791298"></a>

## Eigen::internal::solve_assertion::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 20 · function

```
void Eigen::internal::solve_assertion::run(const Derived & solver,const Rhs & b)
```

AST · строки 20–20

```
20 Вызывает solver.template _check_solve_assertion<Transpose_>(b)
```

<a id="sym-1791299"></a>

## Eigen::internal::solve_assertion::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 29 · function

```
void Eigen::internal::solve_assertion::run(const type & transpose,const Rhs & b)
```

AST · строки 29–32

```
31 Вызывает internal::solve_assertion<typename internal::remove_all<Derived>::type>::template run<true>(transpose.nestedExpression(), b)
```

<a id="sym-1791300"></a>

## Eigen::internal::solve_assertion::run

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 41 · function

```
void Eigen::internal::solve_assertion::run(const type & adjoint,const Rhs & b)
```

AST · строки 41–44

```
43 Вызывает internal::solve_assertion<typename internal::remove_all<Transpose<Derived> >::type>::template run<true>(adjoint.nestedExpression(), b)
```

<a id="sym-1791301"></a>

## Eigen::SolverBase::SolverBase

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 94 · function

```
Eigen::SolverBase::SolverBase()
```

AST · строки 94–95

```
95 Пустое тело функции.
```

<a id="sym-1791302"></a>

## Eigen::SolverBase::~SolverBase

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 97 · function

```
Eigen::SolverBase::~SolverBase()
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1791303"></a>

## Eigen::SolverBase::solve

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 106 · function

```
const Solve<Derived,Rhs> Eigen::SolverBase::solve(const MatrixBase<Rhs> & b) const
```

AST · строки 106–110

```
108 Вызывает internal::solve_assertion<typename internal::remove_all<Derived>::type>::template run<false>(derived(), b)
109 Возвращает Solve<Derived, Rhs>(derived(), b.derived())
```

<a id="sym-1791304"></a>

## Eigen::SolverBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 121 · function

```
ConstTransposeReturnType Eigen::SolverBase::transpose() const
```

AST · строки 121–124

```
123 Возвращает ConstTransposeReturnType(derived())
```

<a id="sym-1791305"></a>

## Eigen::SolverBase::adjoint

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 140 · function

```
AdjointReturnType Eigen::SolverBase::adjoint() const
```

AST · строки 140–143

```
142 Возвращает AdjointReturnType(derived().transpose())
```

<a id="sym-1791306"></a>

## Eigen::SolverBase::_check_solve_assertion

Source/ThirdParty/Eigen/Eigen/src/Core/SolverBase.h, строка 148 · function

```
void Eigen::SolverBase::_check_solve_assertion(const Rhs & b) const
```

AST · строки 148–152

```
149 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(b)
150 Вызывает eigen_assert(derived().m_isInitialized && "Solver is not initialized.")
151 Вызывает eigen_assert((Transpose_?derived().cols():derived().rows())==b.rows() && "SolverBase::solve(): invalid number of rows of the right hand side matrix b")
```

<a id="sym-1791307"></a>

## Eigen::internal::stable_norm_kernel

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 18 · function

```
void Eigen::internal::stable_norm_kernel(const ExpressionType & bl,Scalar & ssq,Scalar & scale,Scalar & invScale)
```

AST · строки 18–51

```
20 Объявляет — Scalar maxCoeff = bl.cwiseAbs().maxCoeff();
22 Если (maxCoeff>scale)
24   Записывает в ssq значение ssq * numext::abs2(scale/maxCoeff)
25   Объявляет — Scalar tmp = Scalar(1)/maxCoeff;
26   Если (tmp > NumTraits<Scalar>::highest())
28     Записывает в invScale значение NumTraits<Scalar>::highest()
29     Записывает в scale значение Scalar(1)/invScale
31   Иначе
31     Если (maxCoeff>NumTraits<Scalar>::highest())
33       Записывает в invScale значение Scalar(1)
34       Записывает в scale значение maxCoeff
36     Иначе
38       Записывает в scale значение maxCoeff
39       Записывает в invScale значение tmp
42 Иначе
42   Если (maxCoeff!=maxCoeff)
44     Записывает в scale значение maxCoeff
49 Если (scale>Scalar(0))
50   Обновляет ssq операцией += с (bl*invScale).squaredNorm()
```

<a id="sym-1791308"></a>

## Eigen::internal::stable_norm_impl_inner_step

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 54 · function

```
void Eigen::internal::stable_norm_impl_inner_step(const VectorType & vec,RealScalar & ssq,RealScalar & scale,RealScalar & invScale)
```

AST · строки 54–78

```
56 Операция — typedef typename VectorType::Scalar Scalar;
57 Объявляет — const Index blockSize = 4096;
59 Операция — typedef typename internal::nested_eval<VectorType,2>::type VectorTypeCopy;
60 Операция — typedef typename internal::remove_all<VectorTypeCopy>::type VectorTypeCopyClean;
61 Объявляет — const VectorTypeCopy copy(vec);
63 Операция — enum { CanAlign = ( (int(VectorTypeCopyClean::Flags)&DirectAccessBit) || (int(internal::evaluator<VectorTypeCopyClean>::Alignment)>0) // FIXME Alignment)>0 might not be enough ) && (blockSize*sizeof(Scalar)*2<EIGEN_STACK_ALLOCATION_LIMIT) && (EIGEN_MAX_STATIC_ALIGN_BYTES>0) // if we cannot allocate on the stack, then let's not bother about this optimization }
69 Операция — typedef typename internal::conditional<CanAlign, Ref<const Matrix<Scalar,Dynamic,1,0,blockSize,1>, internal::evaluator<VectorTypeCopyClean>::Alignment>, typename VectorTypeCopyClean::ConstSegmentReturnType>::type SegmentWrapper;
71 Объявляет — Index n = vec.size();
73 Объявляет — Index bi = internal::first_default_aligned(copy);
74 Если (bi>0)
75   Вызывает internal::stable_norm_kernel(copy.head(bi), ssq, scale, invScale)
76 Цикл — for (; bi<n; bi+=blockSize)
77   Вызывает internal::stable_norm_kernel(SegmentWrapper(copy.segment(bi,numext::mini(blockSize, n - bi))), ssq, scale, invScale)
```

<a id="sym-1791309"></a>

## Eigen::internal::stable_norm_impl

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 82 · function

```
VectorType::RealScalar Eigen::internal::stable_norm_impl(const VectorType & vec,typename enable_if<VectorType::IsVectorAtCompileTime>::type * =0)
```

AST · строки 82–100

```
84 Объявляет — using std::sqrt;
85 Объявляет — using std::abs;
87 Объявляет — Index n = vec.size();
89 Если (n==1)
90   Возвращает abs(vec.coeff(0))
92 Операция — typedef typename VectorType::RealScalar RealScalar;
93 Объявляет — RealScalar scale(0);
94 Объявляет — RealScalar invScale(1);
95 Объявляет — RealScalar ssq(0);
97 Вызывает stable_norm_impl_inner_step(vec, ssq, scale, invScale)
99 Возвращает scale * sqrt(ssq)
```

<a id="sym-1791310"></a>

## Eigen::internal::stable_norm_impl

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 104 · function

```
MatrixType::RealScalar Eigen::internal::stable_norm_impl(const MatrixType & mat,typename enable_if<!MatrixType::IsVectorAtCompileTime>::type * =0)
```

AST · строки 104–116

```
106 Объявляет — using std::sqrt;
108 Операция — typedef typename MatrixType::RealScalar RealScalar;
109 Объявляет — RealScalar scale(0);
110 Объявляет — RealScalar invScale(1);
111 Объявляет — RealScalar ssq(0);
113 Цикл — for(Index j=0; j<mat.outerSize(); ++j)
114   Вызывает stable_norm_impl_inner_step(mat.innerVector(j), ssq, scale, invScale)
115 Возвращает scale * sqrt(ssq)
```

<a id="sym-1791311"></a>

## Eigen::internal::blueNorm_impl

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 120 · function

```
NumTraits<typename traits<Derived>::Scalar>::Real Eigen::internal::blueNorm_impl(const EigenBase<Derived> & _vec)
```

AST с фрагментами · строки 120–197

```
122 Операция — typedef typename Derived::RealScalar RealScalar;
123 Объявляет — using std::pow;
124 Объявляет — using std::sqrt;
125 Объявляет — using std::abs;
135 Объявляет — static const int ibeta = std::numeric_limits<RealScalar>::radix;
136 Объявляет — static const int it = NumTraits<RealScalar>::digits();
137 Объявляет — static const int iemin = NumTraits<RealScalar>::min_exponent();
138 Объявляет — static const int iemax = NumTraits<RealScalar>::max_exponent();
139 Объявляет — static const RealScalar rbig = NumTraits<RealScalar>::highest();
140 Объявляет — static const RealScalar b1 = RealScalar(pow(RealScalar(ibeta),RealScalar(-((1-iemin)/2))));
141 Объявляет — static const RealScalar b2 = RealScalar(pow(RealScalar(ibeta),RealScalar((iemax + 1 - it)/2)));
142 Объявляет — static const RealScalar s1m = RealScalar(pow(RealScalar(ibeta),RealScalar((2-iemin)/2)));
143 Объявляет — static const RealScalar s2m = RealScalar(pow(RealScalar(ibeta),RealScalar(- ((iemax+it)/2))));
144 Объявляет — static const RealScalar eps = RealScalar(pow(double(ibeta), 1-it));
145 Объявляет — static const RealScalar relerr = sqrt(eps);
147 Объявляет — const Derived& vec(_vec.derived());
148 Объявляет — Index n = vec.size();
149 Объявляет — RealScalar ab2 = b2 / RealScalar(n);
150 Объявляет — RealScalar asml = RealScalar(0);
151 Объявляет — RealScalar amed = RealScalar(0);
152 Объявляет — RealScalar abig = RealScalar(0);
154 Цикл — for(Index j=0; j<vec.outerSize(); ++j)
156   Цикл — for(typename Derived::InnerIterator iter(vec, j); iter; ++iter)
158     Объявляет — RealScalar ax = abs(iter.value());
159     Если (ax > ab2)
159       Обновляет abig операцией += с numext::abs2(ax*s2m)
160     Иначе
160       Если (ax < b1)
160         Обновляет asml операцией += с numext::abs2(ax*s1m)
161       Иначе
161         Обновляет amed операцией += с numext::abs2(ax)
164 Если (amed!=amed)
165   Возвращает amed
166 Если (abig > RealScalar(0))
168   Записывает в abig значение sqrt(abig)
169   Если (abig > rbig)
170     Возвращает abig
171   Если (amed > RealScalar(0))
173     Записывает в abig значение abig/s2m
174     Записывает в amed значение sqrt(amed)
176   Иначе
177     Возвращает abig/s2m
179 Иначе
179   Если (asml > RealScalar(0))
181     Если (amed > RealScalar(0))
183       Записывает в abig значение sqrt(amed)
184       Записывает в amed значение sqrt(asml) / s1m
186     Иначе
187       Возвращает sqrt(asml)/s1m
189   Иначе
190     Возвращает sqrt(amed)
191 Записывает в asml значение numext::mini(abig, amed)
192 Записывает в abig значение numext::maxi(abig, amed)
193 Если (asml <= abig*relerr)
194   Возвращает abig
195 Иначе
196   Возвращает abig * sqrt(RealScalar(1) + numext::abs2(asml/abig))
```

<a id="sym-1791312"></a>

## Eigen::MatrixBase::stableNorm

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 213 · function

```
NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::MatrixBase::stableNorm() const
```

AST · строки 213–216

```
215 Возвращает internal::stable_norm_impl(derived())
```

<a id="sym-1791313"></a>

## Eigen::MatrixBase::blueNorm

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 229 · function

```
NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::MatrixBase::blueNorm() const
```

Возвращает результат internal::blueNorm_impl с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает internal::blueNorm_impl(*this)
```

<a id="sym-1791314"></a>

## Eigen::MatrixBase::hypotNorm

Source/ThirdParty/Eigen/Eigen/src/Core/StableNorm.h, строка 241 · function

```
NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::MatrixBase::hypotNorm() const
```

AST · строки 241–247

```
243 Если (size()==1)
244   Возвращает numext::abs(coeff(0,0))
245 Иначе
246   Возвращает this->cwiseAbs().redux(internal::scalar_hypot_op<RealScalar>())
```

<a id="sym-1791315"></a>

## Eigen::internal::indexed_based_stl_iterator_base::indexed_based_stl_iterator_base

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 36 · function

```
Eigen::internal::indexed_based_stl_iterator_base::indexed_based_stl_iterator_base()
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1791316"></a>

## Eigen::internal::indexed_based_stl_iterator_base::indexed_based_stl_iterator_base

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 37 · function

```
Eigen::internal::indexed_based_stl_iterator_base::indexed_based_stl_iterator_base(XprType & xpr,Index index)
```

AST · строки 37–37

```
37 Инициализирует — : mp_xpr(&xpr), m_index(index)
37 Пустое тело функции.
```

<a id="sym-1791317"></a>

## Eigen::internal::indexed_based_stl_iterator_base::indexed_based_stl_iterator_base

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 39 · function

```
Eigen::internal::indexed_based_stl_iterator_base::indexed_based_stl_iterator_base(const non_const_iterator & other)
```

AST · строки 39–41

```
40 Инициализирует — : mp_xpr(other.mp_xpr), m_index(other.m_index)
41 Пустое тело функции.
```

<a id="sym-1791318"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 43 · function

```
indexed_based_stl_iterator_base & Eigen::internal::indexed_based_stl_iterator_base::operator =(const non_const_iterator & other)
```

Границы Ctags · строки 43–48

```
45 Записывает в mp_xpr значение other.mp_xpr
46 Записывает в m_index значение other.m_index
47 Возвращает *this
```

<a id="sym-1791319"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 50 · function

```
Derived & Eigen::internal::indexed_based_stl_iterator_base::operator ++()
```

Границы Ctags · строки 50–50

```
50 Операция — ++m_index
50 Возвращает derived()
```

<a id="sym-1791320"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 51 · function

```
Derived & Eigen::internal::indexed_based_stl_iterator_base::operator --()
```

Границы Ctags · строки 51–51

```
51 Операция — --m_index
51 Возвращает derived()
```

<a id="sym-1791321"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 53 · function

```
Derived Eigen::internal::indexed_based_stl_iterator_base::operator ++(int)
```

AST с фрагментами · строки 53–53

```
53 Объявляет — Derived prev(derived());
53 Фрагмент с неоднозначным синтаксисом — operator++()
53 Операция — ;
53 Возвращает prev
```

<a id="sym-1791322"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 54 · function

```
Derived Eigen::internal::indexed_based_stl_iterator_base::operator --(int)
```

AST с фрагментами · строки 54–54

```
54 Объявляет — Derived prev(derived());
54 Фрагмент с неоднозначным синтаксисом — operator--()
54 Операция — ;
54 Возвращает prev
```

<a id="sym-1791323"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 56 · function

```
Derived Eigen::internal::operator +(const indexed_based_stl_iterator_base & a,Index b)
```

AST · строки 56–56

```
56 Объявляет — Derived ret(a.derived());
56 Обновляет ret операцией += с b
56 Возвращает ret
```

<a id="sym-1791324"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 57 · function

```
Derived Eigen::internal::operator -(const indexed_based_stl_iterator_base & a,Index b)
```

AST · строки 57–57

```
57 Объявляет — Derived ret(a.derived());
57 Обновляет ret операцией -= с b
57 Возвращает ret
```

<a id="sym-1791325"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 58 · function

```
Derived Eigen::internal::operator +(Index a,const indexed_based_stl_iterator_base & b)
```

AST · строки 58–58

```
58 Объявляет — Derived ret(b.derived());
58 Обновляет ret операцией += с a
58 Возвращает ret
```

<a id="sym-1791326"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 59 · function

```
Derived Eigen::internal::operator -(Index a,const indexed_based_stl_iterator_base & b)
```

AST · строки 59–59

```
59 Объявляет — Derived ret(b.derived());
59 Обновляет ret операцией -= с a
59 Возвращает ret
```

<a id="sym-1791327"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 61 · function

```
Derived & Eigen::internal::indexed_based_stl_iterator_base::operator +=(Index b)
```

Границы Ctags · строки 61–61

```
61 Обновляет m_index операцией += с b
61 Возвращает derived()
```

<a id="sym-1791328"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 62 · function

```
Derived & Eigen::internal::indexed_based_stl_iterator_base::operator -=(Index b)
```

Границы Ctags · строки 62–62

```
62 Обновляет m_index операцией -= с b
62 Возвращает derived()
```

<a id="sym-1791329"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 64 · function

```
difference_type Eigen::internal::indexed_based_stl_iterator_base::operator -(const indexed_based_stl_iterator_base & other) const
```

AST · строки 64–68

```
66 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
67 Возвращает m_index - other.m_index
```

<a id="sym-1791330"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 70 · function

```
difference_type Eigen::internal::indexed_based_stl_iterator_base::operator -(const other_iterator & other) const
```

AST · строки 70–74

```
72 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
73 Возвращает m_index - other.m_index
```

<a id="sym-1791331"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 76 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator ==(const indexed_based_stl_iterator_base & other) const
```

AST · строки 76–76

```
76 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
76 Возвращает m_index == other.m_index
```

<a id="sym-1791332"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 77 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator !=(const indexed_based_stl_iterator_base & other) const
```

AST · строки 77–77

```
77 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
77 Возвращает m_index != other.m_index
```

<a id="sym-1791333"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 78 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator <(const indexed_based_stl_iterator_base & other) const
```

AST · строки 78–78

```
78 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
78 Возвращает m_index < other.m_index
```

<a id="sym-1791334"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 79 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator <=(const indexed_based_stl_iterator_base & other) const
```

AST · строки 79–79

```
79 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
79 Возвращает m_index <= other.m_index
```

<a id="sym-1791335"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 80 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator >(const indexed_based_stl_iterator_base & other) const
```

AST · строки 80–80

```
80 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
80 Возвращает m_index > other.m_index
```

<a id="sym-1791336"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 81 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator >=(const indexed_based_stl_iterator_base & other) const
```

AST · строки 81–81

```
81 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
81 Возвращает m_index >= other.m_index
```

<a id="sym-1791337"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 83 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator ==(const other_iterator & other) const
```

AST · строки 83–83

```
83 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
83 Возвращает m_index == other.m_index
```

<a id="sym-1791338"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 84 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator !=(const other_iterator & other) const
```

AST · строки 84–84

```
84 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
84 Возвращает m_index != other.m_index
```

<a id="sym-1791339"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 85 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator <(const other_iterator & other) const
```

AST · строки 85–85

```
85 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
85 Возвращает m_index < other.m_index
```

<a id="sym-1791340"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 86 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator <=(const other_iterator & other) const
```

AST · строки 86–86

```
86 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
86 Возвращает m_index <= other.m_index
```

<a id="sym-1791341"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 87 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator >(const other_iterator & other) const
```

AST · строки 87–87

```
87 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
87 Возвращает m_index > other.m_index
```

<a id="sym-1791342"></a>

## Eigen::internal::indexed_based_stl_iterator_base::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 88 · function

```
bool Eigen::internal::indexed_based_stl_iterator_base::operator >=(const other_iterator & other) const
```

AST · строки 88–88

```
88 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
88 Возвращает m_index >= other.m_index
```

<a id="sym-1791343"></a>

## Eigen::internal::indexed_based_stl_iterator_base::derived

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 92 · function

```
Derived & Eigen::internal::indexed_based_stl_iterator_base::derived()
```

Границы Ctags · строки 92–92

```
92 Возвращает static_cast<Derived&>(*this)
```

<a id="sym-1791344"></a>

## Eigen::internal::indexed_based_stl_iterator_base::derived

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 93 · function

```
const Derived & Eigen::internal::indexed_based_stl_iterator_base::derived() const
```

Границы Ctags · строки 93–93

```
93 Возвращает static_cast<const Derived&>(*this)
```

<a id="sym-1791345"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::indexed_based_stl_reverse_iterator_base

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 115 · function

```
Eigen::internal::indexed_based_stl_reverse_iterator_base::indexed_based_stl_reverse_iterator_base()
```

AST · строки 115–115

```
115 Инициализирует — : mp_xpr(0), m_index(0)
115 Пустое тело функции.
```

<a id="sym-1791346"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::indexed_based_stl_reverse_iterator_base

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 116 · function

```
Eigen::internal::indexed_based_stl_reverse_iterator_base::indexed_based_stl_reverse_iterator_base(XprType & xpr,Index index)
```

AST · строки 116–116

```
116 Инициализирует — : mp_xpr(&xpr), m_index(index)
116 Пустое тело функции.
```

<a id="sym-1791347"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::indexed_based_stl_reverse_iterator_base

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 118 · function

```
Eigen::internal::indexed_based_stl_reverse_iterator_base::indexed_based_stl_reverse_iterator_base(const non_const_iterator & other)
```

AST · строки 118–120

```
119 Инициализирует — : mp_xpr(other.mp_xpr), m_index(other.m_index)
120 Пустое тело функции.
```

<a id="sym-1791348"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 122 · function

```
indexed_based_stl_reverse_iterator_base & Eigen::internal::indexed_based_stl_reverse_iterator_base::operator =(const non_const_iterator & other)
```

Границы Ctags · строки 122–127

```
124 Записывает в mp_xpr значение other.mp_xpr
125 Записывает в m_index значение other.m_index
126 Возвращает *this
```

<a id="sym-1791349"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 129 · function

```
Derived & Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ++()
```

Границы Ctags · строки 129–129

```
129 Операция — --m_index
129 Возвращает derived()
```

<a id="sym-1791350"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 130 · function

```
Derived & Eigen::internal::indexed_based_stl_reverse_iterator_base::operator --()
```

Границы Ctags · строки 130–130

```
130 Операция — ++m_index
130 Возвращает derived()
```

<a id="sym-1791351"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 132 · function

```
Derived Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ++(int)
```

AST с фрагментами · строки 132–132

```
132 Объявляет — Derived prev(derived());
132 Фрагмент с неоднозначным синтаксисом — operator++()
132 Операция — ;
132 Возвращает prev
```

<a id="sym-1791352"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 133 · function

```
Derived Eigen::internal::indexed_based_stl_reverse_iterator_base::operator --(int)
```

AST с фрагментами · строки 133–133

```
133 Объявляет — Derived prev(derived());
133 Фрагмент с неоднозначным синтаксисом — operator--()
133 Операция — ;
133 Возвращает prev
```

<a id="sym-1791353"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 135 · function

```
Derived Eigen::internal::operator +(const indexed_based_stl_reverse_iterator_base & a,Index b)
```

AST · строки 135–135

```
135 Объявляет — Derived ret(a.derived());
135 Обновляет ret операцией += с b
135 Возвращает ret
```

<a id="sym-1791354"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 136 · function

```
Derived Eigen::internal::operator -(const indexed_based_stl_reverse_iterator_base & a,Index b)
```

AST · строки 136–136

```
136 Объявляет — Derived ret(a.derived());
136 Обновляет ret операцией -= с b
136 Возвращает ret
```

<a id="sym-1791355"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 137 · function

```
Derived Eigen::internal::operator +(Index a,const indexed_based_stl_reverse_iterator_base & b)
```

AST · строки 137–137

```
137 Объявляет — Derived ret(b.derived());
137 Обновляет ret операцией += с a
137 Возвращает ret
```

<a id="sym-1791356"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 138 · function

```
Derived Eigen::internal::operator -(Index a,const indexed_based_stl_reverse_iterator_base & b)
```

AST · строки 138–138

```
138 Объявляет — Derived ret(b.derived());
138 Обновляет ret операцией -= с a
138 Возвращает ret
```

<a id="sym-1791357"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 140 · function

```
Derived & Eigen::internal::indexed_based_stl_reverse_iterator_base::operator +=(Index b)
```

Границы Ctags · строки 140–140

```
140 Обновляет m_index операцией -= с b
140 Возвращает derived()
```

<a id="sym-1791358"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 141 · function

```
Derived & Eigen::internal::indexed_based_stl_reverse_iterator_base::operator -=(Index b)
```

Границы Ctags · строки 141–141

```
141 Обновляет m_index операцией += с b
141 Возвращает derived()
```

<a id="sym-1791359"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 143 · function

```
difference_type Eigen::internal::indexed_based_stl_reverse_iterator_base::operator -(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 143–147

```
145 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
146 Возвращает other.m_index - m_index
```

<a id="sym-1791360"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 149 · function

```
difference_type Eigen::internal::indexed_based_stl_reverse_iterator_base::operator -(const other_iterator & other) const
```

AST · строки 149–153

```
151 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
152 Возвращает other.m_index - m_index
```

<a id="sym-1791361"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 155 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ==(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 155–155

```
155 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
155 Возвращает m_index == other.m_index
```

<a id="sym-1791362"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 156 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator !=(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 156–156

```
156 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
156 Возвращает m_index != other.m_index
```

<a id="sym-1791363"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 157 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 157–157

```
157 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
157 Возвращает m_index > other.m_index
```

<a id="sym-1791364"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 158 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <=(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 158–158

```
158 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
158 Возвращает m_index >= other.m_index
```

<a id="sym-1791365"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 159 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 159–159

```
159 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
159 Возвращает m_index < other.m_index
```

<a id="sym-1791366"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 160 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >=(const indexed_based_stl_reverse_iterator_base & other) const
```

AST · строки 160–160

```
160 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
160 Возвращает m_index <= other.m_index
```

<a id="sym-1791367"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 162 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator ==(const other_iterator & other) const
```

AST · строки 162–162

```
162 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
162 Возвращает m_index == other.m_index
```

<a id="sym-1791368"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 163 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator !=(const other_iterator & other) const
```

AST · строки 163–163

```
163 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
163 Возвращает m_index != other.m_index
```

<a id="sym-1791369"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 164 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <(const other_iterator & other) const
```

AST · строки 164–164

```
164 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
164 Возвращает m_index > other.m_index
```

<a id="sym-1791370"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 165 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator <=(const other_iterator & other) const
```

AST · строки 165–165

```
165 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
165 Возвращает m_index >= other.m_index
```

<a id="sym-1791371"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 166 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >(const other_iterator & other) const
```

AST · строки 166–166

```
166 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
166 Возвращает m_index < other.m_index
```

<a id="sym-1791372"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 167 · function

```
bool Eigen::internal::indexed_based_stl_reverse_iterator_base::operator >=(const other_iterator & other) const
```

AST · строки 167–167

```
167 Вызывает eigen_assert(mp_xpr == other.mp_xpr)
167 Возвращает m_index <= other.m_index
```

<a id="sym-1791373"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::derived

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 171 · function

```
Derived & Eigen::internal::indexed_based_stl_reverse_iterator_base::derived()
```

Границы Ctags · строки 171–171

```
171 Возвращает static_cast<Derived&>(*this)
```

<a id="sym-1791374"></a>

## Eigen::internal::indexed_based_stl_reverse_iterator_base::derived

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 172 · function

```
const Derived & Eigen::internal::indexed_based_stl_reverse_iterator_base::derived() const
```

Границы Ctags · строки 172–172

```
172 Возвращает static_cast<const Derived&>(*this)
```

<a id="sym-1791375"></a>

## Eigen::internal::pointer_based_stl_iterator::pointer_based_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 196 · function

```
Eigen::internal::pointer_based_stl_iterator::pointer_based_stl_iterator()
```

Границы Ctags · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1791376"></a>

## Eigen::internal::pointer_based_stl_iterator::pointer_based_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 197 · function

```
Eigen::internal::pointer_based_stl_iterator::pointer_based_stl_iterator(XprType & xpr,Index index)
```

AST · строки 197–200

```
197 Инициализирует — : m_incr(xpr.innerStride())
199 Записывает в m_ptr значение xpr.data() + index * m_incr.value()
```

<a id="sym-1791377"></a>

## Eigen::internal::pointer_based_stl_iterator::pointer_based_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 202 · function

```
Eigen::internal::pointer_based_stl_iterator::pointer_based_stl_iterator(const non_const_iterator & other)
```

AST · строки 202–204

```
203 Инициализирует — : m_ptr(other.m_ptr), m_incr(other.m_incr)
204 Пустое тело функции.
```

<a id="sym-1791378"></a>

## Eigen::internal::pointer_based_stl_iterator::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 206 · function

```
pointer_based_stl_iterator & Eigen::internal::pointer_based_stl_iterator::operator =(const non_const_iterator & other)
```

Границы Ctags · строки 206–211

```
208 Записывает в m_ptr значение other.m_ptr
209 Вызывает m_incr.setValue(other.m_incr)
210 Возвращает *this
```

<a id="sym-1791379"></a>

## Eigen::internal::pointer_based_stl_iterator::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 213 · function

```
reference Eigen::internal::pointer_based_stl_iterator::operator *() const
```

AST · строки 213–213

```
213 Возвращает *m_ptr
```

<a id="sym-1791380"></a>

## Eigen::internal::pointer_based_stl_iterator::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 214 · function

```
reference Eigen::internal::pointer_based_stl_iterator::operator [](Index i) const
```

AST · строки 214–214

```
214 Возвращает *(m_ptr+i*m_incr.value())
```

<a id="sym-1791381"></a>

## Eigen::internal::pointer_based_stl_iterator::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 215 · function

```
pointer Eigen::internal::pointer_based_stl_iterator::operator ->() const
```

AST · строки 215–215

```
215 Возвращает m_ptr
```

<a id="sym-1791382"></a>

## Eigen::internal::pointer_based_stl_iterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 217 · function

```
pointer_based_stl_iterator & Eigen::internal::pointer_based_stl_iterator::operator ++()
```

Границы Ctags · строки 217–217

```
217 Обновляет m_ptr операцией += с m_incr.value()
217 Возвращает *this
```

<a id="sym-1791383"></a>

## Eigen::internal::pointer_based_stl_iterator::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 218 · function

```
pointer_based_stl_iterator & Eigen::internal::pointer_based_stl_iterator::operator --()
```

Границы Ctags · строки 218–218

```
218 Обновляет m_ptr операцией -= с m_incr.value()
218 Возвращает *this
```

<a id="sym-1791384"></a>

## Eigen::internal::pointer_based_stl_iterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 220 · function

```
pointer_based_stl_iterator Eigen::internal::pointer_based_stl_iterator::operator ++(int)
```

AST с фрагментами · строки 220–220

```
220 Объявляет — pointer_based_stl_iterator prev(*this);
220 Фрагмент с неоднозначным синтаксисом — operator++()
220 Операция — ;
220 Возвращает prev
```

<a id="sym-1791385"></a>

## Eigen::internal::pointer_based_stl_iterator::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 221 · function

```
pointer_based_stl_iterator Eigen::internal::pointer_based_stl_iterator::operator --(int)
```

AST с фрагментами · строки 221–221

```
221 Объявляет — pointer_based_stl_iterator prev(*this);
221 Фрагмент с неоднозначным синтаксисом — operator--()
221 Операция — ;
221 Возвращает prev
```

<a id="sym-1791386"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 223 · function

```
pointer_based_stl_iterator Eigen::internal::operator +(const pointer_based_stl_iterator & a,Index b)
```

AST · строки 223–223

```
223 Объявляет — pointer_based_stl_iterator ret(a);
223 Обновляет ret операцией += с b
223 Возвращает ret
```

<a id="sym-1791387"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 224 · function

```
pointer_based_stl_iterator Eigen::internal::operator -(const pointer_based_stl_iterator & a,Index b)
```

AST · строки 224–224

```
224 Объявляет — pointer_based_stl_iterator ret(a);
224 Обновляет ret операцией -= с b
224 Возвращает ret
```

<a id="sym-1791388"></a>

## Eigen::internal::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 225 · function

```
pointer_based_stl_iterator Eigen::internal::operator +(Index a,const pointer_based_stl_iterator & b)
```

AST · строки 225–225

```
225 Объявляет — pointer_based_stl_iterator ret(b);
225 Обновляет ret операцией += с a
225 Возвращает ret
```

<a id="sym-1791389"></a>

## Eigen::internal::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 226 · function

```
pointer_based_stl_iterator Eigen::internal::operator -(Index a,const pointer_based_stl_iterator & b)
```

AST · строки 226–226

```
226 Объявляет — pointer_based_stl_iterator ret(b);
226 Обновляет ret операцией -= с a
226 Возвращает ret
```

<a id="sym-1791390"></a>

## Eigen::internal::pointer_based_stl_iterator::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 228 · function

```
pointer_based_stl_iterator & Eigen::internal::pointer_based_stl_iterator::operator +=(Index b)
```

Границы Ctags · строки 228–228

```
228 Обновляет m_ptr операцией += с b*m_incr.value()
228 Возвращает *this
```

<a id="sym-1791391"></a>

## Eigen::internal::pointer_based_stl_iterator::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 229 · function

```
pointer_based_stl_iterator & Eigen::internal::pointer_based_stl_iterator::operator -=(Index b)
```

Границы Ctags · строки 229–229

```
229 Обновляет m_ptr операцией -= с b*m_incr.value()
229 Возвращает *this
```

<a id="sym-1791392"></a>

## Eigen::internal::pointer_based_stl_iterator::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 231 · function

```
difference_type Eigen::internal::pointer_based_stl_iterator::operator -(const pointer_based_stl_iterator & other) const
```

AST · строки 231–233

```
232 Возвращает (m_ptr - other.m_ptr)/m_incr.value()
```

<a id="sym-1791393"></a>

## Eigen::internal::pointer_based_stl_iterator::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 235 · function

```
difference_type Eigen::internal::pointer_based_stl_iterator::operator -(const other_iterator & other) const
```

AST · строки 235–237

```
236 Возвращает (m_ptr - other.m_ptr)/m_incr.value()
```

<a id="sym-1791394"></a>

## Eigen::internal::pointer_based_stl_iterator::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 239 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator ==(const pointer_based_stl_iterator & other) const
```

Результат определяет оператор == для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 239–239

```
239 Возвращает m_ptr == other.m_ptr
```

<a id="sym-1791395"></a>

## Eigen::internal::pointer_based_stl_iterator::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 240 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator !=(const pointer_based_stl_iterator & other) const
```

Результат определяет оператор != для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 240–240

```
240 Возвращает m_ptr != other.m_ptr
```

<a id="sym-1791396"></a>

## Eigen::internal::pointer_based_stl_iterator::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 241 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator <(const pointer_based_stl_iterator & other) const
```

Результат определяет оператор < для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 241–241

```
241 Возвращает m_ptr < other.m_ptr
```

<a id="sym-1791397"></a>

## Eigen::internal::pointer_based_stl_iterator::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 242 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator <=(const pointer_based_stl_iterator & other) const
```

Результат определяет оператор <= для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 242–242

```
242 Возвращает m_ptr <= other.m_ptr
```

<a id="sym-1791398"></a>

## Eigen::internal::pointer_based_stl_iterator::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 243 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator >(const pointer_based_stl_iterator & other) const
```

Результат определяет оператор > для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 243–243

```
243 Возвращает m_ptr > other.m_ptr
```

<a id="sym-1791399"></a>

## Eigen::internal::pointer_based_stl_iterator::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 244 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator >=(const pointer_based_stl_iterator & other) const
```

Результат определяет оператор >= для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 244–244

```
244 Возвращает m_ptr >= other.m_ptr
```

<a id="sym-1791400"></a>

## Eigen::internal::pointer_based_stl_iterator::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 246 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator ==(const other_iterator & other) const
```

Результат определяет оператор == для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 246–246

```
246 Возвращает m_ptr == other.m_ptr
```

<a id="sym-1791401"></a>

## Eigen::internal::pointer_based_stl_iterator::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 247 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator !=(const other_iterator & other) const
```

Результат определяет оператор != для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 247–247

```
247 Возвращает m_ptr != other.m_ptr
```

<a id="sym-1791402"></a>

## Eigen::internal::pointer_based_stl_iterator::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 248 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator <(const other_iterator & other) const
```

Результат определяет оператор < для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 248–248

```
248 Возвращает m_ptr < other.m_ptr
```

<a id="sym-1791403"></a>

## Eigen::internal::pointer_based_stl_iterator::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 249 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator <=(const other_iterator & other) const
```

Результат определяет оператор <= для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 249–249

```
249 Возвращает m_ptr <= other.m_ptr
```

<a id="sym-1791404"></a>

## Eigen::internal::pointer_based_stl_iterator::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 250 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator >(const other_iterator & other) const
```

Результат определяет оператор > для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 250–250

```
250 Возвращает m_ptr > other.m_ptr
```

<a id="sym-1791405"></a>

## Eigen::internal::pointer_based_stl_iterator::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 251 · function

```
bool Eigen::internal::pointer_based_stl_iterator::operator >=(const other_iterator & other) const
```

Результат определяет оператор >= для левого операнда m_ptr и правого операнда other.m_ptr.

AST · строки 251–251

```
251 Возвращает m_ptr >= other.m_ptr
```

<a id="sym-1791406"></a>

## Eigen::internal::generic_randaccess_stl_iterator::generic_randaccess_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 294 · function

```
Eigen::internal::generic_randaccess_stl_iterator::generic_randaccess_stl_iterator()
```

AST · строки 294–294

```
294 Инициализирует — : Base()
294 Пустое тело функции.
```

<a id="sym-1791407"></a>

## Eigen::internal::generic_randaccess_stl_iterator::generic_randaccess_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 295 · function

```
Eigen::internal::generic_randaccess_stl_iterator::generic_randaccess_stl_iterator(XprType & xpr,Index index)
```

AST · строки 295–295

```
295 Инициализирует — : Base(xpr,index)
295 Пустое тело функции.
```

<a id="sym-1791408"></a>

## Eigen::internal::generic_randaccess_stl_iterator::generic_randaccess_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 296 · function

```
Eigen::internal::generic_randaccess_stl_iterator::generic_randaccess_stl_iterator(const typename Base::non_const_iterator & other)
```

AST · строки 296–296

```
296 Инициализирует — : Base(other)
296 Пустое тело функции.
```

<a id="sym-1791409"></a>

## Eigen::internal::generic_randaccess_stl_iterator::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 299 · function

```
reference Eigen::internal::generic_randaccess_stl_iterator::operator *() const
```

AST · строки 299–299

```
299 Возвращает (*mp_xpr)(m_index)
```

<a id="sym-1791410"></a>

## Eigen::internal::generic_randaccess_stl_iterator::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 300 · function

```
reference Eigen::internal::generic_randaccess_stl_iterator::operator [](Index i) const
```

AST · строки 300–300

```
300 Возвращает (*mp_xpr)(m_index+i)
```

<a id="sym-1791411"></a>

## Eigen::internal::generic_randaccess_stl_iterator::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 301 · function

```
pointer Eigen::internal::generic_randaccess_stl_iterator::operator ->() const
```

AST · строки 301–301

```
301 Возвращает &((*mp_xpr)(m_index))
```

<a id="sym-1791412"></a>

## Eigen::internal::subvector_stl_iterator::subvector_stl_iterator_ptr::subvector_stl_iterator_ptr

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 335 · function

```
Eigen::internal::subvector_stl_iterator::subvector_stl_iterator_ptr::subvector_stl_iterator_ptr(const reference & subvector)
```

AST · строки 335–335

```
335 Инициализирует — : m_subvector(subvector)
335 Пустое тело функции.
```

<a id="sym-1791413"></a>

## Eigen::internal::subvector_stl_iterator::subvector_stl_iterator_ptr::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 336 · function

```
reference * Eigen::internal::subvector_stl_iterator::subvector_stl_iterator_ptr::operator ->()
```

Применяет унарный оператор & к m_subvector и возвращает результат.

AST · строки 336–336

```
336 Возвращает &m_subvector
```

<a id="sym-1791414"></a>

## Eigen::internal::subvector_stl_iterator::subvector_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 344 · function

```
Eigen::internal::subvector_stl_iterator::subvector_stl_iterator()
```

AST · строки 344–344

```
344 Инициализирует — : Base()
344 Пустое тело функции.
```

<a id="sym-1791415"></a>

## Eigen::internal::subvector_stl_iterator::subvector_stl_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 345 · function

```
Eigen::internal::subvector_stl_iterator::subvector_stl_iterator(XprType & xpr,Index index)
```

AST · строки 345–345

```
345 Инициализирует — : Base(xpr,index)
345 Пустое тело функции.
```

<a id="sym-1791416"></a>

## Eigen::internal::subvector_stl_iterator::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 347 · function

```
reference Eigen::internal::subvector_stl_iterator::operator *() const
```

AST · строки 347–347

```
347 Возвращает (*mp_xpr).template subVector<Direction>(m_index)
```

<a id="sym-1791417"></a>

## Eigen::internal::subvector_stl_iterator::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 348 · function

```
reference Eigen::internal::subvector_stl_iterator::operator [](Index i) const
```

AST · строки 348–348

```
348 Возвращает (*mp_xpr).template subVector<Direction>(m_index+i)
```

<a id="sym-1791418"></a>

## Eigen::internal::subvector_stl_iterator::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 349 · function

```
pointer Eigen::internal::subvector_stl_iterator::operator ->() const
```

AST · строки 349–349

```
349 Возвращает (*mp_xpr).template subVector<Direction>(m_index)
```

<a id="sym-1791419"></a>

## Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator_ptr::subvector_stl_reverse_iterator_ptr

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 383 · function

```
Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator_ptr::subvector_stl_reverse_iterator_ptr(const reference & subvector)
```

AST · строки 383–383

```
383 Инициализирует — : m_subvector(subvector)
383 Пустое тело функции.
```

<a id="sym-1791420"></a>

## Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator_ptr::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 384 · function

```
reference * Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator_ptr::operator ->()
```

Применяет унарный оператор & к m_subvector и возвращает результат.

AST · строки 384–384

```
384 Возвращает &m_subvector
```

<a id="sym-1791421"></a>

## Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 392 · function

```
Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator()
```

AST · строки 392–392

```
392 Инициализирует — : Base()
392 Пустое тело функции.
```

<a id="sym-1791422"></a>

## Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 393 · function

```
Eigen::internal::subvector_stl_reverse_iterator::subvector_stl_reverse_iterator(XprType & xpr,Index index)
```

AST · строки 393–393

```
393 Инициализирует — : Base(xpr,index)
393 Пустое тело функции.
```

<a id="sym-1791423"></a>

## Eigen::internal::subvector_stl_reverse_iterator::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 395 · function

```
reference Eigen::internal::subvector_stl_reverse_iterator::operator *() const
```

AST · строки 395–395

```
395 Возвращает (*mp_xpr).template subVector<Direction>(m_index)
```

<a id="sym-1791424"></a>

## Eigen::internal::subvector_stl_reverse_iterator::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 396 · function

```
reference Eigen::internal::subvector_stl_reverse_iterator::operator [](Index i) const
```

AST · строки 396–396

```
396 Возвращает (*mp_xpr).template subVector<Direction>(m_index+i)
```

<a id="sym-1791425"></a>

## Eigen::internal::subvector_stl_reverse_iterator::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 397 · function

```
pointer Eigen::internal::subvector_stl_reverse_iterator::operator ->() const
```

AST · строки 397–397

```
397 Возвращает (*mp_xpr).template subVector<Direction>(m_index)
```

<a id="sym-1791426"></a>

## Eigen::DenseBase::begin

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 408 · function

```
DenseBase<Derived>::iterator Eigen::DenseBase::begin()
```

AST · строки 408–412

```
410 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
411 Возвращает iterator(derived(), 0)
```

<a id="sym-1791427"></a>

## Eigen::DenseBase::begin

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 416 · function

```
DenseBase<Derived>::const_iterator Eigen::DenseBase::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает cbegin()
```

<a id="sym-1791428"></a>

## Eigen::DenseBase::cbegin

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 426 · function

```
DenseBase<Derived>::const_iterator Eigen::DenseBase::cbegin() const
```

AST · строки 426–430

```
428 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
429 Возвращает const_iterator(derived(), 0)
```

<a id="sym-1791429"></a>

## Eigen::DenseBase::end

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 437 · function

```
DenseBase<Derived>::iterator Eigen::DenseBase::end()
```

AST · строки 437–441

```
439 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
440 Возвращает iterator(derived(), size())
```

<a id="sym-1791430"></a>

## Eigen::DenseBase::end

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 445 · function

```
DenseBase<Derived>::const_iterator Eigen::DenseBase::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает cend()
```

<a id="sym-1791431"></a>

## Eigen::DenseBase::cend

Source/ThirdParty/Eigen/Eigen/src/Core/StlIterators.h, строка 455 · function

```
DenseBase<Derived>::const_iterator Eigen::DenseBase::cend() const
```

AST · строки 455–459

```
457 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
458 Возвращает const_iterator(derived(), size())
```

<a id="sym-1791432"></a>

## Eigen::Stride::Stride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 59 · function

```
EIGEN_DEVICE_FUNC Eigen::Stride::Stride()
```

AST · строки 59–65

```
60 Инициализирует — : m_outer(OuterStrideAtCompileTime), m_inner(InnerStrideAtCompileTime)
64 Вызывает eigen_assert(InnerStrideAtCompileTime != Dynamic && OuterStrideAtCompileTime != Dynamic)
```

<a id="sym-1791433"></a>

## Eigen::Stride::Stride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 69 · function

```
EIGEN_DEVICE_FUNC Eigen::Stride::Stride(Index outerStride,Index innerStride)
```

AST · строки 69–72

```
70 Инициализирует — : m_outer(outerStride), m_inner(innerStride)
71 Пустое тело функции.
```

<a id="sym-1791434"></a>

## Eigen::Stride::Stride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 76 · function

```
EIGEN_DEVICE_FUNC Eigen::Stride::Stride(const Stride & other)
```

AST · строки 76–78

```
77 Инициализирует — : m_outer(other.outer()), m_inner(other.inner())
78 Пустое тело функции.
```

<a id="sym-1791435"></a>

## Eigen::Stride::outer

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 82 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Stride::outer() const
```

Возвращает результат m_outer.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает m_outer.value()
```

<a id="sym-1791436"></a>

## Eigen::Stride::inner

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Stride::inner() const
```

Возвращает результат m_inner.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает m_inner.value()
```

<a id="sym-1791437"></a>

## Eigen::InnerStride::InnerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 99 · function

```
EIGEN_DEVICE_FUNC Eigen::InnerStride::InnerStride()
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1791438"></a>

## Eigen::InnerStride::InnerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 100 · function

```
EIGEN_DEVICE_FUNC Eigen::InnerStride::InnerStride(Index v)
```

Границы Ctags · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1791439"></a>

## Eigen::OuterStride::OuterStride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 110 · function

```
EIGEN_DEVICE_FUNC Eigen::OuterStride::OuterStride()
```

Границы Ctags · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1791440"></a>

## Eigen::OuterStride::OuterStride

Source/ThirdParty/Eigen/Eigen/src/Core/Stride.h, строка 111 · function

```
EIGEN_DEVICE_FUNC Eigen::OuterStride::OuterStride(Index v)
```

Границы Ctags · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1791441"></a>

## Eigen::internal::generic_dense_assignment_kernel::generic_dense_assignment_kernel

Source/ThirdParty/Eigen/Eigen/src/Core/Swap.h, строка 34 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::generic_dense_assignment_kernel::generic_dense_assignment_kernel(DstEvaluatorTypeT & dst,const SrcEvaluatorTypeT & src,const Functor & func,DstXprType & dstExpr)
```

AST · строки 34–36

```
35 Инициализирует — : Base(dst, src, func, dstExpr)
36 Пустое тело функции.
```

<a id="sym-1791442"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/Swap.h, строка 39 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignPacket(Index row,Index col)
```

AST · строки 39–44

```
41 Объявляет — PacketType tmp = m_src.template packet<LoadMode,PacketType>(row,col);
42 Вызывает const_cast<SrcEvaluatorTypeT&>(m_src).template writePacket<LoadMode>(row,col, m_dst.template packet<StoreMode,PacketType>(row,col))
43 Вызывает m_dst.template writePacket<StoreMode>(row,col,tmp)
```

<a id="sym-1791443"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/Swap.h, строка 47 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignPacket(Index index)
```

AST · строки 47–52

```
49 Объявляет — PacketType tmp = m_src.template packet<LoadMode,PacketType>(index);
50 Вызывает const_cast<SrcEvaluatorTypeT&>(m_src).template writePacket<LoadMode>(index, m_dst.template packet<StoreMode,PacketType>(index))
51 Вызывает m_dst.template writePacket<StoreMode>(index,tmp)
```

<a id="sym-1791444"></a>

## Eigen::internal::generic_dense_assignment_kernel::assignPacketByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/Swap.h, строка 56 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::generic_dense_assignment_kernel::assignPacketByOuterInner(Index outer,Index inner)
```

AST · строки 56–61

```
58 Объявляет — Index row = Base::rowIndexByOuterInner(outer, inner);
59 Объявляет — Index col = Base::colIndexByOuterInner(outer, inner);
60 Вызывает assignPacket<StoreMode,LoadMode,PacketType>(row, col)
```

<a id="sym-1791445"></a>

## Eigen::Transpose::Transpose

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Transpose::Transpose(MatrixType & matrix)
```

AST · строки 64–64

```
64 Инициализирует — : m_matrix(matrix)
64 Пустое тело функции.
```

<a id="sym-1791446"></a>

## Eigen::Transpose::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 66 · function

```
Eigen::Transpose::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(Transpose)
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–69

```
69 Возвращает m_matrix.cols()
```

<a id="sym-1791447"></a>

## Eigen::Transpose::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::Transpose::cols() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает m_matrix.rows()
```

<a id="sym-1791448"></a>

## Eigen::Transpose::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 76 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::remove_all<MatrixTypeNested>::type & Eigen::Transpose::nestedExpression() const
```

AST · строки 76–76

```
76 Возвращает m_matrix
```

<a id="sym-1791449"></a>

## Eigen::Transpose::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 81 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::remove_reference<MatrixTypeNested>::type & Eigen::Transpose::nestedExpression()
```

AST · строки 81–81

```
81 Возвращает m_matrix
```

<a id="sym-1791450"></a>

## Eigen::Transpose::resize

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::Transpose::resize(Index nrows,Index ncols)
```

Передаёт управление m_matrix.resize с аргументами ncols,nrows. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает m_matrix.resize(ncols,nrows)
```

<a id="sym-1791451"></a>

## Eigen::TransposeImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 126 · function

```
Transpose<MatrixType> Eigen::TransposeImpl::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(TransposeImpl)
```

Границы Ctags · строки 126–129

```
129 Возвращает derived().nestedExpression().innerStride()
```

<a id="sym-1791452"></a>

## Eigen::TransposeImpl::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 131 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Index Eigen::TransposeImpl::outerStride() const
```

AST · строки 131–131

```
131 Возвращает derived().nestedExpression().outerStride()
```

<a id="sym-1791453"></a>

## Eigen::TransposeImpl::data

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ScalarWithConstIfNotLvalue * Eigen::TransposeImpl::data()
```

AST · строки 140–140

```
140 Возвращает derived().nestedExpression().data()
```

<a id="sym-1791454"></a>

## Eigen::TransposeImpl::data

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 142 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar * Eigen::TransposeImpl::data() const
```

AST · строки 142–142

```
142 Возвращает derived().nestedExpression().data()
```

<a id="sym-1791455"></a>

## Eigen::TransposeImpl::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 146 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TransposeImpl::coeffRef(Index rowId,Index colId) const
```

Границы Ctags · строки 146–149

```
148 Возвращает derived().nestedExpression().coeffRef(colId, rowId)
```

<a id="sym-1791456"></a>

## Eigen::TransposeImpl::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 152 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::TransposeImpl::coeffRef(Index index) const
```

Границы Ctags · строки 152–155

```
154 Возвращает derived().nestedExpression().coeffRef(index)
```

<a id="sym-1791457"></a>

## Eigen::DenseBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 182 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Transpose<Derived> Eigen::DenseBase::transpose()
```

AST · строки 182–185

```
184 Возвращает TransposeReturnType(derived())
```

<a id="sym-1791458"></a>

## Eigen::DenseBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename DenseBase<Derived>::ConstTransposeReturnType Eigen::DenseBase::transpose() const
```

AST · строки 195–198

```
197 Возвращает ConstTransposeReturnType(derived())
```

<a id="sym-1791459"></a>

## Eigen::MatrixBase::adjoint

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 221 · function

```
EIGEN_DEVICE_FUNC const typename MatrixBase<Derived>::AdjointReturnType Eigen::MatrixBase::adjoint() const
```

AST · строки 221–224

```
223 Возвращает AdjointReturnType(this->transpose())
```

<a id="sym-1791460"></a>

## Eigen::internal::inplace_transpose_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 241 · function

```
void Eigen::internal::inplace_transpose_selector::run(MatrixType & m)
```

AST · строки 241–243

```
242 Вызывает m.matrix().template triangularView<StrictlyUpper>().swap(m.matrix().transpose().template triangularView<StrictlyUpper>())
```

<a id="sym-1791461"></a>

## Eigen::internal::inplace_transpose_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 248 · function

```
void Eigen::internal::inplace_transpose_selector::run(MatrixType & m)
```

AST · строки 248–259

```
249 Операция — typedef typename MatrixType::Scalar Scalar;
250 Операция — typedef typename internal::packet_traits<typename MatrixType::Scalar>::type Packet;
251 Объявляет — const Index PacketSize = internal::packet_traits<Scalar>::size;
252 Объявляет — const Index Alignment = internal::evaluator<MatrixType>::Alignment;
253 Объявляет — PacketBlock<Packet> A;
254 Цикл — for (Index i=0; i<PacketSize; ++i)
255   Записывает в A.packet[i] значение m.template packetByOuterInner<Alignment>(i,0)
256 Вызывает internal::ptranspose(A)
257 Цикл — for (Index i=0; i<PacketSize; ++i)
258   Вызывает m.template writePacket<Alignment>(m.rowIndexByOuterInner(i,0), m.colIndexByOuterInner(i,0), A.packet[i])
```

<a id="sym-1791462"></a>

## Eigen::internal::BlockedInPlaceTranspose

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 264 · function

```
void Eigen::internal::BlockedInPlaceTranspose(MatrixType & m)
```

AST · строки 264–298

```
265 Операция — typedef typename MatrixType::Scalar Scalar;
266 Операция — typedef typename internal::packet_traits<typename MatrixType::Scalar>::type Packet;
267 Объявляет — const Index PacketSize = internal::packet_traits<Scalar>::size;
268 Вызывает eigen_assert(m.rows() == m.cols())
269 Объявляет — int row_start = 0;
270 Цикл — for (; row_start + PacketSize <= m.rows(); row_start += PacketSize)
271   Цикл — for (int col_start = row_start; col_start + PacketSize <= m.cols(); col_start += PacketSize)
272     Объявляет — PacketBlock<Packet> A;
273     Если (row_start == col_start)
274       Цикл — for (Index i=0; i<PacketSize; ++i)
275         Записывает в A.packet[i] значение m.template packetByOuterInner<Alignment>(row_start + i,col_start)
276       Вызывает internal::ptranspose(A)
277       Цикл — for (Index i=0; i<PacketSize; ++i)
278         Вызывает m.template writePacket<Alignment>(m.rowIndexByOuterInner(row_start + i, col_start), m.colIndexByOuterInner(row_start + i,col_start), A.packet[i])
279     Иначе
280       Объявляет — PacketBlock<Packet> B;
281       Цикл — for (Index i=0; i<PacketSize; ++i)
282         Записывает в A.packet[i] значение m.template packetByOuterInner<Alignment>(row_start + i,col_start)
283         Записывает в B.packet[i] значение m.template packetByOuterInner<Alignment>(col_start + i, row_start)
285       Вызывает internal::ptranspose(A)
286       Вызывает internal::ptranspose(B)
287       Цикл — for (Index i=0; i<PacketSize; ++i)
288         Вызывает m.template writePacket<Alignment>(m.rowIndexByOuterInner(row_start + i, col_start), m.colIndexByOuterInner(row_start + i,col_start), B.packet[i])
289         Вызывает m.template writePacket<Alignment>(m.rowIndexByOuterInner(col_start + i, row_start), m.colIndexByOuterInner(col_start + i,row_start), A.packet[i])
294 Цикл — for (Index row = row_start; row < m.rows(); ++row)
295   Вызывает m.matrix().row(row).head(row).swap( m.matrix().col(row).head(row).transpose())
```

<a id="sym-1791463"></a>

## Eigen::internal::inplace_transpose_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 302 · function

```
void Eigen::internal::inplace_transpose_selector::run(MatrixType & m)
```

AST · строки 302–318

```
303 Операция — typedef typename MatrixType::Scalar Scalar;
304 Если (m.rows() == m.cols())
305   Объявляет — const Index PacketSize = internal::packet_traits<Scalar>::size;
306   Если (!NumTraits<Scalar>::IsComplex && m.rows() >= PacketSize)
307     Если ((m.rows() % PacketSize) == 0)
308       Вызывает BlockedInPlaceTranspose<MatrixType,internal::evaluator<MatrixType>::Alignment>(m)
309     Иначе
310       Вызывает BlockedInPlaceTranspose<MatrixType,Unaligned>(m)
312   Иначе
313     Вызывает m.matrix().template triangularView<StrictlyUpper>().swap(m.matrix().transpose().template triangularView<StrictlyUpper>())
315 Иначе
316   Записывает в m значение m.transpose().eval()
```

<a id="sym-1791464"></a>

## Eigen::DenseBase::transposeInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 344 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::transposeInPlace()
```

AST · строки 344–349

```
346 Вызывает eigen_assert((rows() == cols() || (RowsAtCompileTime == Dynamic && ColsAtCompileTime == Dynamic)) && "transposeInPlace() called on a non-square non-resizable matrix")
348 Вызывает internal::inplace_transpose_selector<Derived>::run(derived())
```

<a id="sym-1791465"></a>

## Eigen::MatrixBase::adjointInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 375 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::adjointInPlace()
```

AST · строки 375–378

```
377 Записывает в derived() значение adjoint().eval()
```

<a id="sym-1791466"></a>

## Eigen::internal::check_transpose_aliasing_run_time_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 403 · function

```
bool Eigen::internal::check_transpose_aliasing_run_time_selector::run(const Scalar * dest,const OtherDerived & src)
```

AST · строки 403–406

```
405 Возвращает (bool(blas_traits<OtherDerived>::IsTransposed) != DestIsTransposed) && (dest!=0 && dest==(const Scalar*)extract_data(src))
```

<a id="sym-1791467"></a>

## Eigen::internal::check_transpose_aliasing_run_time_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 412 · function

```
bool Eigen::internal::check_transpose_aliasing_run_time_selector::run(const Scalar * dest,const CwiseBinaryOp<BinOp,DerivedA,DerivedB> & src)
```

AST · строки 412–416

```
414 Возвращает ((blas_traits<DerivedA>::IsTransposed != DestIsTransposed) && (dest!=0 && dest==(const Scalar*)extract_data(src.lhs()))) || ((blas_traits<DerivedB>::IsTransposed != DestIsTransposed) && (dest!=0 && dest==(const Scalar*)extract_data(src.rhs())))
```

<a id="sym-1791468"></a>

## Eigen::internal::checkTransposeAliasing_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 432 · function

```
void Eigen::internal::checkTransposeAliasing_impl::run(const Derived & dst,const OtherDerived & other)
```

AST · строки 432–440

```
434 Вызывает eigen_assert((!check_transpose_aliasing_run_time_selector <typename Derived::Scalar,blas_traits<Derived>::IsTransposed,OtherDerived> ::run(extract_data(dst), other)) && "aliasing detected during transposition, use transposeInPlace() " "or evaluate the rhs into a temporary using .eval()")
```

<a id="sym-1791469"></a>

## Eigen::internal::checkTransposeAliasing_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 446 · function

```
void Eigen::internal::checkTransposeAliasing_impl::run(const Derived &,const OtherDerived &)
```

AST · строки 446–448

```
447 Пустое тело функции.
```

<a id="sym-1791470"></a>

## Eigen::internal::check_for_aliasing

Source/ThirdParty/Eigen/Eigen/src/Core/Transpose.h, строка 452 · function

```
void Eigen::internal::check_for_aliasing(const Dst & dst,const Src & src)
```

AST · строки 452–456

```
454 Если ((!Dst::IsVectorAtCompileTime) && dst.rows()>1 && dst.cols()>1)
455   Вызывает internal::checkTransposeAliasing_impl<Dst, Src>::run(dst, src)
```

<a id="sym-1791471"></a>

## Eigen::TranspositionsBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 27 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::TranspositionsBase::derived()
```

Границы Ctags · строки 27–27

```
27 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1791472"></a>

## Eigen::TranspositionsBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 29 · function

```
EIGEN_DEVICE_FUNC const Derived & Eigen::TranspositionsBase::derived() const
```

Границы Ctags · строки 29–29

```
29 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1791473"></a>

## Eigen::TranspositionsBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 33 · function

```
Derived & Eigen::TranspositionsBase::operator =(const TranspositionsBase<OtherDerived> & other)
```

Границы Ctags · строки 33–37

```
35 Записывает в indices() значение other.indices()
36 Возвращает derived()
```

<a id="sym-1791474"></a>

## Eigen::TranspositionsBase::size

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 41 · function

```
EIGEN_DEVICE_FUNC Index Eigen::TranspositionsBase::size() const
```

AST · строки 41–41

```
41 Возвращает indices().size()
```

<a id="sym-1791475"></a>

## Eigen::TranspositionsBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 44 · function

```
EIGEN_DEVICE_FUNC Index Eigen::TranspositionsBase::rows() const
```

AST · строки 44–44

```
44 Возвращает indices().size()
```

<a id="sym-1791476"></a>

## Eigen::TranspositionsBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 47 · function

```
EIGEN_DEVICE_FUNC Index Eigen::TranspositionsBase::cols() const
```

AST · строки 47–47

```
47 Возвращает indices().size()
```

<a id="sym-1791477"></a>

## Eigen::TranspositionsBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 51 · function

```
EIGEN_DEVICE_FUNC const StorageIndex & Eigen::TranspositionsBase::coeff(Index i) const
```

Границы Ctags · строки 51–51

```
51 Возвращает indices().coeff(i)
```

<a id="sym-1791478"></a>

## Eigen::TranspositionsBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 53 · function

```
StorageIndex & Eigen::TranspositionsBase::coeffRef(Index i)
```

Границы Ctags · строки 53–53

```
53 Возвращает indices().coeffRef(i)
```

<a id="sym-1791479"></a>

## Eigen::TranspositionsBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 55 · function

```
const StorageIndex & Eigen::TranspositionsBase::operator ()(Index i) const
```

Границы Ctags · строки 55–55

```
55 Возвращает indices()(i)
```

<a id="sym-1791480"></a>

## Eigen::TranspositionsBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 57 · function

```
StorageIndex & Eigen::TranspositionsBase::operator ()(Index i)
```

Границы Ctags · строки 57–57

```
57 Возвращает indices()(i)
```

<a id="sym-1791481"></a>

## Eigen::TranspositionsBase::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 59 · function

```
const StorageIndex & Eigen::TranspositionsBase::operator [](Index i) const
```

Границы Ctags · строки 59–59

```
59 Возвращает indices()(i)
```

<a id="sym-1791482"></a>

## Eigen::TranspositionsBase::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 61 · function

```
StorageIndex & Eigen::TranspositionsBase::operator [](Index i)
```

Границы Ctags · строки 61–61

```
61 Возвращает indices()(i)
```

<a id="sym-1791483"></a>

## Eigen::TranspositionsBase::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 65 · function

```
EIGEN_DEVICE_FUNC const IndicesType & Eigen::TranspositionsBase::indices() const
```

Границы Ctags · строки 65–65

```
65 Возвращает derived().indices()
```

<a id="sym-1791484"></a>

## Eigen::TranspositionsBase::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 68 · function

```
EIGEN_DEVICE_FUNC IndicesType & Eigen::TranspositionsBase::indices()
```

Границы Ctags · строки 68–68

```
68 Возвращает derived().indices()
```

<a id="sym-1791485"></a>

## Eigen::TranspositionsBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 71 · function

```
void Eigen::TranspositionsBase::resize(Index newSize)
```

AST · строки 71–74

```
73 Вызывает indices().resize(newSize)
```

<a id="sym-1791486"></a>

## Eigen::TranspositionsBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 77 · function

```
void Eigen::TranspositionsBase::setIdentity()
```

AST · строки 77–81

```
79 Цикл — for(StorageIndex i = 0; i < indices().size(); ++i)
80   Записывает в coeffRef(i) значение i
```

<a id="sym-1791487"></a>

## Eigen::TranspositionsBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 105 · function

```
Transpose<TranspositionsBase> Eigen::TranspositionsBase::inverse() const
```

AST · строки 105–106

```
106 Возвращает Transpose<TranspositionsBase>(derived())
```

<a id="sym-1791488"></a>

## Eigen::TranspositionsBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 109 · function

```
Transpose<TranspositionsBase> Eigen::TranspositionsBase::transpose() const
```

AST · строки 109–110

```
110 Возвращает Transpose<TranspositionsBase>(derived())
```

<a id="sym-1791489"></a>

## Eigen::Transpositions::Transpositions

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 164 · function

```
Eigen::Transpositions::Transpositions()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1791490"></a>

## Eigen::Transpositions::Transpositions

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 168 · function

```
Eigen::Transpositions::Transpositions(const TranspositionsBase<OtherDerived> & other)
```

AST · строки 168–169

```
169 Инициализирует — : m_indices(other.indices())
169 Пустое тело функции.
```

<a id="sym-1791491"></a>

## Eigen::Transpositions::Transpositions

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 173 · function

```
Eigen::Transpositions::Transpositions(const MatrixBase<Other> & indices)
```

AST · строки 173–174

```
173 Инициализирует — : m_indices(indices)
174 Пустое тело функции.
```

<a id="sym-1791492"></a>

## Eigen::Transpositions::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 178 · function

```
Transpositions & Eigen::Transpositions::operator =(const TranspositionsBase<OtherDerived> & other)
```

Границы Ctags · строки 178–181

```
180 Возвращает Base::operator=(other)
```

<a id="sym-1791493"></a>

## Eigen::Transpositions::Transpositions

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 185 · function

```
Eigen::Transpositions::Transpositions(Index size)
```

AST · строки 185–186

```
185 Инициализирует — : m_indices(size)
186 Пустое тело функции.
```

<a id="sym-1791494"></a>

## Eigen::Transpositions::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 190 · function

```
EIGEN_DEVICE_FUNC const IndicesType & Eigen::Transpositions::indices() const
```

Границы Ctags · строки 190–190

```
190 Возвращает m_indices
```

<a id="sym-1791495"></a>

## Eigen::Transpositions::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 193 · function

```
EIGEN_DEVICE_FUNC IndicesType & Eigen::Transpositions::indices()
```

Границы Ctags · строки 193–193

```
193 Возвращает m_indices
```

<a id="sym-1791496"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 223 · function

```
Eigen::Map::Map(const StorageIndex * indicesPtr)
```

AST · строки 223–225

```
224 Инициализирует — : m_indices(indicesPtr)
225 Пустое тело функции.
```

<a id="sym-1791497"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 227 · function

```
Eigen::Map::Map(const StorageIndex * indicesPtr,Index size)
```

AST · строки 227–229

```
228 Инициализирует — : m_indices(indicesPtr,size)
229 Пустое тело функции.
```

<a id="sym-1791498"></a>

## Eigen::Map::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 233 · function

```
Map & Eigen::Map::operator =(const TranspositionsBase<OtherDerived> & other)
```

Границы Ctags · строки 233–236

```
235 Возвращает Base::operator=(other)
```

<a id="sym-1791499"></a>

## Eigen::Map::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 242 · function

```
Map & Eigen::Map::operator =(const Map & other)
```

Границы Ctags · строки 242–246

```
244 Записывает в m_indices значение other.m_indices
245 Возвращает *this
```

<a id="sym-1791500"></a>

## Eigen::Map::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 251 · function

```
EIGEN_DEVICE_FUNC const IndicesType & Eigen::Map::indices() const
```

Границы Ctags · строки 251–251

```
251 Возвращает m_indices
```

<a id="sym-1791501"></a>

## Eigen::Map::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 255 · function

```
EIGEN_DEVICE_FUNC IndicesType & Eigen::Map::indices()
```

Границы Ctags · строки 255–255

```
255 Возвращает m_indices
```

<a id="sym-1791502"></a>

## Eigen::TranspositionsWrapper::TranspositionsWrapper

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 282 · function

```
Eigen::TranspositionsWrapper::TranspositionsWrapper(IndicesType & indices)
```

AST · строки 282–284

```
283 Инициализирует — : m_indices(indices)
284 Пустое тело функции.
```

<a id="sym-1791503"></a>

## Eigen::TranspositionsWrapper::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 288 · function

```
TranspositionsWrapper & Eigen::TranspositionsWrapper::operator =(const TranspositionsBase<OtherDerived> & other)
```

Границы Ctags · строки 288–291

```
290 Возвращает Base::operator=(other)
```

<a id="sym-1791504"></a>

## Eigen::TranspositionsWrapper::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 295 · function

```
EIGEN_DEVICE_FUNC const IndicesType & Eigen::TranspositionsWrapper::indices() const
```

Границы Ctags · строки 295–295

```
295 Возвращает m_indices
```

<a id="sym-1791505"></a>

## Eigen::TranspositionsWrapper::indices

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 299 · function

```
EIGEN_DEVICE_FUNC IndicesType & Eigen::TranspositionsWrapper::indices()
```

Границы Ctags · строки 299–299

```
299 Возвращает m_indices
```

<a id="sym-1791506"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 313 · function

```
EIGEN_DEVICE_FUNC const Product<MatrixDerived,TranspositionsDerived,AliasFreeProduct> Eigen::operator *(const MatrixBase<MatrixDerived> & matrix,const TranspositionsBase<TranspositionsDerived> & transpositions)
```

AST · строки 313–318

```
316 Возвращает Product<MatrixDerived, TranspositionsDerived, AliasFreeProduct> (matrix.derived(), transpositions.derived())
```

<a id="sym-1791507"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 325 · function

```
EIGEN_DEVICE_FUNC const Product<TranspositionsDerived,MatrixDerived,AliasFreeProduct> Eigen::operator *(const TranspositionsBase<TranspositionsDerived> & transpositions,const MatrixBase<MatrixDerived> & matrix)
```

AST · строки 325–330

```
328 Возвращает Product<TranspositionsDerived, MatrixDerived, AliasFreeProduct> (transpositions.derived(), matrix.derived())
```

<a id="sym-1791508"></a>

## Eigen::Transpose::Transpose

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 350 · function

```
Eigen::Transpose::Transpose(const TranspositionType & t)
```

AST · строки 350–350

```
350 Инициализирует — : m_transpositions(t)
350 Пустое тело функции.
```

<a id="sym-1791509"></a>

## Eigen::Transpose::size

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 353 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Transpose::size() const
```

Возвращает результат m_transpositions.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 353–353

```
353 Возвращает m_transpositions.size()
```

<a id="sym-1791510"></a>

## Eigen::Transpose::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 355 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Transpose::rows() const
```

Возвращает результат m_transpositions.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–355

```
355 Возвращает m_transpositions.size()
```

<a id="sym-1791511"></a>

## Eigen::Transpose::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 357 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Transpose::cols() const
```

Возвращает результат m_transpositions.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 357–357

```
357 Возвращает m_transpositions.size()
```

<a id="sym-1791512"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 363 · function

```
const Product<OtherDerived,Transpose,AliasFreeProduct> Eigen::operator *(const MatrixBase<OtherDerived> & matrix,const Transpose & trt)
```

AST · строки 363–366

```
365 Возвращает Product<OtherDerived, Transpose, AliasFreeProduct>(matrix.derived(), trt)
```

<a id="sym-1791513"></a>

## Eigen::Transpose::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 372 · function

```
const Product<Transpose,OtherDerived,AliasFreeProduct> Eigen::Transpose::operator *(const MatrixBase<OtherDerived> & matrix) const
```

AST · строки 372–375

```
374 Возвращает Product<Transpose, OtherDerived, AliasFreeProduct>(*this, matrix.derived())
```

<a id="sym-1791514"></a>

## Eigen::Transpose::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Transpositions.h, строка 378 · function

```
EIGEN_DEVICE_FUNC const TranspositionType & Eigen::Transpose::nestedExpression() const
```

Границы Ctags · строки 378–378

```
378 Возвращает m_transpositions
```

<a id="sym-1791515"></a>

## Eigen::TriangularBase::TriangularBase

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 56 · function

```
EIGEN_DEVICE_FUNC Eigen::TriangularBase::TriangularBase()
```

AST · строки 56–56

```
56 Вызывает eigen_assert(!((int(Mode) & int(UnitDiag)) && (int(Mode) & int(ZeroDiag))))
```

<a id="sym-1791516"></a>

## Eigen::TriangularBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 59 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::TriangularBase::rows() const
```

Границы Ctags · строки 59–59

```
59 Возвращает derived().rows()
```

<a id="sym-1791517"></a>

## Eigen::TriangularBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 61 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::TriangularBase::cols() const
```

Границы Ctags · строки 61–61

```
61 Возвращает derived().cols()
```

<a id="sym-1791518"></a>

## Eigen::TriangularBase::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::TriangularBase::outerStride() const
```

AST · строки 63–63

```
63 Возвращает derived().outerStride()
```

<a id="sym-1791519"></a>

## Eigen::TriangularBase::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::TriangularBase::innerStride() const
```

AST · строки 65–65

```
65 Возвращает derived().innerStride()
```

<a id="sym-1791520"></a>

## Eigen::TriangularBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 69 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularBase::resize(Index rows,Index cols)
```

AST · строки 69–74

```
71 Вызывает EIGEN_UNUSED_VARIABLE(rows)
72 Вызывает EIGEN_UNUSED_VARIABLE(cols)
73 Вызывает eigen_assert(rows==this->rows() && cols==this->cols())
```

<a id="sym-1791521"></a>

## Eigen::TriangularBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 77 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TriangularBase::coeff(Index row,Index col) const
```

AST · строки 77–77

```
77 Возвращает derived().coeff(row,col)
```

<a id="sym-1791522"></a>

## Eigen::TriangularBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 79 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::TriangularBase::coeffRef(Index row,Index col)
```

Границы Ctags · строки 79–79

```
79 Возвращает derived().coeffRef(row,col)
```

<a id="sym-1791523"></a>

## Eigen::TriangularBase::copyCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TriangularBase::copyCoeff(Index row,Index col,Other & other)
```

AST · строки 85–88

```
87 Записывает в derived().coeffRef(row, col) значение other.coeff(row, col)
```

<a id="sym-1791524"></a>

## Eigen::TriangularBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 91 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TriangularBase::operator ()(Index row,Index col) const
```

AST · строки 91–95

```
93 Вызывает check_coordinates(row, col)
94 Возвращает coeff(row,col)
```

<a id="sym-1791525"></a>

## Eigen::TriangularBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 97 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::TriangularBase::operator ()(Index row,Index col)
```

Границы Ctags · строки 97–101

```
99 Вызывает check_coordinates(row, col)
100 Возвращает coeffRef(row,col)
```

<a id="sym-1791526"></a>

## Eigen::TriangularBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 105 · function

```
EIGEN_DEVICE_FUNC const Derived & Eigen::TriangularBase::derived() const
```

Границы Ctags · строки 105–105

```
105 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1791527"></a>

## Eigen::TriangularBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 107 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::TriangularBase::derived()
```

Границы Ctags · строки 107–107

```
107 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1791528"></a>

## Eigen::TriangularBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 112 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::TriangularBase::evalTo(MatrixBase<DenseDerived> & other) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791579)

<a id="sym-1791529"></a>

## Eigen::TriangularBase::evalToLazy

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 115 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::TriangularBase::evalToLazy(MatrixBase<DenseDerived> & other) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791597)

<a id="sym-1791530"></a>

## Eigen::TriangularBase::toDenseMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 118 · function

```
EIGEN_DEVICE_FUNC DenseMatrixType Eigen::TriangularBase::toDenseMatrix() const
```

AST · строки 118–123

```
120 Объявляет — DenseMatrixType res(rows(), cols());
121 Вызывает evalToLazy(res)
122 Возвращает res
```

<a id="sym-1791531"></a>

## Eigen::TriangularBase::check_coordinates

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 127 · function

```
void Eigen::TriangularBase::check_coordinates(Index row,Index col) const
```

AST · строки 127–138

```
129 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(row)
130 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(col)
131 Вызывает eigen_assert(col>=0 && col<cols() && row>=0 && row<rows())
132 Объявляет — const int mode = int(Mode) & ~SelfAdjoint;
133 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(mode)
134 Вызывает eigen_assert((mode==Upper && col>=row) || (mode==Lower && col<=row) || ((mode==StrictlyUpper || mode==UnitUpper) && col>row) || ((mode==StrictlyLower || mode==UnitLower) && col<row))
```

<a id="sym-1791532"></a>

## Eigen::TriangularBase::check_coordinates_internal

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 141 · function

```
void Eigen::TriangularBase::check_coordinates_internal(Index row,Index col) const
```

Передаёт управление check_coordinates с аргументами row, col. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает check_coordinates(row, col)
```

<a id="sym-1791533"></a>

## Eigen::TriangularBase::check_coordinates_internal

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 146 · function

```
void Eigen::TriangularBase::check_coordinates_internal(Index,Index) const
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1791534"></a>

## Eigen::TriangularView::TriangularView

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 219 · function

```
EIGEN_DEVICE_FUNC Eigen::TriangularView::TriangularView(MatrixType & matrix)
```

AST · строки 219–220

```
219 Инициализирует — : m_matrix(matrix)
220 Пустое тело функции.
```

<a id="sym-1791535"></a>

## Eigen::TriangularView::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 222 · function

```
Eigen::TriangularView::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(TriangularView)
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 222–226

```
226 Возвращает m_matrix.rows()
```

<a id="sym-1791536"></a>

## Eigen::TriangularView::cols

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 229 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::TriangularView::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–229

```
229 Возвращает m_matrix.cols()
```

<a id="sym-1791537"></a>

## Eigen::TriangularView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 233 · function

```
EIGEN_DEVICE_FUNC const NestedExpression & Eigen::TriangularView::nestedExpression() const
```

Границы Ctags · строки 233–233

```
233 Возвращает m_matrix
```

<a id="sym-1791538"></a>

## Eigen::TriangularView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 237 · function

```
EIGEN_DEVICE_FUNC NestedExpression & Eigen::TriangularView::nestedExpression()
```

Границы Ctags · строки 237–237

```
237 Возвращает m_matrix
```

<a id="sym-1791539"></a>

## Eigen::TriangularView::conjugate

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 242 · function

```
EIGEN_DEVICE_FUNC const ConjugateReturnType Eigen::TriangularView::conjugate() const
```

AST · строки 242–243

```
243 Возвращает ConjugateReturnType(m_matrix.conjugate())
```

<a id="sym-1791540"></a>

## Eigen::TriangularView::conjugateIf

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 251 · function

```
EIGEN_DEVICE_FUNC typename internal::conditional<Cond,ConjugateReturnType,ConstTriangularView>::type Eigen::TriangularView::conjugateIf() const
```

AST · строки 251–255

```
253 Операция — typedef typename internal::conditional<Cond,ConjugateReturnType,ConstTriangularView>::type ReturnType;
254 Возвращает ReturnType(m_matrix.template conjugateIf<Cond>())
```

<a id="sym-1791541"></a>

## Eigen::TriangularView::adjoint

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 260 · function

```
EIGEN_DEVICE_FUNC const AdjointReturnType Eigen::TriangularView::adjoint() const
```

AST · строки 260–261

```
261 Возвращает AdjointReturnType(m_matrix.adjoint())
```

<a id="sym-1791542"></a>

## Eigen::TriangularView::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 266 · function

```
EIGEN_DEVICE_FUNC TransposeReturnType Eigen::TriangularView::transpose()
```

AST с фрагментами · строки 266–271

```
268 Вызывает EIGEN_STATIC_ASSERT_LVALUE(MatrixType)
269 Объявляет — typename MatrixType::TransposeReturnType tmp(m_matrix);
270 Возвращает TransposeReturnType(tmp)
```

<a id="sym-1791543"></a>

## Eigen::TriangularView::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 276 · function

```
EIGEN_DEVICE_FUNC const ConstTransposeReturnType Eigen::TriangularView::transpose() const
```

AST · строки 276–279

```
278 Возвращает ConstTransposeReturnType(m_matrix.transpose())
```

<a id="sym-1791544"></a>

## Eigen::TriangularView::solve

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 284 · function

```
EIGEN_DEVICE_FUNC const Solve<TriangularView,Other> Eigen::TriangularView::solve(const MatrixBase<Other> & other) const
```

AST · строки 284–285

```
285 Возвращает Solve<TriangularView, Other>(*this, other.derived())
```

<a id="sym-1791545"></a>

## Eigen::TriangularView::solve

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 292 · function

```
EIGEN_DEVICE_FUNC const internal::triangular_solve_retval<Side,TriangularView,Other> Eigen::TriangularView::solve(const MatrixBase<Other> & other) const
```

AST · строки 292–293

```
293 Возвращает Base::template solve<Side>(other)
```

<a id="sym-1791546"></a>

## Eigen::TriangularView::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 303 · function

```
EIGEN_DEVICE_FUNC SelfAdjointView<MatrixTypeNestedNonRef,Mode> Eigen::TriangularView::selfadjointView()
```

AST · строки 303–307

```
305 Вызывает EIGEN_STATIC_ASSERT((Mode&(UnitDiag|ZeroDiag))==0,PROGRAMMING_ERROR)
306 Возвращает SelfAdjointView<MatrixTypeNestedNonRef,Mode>(m_matrix)
```

<a id="sym-1791547"></a>

## Eigen::TriangularView::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 311 · function

```
EIGEN_DEVICE_FUNC const SelfAdjointView<MatrixTypeNestedNonRef,Mode> Eigen::TriangularView::selfadjointView() const
```

AST · строки 311–315

```
313 Вызывает EIGEN_STATIC_ASSERT((Mode&(UnitDiag|ZeroDiag))==0,PROGRAMMING_ERROR)
314 Возвращает SelfAdjointView<MatrixTypeNestedNonRef,Mode>(m_matrix)
```

<a id="sym-1791548"></a>

## Eigen::TriangularView::determinant

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 321 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TriangularView::determinant() const
```

AST · строки 321–329

```
323 Если (Mode & UnitDiag)
324   Возвращает 1
325 Иначе
325   Если (Mode & ZeroDiag)
326     Возвращает 0
327   Иначе
328     Возвращает m_matrix.diagonal().prod()
```

<a id="sym-1791549"></a>

## Eigen::TriangularViewImpl::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 372 · function

```
EIGEN_DEVICE_FUNC Index Eigen::TriangularViewImpl::outerStride() const
```

AST · строки 372–372

```
372 Возвращает derived().nestedExpression().outerStride()
```

<a id="sym-1791550"></a>

## Eigen::TriangularViewImpl::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 376 · function

```
EIGEN_DEVICE_FUNC Index Eigen::TriangularViewImpl::innerStride() const
```

AST · строки 376–376

```
376 Возвращает derived().nestedExpression().innerStride()
```

<a id="sym-1791551"></a>

## Eigen::TriangularViewImpl::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 381 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator +=(const DenseBase<Other> & other)
```

Границы Ctags · строки 381–384

```
382 Вызывает internal::call_assignment_no_alias(derived(), other.derived(), internal::add_assign_op<Scalar,typename Other::Scalar>())
383 Возвращает derived()
```

<a id="sym-1791552"></a>

## Eigen::TriangularViewImpl::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 388 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator -=(const DenseBase<Other> & other)
```

Границы Ctags · строки 388–391

```
389 Вызывает internal::call_assignment_no_alias(derived(), other.derived(), internal::sub_assign_op<Scalar,typename Other::Scalar>())
390 Возвращает derived()
```

<a id="sym-1791553"></a>

## Eigen::TriangularViewImpl::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 395 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator *=(const typename internal::traits<MatrixType>::Scalar & other)
```

Границы Ctags · строки 395–395

```
395 Возвращает *this = derived().nestedExpression() * other
```

<a id="sym-1791554"></a>

## Eigen::TriangularViewImpl::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 398 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator /=(const typename internal::traits<MatrixType>::Scalar & other)
```

Границы Ctags · строки 398–398

```
398 Возвращает *this = derived().nestedExpression() / other
```

<a id="sym-1791555"></a>

## Eigen::TriangularViewImpl::fill

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 402 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::fill(const Scalar & value)
```

Передаёт управление setConstant с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 402–402

```
402 Вызывает setConstant(value)
```

<a id="sym-1791556"></a>

## Eigen::TriangularViewImpl::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 405 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::setConstant(const Scalar & value)
```

Границы Ctags · строки 405–406

```
406 Возвращает *this = MatrixType::Constant(derived().rows(), derived().cols(), value)
```

<a id="sym-1791557"></a>

## Eigen::TriangularViewImpl::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 409 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::setZero()
```

Границы Ctags · строки 409–409

```
409 Возвращает setConstant(Scalar(0))
```

<a id="sym-1791558"></a>

## Eigen::TriangularViewImpl::setOnes

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 412 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::setOnes()
```

Границы Ctags · строки 412–412

```
412 Возвращает setConstant(Scalar(1))
```

<a id="sym-1791559"></a>

## Eigen::TriangularViewImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 418 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TriangularViewImpl::coeff(Index row,Index col) const
```

AST · строки 418–422

```
420 Вызывает Base::check_coordinates_internal(row, col)
421 Возвращает derived().nestedExpression().coeff(row, col)
```

<a id="sym-1791560"></a>

## Eigen::TriangularViewImpl::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 428 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::TriangularViewImpl::coeffRef(Index row,Index col)
```

Границы Ctags · строки 428–433

```
430 Вызывает EIGEN_STATIC_ASSERT_LVALUE(TriangularViewType)
431 Вызывает Base::check_coordinates_internal(row, col)
432 Возвращает derived().nestedExpression().coeffRef(row, col)
```

<a id="sym-1791561"></a>

## Eigen::TriangularViewImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 438 · prototype

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator =(const TriangularBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791562"></a>

## Eigen::TriangularViewImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 443 · prototype

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator =(const MatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791563"></a>

## Eigen::TriangularViewImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 447 · function

```
EIGEN_DEVICE_FUNC TriangularViewType & Eigen::TriangularViewImpl::operator =(const TriangularViewImpl & other)
```

Границы Ctags · строки 447–448

```
448 Возвращает *this = other.derived().nestedExpression()
```

<a id="sym-1791564"></a>

## Eigen::TriangularViewImpl::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 453 · prototype

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::lazyAssign(const TriangularBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791565"></a>

## Eigen::TriangularViewImpl::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 458 · prototype

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::lazyAssign(const MatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791566"></a>

## Eigen::TriangularViewImpl::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 465 · function

```
EIGEN_DEVICE_FUNC const Product<TriangularViewType,OtherDerived> Eigen::TriangularViewImpl::operator *(const MatrixBase<OtherDerived> & rhs) const
```

AST · строки 465–468

```
467 Возвращает Product<TriangularViewType,OtherDerived>(derived(), rhs.derived())
```

<a id="sym-1791567"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 474 · function

```
EIGEN_DEVICE_FUNC const Product<OtherDerived,TriangularViewType> Eigen::operator *(const MatrixBase<OtherDerived> & lhs,const TriangularViewImpl & rhs)
```

AST · строки 474–477

```
476 Возвращает Product<OtherDerived,TriangularViewType>(lhs.derived(),rhs.derived())
```

<a id="sym-1791568"></a>

## Eigen::TriangularViewImpl::solve

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 504 · prototype

```
const internal::triangular_solve_retval<Side,TriangularViewType,Other> Eigen::TriangularViewImpl::solve(const MatrixBase<Other> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791569"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 517 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::solveInPlace(const MatrixBase<OtherDerived> & other) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791570)

<a id="sym-1791570"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 521 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::solveInPlace(const MatrixBase<OtherDerived> & other) const
```

AST · строки 521–522

```
522 Возвращает solveInPlace<OnTheLeft>(other)
```

<a id="sym-1791571"></a>

## Eigen::TriangularViewImpl::swap

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 528 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::swap(TriangularBase<OtherDerived> & other)
```

AST · строки 528–535

```
533 Вызывает EIGEN_STATIC_ASSERT_LVALUE(OtherDerived)
534 Вызывает call_assignment(derived(), other.const_cast_derived(), internal::swap_assign_op<Scalar>())
```

<a id="sym-1791572"></a>

## Eigen::TriangularViewImpl::swap

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 541 · function

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::swap(MatrixBase<OtherDerived> const & other)
```

AST · строки 541–545

```
543 Вызывает EIGEN_STATIC_ASSERT_LVALUE(OtherDerived)
544 Вызывает call_assignment(derived(), other.const_cast_derived(), internal::swap_assign_op<Scalar>())
```

<a id="sym-1791573"></a>

## Eigen::TriangularViewImpl::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 549 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TriangularViewImpl::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 549–553

```
550 Если (!internal::is_same_dense(dst,rhs))
551   Записывает в dst значение rhs
552 Вызывает this->solveInPlace(dst)
```

<a id="sym-1791574"></a>

## Eigen::TriangularViewImpl::_assignProduct

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 557 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE TriangularViewType & Eigen::TriangularViewImpl::_assignProduct(const ProductType & prod,const Scalar & alpha,bool beta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791575"></a>

## Eigen::TriangularViewImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 573 · function

```
EIGEN_DEVICE_FUNC TriangularView<MatrixType,Mode> & Eigen::TriangularViewImpl::operator =(const MatrixBase<OtherDerived> & other)
```

AST · строки 573–577

```
575 Вызывает internal::call_assignment_no_alias(derived(), other.derived(), internal::assign_op<Scalar,typename OtherDerived::Scalar>())
576 Возвращает derived()
```

<a id="sym-1791576"></a>

## Eigen::TriangularViewImpl::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 582 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::lazyAssign(const MatrixBase<OtherDerived> & other)
```

AST · строки 582–585

```
584 Вызывает internal::call_assignment_no_alias(derived(), other.template triangularView<Mode>())
```

<a id="sym-1791577"></a>

## Eigen::TriangularViewImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 592 · function

```
EIGEN_DEVICE_FUNC TriangularView<MatrixType,Mode> & Eigen::TriangularViewImpl::operator =(const TriangularBase<OtherDerived> & other)
```

AST · строки 592–597

```
594 Вызывает eigen_assert(Mode == int(OtherDerived::Mode))
595 Вызывает internal::call_assignment(derived(), other.derived())
596 Возвращает derived()
```

<a id="sym-1791578"></a>

## Eigen::TriangularViewImpl::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 601 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularViewImpl::lazyAssign(const TriangularBase<OtherDerived> & other)
```

AST · строки 601–605

```
603 Вызывает eigen_assert(Mode == int(OtherDerived::Mode))
604 Вызывает internal::call_assignment_no_alias(derived(), other.derived())
```

<a id="sym-1791579"></a>

## Eigen::TriangularBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 616 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularBase::evalTo(MatrixBase<DenseDerived> & other) const
```

AST · строки 616–619

```
618 Вызывает evalToLazy(other.derived())
```

<a id="sym-1791580"></a>

## Eigen::MatrixBase::triangularView

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 644 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::TriangularViewReturnType::Type Eigen::MatrixBase::triangularView()
```

AST с фрагментами · строки 644–647

```
646 Возвращает typename TriangularViewReturnType<Mode>::Type(derived())
```

<a id="sym-1791581"></a>

## Eigen::MatrixBase::triangularView

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 654 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::ConstTriangularViewReturnType::Type Eigen::MatrixBase::triangularView() const
```

AST с фрагментами · строки 654–657

```
656 Возвращает typename ConstTriangularViewReturnType<Mode>::Type(derived())
```

<a id="sym-1791582"></a>

## Eigen::MatrixBase::isUpperTriangular

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 665 · function

```
bool Eigen::MatrixBase::isUpperTriangular(const RealScalar & prec) const
```

AST · строки 665–682

```
667 Объявляет — RealScalar maxAbsOnUpperPart = static_cast<RealScalar>(-1);
668 Цикл — for(Index j = 0; j < cols(); ++j)
670   Объявляет — Index maxi = numext::mini(j, rows()-1);
671   Цикл — for(Index i = 0; i <= maxi; ++i)
673     Объявляет — RealScalar absValue = numext::abs(coeff(i,j));
674     Если (absValue > maxAbsOnUpperPart)
674       Записывает в maxAbsOnUpperPart значение absValue
677 Объявляет — RealScalar threshold = maxAbsOnUpperPart * prec;
678 Цикл — for(Index j = 0; j < cols(); ++j)
679   Цикл — for(Index i = j+1; i < rows(); ++i)
680     Если (numext::abs(coeff(i, j)) > threshold)
680       Возвращает false
681 Возвращает true
```

<a id="sym-1791583"></a>

## Eigen::MatrixBase::isLowerTriangular

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 690 · function

```
bool Eigen::MatrixBase::isLowerTriangular(const RealScalar & prec) const
```

AST · строки 690–707

```
692 Объявляет — RealScalar maxAbsOnLowerPart = static_cast<RealScalar>(-1);
693 Цикл — for(Index j = 0; j < cols(); ++j)
694   Цикл — for(Index i = j; i < rows(); ++i)
696     Объявляет — RealScalar absValue = numext::abs(coeff(i,j));
697     Если (absValue > maxAbsOnLowerPart)
697       Записывает в maxAbsOnLowerPart значение absValue
699 Объявляет — RealScalar threshold = maxAbsOnLowerPart * prec;
700 Цикл — for(Index j = 1; j < cols(); ++j)
702   Объявляет — Index maxi = numext::mini(j, rows()-1);
703   Цикл — for(Index i = 0; i < maxi; ++i)
704     Если (numext::abs(coeff(i, j)) > threshold)
704       Возвращает false
706 Возвращает true
```

<a id="sym-1791584"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 736 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 736–736

```
736 Инициализирует — : Base(xpr.nestedExpression())
736 Пустое тело функции.
```

<a id="sym-1791585"></a>

## Eigen::internal::triangular_dense_assignment_kernel::triangular_dense_assignment_kernel

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 771 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::triangular_dense_assignment_kernel::triangular_dense_assignment_kernel(DstEvaluatorType & dst,const SrcEvaluatorType & src,const Functor & func,DstXprType & dstExpr)
```

Границы Ctags · строки 771–773

```
773 Пустое тело функции.
```

<a id="sym-1791586"></a>

## Eigen::internal::triangular_dense_assignment_kernel::assignCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 776 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_dense_assignment_kernel::assignCoeff(Index row,Index col)
```

AST · строки 776–780

```
778 Вызывает eigen_internal_assert(row!=col)
779 Вызывает Base::assignCoeff(row,col)
```

<a id="sym-1791587"></a>

## Eigen::internal::triangular_dense_assignment_kernel::assignDiagonalCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 785 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_dense_assignment_kernel::assignDiagonalCoeff(Index id)
```

AST · строки 785–790

```
787 Если (Mode==UnitDiag && SetOpposite)
787   Вызывает m_functor.assignCoeff(m_dst.coeffRef(id,id), Scalar(1))
788 Иначе
788   Если (Mode==ZeroDiag && SetOpposite)
788     Вызывает m_functor.assignCoeff(m_dst.coeffRef(id,id), Scalar(0))
789   Иначе
789     Если (Mode==0)
789       Вызывает Base::assignCoeff(id,id)
```

<a id="sym-1791588"></a>

## Eigen::internal::triangular_dense_assignment_kernel::assignOppositeCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 792 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_dense_assignment_kernel::assignOppositeCoeff(Index row,Index col)
```

AST · строки 792–797

```
794 Вызывает eigen_internal_assert(row!=col)
795 Если (SetOpposite)
796   Вызывает m_functor.assignCoeff(m_dst.coeffRef(row,col), Scalar(0))
```

<a id="sym-1791589"></a>

## Eigen::internal::call_triangular_assignment_loop

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 802 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_triangular_assignment_loop(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 802–826

```
804 Операция — typedef evaluator<DstXprType> DstEvaluatorType;
805 Операция — typedef evaluator<SrcXprType> SrcEvaluatorType;
807 Объявляет — SrcEvaluatorType srcEvaluator(src);
809 Объявляет — Index dstRows = src.rows();
810 Объявляет — Index dstCols = src.cols();
811 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
812   Вызывает dst.resize(dstRows, dstCols)
813 Объявляет — DstEvaluatorType dstEvaluator(dst);
815 Операция — typedef triangular_dense_assignment_kernel< Mode&(Lower|Upper),Mode&(UnitDiag|ZeroDiag|SelfAdjoint),SetOpposite, DstEvaluatorType,SrcEvaluatorType,Functor> Kernel;
817 Объявляет — Kernel kernel(dstEvaluator, srcEvaluator, func, dst.const_cast_derived());
819 Операция — enum { unroll = DstXprType::SizeAtCompileTime != Dynamic && SrcEvaluatorType::CoeffReadCost < HugeCost && DstXprType::SizeAtCompileTime * (int(DstEvaluatorType::CoeffReadCost) + int(SrcEvaluatorType::CoeffReadCost)) / 2 <= EIGEN_UNROLLING_LIMIT }
825 Вызывает triangular_assignment_loop<Kernel, Mode, unroll ? int(DstXprType::SizeAtCompileTime) : Dynamic, SetOpposite>::run(kernel)
```

<a id="sym-1791590"></a>

## Eigen::internal::call_triangular_assignment_loop

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 830 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::call_triangular_assignment_loop(DstXprType & dst,const SrcXprType & src)
```

AST · строки 830–833

```
832 Вызывает call_triangular_assignment_loop<Mode,SetOpposite>(dst, src, internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar>())
```

<a id="sym-1791591"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 843 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 843–848

```
845 Вызывает eigen_assert(int(DstXprType::Mode) == int(SrcXprType::Mode))
847 Вызывает call_triangular_assignment_loop<DstXprType::Mode, false>(dst, src, func)
```

<a id="sym-1791592"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 854 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 854–857

```
856 Вызывает call_triangular_assignment_loop<SrcXprType::Mode, (int(SrcXprType::Mode) & int(SelfAdjoint)) == 0>(dst, src, func)
```

<a id="sym-1791593"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 863 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 863–866

```
865 Вызывает call_triangular_assignment_loop<DstXprType::Mode, false>(dst, src, func)
```

<a id="sym-1791594"></a>

## Eigen::internal::triangular_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 885 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_assignment_loop::run(Kernel & kernel)
```

AST · строки 885–895

```
887 Вызывает triangular_assignment_loop<Kernel, Mode, UnrollCount-1, SetOpposite>::run(kernel)
889 Если (row==col)
890   Вызывает kernel.assignDiagonalCoeff(row)
891 Иначе
891   Если ( ((Mode&Lower) && row>col) || ((Mode&Upper) && row<col) )
892     Вызывает kernel.assignCoeff(row,col)
893   Иначе
893     Если (SetOpposite)
894       Вызывает kernel.assignOppositeCoeff(row,col)
```

<a id="sym-1791595"></a>

## Eigen::internal::triangular_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 903 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_assignment_loop::run(Kernel &)
```

AST · строки 903–903

```
903 Пустое тело функции.
```

<a id="sym-1791596"></a>

## Eigen::internal::triangular_assignment_loop::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 917 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::triangular_assignment_loop::run(Kernel & kernel)
```

AST · строки 917–942

```
919 Цикл — for(Index j = 0; j < kernel.cols(); ++j)
921   Объявляет — Index maxi = numext::mini(j, kernel.rows());
922   Объявляет — Index i = 0;
923   Если (((Mode&Lower) && SetOpposite) || (Mode&Upper))
925     Цикл — for(; i < maxi; ++i)
926       Если (Mode&Upper)
926         Вызывает kernel.assignCoeff(i, j)
927       Иначе
927         Вызывает kernel.assignOppositeCoeff(i, j)
929   Иначе
930     Записывает в i значение maxi
932   Если (i<kernel.rows())
933     Вызывает kernel.assignDiagonalCoeff(i++)
935   Если (((Mode&Upper) && SetOpposite) || (Mode&Lower))
937     Цикл — for(; i < kernel.rows(); ++i)
938       Если (Mode&Lower)
938         Вызывает kernel.assignCoeff(i, j)
939       Иначе
939         Вызывает kernel.assignOppositeCoeff(i, j)
```

<a id="sym-1791597"></a>

## Eigen::TriangularBase::evalToLazy

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 951 · function

```
EIGEN_DEVICE_FUNC void Eigen::TriangularBase::evalToLazy(MatrixBase<DenseDerived> & other) const
```

AST · строки 951–955

```
953 Вызывает other.derived().resize(this->rows(), this->cols())
954 Вызывает internal::call_triangular_assignment_loop<Derived::Mode, (int(Derived::Mode) & int(SelfAdjoint)) == 0 /* SetOpposite */>(other.derived(), derived().nestedExpression())
```

<a id="sym-1791598"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 964 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 964–972

```
966 Объявляет — Index dstRows = src.rows();
967 Объявляет — Index dstCols = src.cols();
968 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
969   Вызывает dst.resize(dstRows, dstCols)
971 Вызывает dst._assignProduct(src, Scalar(1), false)
```

<a id="sym-1791599"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 980 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::add_assign_op<Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 980–983

```
982 Вызывает dst._assignProduct(src, Scalar(1), true)
```

<a id="sym-1791600"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/TriangularMatrix.h, строка 991 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::sub_assign_op<Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 991–994

```
993 Вызывает dst._assignProduct(src, Scalar(-1), true)
```

<a id="sym-1791601"></a>

## Eigen::VectorBlock::VectorBlock

Source/ThirdParty/Eigen/Eigen/src/Core/VectorBlock.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::VectorBlock::VectorBlock(VectorType & vector,Index start,Index size)
```

AST · строки 75–81

```
76 Инициализирует — : Base(vector, IsColVector ? start : 0, IsColVector ? 0 : start, IsColVector ? size : 1, IsColVector ? 1 : size)
80 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(VectorBlock)
```

<a id="sym-1791602"></a>

## Eigen::VectorBlock::VectorBlock

Source/ThirdParty/Eigen/Eigen/src/Core/VectorBlock.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::VectorBlock::VectorBlock(VectorType & vector,Index start)
```

AST · строки 86–90

```
87 Инициализирует — : Base(vector, IsColVector ? start : 0, IsColVector ? 0 : start)
89 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(VectorBlock)
```

<a id="sym-1791603"></a>

## Eigen::PartialReduxExpr::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 62 · function

```
Eigen::PartialReduxExpr::EIGEN_DENSE_PUBLIC_INTERFACE(PartialReduxExpr)
```

Границы Ctags · строки 62–66

```
66 Пустое тело функции.
```

<a id="sym-1791604"></a>

## Eigen::PartialReduxExpr::rows

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::PartialReduxExpr::rows() const
```

Границы Ctags · строки 69–69

```
69 Возвращает (Direction==Vertical ? 1 : m_matrix.rows())
```

<a id="sym-1791605"></a>

## Eigen::PartialReduxExpr::cols

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::PartialReduxExpr::cols() const
```

Границы Ctags · строки 71–71

```
71 Возвращает (Direction==Horizontal ? 1 : m_matrix.cols())
```

<a id="sym-1791606"></a>

## Eigen::PartialReduxExpr::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 74 · function

```
EIGEN_DEVICE_FUNC typename MatrixType::Nested Eigen::PartialReduxExpr::nestedExpression() const
```

AST · строки 74–74

```
74 Возвращает m_matrix
```

<a id="sym-1791607"></a>

## Eigen::PartialReduxExpr::functor

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 77 · function

```
EIGEN_DEVICE_FUNC const MemberOp & Eigen::PartialReduxExpr::functor() const
```

Границы Ctags · строки 77–77

```
77 Возвращает m_functor
```

<a id="sym-1791608"></a>

## Eigen::internal::member_lpnorm::member_lpnorm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 125 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::member_lpnorm::member_lpnorm()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1791609"></a>

## Eigen::internal::member_lpnorm::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 127 · function

```
EIGEN_DEVICE_FUNC ResultType Eigen::internal::member_lpnorm::operator ()(const XprType & mat) const
```

AST · строки 127–128

```
128 Возвращает mat.template lpNorm<p>()
```

<a id="sym-1791610"></a>

## Eigen::internal::member_redux::member_redux

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 140 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::member_redux::member_redux(const BinaryOp func)
```

Границы Ctags · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1791611"></a>

## Eigen::internal::member_redux::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 142 · function

```
EIGEN_DEVICE_FUNC result_type Eigen::internal::member_redux::operator ()(const DenseBase<Derived> & mat) const
```

Возвращает результат mat.redux с аргументами m_functor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–143

```
143 Возвращает mat.redux(m_functor)
```

<a id="sym-1791612"></a>

## Eigen::internal::member_redux::binaryFunc

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 144 · function

```
const BinaryOp & Eigen::internal::member_redux::binaryFunc() const
```

Границы Ctags · строки 144–144

```
144 Возвращает m_functor
```

<a id="sym-1791613"></a>

## Eigen::VectorwiseOp::extendedTo

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 231 · function

```
EIGEN_DEVICE_FUNC typename ExtendedType<OtherDerived>::Type Eigen::VectorwiseOp::extendedTo(const DenseBase<OtherDerived> & other) const
```

AST с фрагментами · строки 231–241

```
233 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(isVertical, OtherDerived::MaxColsAtCompileTime==1), YOU_PASSED_A_ROW_VECTOR_BUT_A_COLUMN_VECTOR_WAS_EXPECTED)
235 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(isHorizontal, OtherDerived::MaxRowsAtCompileTime==1), YOU_PASSED_A_COLUMN_VECTOR_BUT_A_ROW_VECTOR_WAS_EXPECTED) return typename ExtendedType<OtherDerived>::Type (other.derived(), isVertical ? 1 :
239 Операция — m_matrix.rows(), isHorizontal ? 1 : m_matrix.cols()
```

<a id="sym-1791614"></a>

## Eigen::VectorwiseOp::extendedToOpposite

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 254 · function

```
EIGEN_DEVICE_FUNC typename OppositeExtendedType<OtherDerived>::Type Eigen::VectorwiseOp::extendedToOpposite(const DenseBase<OtherDerived> & other) const
```

AST с фрагментами · строки 254–264

```
256 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(isHorizontal, OtherDerived::MaxColsAtCompileTime==1), YOU_PASSED_A_ROW_VECTOR_BUT_A_COLUMN_VECTOR_WAS_EXPECTED)
258 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(isVertical, OtherDerived::MaxRowsAtCompileTime==1), YOU_PASSED_A_COLUMN_VECTOR_BUT_A_ROW_VECTOR_WAS_EXPECTED) return typename OppositeExtendedType<OtherDerived>::Type (other.derived(), isHorizontal ? 1 :
262 Операция — m_matrix.rows(), isVertical ? 1 : m_matrix.cols()
```

<a id="sym-1791615"></a>

## Eigen::VectorwiseOp::VectorwiseOp

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 268 · function

```
EIGEN_DEVICE_FUNC Eigen::VectorwiseOp::VectorwiseOp(ExpressionType & matrix)
```

AST · строки 268–268

```
268 Инициализирует — : m_matrix(matrix)
268 Пустое тело функции.
```

<a id="sym-1791616"></a>

## Eigen::VectorwiseOp::_expression

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 272 · function

```
EIGEN_DEVICE_FUNC const ExpressionType & Eigen::VectorwiseOp::_expression() const
```

Границы Ctags · строки 272–272

```
272 Возвращает m_matrix
```

<a id="sym-1791617"></a>

## Eigen::VectorwiseOp::begin

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 291 · function

```
iterator Eigen::VectorwiseOp::begin()
```

AST · строки 291–291

```
291 Возвращает iterator (m_matrix, 0)
```

<a id="sym-1791618"></a>

## Eigen::VectorwiseOp::begin

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 293 · function

```
const_iterator Eigen::VectorwiseOp::begin() const
```

Возвращает результат const_iterator с аргументами m_matrix, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает const_iterator(m_matrix, 0)
```

<a id="sym-1791619"></a>

## Eigen::VectorwiseOp::cbegin

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 295 · function

```
const_iterator Eigen::VectorwiseOp::cbegin() const
```

Возвращает результат const_iterator с аргументами m_matrix, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает const_iterator(m_matrix, 0)
```

<a id="sym-1791620"></a>

## Eigen::VectorwiseOp::rbegin

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 300 · function

```
reverse_iterator Eigen::VectorwiseOp::rbegin()
```

AST · строки 300–300

```
300 Возвращает reverse_iterator (m_matrix, m_matrix.template subVectors<DirectionType(Direction)>()-1)
```

<a id="sym-1791621"></a>

## Eigen::VectorwiseOp::rbegin

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 302 · function

```
const_reverse_iterator Eigen::VectorwiseOp::rbegin() const
```

AST · строки 302–302

```
302 Возвращает const_reverse_iterator (m_matrix, m_matrix.template subVectors<DirectionType(Direction)>()-1)
```

<a id="sym-1791622"></a>

## Eigen::VectorwiseOp::crbegin

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 304 · function

```
const_reverse_iterator Eigen::VectorwiseOp::crbegin() const
```

AST · строки 304–304

```
304 Возвращает const_reverse_iterator (m_matrix, m_matrix.template subVectors<DirectionType(Direction)>()-1)
```

<a id="sym-1791623"></a>

## Eigen::VectorwiseOp::end

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 309 · function

```
iterator Eigen::VectorwiseOp::end()
```

AST · строки 309–309

```
309 Возвращает iterator (m_matrix, m_matrix.template subVectors<DirectionType(Direction)>())
```

<a id="sym-1791624"></a>

## Eigen::VectorwiseOp::end

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 311 · function

```
const_iterator Eigen::VectorwiseOp::end() const
```

AST · строки 311–311

```
311 Возвращает const_iterator(m_matrix, m_matrix.template subVectors<DirectionType(Direction)>())
```

<a id="sym-1791625"></a>

## Eigen::VectorwiseOp::cend

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 313 · function

```
const_iterator Eigen::VectorwiseOp::cend() const
```

AST · строки 313–313

```
313 Возвращает const_iterator(m_matrix, m_matrix.template subVectors<DirectionType(Direction)>())
```

<a id="sym-1791626"></a>

## Eigen::VectorwiseOp::rend

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 318 · function

```
reverse_iterator Eigen::VectorwiseOp::rend()
```

AST · строки 318–318

```
318 Возвращает reverse_iterator (m_matrix, -1)
```

<a id="sym-1791627"></a>

## Eigen::VectorwiseOp::rend

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 320 · function

```
const_reverse_iterator Eigen::VectorwiseOp::rend() const
```

AST · строки 320–320

```
320 Возвращает const_reverse_iterator (m_matrix, -1)
```

<a id="sym-1791628"></a>

## Eigen::VectorwiseOp::crend

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 322 · function

```
const_reverse_iterator Eigen::VectorwiseOp::crend() const
```

AST · строки 322–322

```
322 Возвращает const_reverse_iterator (m_matrix, -1)
```

<a id="sym-1791629"></a>

## Eigen::VectorwiseOp::redux

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 337 · function

```
EIGEN_DEVICE_FUNC const typename ReduxReturnType<BinaryOp>::Type Eigen::VectorwiseOp::redux(const BinaryOp & func=BinaryOp ()) const
```

AST с фрагментами · строки 337–341

```
339 Вызывает eigen_assert(redux_length()>0 && "you are using an empty matrix")
340 Возвращает typename ReduxReturnType<BinaryOp>::Type(_expression(), internal::member_redux<BinaryOp,Scalar>(func))
```

<a id="sym-1791630"></a>

## Eigen::VectorwiseOp::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 376 · function

```
EIGEN_DEVICE_FUNC const MinCoeffReturnType Eigen::VectorwiseOp::minCoeff() const
```

AST · строки 376–380

```
378 Вызывает eigen_assert(redux_length()>0 && "you are using an empty matrix")
379 Возвращает MinCoeffReturnType(_expression())
```

<a id="sym-1791631"></a>

## Eigen::VectorwiseOp::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 395 · function

```
EIGEN_DEVICE_FUNC const MaxCoeffReturnType Eigen::VectorwiseOp::maxCoeff() const
```

AST · строки 395–399

```
397 Вызывает eigen_assert(redux_length()>0 && "you are using an empty matrix")
398 Возвращает MaxCoeffReturnType(_expression())
```

<a id="sym-1791632"></a>

## Eigen::VectorwiseOp::squaredNorm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 410 · function

```
EIGEN_DEVICE_FUNC const SquaredNormReturnType Eigen::VectorwiseOp::squaredNorm() const
```

AST · строки 410–411

```
411 Возвращает SquaredNormReturnType(m_matrix.cwiseAbs2())
```

<a id="sym-1791633"></a>

## Eigen::VectorwiseOp::norm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 422 · function

```
EIGEN_DEVICE_FUNC const NormReturnType Eigen::VectorwiseOp::norm() const
```

AST · строки 422–423

```
423 Возвращает NormReturnType(squaredNorm())
```

<a id="sym-1791634"></a>

## Eigen::VectorwiseOp::lpNorm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 435 · function

```
EIGEN_DEVICE_FUNC const typename LpNormReturnType<p>::Type Eigen::VectorwiseOp::lpNorm() const
```

AST с фрагментами · строки 435–436

```
436 Возвращает typename LpNormReturnType<p>::Type(_expression())
```

<a id="sym-1791635"></a>

## Eigen::VectorwiseOp::blueNorm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 446 · function

```
EIGEN_DEVICE_FUNC const BlueNormReturnType Eigen::VectorwiseOp::blueNorm() const
```

AST · строки 446–447

```
447 Возвращает BlueNormReturnType(_expression())
```

<a id="sym-1791636"></a>

## Eigen::VectorwiseOp::stableNorm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 457 · function

```
EIGEN_DEVICE_FUNC const StableNormReturnType Eigen::VectorwiseOp::stableNorm() const
```

AST · строки 457–458

```
458 Возвращает StableNormReturnType(_expression())
```

<a id="sym-1791637"></a>

## Eigen::VectorwiseOp::hypotNorm

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 468 · function

```
EIGEN_DEVICE_FUNC const HypotNormReturnType Eigen::VectorwiseOp::hypotNorm() const
```

AST · строки 468–469

```
469 Возвращает HypotNormReturnType(_expression())
```

<a id="sym-1791638"></a>

## Eigen::VectorwiseOp::sum

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 479 · function

```
EIGEN_DEVICE_FUNC const SumReturnType Eigen::VectorwiseOp::sum() const
```

AST · строки 479–480

```
480 Возвращает SumReturnType(_expression())
```

<a id="sym-1791639"></a>

## Eigen::VectorwiseOp::mean

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 487 · function

```
EIGEN_DEVICE_FUNC const MeanReturnType Eigen::VectorwiseOp::mean() const
```

AST · строки 487–488

```
488 Возвращает sum() / Scalar(Direction==Vertical?m_matrix.rows():m_matrix.cols())
```

<a id="sym-1791640"></a>

## Eigen::VectorwiseOp::all

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 496 · function

```
EIGEN_DEVICE_FUNC const AllReturnType Eigen::VectorwiseOp::all() const
```

AST · строки 496–497

```
497 Возвращает AllReturnType(_expression())
```

<a id="sym-1791641"></a>

## Eigen::VectorwiseOp::any

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 505 · function

```
EIGEN_DEVICE_FUNC const AnyReturnType Eigen::VectorwiseOp::any() const
```

AST · строки 505–506

```
506 Возвращает AnyReturnType(_expression())
```

<a id="sym-1791642"></a>

## Eigen::VectorwiseOp::count

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 518 · function

```
EIGEN_DEVICE_FUNC const CountReturnType Eigen::VectorwiseOp::count() const
```

AST · строки 518–519

```
519 Возвращает CountReturnType(_expression())
```

<a id="sym-1791643"></a>

## Eigen::VectorwiseOp::prod

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 529 · function

```
EIGEN_DEVICE_FUNC const ProdReturnType Eigen::VectorwiseOp::prod() const
```

AST · строки 529–530

```
530 Возвращает ProdReturnType(_expression())
```

<a id="sym-1791644"></a>

## Eigen::VectorwiseOp::reverse

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 541 · function

```
EIGEN_DEVICE_FUNC const ConstReverseReturnType Eigen::VectorwiseOp::reverse() const
```

AST · строки 541–542

```
542 Возвращает ConstReverseReturnType( _expression() )
```

<a id="sym-1791645"></a>

## Eigen::VectorwiseOp::reverse

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 549 · function

```
EIGEN_DEVICE_FUNC ReverseReturnType Eigen::VectorwiseOp::reverse()
```

AST · строки 549–550

```
550 Возвращает ReverseReturnType( _expression() )
```

<a id="sym-1791646"></a>

## Eigen::VectorwiseOp::replicate

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 554 · prototype

```
EIGEN_DEVICE_FUNC const ReplicateReturnType Eigen::VectorwiseOp::replicate(Index factor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791647"></a>

## Eigen::VectorwiseOp::replicate

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 568 · function

```
const Replicate<ExpressionType,isVertical * Factor+isHorizontal,isHorizontal * Factor+isVertical> EIGEN_DEVICE_FUNC Eigen::VectorwiseOp::replicate(Index factor=Factor) const
```

AST · строки 568–572

```
570 Возвращает Replicate<ExpressionType,(isVertical?Factor:1),(isHorizontal?Factor:1)> (_expression(),isVertical?factor:1,isHorizontal?factor:1)
```

<a id="sym-1791648"></a>

## Eigen::VectorwiseOp::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 579 · function

```
EIGEN_DEVICE_FUNC ExpressionType & Eigen::VectorwiseOp::operator =(const DenseBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 579–585

```
581 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
582 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
584 Возвращает m_matrix = extendedTo(other.derived())
```

<a id="sym-1791649"></a>

## Eigen::VectorwiseOp::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 590 · function

```
EIGEN_DEVICE_FUNC ExpressionType & Eigen::VectorwiseOp::operator +=(const DenseBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 590–595

```
592 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
593 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
594 Возвращает m_matrix += extendedTo(other.derived())
```

<a id="sym-1791650"></a>

## Eigen::VectorwiseOp::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 600 · function

```
EIGEN_DEVICE_FUNC ExpressionType & Eigen::VectorwiseOp::operator -=(const DenseBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 600–605

```
602 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
603 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
604 Возвращает m_matrix -= extendedTo(other.derived())
```

<a id="sym-1791651"></a>

## Eigen::VectorwiseOp::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 610 · function

```
EIGEN_DEVICE_FUNC ExpressionType & Eigen::VectorwiseOp::operator *=(const DenseBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 610–617

```
612 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
613 Вызывает EIGEN_STATIC_ASSERT_ARRAYXPR(ExpressionType)
614 Обновляет EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived) операцией m_matrix *= с extendedTo(other.derived())
616 Возвращает m_matrix
```

<a id="sym-1791652"></a>

## Eigen::VectorwiseOp::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 622 · function

```
EIGEN_DEVICE_FUNC ExpressionType & Eigen::VectorwiseOp::operator /=(const DenseBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 622–629

```
624 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
625 Вызывает EIGEN_STATIC_ASSERT_ARRAYXPR(ExpressionType)
626 Обновляет EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived) операцией m_matrix /= с extendedTo(other.derived())
628 Возвращает m_matrix
```

<a id="sym-1791653"></a>

## Eigen::VectorwiseOp::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 636 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC CwiseBinaryOp<internal::scalar_sum_op<Scalar,typename OtherDerived::Scalar>,const ExpressionTypeNestedCleaned,const typename ExtendedType<OtherDerived>::Type> Eigen::VectorwiseOp::operator +(const DenseBase<OtherDerived> & other) const
```

AST с фрагментами · строки 636–641

```
638 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
639 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
640 Возвращает m_matrix + extendedTo(other.derived())
```

<a id="sym-1791654"></a>

## Eigen::VectorwiseOp::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 649 · function

```
EIGEN_DEVICE_FUNC CwiseBinaryOp<internal::scalar_difference_op<Scalar,typename OtherDerived::Scalar>,const ExpressionTypeNestedCleaned,const typename ExtendedType<OtherDerived>::Type> Eigen::VectorwiseOp::operator -(const DenseBase<OtherDerived> & other) const
```

AST с фрагментами · строки 649–654

```
651 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
652 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
653 Возвращает m_matrix - extendedTo(other.derived())
```

<a id="sym-1791655"></a>

## Eigen::VectorwiseOp::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 663 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC CwiseBinaryOp<internal::scalar_product_op<Scalar>,const ExpressionTypeNestedCleaned,const typename ExtendedType<OtherDerived>::Type> EIGEN_DEVICE_FUNC Eigen::VectorwiseOp::operator *(const DenseBase<OtherDerived> & other) const
```

AST с фрагментами · строки 663–669

```
665 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
666 Вызывает EIGEN_STATIC_ASSERT_ARRAYXPR(ExpressionType)
667 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
668 Возвращает m_matrix * extendedTo(other.derived())
```

<a id="sym-1791656"></a>

## Eigen::VectorwiseOp::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 678 · function

```
EIGEN_DEVICE_FUNC CwiseBinaryOp<internal::scalar_quotient_op<Scalar>,const ExpressionTypeNestedCleaned,const typename ExtendedType<OtherDerived>::Type> Eigen::VectorwiseOp::operator /(const DenseBase<OtherDerived> & other) const
```

AST с фрагментами · строки 678–684

```
680 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
681 Вызывает EIGEN_STATIC_ASSERT_ARRAYXPR(ExpressionType)
682 Вызывает EIGEN_STATIC_ASSERT_SAME_XPR_KIND(ExpressionType, OtherDerived)
683 Возвращает m_matrix / extendedTo(other.derived())
```

<a id="sym-1791657"></a>

## Eigen::VectorwiseOp::normalized

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 694 · function

```
EIGEN_DEVICE_FUNC CwiseBinaryOp<internal::scalar_quotient_op<Scalar>,const ExpressionTypeNestedCleaned,const typename OppositeExtendedType<NormReturnType>::Type> Eigen::VectorwiseOp::normalized() const
```

AST · строки 694–694

```
694 Возвращает m_matrix.cwiseQuotient(extendedToOpposite(this->norm()))
```

<a id="sym-1791658"></a>

## Eigen::VectorwiseOp::normalize

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 700 · function

```
EIGEN_DEVICE_FUNC void Eigen::VectorwiseOp::normalize()
```

AST · строки 700–702

```
701 Записывает в m_matrix значение this->normalized()
```

<a id="sym-1791659"></a>

## Eigen::VectorwiseOp::reverseInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 704 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::VectorwiseOp::reverseInPlace()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791227)

<a id="sym-1791660"></a>

## Eigen::VectorwiseOp::homogeneous

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 710 · prototype

```
EIGEN_DEVICE_FUNC HomogeneousReturnType Eigen::VectorwiseOp::homogeneous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791661"></a>

## Eigen::VectorwiseOp::cross

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 715 · prototype

```
EIGEN_DEVICE_FUNC const CrossReturnType Eigen::VectorwiseOp::cross(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791662"></a>

## Eigen::VectorwiseOp::hnormalized

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 740 · prototype

```
EIGEN_DEVICE_FUNC const HNormalizedReturnType Eigen::VectorwiseOp::hnormalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1791663"></a>

## Eigen::VectorwiseOp::redux_length

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 747 · function

```
Index Eigen::VectorwiseOp::redux_length() const
```

AST · строки 747–750

```
749 Возвращает Direction==Vertical ? m_matrix.rows() : m_matrix.cols()
```

<a id="sym-1791664"></a>

## Eigen::DenseBase::colwise

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 763 · function

```
EIGEN_DEVICE_FUNC typename DenseBase<Derived>::ColwiseReturnType Eigen::DenseBase::colwise()
```

AST · строки 763–766

```
765 Возвращает ColwiseReturnType(derived())
```

<a id="sym-1791665"></a>

## Eigen::DenseBase::rowwise

Source/ThirdParty/Eigen/Eigen/src/Core/VectorwiseOp.h, строка 777 · function

```
EIGEN_DEVICE_FUNC typename DenseBase<Derived>::RowwiseReturnType Eigen::DenseBase::rowwise()
```

AST · строки 777–780

```
779 Возвращает RowwiseReturnType(derived())
```

<a id="sym-1791666"></a>

## Eigen::internal::visitor_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 26 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::visitor_impl::run(const Derived & mat,Visitor & visitor)
```

AST · строки 26–30

```
28 Вызывает visitor_impl<Visitor, Derived, UnrollCount-1>::run(mat, visitor)
29 Вызывает visitor(mat.coeff(row, col), row, col)
```

<a id="sym-1791667"></a>

## Eigen::internal::visitor_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 37 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::visitor_impl::run(const Derived & mat,Visitor & visitor)
```

AST · строки 37–40

```
39 Возвращает visitor.init(mat.coeff(0, 0), 0, 0)
```

<a id="sym-1791668"></a>

## Eigen::internal::visitor_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 47 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::visitor_impl::run(const Derived &,Visitor &)
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1791669"></a>

## Eigen::internal::visitor_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 55 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::visitor_impl::run(const Derived & mat,Visitor & visitor)
```

AST · строки 55–63

```
57 Вызывает visitor.init(mat.coeff(0,0), 0, 0)
58 Цикл — for(Index i = 1; i < mat.rows(); ++i)
59   Вызывает visitor(mat.coeff(i, 0), i, 0)
60 Цикл — for(Index j = 1; j < mat.cols(); ++j)
61   Цикл — for(Index i = 0; i < mat.rows(); ++i)
62     Вызывает visitor(mat.coeff(i, j), i, j)
```

<a id="sym-1791670"></a>

## Eigen::internal::visitor_evaluator::visitor_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 72 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::visitor_evaluator::visitor_evaluator(const XprType & xpr)
```

AST · строки 72–72

```
72 Инициализирует — : m_evaluator(xpr), m_xpr(xpr)
72 Пустое тело функции.
```

<a id="sym-1791671"></a>

## Eigen::internal::visitor_evaluator::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 82 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::visitor_evaluator::rows() const
```

Возвращает результат m_xpr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает m_xpr.rows()
```

<a id="sym-1791672"></a>

## Eigen::internal::visitor_evaluator::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 83 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::visitor_evaluator::cols() const
```

Возвращает результат m_xpr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–83

```
83 Возвращает m_xpr.cols()
```

<a id="sym-1791673"></a>

## Eigen::internal::visitor_evaluator::size

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 84 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::visitor_evaluator::size() const
```

Возвращает результат m_xpr.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–84

```
84 Возвращает m_xpr.size()
```

<a id="sym-1791674"></a>

## Eigen::internal::visitor_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 86 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::internal::visitor_evaluator::coeff(Index row,Index col) const
```

Возвращает результат m_evaluator.coeff с аргументами row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–87

```
87 Возвращает m_evaluator.coeff(row, col)
```

<a id="sym-1791675"></a>

## Eigen::DenseBase::visit

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 117 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseBase::visit(Visitor & visitor) const
```

AST · строки 117–130

```
119 Если (size()==0)
120   Завершает вызов без значения
122 Операция — typedef typename internal::visitor_evaluator<Derived> ThisEvaluator;
123 Объявляет — ThisEvaluator thisEval(derived());
125 Операция — enum { unroll = SizeAtCompileTime != Dynamic && SizeAtCompileTime * int(ThisEvaluator::CoeffReadCost) + (SizeAtCompileTime-1) * int(internal::functor_traits<Visitor>::Cost) <= EIGEN_UNROLLING_LIMIT }
129 Возвращает internal::visitor_impl<Visitor, ThisEvaluator, unroll ? int(SizeAtCompileTime) : Dynamic>::run(thisEval, visitor)
```

<a id="sym-1791676"></a>

## Eigen::internal::coeff_visitor::coeff_visitor

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 142 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::coeff_visitor::coeff_visitor()
```

AST · строки 142–142

```
142 Инициализирует — : row(-1), col(-1), res(0)
142 Пустое тело функции.
```

<a id="sym-1791677"></a>

## Eigen::internal::coeff_visitor::init

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 147 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::coeff_visitor::init(const Scalar & value,Index i,Index j)
```

AST · строки 147–152

```
149 Записывает в res значение value
150 Записывает в row значение i
151 Записывает в col значение j
```

<a id="sym-1791678"></a>

## Eigen::internal::min_coeff_visitor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 165 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::min_coeff_visitor::operator () (const Scalar & value,Index i,Index j)
```

AST · строки 165–173

```
167 Если (value < this->res)
169   Записывает в this->res значение value
170   Записывает в this->row значение i
171   Записывает в this->col значение j
```

<a id="sym-1791679"></a>

## Eigen::internal::min_coeff_visitor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 181 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::min_coeff_visitor::operator () (const Scalar & value,Index i,Index j)
```

AST · строки 181–189

```
183 Если ((numext::isnan)(this->res) || (!(numext::isnan)(value) && value < this->res))
185   Записывает в this->res значение value
186   Записывает в this->row значение i
187   Записывает в this->col значение j
```

<a id="sym-1791680"></a>

## Eigen::internal::min_coeff_visitor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 197 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::min_coeff_visitor::operator () (const Scalar & value,Index i,Index j)
```

AST · строки 197–205

```
199 Если ((numext::isnan)(value) || value < this->res)
201   Записывает в this->res значение value
202   Записывает в this->row значение i
203   Записывает в this->col значение j
```

<a id="sym-1791681"></a>

## Eigen::internal::max_coeff_visitor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 225 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::max_coeff_visitor::operator () (const Scalar & value,Index i,Index j)
```

AST · строки 225–233

```
227 Если (value > this->res)
229   Записывает в this->res значение value
230   Записывает в this->row значение i
231   Записывает в this->col значение j
```

<a id="sym-1791682"></a>

## Eigen::internal::max_coeff_visitor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 241 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::max_coeff_visitor::operator () (const Scalar & value,Index i,Index j)
```

AST · строки 241–249

```
243 Если ((numext::isnan)(this->res) || (!(numext::isnan)(value) && value > this->res))
245   Записывает в this->res значение value
246   Записывает в this->row значение i
247   Записывает в this->col значение j
```

<a id="sym-1791683"></a>

## Eigen::internal::max_coeff_visitor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 257 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::max_coeff_visitor::operator () (const Scalar & value,Index i,Index j)
```

AST · строки 257–265

```
259 Если ((numext::isnan)(value) || value > this->res)
261   Записывает в this->res значение value
262   Записывает в this->row значение i
263   Записывает в this->col значение j
```

<a id="sym-1791684"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 292 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff(IndexType * rowId,IndexType * colId) const
```

AST · строки 292–301

```
294 Вызывает eigen_assert(this->rows()>0 && this->cols()>0 && "you are using an empty matrix")
296 Объявляет — internal::min_coeff_visitor<Derived, NaNPropagation> minVisitor;
297 Вызывает this->visit(minVisitor)
298 Записывает в *rowId значение minVisitor.row
299 Если (colId)
299   Записывает в *colId значение minVisitor.col
300 Возвращает minVisitor.res
```

<a id="sym-1791685"></a>

## Eigen::DenseBase::minCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 317 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::minCoeff(IndexType * index) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_VISITOR_H
```

AST с фрагментами · строки 317–326

```
319 Вызывает eigen_assert(this->rows()>0 && this->cols()>0 && "you are using an empty matrix")
321 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
322 Объявляет — internal::min_coeff_visitor<Derived, NaNPropagation> minVisitor;
323 Вызывает this->visit(minVisitor)
324 Записывает в *index значение IndexType((RowsAtCompileTime==1) ? minVisitor.col : minVisitor.row)
325 Возвращает minVisitor.res
```

<a id="sym-1791686"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 343 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff(IndexType * rowPtr,IndexType * colPtr) const
```

AST · строки 343–352

```
345 Вызывает eigen_assert(this->rows()>0 && this->cols()>0 && "you are using an empty matrix")
347 Объявляет — internal::max_coeff_visitor<Derived, NaNPropagation> maxVisitor;
348 Вызывает this->visit(maxVisitor)
349 Записывает в *rowPtr значение maxVisitor.row
350 Если (colPtr)
350   Записывает в *colPtr значение maxVisitor.col
351 Возвращает maxVisitor.res
```

<a id="sym-1791687"></a>

## Eigen::DenseBase::maxCoeff

Source/ThirdParty/Eigen/Eigen/src/Core/Visitor.h, строка 368 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::DenseBase::maxCoeff(IndexType * index) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_VISITOR_H
```

AST с фрагментами · строки 368–377

```
370 Вызывает eigen_assert(this->rows()>0 && this->cols()>0 && "you are using an empty matrix")
372 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
373 Объявляет — internal::max_coeff_visitor<Derived, NaNPropagation> maxVisitor;
374 Вызывает this->visit(maxVisitor)
375 Записывает в *index значение (RowsAtCompileTime==1) ? maxVisitor.col : maxVisitor.row
376 Возвращает maxVisitor.res
```

<a id="sym-1791688"></a>

## Eigen::internal::Packet4cf::Packet4cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 20 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet4cf::Packet4cf()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1791689"></a>

## Eigen::internal::Packet4cf::Packet4cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 21 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet4cf::Packet4cf(const __m256 & a)
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1791690"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 64 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::padd(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 64–64

```
64 Возвращает Packet4cf(_mm256_add_ps(a.v,b.v))
```

<a id="sym-1791691"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 65 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::psub(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 65–65

```
65 Возвращает Packet4cf(_mm256_sub_ps(a.v,b.v))
```

<a id="sym-1791692"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 66 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pnegate(const Packet4cf & a)
```

AST · строки 66–69

```
68 Возвращает Packet4cf(pnegate(a.v))
```

<a id="sym-1791693"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 70 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pconj(const Packet4cf & a)
```

AST · строки 70–74

```
72 Объявляет — const __m256 mask = _mm256_castsi256_ps(_mm256_setr_epi32(0x00000000,0x80000000,0x00000000,0x80000000,0x00000000,0x80000000,0x00000000,0x80000000));
73 Возвращает Packet4cf(_mm256_xor_ps(a.v,mask))
```

<a id="sym-1791694"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 76 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pmul(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 76–82

```
78 Объявляет — __m256 tmp1 = _mm256_mul_ps(_mm256_moveldup_ps(a.v), b.v);
79 Объявляет — __m256 tmp2 = _mm256_mul_ps(_mm256_movehdup_ps(a.v), _mm256_permute_ps(b.v, _MM_SHUFFLE(2,3,0,1)));
80 Объявляет — __m256 result = _mm256_addsub_ps(tmp1, tmp2);
81 Возвращает Packet4cf(result)
```

<a id="sym-1791695"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 85 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pcmp_eq(const Packet4cf & a,const Packet4cf & b)
```

AST · строки 85–88

```
86 Объявляет — __m256 eq = _mm256_cmp_ps(a.v, b.v, _CMP_EQ_OQ);
87 Возвращает Packet4cf(_mm256_and_ps(eq, _mm256_permute_ps(eq, 0xb1)))
```

<a id="sym-1791696"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 90 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::ptrue(const Packet4cf & a)
```

Границы Ctags · строки 90–90

```
90 Возвращает Packet4cf(ptrue(Packet8f(a.v)))
```

<a id="sym-1791697"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 91 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pand(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 91–91

```
91 Возвращает Packet4cf(_mm256_and_ps(a.v,b.v))
```

<a id="sym-1791698"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 92 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::por(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 92–92

```
92 Возвращает Packet4cf(_mm256_or_ps(a.v,b.v))
```

<a id="sym-1791699"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 93 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pxor(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 93–93

```
93 Возвращает Packet4cf(_mm256_xor_ps(a.v,b.v))
```

<a id="sym-1791700"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 94 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pandnot(const Packet4cf & a,const Packet4cf & b)
```

Границы Ctags · строки 94–94

```
94 Возвращает Packet4cf(_mm256_andnot_ps(b.v,a.v))
```

<a id="sym-1791701"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 96 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 96–96

```
96 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet4cf(pload<Packet8f>(&numext::real_ref(*from)));
```

<a id="sym-1791702"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 97 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 97–97

```
97 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet4cf(ploadu<Packet8f>(&numext::real_ref(*from)));
```

<a id="sym-1791703"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 100 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 100–103

```
102 Возвращает Packet4cf(_mm256_castpd_ps(_mm256_broadcast_sd((const double*)(const void*)&from)))
```

<a id="sym-1791704"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 105 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 105–111

```
108 Объявляет — Packet2cf a = ploaddup<Packet2cf>(from);
109 Объявляет — Packet2cf b = ploaddup<Packet2cf>(from+1);
110 Возвращает Packet4cf(_mm256_insertf128_ps(_mm256_castps128_ps256(a.v), b.v, 1))
```

<a id="sym-1791705"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 113 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet4cf & from)
```

AST · строки 113–113

```
113 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore(&numext::real_ref(*to), from.v);
```

<a id="sym-1791706"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 114 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet4cf & from)
```

AST · строки 114–114

```
114 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu(&numext::real_ref(*to), from.v);
```

<a id="sym-1791707"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 116 · function

```
EIGEN_DEVICE_FUNC Packet4cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags · строки 116–122

```
118 Возвращает Packet4cf(_mm256_set_ps(std::imag(from[3*stride]), std::real(from[3*stride]), std::imag(from[2*stride]), std::real(from[2*stride]), std::imag(from[1*stride]), std::real(from[1*stride]), std::imag(from[0*stride]), std::real(from[0*stride])))
```

<a id="sym-1791708"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 124 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet4cf & from,Index stride)
```

AST · строки 124–138

```
126 Объявляет — __m128 low = _mm256_extractf128_ps(from.v, 0);
127 Записывает в to[stride*0] значение std::complex<float>(_mm_cvtss_f32(_mm_shuffle_ps(low, low, 0)), _mm_cvtss_f32(_mm_shuffle_ps(low, low, 1)))
129 Записывает в to[stride*1] значение std::complex<float>(_mm_cvtss_f32(_mm_shuffle_ps(low, low, 2)), _mm_cvtss_f32(_mm_shuffle_ps(low, low, 3)))
132 Объявляет — __m128 high = _mm256_extractf128_ps(from.v, 1);
133 Записывает в to[stride*2] значение std::complex<float>(_mm_cvtss_f32(_mm_shuffle_ps(high, high, 0)), _mm_cvtss_f32(_mm_shuffle_ps(high, high, 1)))
135 Записывает в to[stride*3] значение std::complex<float>(_mm_cvtss_f32(_mm_shuffle_ps(high, high, 2)), _mm_cvtss_f32(_mm_shuffle_ps(high, high, 3)))
```

<a id="sym-1791709"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 140 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet4cf & a)
```

Границы Ctags · строки 140–143

```
142 Возвращает pfirst(Packet2cf(_mm256_castps256_ps128(a.v)))
```

<a id="sym-1791710"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 145 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::preverse(const Packet4cf & a)
```

AST · строки 145–156

```
146 Объявляет — __m128 low = _mm256_extractf128_ps(a.v, 0);
147 Объявляет — __m128 high = _mm256_extractf128_ps(a.v, 1);
148 Объявляет — __m128d lowd = _mm_castps_pd(low);
149 Объявляет — __m128d highd = _mm_castps_pd(high);
150 Записывает в low значение _mm_castpd_ps(_mm_shuffle_pd(lowd,lowd,0x1))
151 Записывает в high значение _mm_castpd_ps(_mm_shuffle_pd(highd,highd,0x1))
152 Объявляет — __m256 result = _mm256_setzero_ps();
153 Записывает в result значение _mm256_insertf128_ps(result, low, 1)
154 Записывает в result значение _mm256_insertf128_ps(result, high, 0)
155 Возвращает Packet4cf(result)
```

<a id="sym-1791711"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 158 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet4cf & a)
```

Границы Ctags · строки 158–162

```
160 Возвращает predux(padd(Packet2cf(_mm256_extractf128_ps(a.v,0)), Packet2cf(_mm256_extractf128_ps(a.v,1))))
```

<a id="sym-1791712"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 164 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet4cf & a)
```

Границы Ctags · строки 164–168

```
166 Возвращает predux_mul(pmul(Packet2cf(_mm256_extractf128_ps(a.v, 0)), Packet2cf(_mm256_extractf128_ps(a.v, 1))))
```

<a id="sym-1791713"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 170 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet4cf,Packet8f)
```

Границы Ctags · строки 170–179

```
174 Объявляет — Packet4cf num = pmul(a, pconj(b));
175 Объявляет — __m256 tmp = _mm256_mul_ps(b.v, b.v);
176 Объявляет — __m256 tmp2 = _mm256_shuffle_ps(tmp,tmp,0xB1);
177 Объявляет — __m256 denom = _mm256_add_ps(tmp, tmp2);
178 Возвращает Packet4cf(_mm256_div_ps(num.v, denom))
```

<a id="sym-1791714"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 181 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::pcplxflip(const Packet4cf & x)
```

AST · строки 181–184

```
183 Возвращает Packet4cf(_mm256_shuffle_ps(x.v, x.v, _MM_SHUFFLE(2, 3, 0 ,1)))
```

<a id="sym-1791715"></a>

## Eigen::internal::Packet2cd::Packet2cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 189 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cd::Packet2cd()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1791716"></a>

## Eigen::internal::Packet2cd::Packet2cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 190 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cd::Packet2cd(const __m256d & a)
```

Границы Ctags · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1791717"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 233 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::padd(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 233–233

```
233 Возвращает Packet2cd(_mm256_add_pd(a.v,b.v))
```

<a id="sym-1791718"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 234 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::psub(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 234–234

```
234 Возвращает Packet2cd(_mm256_sub_pd(a.v,b.v))
```

<a id="sym-1791719"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 235 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pnegate(const Packet2cd & a)
```

AST · строки 235–235

```
235 Возвращает Packet2cd(pnegate(a.v))
```

<a id="sym-1791720"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 236 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pconj(const Packet2cd & a)
```

AST · строки 236–240

```
238 Объявляет — const __m256d mask = _mm256_castsi256_pd(_mm256_set_epi32(0x80000000,0x0,0x0,0x0,0x80000000,0x0,0x0,0x0));
239 Возвращает Packet2cd(_mm256_xor_pd(a.v,mask))
```

<a id="sym-1791721"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 242 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pmul(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 242–250

```
244 Объявляет — __m256d tmp1 = _mm256_shuffle_pd(a.v,a.v,0x0);
245 Объявляет — __m256d even = _mm256_mul_pd(tmp1, b.v);
246 Объявляет — __m256d tmp2 = _mm256_shuffle_pd(a.v,a.v,0xF);
247 Объявляет — __m256d tmp3 = _mm256_shuffle_pd(b.v,b.v,0x5);
248 Объявляет — __m256d odd = _mm256_mul_pd(tmp2, tmp3);
249 Возвращает Packet2cd(_mm256_addsub_pd(even, odd))
```

<a id="sym-1791722"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 253 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pcmp_eq(const Packet2cd & a,const Packet2cd & b)
```

AST · строки 253–256

```
254 Объявляет — __m256d eq = _mm256_cmp_pd(a.v, b.v, _CMP_EQ_OQ);
255 Возвращает Packet2cd(pand(eq, _mm256_permute_pd(eq, 0x5)))
```

<a id="sym-1791723"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 258 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::ptrue(const Packet2cd & a)
```

Границы Ctags · строки 258–258

```
258 Возвращает Packet2cd(ptrue(Packet4d(a.v)))
```

<a id="sym-1791724"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 259 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pand(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 259–259

```
259 Возвращает Packet2cd(_mm256_and_pd(a.v,b.v))
```

<a id="sym-1791725"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 260 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::por(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 260–260

```
260 Возвращает Packet2cd(_mm256_or_pd(a.v,b.v))
```

<a id="sym-1791726"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 261 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pxor(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 261–261

```
261 Возвращает Packet2cd(_mm256_xor_pd(a.v,b.v))
```

<a id="sym-1791727"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 262 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pandnot(const Packet2cd & a,const Packet2cd & b)
```

Границы Ctags · строки 262–262

```
262 Возвращает Packet2cd(_mm256_andnot_pd(b.v,a.v))
```

<a id="sym-1791728"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 264 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 264–265

```
265 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet2cd(pload<Packet4d>((const double*)from));
```

<a id="sym-1791729"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 266 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 266–267

```
267 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet2cd(ploadu<Packet4d>((const double*)from));
```

<a id="sym-1791730"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 269 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 269–274

```
273 Возвращает Packet2cd(_mm256_broadcast_pd((const __m128d*)(const void*)&from))
```

<a id="sym-1791731"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 276 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 276–276

```
276 Возвращает pset1<Packet2cd>(*from)
```

<a id="sym-1791732"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 278 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet2cd & from)
```

AST · строки 278–278

```
278 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore((double*)to, from.v);
```

<a id="sym-1791733"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 279 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet2cd & from)
```

AST · строки 279–279

```
279 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu((double*)to, from.v);
```

<a id="sym-1791734"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 281 · function

```
EIGEN_DEVICE_FUNC Packet2cd Eigen::internal::pgather(const std::complex<double> * from,Index stride)
```

Границы Ctags · строки 281–285

```
283 Возвращает Packet2cd(_mm256_set_pd(std::imag(from[1*stride]), std::real(from[1*stride]), std::imag(from[0*stride]), std::real(from[0*stride])))
```

<a id="sym-1791735"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 287 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<double> * to,const Packet2cd & from,Index stride)
```

AST · строки 287–293

```
289 Объявляет — __m128d low = _mm256_extractf128_pd(from.v, 0);
290 Записывает в to[stride*0] значение std::complex<double>(_mm_cvtsd_f64(low), _mm_cvtsd_f64(_mm_shuffle_pd(low, low, 1)))
291 Объявляет — __m128d high = _mm256_extractf128_pd(from.v, 1);
292 Записывает в to[stride*1] значение std::complex<double>(_mm_cvtsd_f64(high), _mm_cvtsd_f64(_mm_shuffle_pd(high, high, 1)))
```

<a id="sym-1791736"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 295 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet2cd & a)
```

Границы Ctags с фрагментами · строки 295–301

```
297 Объявляет — __m128d low = _mm256_extractf128_pd(a.v, 0);
298 Объявляет — EIGEN_ALIGN16 double res[2];
299 Вызывает _mm_store_pd(res, low)
300 Возвращает std::complex<double>(res[0],res[1])
```

<a id="sym-1791737"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 303 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::preverse(const Packet2cd & a)
```

AST · строки 303–306

```
304 Объявляет — __m256d result = _mm256_permute2f128_pd(a.v, a.v, 1);
305 Возвращает Packet2cd(result)
```

<a id="sym-1791738"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 308 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet2cd & a)
```

Границы Ctags · строки 308–312

```
310 Возвращает predux(padd(Packet1cd(_mm256_extractf128_pd(a.v,0)), Packet1cd(_mm256_extractf128_pd(a.v,1))))
```

<a id="sym-1791739"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 314 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet2cd & a)
```

Границы Ctags · строки 314–318

```
316 Возвращает predux(pmul(Packet1cd(_mm256_extractf128_pd(a.v,0)), Packet1cd(_mm256_extractf128_pd(a.v,1))))
```

<a id="sym-1791740"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 320 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet2cd,Packet4d)
```

Границы Ctags · строки 320–328

```
324 Объявляет — Packet2cd num = pmul(a, pconj(b));
325 Объявляет — __m256d tmp = _mm256_mul_pd(b.v, b.v);
326 Объявляет — __m256d denom = _mm256_hadd_pd(tmp, tmp);
327 Возвращает Packet2cd(_mm256_div_pd(num.v, denom))
```

<a id="sym-1791741"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 330 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::pcplxflip(const Packet2cd & x)
```

AST · строки 330–333

```
332 Возвращает Packet2cd(_mm256_shuffle_pd(x.v, x.v, 0x5))
```

<a id="sym-1791742"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 336 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4cf,4> & kernel)
```

AST · строки 336–351

```
337 Объявляет — __m256d P0 = _mm256_castps_pd(kernel.packet[0].v);
338 Объявляет — __m256d P1 = _mm256_castps_pd(kernel.packet[1].v);
339 Объявляет — __m256d P2 = _mm256_castps_pd(kernel.packet[2].v);
340 Объявляет — __m256d P3 = _mm256_castps_pd(kernel.packet[3].v);
342 Объявляет — __m256d T0 = _mm256_shuffle_pd(P0, P1, 15);
343 Объявляет — __m256d T1 = _mm256_shuffle_pd(P0, P1, 0);
344 Объявляет — __m256d T2 = _mm256_shuffle_pd(P2, P3, 15);
345 Объявляет — __m256d T3 = _mm256_shuffle_pd(P2, P3, 0);
347 Записывает в kernel.packet[1].v значение _mm256_castpd_ps(_mm256_permute2f128_pd(T0, T2, 32))
348 Записывает в kernel.packet[3].v значение _mm256_castpd_ps(_mm256_permute2f128_pd(T0, T2, 49))
349 Записывает в kernel.packet[0].v значение _mm256_castpd_ps(_mm256_permute2f128_pd(T1, T3, 32))
350 Записывает в kernel.packet[2].v значение _mm256_castpd_ps(_mm256_permute2f128_pd(T1, T3, 49))
```

<a id="sym-1791743"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 354 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2cd,2> & kernel)
```

AST · строки 354–358

```
355 Объявляет — __m256d tmp = _mm256_permute2f128_pd(kernel.packet[0].v, kernel.packet[1].v, 0+(2<<4));
356 Записывает в kernel.packet[1].v значение _mm256_permute2f128_pd(kernel.packet[0].v, kernel.packet[1].v, 1+(3<<4))
357 Записывает в kernel.packet[0].v значение tmp
```

<a id="sym-1791744"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 360 · function

```
EIGEN_STRONG_INLINE Packet2cd Eigen::internal::psqrt(const Packet2cd & a)
```

Границы Ctags · строки 360–362

```
361 Возвращает psqrt_complex<Packet2cd>(a)
```

<a id="sym-1791745"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/Complex.h, строка 364 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::psqrt(const Packet4cf & a)
```

Границы Ctags · строки 364–366

```
365 Возвращает psqrt_complex<Packet4cf>(a)
```

<a id="sym-1791746"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 23 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::psin(const Packet8f & _x)
```

Возвращает результат psin_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–25

```
24 Возвращает psin_float(_x)
```

<a id="sym-1791747"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 29 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::pcos(const Packet8f & _x)
```

Возвращает результат pcos_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает pcos_float(_x)
```

<a id="sym-1791748"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 35 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::plog(const Packet8f & _x)
```

Возвращает результат plog_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает plog_float(_x)
```

<a id="sym-1791749"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 41 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4d Eigen::internal::plog(const Packet4d & _x)
```

Возвращает результат plog_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает plog_double(_x)
```

<a id="sym-1791750"></a>

## Eigen::internal::plog2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 47 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::plog2(const Packet8f & _x)
```

Возвращает результат plog2_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает plog2_float(_x)
```

<a id="sym-1791751"></a>

## Eigen::internal::plog2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 53 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4d Eigen::internal::plog2(const Packet4d & _x)
```

Возвращает результат plog2_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает plog2_double(_x)
```

<a id="sym-1791752"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 58 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::plog1p(const Packet8f & _x)
```

Возвращает результат generic_plog1p с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает generic_plog1p(_x)
```

<a id="sym-1791753"></a>

## Eigen::internal::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 63 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::pexpm1(const Packet8f & _x)
```

Возвращает результат generic_expm1 с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает generic_expm1(_x)
```

<a id="sym-1791754"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 72 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::pexp(const Packet8f & _x)
```

Возвращает результат pexp_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает pexp_float(_x)
```

<a id="sym-1791755"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 79 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::ptanh(const Packet8f & _x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает internal::generic_fast_tanh_float(_x)
```

<a id="sym-1791756"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 86 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4d Eigen::internal::pexp(const Packet4d & _x)
```

Возвращает результат pexp_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает pexp_double(_x)
```

<a id="sym-1791757"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 101 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::psqrt(const Packet8f & _x)
```

AST · строки 101–113

```
102 Объявляет — Packet8f minus_half_x = pmul(_x, pset1<Packet8f>(-0.5f));
103 Объявляет — Packet8f denormal_mask = pandnot( pcmp_lt(_x, pset1<Packet8f>((std::numeric_limits<float>::min)())), pcmp_lt(_x, pzero(_x)));
108 Объявляет — Packet8f x = _mm256_rsqrt_ps(_x);
110 Записывает в x значение pmul(x, pmadd(minus_half_x, pmul(x,x), pset1<Packet8f>(1.5f)))
112 Возвращает pandnot(pmul(_x,x), denormal_mask)
```

<a id="sym-1791758"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 118 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::psqrt(const Packet8f & _x)
```

Возвращает результат _mm256_sqrt_ps с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает _mm256_sqrt_ps(_x)
```

<a id="sym-1791759"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 125 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4d Eigen::internal::psqrt(const Packet4d & _x)
```

Возвращает результат _mm256_sqrt_pd с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает _mm256_sqrt_pd(_x)
```

<a id="sym-1791760"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 131 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::prsqrt(const Packet8f & _x)
```

AST · строки 131–160

```
132 Вызывает _EIGEN_DECLARE_CONST_Packet8f_FROM_INT(inf, 0x7f800000)
133 Вызывает _EIGEN_DECLARE_CONST_Packet8f(one_point_five, 1.5f)
134 Вызывает _EIGEN_DECLARE_CONST_Packet8f(minus_half, -0.5f)
135 Вызывает _EIGEN_DECLARE_CONST_Packet8f_FROM_INT(flt_min, 0x00800000)
137 Объявляет — Packet8f neg_half = pmul(_x, p8f_minus_half);
141 Объявляет — Packet8f lt_min_mask = _mm256_cmp_ps(_x, p8f_flt_min, _CMP_LT_OQ);
142 Объявляет — Packet8f inf_mask = _mm256_cmp_ps(_x, p8f_inf, _CMP_EQ_OQ);
143 Объявляет — Packet8f not_normal_finite_mask = _mm256_or_ps(lt_min_mask, inf_mask);
146 Объявляет — Packet8f y_approx = _mm256_rsqrt_ps(_x);
152 Объявляет — Packet8f y_newton = pmul(y_approx, pmadd(y_approx, pmul(neg_half, y_approx), p8f_one_point_five));
159 Возвращает pselect<Packet8f>(not_normal_finite_mask, y_approx, y_newton)
```

<a id="sym-1791761"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 164 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8f Eigen::internal::prsqrt(const Packet8f & _x)
```

AST · строки 164–167

```
165 Вызывает _EIGEN_DECLARE_CONST_Packet8f(one, 1.0f)
166 Возвращает _mm256_div_ps(p8f_one, _mm256_sqrt_ps(_x))
```

<a id="sym-1791762"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 171 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4d Eigen::internal::prsqrt(const Packet4d & _x)
```

AST · строки 171–174

```
172 Вызывает _EIGEN_DECLARE_CONST_Packet4d(one, 1.0)
173 Возвращает _mm256_div_pd(p4d_one, _mm256_sqrt_pd(_x))
```

<a id="sym-1791763"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 176 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet8f,Packet8h,psin)
```

Границы Ctags · строки 176–193

```
189 Объявляет — Packet8f fexponent;
190 Объявляет — const Packet8h out = float2half(pfrexp<Packet8f>(half2float(a), fexponent));
191 Записывает в exponent значение float2half(fexponent)
192 Возвращает out
```

<a id="sym-1791764"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 196 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pldexp(const Packet8h & a,const Packet8h & exponent)
```

AST · строки 196–198

```
197 Возвращает float2half(pldexp<Packet8f>(half2float(a), half2float(exponent)))
```

<a id="sym-1791765"></a>

## Eigen::internal::BF16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 200 · function

```
Eigen::internal::BF16_PACKET_FUNCTION(Packet8f,Packet8bf,psin)
```

Границы Ctags · строки 200–217

```
213 Объявляет — Packet8f fexponent;
214 Объявляет — const Packet8bf out = F32ToBf16(pfrexp<Packet8f>(Bf16ToF32(a), fexponent));
215 Записывает в exponent значение F32ToBf16(fexponent)
216 Возвращает out
```

<a id="sym-1791766"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/MathFunctions.h, строка 220 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pldexp(const Packet8bf & a,const Packet8bf & exponent)
```

AST · строки 220–222

```
221 Возвращает F32ToBf16(pldexp<Packet8f>(Bf16ToF32(a), Bf16ToF32(exponent)))
```

<a id="sym-1791767"></a>

## Eigen::internal::Pack16To8

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 234 · function

```
EIGEN_STRONG_INLINE __m128i Eigen::internal::Pack16To8(Packet8f rf)
```

AST · строки 234–237

```
235 Возвращает _mm_packs_epi32(_mm256_extractf128_si256(_mm256_castps_si256(rf), 0), _mm256_extractf128_si256(_mm256_castps_si256(rf), 1))
```

<a id="sym-1791768"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 240 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pset1(const float & from)
```

Возвращает результат _mm256_set1_ps с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 240–240

```
240 Возвращает _mm256_set1_ps(from)
```

<a id="sym-1791769"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 241 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pset1(const double & from)
```

Возвращает результат _mm256_set1_pd с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–241

```
241 Возвращает _mm256_set1_pd(from)
```

<a id="sym-1791770"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 242 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pset1(const int & from)
```

Возвращает результат _mm256_set1_epi32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–242

```
242 Возвращает _mm256_set1_epi32(from)
```

<a id="sym-1791771"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 244 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pset1frombits(unsigned int from)
```

AST · строки 244–244

```
244 Возвращает _mm256_castsi256_ps(pset1<Packet8i>(from))
```

<a id="sym-1791772"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 245 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pset1frombits(uint64_t from)
```

AST · строки 245–245

```
245 Возвращает _mm256_castsi256_pd(_mm256_set1_epi64x(from))
```

<a id="sym-1791773"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 247 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pzero(const Packet8f &)
```

Возвращает результат _mm256_setzero_ps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает _mm256_setzero_ps()
```

<a id="sym-1791774"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 248 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pzero(const Packet4d &)
```

Возвращает результат _mm256_setzero_pd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает _mm256_setzero_pd()
```

<a id="sym-1791775"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 249 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pzero(const Packet8i &)
```

Возвращает результат _mm256_setzero_si256 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает _mm256_setzero_si256()
```

<a id="sym-1791776"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 252 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::peven_mask(const Packet8f &)
```

AST · строки 252–252

```
252 Возвращает _mm256_castsi256_ps(_mm256_set_epi32(0, -1, 0, -1, 0, -1, 0, -1))
```

<a id="sym-1791777"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 253 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::peven_mask(const Packet8i &)
```

Возвращает результат _mm256_set_epi32 с аргументами 0, -1, 0, -1, 0, -1, 0, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает _mm256_set_epi32(0, -1, 0, -1, 0, -1, 0, -1)
```

<a id="sym-1791778"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 254 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::peven_mask(const Packet4d &)
```

AST · строки 254–254

```
254 Возвращает _mm256_castsi256_pd(_mm256_set_epi32(0, 0, -1, -1, 0, 0, -1, -1))
```

<a id="sym-1791779"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 256 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pload1(const float * from)
```

Возвращает результат _mm256_broadcast_ss с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–256

```
256 Возвращает _mm256_broadcast_ss(from)
```

<a id="sym-1791780"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 257 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pload1(const double * from)
```

Возвращает результат _mm256_broadcast_sd с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–257

```
257 Возвращает _mm256_broadcast_sd(from)
```

<a id="sym-1791781"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 259 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 259–259

```
259 Возвращает _mm256_add_ps(_mm256_set1_ps(a), _mm256_set_ps(7.0,6.0,5.0,4.0,3.0,2.0,1.0,0.0))
```

<a id="sym-1791782"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 260 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::plset(const double & a)
```

Границы Ctags · строки 260–260

```
260 Возвращает _mm256_add_pd(_mm256_set1_pd(a), _mm256_set_pd(3.0,2.0,1.0,0.0))
```

<a id="sym-1791783"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 262 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::padd(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_add_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–262

```
262 Возвращает _mm256_add_ps(a,b)
```

<a id="sym-1791784"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 263 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::padd(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_add_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–263

```
263 Возвращает _mm256_add_pd(a,b)
```

<a id="sym-1791785"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 264 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::padd(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 264–272

```
265 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
266   Возвращает _mm256_add_epi32(a,b)
267   Ветка препроцессора — #else
268     Объявляет — __m128i lo = _mm_add_epi32(_mm256_extractf128_si256(a, 0), _mm256_extractf128_si256(b, 0));
269     Объявляет — __m128i hi = _mm_add_epi32(_mm256_extractf128_si256(a, 1), _mm256_extractf128_si256(b, 1));
270     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791786"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 274 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::psub(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_sub_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–274

```
274 Возвращает _mm256_sub_ps(a,b)
```

<a id="sym-1791787"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 275 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::psub(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_sub_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–275

```
275 Возвращает _mm256_sub_pd(a,b)
```

<a id="sym-1791788"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 276 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::psub(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 276–284

```
277 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
278   Возвращает _mm256_sub_epi32(a,b)
279   Ветка препроцессора — #else
280     Объявляет — __m128i lo = _mm_sub_epi32(_mm256_extractf128_si256(a, 0), _mm256_extractf128_si256(b, 0));
281     Объявляет — __m128i hi = _mm_sub_epi32(_mm256_extractf128_si256(a, 1), _mm256_extractf128_si256(b, 1));
282     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791789"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 286 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pnegate(const Packet8f & a)
```

AST · строки 286–289

```
288 Возвращает _mm256_sub_ps(_mm256_set1_ps(0.0),a)
```

<a id="sym-1791790"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 290 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pnegate(const Packet4d & a)
```

AST · строки 290–293

```
292 Возвращает _mm256_sub_pd(_mm256_set1_pd(0.0),a)
```

<a id="sym-1791791"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 295 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pconj(const Packet8f & a)
```

AST · строки 295–295

```
295 Возвращает a
```

<a id="sym-1791792"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 296 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pconj(const Packet4d & a)
```

AST · строки 296–296

```
296 Возвращает a
```

<a id="sym-1791793"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 297 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pconj(const Packet8i & a)
```

AST · строки 297–297

```
297 Возвращает a
```

<a id="sym-1791794"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 299 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmul(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_mul_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–299

```
299 Возвращает _mm256_mul_ps(a,b)
```

<a id="sym-1791795"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 300 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmul(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_mul_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 300–300

```
300 Возвращает _mm256_mul_pd(a,b)
```

<a id="sym-1791796"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 301 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pmul(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 301–309

```
302 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
303   Возвращает _mm256_mullo_epi32(a,b)
304   Ветка препроцессора — #else
305     Объявляет — const __m128i lo = _mm_mullo_epi32(_mm256_extractf128_si256(a, 0), _mm256_extractf128_si256(b, 0));
306     Объявляет — const __m128i hi = _mm_mullo_epi32(_mm256_extractf128_si256(a, 1), _mm256_extractf128_si256(b, 1));
307     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791797"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 311 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pdiv(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_div_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 311–311

```
311 Возвращает _mm256_div_ps(a,b)
```

<a id="sym-1791798"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 312 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pdiv(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_div_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–312

```
312 Возвращает _mm256_div_pd(a,b)
```

<a id="sym-1791799"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 313 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pdiv(const Packet8i &,const Packet8i &)
```

Границы Ctags · строки 313–316

```
314 Вызывает eigen_assert(false && "packet integer division are not supported by AVX")
315 Возвращает pset1<Packet8i>(0)
```

<a id="sym-1791800"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 319 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmadd(const Packet8f & a,const Packet8f & b,const Packet8f & c)
```

AST · строки 319–332

```
320 Ветка препроцессора — #if ( (EIGEN_COMP_GNUC_STRICT && EIGEN_COMP_GNUC<80) || (EIGEN_COMP_CLANG) )
326   Объявляет — Packet8f res = c;
327   Операция — __asm__("vfmadd231ps %[a], %[b], %[c]" : [c] "+x" (res) : [a] "x" (a), [b] "x" (b))
328   Возвращает res
329   Ветка препроцессора — #else
330     Возвращает _mm256_fmadd_ps(a,b,c)
```

<a id="sym-1791801"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 333 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmadd(const Packet4d & a,const Packet4d & b,const Packet4d & c)
```

AST · строки 333–342

```
334 Ветка препроцессора — #if ( (EIGEN_COMP_GNUC_STRICT && EIGEN_COMP_GNUC<80) || (EIGEN_COMP_CLANG) )
336   Объявляет — Packet4d res = c;
337   Операция — __asm__("vfmadd231pd %[a], %[b], %[c]" : [c] "+x" (res) : [a] "x" (a), [b] "x" (b))
338   Возвращает res
339   Ветка препроцессора — #else
340     Возвращает _mm256_fmadd_pd(a,b,c)
```

<a id="sym-1791802"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 345 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcmp_le(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_cmp_ps с аргументами a,b,_CMP_LE_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает _mm256_cmp_ps(a,b,_CMP_LE_OQ)
```

<a id="sym-1791803"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 346 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcmp_lt(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_cmp_ps с аргументами a,b,_CMP_LT_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает _mm256_cmp_ps(a,b,_CMP_LT_OQ)
```

<a id="sym-1791804"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 347 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcmp_lt_or_nan(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_cmp_ps с аргументами a, b, _CMP_NGE_UQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает _mm256_cmp_ps(a, b, _CMP_NGE_UQ)
```

<a id="sym-1791805"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 348 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcmp_eq(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_cmp_ps с аргументами a,b,_CMP_EQ_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает _mm256_cmp_ps(a,b,_CMP_EQ_OQ)
```

<a id="sym-1791806"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 350 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pcmp_le(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_cmp_pd с аргументами a,b,_CMP_LE_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает _mm256_cmp_pd(a,b,_CMP_LE_OQ)
```

<a id="sym-1791807"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 351 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pcmp_lt(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_cmp_pd с аргументами a,b,_CMP_LT_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает _mm256_cmp_pd(a,b,_CMP_LT_OQ)
```

<a id="sym-1791808"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 352 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pcmp_lt_or_nan(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_cmp_pd с аргументами a, b, _CMP_NGE_UQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает _mm256_cmp_pd(a, b, _CMP_NGE_UQ)
```

<a id="sym-1791809"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 353 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pcmp_eq(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_cmp_pd с аргументами a,b,_CMP_EQ_OQ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает _mm256_cmp_pd(a,b,_CMP_EQ_OQ)
```

<a id="sym-1791810"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 356 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pcmp_eq(const Packet8i & a,const Packet8i & b)
```

AST · строки 356–364

```
357 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
358   Возвращает _mm256_cmpeq_epi32(a,b)
359   Ветка препроцессора — #else
360     Объявляет — __m128i lo = _mm_cmpeq_epi32(_mm256_extractf128_si256(a, 0), _mm256_extractf128_si256(b, 0));
361     Объявляет — __m128i hi = _mm_cmpeq_epi32(_mm256_extractf128_si256(a, 1), _mm256_extractf128_si256(b, 1));
362     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791811"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 366 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmin(const Packet8f & a,const Packet8f & b)
```

Границы Ctags · строки 366–379

```
367 Ветка препроцессора — #if EIGEN_COMP_GNUC && EIGEN_COMP_GNUC < 63
372   Объявляет — Packet8f res;
373   Операция — asm("vminps %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
374   Возвращает res
375   Ветка препроцессора — #else
377     Возвращает _mm256_min_ps(b,a)
```

<a id="sym-1791812"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 380 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmin(const Packet4d & a,const Packet4d & b)
```

Границы Ctags · строки 380–390

```
381 Ветка препроцессора — #if EIGEN_COMP_GNUC && EIGEN_COMP_GNUC < 63
383   Объявляет — Packet4d res;
384   Операция — asm("vminpd %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
385   Возвращает res
386   Ветка препроцессора — #else
388     Возвращает _mm256_min_pd(b,a)
```

<a id="sym-1791813"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 392 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmax(const Packet8f & a,const Packet8f & b)
```

Границы Ctags · строки 392–402

```
393 Ветка препроцессора — #if EIGEN_COMP_GNUC && EIGEN_COMP_GNUC < 63
395   Объявляет — Packet8f res;
396   Операция — asm("vmaxps %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
397   Возвращает res
398   Ветка препроцессора — #else
400     Возвращает _mm256_max_ps(b,a)
```

<a id="sym-1791814"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 403 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmax(const Packet4d & a,const Packet4d & b)
```

Границы Ctags · строки 403–413

```
404 Ветка препроцессора — #if EIGEN_COMP_GNUC && EIGEN_COMP_GNUC < 63
406   Объявляет — Packet4d res;
407   Операция — asm("vmaxpd %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
408   Возвращает res
409   Ветка препроцессора — #else
411     Возвращает _mm256_max_pd(b,a)
```

<a id="sym-1791815"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 417 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmin(const Packet8f & a,const Packet8f & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmin<Packet8f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 417–419

```
418 Возвращает pminmax_propagate_numbers(a, b, pmin<Packet8f>)
```

<a id="sym-1791816"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 421 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmin(const Packet4d & a,const Packet4d & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmin<Packet4d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 421–423

```
422 Возвращает pminmax_propagate_numbers(a, b, pmin<Packet4d>)
```

<a id="sym-1791817"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 425 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmax(const Packet8f & a,const Packet8f & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmax<Packet8f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 425–427

```
426 Возвращает pminmax_propagate_numbers(a, b, pmax<Packet8f>)
```

<a id="sym-1791818"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 429 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmax(const Packet4d & a,const Packet4d & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmax<Packet4d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 429–431

```
430 Возвращает pminmax_propagate_numbers(a, b, pmax<Packet4d>)
```

<a id="sym-1791819"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 433 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmin(const Packet8f & a,const Packet8f & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmin<Packet8f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 433–435

```
434 Возвращает pminmax_propagate_nan(a, b, pmin<Packet8f>)
```

<a id="sym-1791820"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 437 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmin(const Packet4d & a,const Packet4d & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmin<Packet4d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 437–439

```
438 Возвращает pminmax_propagate_nan(a, b, pmin<Packet4d>)
```

<a id="sym-1791821"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 441 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pmax(const Packet8f & a,const Packet8f & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmax<Packet8f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 441–443

```
442 Возвращает pminmax_propagate_nan(a, b, pmax<Packet8f>)
```

<a id="sym-1791822"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 445 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pmax(const Packet4d & a,const Packet4d & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmax<Packet4d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 445–447

```
446 Возвращает pminmax_propagate_nan(a, b, pmax<Packet4d>)
```

<a id="sym-1791823"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 449 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::print(const Packet8f & a)
```

Возвращает результат _mm256_round_ps с аргументами a, _MM_FROUND_CUR_DIRECTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 449–449

```
449 Возвращает _mm256_round_ps(a, _MM_FROUND_CUR_DIRECTION)
```

<a id="sym-1791824"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 450 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::print(const Packet4d & a)
```

Возвращает результат _mm256_round_pd с аргументами a, _MM_FROUND_CUR_DIRECTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 450–450

```
450 Возвращает _mm256_round_pd(a, _MM_FROUND_CUR_DIRECTION)
```

<a id="sym-1791825"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 452 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pceil(const Packet8f & a)
```

Возвращает результат _mm256_ceil_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 452–452

```
452 Возвращает _mm256_ceil_ps(a)
```

<a id="sym-1791826"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 453 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pceil(const Packet4d & a)
```

Возвращает результат _mm256_ceil_pd с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 453–453

```
453 Возвращает _mm256_ceil_pd(a)
```

<a id="sym-1791827"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 455 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pfloor(const Packet8f & a)
```

Возвращает результат _mm256_floor_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 455–455

```
455 Возвращает _mm256_floor_ps(a)
```

<a id="sym-1791828"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 456 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pfloor(const Packet4d & a)
```

Возвращает результат _mm256_floor_pd с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 456–456

```
456 Возвращает _mm256_floor_pd(a)
```

<a id="sym-1791829"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 459 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::ptrue(const Packet8i & a)
```

Границы Ctags · строки 459–467

```
460 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
462   Возвращает _mm256_cmpeq_epi32(a,a)
463   Ветка препроцессора — #else
464     Объявляет — const __m256 b = _mm256_castsi256_ps(a);
465     Возвращает _mm256_castps_si256(_mm256_cmp_ps(b,b,_CMP_TRUE_UQ))
```

<a id="sym-1791830"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 469 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::ptrue(const Packet8f & a)
```

Границы Ctags · строки 469–477

```
470 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
472   Объявляет — const __m256i b = _mm256_castps_si256(a);
473   Возвращает _mm256_castsi256_ps(_mm256_cmpeq_epi32(b,b))
474   Ветка препроцессора — #else
475     Возвращает _mm256_cmp_ps(a,a,_CMP_TRUE_UQ)
```

<a id="sym-1791831"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 479 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::ptrue(const Packet4d & a)
```

Границы Ctags · строки 479–487

```
480 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
482   Объявляет — const __m256i b = _mm256_castpd_si256(a);
483   Возвращает _mm256_castsi256_pd(_mm256_cmpeq_epi64(b,b))
484   Ветка препроцессора — #else
485     Возвращает _mm256_cmp_pd(a,a,_CMP_TRUE_UQ)
```

<a id="sym-1791832"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 489 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pand(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_and_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 489–489

```
489 Возвращает _mm256_and_ps(a,b)
```

<a id="sym-1791833"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 490 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pand(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_and_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 490–490

```
490 Возвращает _mm256_and_pd(a,b)
```

<a id="sym-1791834"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 491 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pand(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 491–497

```
492 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
493   Возвращает _mm256_and_si256(a,b)
494   Ветка препроцессора — #else
495     Возвращает _mm256_castps_si256(_mm256_and_ps(_mm256_castsi256_ps(a),_mm256_castsi256_ps(b)))
```

<a id="sym-1791835"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 499 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::por(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_or_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 499–499

```
499 Возвращает _mm256_or_ps(a,b)
```

<a id="sym-1791836"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 500 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::por(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_or_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 500–500

```
500 Возвращает _mm256_or_pd(a,b)
```

<a id="sym-1791837"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 501 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::por(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 501–507

```
502 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
503   Возвращает _mm256_or_si256(a,b)
504   Ветка препроцессора — #else
505     Возвращает _mm256_castps_si256(_mm256_or_ps(_mm256_castsi256_ps(a),_mm256_castsi256_ps(b)))
```

<a id="sym-1791838"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 509 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pxor(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_xor_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 509–509

```
509 Возвращает _mm256_xor_ps(a,b)
```

<a id="sym-1791839"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 510 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pxor(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_xor_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 510–510

```
510 Возвращает _mm256_xor_pd(a,b)
```

<a id="sym-1791840"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 511 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pxor(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 511–517

```
512 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
513   Возвращает _mm256_xor_si256(a,b)
514   Ветка препроцессора — #else
515     Возвращает _mm256_castps_si256(_mm256_xor_ps(_mm256_castsi256_ps(a),_mm256_castsi256_ps(b)))
```

<a id="sym-1791841"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 519 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pandnot(const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_andnot_ps с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 519–519

```
519 Возвращает _mm256_andnot_ps(b,a)
```

<a id="sym-1791842"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 520 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pandnot(const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_andnot_pd с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 520–520

```
520 Возвращает _mm256_andnot_pd(b,a)
```

<a id="sym-1791843"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 521 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pandnot(const Packet8i & a,const Packet8i & b)
```

Границы Ctags · строки 521–527

```
522 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
523   Возвращает _mm256_andnot_si256(b,a)
524   Ветка препроцессора — #else
525     Возвращает _mm256_castps_si256(_mm256_andnot_ps(_mm256_castsi256_ps(b),_mm256_castsi256_ps(a)))
```

<a id="sym-1791844"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 529 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pround(const Packet8f & a)
```

Границы Ctags · строки 529–534

```
531 Объявляет — const Packet8f mask = pset1frombits<Packet8f>(static_cast<numext::uint32_t>(0x80000000u));
532 Объявляет — const Packet8f prev0dot5 = pset1frombits<Packet8f>(static_cast<numext::uint32_t>(0x3EFFFFFFu));
533 Возвращает _mm256_round_ps(padd(por(pand(a, mask), prev0dot5), a), _MM_FROUND_TO_ZERO)
```

<a id="sym-1791845"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 535 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pround(const Packet4d & a)
```

Границы Ctags · строки 535–540

```
537 Объявляет — const Packet4d mask = pset1frombits<Packet4d>(static_cast<numext::uint64_t>(0x8000000000000000ull));
538 Объявляет — const Packet4d prev0dot5 = pset1frombits<Packet4d>(static_cast<numext::uint64_t>(0x3FDFFFFFFFFFFFFFull));
539 Возвращает _mm256_round_pd(padd(por(pand(a, mask), prev0dot5), a), _MM_FROUND_TO_ZERO)
```

<a id="sym-1791846"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 542 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pselect(const Packet8f & mask,const Packet8f & a,const Packet8f & b)
```

Возвращает результат _mm256_blendv_ps с аргументами b,a,mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 542–543

```
543 Возвращает _mm256_blendv_ps(b,a,mask)
```

<a id="sym-1791847"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 544 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pselect(const Packet4d & mask,const Packet4d & a,const Packet4d & b)
```

Возвращает результат _mm256_blendv_pd с аргументами b,a,mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 544–545

```
545 Возвращает _mm256_blendv_pd(b,a,mask)
```

<a id="sym-1791848"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 547 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::parithmetic_shift_right(Packet8i a)
```

AST · строки 547–555

```
548 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
549   Возвращает _mm256_srai_epi32(a, N)
550   Ветка препроцессора — #else
551     Объявляет — __m128i lo = _mm_srai_epi32(_mm256_extractf128_si256(a, 0), N);
552     Объявляет — __m128i hi = _mm_srai_epi32(_mm256_extractf128_si256(a, 1), N);
553     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791849"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 557 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::plogical_shift_right(Packet8i a)
```

AST · строки 557–565

```
558 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
559   Возвращает _mm256_srli_epi32(a, N)
560   Ветка препроцессора — #else
561     Объявляет — __m128i lo = _mm_srli_epi32(_mm256_extractf128_si256(a, 0), N);
562     Объявляет — __m128i hi = _mm_srli_epi32(_mm256_extractf128_si256(a, 1), N);
563     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791850"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 567 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::plogical_shift_left(Packet8i a)
```

AST · строки 567–575

```
568 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
569   Возвращает _mm256_slli_epi32(a, N)
570   Ветка препроцессора — #else
571     Объявляет — __m128i lo = _mm_slli_epi32(_mm256_extractf128_si256(a, 0), N);
572     Объявляет — __m128i hi = _mm_slli_epi32(_mm256_extractf128_si256(a, 1), N);
573     Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(lo), (hi), 1)
```

<a id="sym-1791851"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 577 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 577–577

```
577 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm256_load_ps(from);
```

<a id="sym-1791852"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 578 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pload(const double * from)
```

Границы Ctags с фрагментами · строки 578–578

```
578 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm256_load_pd(from);
```

<a id="sym-1791853"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 579 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pload(const int * from)
```

Границы Ctags с фрагментами · строки 579–579

```
579 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm256_load_si256(reinterpret_cast<const __m256i*>(from));
```

<a id="sym-1791854"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 581 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 581–581

```
581 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm256_loadu_ps(from);
```

<a id="sym-1791855"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 582 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::ploadu(const double * from)
```

Границы Ctags с фрагментами · строки 582–582

```
582 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm256_loadu_pd(from);
```

<a id="sym-1791856"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 583 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::ploadu(const int * from)
```

Границы Ctags с фрагментами · строки 583–583

```
583 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm256_loadu_si256(reinterpret_cast<const __m256i*>(from));
```

<a id="sym-1791857"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 585 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::ploadu(const float * from,uint8_t umask)
```

Границы Ctags с фрагментами · строки 585–591

```
586 Объявляет — Packet8i mask = _mm256_set1_epi8(static_cast<char>(umask));
587 Объявляет — const Packet8i bit_mask = _mm256_set_epi32(0xffffff7f, 0xffffffbf, 0xffffffdf, 0xffffffef, 0xfffffff7, 0xfffffffb, 0xfffffffd, 0xfffffffe);
588 Записывает в mask значение por<Packet8i>(mask, bit_mask)
589 Записывает в mask значение pcmp_eq<Packet8i>(mask, _mm256_set1_epi32(0xffffffff))
590 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm256_maskload_ps(from, mask);
```

<a id="sym-1791858"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 594 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::ploaddup(const float * from)
```

AST · строки 594–607

```
602 Объявляет — Packet8f tmp = _mm256_broadcast_ps((const __m128*)(const void*)from);
604 Записывает в tmp значение _mm256_blend_ps(tmp,_mm256_castps128_ps256(_mm_permute_ps( _mm256_castps256_ps128(tmp), _MM_SHUFFLE(1,0,1,0))), 15)
606 Возвращает _mm256_permute_ps(tmp, _MM_SHUFFLE(3,3,2,2))
```

<a id="sym-1791859"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 609 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::ploaddup(const double * from)
```

AST · строки 609–613

```
611 Объявляет — Packet4d tmp = _mm256_broadcast_pd((const __m128d*)(const void*)from);
612 Возвращает _mm256_permute_pd(tmp, 3<<2)
```

<a id="sym-1791860"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 616 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::ploadquad(const float * from)
```

AST · строки 616–620

```
618 Объявляет — Packet8f tmp = _mm256_castps128_ps256(_mm_broadcast_ss(from));
619 Возвращает _mm256_insertf128_ps(tmp, _mm_broadcast_ss(from+1), 1)
```

<a id="sym-1791861"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 622 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet8f & from)
```

AST · строки 622–622

```
622 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm256_store_ps(to, from);
```

<a id="sym-1791862"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 623 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const Packet4d & from)
```

AST · строки 623–623

```
623 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm256_store_pd(to, from);
```

<a id="sym-1791863"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 624 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int * to,const Packet8i & from)
```

AST · строки 624–624

```
624 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm256_storeu_si256(reinterpret_cast<__m256i*>(to), from);
```

<a id="sym-1791864"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 626 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet8f & from)
```

AST · строки 626–626

```
626 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm256_storeu_ps(to, from);
```

<a id="sym-1791865"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 627 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const Packet4d & from)
```

AST · строки 627–627

```
627 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm256_storeu_pd(to, from);
```

<a id="sym-1791866"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 628 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int * to,const Packet8i & from)
```

AST · строки 628–628

```
628 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm256_storeu_si256(reinterpret_cast<__m256i*>(to), from);
```

<a id="sym-1791867"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 630 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet8f & from,uint8_t umask)
```

AST с фрагментами · строки 630–636

```
631 Объявляет — Packet8i mask = _mm256_set1_epi8(static_cast<char>(umask));
632 Объявляет — const Packet8i bit_mask = _mm256_set_epi32(0xffffff7f, 0xffffffbf, 0xffffffdf, 0xffffffef, 0xfffffff7, 0xfffffffb, 0xfffffffd, 0xfffffffe);
633 Записывает в mask значение por<Packet8i>(mask, bit_mask)
634 Записывает в mask значение pcmp_eq<Packet8i>(mask, _mm256_set1_epi32(0xffffffff))
635 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE return _mm256_maskstore_ps(to, mask, from);
```

<a id="sym-1791868"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 640 · function

```
EIGEN_DEVICE_FUNC Packet8f Eigen::internal::pgather(const float * from,Index stride)
```

Возвращает результат _mm256_set_ps с аргументами from[7*stride], from[6*stride], from[5*stride], from[4*stride], from[3*stride], from[2*stride], from[1*stride], from[0*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 640–644

```
642 Возвращает _mm256_set_ps(from[7*stride], from[6*stride], from[5*stride], from[4*stride], from[3*stride], from[2*stride], from[1*stride], from[0*stride])
```

<a id="sym-1791869"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 645 · function

```
EIGEN_DEVICE_FUNC Packet4d Eigen::internal::pgather(const double * from,Index stride)
```

Возвращает результат _mm256_set_pd с аргументами from[3*stride], from[2*stride], from[1*stride], from[0*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 645–648

```
647 Возвращает _mm256_set_pd(from[3*stride], from[2*stride], from[1*stride], from[0*stride])
```

<a id="sym-1791870"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 650 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const Packet8f & from,Index stride)
```

AST · строки 650–663

```
652 Объявляет — __m128 low = _mm256_extractf128_ps(from, 0);
653 Записывает в to[stride*0] значение _mm_cvtss_f32(low)
654 Записывает в to[stride*1] значение _mm_cvtss_f32(_mm_shuffle_ps(low, low, 1))
655 Записывает в to[stride*2] значение _mm_cvtss_f32(_mm_shuffle_ps(low, low, 2))
656 Записывает в to[stride*3] значение _mm_cvtss_f32(_mm_shuffle_ps(low, low, 3))
658 Объявляет — __m128 high = _mm256_extractf128_ps(from, 1);
659 Записывает в to[stride*4] значение _mm_cvtss_f32(high)
660 Записывает в to[stride*5] значение _mm_cvtss_f32(_mm_shuffle_ps(high, high, 1))
661 Записывает в to[stride*6] значение _mm_cvtss_f32(_mm_shuffle_ps(high, high, 2))
662 Записывает в to[stride*7] значение _mm_cvtss_f32(_mm_shuffle_ps(high, high, 3))
```

<a id="sym-1791871"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 664 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(double * to,const Packet4d & from,Index stride)
```

AST · строки 664–672

```
666 Объявляет — __m128d low = _mm256_extractf128_pd(from, 0);
667 Записывает в to[stride*0] значение _mm_cvtsd_f64(low)
668 Записывает в to[stride*1] значение _mm_cvtsd_f64(_mm_shuffle_pd(low, low, 1))
669 Объявляет — __m128d high = _mm256_extractf128_pd(from, 1);
670 Записывает в to[stride*2] значение _mm_cvtsd_f64(high)
671 Записывает в to[stride*3] значение _mm_cvtsd_f64(_mm_shuffle_pd(high, high, 1))
```

<a id="sym-1791872"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 674 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(float * to,const float & a)
```

AST · строки 674–678

```
676 Объявляет — Packet8f pa = pset1<Packet8f>(a);
677 Вызывает pstore(to, pa)
```

<a id="sym-1791873"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 679 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(double * to,const double & a)
```

AST · строки 679–683

```
681 Объявляет — Packet4d pa = pset1<Packet4d>(a);
682 Вызывает pstore(to, pa)
```

<a id="sym-1791874"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 684 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(int * to,const int & a)
```

AST · строки 684–688

```
686 Объявляет — Packet8i pa = pset1<Packet8i>(a);
687 Вызывает pstore(to, pa)
```

<a id="sym-1791875"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 691 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const float * addr)
```

AST · строки 691–691

```
691 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1791876"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 692 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const double * addr)
```

AST · строки 692–692

```
692 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1791877"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 693 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int * addr)
```

AST · строки 693–693

```
693 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1791878"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 696 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet8f & a)
```

AST · строки 696–698

```
697 Возвращает _mm_cvtss_f32(_mm256_castps256_ps128(a))
```

<a id="sym-1791879"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 699 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet4d & a)
```

AST · строки 699–701

```
700 Возвращает _mm_cvtsd_f64(_mm256_castpd256_pd128(a))
```

<a id="sym-1791880"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 702 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::pfirst(const Packet8i & a)
```

AST · строки 702–704

```
703 Возвращает _mm_cvtsi128_si32(_mm256_castsi256_si128(a))
```

<a id="sym-1791881"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 707 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::preverse(const Packet8f & a)
```

AST · строки 707–711

```
709 Объявляет — __m256 tmp = _mm256_shuffle_ps(a,a,0x1b);
710 Возвращает _mm256_permute2f128_ps(tmp, tmp, 1)
```

<a id="sym-1791882"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 712 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::preverse(const Packet4d & a)
```

AST · строки 712–722

```
714 Объявляет — __m256d tmp = _mm256_shuffle_pd(a,a,5);
715 Возвращает _mm256_permute2f128_pd(tmp, tmp, 1)
716 Ветка препроцессора — #if 0
719   Объявляет — __m256d swap_halves = _mm256_permute2f128_pd(a,a,1);
720   Возвращает _mm256_permute_pd(swap_halves,5)
```

<a id="sym-1791883"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 725 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pabs(const Packet8f & a)
```

AST · строки 725–729

```
727 Объявляет — const Packet8f mask = _mm256_castsi256_ps(_mm256_setr_epi32(0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF));
728 Возвращает _mm256_and_ps(a,mask)
```

<a id="sym-1791884"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 730 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pabs(const Packet4d & a)
```

AST · строки 730–734

```
732 Объявляет — const Packet4d mask = _mm256_castsi256_pd(_mm256_setr_epi32(0xFFFFFFFF,0x7FFFFFFF,0xFFFFFFFF,0x7FFFFFFF,0xFFFFFFFF,0x7FFFFFFF,0xFFFFFFFF,0x7FFFFFFF));
733 Возвращает _mm256_and_pd(a,mask)
```

<a id="sym-1791885"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 736 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pfrexp(const Packet8f & a,Packet8f & exponent)
```

Возвращает результат pfrexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 736–738

```
737 Возвращает pfrexp_generic(a,exponent)
```

<a id="sym-1791886"></a>

## Eigen::internal::pfrexp_generic_get_biased_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 743 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pfrexp_generic_get_biased_exponent(const Packet4d & a)
```

AST · строки 743–761

```
744 Объявляет — const Packet4d cst_exp_mask = pset1frombits<Packet4d>(static_cast<uint64_t>(0x7ff0000000000000ull));
745 Объявляет — __m256i a_expo = _mm256_castpd_si256(pand(a, cst_exp_mask));
746 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
747   Записывает в a_expo значение _mm256_srli_epi64(a_expo, 52)
748   Объявляет — __m128i lo = _mm256_extractf128_si256(a_expo, 0);
749   Объявляет — __m128i hi = _mm256_extractf128_si256(a_expo, 1);
750   Ветка препроцессора — #else
751     Объявляет — __m128i lo = _mm256_extractf128_si256(a_expo, 0);
752     Объявляет — __m128i hi = _mm256_extractf128_si256(a_expo, 1);
753     Записывает в lo значение _mm_srli_epi64(lo, 52)
754     Записывает в hi значение _mm_srli_epi64(hi, 52)
756 Объявляет — Packet2d exponent_lo = _mm_cvtepi32_pd(vec4i_swizzle1(lo, 0, 2, 1, 3));
757 Объявляет — Packet2d exponent_hi = _mm_cvtepi32_pd(vec4i_swizzle1(hi, 0, 2, 1, 3));
758 Объявляет — Packet4d exponent = _mm256_insertf128_pd(_mm256_setzero_pd(), exponent_lo, 0);
759 Записывает в exponent значение _mm256_insertf128_pd(exponent, exponent_hi, 1)
760 Возвращает exponent
```

<a id="sym-1791887"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 764 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pfrexp(const Packet4d & a,Packet4d & exponent)
```

Возвращает результат pfrexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 764–766

```
765 Возвращает pfrexp_generic(a, exponent)
```

<a id="sym-1791888"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 768 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pldexp(const Packet8f & a,const Packet8f & exponent)
```

Возвращает результат pldexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 768–770

```
769 Возвращает pldexp_generic(a, exponent)
```

<a id="sym-1791889"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 772 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pldexp(const Packet4d & a,const Packet4d & exponent)
```

Границы Ctags · строки 772–796

```
774 Объявляет — const Packet4d max_exponent = pset1<Packet4d>(2099.0);
775 Объявляет — const Packet4i e = _mm256_cvtpd_epi32(pmin(pmax(exponent, pnegate(max_exponent)), max_exponent));
778 Объявляет — const Packet4i bias = pset1<Packet4i>(1023);
779 Объявляет — Packet4i b = parithmetic_shift_right<2>(e);
782 Объявляет — Packet4i hi = vec4i_swizzle1(padd(b, bias), 0, 2, 1, 3);
783 Объявляет — Packet4i lo = _mm_slli_epi64(hi, 52);
784 Записывает в hi значение _mm_slli_epi64(_mm_srli_epi64(hi, 32), 52)
785 Объявляет — Packet4d c = _mm256_castsi256_pd(_mm256_insertf128_si256(_mm256_castsi128_si256(lo), hi, 1));
786 Объявляет — Packet4d out = pmul(pmul(pmul(a, c), c), c);
789 Записывает в b значение psub(psub(psub(e, b), b), b)
790 Записывает в hi значение vec4i_swizzle1(padd(b, bias), 0, 2, 1, 3)
791 Записывает в lo значение _mm_slli_epi64(hi, 52)
792 Записывает в hi значение _mm_slli_epi64(_mm_srli_epi64(hi, 32), 52)
793 Записывает в c значение _mm256_castsi256_pd(_mm256_insertf128_si256(_mm256_castsi128_si256(lo), hi, 1))
794 Записывает в out значение pmul(out, c)
795 Возвращает out
```

<a id="sym-1791890"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 798 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet8f & a)
```

AST · строки 798–801

```
800 Возвращает predux(Packet4f(_mm_add_ps(_mm256_castps256_ps128(a),_mm256_extractf128_ps(a,1))))
```

<a id="sym-1791891"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 802 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet4d & a)
```

AST · строки 802–805

```
804 Возвращает predux(Packet2d(_mm_add_pd(_mm256_castpd256_pd128(a),_mm256_extractf128_pd(a,1))))
```

<a id="sym-1791892"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 807 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::predux_half_dowto4(const Packet8f & a)
```

AST · строки 807–810

```
809 Возвращает _mm_add_ps(_mm256_castps256_ps128(a),_mm256_extractf128_ps(a,1))
```

<a id="sym-1791893"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 812 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet8f & a)
```

AST · строки 812–818

```
814 Объявляет — Packet8f tmp;
815 Записывает в tmp значение _mm256_mul_ps(a, _mm256_permute2f128_ps(a,a,1))
816 Записывает в tmp значение _mm256_mul_ps(tmp, _mm256_shuffle_ps(tmp,tmp,_MM_SHUFFLE(1,0,3,2)))
817 Возвращает pfirst(_mm256_mul_ps(tmp, _mm256_shuffle_ps(tmp,tmp,1)))
```

<a id="sym-1791894"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 819 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet4d & a)
```

AST · строки 819–824

```
821 Объявляет — Packet4d tmp;
822 Записывает в tmp значение _mm256_mul_pd(a, _mm256_permute2f128_pd(a,a,1))
823 Возвращает pfirst(_mm256_mul_pd(tmp, _mm256_shuffle_pd(tmp,tmp,1)))
```

<a id="sym-1791895"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 826 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet8f & a)
```

AST · строки 826–831

```
828 Объявляет — Packet8f tmp = _mm256_min_ps(a, _mm256_permute2f128_ps(a,a,1));
829 Записывает в tmp значение _mm256_min_ps(tmp, _mm256_shuffle_ps(tmp,tmp,_MM_SHUFFLE(1,0,3,2)))
830 Возвращает pfirst(_mm256_min_ps(tmp, _mm256_shuffle_ps(tmp,tmp,1)))
```

<a id="sym-1791896"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 832 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_min(const Packet4d & a)
```

AST · строки 832–836

```
834 Объявляет — Packet4d tmp = _mm256_min_pd(a, _mm256_permute2f128_pd(a,a,1));
835 Возвращает pfirst(_mm256_min_pd(tmp, _mm256_shuffle_pd(tmp, tmp, 1)))
```

<a id="sym-1791897"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 838 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet8f & a)
```

AST · строки 838–843

```
840 Объявляет — Packet8f tmp = _mm256_max_ps(a, _mm256_permute2f128_ps(a,a,1));
841 Записывает в tmp значение _mm256_max_ps(tmp, _mm256_shuffle_ps(tmp,tmp,_MM_SHUFFLE(1,0,3,2)))
842 Возвращает pfirst(_mm256_max_ps(tmp, _mm256_shuffle_ps(tmp,tmp,1)))
```

<a id="sym-1791898"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 845 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_max(const Packet4d & a)
```

AST · строки 845–849

```
847 Объявляет — Packet4d tmp = _mm256_max_pd(a, _mm256_permute2f128_pd(a,a,1));
848 Возвращает pfirst(_mm256_max_pd(tmp, _mm256_shuffle_pd(tmp, tmp, 1)))
```

<a id="sym-1791899"></a>

## Eigen::internal::predux_any

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 857 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux_any(const Packet8f & x)
```

AST · строки 857–860

```
859 Возвращает _mm256_movemask_ps(x)!=0
```

<a id="sym-1791900"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 863 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8f,8> & kernel)
```

AST · строки 863–888

```
864 Объявляет — __m256 T0 = _mm256_unpacklo_ps(kernel.packet[0], kernel.packet[1]);
865 Объявляет — __m256 T1 = _mm256_unpackhi_ps(kernel.packet[0], kernel.packet[1]);
866 Объявляет — __m256 T2 = _mm256_unpacklo_ps(kernel.packet[2], kernel.packet[3]);
867 Объявляет — __m256 T3 = _mm256_unpackhi_ps(kernel.packet[2], kernel.packet[3]);
868 Объявляет — __m256 T4 = _mm256_unpacklo_ps(kernel.packet[4], kernel.packet[5]);
869 Объявляет — __m256 T5 = _mm256_unpackhi_ps(kernel.packet[4], kernel.packet[5]);
870 Объявляет — __m256 T6 = _mm256_unpacklo_ps(kernel.packet[6], kernel.packet[7]);
871 Объявляет — __m256 T7 = _mm256_unpackhi_ps(kernel.packet[6], kernel.packet[7]);
872 Объявляет — __m256 S0 = _mm256_shuffle_ps(T0,T2,_MM_SHUFFLE(1,0,1,0));
873 Объявляет — __m256 S1 = _mm256_shuffle_ps(T0,T2,_MM_SHUFFLE(3,2,3,2));
874 Объявляет — __m256 S2 = _mm256_shuffle_ps(T1,T3,_MM_SHUFFLE(1,0,1,0));
875 Объявляет — __m256 S3 = _mm256_shuffle_ps(T1,T3,_MM_SHUFFLE(3,2,3,2));
876 Объявляет — __m256 S4 = _mm256_shuffle_ps(T4,T6,_MM_SHUFFLE(1,0,1,0));
877 Объявляет — __m256 S5 = _mm256_shuffle_ps(T4,T6,_MM_SHUFFLE(3,2,3,2));
878 Объявляет — __m256 S6 = _mm256_shuffle_ps(T5,T7,_MM_SHUFFLE(1,0,1,0));
879 Объявляет — __m256 S7 = _mm256_shuffle_ps(T5,T7,_MM_SHUFFLE(3,2,3,2));
880 Записывает в kernel.packet[0] значение _mm256_permute2f128_ps(S0, S4, 0x20)
881 Записывает в kernel.packet[1] значение _mm256_permute2f128_ps(S1, S5, 0x20)
882 Записывает в kernel.packet[2] значение _mm256_permute2f128_ps(S2, S6, 0x20)
883 Записывает в kernel.packet[3] значение _mm256_permute2f128_ps(S3, S7, 0x20)
884 Записывает в kernel.packet[4] значение _mm256_permute2f128_ps(S0, S4, 0x31)
885 Записывает в kernel.packet[5] значение _mm256_permute2f128_ps(S1, S5, 0x31)
886 Записывает в kernel.packet[6] значение _mm256_permute2f128_ps(S2, S6, 0x31)
887 Записывает в kernel.packet[7] значение _mm256_permute2f128_ps(S3, S7, 0x31)
```

<a id="sym-1791901"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 891 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8f,4> & kernel)
```

AST · строки 891–906

```
892 Объявляет — __m256 T0 = _mm256_unpacklo_ps(kernel.packet[0], kernel.packet[1]);
893 Объявляет — __m256 T1 = _mm256_unpackhi_ps(kernel.packet[0], kernel.packet[1]);
894 Объявляет — __m256 T2 = _mm256_unpacklo_ps(kernel.packet[2], kernel.packet[3]);
895 Объявляет — __m256 T3 = _mm256_unpackhi_ps(kernel.packet[2], kernel.packet[3]);
897 Объявляет — __m256 S0 = _mm256_shuffle_ps(T0,T2,_MM_SHUFFLE(1,0,1,0));
898 Объявляет — __m256 S1 = _mm256_shuffle_ps(T0,T2,_MM_SHUFFLE(3,2,3,2));
899 Объявляет — __m256 S2 = _mm256_shuffle_ps(T1,T3,_MM_SHUFFLE(1,0,1,0));
900 Объявляет — __m256 S3 = _mm256_shuffle_ps(T1,T3,_MM_SHUFFLE(3,2,3,2));
902 Записывает в kernel.packet[0] значение _mm256_permute2f128_ps(S0, S1, 0x20)
903 Записывает в kernel.packet[1] значение _mm256_permute2f128_ps(S2, S3, 0x20)
904 Записывает в kernel.packet[2] значение _mm256_permute2f128_ps(S0, S1, 0x31)
905 Записывает в kernel.packet[3] значение _mm256_permute2f128_ps(S2, S3, 0x31)
```

<a id="sym-1791902"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 909 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4d,4> & kernel)
```

AST · строки 909–919

```
910 Объявляет — __m256d T0 = _mm256_shuffle_pd(kernel.packet[0], kernel.packet[1], 15);
911 Объявляет — __m256d T1 = _mm256_shuffle_pd(kernel.packet[0], kernel.packet[1], 0);
912 Объявляет — __m256d T2 = _mm256_shuffle_pd(kernel.packet[2], kernel.packet[3], 15);
913 Объявляет — __m256d T3 = _mm256_shuffle_pd(kernel.packet[2], kernel.packet[3], 0);
915 Записывает в kernel.packet[1] значение _mm256_permute2f128_pd(T0, T2, 32)
916 Записывает в kernel.packet[3] значение _mm256_permute2f128_pd(T0, T2, 49)
917 Записывает в kernel.packet[0] значение _mm256_permute2f128_pd(T1, T3, 32)
918 Записывает в kernel.packet[2] значение _mm256_permute2f128_pd(T1, T3, 49)
```

<a id="sym-1791903"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 921 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pblend(const Selector<8> & ifPacket,const Packet8f & thenPacket,const Packet8f & elsePacket)
```

AST · строки 921–926

```
922 Объявляет — const __m256 zero = _mm256_setzero_ps();
923 Объявляет — const __m256 select = _mm256_set_ps(ifPacket.select[7], ifPacket.select[6], ifPacket.select[5], ifPacket.select[4], ifPacket.select[3], ifPacket.select[2], ifPacket.select[1], ifPacket.select[0]);
924 Объявляет — __m256 false_mask = _mm256_cmp_ps(select, zero, _CMP_EQ_UQ);
925 Возвращает _mm256_blendv_ps(thenPacket, elsePacket, false_mask)
```

<a id="sym-1791904"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 927 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4d & thenPacket,const Packet4d & elsePacket)
```

AST · строки 927–932

```
928 Объявляет — const __m256d zero = _mm256_setzero_pd();
929 Объявляет — const __m256d select = _mm256_set_pd(ifPacket.select[3], ifPacket.select[2], ifPacket.select[1], ifPacket.select[0]);
930 Объявляет — __m256d false_mask = _mm256_cmp_pd(select, zero, _CMP_EQ_UQ);
931 Возвращает _mm256_blendv_pd(thenPacket, elsePacket, false_mask)
```

<a id="sym-1791905"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 938 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pset1(const Eigen::half & from)
```

Границы Ctags · строки 938–940

```
939 Возвращает _mm_set1_epi16(numext::bit_cast<numext::uint16_t>(from))
```

<a id="sym-1791906"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 942 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::pfirst(const Packet8h & from)
```

Границы Ctags · строки 942–944

```
943 Возвращает numext::bit_cast<Eigen::half>(static_cast<numext::uint16_t>(_mm_extract_epi16(from, 0)))
```

<a id="sym-1791907"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 946 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pload(const Eigen::half * from)
```

Границы Ctags · строки 946–948

```
947 Возвращает _mm_load_si128(reinterpret_cast<const __m128i*>(from))
```

<a id="sym-1791908"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 950 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::ploadu(const Eigen::half * from)
```

Границы Ctags · строки 950–952

```
951 Возвращает _mm_loadu_si128(reinterpret_cast<const __m128i*>(from))
```

<a id="sym-1791909"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 954 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(Eigen::half * to,const Packet8h & from)
```

AST · строки 954–956

```
955 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(to), from)
```

<a id="sym-1791910"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 958 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(Eigen::half * to,const Packet8h & from)
```

AST · строки 958–960

```
959 Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(to), from)
```

<a id="sym-1791911"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 963 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::ploaddup(const Eigen::half * from)
```

AST · строки 963–969

```
964 Объявляет — const numext::uint16_t a = numext::bit_cast<numext::uint16_t>(from[0]);
965 Объявляет — const numext::uint16_t b = numext::bit_cast<numext::uint16_t>(from[1]);
966 Объявляет — const numext::uint16_t c = numext::bit_cast<numext::uint16_t>(from[2]);
967 Объявляет — const numext::uint16_t d = numext::bit_cast<numext::uint16_t>(from[3]);
968 Возвращает _mm_set_epi16(d, d, c, c, b, b, a, a)
```

<a id="sym-1791912"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 972 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::ploadquad(const Eigen::half * from)
```

AST · строки 972–976

```
973 Объявляет — const numext::uint16_t a = numext::bit_cast<numext::uint16_t>(from[0]);
974 Объявляет — const numext::uint16_t b = numext::bit_cast<numext::uint16_t>(from[1]);
975 Возвращает _mm_set_epi16(b, b, b, b, a, a, a, a)
```

<a id="sym-1791913"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 978 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::ptrue(const Packet8h & a)
```

Возвращает результат _mm_cmpeq_epi32 с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–980

```
979 Возвращает _mm_cmpeq_epi32(a, a)
```

<a id="sym-1791914"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 983 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pabs(const Packet8h & a)
```

AST · строки 983–986

```
984 Объявляет — const __m128i sign_mask = _mm_set1_epi16(static_cast<numext::uint16_t>(0x8000));
985 Возвращает _mm_andnot_si128(sign_mask, a)
```

<a id="sym-1791915"></a>

## Eigen::internal::half2float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 988 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::half2float(const Packet8h & a)
```

AST с фрагментами · строки 988–1005

```
989 Ветка препроцессора — #ifdef EIGEN_HAS_FP16_C
990   Возвращает _mm256_cvtph_ps(a)
991   Ветка препроцессора — #else
992     Объявляет — EIGEN_ALIGN32 Eigen::half aux[8];
993     Вызывает pstore(aux, a)
994     Объявляет — float f0(aux[0]);
995     Объявляет — float f1(aux[1]);
996     Объявляет — float f2(aux[2]);
997     Объявляет — float f3(aux[3]);
998     Объявляет — float f4(aux[4]);
999     Объявляет — float f5(aux[5]);
1000     Объявляет — float f6(aux[6]);
1001     Объявляет — float f7(aux[7]);
1003     Возвращает _mm256_set_ps(f7, f6, f5, f4, f3, f2, f1, f0)
```

<a id="sym-1791916"></a>

## Eigen::internal::float2half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1007 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::float2half(const Packet8f & a)
```

AST с фрагментами · строки 1007–1023

```
1008 Ветка препроцессора — #ifdef EIGEN_HAS_FP16_C
1009   Возвращает _mm256_cvtps_ph(a, _MM_FROUND_TO_NEAREST_INT|_MM_FROUND_NO_EXC)
1010   Ветка препроцессора — #else
1011     Объявляет — EIGEN_ALIGN32 float aux[8];
1012     Вызывает pstore(aux, a)
1013     Объявляет — const numext::uint16_t s0 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[0]));
1014     Объявляет — const numext::uint16_t s1 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[1]));
1015     Объявляет — const numext::uint16_t s2 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[2]));
1016     Объявляет — const numext::uint16_t s3 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[3]));
1017     Объявляет — const numext::uint16_t s4 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[4]));
1018     Объявляет — const numext::uint16_t s5 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[5]));
1019     Объявляет — const numext::uint16_t s6 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[6]));
1020     Объявляет — const numext::uint16_t s7 = numext::bit_cast<numext::uint16_t>(Eigen::half(aux[7]));
1021     Возвращает _mm_set_epi16(s7, s6, s5, s4, s3, s2, s1, s0)
```

<a id="sym-1791917"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1026 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pmin(const Packet8h & a,const Packet8h & b)
```

Границы Ctags · строки 1026–1029

```
1028 Возвращает float2half(pmin<Packet8f>(half2float(a), half2float(b)))
```

<a id="sym-1791918"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1032 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pmax(const Packet8h & a,const Packet8h & b)
```

Границы Ctags · строки 1032–1035

```
1034 Возвращает float2half(pmax<Packet8f>(half2float(a), half2float(b)))
```

<a id="sym-1791919"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1038 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::plset(const half & a)
```

Границы Ctags · строки 1038–1040

```
1039 Возвращает float2half(plset<Packet8f>(static_cast<float>(a)))
```

<a id="sym-1791920"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1042 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::por(const Packet8h & a,const Packet8h & b)
```

Возвращает результат _mm_or_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1046

```
1045 Возвращает _mm_or_si128(a,b)
```

<a id="sym-1791921"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1047 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pxor(const Packet8h & a,const Packet8h & b)
```

Возвращает результат _mm_xor_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1049

```
1048 Возвращает _mm_xor_si128(a,b)
```

<a id="sym-1791922"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1050 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pand(const Packet8h & a,const Packet8h & b)
```

Возвращает результат _mm_and_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1050–1052

```
1051 Возвращает _mm_and_si128(a,b)
```

<a id="sym-1791923"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1053 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pandnot(const Packet8h & a,const Packet8h & b)
```

Возвращает результат _mm_andnot_si128 с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1053–1055

```
1054 Возвращает _mm_andnot_si128(b,a)
```

<a id="sym-1791924"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1057 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pselect(const Packet8h & mask,const Packet8h & a,const Packet8h & b)
```

Возвращает результат _mm_blendv_epi8 с аргументами b, a, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1059

```
1058 Возвращает _mm_blendv_epi8(b, a, mask)
```

<a id="sym-1791925"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1061 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pround(const Packet8h & a)
```

Границы Ctags · строки 1061–1063

```
1062 Возвращает float2half(pround<Packet8f>(half2float(a)))
```

<a id="sym-1791926"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1065 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::print(const Packet8h & a)
```

Границы Ctags · строки 1065–1067

```
1066 Возвращает float2half(print<Packet8f>(half2float(a)))
```

<a id="sym-1791927"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1069 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pceil(const Packet8h & a)
```

Границы Ctags · строки 1069–1071

```
1070 Возвращает float2half(pceil<Packet8f>(half2float(a)))
```

<a id="sym-1791928"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1073 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pfloor(const Packet8h & a)
```

Границы Ctags · строки 1073–1075

```
1074 Возвращает float2half(pfloor<Packet8f>(half2float(a)))
```

<a id="sym-1791929"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1077 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pcmp_eq(const Packet8h & a,const Packet8h & b)
```

AST · строки 1077–1079

```
1078 Возвращает Pack16To8(pcmp_eq(half2float(a), half2float(b)))
```

<a id="sym-1791930"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1081 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pcmp_le(const Packet8h & a,const Packet8h & b)
```

AST · строки 1081–1083

```
1082 Возвращает Pack16To8(pcmp_le(half2float(a), half2float(b)))
```

<a id="sym-1791931"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1085 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pcmp_lt(const Packet8h & a,const Packet8h & b)
```

AST · строки 1085–1087

```
1086 Возвращает Pack16To8(pcmp_lt(half2float(a), half2float(b)))
```

<a id="sym-1791932"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1089 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pcmp_lt_or_nan(const Packet8h & a,const Packet8h & b)
```

AST · строки 1089–1091

```
1090 Возвращает Pack16To8(pcmp_lt_or_nan(half2float(a), half2float(b)))
```

<a id="sym-1791933"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1093 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pconj(const Packet8h & a)
```

AST · строки 1093–1093

```
1093 Возвращает a
```

<a id="sym-1791934"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1095 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pnegate(const Packet8h & a)
```

AST · строки 1095–1098

```
1096 Объявляет — Packet8h sign_mask = _mm_set1_epi16(static_cast<numext::uint16_t>(0x8000));
1097 Возвращает _mm_xor_si128(a, sign_mask)
```

<a id="sym-1791935"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1100 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::padd(const Packet8h & a,const Packet8h & b)
```

Границы Ctags · строки 1100–1105

```
1101 Объявляет — Packet8f af = half2float(a);
1102 Объявляет — Packet8f bf = half2float(b);
1103 Объявляет — Packet8f rf = padd(af, bf);
1104 Возвращает float2half(rf)
```

<a id="sym-1791936"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1107 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::psub(const Packet8h & a,const Packet8h & b)
```

Границы Ctags · строки 1107–1112

```
1108 Объявляет — Packet8f af = half2float(a);
1109 Объявляет — Packet8f bf = half2float(b);
1110 Объявляет — Packet8f rf = psub(af, bf);
1111 Возвращает float2half(rf)
```

<a id="sym-1791937"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1114 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pmul(const Packet8h & a,const Packet8h & b)
```

Границы Ctags · строки 1114–1119

```
1115 Объявляет — Packet8f af = half2float(a);
1116 Объявляет — Packet8f bf = half2float(b);
1117 Объявляет — Packet8f rf = pmul(af, bf);
1118 Возвращает float2half(rf)
```

<a id="sym-1791938"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1121 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pdiv(const Packet8h & a,const Packet8h & b)
```

Границы Ctags · строки 1121–1126

```
1122 Объявляет — Packet8f af = half2float(a);
1123 Объявляет — Packet8f bf = half2float(b);
1124 Объявляет — Packet8f rf = pdiv(af, bf);
1125 Возвращает float2half(rf)
```

<a id="sym-1791939"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1128 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pgather(const Eigen::half * from,Index stride)
```

Границы Ctags · строки 1128–1139

```
1130 Объявляет — const numext::uint16_t s0 = numext::bit_cast<numext::uint16_t>(from[0*stride]);
1131 Объявляет — const numext::uint16_t s1 = numext::bit_cast<numext::uint16_t>(from[1*stride]);
1132 Объявляет — const numext::uint16_t s2 = numext::bit_cast<numext::uint16_t>(from[2*stride]);
1133 Объявляет — const numext::uint16_t s3 = numext::bit_cast<numext::uint16_t>(from[3*stride]);
1134 Объявляет — const numext::uint16_t s4 = numext::bit_cast<numext::uint16_t>(from[4*stride]);
1135 Объявляет — const numext::uint16_t s5 = numext::bit_cast<numext::uint16_t>(from[5*stride]);
1136 Объявляет — const numext::uint16_t s6 = numext::bit_cast<numext::uint16_t>(from[6*stride]);
1137 Объявляет — const numext::uint16_t s7 = numext::bit_cast<numext::uint16_t>(from[7*stride]);
1138 Возвращает _mm_set_epi16(s7, s6, s5, s4, s3, s2, s1, s0)
```

<a id="sym-1791940"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1141 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pscatter(Eigen::half * to,const Packet8h & from,Index stride)
```

AST с фрагментами · строки 1141–1153

```
1143 Объявляет — EIGEN_ALIGN32 Eigen::half aux[8];
1144 Вызывает pstore(aux, from)
1145 Записывает в to[stride*0] значение aux[0]
1146 Записывает в to[stride*1] значение aux[1]
1147 Записывает в to[stride*2] значение aux[2]
1148 Записывает в to[stride*3] значение aux[3]
1149 Записывает в to[stride*4] значение aux[4]
1150 Записывает в to[stride*5] значение aux[5]
1151 Записывает в to[stride*6] значение aux[6]
1152 Записывает в to[stride*7] значение aux[7]
```

<a id="sym-1791941"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1155 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux(const Packet8h & a)
```

Границы Ctags · строки 1155–1159

```
1156 Объявляет — Packet8f af = half2float(a);
1157 Объявляет — float reduced = predux<Packet8f>(af);
1158 Возвращает Eigen::half(reduced)
```

<a id="sym-1791942"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1161 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_max(const Packet8h & a)
```

Границы Ctags · строки 1161–1165

```
1162 Объявляет — Packet8f af = half2float(a);
1163 Объявляет — float reduced = predux_max<Packet8f>(af);
1164 Возвращает Eigen::half(reduced)
```

<a id="sym-1791943"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1167 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_min(const Packet8h & a)
```

Границы Ctags · строки 1167–1171

```
1168 Объявляет — Packet8f af = half2float(a);
1169 Объявляет — float reduced = predux_min<Packet8f>(af);
1170 Возвращает Eigen::half(reduced)
```

<a id="sym-1791944"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1173 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_mul(const Packet8h & a)
```

Границы Ctags · строки 1173–1177

```
1174 Объявляет — Packet8f af = half2float(a);
1175 Объявляет — float reduced = predux_mul<Packet8f>(af);
1176 Возвращает Eigen::half(reduced)
```

<a id="sym-1791945"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1179 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::preverse(const Packet8h & a)
```

AST · строки 1179–1183

```
1181 Объявляет — __m128i m = _mm_setr_epi8(14,15,12,13,10,11,8,9,6,7,4,5,2,3,0,1);
1182 Возвращает _mm_shuffle_epi8(a,m)
```

<a id="sym-1791946"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1186 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8h,8> & kernel)
```

AST · строки 1186–1231

```
1187 Объявляет — __m128i a = kernel.packet[0];
1188 Объявляет — __m128i b = kernel.packet[1];
1189 Объявляет — __m128i c = kernel.packet[2];
1190 Объявляет — __m128i d = kernel.packet[3];
1191 Объявляет — __m128i e = kernel.packet[4];
1192 Объявляет — __m128i f = kernel.packet[5];
1193 Объявляет — __m128i g = kernel.packet[6];
1194 Объявляет — __m128i h = kernel.packet[7];
1196 Объявляет — __m128i a03b03 = _mm_unpacklo_epi16(a, b);
1197 Объявляет — __m128i c03d03 = _mm_unpacklo_epi16(c, d);
1198 Объявляет — __m128i e03f03 = _mm_unpacklo_epi16(e, f);
1199 Объявляет — __m128i g03h03 = _mm_unpacklo_epi16(g, h);
1200 Объявляет — __m128i a47b47 = _mm_unpackhi_epi16(a, b);
1201 Объявляет — __m128i c47d47 = _mm_unpackhi_epi16(c, d);
1202 Объявляет — __m128i e47f47 = _mm_unpackhi_epi16(e, f);
1203 Объявляет — __m128i g47h47 = _mm_unpackhi_epi16(g, h);
1205 Объявляет — __m128i a01b01c01d01 = _mm_unpacklo_epi32(a03b03, c03d03);
1206 Объявляет — __m128i a23b23c23d23 = _mm_unpackhi_epi32(a03b03, c03d03);
1207 Объявляет — __m128i e01f01g01h01 = _mm_unpacklo_epi32(e03f03, g03h03);
1208 Объявляет — __m128i e23f23g23h23 = _mm_unpackhi_epi32(e03f03, g03h03);
1209 Объявляет — __m128i a45b45c45d45 = _mm_unpacklo_epi32(a47b47, c47d47);
1210 Объявляет — __m128i a67b67c67d67 = _mm_unpackhi_epi32(a47b47, c47d47);
1211 Объявляет — __m128i e45f45g45h45 = _mm_unpacklo_epi32(e47f47, g47h47);
1212 Объявляет — __m128i e67f67g67h67 = _mm_unpackhi_epi32(e47f47, g47h47);
1214 Объявляет — __m128i a0b0c0d0e0f0g0h0 = _mm_unpacklo_epi64(a01b01c01d01, e01f01g01h01);
1215 Объявляет — __m128i a1b1c1d1e1f1g1h1 = _mm_unpackhi_epi64(a01b01c01d01, e01f01g01h01);
1216 Объявляет — __m128i a2b2c2d2e2f2g2h2 = _mm_unpacklo_epi64(a23b23c23d23, e23f23g23h23);
1217 Объявляет — __m128i a3b3c3d3e3f3g3h3 = _mm_unpackhi_epi64(a23b23c23d23, e23f23g23h23);
1218 Объявляет — __m128i a4b4c4d4e4f4g4h4 = _mm_unpacklo_epi64(a45b45c45d45, e45f45g45h45);
1219 Объявляет — __m128i a5b5c5d5e5f5g5h5 = _mm_unpackhi_epi64(a45b45c45d45, e45f45g45h45);
1220 Объявляет — __m128i a6b6c6d6e6f6g6h6 = _mm_unpacklo_epi64(a67b67c67d67, e67f67g67h67);
1221 Объявляет — __m128i a7b7c7d7e7f7g7h7 = _mm_unpackhi_epi64(a67b67c67d67, e67f67g67h67);
1223 Записывает в kernel.packet[0] значение a0b0c0d0e0f0g0h0
1224 Записывает в kernel.packet[1] значение a1b1c1d1e1f1g1h1
1225 Записывает в kernel.packet[2] значение a2b2c2d2e2f2g2h2
1226 Записывает в kernel.packet[3] значение a3b3c3d3e3f3g3h3
1227 Записывает в kernel.packet[4] значение a4b4c4d4e4f4g4h4
1228 Записывает в kernel.packet[5] значение a5b5c5d5e5f5g5h5
1229 Записывает в kernel.packet[6] значение a6b6c6d6e6f6g6h6
1230 Записывает в kernel.packet[7] значение a7b7c7d7e7f7g7h7
```

<a id="sym-1791947"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1234 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8h,4> & kernel)
```

AST с фрагментами · строки 1234–1256

```
1235 Объявляет — EIGEN_ALIGN32 Eigen::half in[4][8];
1236 Вызывает pstore<Eigen::half>(in[0], kernel.packet[0])
1237 Вызывает pstore<Eigen::half>(in[1], kernel.packet[1])
1238 Вызывает pstore<Eigen::half>(in[2], kernel.packet[2])
1239 Вызывает pstore<Eigen::half>(in[3], kernel.packet[3])
1241 Объявляет — EIGEN_ALIGN32 Eigen::half out[4][8];
1243 Цикл — for (int i = 0; i < 4; ++i)
1244   Цикл — for (int j = 0; j < 4; ++j)
1245     Записывает в out[i][j] значение in[j][2*i]
1247   Цикл — for (int j = 0; j < 4; ++j)
1248     Записывает в out[i][j+4] значение in[j][2*i+1]
1252 Записывает в kernel.packet[0] значение pload<Packet8h>(out[0])
1253 Записывает в kernel.packet[1] значение pload<Packet8h>(out[1])
1254 Записывает в kernel.packet[2] значение pload<Packet8h>(out[2])
1255 Записывает в kernel.packet[3] значение pload<Packet8h>(out[3])
```

<a id="sym-1791948"></a>

## Eigen::internal::Bf16ToF32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1260 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::Bf16ToF32(const Packet8bf & a)
```

AST · строки 1260–1271

```
1261 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
1262   Объявляет — __m256i extend = _mm256_cvtepu16_epi32(a);
1263   Возвращает _mm256_castsi256_ps(_mm256_slli_epi32(extend, 16))
1264   Ветка препроцессора — #else
1265     Объявляет — __m128i lo = _mm_cvtepu16_epi32(a);
1266     Объявляет — __m128i hi = _mm_cvtepu16_epi32(_mm_srli_si128(a, 8));
1267     Объявляет — __m128i lo_shift = _mm_slli_epi32(lo, 16);
1268     Объявляет — __m128i hi_shift = _mm_slli_epi32(hi, 16);
1269     Возвращает _mm256_castsi256_ps(_mm256_insertf128_si256(_mm256_castsi128_si256(lo_shift), hi_shift, 1))
```

<a id="sym-1791949"></a>

## Eigen::internal::F32ToBf16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1274 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::F32ToBf16(const Packet8f & a)
```

AST · строки 1274–1321

```
1275 Объявляет — Packet8bf r;
1277 Объявляет — __m256i input = _mm256_castps_si256(a);
1279 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX2
1281   Объявляет — __m256i t = _mm256_srli_epi32(input, 16);
1283   Записывает в t значение _mm256_and_si256(t, _mm256_set1_epi32(1))
1285   Записывает в t значение _mm256_add_epi32(t, _mm256_set1_epi32(0x7fff))
1287   Записывает в t значение _mm256_add_epi32(t, input)
1289   Записывает в t значение _mm256_srli_epi32(t, 16)
1291   Объявляет — __m256 mask = _mm256_cmp_ps(a, a, _CMP_ORD_Q);
1292   Объявляет — __m256i nan = _mm256_set1_epi32(0x7fc0);
1293   Записывает в t значение _mm256_blendv_epi8(nan, t, _mm256_castps_si256(mask))
1295   Возвращает _mm_packus_epi32(_mm256_extractf128_si256(t, 0), _mm256_extractf128_si256(t, 1))
1297   Ветка препроцессора — #else
1299     Объявляет — __m128i lo = _mm_srli_epi32(_mm256_extractf128_si256(input, 0), 16);
1300     Объявляет — __m128i hi = _mm_srli_epi32(_mm256_extractf128_si256(input, 1), 16);
1302     Записывает в lo значение _mm_and_si128(lo, _mm_set1_epi32(1))
1303     Записывает в hi значение _mm_and_si128(hi, _mm_set1_epi32(1))
1305     Записывает в lo значение _mm_add_epi32(lo, _mm_set1_epi32(0x7fff))
1306     Записывает в hi значение _mm_add_epi32(hi, _mm_set1_epi32(0x7fff))
1308     Записывает в lo значение _mm_add_epi32(lo, _mm256_extractf128_si256(input, 0))
1309     Записывает в hi значение _mm_add_epi32(hi, _mm256_extractf128_si256(input, 1))
1311     Записывает в lo значение _mm_srli_epi32(lo, 16)
1312     Записывает в hi значение _mm_srli_epi32(hi, 16)
1314     Объявляет — __m256 mask = _mm256_cmp_ps(a, a, _CMP_ORD_Q);
1315     Объявляет — __m128i nan = _mm_set1_epi32(0x7fc0);
1316     Записывает в lo значение _mm_blendv_epi8(nan, lo, _mm_castps_si128(_mm256_castps256_ps128(mask)))
1317     Записывает в hi значение _mm_blendv_epi8(nan, hi, _mm_castps_si128(_mm256_extractf128_ps(mask, 1)))
1319     Возвращает _mm_packus_epi32(lo, hi)
```

<a id="sym-1791950"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1323 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pset1(const bfloat16 & from)
```

Границы Ctags · строки 1323–1325

```
1324 Возвращает _mm_set1_epi16(numext::bit_cast<numext::uint16_t>(from))
```

<a id="sym-1791951"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1327 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::pfirst(const Packet8bf & from)
```

Границы Ctags · строки 1327–1329

```
1328 Возвращает numext::bit_cast<bfloat16>(static_cast<numext::uint16_t>(_mm_extract_epi16(from, 0)))
```

<a id="sym-1791952"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1331 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pload(const bfloat16 * from)
```

Границы Ctags · строки 1331–1333

```
1332 Возвращает _mm_load_si128(reinterpret_cast<const __m128i*>(from))
```

<a id="sym-1791953"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1335 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ploadu(const bfloat16 * from)
```

Границы Ctags · строки 1335–1337

```
1336 Возвращает _mm_loadu_si128(reinterpret_cast<const __m128i*>(from))
```

<a id="sym-1791954"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1339 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(bfloat16 * to,const Packet8bf & from)
```

AST · строки 1339–1341

```
1340 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(to), from)
```

<a id="sym-1791955"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1343 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(bfloat16 * to,const Packet8bf & from)
```

AST · строки 1343–1345

```
1344 Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(to), from)
```

<a id="sym-1791956"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1348 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ploaddup(const bfloat16 * from)
```

AST · строки 1348–1354

```
1349 Объявляет — const numext::uint16_t a = numext::bit_cast<numext::uint16_t>(from[0]);
1350 Объявляет — const numext::uint16_t b = numext::bit_cast<numext::uint16_t>(from[1]);
1351 Объявляет — const numext::uint16_t c = numext::bit_cast<numext::uint16_t>(from[2]);
1352 Объявляет — const numext::uint16_t d = numext::bit_cast<numext::uint16_t>(from[3]);
1353 Возвращает _mm_set_epi16(d, d, c, c, b, b, a, a)
```

<a id="sym-1791957"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1357 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ploadquad(const bfloat16 * from)
```

AST · строки 1357–1361

```
1358 Объявляет — const numext::uint16_t a = numext::bit_cast<numext::uint16_t>(from[0]);
1359 Объявляет — const numext::uint16_t b = numext::bit_cast<numext::uint16_t>(from[1]);
1360 Возвращает _mm_set_epi16(b, b, b, b, a, a, a, a)
```

<a id="sym-1791958"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1363 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ptrue(const Packet8bf & a)
```

Возвращает результат _mm_cmpeq_epi32 с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1363–1365

```
1364 Возвращает _mm_cmpeq_epi32(a, a)
```

<a id="sym-1791959"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1368 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pabs(const Packet8bf & a)
```

AST · строки 1368–1371

```
1369 Объявляет — const __m128i sign_mask = _mm_set1_epi16(static_cast<numext::uint16_t>(0x8000));
1370 Возвращает _mm_andnot_si128(sign_mask, a)
```

<a id="sym-1791960"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1374 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmin(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 1374–1377

```
1376 Возвращает F32ToBf16(pmin<Packet8f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791961"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1380 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmax(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 1380–1383

```
1382 Возвращает F32ToBf16(pmax<Packet8f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791962"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1386 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::plset(const bfloat16 & a)
```

Границы Ctags · строки 1386–1388

```
1387 Возвращает F32ToBf16(plset<Packet8f>(static_cast<float>(a)))
```

<a id="sym-1791963"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1390 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::por(const Packet8bf & a,const Packet8bf & b)
```

Возвращает результат _mm_or_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1390–1392

```
1391 Возвращает _mm_or_si128(a,b)
```

<a id="sym-1791964"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1393 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pxor(const Packet8bf & a,const Packet8bf & b)
```

Возвращает результат _mm_xor_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1395

```
1394 Возвращает _mm_xor_si128(a,b)
```

<a id="sym-1791965"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1396 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pand(const Packet8bf & a,const Packet8bf & b)
```

Возвращает результат _mm_and_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1398

```
1397 Возвращает _mm_and_si128(a,b)
```

<a id="sym-1791966"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1399 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pandnot(const Packet8bf & a,const Packet8bf & b)
```

Возвращает результат _mm_andnot_si128 с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1399–1401

```
1400 Возвращает _mm_andnot_si128(b,a)
```

<a id="sym-1791967"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1403 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pselect(const Packet8bf & mask,const Packet8bf & a,const Packet8bf & b)
```

Возвращает результат _mm_blendv_epi8 с аргументами b, a, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1405

```
1404 Возвращает _mm_blendv_epi8(b, a, mask)
```

<a id="sym-1791968"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1407 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pround(const Packet8bf & a)
```

Границы Ctags · строки 1407–1410

```
1409 Возвращает F32ToBf16(pround<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791969"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1412 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::print(const Packet8bf & a)
```

Границы Ctags · строки 1412–1414

```
1413 Возвращает F32ToBf16(print<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791970"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1416 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pceil(const Packet8bf & a)
```

Границы Ctags · строки 1416–1418

```
1417 Возвращает F32ToBf16(pceil<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791971"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1420 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pfloor(const Packet8bf & a)
```

Границы Ctags · строки 1420–1422

```
1421 Возвращает F32ToBf16(pfloor<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791972"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1424 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_eq(const Packet8bf & a,const Packet8bf & b)
```

AST · строки 1424–1426

```
1425 Возвращает Pack16To8(pcmp_eq(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791973"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1428 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_le(const Packet8bf & a,const Packet8bf & b)
```

AST · строки 1428–1430

```
1429 Возвращает Pack16To8(pcmp_le(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791974"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1432 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_lt(const Packet8bf & a,const Packet8bf & b)
```

AST · строки 1432–1434

```
1433 Возвращает Pack16To8(pcmp_lt(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791975"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1436 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_lt_or_nan(const Packet8bf & a,const Packet8bf & b)
```

AST · строки 1436–1438

```
1437 Возвращает Pack16To8(pcmp_lt_or_nan(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791976"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1440 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pconj(const Packet8bf & a)
```

AST · строки 1440–1440

```
1440 Возвращает a
```

<a id="sym-1791977"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1442 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pnegate(const Packet8bf & a)
```

AST · строки 1442–1445

```
1443 Объявляет — Packet8bf sign_mask = _mm_set1_epi16(static_cast<numext::uint16_t>(0x8000));
1444 Возвращает _mm_xor_si128(a, sign_mask)
```

<a id="sym-1791978"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1447 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::padd(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 1447–1449

```
1448 Возвращает F32ToBf16(padd<Packet8f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791979"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1451 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::psub(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 1451–1453

```
1452 Возвращает F32ToBf16(psub<Packet8f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791980"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1455 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmul(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 1455–1457

```
1456 Возвращает F32ToBf16(pmul<Packet8f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791981"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1459 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pdiv(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 1459–1461

```
1460 Возвращает F32ToBf16(pdiv<Packet8f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1791982"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1464 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pgather(const bfloat16 * from,Index stride)
```

Границы Ctags · строки 1464–1475

```
1466 Объявляет — const numext::uint16_t s0 = numext::bit_cast<numext::uint16_t>(from[0*stride]);
1467 Объявляет — const numext::uint16_t s1 = numext::bit_cast<numext::uint16_t>(from[1*stride]);
1468 Объявляет — const numext::uint16_t s2 = numext::bit_cast<numext::uint16_t>(from[2*stride]);
1469 Объявляет — const numext::uint16_t s3 = numext::bit_cast<numext::uint16_t>(from[3*stride]);
1470 Объявляет — const numext::uint16_t s4 = numext::bit_cast<numext::uint16_t>(from[4*stride]);
1471 Объявляет — const numext::uint16_t s5 = numext::bit_cast<numext::uint16_t>(from[5*stride]);
1472 Объявляет — const numext::uint16_t s6 = numext::bit_cast<numext::uint16_t>(from[6*stride]);
1473 Объявляет — const numext::uint16_t s7 = numext::bit_cast<numext::uint16_t>(from[7*stride]);
1474 Возвращает _mm_set_epi16(s7, s6, s5, s4, s3, s2, s1, s0)
```

<a id="sym-1791983"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1477 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pscatter(bfloat16 * to,const Packet8bf & from,Index stride)
```

AST с фрагментами · строки 1477–1489

```
1479 Объявляет — EIGEN_ALIGN32 bfloat16 aux[8];
1480 Вызывает pstore(aux, from)
1481 Записывает в to[stride*0] значение aux[0]
1482 Записывает в to[stride*1] значение aux[1]
1483 Записывает в to[stride*2] значение aux[2]
1484 Записывает в to[stride*3] значение aux[3]
1485 Записывает в to[stride*4] значение aux[4]
1486 Записывает в to[stride*5] значение aux[5]
1487 Записывает в to[stride*6] значение aux[6]
1488 Записывает в to[stride*7] значение aux[7]
```

<a id="sym-1791984"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1491 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux(const Packet8bf & a)
```

Границы Ctags · строки 1491–1493

```
1492 Возвращает static_cast<bfloat16>(predux<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791985"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1495 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_max(const Packet8bf & a)
```

AST · строки 1495–1497

```
1496 Возвращает static_cast<bfloat16>(predux_max<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791986"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1499 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_min(const Packet8bf & a)
```

AST · строки 1499–1501

```
1500 Возвращает static_cast<bfloat16>(predux_min<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791987"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1503 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_mul(const Packet8bf & a)
```

AST · строки 1503–1505

```
1504 Возвращает static_cast<bfloat16>(predux_mul<Packet8f>(Bf16ToF32(a)))
```

<a id="sym-1791988"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1507 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::preverse(const Packet8bf & a)
```

AST · строки 1507–1511

```
1509 Объявляет — __m128i m = _mm_setr_epi8(14,15,12,13,10,11,8,9,6,7,4,5,2,3,0,1);
1510 Возвращает _mm_shuffle_epi8(a,m)
```

<a id="sym-1791989"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1514 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8bf,8> & kernel)
```

AST · строки 1514–1550

```
1515 Объявляет — __m128i a = kernel.packet[0];
1516 Объявляет — __m128i b = kernel.packet[1];
1517 Объявляет — __m128i c = kernel.packet[2];
1518 Объявляет — __m128i d = kernel.packet[3];
1519 Объявляет — __m128i e = kernel.packet[4];
1520 Объявляет — __m128i f = kernel.packet[5];
1521 Объявляет — __m128i g = kernel.packet[6];
1522 Объявляет — __m128i h = kernel.packet[7];
1524 Объявляет — __m128i a03b03 = _mm_unpacklo_epi16(a, b);
1525 Объявляет — __m128i c03d03 = _mm_unpacklo_epi16(c, d);
1526 Объявляет — __m128i e03f03 = _mm_unpacklo_epi16(e, f);
1527 Объявляет — __m128i g03h03 = _mm_unpacklo_epi16(g, h);
1528 Объявляет — __m128i a47b47 = _mm_unpackhi_epi16(a, b);
1529 Объявляет — __m128i c47d47 = _mm_unpackhi_epi16(c, d);
1530 Объявляет — __m128i e47f47 = _mm_unpackhi_epi16(e, f);
1531 Объявляет — __m128i g47h47 = _mm_unpackhi_epi16(g, h);
1533 Объявляет — __m128i a01b01c01d01 = _mm_unpacklo_epi32(a03b03, c03d03);
1534 Объявляет — __m128i a23b23c23d23 = _mm_unpackhi_epi32(a03b03, c03d03);
1535 Объявляет — __m128i e01f01g01h01 = _mm_unpacklo_epi32(e03f03, g03h03);
1536 Объявляет — __m128i e23f23g23h23 = _mm_unpackhi_epi32(e03f03, g03h03);
1537 Объявляет — __m128i a45b45c45d45 = _mm_unpacklo_epi32(a47b47, c47d47);
1538 Объявляет — __m128i a67b67c67d67 = _mm_unpackhi_epi32(a47b47, c47d47);
1539 Объявляет — __m128i e45f45g45h45 = _mm_unpacklo_epi32(e47f47, g47h47);
1540 Объявляет — __m128i e67f67g67h67 = _mm_unpackhi_epi32(e47f47, g47h47);
1542 Записывает в kernel.packet[0] значение _mm_unpacklo_epi64(a01b01c01d01, e01f01g01h01)
1543 Записывает в kernel.packet[1] значение _mm_unpackhi_epi64(a01b01c01d01, e01f01g01h01)
1544 Записывает в kernel.packet[2] значение _mm_unpacklo_epi64(a23b23c23d23, e23f23g23h23)
1545 Записывает в kernel.packet[3] значение _mm_unpackhi_epi64(a23b23c23d23, e23f23g23h23)
1546 Записывает в kernel.packet[4] значение _mm_unpacklo_epi64(a45b45c45d45, e45f45g45h45)
1547 Записывает в kernel.packet[5] значение _mm_unpackhi_epi64(a45b45c45d45, e45f45g45h45)
1548 Записывает в kernel.packet[6] значение _mm_unpacklo_epi64(a67b67c67d67, e67f67g67h67)
1549 Записывает в kernel.packet[7] значение _mm_unpackhi_epi64(a67b67c67d67, e67f67g67h67)
```

<a id="sym-1791990"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/PacketMath.h, строка 1553 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8bf,4> & kernel)
```

AST · строки 1553–1568

```
1554 Объявляет — __m128i a = kernel.packet[0];
1555 Объявляет — __m128i b = kernel.packet[1];
1556 Объявляет — __m128i c = kernel.packet[2];
1557 Объявляет — __m128i d = kernel.packet[3];
1559 Объявляет — __m128i ab_03 = _mm_unpacklo_epi16(a, b);
1560 Объявляет — __m128i cd_03 = _mm_unpacklo_epi16(c, d);
1561 Объявляет — __m128i ab_47 = _mm_unpackhi_epi16(a, b);
1562 Объявляет — __m128i cd_47 = _mm_unpackhi_epi16(c, d);
1564 Записывает в kernel.packet[0] значение _mm_unpacklo_epi32(ab_03, cd_03)
1565 Записывает в kernel.packet[1] значение _mm_unpackhi_epi32(ab_03, cd_03)
1566 Записывает в kernel.packet[2] значение _mm_unpacklo_epi32(ab_47, cd_47)
1567 Записывает в kernel.packet[3] значение _mm_unpackhi_epi32(ab_47, cd_47)
```

<a id="sym-1791991"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 79 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::pcast(const Packet8f & a)
```

Возвращает результат _mm256_cvttps_epi32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–81

```
80 Возвращает _mm256_cvttps_epi32(a)
```

<a id="sym-1791992"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 83 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcast(const Packet8i & a)
```

Возвращает результат _mm256_cvtepi32_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–85

```
84 Возвращает _mm256_cvtepi32_ps(a)
```

<a id="sym-1791993"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 87 · function

```
EIGEN_STRONG_INLINE Packet8i Eigen::internal::preinterpret(const Packet8f & a)
```

Возвращает результат _mm256_castps_si256 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает _mm256_castps_si256(a)
```

<a id="sym-1791994"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 91 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::preinterpret(const Packet8i & a)
```

Возвращает результат _mm256_castsi256_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает _mm256_castsi256_ps(a)
```

<a id="sym-1791995"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 95 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcast(const Packet8h & a)
```

Возвращает результат half2float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–97

```
96 Возвращает half2float(a)
```

<a id="sym-1791996"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 99 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::pcast(const Packet8bf & a)
```

Возвращает результат Bf16ToF32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–101

```
100 Возвращает Bf16ToF32(a)
```

<a id="sym-1791997"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 103 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::pcast(const Packet8f & a)
```

Возвращает результат float2half с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–105

```
104 Возвращает float2half(a)
```

<a id="sym-1791998"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX/TypeCasting.h, строка 107 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcast(const Packet8f & a)
```

Возвращает результат F32ToBf16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–109

```
108 Возвращает F32ToBf16(a)
```

<a id="sym-1791999"></a>

## Eigen::internal::Packet8cf::Packet8cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 20 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet8cf::Packet8cf()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1792000"></a>

## Eigen::internal::Packet8cf::Packet8cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 21 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet8cf::Packet8cf(const __m512 & a)
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

