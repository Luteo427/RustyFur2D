# Записи 1798001–1799000

[По модулям](README.md) · [Предыдущий том](symbols-1798.md) · [Следующий том](symbols-1800.md)

<a id="sym-1798001"></a>

## Eigen::SparseMatrix::setFromTriplets

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 452 · prototype

```
void Eigen::SparseMatrix::setFromTriplets(const InputIterators & begin,const InputIterators & end)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798043)

<a id="sym-1798002"></a>

## Eigen::SparseMatrix::setFromTriplets

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 455 · prototype

```
void Eigen::SparseMatrix::setFromTriplets(const InputIterators & begin,const InputIterators & end,DupFunctor dup_func)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798044)

<a id="sym-1798003"></a>

## Eigen::SparseMatrix::sumupDuplicates

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 457 · function

```
void Eigen::SparseMatrix::sumupDuplicates()
```

AST · строки 457–457

```
457 Вызывает collapseDuplicates(internal::scalar_sum_op<Scalar,Scalar>())
```

<a id="sym-1798004"></a>

## Eigen::SparseMatrix::collapseDuplicates

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 460 · prototype

```
void Eigen::SparseMatrix::collapseDuplicates(DupFunctor dup_func=DupFunctor ())
```

[Разбор связанной реализации](symbols-1799.md#sym-1798045)

<a id="sym-1798005"></a>

## Eigen::SparseMatrix::insertByOuterInner

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 466 · function

```
Scalar & Eigen::SparseMatrix::insertByOuterInner(Index j,Index i)
```

Возвращает результат insert с аргументами IsRowMajor ? j : i, IsRowMajor ? i : j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 466–469

```
468 Возвращает insert(IsRowMajor ? j : i, IsRowMajor ? i : j)
```

<a id="sym-1798006"></a>

## Eigen::SparseMatrix::makeCompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 473 · function

```
void Eigen::SparseMatrix::makeCompressed()
```

AST · строки 473–503

```
475 Если (isCompressed())
476   Завершает вызов без значения
478 Вызывает eigen_internal_assert(m_outerIndex!=0 && m_outerSize>0)
480 Объявляет — Index oldStart = m_outerIndex[1];
481 Записывает в m_outerIndex[1] значение m_innerNonZeros[0]
482 Цикл — for(Index j=1; j<m_outerSize; ++j)
484   Объявляет — Index nextOldStart = m_outerIndex[j+1];
485   Объявляет — Index offset = oldStart - m_outerIndex[j];
486   Если (offset>0)
488     Цикл — for(Index k=0; k<m_innerNonZeros[j]; ++k)
490       Записывает в m_data.index(m_outerIndex[j]+k) значение m_data.index(oldStart+k)
491       Записывает в m_data.value(m_outerIndex[j]+k) значение m_data.value(oldStart+k)
494   Записывает в m_outerIndex[j+1] значение m_outerIndex[j] + m_innerNonZeros[j]
495   Записывает в oldStart значение nextOldStart
498 Вызывает EIGEN_STD_FREE(m_innerNonZeros)
500 Записывает в m_innerNonZeros значение 0
501 Вызывает m_data.resize(m_outerIndex[m_outerSize])
502 Вызывает m_data.squeeze()
```

<a id="sym-1798007"></a>

## Eigen::SparseMatrix::uncompress

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 506 · function

```
void Eigen::SparseMatrix::uncompress()
```

AST · строки 506–517

```
508 Если (m_innerNonZeros != 0)
509   Завершает вызов без значения
511 Записывает в m_innerNonZeros значение static_cast<StorageIndex*>(EIGEN_STD_MALLOC(m_outerSize * sizeof(StorageIndex)))
513 Цикл — for (Index i = 0; i < m_outerSize; i++)
515   Записывает в m_innerNonZeros[i] значение m_outerIndex[i+1] - m_outerIndex[i]
```

<a id="sym-1798008"></a>

## Eigen::SparseMatrix::prune

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 520 · function

```
void Eigen::SparseMatrix::prune(const Scalar & reference,const RealScalar & epsilon=NumTraits<RealScalar>::dummy_precision ())
```

AST · строки 520–523

```
522 Вызывает prune(default_prunning_func(reference,epsilon))
```

<a id="sym-1798009"></a>

## Eigen::SparseMatrix::prune

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 533 · function

```
void Eigen::SparseMatrix::prune(const KeepFunc & keep=KeepFunc ())
```

AST · строки 533–556

```
536 Вызывает makeCompressed()
538 Объявляет — StorageIndex k = 0;
539 Цикл — for(Index j=0; j<m_outerSize; ++j)
541   Объявляет — Index previousStart = m_outerIndex[j];
542   Записывает в m_outerIndex[j] значение k
543   Объявляет — Index end = m_outerIndex[j+1];
544   Цикл — for(Index i=previousStart; i<end; ++i)
546     Если (keep(IsRowMajor?j:m_data.index(i), IsRowMajor?m_data.index(i):j, m_data.value(i)))
548       Записывает в m_data.value(k) значение m_data.value(i)
549       Записывает в m_data.index(k) значение m_data.index(i)
550       Операция — ++k
554 Записывает в m_outerIndex[m_outerSize] значение k
555 Вызывает m_data.resize(k,0)
```

<a id="sym-1798010"></a>

## Eigen::SparseMatrix::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 566 · function

```
void Eigen::SparseMatrix::conservativeResize(Index rows,Index cols)
```

AST · строки 566–633

```
569 Если (this->rows() == rows && this->cols() == cols)
569   Завершает вызов без значения
572 Если (rows==0 || cols==0)
572   Возвращает resize(rows,cols)
574 Объявляет — Index innerChange = IsRowMajor ? cols - this->cols() : rows - this->rows();
575 Объявляет — Index outerChange = IsRowMajor ? rows - this->rows() : cols - this->cols();
576 Объявляет — StorageIndex newInnerSize = convert_index(IsRowMajor ? cols : rows);
579 Если (m_innerNonZeros)
583   Объявляет — StorageIndex *newInnerNonZeros = static_cast<StorageIndex*>(EIGEN_STD_REALLOC(m_innerNonZeros, (m_outerSize + outerChange) * sizeof(StorageIndex)));
585   Если (!newInnerNonZeros)
585     Вызывает internal::throw_std_bad_alloc()
586   Записывает в m_innerNonZeros значение newInnerNonZeros
588   Цикл — for(Index i=m_outerSize; i<m_outerSize+outerChange; i++)
589     Записывает в m_innerNonZeros[i] значение 0
591 Иначе
591   Если (innerChange < 0)
595     Записывает в m_innerNonZeros значение static_cast<StorageIndex*>(EIGEN_STD_MALLOC((m_outerSize + outerChange) * sizeof(StorageIndex)))
597     Если (!m_innerNonZeros)
597       Вызывает internal::throw_std_bad_alloc()
598     Цикл — for(Index i = 0; i < m_outerSize + (std::min)(outerChange, Index(0)); i++)
599       Записывает в m_innerNonZeros[i] значение m_outerIndex[i+1] - m_outerIndex[i]
600     Цикл — for(Index i = m_outerSize; i < m_outerSize + outerChange; i++)
601       Записывает в m_innerNonZeros[i] значение 0
605 Если (m_innerNonZeros && innerChange < 0)
607   Цикл — for(Index i = 0; i < m_outerSize + (std::min)(outerChange, Index(0)); i++)
609     Объявляет — StorageIndex &n = m_innerNonZeros[i];
610     Объявляет — StorageIndex start = m_outerIndex[i];
611     Цикл с условием — while (n > 0 && m_data.index(start+n-1) >= newInnerSize)
611       Операция — --n
615 Записывает в m_innerSize значение newInnerSize
618 Если (outerChange == 0)
619   Завершает вызов без значения
622 Объявляет — StorageIndex *newOuterIndex = static_cast<StorageIndex*>(EIGEN_STD_REALLOC(m_outerIndex, (m_outerSize + outerChange + 1) * sizeof(StorageIndex)));
624 Если (!newOuterIndex)
624   Вызывает internal::throw_std_bad_alloc()
625 Записывает в m_outerIndex значение newOuterIndex
626 Если (outerChange > 0)
628   Объявляет — StorageIndex lastIdx = m_outerSize == 0 ? 0 : m_outerIndex[m_outerSize];
629   Цикл — for(Index i=m_outerSize; i<m_outerSize+outerChange+1; i++)
630     Записывает в m_outerIndex[i] значение lastIdx
632 Обновляет m_outerSize операцией += с outerChange
```

<a id="sym-1798011"></a>

## Eigen::SparseMatrix::resize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 642 · function

```
void Eigen::SparseMatrix::resize(Index rows,Index cols)
```

AST · строки 642–665

```
644 Объявляет — const Index outerSize = IsRowMajor ? rows : cols;
645 Записывает в m_innerSize значение IsRowMajor ? cols : rows
646 Вызывает m_data.clear()
647 Если (m_outerSize != outerSize || m_outerSize==0)
650   Вызывает EIGEN_STD_FREE(m_outerIndex)
651   Записывает в m_outerIndex значение static_cast<StorageIndex*>(EIGEN_STD_MALLOC((outerSize + 1) * sizeof(StorageIndex)))
653   Если (!m_outerIndex)
653     Вызывает internal::throw_std_bad_alloc()
655   Записывает в m_outerSize значение outerSize
657 Если (m_innerNonZeros)
660   Вызывает EIGEN_STD_FREE(m_innerNonZeros)
662   Записывает в m_innerNonZeros значение 0
664 Вызывает memset(m_outerIndex, 0, (m_outerSize+1)*sizeof(StorageIndex))
```

<a id="sym-1798012"></a>

## Eigen::SparseMatrix::resizeNonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 669 · function

```
void Eigen::SparseMatrix::resizeNonZeros(Index size)
```

Передаёт управление m_data.resize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает m_data.resize(size)
```

<a id="sym-1798013"></a>

## Eigen::SparseMatrix::diagonal

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 675 · function

```
const ConstDiagonalReturnType Eigen::SparseMatrix::diagonal() const
```

Возвращает результат ConstDiagonalReturnType с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–675

```
675 Возвращает ConstDiagonalReturnType(*this)
```

<a id="sym-1798014"></a>

## Eigen::SparseMatrix::diagonal

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 681 · function

```
DiagonalReturnType Eigen::SparseMatrix::diagonal()
```

Возвращает результат DiagonalReturnType с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–681

```
681 Возвращает DiagonalReturnType(*this)
```

<a id="sym-1798015"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 684 · function

```
Eigen::SparseMatrix::SparseMatrix()
```

AST · строки 684–689

```
685 Инициализирует — : m_outerSize(-1), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
687 Вызывает check_template_parameters()
688 Вызывает resize(0, 0)
```

<a id="sym-1798016"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 692 · function

```
Eigen::SparseMatrix::SparseMatrix(Index rows,Index cols)
```

AST · строки 692–697

```
693 Инициализирует — : m_outerSize(0), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
695 Вызывает check_template_parameters()
696 Вызывает resize(rows, cols)
```

<a id="sym-1798017"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 701 · function

```
Eigen::SparseMatrix::SparseMatrix(const SparseMatrixBase<OtherDerived> & other)
```

AST с фрагментами · строки 701–717

```
702 Инициализирует — : m_outerSize(0), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
704 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
706 Вызывает check_template_parameters()
707 Объявляет — const bool needToTranspose = (Flags & RowMajorBit) != (internal::evaluator<OtherDerived>::Flags & RowMajorBit);
708 Если (needToTranspose)
709   Записывает в *this значение other.derived()
710 Иначе
712   Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
713     Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
715   Вызывает internal::call_assignment_no_alias(*this, other.derived())
```

<a id="sym-1798018"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 721 · function

```
Eigen::SparseMatrix::SparseMatrix(const SparseSelfAdjointView<OtherDerived,UpLo> & other)
```

AST · строки 721–726

```
722 Инициализирует — : m_outerSize(0), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
724 Вызывает check_template_parameters()
725 Вызывает Base::operator=(other)
```

<a id="sym-1798019"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 729 · function

```
Eigen::SparseMatrix::SparseMatrix(const SparseMatrix & other)
```

AST · строки 729–734

```
730 Инициализирует — : Base(), m_outerSize(0), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
732 Вызывает check_template_parameters()
733 Записывает в *this значение other.derived()
```

<a id="sym-1798020"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 738 · function

```
Eigen::SparseMatrix::SparseMatrix(const ReturnByValue<OtherDerived> & other)
```

AST · строки 738–744

```
739 Инициализирует — : Base(), m_outerSize(0), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
741 Вызывает check_template_parameters()
742 Вызывает initAssignment(other)
743 Вызывает other.evalTo(*this)
```

<a id="sym-1798021"></a>

## Eigen::SparseMatrix::SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 748 · function

```
Eigen::SparseMatrix::SparseMatrix(const DiagonalBase<OtherDerived> & other)
```

AST · строки 748–753

```
749 Инициализирует — : Base(), m_outerSize(0), m_innerSize(0), m_outerIndex(0), m_innerNonZeros(0)
751 Вызывает check_template_parameters()
752 Записывает в *this значение other.derived()
```

<a id="sym-1798022"></a>

## Eigen::SparseMatrix::swap

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 757 · function

```
void Eigen::SparseMatrix::swap(SparseMatrix & other)
```

AST · строки 757–765

```
760 Вызывает std::swap(m_outerIndex, other.m_outerIndex)
761 Вызывает std::swap(m_innerSize, other.m_innerSize)
762 Вызывает std::swap(m_outerSize, other.m_outerSize)
763 Вызывает std::swap(m_innerNonZeros, other.m_innerNonZeros)
764 Вызывает m_data.swap(other.m_data)
```

<a id="sym-1798023"></a>

## Eigen::SparseMatrix::setIdentity

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 769 · function

```
void Eigen::SparseMatrix::setIdentity()
```

AST · строки 769–780

```
771 Вызывает eigen_assert(rows() == cols() && "ONLY FOR SQUARED MATRICES")
772 Вызывает this->m_data.resize(rows())
773 Вызывает Eigen::Map<IndexVector>(this->m_data.indexPtr(), rows()).setLinSpaced(0, StorageIndex(rows()-1))
774 Вызывает Eigen::Map<ScalarVector>(this->m_data.valuePtr(), rows()).setOnes()
775 Вызывает Eigen::Map<IndexVector>(this->m_outerIndex, rows()+1).setLinSpaced(0, StorageIndex(rows()))
777 Вызывает EIGEN_STD_FREE(m_innerNonZeros)
779 Записывает в m_innerNonZeros значение 0
```

<a id="sym-1798024"></a>

## Eigen::SparseMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 781 · function

```
SparseMatrix & Eigen::SparseMatrix::operator =(const SparseMatrix & other)
```

Границы Ctags с фрагментами · строки 781–804

```
783 Если (other.isRValue())
785   Вызывает swap(other.const_cast_derived())
787 Иначе
787   Если (this!=&other)
789     Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
790       Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
792     Вызывает initAssignment(other)
793     Если (other.isCompressed())
795       Вызывает internal::smart_copy(other.m_outerIndex, other.m_outerIndex + m_outerSize + 1, m_outerIndex)
796       Записывает в m_data значение other.m_data
798     Иначе
800       Вызывает Base::operator=(other)
803 Возвращает *this
```

<a id="sym-1798025"></a>

## Eigen::SparseMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 808 · function

```
SparseMatrix & Eigen::SparseMatrix::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 808–809

```
809 Возвращает Base::operator=(other.derived())
```

<a id="sym-1798026"></a>

## Eigen::SparseMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 812 · prototype

```
SparseMatrix & Eigen::SparseMatrix::operator =(const Product<Lhs,Rhs,AliasFreeProduct> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798027"></a>

## Eigen::SparseMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 816 · prototype

```
EIGEN_DONT_INLINE SparseMatrix & Eigen::SparseMatrix::operator =(const SparseMatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798028"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 818 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const SparseMatrix & m)
```

Границы Ctags с фрагментами · строки 818–861

```
820 Вызывает EIGEN_DBG_SPARSE( s << "Nonzero entries:\n"
822 Если (m.isCompressed())
824   Цикл — for (Index i=0; i<m.nonZeros(); ++i)
825     Операция — s << "(" << m.m_data.value(i) << "," << m.m_data.index(i) << ") "
827 Иначе
829   Цикл — for (Index i=0; i<m.outerSize(); ++i)
831     Объявляет — Index p = m.m_outerIndex[i];
832     Объявляет — Index pe = m.m_outerIndex[i]+m.m_innerNonZeros[i];
833     Объявляет — Index k=p;
834     Цикл — for (; k<pe; ++k)
835       Операция — s << "(" << m.m_data.value(k) << "," << m.m_data.index(k) << ") "
837     Цикл — for (; k<m.m_outerIndex[i+1]; ++k)
838       Операция — s << "(_,_) "
842 Операция — s << std::endl
843 Операция — s << std::endl
844 Операция — s << "Outer pointers:\n"
845 Цикл — for (Index i=0; i<m.outerSize(); ++i)
846   Операция — s << m.m_outerIndex[i] << " "
848 Операция — s << " $" << std::endl
849 Если (!m.isCompressed())
851   Операция — s << "Inner non zeros:\n"
852   Цикл — for (Index i=0; i<m.outerSize(); ++i)
853     Операция — s << m.m_innerNonZeros[i] << " "
855   Операция — s << " $" << std::endl
857 Операция — s << std::endl
858 Фрагмент с неоднозначным синтаксисом — )
858 Операция — ;
859 Операция — s << static_cast<const SparseMatrixBase<SparseMatrix>&>(m)
860 Возвращает s
```

<a id="sym-1798029"></a>

## Eigen::SparseMatrix::~SparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 864 · function

```
Eigen::SparseMatrix::~SparseMatrix()
```

AST · строки 864–870

```
867 Вызывает EIGEN_STD_FREE(m_outerIndex)
868 Вызывает EIGEN_STD_FREE(m_innerNonZeros)
```

<a id="sym-1798030"></a>

## Eigen::SparseMatrix::sum

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 873 · prototype

```
Scalar Eigen::SparseMatrix::sum() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798125)

Комментарий исходника

```
Overloaded for performance
```

<a id="sym-1798031"></a>

## Eigen::SparseMatrix::initAssignment

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 882 · function

```
void Eigen::SparseMatrix::initAssignment(const Other & other)
```

AST · строки 882–892

```
884 Вызывает resize(other.rows(), other.cols())
885 Если (m_innerNonZeros)
888   Вызывает EIGEN_STD_FREE(m_innerNonZeros)
890   Записывает в m_innerNonZeros значение 0
```

<a id="sym-1798032"></a>

## Eigen::SparseMatrix::insertCompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 896 · prototype

```
EIGEN_DONT_INLINE Scalar & Eigen::SparseMatrix::insertCompressed(Index row,Index col)
```

Комментарий исходника

```
\internal
\sa insert(Index,Index)
```

<a id="sym-1798033"></a>

## Eigen::SparseMatrix::SingletonVector::SingletonVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 906 · function

```
Eigen::SparseMatrix::SingletonVector::SingletonVector(Index i,Index v)
```

AST · строки 906–908

```
907 Инициализирует — : m_index(convert_index(i)), m_value(convert_index(v))
908 Пустое тело функции.
```

<a id="sym-1798034"></a>

## Eigen::SparseMatrix::SingletonVector::operator []

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 910 · function

```
StorageIndex Eigen::SparseMatrix::SingletonVector::operator [](Index i) const
```

AST · строки 910–910

```
910 Возвращает i==m_index ? m_value : 0
```

<a id="sym-1798035"></a>

## Eigen::SparseMatrix::insertUncompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 915 · prototype

```
EIGEN_DONT_INLINE Scalar & Eigen::SparseMatrix::insertUncompressed(Index row,Index col)
```

Комментарий исходника

```
\internal
\sa insert(Index,Index)
```

<a id="sym-1798036"></a>

## Eigen::SparseMatrix::insertBackUncompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 920 · function

```
EIGEN_STRONG_INLINE Scalar & Eigen::SparseMatrix::insertBackUncompressed(Index row,Index col)
```

Границы Ctags · строки 920–931

```
922 Объявляет — const Index outer = IsRowMajor ? row : col;
923 Объявляет — const Index inner = IsRowMajor ? col : row;
925 Вызывает eigen_assert(!isCompressed())
926 Вызывает eigen_assert(m_innerNonZeros[outer]<=(m_outerIndex[outer+1] - m_outerIndex[outer]))
928 Объявляет — Index p = m_outerIndex[outer] + m_innerNonZeros[outer]++;
929 Записывает в m_data.index(p) значение convert_index(inner)
930 Возвращает (m_data.value(p) = Scalar(0))
```

<a id="sym-1798037"></a>

## Eigen::SparseMatrix::IndexPosPair::IndexPosPair

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 934 · function

```
Eigen::SparseMatrix::IndexPosPair::IndexPosPair(Index a_i,Index a_p)
```

AST · строки 934–934

```
934 Инициализирует — : i(a_i), p(a_p)
934 Пустое тело функции.
```

<a id="sym-1798038"></a>

## Eigen::SparseMatrix::assignDiagonal

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 953 · function

```
void Eigen::SparseMatrix::assignDiagonal(const DiagXpr diagXpr,const Func & assignFunc)
```

AST · строки 953–1038

```
955 Объявляет — Index n = diagXpr.size();
957 Объявляет — const bool overwrite = internal::is_same<Func, internal::assign_op<Scalar,Scalar> >::value;
958 Если (overwrite)
960   Если ((this->rows()!=n) || (this->cols()!=n))
961     Вызывает this->resize(n, n)
964 Если (m_data.size()==0 || overwrite)
966   Операция — typedef Array<StorageIndex,Dynamic,1> ArrayXI;
967   Вызывает this->makeCompressed()
968   Вызывает this->resizeNonZeros(n)
969   Вызывает Eigen::Map<ArrayXI>(this->innerIndexPtr(), n).setLinSpaced(0,StorageIndex(n)-1)
970   Вызывает Eigen::Map<ArrayXI>(this->outerIndexPtr(), n+1).setLinSpaced(0,StorageIndex(n))
971   Объявляет — Eigen::Map<Array<Scalar,Dynamic,1> > values = this->coeffs();
972   Вызывает values.setZero()
973   Вызывает internal::call_assignment_no_alias(values, diagXpr, assignFunc)
975 Иначе
977   Объявляет — bool isComp = isCompressed();
978   Объявляет — internal::evaluator<DiagXpr> diaEval(diagXpr);
979   Объявляет — std::vector<IndexPosPair> newEntries;
982   Цикл — for(Index i = 0; i<n; ++i)
984     Объявляет — internal::LowerBoundIndex lb = this->lower_bound(i,i);
985     Объявляет — Index p = lb.value;
986     Если (lb.found)
989       Вызывает assignFunc.assignCoeff(m_data.value(p), diaEval.coeff(i))
991     Иначе
991       Если ((!isComp) && m_innerNonZeros[i] < (m_outerIndex[i+1]-m_outerIndex[i]))
994         Вызывает m_data.moveChunk(p, p+1, m_outerIndex[i]+m_innerNonZeros[i]-p)
995         Операция — m_innerNonZeros[i]++
996         Записывает в m_data.value(p) значение Scalar(0)
997         Записывает в m_data.index(p) значение StorageIndex(i)
998         Вызывает assignFunc.assignCoeff(m_data.value(p), diaEval.coeff(i))
1000       Иначе
1003         Вызывает newEntries.push_back(IndexPosPair(i,p))
1007   Объявляет — Index n_entries = Index(newEntries.size());
1008   Если (n_entries>0)
1010     Объявляет — Storage newData(m_data.size()+n_entries);
1011     Объявляет — Index prev_p = 0;
1012     Объявляет — Index prev_i = 0;
1013     Цикл — for(Index k=0; k<n_entries;++k)
1015       Объявляет — Index i = newEntries[k].i;
1016       Объявляет — Index p = newEntries[k].p;
1017       Вызывает internal::smart_copy(m_data.valuePtr()+prev_p, m_data.valuePtr()+p, newData.valuePtr()+prev_p+k)
1018       Вызывает internal::smart_copy(m_data.indexPtr()+prev_p, m_data.indexPtr()+p, newData.indexPtr()+prev_p+k)
1019       Цикл — for(Index j=prev_i;j<i;++j)
1020         Обновляет m_outerIndex[j+1] операцией += с k
1021       Если (!isComp)
1022         Операция — m_innerNonZeros[i]++
1023       Записывает в prev_p значение p
1024       Записывает в prev_i значение i
1025       Записывает в newData.value(p+k) значение Scalar(0)
1026       Записывает в newData.index(p+k) значение StorageIndex(i)
1027       Вызывает assignFunc.assignCoeff(newData.value(p+k), diaEval.coeff(i))
1030     Вызывает internal::smart_copy(m_data.valuePtr()+prev_p, m_data.valuePtr()+m_data.size(), newData.valuePtr()+prev_p+n_entries)
1031     Вызывает internal::smart_copy(m_data.indexPtr()+prev_p, m_data.indexPtr()+m_data.size(), newData.indexPtr()+prev_p+n_entries)
1032     Цикл — for(Index j=prev_i+1;j<=m_outerSize;++j)
1033       Обновляет m_outerIndex[j] операцией += с n_entries
1035     Вызывает m_data.swap(newData)
```

<a id="sym-1798039"></a>

## Eigen::SparseMatrix::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1041 · function

```
void Eigen::SparseMatrix::check_template_parameters()
```

AST · строки 1041–1045

```
1043 Вызывает EIGEN_STATIC_ASSERT(NumTraits<StorageIndex>::IsSigned,THE_INDEX_TYPE_MUST_BE_A_SIGNED_TYPE)
1044 Вызывает EIGEN_STATIC_ASSERT((Options&(ColMajor|RowMajor))==Options,INVALID_MATRIX_TEMPLATE_PARAMETERS)
```

<a id="sym-1798040"></a>

## Eigen::SparseMatrix::default_prunning_func::default_prunning_func

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1048 · function

```
Eigen::SparseMatrix::default_prunning_func::default_prunning_func(const Scalar & ref,const RealScalar & eps)
```

AST · строки 1048–1048

```
1048 Инициализирует — : reference(ref), epsilon(eps)
1048 Пустое тело функции.
```

<a id="sym-1798041"></a>

## Eigen::SparseMatrix::default_prunning_func::operator () 

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1049 · function

```
bool Eigen::SparseMatrix::default_prunning_func::operator () (const Index &,const Index &,const Scalar & value) const
```

AST · строки 1049–1052

```
1051 Возвращает !internal::isMuchSmallerThan(value, reference, epsilon)
```

<a id="sym-1798042"></a>

## Eigen::internal::set_from_triplets

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1061 · function

```
void Eigen::internal::set_from_triplets(const InputIterator & begin,const InputIterator & end,SparseMatrixType & mat,DupFunctor dup_func)
```

AST · строки 1061–1090

```
1063 Операция — enum { IsRowMajor = SparseMatrixType::IsRowMajor }
1064 Операция — typedef typename SparseMatrixType::Scalar Scalar;
1065 Операция — typedef typename SparseMatrixType::StorageIndex StorageIndex;
1066 Объявляет — SparseMatrix<Scalar,IsRowMajor?ColMajor:RowMajor,StorageIndex> trMat(mat.rows(),mat.cols());
1068 Если (begin!=end)
1071   Объявляет — typename SparseMatrixType::IndexVector wi(trMat.outerSize());
1072   Вызывает wi.setZero()
1073   Цикл — for(InputIterator it(begin); it!=end; ++it)
1075     Вызывает eigen_assert(it->row()>=0 && it->row()<mat.rows() && it->col()>=0 && it->col()<mat.cols())
1076     Операция — wi(IsRowMajor ? it->col() : it->row())++
1080   Вызывает trMat.reserve(wi)
1081   Цикл — for(InputIterator it(begin); it!=end; ++it)
1082     Записывает в trMat.insertBackUncompressed(it->row(),it->col()) значение it->value()
1085   Вызывает trMat.collapseDuplicates(dup_func)
1089 Записывает в mat значение trMat
```

<a id="sym-1798043"></a>

## Eigen::SparseMatrix::setFromTriplets

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1134 · function

```
void Eigen::SparseMatrix::setFromTriplets(const InputIterators & begin,const InputIterators & end)
```

AST · строки 1134–1137

```
1136 Вызывает internal::set_from_triplets<InputIterators, SparseMatrix<Scalar,_Options,_StorageIndex> >(begin, end, *this, internal::scalar_sum_op<Scalar,Scalar>())
```

<a id="sym-1798044"></a>

## Eigen::SparseMatrix::setFromTriplets

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1150 · function

```
void Eigen::SparseMatrix::setFromTriplets(const InputIterators & begin,const InputIterators & end,DupFunctor dup_func)
```

AST · строки 1150–1153

```
1152 Вызывает internal::set_from_triplets<InputIterators, SparseMatrix<Scalar,_Options,_StorageIndex>, DupFunctor>(begin, end, *this, dup_func)
```

<a id="sym-1798045"></a>

## Eigen::SparseMatrix::collapseDuplicates

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1158 · function

```
void Eigen::SparseMatrix::collapseDuplicates(DupFunctor dup_func)
```

AST · строки 1158–1196

```
1160 Вызывает eigen_assert(!isCompressed())
1162 Объявляет — IndexVector wi(innerSize());
1163 Вызывает wi.fill(-1)
1164 Объявляет — StorageIndex count = 0;
1166 Цикл — for(Index j=0; j<outerSize(); ++j)
1168   Объявляет — StorageIndex start = count;
1169   Объявляет — Index oldEnd = m_outerIndex[j]+m_innerNonZeros[j];
1170   Цикл — for(Index k=m_outerIndex[j]; k<oldEnd; ++k)
1172     Объявляет — Index i = m_data.index(k);
1173     Если (wi(i)>=start)
1176       Записывает в m_data.value(wi(i)) значение dup_func(m_data.value(wi(i)), m_data.value(k))
1178     Иначе
1180       Записывает в m_data.value(count) значение m_data.value(k)
1181       Записывает в m_data.index(count) значение m_data.index(k)
1182       Записывает в wi(i) значение count
1183       Операция — ++count
1186   Записывает в m_outerIndex[j] значение start
1188 Записывает в m_outerIndex[m_outerSize] значение count
1192 Вызывает EIGEN_STD_FREE(m_innerNonZeros)
1194 Записывает в m_innerNonZeros значение 0
1195 Вызывает m_data.resize(m_outerIndex[m_outerSize])
```

<a id="sym-1798046"></a>

## Eigen::SparseMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1200 · function

```
EIGEN_DONT_INLINE SparseMatrix<Scalar,_Options,_StorageIndex> & Eigen::SparseMatrix::operator =(const SparseMatrixBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 1200–1269

```
1202 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
1205 Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
1206   Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
1209 Объявляет — const bool needToTranspose = (Flags & RowMajorBit) != (internal::evaluator<OtherDerived>::Flags & RowMajorBit);
1210 Если (needToTranspose)
1212   Ветка препроцессора — #ifdef EIGEN_SPARSE_TRANSPOSED_COPY_PLUGIN
1213     Операция — EIGEN_SPARSE_TRANSPOSED_COPY_PLUGIN
1219   Операция — typedef typename internal::nested_eval<OtherDerived,2,typename internal::plain_matrix_type<OtherDerived>::type >::type OtherCopy;
1220   Операция — typedef typename internal::remove_all<OtherCopy>::type _OtherCopy;
1221   Операция — typedef internal::evaluator<_OtherCopy> OtherCopyEval;
1222   Объявляет — OtherCopy otherCopy(other.derived());
1223   Объявляет — OtherCopyEval otherCopyEval(otherCopy);
1225   Объявляет — SparseMatrix dest(other.rows(),other.cols());
1226   Вызывает Eigen::Map<IndexVector> (dest.m_outerIndex,dest.outerSize()).setZero()
1230   Цикл — for (Index j=0; j<otherCopy.outerSize(); ++j)
1231     Цикл — for (typename OtherCopyEval::InnerIterator it(otherCopyEval, j); it; ++it)
1232       Операция — ++dest.m_outerIndex[it.index()]
1235   Объявляет — StorageIndex count = 0;
1236   Объявляет — IndexVector positions(dest.outerSize());
1237   Цикл — for (Index j=0; j<dest.outerSize(); ++j)
1239     Объявляет — StorageIndex tmp = dest.m_outerIndex[j];
1240     Записывает в dest.m_outerIndex[j] значение count
1241     Записывает в positions[j] значение count
1242     Обновляет count операцией += с tmp
1244   Записывает в dest.m_outerIndex[dest.outerSize()] значение count
1246   Вызывает dest.m_data.resize(count)
1248   Цикл — for (StorageIndex j=0; j<otherCopy.outerSize(); ++j)
1250     Цикл — for (typename OtherCopyEval::InnerIterator it(otherCopyEval, j); it; ++it)
1252       Объявляет — Index pos = positions[it.index()]++;
1253       Записывает в dest.m_data.index(pos) значение j
1254       Записывает в dest.m_data.value(pos) значение it.value()
1257   Вызывает this->swap(dest)
1258   Возвращает *this
1260 Иначе
1262   Если (other.isRValue())
1264     Вызывает initAssignment(other.derived())
1267   Возвращает Base::operator=(other.derived())
```

<a id="sym-1798047"></a>

## Eigen::SparseMatrix::insert

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1272 · function

```
SparseMatrix<_Scalar,_Options,_StorageIndex>::Scalar & Eigen::SparseMatrix::insert(Index row,Index col)
```

Границы Ctags · строки 1272–1393

```
1274 Вызывает eigen_assert(row>=0 && row<rows() && col>=0 && col<cols())
1276 Объявляет — const Index outer = IsRowMajor ? row : col;
1277 Объявляет — const Index inner = IsRowMajor ? col : row;
1279 Если (isCompressed())
1281   Если (nonZeros()==0)
1284     Если (m_data.allocatedSize()==0)
1285       Вызывает m_data.reserve(2*m_innerSize)
1289     Записывает в m_innerNonZeros значение static_cast<StorageIndex*>(EIGEN_STD_MALLOC(m_outerSize * sizeof(StorageIndex)))
1291     Если (!m_innerNonZeros)
1291       Вызывает internal::throw_std_bad_alloc()
1293     Вызывает memset(m_innerNonZeros, 0, (m_outerSize)*sizeof(StorageIndex))
1297     Объявляет — StorageIndex end = convert_index(m_data.allocatedSize());
1298     Цикл — for(Index j=1; j<=m_outerSize; ++j)
1299       Записывает в m_outerIndex[j] значение end
1301   Иначе
1305     Записывает в m_innerNonZeros значение static_cast<StorageIndex*>(EIGEN_STD_MALLOC(m_outerSize * sizeof(StorageIndex)))
1307     Если (!m_innerNonZeros)
1307       Вызывает internal::throw_std_bad_alloc()
1308     Цикл — for(Index j=0; j<m_outerSize; ++j)
1309       Записывает в m_innerNonZeros[j] значение m_outerIndex[j+1]-m_outerIndex[j]
1314 Объявляет — Index data_end = m_data.allocatedSize();
1318 Если (m_outerIndex[outer]==data_end)
1320   Вызывает eigen_internal_assert(m_innerNonZeros[outer]==0)
1324   Объявляет — StorageIndex p = convert_index(m_data.size());
1325   Объявляет — Index j = outer;
1326   Цикл с условием — while(j>=0 && m_innerNonZeros[j]==0)
1327     Записывает в m_outerIndex[j--] значение p
1330   Операция — ++m_innerNonZeros[outer]
1331   Вызывает m_data.append(Scalar(0), inner)
1334   Если (data_end != m_data.allocatedSize())
1339     Вызывает eigen_internal_assert(data_end < m_data.allocatedSize())
1340     Объявляет — StorageIndex new_end = convert_index(m_data.allocatedSize());
1341     Цикл — for(Index k=outer+1; k<=m_outerSize; ++k)
1342       Если (m_outerIndex[k]==data_end)
1343         Записывает в m_outerIndex[k] значение new_end
1345   Возвращает m_data.value(p)
1350 Если (m_outerIndex[outer+1]==data_end && m_outerIndex[outer]+m_innerNonZeros[outer]==m_data.size())
1352   Вызывает eigen_internal_assert(outer+1==m_outerSize || m_innerNonZeros[outer+1]==0)
1355   Операция — ++m_innerNonZeros[outer]
1356   Вызывает m_data.resize(m_data.size()+1)
1359   Если (data_end != m_data.allocatedSize())
1364     Вызывает eigen_internal_assert(data_end < m_data.allocatedSize())
1365     Объявляет — StorageIndex new_end = convert_index(m_data.allocatedSize());
1366     Цикл — for(Index k=outer+1; k<=m_outerSize; ++k)
1367       Если (m_outerIndex[k]==data_end)
1368         Записывает в m_outerIndex[k] значение new_end
1372   Объявляет — Index startId = m_outerIndex[outer];
1373   Объявляет — Index p = m_outerIndex[outer]+m_innerNonZeros[outer]-1;
1374   Цикл с условием — while ( (p > startId) && (m_data.index(p-1) > inner) )
1376     Записывает в m_data.index(p) значение m_data.index(p-1)
1377     Записывает в m_data.value(p) значение m_data.value(p-1)
1378     Операция — --p
1381   Записывает в m_data.index(p) значение convert_index(inner)
1382   Возвращает (m_data.value(p) = Scalar(0))
1385 Если (m_data.size() != m_data.allocatedSize())
1388   Вызывает m_data.resize(m_data.allocatedSize())
1389   Вызывает this->reserveInnerVectors(Array<StorageIndex,Dynamic,1>::Constant(m_outerSize, 2))
1392 Возвращает insertUncompressed(row,col)
```

<a id="sym-1798048"></a>

## Eigen::SparseMatrix::insertUncompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1396 · function

```
EIGEN_DONT_INLINE typename SparseMatrix<_Scalar,_Options,_StorageIndex>::Scalar & Eigen::SparseMatrix::insertUncompressed(Index row,Index col)
```

Границы Ctags · строки 1396–1425

```
1398 Вызывает eigen_assert(!isCompressed())
1400 Объявляет — const Index outer = IsRowMajor ? row : col;
1401 Объявляет — const StorageIndex inner = convert_index(IsRowMajor ? col : row);
1403 Объявляет — Index room = m_outerIndex[outer+1] - m_outerIndex[outer];
1404 Объявляет — StorageIndex innerNNZ = m_innerNonZeros[outer];
1405 Если (innerNNZ>=room)
1408   Вызывает reserve(SingletonVector(outer,std::max<StorageIndex>(2,innerNNZ)))
1411 Объявляет — Index startId = m_outerIndex[outer];
1412 Объявляет — Index p = startId + m_innerNonZeros[outer];
1413 Цикл с условием — while ( (p > startId) && (m_data.index(p-1) > inner) )
1415   Записывает в m_data.index(p) значение m_data.index(p-1)
1416   Записывает в m_data.value(p) значение m_data.value(p-1)
1417   Операция — --p
1419 Вызывает eigen_assert((p<=startId || m_data.index(p-1)!=inner) && "you cannot insert an element that already exists, you must call coeffRef to this end")
1421 Операция — m_innerNonZeros[outer]++
1423 Записывает в m_data.index(p) значение inner
1424 Возвращает (m_data.value(p) = Scalar(0))
```

<a id="sym-1798049"></a>

## Eigen::SparseMatrix::insertCompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1428 · function

```
EIGEN_DONT_INLINE typename SparseMatrix<_Scalar,_Options,_StorageIndex>::Scalar & Eigen::SparseMatrix::insertCompressed(Index row,Index col)
```

Границы Ctags · строки 1428–1532

```
1430 Вызывает eigen_assert(isCompressed())
1432 Объявляет — const Index outer = IsRowMajor ? row : col;
1433 Объявляет — const Index inner = IsRowMajor ? col : row;
1435 Объявляет — Index previousOuter = outer;
1436 Если (m_outerIndex[outer+1]==0)
1439   Цикл с условием — while (previousOuter>=0 && m_outerIndex[previousOuter]==0)
1441     Записывает в m_outerIndex[previousOuter] значение convert_index(m_data.size())
1442     Операция — --previousOuter
1444   Записывает в m_outerIndex[outer+1] значение m_outerIndex[outer]
1450 Объявляет — bool isLastVec = (!(previousOuter==-1 && m_data.size()!=0)) && (std::size_t(m_outerIndex[outer+1]) == m_data.size());
1453 Объявляет — std::size_t startId = m_outerIndex[outer];
1455 Объявляет — std::size_t p = m_outerIndex[outer+1];
1456 Операция — ++m_outerIndex[outer+1]
1458 Объявляет — double reallocRatio = 1;
1459 Если (m_data.allocatedSize()<=m_data.size())
1462   Если (m_data.size()==0)
1464     Вызывает m_data.reserve(32)
1466   Иначе
1471     Объявляет — double nnzEstimate = double(m_outerIndex[outer])*double(m_outerSize)/double(outer+1);
1472     Записывает в reallocRatio значение (nnzEstimate-double(m_data.size()))/double(m_data.size())
1476     Записывает в reallocRatio значение (std::min)((std::max)(reallocRatio,1.5),8.)
1479 Вызывает m_data.resize(m_data.size()+1,reallocRatio)
1481 Если (!isLastVec)
1483   Если (previousOuter==-1)
1487     Цикл — for (Index k=0; k<=(outer+1); ++k)
1488       Записывает в m_outerIndex[k] значение 0
1489     Объявляет — Index k=outer+1;
1490     Цикл с условием — while(m_outerIndex[k]==0)
1491       Записывает в m_outerIndex[k++] значение 1
1492     Цикл с условием — while (k<=m_outerSize && m_outerIndex[k]!=0)
1493       Операция — m_outerIndex[k++]++
1494     Записывает в p значение 0
1495     Операция — --k
1496     Записывает в k значение m_outerIndex[k]-1
1497     Цикл с условием — while (k>0)
1499       Записывает в m_data.index(k) значение m_data.index(k-1)
1500       Записывает в m_data.value(k) значение m_data.value(k-1)
1501       Операция — k--
1504   Иначе
1508     Объявляет — Index j = outer+2;
1509     Цикл с условием — while (j<=m_outerSize && m_outerIndex[j]!=0)
1510       Операция — m_outerIndex[j++]++
1511     Операция — --j
1513     Объявляет — Index k = m_outerIndex[j]-1;
1514     Цикл с условием — while (k>=Index(p))
1516       Записывает в m_data.index(k) значение m_data.index(k-1)
1517       Записывает в m_data.value(k) значение m_data.value(k-1)
1518       Операция — k--
1523 Цикл с условием — while ( (p > startId) && (m_data.index(p-1) > inner) )
1525   Записывает в m_data.index(p) значение m_data.index(p-1)
1526   Записывает в m_data.value(p) значение m_data.value(p-1)
1527   Операция — --p
1530 Записывает в m_data.index(p) значение inner
1531 Возвращает (m_data.value(p) = Scalar(0))
```

<a id="sym-1798050"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1542 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 1542–1542

```
1542 Инициализирует — : Base()
1542 Пустое тело функции.
```

<a id="sym-1798051"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 1543 · function

```
Eigen::internal::evaluator::evaluator(const SparseMatrixType & mat)
```

AST · строки 1543–1543

```
1543 Инициализирует — : Base(mat)
1543 Пустое тело функции.
```

<a id="sym-1798052"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 55 · prototype

```
Derived & Eigen::SparseMatrixBase::operator =(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797647)

<a id="sym-1798053"></a>

## Eigen::SparseMatrixBase::derived

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 143 · function

```
const Derived & Eigen::SparseMatrixBase::derived() const
```

Границы Ctags · строки 143–143

```
143 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1798054"></a>

## Eigen::SparseMatrixBase::derived

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 144 · function

```
Derived & Eigen::SparseMatrixBase::derived()
```

Границы Ctags · строки 144–144

```
144 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1798055"></a>

## Eigen::SparseMatrixBase::const_cast_derived

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 145 · function

```
Derived & Eigen::SparseMatrixBase::const_cast_derived() const
```

Границы Ctags · строки 145–146

```
146 Возвращает *static_cast<Derived*>(const_cast<SparseMatrixBase*>(this))
```

<a id="sym-1798056"></a>

## Eigen::SparseMatrixBase::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 176 · function

```
Index Eigen::SparseMatrixBase::rows() const
```

AST · строки 176–176

```
176 Возвращает derived().rows()
```

<a id="sym-1798057"></a>

## Eigen::SparseMatrixBase::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 178 · function

```
Index Eigen::SparseMatrixBase::cols() const
```

AST · строки 178–178

```
178 Возвращает derived().cols()
```

<a id="sym-1798058"></a>

## Eigen::SparseMatrixBase::size

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 181 · function

```
Index Eigen::SparseMatrixBase::size() const
```

AST · строки 181–181

```
181 Возвращает rows() * cols()
```

<a id="sym-1798059"></a>

## Eigen::SparseMatrixBase::isVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 186 · function

```
bool Eigen::SparseMatrixBase::isVector() const
```

AST · строки 186–186

```
186 Возвращает rows()==1 || cols()==1
```

<a id="sym-1798060"></a>

## Eigen::SparseMatrixBase::outerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 189 · function

```
Index Eigen::SparseMatrixBase::outerSize() const
```

AST · строки 189–189

```
189 Возвращает (int(Flags)&RowMajorBit) ? this->rows() : this->cols()
```

<a id="sym-1798061"></a>

## Eigen::SparseMatrixBase::innerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 192 · function

```
Index Eigen::SparseMatrixBase::innerSize() const
```

AST · строки 192–192

```
192 Возвращает (int(Flags)&RowMajorBit) ? this->cols() : this->rows()
```

<a id="sym-1798062"></a>

## Eigen::SparseMatrixBase::isRValue

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 194 · function

```
bool Eigen::SparseMatrixBase::isRValue() const
```

AST · строки 194–194

```
194 Возвращает m_isRValue
```

<a id="sym-1798063"></a>

## Eigen::SparseMatrixBase::markAsRValue

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 195 · function

```
Derived & Eigen::SparseMatrixBase::markAsRValue()
```

Границы Ctags · строки 195–195

```
195 Записывает в m_isRValue значение true
195 Возвращает derived()
```

<a id="sym-1798064"></a>

## Eigen::SparseMatrixBase::SparseMatrixBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 197 · function

```
Eigen::SparseMatrixBase::SparseMatrixBase()
```

AST · строки 197–197

```
197 Инициализирует — : m_isRValue(false)
197 Пустое тело функции.
```

<a id="sym-1798065"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 201 · prototype

```
Derived & Eigen::SparseMatrixBase::operator =(const ReturnByValue<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797648)

<a id="sym-1798066"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 204 · prototype

```
Derived & Eigen::SparseMatrixBase::operator =(const SparseMatrixBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797649)

<a id="sym-1798067"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 206 · prototype

```
Derived & Eigen::SparseMatrixBase::operator =(const Derived & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797650)

<a id="sym-1798068"></a>

## Eigen::SparseMatrixBase::assign

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 211 · prototype

```
Derived & Eigen::SparseMatrixBase::assign(const OtherDerived & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798069"></a>

## Eigen::SparseMatrixBase::assignGeneric

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 214 · prototype

```
void Eigen::SparseMatrixBase::assignGeneric(const OtherDerived & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798070"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 218 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const SparseMatrixBase & m)
```

Границы Ctags · строки 218–265

```
220 Операция — typedef typename Derived::Nested Nested;
221 Операция — typedef typename internal::remove_all<Nested>::type NestedCleaned;
223 Если (Flags&RowMajorBit)
225   Объявляет — Nested nm(m.derived());
226   Объявляет — internal::evaluator<NestedCleaned> thisEval(nm);
227   Цикл — for (Index row=0; row<nm.outerSize(); ++row)
229     Объявляет — Index col = 0;
230     Цикл — for (typename internal::evaluator<NestedCleaned>::InnerIterator it(thisEval, row); it; ++it)
232       Цикл — for ( ; col<it.index(); ++col)
233         Операция — s << "0 "
234       Операция — s << it.value() << " "
235       Операция — ++col
237     Цикл — for ( ; col<m.cols(); ++col)
238       Операция — s << "0 "
239     Операция — s << std::endl
242 Иначе
244   Объявляет — Nested nm(m.derived());
245   Объявляет — internal::evaluator<NestedCleaned> thisEval(nm);
246   Если (m.cols() == 1)
247     Объявляет — Index row = 0;
248     Цикл — for (typename internal::evaluator<NestedCleaned>::InnerIterator it(thisEval, 0); it; ++it)
250       Цикл — for ( ; row<it.index(); ++row)
251         Операция — s << "0" << std::endl
252       Операция — s << it.value() << std::endl
253       Операция — ++row
255     Цикл — for ( ; row<m.rows(); ++row)
256       Операция — s << "0" << std::endl
258   Иначе
260     Объявляет — SparseMatrix<Scalar, RowMajorBit, StorageIndex> trans = m;
261     Операция — s << static_cast<const SparseMatrixBase<SparseMatrix<Scalar, RowMajorBit, StorageIndex> >&>(trans)
264 Возвращает s
```

<a id="sym-1798071"></a>

## Eigen::SparseMatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 268 · prototype

```
Derived & Eigen::SparseMatrixBase::operator +=(const SparseMatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798072"></a>

## Eigen::SparseMatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 270 · prototype

```
Derived & Eigen::SparseMatrixBase::operator -=(const SparseMatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798073"></a>

## Eigen::SparseMatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 273 · prototype

```
Derived & Eigen::SparseMatrixBase::operator +=(const DiagonalBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797879)

<a id="sym-1798074"></a>

## Eigen::SparseMatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 275 · prototype

```
Derived & Eigen::SparseMatrixBase::operator -=(const DiagonalBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797880)

<a id="sym-1798075"></a>

## Eigen::SparseMatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 278 · prototype

```
Derived & Eigen::SparseMatrixBase::operator +=(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797875)

<a id="sym-1798076"></a>

## Eigen::SparseMatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 280 · prototype

```
Derived & Eigen::SparseMatrixBase::operator -=(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797876)

<a id="sym-1798077"></a>

## Eigen::SparseMatrixBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 282 · prototype

```
Derived & Eigen::SparseMatrixBase::operator *=(const Scalar & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798078"></a>

## Eigen::SparseMatrixBase::operator /=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 283 · prototype

```
Derived & Eigen::SparseMatrixBase::operator /=(const Scalar & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798079"></a>

## Eigen::SparseMatrixBase::cwiseProduct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 297 · prototype

```
EIGEN_STRONG_INLINE const typename CwiseProductDenseReturnType<OtherDerived>::Type Eigen::SparseMatrixBase::cwiseProduct(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798080"></a>

## Eigen::SparseMatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 302 · function

```
const Product<Derived,OtherDerived> Eigen::SparseMatrixBase::operator *(const DiagonalBase<OtherDerived> & other) const
```

AST · строки 302–303

```
303 Возвращает Product<Derived,OtherDerived>(derived(), other.derived())
```

<a id="sym-1798081"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 308 · function

```
const Product<OtherDerived,Derived> Eigen::operator *(const DiagonalBase<OtherDerived> & lhs,const SparseMatrixBase & rhs)
```

AST · строки 308–309

```
309 Возвращает Product<OtherDerived,Derived>(lhs.derived(), rhs.derived())
```

<a id="sym-1798082"></a>

## Eigen::SparseMatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 314 · prototype

```
const Product<Derived,OtherDerived,AliasFreeProduct> Eigen::SparseMatrixBase::operator *(const SparseMatrixBase<OtherDerived> & other) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798113)

<a id="sym-1798083"></a>

## Eigen::SparseMatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 319 · function

```
const Product<Derived,OtherDerived> Eigen::SparseMatrixBase::operator *(const MatrixBase<OtherDerived> & other) const
```

AST · строки 319–320

```
320 Возвращает Product<Derived,OtherDerived>(derived(), other.derived())
```

<a id="sym-1798084"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 325 · function

```
const Product<OtherDerived,Derived> Eigen::operator *(const MatrixBase<OtherDerived> & lhs,const SparseMatrixBase & rhs)
```

AST · строки 325–326

```
326 Возвращает Product<OtherDerived,Derived>(lhs.derived(), rhs.derived())
```

<a id="sym-1798085"></a>

## Eigen::SparseMatrixBase::twistedBy

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 329 · function

```
SparseSymmetricPermutationProduct<Derived,Upper|Lower> Eigen::SparseMatrixBase::twistedBy(const PermutationMatrix<Dynamic,Dynamic,StorageIndex> & perm) const
```

AST · строки 329–332

```
331 Возвращает SparseSymmetricPermutationProduct<Derived,Upper|Lower>(derived(), perm)
```

<a id="sym-1798086"></a>

## Eigen::SparseMatrixBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 335 · prototype

```
Derived & Eigen::SparseMatrixBase::operator *=(const SparseMatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798087"></a>

## Eigen::SparseMatrixBase::triangularView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 338 · prototype

```
const TriangularView<const Derived,Mode> Eigen::SparseMatrixBase::triangularView() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798241)

<a id="sym-1798088"></a>

## Eigen::SparseMatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 344 · prototype

```
ConstSelfAdjointViewReturnType<UpLo>::Type Eigen::SparseMatrixBase::selfadjointView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798089"></a>

## Eigen::SparseMatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 346 · prototype

```
SelfAdjointViewReturnType<UpLo>::Type Eigen::SparseMatrixBase::selfadjointView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1798090"></a>

## Eigen::SparseMatrixBase::dot

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 348 · prototype

```
Scalar Eigen::SparseMatrixBase::dot(const MatrixBase<OtherDerived> & other) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797936)

<a id="sym-1798091"></a>

## Eigen::SparseMatrixBase::dot

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 349 · prototype

```
Scalar Eigen::SparseMatrixBase::dot(const SparseMatrixBase<OtherDerived> & other) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797937)

<a id="sym-1798092"></a>

## Eigen::SparseMatrixBase::squaredNorm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 350 · prototype

```
RealScalar Eigen::SparseMatrixBase::squaredNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798093"></a>

## Eigen::SparseMatrixBase::norm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 351 · prototype

```
RealScalar Eigen::SparseMatrixBase::norm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798094"></a>

## Eigen::SparseMatrixBase::blueNorm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 352 · prototype

```
RealScalar Eigen::SparseMatrixBase::blueNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798095"></a>

## Eigen::SparseMatrixBase::transpose

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 354 · function

```
TransposeReturnType Eigen::SparseMatrixBase::transpose()
```

AST · строки 354–354

```
354 Возвращает TransposeReturnType(derived())
```

<a id="sym-1798096"></a>

## Eigen::SparseMatrixBase::transpose

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 355 · function

```
const ConstTransposeReturnType Eigen::SparseMatrixBase::transpose() const
```

AST · строки 355–355

```
355 Возвращает ConstTransposeReturnType(derived())
```

<a id="sym-1798097"></a>

## Eigen::SparseMatrixBase::adjoint

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 356 · function

```
const AdjointReturnType Eigen::SparseMatrixBase::adjoint() const
```

AST · строки 356–356

```
356 Возвращает AdjointReturnType(transpose())
```

<a id="sym-1798098"></a>

## Eigen::SparseMatrixBase::toDense

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 358 · function

```
DenseMatrixType Eigen::SparseMatrixBase::toDense() const
```

AST · строки 358–361

```
360 Возвращает DenseMatrixType(derived())
```

<a id="sym-1798099"></a>

## Eigen::SparseMatrixBase::isApprox

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 364 · prototype

```
bool Eigen::SparseMatrixBase::isApprox(const SparseMatrixBase<OtherDerived> & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797941)

<a id="sym-1798100"></a>

## Eigen::SparseMatrixBase::isApprox

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 368 · function

```
bool Eigen::SparseMatrixBase::isApprox(const MatrixBase<OtherDerived> & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 368–370

```
370 Возвращает toDense().isApprox(other,prec)
```

<a id="sym-1798101"></a>

## Eigen::SparseMatrixBase::eval

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 377 · function

```
const typename internal::eval<Derived>::type Eigen::SparseMatrixBase::eval() const
```

AST с фрагментами · строки 377–378

```
378 Возвращает typename internal::eval<Derived>::type(derived())
```

<a id="sym-1798102"></a>

## Eigen::SparseMatrixBase::sum

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 380 · prototype

```
Scalar Eigen::SparseMatrixBase::sum() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798124)

<a id="sym-1798103"></a>

## Eigen::SparseMatrixBase::pruned

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 383 · prototype

```
const SparseView<Derived> Eigen::SparseMatrixBase::pruned(const Scalar & reference=Scalar (0),const RealScalar & epsilon=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798337)

<a id="sym-1798104"></a>

## Eigen::SparseMatrixBase::convert_index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 389 · function

```
StorageIndex Eigen::SparseMatrixBase::convert_index(const Index idx)
```

AST · строки 389–391

```
390 Возвращает internal::convert_index<StorageIndex>(idx)
```

<a id="sym-1798105"></a>

## Eigen::SparseMatrixBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrixBase.h, строка 393 · prototype

```
void Eigen::SparseMatrixBase::evalTo(Dest &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798106"></a>

## Eigen::internal::permutation_matrix_product::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 38 · function

```
void Eigen::internal::permutation_matrix_product::run(Dest & dst,const PermutationType & perm,const ExpressionType & xpr)
```

AST · строки 38–81

```
40 Объявляет — MatrixType mat(xpr);
41 Если (MoveOuter)
43   Объявляет — SparseMatrix<Scalar,SrcStorageOrder,StorageIndex> tmp(mat.rows(), mat.cols());
44   Объявляет — Matrix<StorageIndex,Dynamic,1> sizes(mat.outerSize());
45   Цикл — for(Index j=0; j<mat.outerSize(); ++j)
47     Объявляет — Index jp = perm.indices().coeff(j);
48     Записывает в sizes[((Side==OnTheLeft) ^ Transposed) ? jp : j] значение StorageIndex(mat.innerVector(((Side==OnTheRight) ^ Transposed) ? jp : j).nonZeros())
50   Вызывает tmp.reserve(sizes)
51   Цикл — for(Index j=0; j<mat.outerSize(); ++j)
53     Объявляет — Index jp = perm.indices().coeff(j);
54     Объявляет — Index jsrc = ((Side==OnTheRight) ^ Transposed) ? jp : j;
55     Объявляет — Index jdst = ((Side==OnTheLeft) ^ Transposed) ? jp : j;
56     Цикл — for(typename MatrixTypeCleaned::InnerIterator it(mat,jsrc); it; ++it)
57       Записывает в tmp.insertByOuterInner(jdst,it.index()) значение it.value()
59   Записывает в dst значение tmp
61 Иначе
63   Объявляет — SparseMatrix<Scalar,int(SrcStorageOrder)==RowMajor?ColMajor:RowMajor,StorageIndex> tmp(mat.rows(), mat.cols());
64   Объявляет — Matrix<StorageIndex,Dynamic,1> sizes(tmp.outerSize());
65   Вызывает sizes.setZero()
66   Объявляет — PermutationMatrix<Dynamic,Dynamic,StorageIndex> perm_cpy;
67   Если ((Side==OnTheLeft) ^ Transposed)
68     Записывает в perm_cpy значение perm
69   Иначе
70     Записывает в perm_cpy значение perm.transpose()
72   Цикл — for(Index j=0; j<mat.outerSize(); ++j)
73     Цикл — for(typename MatrixTypeCleaned::InnerIterator it(mat,j); it; ++it)
74       Операция — sizes[perm_cpy.indices().coeff(it.index())]++
75   Вызывает tmp.reserve(sizes)
76   Цикл — for(Index j=0; j<mat.outerSize(); ++j)
77     Цикл — for(typename MatrixTypeCleaned::InnerIterator it(mat,j); it; ++it)
78       Записывает в tmp.insertByOuterInner(perm_cpy.indices().coeff(it.index()),j) значение it.value()
79   Записывает в dst значение tmp
```

<a id="sym-1798107"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 107 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 107–112

```
108 Инициализирует — : m_result(xpr.rows(), xpr.cols())
110 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
111 Вызывает generic_product_impl<Lhs, Rhs, PermutationShape, SparseShape, ProductTag>::evalTo(m_result, xpr.lhs(), xpr.rhs())
```

<a id="sym-1798108"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 130 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 130–135

```
131 Инициализирует — : m_result(xpr.rows(), xpr.cols())
133 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
134 Вызывает generic_product_impl<Lhs, Rhs, SparseShape, PermutationShape, ProductTag>::evalTo(m_result, xpr.lhs(), xpr.rhs())
```

<a id="sym-1798109"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 147 · function

```
const Product<SparseDerived,PermDerived,AliasFreeProduct> Eigen::operator *(const SparseMatrixBase<SparseDerived> & matrix,const PermutationBase<PermDerived> & perm)
```

AST · строки 147–148

```
148 Возвращает Product<SparseDerived, PermDerived, AliasFreeProduct>(matrix.derived(), perm.derived())
```

<a id="sym-1798110"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 154 · function

```
const Product<PermDerived,SparseDerived,AliasFreeProduct> Eigen::operator *(const PermutationBase<PermDerived> & perm,const SparseMatrixBase<SparseDerived> & matrix)
```

AST · строки 154–155

```
155 Возвращает Product<PermDerived, SparseDerived, AliasFreeProduct>(perm.derived(), matrix.derived())
```

<a id="sym-1798111"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 162 · function

```
const Product<SparseDerived,Inverse<PermutationType>,AliasFreeProduct> Eigen::operator *(const SparseMatrixBase<SparseDerived> & matrix,const InverseImpl<PermutationType,PermutationStorage> & tperm)
```

AST · строки 162–165

```
164 Возвращает Product<SparseDerived, Inverse<PermutationType>, AliasFreeProduct>(matrix.derived(), tperm.derived())
```

<a id="sym-1798112"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparsePermutation.h, строка 171 · function

```
const Product<Inverse<PermutationType>,SparseDerived,AliasFreeProduct> Eigen::operator *(const InverseImpl<PermutationType,PermutationStorage> & tperm,const SparseMatrixBase<SparseDerived> & matrix)
```

AST · строки 171–174

```
173 Возвращает Product<Inverse<PermutationType>, SparseDerived, AliasFreeProduct>(tperm.derived(), matrix.derived())
```

<a id="sym-1798113"></a>

## Eigen::SparseMatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 29 · function

```
const Product<Derived,OtherDerived,AliasFreeProduct> Eigen::SparseMatrixBase::operator *(const SparseMatrixBase<OtherDerived> & other) const
```

AST · строки 29–32

```
31 Возвращает Product<Derived,OtherDerived,AliasFreeProduct>(derived(), other.derived())
```

<a id="sym-1798114"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 41 · function

```
void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs)
```

AST с фрагментами · строки 41–44

```
43 Фрагмент с неоднозначным синтаксисом — evalTo(dst, lhs, rhs, typename evaluator_traits<Dest>::Shape())
43 Операция — ;
```

<a id="sym-1798115"></a>

## Eigen::internal::generic_product_impl::addTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 48 · function

```
void Eigen::internal::generic_product_impl::addTo(Dest & dst,const ActualLhs & lhs,const Rhs & rhs,typename enable_if<is_same<typename evaluator_traits<Dest>::Shape,DenseShape>::value,int * >::type * =0)
```

AST · строки 48–56

```
50 Операция — typedef typename nested_eval<ActualLhs,Dynamic>::type LhsNested;
51 Операция — typedef typename nested_eval<Rhs,Dynamic>::type RhsNested;
52 Объявляет — LhsNested lhsNested(lhs);
53 Объявляет — RhsNested rhsNested(rhs);
54 Вызывает internal::sparse_sparse_to_dense_product_selector<typename remove_all<LhsNested>::type, typename remove_all<RhsNested>::type, Dest>::run(lhsNested,rhsNested,dst)
```

<a id="sym-1798116"></a>

## Eigen::internal::generic_product_impl::subTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 60 · function

```
void Eigen::internal::generic_product_impl::subTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,typename enable_if<is_same<typename evaluator_traits<Dest>::Shape,DenseShape>::value,int * >::type * =0)
```

Передаёт управление addTo с аргументами dst, -lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает addTo(dst, -lhs, rhs)
```

<a id="sym-1798117"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 69 · function

```
void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,SparseShape)
```

AST · строки 69–77

```
71 Операция — typedef typename nested_eval<Lhs,Dynamic>::type LhsNested;
72 Операция — typedef typename nested_eval<Rhs,Dynamic>::type RhsNested;
73 Объявляет — LhsNested lhsNested(lhs);
74 Объявляет — RhsNested rhsNested(rhs);
75 Вызывает internal::conservative_sparse_sparse_product_selector<typename remove_all<LhsNested>::type, typename remove_all<RhsNested>::type, Dest>::run(lhsNested,rhsNested,dst)
```

<a id="sym-1798118"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 81 · function

```
void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,DenseShape)
```

AST · строки 81–85

```
83 Вызывает dst.setZero()
84 Вызывает addTo(dst, lhs, rhs)
```

<a id="sym-1798119"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 105 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 105–113

```
107 Объявляет — Index dstRows = src.rows();
108 Объявляет — Index dstCols = src.cols();
109 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
110   Вызывает dst.resize(dstRows, dstCols)
112 Вызывает generic_product_impl<Lhs, Rhs>::evalTo(dst,src.lhs(),src.rhs())
```

<a id="sym-1798120"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 121 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::add_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 121–124

```
123 Вызывает generic_product_impl<Lhs, Rhs>::addTo(dst,src.lhs(),src.rhs())
```

<a id="sym-1798121"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 132 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::sub_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 132–135

```
134 Вызывает generic_product_impl<Lhs, Rhs>::subTo(dst,src.lhs(),src.rhs())
```

<a id="sym-1798122"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 146 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 146–159

```
147 Инициализирует — : m_result(xpr.rows(), xpr.cols())
149 Объявляет — using std::abs;
150 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
151 Операция — typedef typename nested_eval<Lhs,Dynamic>::type LhsNested;
152 Операция — typedef typename nested_eval<Rhs,Dynamic>::type RhsNested;
153 Объявляет — LhsNested lhsNested(xpr.nestedExpression().lhs());
154 Объявляет — RhsNested rhsNested(xpr.nestedExpression().rhs());
156 Вызывает internal::sparse_sparse_product_with_pruning_selector<typename remove_all<LhsNested>::type, typename remove_all<RhsNested>::type, PlainObject>::run(lhsNested,rhsNested,m_result, abs(xpr.reference())*xpr.epsilon())
```

<a id="sym-1798123"></a>

## Eigen::SparseMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseProduct.h, строка 170 · function

```
SparseMatrix<Scalar,_Options,_StorageIndex> & Eigen::SparseMatrix::operator =(const Product<Lhs,Rhs,AliasFreeProduct> & src)
```

Границы Ctags · строки 170–177

```
173 Объявляет — SparseMatrix dst(src.rows(),src.cols());
174 Вызывает internal::generic_product_impl<Lhs, Rhs>::evalTo(dst,src.lhs(),src.rhs())
175 Вызывает this->swap(dst)
176 Возвращает *this
```

<a id="sym-1798124"></a>

## Eigen::SparseMatrixBase::sum

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRedux.h, строка 17 · function

```
internal::traits<Derived>::Scalar Eigen::SparseMatrixBase::sum() const
```

AST · строки 17–26

```
19 Вызывает eigen_assert(rows()>0 && cols()>0 && "you are using a non initialized matrix")
20 Объявляет — Scalar res(0);
21 Объявляет — internal::evaluator<Derived> thisEval(derived());
22 Цикл — for (Index j=0; j<outerSize(); ++j)
23   Цикл — for (typename internal::evaluator<Derived>::InnerIterator iter(thisEval,j); iter; ++iter)
24     Обновляет res операцией += с iter.value()
25 Возвращает res
```

<a id="sym-1798125"></a>

## Eigen::SparseMatrix::sum

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRedux.h, строка 30 · function

```
internal::traits<SparseMatrix<_Scalar,_Options,_Index>>::Scalar Eigen::SparseMatrix::sum() const
```

AST · строки 30–37

```
32 Вызывает eigen_assert(rows()>0 && cols()>0 && "you are using a non initialized matrix")
33 Если (this->isCompressed())
34   Возвращает Matrix<Scalar,1,Dynamic>::Map(m_data.valuePtr(), m_data.size()).sum()
35 Иначе
36   Возвращает Base::sum()
```

<a id="sym-1798126"></a>

## Eigen::SparseVector::sum

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRedux.h, строка 41 · function

```
internal::traits<SparseVector<_Scalar,_Options,_Index>>::Scalar Eigen::SparseVector::sum() const
```

AST · строки 41–45

```
43 Вызывает eigen_assert(rows()>0 && cols()>0 && "you are using a non initialized matrix")
44 Возвращает Matrix<Scalar,1,Dynamic>::Map(m_data.valuePtr(), m_data.size()).sum()
```

<a id="sym-1798127"></a>

## Eigen::internal::SparseRefBase::SparseRefBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 91 · function

```
SparseRefBase Eigen::internal::SparseRefBase::SparseRefBase()
```

AST · строки 91–93

```
92 Инициализирует — : Base(RowsAtCompileTime==Dynamic?0:RowsAtCompileTime,ColsAtCompileTime==Dynamic?0:ColsAtCompileTime, 0, 0, 0, 0, 0)
93 Пустое тело функции.
```

<a id="sym-1798128"></a>

## Eigen::internal::SparseRefBase::construct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 98 · function

```
void Eigen::internal::SparseRefBase::construct(Expression & expr)
```

AST · строки 98–104

```
100 Если (expr.outerIndexPtr()==0)
101   Операция — ::new (static_cast<Base*>(this)) Base(expr.size(), expr.nonZeros(), expr.innerIndexPtr(), expr.valuePtr())
102 Иначе
103   Операция — ::new (static_cast<Base*>(this)) Base(expr.rows(), expr.cols(), expr.nonZeros(), expr.outerIndexPtr(), expr.innerIndexPtr(), expr.valuePtr(), expr.innerNonZeroPtr())
```

<a id="sym-1798129"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 134 · prototype

```
Eigen::Ref::Ref(const SparseMatrix<MatScalar,OtherOptions,MatIndex> & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798130"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 136 · prototype

```
Eigen::Ref::Ref(const MappedSparseMatrix<MatScalar,OtherOptions,MatIndex> & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798131"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 145 · function

```
Ref Eigen::Ref::Ref(SparseMatrix<MatScalar,OtherOptions,MatIndex> & expr)
```

AST · строки 145–150

```
147 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<SparseMatrix<MatScalar,OtherOptions,MatIndex> >::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
148 Вызывает eigen_assert( ((Options & int(StandardCompressedFormat))==0) || (expr.isCompressed()) )
149 Вызывает Base::construct(expr.derived())
```

<a id="sym-1798132"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 153 · function

```
Eigen::Ref::Ref(MappedSparseMatrix<MatScalar,OtherOptions,MatIndex> & expr)
```

AST · строки 153–158

```
155 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<SparseMatrix<MatScalar,OtherOptions,MatIndex> >::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
156 Вызывает eigen_assert( ((Options & int(StandardCompressedFormat))==0) || (expr.isCompressed()) )
157 Вызывает Base::construct(expr.derived())
```

<a id="sym-1798133"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 161 · function

```
Eigen::Ref::Ref(const SparseCompressedBase<Derived> & expr)
```

Границы Ctags · строки 161–172

```
168 Вызывает EIGEN_STATIC_ASSERT(bool(internal::is_lvalue<Derived>::value), THIS_EXPRESSION_IS_NOT_A_LVALUE__IT_IS_READ_ONLY)
169 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<Derived>::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
170 Вызывает eigen_assert( ((Options & int(StandardCompressedFormat))==0) || (expr.isCompressed()) )
171 Вызывает Base::construct(expr.const_cast_derived())
```

<a id="sym-1798134"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 188 · function

```
Ref Eigen::Ref::Ref(const SparseMatrixBase<Derived> & expr)
```

AST с фрагментами · строки 188–191

```
188 Инициализирует — : m_hasCopy(false)
190 Вызывает construct(expr.derived(), typename Traits::template match<Derived>::type())
```

<a id="sym-1798135"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 193 · function

```
Eigen::Ref::Ref(const Ref & other)
```

AST · строки 193–195

```
193 Инициализирует — : Base(other), m_hasCopy(false)
193 Пустое тело функции.
```

<a id="sym-1798136"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 198 · function

```
Eigen::Ref::Ref(const RefBase<OtherRef> & other)
```

AST с фрагментами · строки 198–200

```
198 Инициализирует — : m_hasCopy(false)
199 Вызывает construct(other.derived(), typename Traits::template match<OtherRef>::type())
```

<a id="sym-1798137"></a>

## Eigen::Ref::~Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 202 · function

```
Eigen::Ref::~Ref()
```

AST · строки 202–207

```
203 Если (m_hasCopy)
204   Объявляет — TPlainObjectType* obj = reinterpret_cast<TPlainObjectType*>(&m_storage);
205   Вызывает obj->~TPlainObjectType()
```

<a id="sym-1798138"></a>

## Eigen::Ref::construct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 212 · function

```
void Eigen::Ref::construct(const Expression & expr,internal::true_type)
```

AST · строки 212–225

```
214 Если ((Options & int(StandardCompressedFormat)) && (!expr.isCompressed()))
216   Объявляет — TPlainObjectType* obj = reinterpret_cast<TPlainObjectType*>(&m_storage);
217   Операция — ::new (obj) TPlainObjectType(expr)
218   Записывает в m_hasCopy значение true
219   Вызывает Base::construct(*obj)
221 Иначе
223   Вызывает Base::construct(expr)
```

<a id="sym-1798139"></a>

## Eigen::Ref::construct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 228 · function

```
void Eigen::Ref::construct(const Expression & expr,internal::false_type)
```

AST · строки 228–234

```
230 Объявляет — TPlainObjectType* obj = reinterpret_cast<TPlainObjectType*>(&m_storage);
231 Операция — ::new (obj) TPlainObjectType(expr)
232 Записывает в m_hasCopy значение true
233 Вызывает Base::construct(*obj)
```

<a id="sym-1798140"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 265 · prototype

```
Eigen::Ref::Ref(const SparseVector<MatScalar,OtherOptions,MatIndex> & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798141"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 273 · function

```
Ref Eigen::Ref::Ref(SparseVector<MatScalar,OtherOptions,MatIndex> & expr)
```

AST · строки 273–277

```
275 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<SparseVector<MatScalar,OtherOptions,MatIndex> >::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
276 Вызывает Base::construct(expr.derived())
```

<a id="sym-1798142"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 280 · function

```
Eigen::Ref::Ref(const SparseCompressedBase<Derived> & expr)
```

Границы Ctags · строки 280–290

```
287 Вызывает EIGEN_STATIC_ASSERT(bool(internal::is_lvalue<Derived>::value), THIS_EXPRESSION_IS_NOT_A_LVALUE__IT_IS_READ_ONLY)
288 Вызывает EIGEN_STATIC_ASSERT(bool(Traits::template match<Derived>::MatchAtCompileTime), STORAGE_LAYOUT_DOES_NOT_MATCH)
289 Вызывает Base::construct(expr.const_cast_derived())
```

<a id="sym-1798143"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 306 · function

```
Ref Eigen::Ref::Ref(const SparseMatrixBase<Derived> & expr)
```

AST с фрагментами · строки 306–309

```
306 Инициализирует — : m_hasCopy(false)
308 Вызывает construct(expr.derived(), typename Traits::template match<Derived>::type())
```

<a id="sym-1798144"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 311 · function

```
Eigen::Ref::Ref(const Ref & other)
```

AST · строки 311–313

```
311 Инициализирует — : Base(other), m_hasCopy(false)
311 Пустое тело функции.
```

<a id="sym-1798145"></a>

## Eigen::Ref::Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 316 · function

```
Eigen::Ref::Ref(const RefBase<OtherRef> & other)
```

AST с фрагментами · строки 316–318

```
316 Инициализирует — : m_hasCopy(false)
317 Вызывает construct(other.derived(), typename Traits::template match<OtherRef>::type())
```

<a id="sym-1798146"></a>

## Eigen::Ref::~Ref

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 320 · function

```
Eigen::Ref::~Ref()
```

AST · строки 320–325

```
321 Если (m_hasCopy)
322   Объявляет — TPlainObjectType* obj = reinterpret_cast<TPlainObjectType*>(&m_storage);
323   Вызывает obj->~TPlainObjectType()
```

<a id="sym-1798147"></a>

## Eigen::Ref::construct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 330 · function

```
void Eigen::Ref::construct(const Expression & expr,internal::true_type)
```

Передаёт управление Base::construct с аргументами expr. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает Base::construct(expr)
```

<a id="sym-1798148"></a>

## Eigen::Ref::construct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 336 · function

```
void Eigen::Ref::construct(const Expression & expr,internal::false_type)
```

AST · строки 336–342

```
338 Объявляет — TPlainObjectType* obj = reinterpret_cast<TPlainObjectType*>(&m_storage);
339 Операция — ::new (obj) TPlainObjectType(expr)
340 Записывает в m_hasCopy значение true
341 Вызывает Base::construct(*obj)
```

<a id="sym-1798149"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 359 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 359–359

```
359 Инициализирует — : Base()
359 Пустое тело функции.
```

<a id="sym-1798150"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 360 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 360–360

```
360 Инициализирует — : Base(mat)
360 Пустое тело функции.
```

<a id="sym-1798151"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 369 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 369–369

```
369 Инициализирует — : Base()
369 Пустое тело функции.
```

<a id="sym-1798152"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 370 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 370–370

```
370 Инициализирует — : Base(mat)
370 Пустое тело функции.
```

<a id="sym-1798153"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 379 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 379–379

```
379 Инициализирует — : Base()
379 Пустое тело функции.
```

<a id="sym-1798154"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 380 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 380–380

```
380 Инициализирует — : Base(mat)
380 Пустое тело функции.
```

<a id="sym-1798155"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 389 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 389–389

```
389 Инициализирует — : Base()
389 Пустое тело функции.
```

<a id="sym-1798156"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseRef.h, строка 390 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 390–390

```
390 Инициализирует — : Base(mat)
390 Пустое тело функции.
```

<a id="sym-1798157"></a>

## Eigen::internal::permute_symm_to_symm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 36 · prototype

```
void Eigen::internal::permute_symm_to_symm(const MatrixType & mat,SparseMatrix<typename MatrixType::Scalar,DestOrder,typename MatrixType::StorageIndex> & _dest,const typename MatrixType::StorageIndex * perm=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798158"></a>

## Eigen::internal::permute_symm_to_fullsymm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 39 · prototype

```
void Eigen::internal::permute_symm_to_fullsymm(const MatrixType & mat,SparseMatrix<typename MatrixType::Scalar,DestOrder,typename MatrixType::StorageIndex> & _dest,const typename MatrixType::StorageIndex * perm=0)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798188)

<a id="sym-1798159"></a>

## Eigen::SparseSelfAdjointView::SparseSelfAdjointView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 62 · function

```
Eigen::SparseSelfAdjointView::SparseSelfAdjointView(MatrixType & matrix)
```

AST · строки 62–65

```
62 Инициализирует — : m_matrix(matrix)
64 Вызывает eigen_assert(rows()==cols() && "SelfAdjointView is only for squared matrices")
```

<a id="sym-1798160"></a>

## Eigen::SparseSelfAdjointView::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 67 · function

```
Index Eigen::SparseSelfAdjointView::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает m_matrix.rows()
```

<a id="sym-1798161"></a>

## Eigen::SparseSelfAdjointView::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 68 · function

```
Index Eigen::SparseSelfAdjointView::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает m_matrix.cols()
```

<a id="sym-1798162"></a>

## Eigen::SparseSelfAdjointView::matrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 71 · function

```
const _MatrixTypeNested & Eigen::SparseSelfAdjointView::matrix() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_matrix
```

<a id="sym-1798163"></a>

## Eigen::SparseSelfAdjointView::matrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 72 · function

```
internal::remove_reference<MatrixTypeNested>::type & Eigen::SparseSelfAdjointView::matrix()
```

Границы Ctags · строки 72–72

```
72 Возвращает m_matrix
```

<a id="sym-1798164"></a>

## Eigen::SparseSelfAdjointView::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 81 · function

```
Product<SparseSelfAdjointView,OtherDerived> Eigen::SparseSelfAdjointView::operator *(const SparseMatrixBase<OtherDerived> & rhs) const
```

AST · строки 81–84

```
83 Возвращает Product<SparseSelfAdjointView, OtherDerived>(*this, rhs.derived())
```

<a id="sym-1798165"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 93 · function

```
Product<OtherDerived,SparseSelfAdjointView> Eigen::operator *(const SparseMatrixBase<OtherDerived> & lhs,const SparseSelfAdjointView & rhs)
```

AST · строки 93–96

```
95 Возвращает Product<OtherDerived, SparseSelfAdjointView>(lhs.derived(), rhs)
```

<a id="sym-1798166"></a>

## Eigen::SparseSelfAdjointView::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 101 · function

```
Product<SparseSelfAdjointView,OtherDerived> Eigen::SparseSelfAdjointView::operator *(const MatrixBase<OtherDerived> & rhs) const
```

AST · строки 101–104

```
103 Возвращает Product<SparseSelfAdjointView,OtherDerived>(*this, rhs.derived())
```

<a id="sym-1798167"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 109 · function

```
Product<OtherDerived,SparseSelfAdjointView> Eigen::operator *(const MatrixBase<OtherDerived> & lhs,const SparseSelfAdjointView & rhs)
```

AST · строки 109–112

```
111 Возвращает Product<OtherDerived,SparseSelfAdjointView>(lhs.derived(), rhs)
```

<a id="sym-1798168"></a>

## Eigen::SparseSelfAdjointView::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 123 · prototype

```
SparseSelfAdjointView & Eigen::SparseSelfAdjointView::rankUpdate(const SparseMatrixBase<DerivedU> & u,const Scalar & alpha=Scalar (1))
```

Комментарий исходника

```
Perform a symmetric rank K update of the selfadjoint matrix \c *this:
\f$ this = this + \alpha ( u u^* ) \f$ where \a u is a vector or matrix.

\returns a reference to \c *this

To perform \f$ this = this + \alpha ( u^* u ) \f$ you can simply
call this function with u.adjoint().
```

<a id="sym-1798169"></a>

## Eigen::SparseSelfAdjointView::twistedBy

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 127 · function

```
SparseSymmetricPermutationProduct<_MatrixTypeNested,Mode> Eigen::SparseSelfAdjointView::twistedBy(const PermutationMatrix<Dynamic,Dynamic,StorageIndex> & perm) const
```

AST · строки 127–130

```
129 Возвращает SparseSymmetricPermutationProduct<_MatrixTypeNested,Mode>(m_matrix, perm)
```

<a id="sym-1798170"></a>

## Eigen::SparseSelfAdjointView::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 133 · function

```
SparseSelfAdjointView & Eigen::SparseSelfAdjointView::operator =(const SparseSymmetricPermutationProduct<SrcMatrixType,SrcMode> & permutedMatrix)
```

Границы Ctags · строки 133–137

```
135 Вызывает internal::call_assignment_no_alias_no_transpose(*this, permutedMatrix)
136 Возвращает *this
```

<a id="sym-1798171"></a>

## Eigen::SparseSelfAdjointView::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 139 · function

```
SparseSelfAdjointView & Eigen::SparseSelfAdjointView::operator =(const SparseSelfAdjointView & src)
```

Границы Ctags · строки 139–143

```
141 Объявляет — PermutationMatrix<Dynamic,Dynamic,StorageIndex> pnull;
142 Возвращает *this = src.twistedBy(pnull)
```

<a id="sym-1798172"></a>

## Eigen::SparseSelfAdjointView::EIGEN_DEFAULT_COPY_CONSTRUCTOR

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 146 · function

```
Eigen::SparseSelfAdjointView::EIGEN_DEFAULT_COPY_CONSTRUCTOR(SparseSelfAdjointView)
```

Границы Ctags · строки 146–153

```
151 Объявляет — PermutationMatrix<Dynamic,Dynamic,StorageIndex> pnull;
152 Возвращает *this = src.twistedBy(pnull)
```

<a id="sym-1798173"></a>

## Eigen::SparseSelfAdjointView::resize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 155 · function

```
void Eigen::SparseSelfAdjointView::resize(Index rows,Index cols)
```

AST · строки 155–161

```
157 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(rows)
158 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(cols)
159 Вызывает eigen_assert(rows == this->rows() && cols == this->cols() && "SparseSelfadjointView::resize() does not actually allow to resize.")
```

<a id="sym-1798174"></a>

## Eigen::SparseSelfAdjointView::evalTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 169 · prototype

```
void Eigen::SparseSelfAdjointView::evalTo(Dest &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1798175"></a>

## Eigen::SparseMatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 178 · function

```
SparseMatrixBase<Derived>::ConstSelfAdjointViewReturnType::Type Eigen::SparseMatrixBase::selfadjointView() const
```

AST · строки 178–181

```
180 Возвращает SparseSelfAdjointView<const Derived, UpLo>(derived())
```

<a id="sym-1798176"></a>

## Eigen::SparseMatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 185 · function

```
SparseMatrixBase<Derived>::SelfAdjointViewReturnType::Type Eigen::SparseMatrixBase::selfadjointView()
```

AST · строки 185–188

```
187 Возвращает SparseSelfAdjointView<Derived, UpLo>(derived())
```

<a id="sym-1798177"></a>

## Eigen::SparseSelfAdjointView::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 197 · function

```
SparseSelfAdjointView<MatrixType,Mode> & Eigen::SparseSelfAdjointView::rankUpdate(const SparseMatrixBase<DerivedU> & u,const Scalar & alpha)
```

AST · строки 197–206

```
199 Объявляет — SparseMatrix<Scalar,(MatrixType::Flags&RowMajorBit)?RowMajor:ColMajor> tmp = u * u.adjoint();
200 Если (alpha==Scalar(0))
201   Записывает в m_matrix значение tmp.template triangularView<Mode>()
202 Иначе
203   Обновляет m_matrix операцией += с alpha * tmp.template triangularView<Mode>()
205 Возвращает *this
```

<a id="sym-1798178"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 232 · function

```
void Eigen::internal::Assignment::run(SparseMatrix<DestScalar,StorageOrder,StorageIndex> & dst,const SrcXprType & src,const AssignOpType &)
```

AST · строки 232–235

```
234 Вызывает internal::permute_symm_to_fullsymm<SrcXprType::Mode>(src.matrix(), dst)
```

<a id="sym-1798179"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 239 · function

```
void Eigen::internal::Assignment::run(SparseMatrix<DestScalar,StorageOrder,StorageIndex> & dst,const SrcXprType & src,const AssignFunc & func)
```

AST · строки 239–244

```
241 Объявляет — SparseMatrix<DestScalar,StorageOrder,StorageIndex> tmp(src.rows(),src.cols());
242 Вызывает run(tmp, src, AssignOpType())
243 Вызывает call_assignment_no_alias_no_transpose(dst, tmp, func)
```

<a id="sym-1798180"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 247 · function

```
void Eigen::internal::Assignment::run(SparseMatrix<DestScalar,StorageOrder,StorageIndex> & dst,const SrcXprType & src,const internal::add_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 247–253

```
250 Объявляет — SparseMatrix<DestScalar,StorageOrder,StorageIndex> tmp(src.rows(),src.cols());
251 Вызывает run(tmp, src, AssignOpType())
252 Обновляет dst операцией += с tmp
```

<a id="sym-1798181"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 256 · function

```
void Eigen::internal::Assignment::run(SparseMatrix<DestScalar,StorageOrder,StorageIndex> & dst,const SrcXprType & src,const internal::sub_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 256–262

```
259 Объявляет — SparseMatrix<DestScalar,StorageOrder,StorageIndex> tmp(src.rows(),src.cols());
260 Вызывает run(tmp, src, AssignOpType())
261 Обновляет dst операцией -= с tmp
```

<a id="sym-1798182"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 265 · function

```
void Eigen::internal::Assignment::run(DynamicSparseMatrix<DestScalar,ColMajor,StorageIndex> & dst,const SrcXprType & src,const AssignOpType &)
```

AST · строки 265–271

```
268 Объявляет — SparseMatrix<DestScalar,ColMajor,StorageIndex> tmp(dst.rows(),dst.cols());
269 Вызывает internal::permute_symm_to_fullsymm<SrcXprType::Mode>(src.matrix(), tmp)
270 Записывает в dst значение tmp
```

<a id="sym-1798183"></a>

## Eigen::internal::sparse_selfadjoint_time_dense_product

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 283 · function

```
void Eigen::internal::sparse_selfadjoint_time_dense_product(const SparseLhsType & lhs,const DenseRhsType & rhs,DenseResType & res,const AlphaType & alpha)
```

AST · строки 283–340

```
285 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(alpha)
287 Операция — typedef typename internal::nested_eval<SparseLhsType,DenseRhsType::MaxColsAtCompileTime>::type SparseLhsTypeNested;
288 Операция — typedef typename internal::remove_all<SparseLhsTypeNested>::type SparseLhsTypeNestedCleaned;
289 Операция — typedef evaluator<SparseLhsTypeNestedCleaned> LhsEval;
290 Операция — typedef typename LhsEval::InnerIterator LhsIterator;
291 Операция — typedef typename SparseLhsType::Scalar LhsScalar;
293 Операция — enum { LhsIsRowMajor = (LhsEval::Flags&RowMajorBit)==RowMajorBit, ProcessFirstHalf = ((Mode&(Upper|Lower))==(Upper|Lower)) || ( (Mode&Upper) && !LhsIsRowMajor) || ( (Mode&Lower) && LhsIsRowMajor), ProcessSecondHalf = !ProcessFirstHalf }
302 Объявляет — SparseLhsTypeNested lhs_nested(lhs);
303 Объявляет — LhsEval lhsEval(lhs_nested);
306 Цикл — for (Index k=0; k<rhs.cols(); ++k)
308   Цикл — for (Index j=0; j<lhs.outerSize(); ++j)
310     Объявляет — LhsIterator i(lhsEval,j);
312     Если (ProcessSecondHalf)
314       Цикл с условием — while (i && i.index()<j)
314         Операция — ++i
315       Если (i && i.index()==j)
317         Обновляет res.coeffRef(j,k) операцией += с alpha * i.value() * rhs.coeff(j,k)
318         Операция — ++i
323     Объявляет — typename ScalarBinaryOpTraits<AlphaType, typename DenseRhsType::Scalar>::ReturnType rhs_j(alpha*rhs(j,k));
325     Объявляет — typename DenseResType::Scalar res_j(0);
326     Цикл — for(; (ProcessFirstHalf ? i && i.index() < j : i) ; ++i)
328       Объявляет — LhsScalar lhs_ij = i.value();
329       Если (!LhsIsRowMajor)
329         Записывает в lhs_ij значение numext::conj(lhs_ij)
330       Обновляет res_j операцией += с lhs_ij * rhs.coeff(i.index(),k)
331       Обновляет res(i.index(),k) операцией += с numext::conj(lhs_ij) * rhs_j
333     Обновляет res.coeffRef(j,k) операцией += с alpha * res_j
336     Если (ProcessFirstHalf && i && (i.index()==j))
337       Обновляет res.coeffRef(j,k) операцией += с alpha * i.value() * rhs.coeff(j,k)
```

<a id="sym-1798184"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 348 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const LhsView & lhsView,const Rhs & rhs,const typename Dest::Scalar & alpha)
```

AST · строки 348–357

```
350 Операция — typedef typename LhsView::_MatrixTypeNested Lhs;
351 Операция — typedef typename nested_eval<Lhs,Dynamic>::type LhsNested;
352 Операция — typedef typename nested_eval<Rhs,Dynamic>::type RhsNested;
353 Объявляет — LhsNested lhsNested(lhsView.matrix());
354 Объявляет — RhsNested rhsNested(rhs);
356 Вызывает internal::sparse_selfadjoint_time_dense_product<LhsView::Mode>(lhsNested, rhsNested, dst, alpha)
```

<a id="sym-1798185"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 365 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const RhsView & rhsView,const typename Dest::Scalar & alpha)
```

AST · строки 365–376

```
367 Операция — typedef typename RhsView::_MatrixTypeNested Rhs;
368 Операция — typedef typename nested_eval<Lhs,Dynamic>::type LhsNested;
369 Операция — typedef typename nested_eval<Rhs,Dynamic>::type RhsNested;
370 Объявляет — LhsNested lhsNested(lhs);
371 Объявляет — RhsNested rhsNested(rhsView.matrix());
374 Объявляет — Transpose<Dest> dstT(dst);
375 Вызывает internal::sparse_selfadjoint_time_dense_product<RhsView::TransposeMode>(rhsNested.transpose(), lhsNested.transpose(), dstT, alpha)
```

<a id="sym-1798186"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 390 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 390–395

```
391 Инициализирует — : m_lhs(xpr.lhs()), m_result(xpr.rows(), xpr.cols())
393 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
394 Вызывает generic_product_impl<typename Rhs::PlainObject, Rhs, SparseShape, SparseShape, ProductTag>::evalTo(m_result, m_lhs, xpr.rhs())
```

<a id="sym-1798187"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 410 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 410–415

```
411 Инициализирует — : m_rhs(xpr.rhs()), m_result(xpr.rows(), xpr.cols())
413 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
414 Вызывает generic_product_impl<Lhs, typename Lhs::PlainObject, SparseShape, SparseShape, ProductTag>::evalTo(m_result, xpr.lhs(), m_rhs)
```

<a id="sym-1798188"></a>

## Eigen::internal::permute_symm_to_fullsymm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 430 · function

```
void Eigen::internal::permute_symm_to_fullsymm(const MatrixType & mat,SparseMatrix<typename MatrixType::Scalar,DestOrder,typename MatrixType::StorageIndex> & _dest,const typename MatrixType::StorageIndex * perm)
```

AST · строки 430–517

```
432 Операция — typedef typename MatrixType::StorageIndex StorageIndex;
433 Операция — typedef typename MatrixType::Scalar Scalar;
434 Операция — typedef SparseMatrix<Scalar,DestOrder,StorageIndex> Dest;
435 Операция — typedef Matrix<StorageIndex,Dynamic,1> VectorI;
436 Операция — typedef evaluator<MatrixType> MatEval;
437 Операция — typedef typename evaluator<MatrixType>::InnerIterator MatIterator;
439 Объявляет — MatEval matEval(mat);
440 Операция — Dest& dest(_dest.derived())
441 Операция — enum { StorageOrderMatch = int(Dest::IsRowMajor) == int(MatrixType::IsRowMajor) }
445 Объявляет — Index size = mat.rows();
446 Объявляет — VectorI count;
447 Вызывает count.resize(size)
448 Вызывает count.setZero()
449 Вызывает dest.resize(size,size)
450 Цикл — for(Index j = 0; j<size; ++j)
452   Объявляет — Index jp = perm ? perm[j] : j;
453   Цикл — for(MatIterator it(matEval,j); it; ++it)
455     Объявляет — Index i = it.index();
456     Объявляет — Index r = it.row();
457     Объявляет — Index c = it.col();
458     Объявляет — Index ip = perm ? perm[i] : i;
459     Если (Mode==int(Upper|Lower))
460       Операция — count[StorageOrderMatch ? jp : ip]++
461     Иначе
461       Если (r==c)
462         Операция — count[ip]++
463       Иначе
463         Если (( Mode==Lower && r>c) || ( Mode==Upper && r<c))
465           Операция — count[ip]++
466           Операция — count[jp]++
470 Объявляет — Index nnz = count.sum();
473 Вызывает dest.resizeNonZeros(nnz)
474 Записывает в dest.outerIndexPtr()[0] значение 0
475 Цикл — for(Index j=0; j<size; ++j)
476   Записывает в dest.outerIndexPtr()[j+1] значение dest.outerIndexPtr()[j] + count[j]
477 Цикл — for(Index j=0; j<size; ++j)
478   Записывает в count[j] значение dest.outerIndexPtr()[j]
481 Цикл — for(StorageIndex j = 0; j<size; ++j)
483   Цикл — for(MatIterator it(matEval,j); it; ++it)
485     Объявляет — StorageIndex i = internal::convert_index<StorageIndex>(it.index());
486     Объявляет — Index r = it.row();
487     Объявляет — Index c = it.col();
489     Объявляет — StorageIndex jp = perm ? perm[j] : j;
490     Объявляет — StorageIndex ip = perm ? perm[i] : i;
492     Если (Mode==int(Upper|Lower))
494       Объявляет — Index k = count[StorageOrderMatch ? jp : ip]++;
495       Записывает в dest.innerIndexPtr()[k] значение StorageOrderMatch ? ip : jp
496       Записывает в dest.valuePtr()[k] значение it.value()
498     Иначе
498       Если (r==c)
500         Объявляет — Index k = count[ip]++;
501         Записывает в dest.innerIndexPtr()[k] значение ip
502         Записывает в dest.valuePtr()[k] значение it.value()
504       Иначе
504         Если (( (Mode&Lower)==Lower && r>c) || ( (Mode&Upper)==Upper && r<c))
506           Если (!StorageOrderMatch)
507             Вызывает std::swap(ip,jp)
508           Объявляет — Index k = count[jp]++;
509           Записывает в dest.innerIndexPtr()[k] значение ip
510           Записывает в dest.valuePtr()[k] значение it.value()
511           Записывает в k значение count[ip]++
512           Записывает в dest.innerIndexPtr()[k] значение jp
513           Записывает в dest.valuePtr()[k] значение numext::conj(it.value())
```

<a id="sym-1798189"></a>

## Eigen::internal::permute_symm_to_symm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 520 · function

```
void Eigen::internal::permute_symm_to_symm(const MatrixType & mat,SparseMatrix<typename MatrixType::Scalar,DstOrder,typename MatrixType::StorageIndex> & _dest,const typename MatrixType::StorageIndex * perm)
```

AST · строки 520–584

```
522 Операция — typedef typename MatrixType::StorageIndex StorageIndex;
523 Операция — typedef typename MatrixType::Scalar Scalar;
524 Операция — SparseMatrix<Scalar,DstOrder,StorageIndex>& dest(_dest.derived())
525 Операция — typedef Matrix<StorageIndex,Dynamic,1> VectorI;
526 Операция — typedef evaluator<MatrixType> MatEval;
527 Операция — typedef typename evaluator<MatrixType>::InnerIterator MatIterator;
529 Операция — enum { SrcOrder = MatrixType::IsRowMajor ? RowMajor : ColMajor, StorageOrderMatch = int(SrcOrder) == int(DstOrder), DstMode = DstOrder==RowMajor ? (_DstMode==Upper ? Lower : Upper) : _DstMode, SrcMode = SrcOrder==RowMajor ? (_SrcMode==Upper ? Lower : Upper) : _SrcMode }
536 Объявляет — MatEval matEval(mat);
538 Объявляет — Index size = mat.rows();
539 Объявляет — VectorI count(size);
540 Вызывает count.setZero()
541 Вызывает dest.resize(size,size)
542 Цикл — for(StorageIndex j = 0; j<size; ++j)
544   Объявляет — StorageIndex jp = perm ? perm[j] : j;
545   Цикл — for(MatIterator it(matEval,j); it; ++it)
547     Объявляет — StorageIndex i = it.index();
548     Если ((int(SrcMode)==int(Lower) && i<j) || (int(SrcMode)==int(Upper) && i>j))
549       Переходит к следующей итерации — continue;
551     Объявляет — StorageIndex ip = perm ? perm[i] : i;
552     Операция — count[int(DstMode)==int(Lower) ? (std::min)(ip,jp) : (std::max)(ip,jp)]++
555 Записывает в dest.outerIndexPtr()[0] значение 0
556 Цикл — for(Index j=0; j<size; ++j)
557   Записывает в dest.outerIndexPtr()[j+1] значение dest.outerIndexPtr()[j] + count[j]
558 Вызывает dest.resizeNonZeros(dest.outerIndexPtr()[size])
559 Цикл — for(Index j=0; j<size; ++j)
560   Записывает в count[j] значение dest.outerIndexPtr()[j]
562 Цикл — for(StorageIndex j = 0; j<size; ++j)
565   Цикл — for(MatIterator it(matEval,j); it; ++it)
567     Объявляет — StorageIndex i = it.index();
568     Если ((int(SrcMode)==int(Lower) && i<j) || (int(SrcMode)==int(Upper) && i>j))
569       Переходит к следующей итерации — continue;
571     Объявляет — StorageIndex jp = perm ? perm[j] : j;
572     Объявляет — StorageIndex ip = perm? perm[i] : i;
574     Объявляет — Index k = count[int(DstMode)==int(Lower) ? (std::min)(ip,jp) : (std::max)(ip,jp)]++;
575     Записывает в dest.innerIndexPtr()[k] значение int(DstMode)==int(Lower) ? (std::max)(ip,jp) : (std::min)(ip,jp)
577     Если (!StorageOrderMatch)
577       Вызывает std::swap(ip,jp)
578     Если ( ((int(DstMode)==int(Lower) && ip<jp) || (int(DstMode)==int(Upper) && ip>jp)))
579       Записывает в dest.valuePtr()[k] значение numext::conj(it.value())
580     Иначе
581       Записывает в dest.valuePtr()[k] значение it.value()
```

<a id="sym-1798190"></a>

## Eigen::SparseSymmetricPermutationProduct::SparseSymmetricPermutationProduct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 616 · function

```
Eigen::SparseSymmetricPermutationProduct::SparseSymmetricPermutationProduct(const MatrixType & mat,const Perm & perm)
```

AST · строки 616–618

```
617 Инициализирует — : m_matrix(mat), m_perm(perm)
618 Пустое тело функции.
```

<a id="sym-1798191"></a>

## Eigen::SparseSymmetricPermutationProduct::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 620 · function

```
Index Eigen::SparseSymmetricPermutationProduct::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–620

```
620 Возвращает m_matrix.rows()
```

<a id="sym-1798192"></a>

## Eigen::SparseSymmetricPermutationProduct::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 621 · function

```
Index Eigen::SparseSymmetricPermutationProduct::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает m_matrix.cols()
```

<a id="sym-1798193"></a>

## Eigen::SparseSymmetricPermutationProduct::matrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 623 · function

```
const NestedExpression & Eigen::SparseSymmetricPermutationProduct::matrix() const
```

Границы Ctags · строки 623–623

```
623 Возвращает m_matrix
```

<a id="sym-1798194"></a>

## Eigen::SparseSymmetricPermutationProduct::perm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 624 · function

```
const Perm & Eigen::SparseSymmetricPermutationProduct::perm() const
```

Границы Ctags · строки 624–624

```
624 Возвращает m_perm
```

<a id="sym-1798195"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 640 · function

```
void Eigen::internal::Assignment::run(SparseMatrix<Scalar,Options,DstIndex> & dst,const SrcXprType & src,const internal::assign_op<Scalar,typename MatrixType::Scalar> &)
```

AST · строки 640–646

```
643 Объявляет — SparseMatrix<Scalar,(Options&RowMajor)==RowMajor ? ColMajor : RowMajor, DstIndex> tmp;
644 Вызывает internal::permute_symm_to_fullsymm<Mode>(src.matrix(),tmp,src.perm().indices().data())
645 Записывает в dst значение tmp
```

<a id="sym-1798196"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSelfAdjointView.h, строка 649 · function

```
void Eigen::internal::Assignment::run(SparseSelfAdjointView<DestType,DestMode> & dst,const SrcXprType & src,const internal::assign_op<Scalar,typename MatrixType::Scalar> &)
```

AST · строки 649–652

```
651 Вызывает internal::permute_symm_to_symm<Mode,DestMode>(src.matrix(),dst.matrix(),src.perm().indices().data())
```

<a id="sym-1798197"></a>

## Eigen::internal::solve_sparse_through_dense_panels

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 23 · function

```
enable_if<Rhs::ColsAtCompileTime!=1&& Dest::ColsAtCompileTime!=1>::type Eigen::internal::solve_sparse_through_dense_panels(const Decomposition & dec,const Rhs & rhs,Dest & dest)
```

AST · строки 23–42

```
25 Вызывает EIGEN_STATIC_ASSERT((Dest::Flags&RowMajorBit)==0,THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
26 Операция — typedef typename Dest::Scalar DestScalar;
28 Объявляет — static const Index NbColsAtOnce = 4;
29 Объявляет — Index rhsCols = rhs.cols();
30 Объявляет — Index size = rhs.rows();
32 Объявляет — Index tmpCols = (std::min)(rhsCols, NbColsAtOnce);
33 Объявляет — Eigen::Matrix<DestScalar,Dynamic,Dynamic> tmp(size,tmpCols);
34 Объявляет — Eigen::Matrix<DestScalar,Dynamic,Dynamic> tmpX(size,tmpCols);
35 Цикл — for(Index k=0; k<rhsCols; k+=NbColsAtOnce)
37   Объявляет — Index actualCols = std::min<Index>(rhsCols-k, NbColsAtOnce);
38   Записывает в tmp.leftCols(actualCols) значение rhs.middleCols(k,actualCols)
39   Записывает в tmpX.leftCols(actualCols) значение dec.solve(tmp.leftCols(actualCols))
40   Записывает в dest.middleCols(k,actualCols) значение tmpX.leftCols(actualCols).sparseView()
```

<a id="sym-1798198"></a>

## Eigen::internal::solve_sparse_through_dense_panels

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 47 · function

```
enable_if<Rhs::ColsAtCompileTime==1||Dest::ColsAtCompileTime==1>::type Eigen::internal::solve_sparse_through_dense_panels(const Decomposition & dec,const Rhs & rhs,Dest & dest)
```

AST · строки 47–55

```
49 Операция — typedef typename Dest::Scalar DestScalar;
50 Объявляет — Index size = rhs.rows();
51 Объявляет — Eigen::Matrix<DestScalar,Dynamic,1> rhs_dense(rhs);
52 Объявляет — Eigen::Matrix<DestScalar,Dynamic,1> dest_dense(size);
53 Записывает в dest_dense значение dec.solve(rhs_dense)
54 Записывает в dest значение dest_dense.sparseView()
```

<a id="sym-1798199"></a>

## Eigen::SparseSolverBase::SparseSolverBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 72 · function

```
Eigen::SparseSolverBase::SparseSolverBase()
```

AST · строки 72–74

```
73 Инициализирует — : m_isInitialized(false)
74 Пустое тело функции.
```

<a id="sym-1798200"></a>

## Eigen::SparseSolverBase::~SparseSolverBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 76 · function

```
Eigen::SparseSolverBase::~SparseSolverBase()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-1798201"></a>

## Eigen::SparseSolverBase::derived

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 79 · function

```
Derived & Eigen::SparseSolverBase::derived()
```

Границы Ctags · строки 79–79

```
79 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1798202"></a>

## Eigen::SparseSolverBase::derived

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 80 · function

```
const Derived & Eigen::SparseSolverBase::derived() const
```

Границы Ctags · строки 80–80

```
80 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1798203"></a>

## Eigen::SparseSolverBase::solve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 88 · function

```
const Solve<Derived,Rhs> Eigen::SparseSolverBase::solve(const MatrixBase<Rhs> & b) const
```

AST · строки 88–93

```
90 Вызывает eigen_assert(m_isInitialized && "Solver is not initialized.")
91 Вызывает eigen_assert(derived().rows()==b.rows() && "solve(): invalid number of rows of the right hand side matrix b")
92 Возвращает Solve<Derived, Rhs>(derived(), b.derived())
```

<a id="sym-1798204"></a>

## Eigen::SparseSolverBase::solve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 101 · function

```
const Solve<Derived,Rhs> Eigen::SparseSolverBase::solve(const SparseMatrixBase<Rhs> & b) const
```

AST · строки 101–106

```
103 Вызывает eigen_assert(m_isInitialized && "Solver is not initialized.")
104 Вызывает eigen_assert(derived().rows()==b.rows() && "solve(): invalid number of rows of the right hand side matrix b")
105 Возвращает Solve<Derived, Rhs>(derived(), b.derived())
```

<a id="sym-1798205"></a>

## Eigen::SparseSolverBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSolverBase.h, строка 111 · function

```
void Eigen::SparseSolverBase::_solve_impl(const SparseMatrixBase<Rhs> & b,SparseMatrixBase<Dest> & dest) const
```

AST · строки 111–114

```
113 Вызывает internal::solve_sparse_through_dense_panels(derived(), b.derived(), dest.derived())
```

<a id="sym-1798206"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 20 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_impl(const Lhs & lhs,const Rhs & rhs,ResultType & res,const typename ResultType::RealScalar & tolerance)
```

AST · строки 20–78

```
24 Операция — typedef typename remove_all<Rhs>::type::Scalar RhsScalar;
25 Операция — typedef typename remove_all<ResultType>::type::Scalar ResScalar;
26 Операция — typedef typename remove_all<Lhs>::type::StorageIndex StorageIndex;
29 Объявляет — Index rows = lhs.innerSize();
30 Объявляет — Index cols = rhs.outerSize();
32 Вызывает eigen_assert(lhs.outerSize() == rhs.innerSize())
35 Объявляет — AmbiVector<ResScalar,StorageIndex> tempVector(rows);
38 Если (ResultType::IsRowMajor)
39   Вызывает res.resize(cols, rows)
40 Иначе
41   Вызывает res.resize(rows, cols)
43 Объявляет — evaluator<Lhs> lhsEval(lhs);
44 Объявляет — evaluator<Rhs> rhsEval(rhs);
52 Объявляет — Index estimated_nnz_prod = lhsEval.nonZerosEstimate() + rhsEval.nonZerosEstimate();
54 Вызывает res.reserve(estimated_nnz_prod)
55 Объявляет — double ratioColRes = double(estimated_nnz_prod)/(double(lhs.rows())*double(rhs.cols()));
56 Цикл — for (Index j=0; j<cols; ++j)
61   Вызывает tempVector.init(ratioColRes)
62   Вызывает tempVector.setZero()
63   Цикл — for (typename evaluator<Rhs>::InnerIterator rhsIt(rhsEval, j); rhsIt; ++rhsIt)
66     Вызывает tempVector.restart()
67     Объявляет — RhsScalar x = rhsIt.value();
68     Цикл — for (typename evaluator<Lhs>::InnerIterator lhsIt(lhsEval, rhsIt.index()); lhsIt; ++lhsIt)
70       Обновляет tempVector.coeffRef(lhsIt.index()) операцией += с lhsIt.value() * x
73   Вызывает res.startVec(j)
74   Цикл — for (typename AmbiVector<ResScalar,StorageIndex>::Iterator it(tempVector,tolerance); it; ++it)
75     Записывает в res.insertBackByOuterInner(j,it.index()) значение it.value()
77 Вызывает res.finalize()
```

<a id="sym-1798207"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 91 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 91–96

```
93 Объявляет — typename remove_all<ResultType>::type _res(res.rows(), res.cols());
94 Вызывает internal::sparse_sparse_product_with_pruning_impl<Lhs,Rhs,ResultType>(lhs, rhs, _res, tolerance)
95 Вызывает res.swap(_res)
```

<a id="sym-1798208"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 103 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 103–110

```
106 Операция — typedef SparseMatrix<typename ResultType::Scalar,ColMajor,typename ResultType::StorageIndex> SparseTemporaryType;
107 Объявляет — SparseTemporaryType _res(res.rows(), res.cols());
108 Вызывает internal::sparse_sparse_product_with_pruning_impl<Lhs,Rhs,SparseTemporaryType>(lhs, rhs, _res, tolerance)
109 Записывает в res значение _res
```

<a id="sym-1798209"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 117 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 117–123

```
120 Объявляет — typename remove_all<ResultType>::type _res(res.rows(), res.cols());
121 Вызывает internal::sparse_sparse_product_with_pruning_impl<Rhs,Lhs,ResultType>(rhs, lhs, _res, tolerance)
122 Вызывает res.swap(_res)
```

<a id="sym-1798210"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 130 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 130–143

```
132 Операция — typedef SparseMatrix<typename Lhs::Scalar,ColMajor,typename Lhs::StorageIndex> ColMajorMatrixLhs;
133 Операция — typedef SparseMatrix<typename Rhs::Scalar,ColMajor,typename Lhs::StorageIndex> ColMajorMatrixRhs;
134 Объявляет — ColMajorMatrixLhs colLhs(lhs);
135 Объявляет — ColMajorMatrixRhs colRhs(rhs);
136 Вызывает internal::sparse_sparse_product_with_pruning_impl<ColMajorMatrixLhs,ColMajorMatrixRhs,ResultType>(colLhs, colRhs, res, tolerance)
```

<a id="sym-1798211"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 150 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 150–155

```
152 Операция — typedef SparseMatrix<typename Lhs::Scalar,RowMajor,typename Lhs::StorageIndex> RowMajorMatrixLhs;
153 Объявляет — RowMajorMatrixLhs rowLhs(lhs);
154 Вызывает sparse_sparse_product_with_pruning_selector<RowMajorMatrixLhs,Rhs,ResultType,RowMajor,RowMajor>(rowLhs,rhs,res,tolerance)
```

<a id="sym-1798212"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 162 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 162–167

```
164 Операция — typedef SparseMatrix<typename Rhs::Scalar,RowMajor,typename Lhs::StorageIndex> RowMajorMatrixRhs;
165 Объявляет — RowMajorMatrixRhs rowRhs(rhs);
166 Вызывает sparse_sparse_product_with_pruning_selector<Lhs,RowMajorMatrixRhs,ResultType,RowMajor,RowMajor,RowMajor>(lhs,rowRhs,res,tolerance)
```

<a id="sym-1798213"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 174 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 174–179

```
176 Операция — typedef SparseMatrix<typename Rhs::Scalar,ColMajor,typename Lhs::StorageIndex> ColMajorMatrixRhs;
177 Объявляет — ColMajorMatrixRhs colRhs(rhs);
178 Вызывает internal::sparse_sparse_product_with_pruning_impl<Lhs,ColMajorMatrixRhs,ResultType>(lhs, colRhs, res, tolerance)
```

<a id="sym-1798214"></a>

## Eigen::internal::sparse_sparse_product_with_pruning_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseSparseProductWithPruning.h, строка 186 · function

```
void Eigen::internal::sparse_sparse_product_with_pruning_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res,const RealScalar & tolerance)
```

AST · строки 186–191

```
188 Операция — typedef SparseMatrix<typename Lhs::Scalar,ColMajor,typename Lhs::StorageIndex> ColMajorMatrixLhs;
189 Объявляет — ColMajorMatrixLhs colLhs(lhs);
190 Вызывает internal::sparse_sparse_product_with_pruning_impl<ColMajorMatrixLhs,Rhs,ResultType>(colLhs, rhs, res, tolerance)
```

<a id="sym-1798215"></a>

## Eigen::internal::SparseTransposeImpl::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 31 · function

```
Index Eigen::internal::SparseTransposeImpl::nonZeros() const
```

AST · строки 31–31

```
31 Возвращает derived().nestedExpression().nonZeros()
```

<a id="sym-1798216"></a>

## Eigen::internal::SparseTransposeImpl::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 33 · function

```
const Scalar * Eigen::internal::SparseTransposeImpl::valuePtr() const
```

AST · строки 33–33

```
33 Возвращает derived().nestedExpression().valuePtr()
```

<a id="sym-1798217"></a>

## Eigen::internal::SparseTransposeImpl::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 34 · function

```
const StorageIndex * Eigen::internal::SparseTransposeImpl::innerIndexPtr() const
```

AST · строки 34–34

```
34 Возвращает derived().nestedExpression().innerIndexPtr()
```

<a id="sym-1798218"></a>

## Eigen::internal::SparseTransposeImpl::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 35 · function

```
const StorageIndex * Eigen::internal::SparseTransposeImpl::outerIndexPtr() const
```

AST · строки 35–35

```
35 Возвращает derived().nestedExpression().outerIndexPtr()
```

<a id="sym-1798219"></a>

## Eigen::internal::SparseTransposeImpl::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 36 · function

```
const StorageIndex * Eigen::internal::SparseTransposeImpl::innerNonZeroPtr() const
```

AST · строки 36–36

```
36 Возвращает derived().nestedExpression().innerNonZeroPtr()
```

<a id="sym-1798220"></a>

## Eigen::internal::SparseTransposeImpl::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 38 · function

```
Scalar * Eigen::internal::SparseTransposeImpl::valuePtr()
```

AST · строки 38–38

```
38 Возвращает derived().nestedExpression().valuePtr()
```

<a id="sym-1798221"></a>

## Eigen::internal::SparseTransposeImpl::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 39 · function

```
StorageIndex * Eigen::internal::SparseTransposeImpl::innerIndexPtr()
```

AST · строки 39–39

```
39 Возвращает derived().nestedExpression().innerIndexPtr()
```

<a id="sym-1798222"></a>

## Eigen::internal::SparseTransposeImpl::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 40 · function

```
StorageIndex * Eigen::internal::SparseTransposeImpl::outerIndexPtr()
```

AST · строки 40–40

```
40 Возвращает derived().nestedExpression().outerIndexPtr()
```

<a id="sym-1798223"></a>

## Eigen::internal::SparseTransposeImpl::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 41 · function

```
StorageIndex * Eigen::internal::SparseTransposeImpl::innerNonZeroPtr()
```

AST · строки 41–41

```
41 Возвращает derived().nestedExpression().innerNonZeroPtr()
```

<a id="sym-1798224"></a>

## Eigen::internal::unary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 62 · function

```
Index Eigen::internal::unary_evaluator::nonZerosEstimate() const
```

Возвращает результат m_argImpl.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает m_argImpl.nonZerosEstimate()
```

<a id="sym-1798225"></a>

## Eigen::internal::unary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 69 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::InnerIterator(const unary_evaluator & unaryOp,Index outer)
```

Границы Ctags · строки 69–71

```
71 Пустое тело функции.
```

<a id="sym-1798226"></a>

## Eigen::internal::unary_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 73 · function

```
Index Eigen::internal::unary_evaluator::InnerIterator::row() const
```

Возвращает результат EvalIterator::col без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает EvalIterator::col()
```

<a id="sym-1798227"></a>

## Eigen::internal::unary_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 74 · function

```
Index Eigen::internal::unary_evaluator::InnerIterator::col() const
```

Возвращает результат EvalIterator::row без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает EvalIterator::row()
```

<a id="sym-1798228"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTranspose.h, строка 82 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

AST · строки 82–82

```
82 Инициализирует — :m_argImpl(op.nestedExpression())
82 Пустое тело функции.
```

<a id="sym-1798229"></a>

## Eigen::TriangularViewImpl::solve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 39 · prototype

```
void Eigen::TriangularViewImpl::solve() const
```

Комментарий исходника

```
dummy solve function to make TriangularView happy.
```

<a id="sym-1798230"></a>

## Eigen::TriangularViewImpl::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 52 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TriangularViewImpl::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 52–56

```
53 Если (!(internal::is_same<RhsType,DstType>::value && internal::extract_data(dst) == internal::extract_data(rhs)))
54   Записывает в dst значение rhs
55 Вызывает this->solveInPlace(dst)
```

<a id="sym-1798231"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 59 · prototype

```
void Eigen::TriangularViewImpl::solveInPlace(MatrixBase<OtherDerived> & other) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798342)

Комментарий исходника

```
Applies the inverse of \c *this to the dense vector or matrix \a other, "in-place"
```

<a id="sym-1798232"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 62 · prototype

```
void Eigen::TriangularViewImpl::solveInPlace(SparseMatrixBase<OtherDerived> & other) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798344)

Комментарий исходника

```
Applies the inverse of \c *this to the sparse vector or matrix \a other, "in-place"
```

<a id="sym-1798233"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 94 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 94–94

```
94 Инициализирует — : m_argImpl(xpr.nestedExpression()), m_arg(xpr.nestedExpression())
94 Пустое тело функции.
```

<a id="sym-1798234"></a>

## Eigen::internal::unary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 96 · function

```
Index Eigen::internal::unary_evaluator::nonZerosEstimate() const
```

Возвращает результат m_argImpl.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает m_argImpl.nonZerosEstimate()
```

<a id="sym-1798235"></a>

## Eigen::internal::unary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 105 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::InnerIterator(const unary_evaluator & xprEval,Index outer)
```

Границы Ctags с фрагментами · строки 105–121

```
108 Если (SkipFirst)
110   Цикл с условием — while((*this) && ((HasUnitDiag||SkipDiag) ? this->index()<=outer : this->index()<outer))
111     Вызывает Base::operator++()
112   Если (HasUnitDiag)
113     Записывает в m_returnOne значение m_containsDiag
115 Иначе
115   Если (HasUnitDiag && ((!Base::operator bool()) || Base::index()>=Base::outer()))
117     Если ((!SkipFirst) && Base::operator bool())
118       Вызывает Base::operator++()
119     Записывает в m_returnOne значение m_containsDiag
```

<a id="sym-1798236"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 123 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::unary_evaluator::InnerIterator::operator ++()
```

Границы Ctags с фрагментами · строки 123–138

```
125 Если (HasUnitDiag && m_returnOne)
126   Записывает в m_returnOne значение false
127 Иначе
129   Вызывает Base::operator++()
130   Если (HasUnitDiag && (!SkipFirst) && ((!Base::operator bool()) || Base::index()>=Base::outer()))
132     Если ((!SkipFirst) && Base::operator bool())
133       Вызывает Base::operator++()
134     Записывает в m_returnOne значение m_containsDiag
137 Возвращает *this
```

<a id="sym-1798237"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 140 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::operator bool() const
```

Границы Ctags с фрагментами · строки 140–150

```
142 Если (HasUnitDiag && m_returnOne)
143   Возвращает true
144 Если (SkipFirst)
144   Возвращает Base::operator bool()
145 Иначе
147   Если (SkipDiag)
147     Возвращает (Base::operator bool() && this->index() < this->outer())
148   Иначе
148     Возвращает (Base::operator bool() && this->index() <= this->outer())
```

<a id="sym-1798238"></a>

## Eigen::internal::unary_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 154 · function

```
StorageIndex Eigen::internal::unary_evaluator::InnerIterator::index() const
```

AST · строки 154–158

```
156 Если (HasUnitDiag && m_returnOne)
156   Возвращает internal::convert_index<StorageIndex>(Base::outer())
157 Иначе
157   Возвращает Base::index()
```

<a id="sym-1798239"></a>

## Eigen::internal::unary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 159 · function

```
Scalar Eigen::internal::unary_evaluator::InnerIterator::value() const
```

AST · строки 159–163

```
161 Если (HasUnitDiag && m_returnOne)
161   Возвращает Scalar(1)
162 Иначе
162   Возвращает Base::value()
```

<a id="sym-1798240"></a>

## Eigen::internal::unary_evaluator::InnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 169 · prototype

```
Scalar & Eigen::internal::unary_evaluator::InnerIterator::valueRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1798241"></a>

## Eigen::SparseMatrixBase::triangularView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseTriangularView.h, строка 182 · function

```
const TriangularView<const Derived,Mode> Eigen::SparseMatrixBase::triangularView() const
```

AST · строки 182–185

```
184 Возвращает TriangularView<const Derived, Mode>(derived())
```

<a id="sym-1798242"></a>

## Eigen::internal::SparseTriangularShape::debugName

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 137 · function

```
std::string Eigen::internal::SparseTriangularShape::debugName()
```

AST · строки 137–137

```
137 Возвращает "SparseTriangularShape"
```

<a id="sym-1798243"></a>

## Eigen::internal::SparseSelfAdjointShape::debugName

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 138 · function

```
std::string Eigen::internal::SparseSelfAdjointShape::debugName()
```

AST · строки 138–138

```
138 Возвращает "SparseSelfAdjointShape"
```

<a id="sym-1798244"></a>

## Eigen::internal::LowerBoundIndex::LowerBoundIndex

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 145 · function

```
Eigen::internal::LowerBoundIndex::LowerBoundIndex()
```

AST · строки 145–145

```
145 Инициализирует — : value(-1), found(false)
145 Пустое тело функции.
```

<a id="sym-1798245"></a>

## Eigen::internal::LowerBoundIndex::LowerBoundIndex

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 146 · function

```
Eigen::internal::LowerBoundIndex::LowerBoundIndex(Index val,bool ok)
```

AST · строки 146–146

```
146 Инициализирует — : value(val), found(ok)
146 Пустое тело функции.
```

<a id="sym-1798246"></a>

## Eigen::Triplet::Triplet

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 165 · function

```
Eigen::Triplet::Triplet()
```

AST · строки 165–165

```
165 Инициализирует — : m_row(0), m_col(0), m_value(0)
165 Пустое тело функции.
```

<a id="sym-1798247"></a>

## Eigen::Triplet::Triplet

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 167 · function

```
Eigen::Triplet::Triplet(const StorageIndex & i,const StorageIndex & j,const Scalar & v=Scalar (0))
```

AST · строки 167–169

```
168 Инициализирует — : m_row(i), m_col(j), m_value(v)
169 Пустое тело функции.
```

<a id="sym-1798248"></a>

## Eigen::Triplet::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 172 · function

```
const StorageIndex & Eigen::Triplet::row() const
```

Границы Ctags · строки 172–172

```
172 Возвращает m_row
```

<a id="sym-1798249"></a>

## Eigen::Triplet::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 175 · function

```
const StorageIndex & Eigen::Triplet::col() const
```

Границы Ctags · строки 175–175

```
175 Возвращает m_col
```

<a id="sym-1798250"></a>

## Eigen::Triplet::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseUtil.h, строка 178 · function

```
const Scalar & Eigen::Triplet::value() const
```

Границы Ctags · строки 178–178

```
178 Возвращает m_value
```

<a id="sym-1798251"></a>

## Eigen::SparseVector::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 81 · function

```
EIGEN_STRONG_INLINE Index Eigen::SparseVector::rows() const
```

Выбирает возвращаемое выражение по условию IsColVector. При истинном условии вычисляется m_size, при ложном — 1.

AST · строки 81–81

```
81 Возвращает IsColVector ? m_size : 1
```

<a id="sym-1798252"></a>

## Eigen::SparseVector::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 82 · function

```
EIGEN_STRONG_INLINE Index Eigen::SparseVector::cols() const
```

Выбирает возвращаемое выражение по условию IsColVector. При истинном условии вычисляется 1, при ложном — m_size.

AST · строки 82–82

```
82 Возвращает IsColVector ? 1 : m_size
```

<a id="sym-1798253"></a>

## Eigen::SparseVector::innerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 83 · function

```
EIGEN_STRONG_INLINE Index Eigen::SparseVector::innerSize() const
```

AST · строки 83–83

```
83 Возвращает m_size
```

<a id="sym-1798254"></a>

## Eigen::SparseVector::outerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 84 · function

```
EIGEN_STRONG_INLINE Index Eigen::SparseVector::outerSize() const
```

AST · строки 84–84

```
84 Возвращает 1
```

<a id="sym-1798255"></a>

## Eigen::SparseVector::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 86 · function

```
EIGEN_STRONG_INLINE const Scalar * Eigen::SparseVector::valuePtr() const
```

Возвращает результат m_data.valuePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает m_data.valuePtr()
```

<a id="sym-1798256"></a>

## Eigen::SparseVector::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 87 · function

```
EIGEN_STRONG_INLINE Scalar * Eigen::SparseVector::valuePtr()
```

Возвращает результат m_data.valuePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает m_data.valuePtr()
```

<a id="sym-1798257"></a>

## Eigen::SparseVector::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 89 · function

```
EIGEN_STRONG_INLINE const StorageIndex * Eigen::SparseVector::innerIndexPtr() const
```

Возвращает результат m_data.indexPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает m_data.indexPtr()
```

<a id="sym-1798258"></a>

## Eigen::SparseVector::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 90 · function

```
EIGEN_STRONG_INLINE StorageIndex * Eigen::SparseVector::innerIndexPtr()
```

Возвращает результат m_data.indexPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–90

```
90 Возвращает m_data.indexPtr()
```

<a id="sym-1798259"></a>

## Eigen::SparseVector::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 92 · function

```
const StorageIndex * Eigen::SparseVector::outerIndexPtr() const
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-1798260"></a>

## Eigen::SparseVector::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 93 · function

```
StorageIndex * Eigen::SparseVector::outerIndexPtr()
```

AST · строки 93–93

```
93 Возвращает 0
```

<a id="sym-1798261"></a>

## Eigen::SparseVector::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 94 · function

```
const StorageIndex * Eigen::SparseVector::innerNonZeroPtr() const
```

AST · строки 94–94

```
94 Возвращает 0
```

<a id="sym-1798262"></a>

## Eigen::SparseVector::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 95 · function

```
StorageIndex * Eigen::SparseVector::innerNonZeroPtr()
```

AST · строки 95–95

```
95 Возвращает 0
```

<a id="sym-1798263"></a>

## Eigen::SparseVector::data

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 98 · function

```
Storage & Eigen::SparseVector::data()
```

Границы Ctags · строки 98–98

```
98 Возвращает m_data
```

<a id="sym-1798264"></a>

## Eigen::SparseVector::data

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 100 · function

```
const Storage & Eigen::SparseVector::data() const
```

Границы Ctags · строки 100–100

```
100 Возвращает m_data
```

<a id="sym-1798265"></a>

## Eigen::SparseVector::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 102 · function

```
Scalar Eigen::SparseVector::coeff(Index row,Index col) const
```

AST · строки 102–106

```
104 Вызывает eigen_assert(IsColVector ? (col==0 && row>=0 && row<m_size) : (row==0 && col>=0 && col<m_size))
105 Возвращает coeff(IsColVector ? row : col)
```

<a id="sym-1798266"></a>

## Eigen::SparseVector::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 107 · function

```
Scalar Eigen::SparseVector::coeff(Index i) const
```

AST · строки 107–111

```
109 Вызывает eigen_assert(i>=0 && i<m_size)
110 Возвращает m_data.at(StorageIndex(i))
```

<a id="sym-1798267"></a>

## Eigen::SparseVector::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 113 · function

```
Scalar & Eigen::SparseVector::coeffRef(Index row,Index col)
```

Границы Ctags · строки 113–117

```
115 Вызывает eigen_assert(IsColVector ? (col==0 && row>=0 && row<m_size) : (row==0 && col>=0 && col<m_size))
116 Возвращает coeffRef(IsColVector ? row : col)
```

<a id="sym-1798268"></a>

## Eigen::SparseVector::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 125 · function

```
Scalar & Eigen::SparseVector::coeffRef(Index i)
```

Границы Ctags · строки 125–130

```
127 Вызывает eigen_assert(i>=0 && i<m_size)
129 Возвращает m_data.atWithInsertion(StorageIndex(i))
```

<a id="sym-1798269"></a>

## Eigen::SparseVector::setZero

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 137 · function

```
void Eigen::SparseVector::setZero()
```

Передаёт управление m_data.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает m_data.clear()
```

<a id="sym-1798270"></a>

## Eigen::SparseVector::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 140 · function

```
Index Eigen::SparseVector::nonZeros() const
```

Возвращает результат m_data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает m_data.size()
```

<a id="sym-1798271"></a>

## Eigen::SparseVector::startVec

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 142 · function

```
void Eigen::SparseVector::startVec(Index outer)
```

AST · строки 142–146

```
144 Вызывает EIGEN_UNUSED_VARIABLE(outer)
145 Вызывает eigen_assert(outer==0)
```

<a id="sym-1798272"></a>

## Eigen::SparseVector::insertBackByOuterInner

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 148 · function

```
Scalar & Eigen::SparseVector::insertBackByOuterInner(Index outer,Index inner)
```

Границы Ctags · строки 148–153

```
150 Вызывает EIGEN_UNUSED_VARIABLE(outer)
151 Вызывает eigen_assert(outer==0)
152 Возвращает insertBack(inner)
```

<a id="sym-1798273"></a>

## Eigen::SparseVector::insertBack

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 154 · function

```
Scalar & Eigen::SparseVector::insertBack(Index i)
```

Границы Ctags · строки 154–158

```
156 Вызывает m_data.append(0, i)
157 Возвращает m_data.value(m_data.size()-1)
```

<a id="sym-1798274"></a>

## Eigen::SparseVector::insertBackByOuterInnerUnordered

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 160 · function

```
Scalar & Eigen::SparseVector::insertBackByOuterInnerUnordered(Index outer,Index inner)
```

Границы Ctags · строки 160–165

```
162 Вызывает EIGEN_UNUSED_VARIABLE(outer)
163 Вызывает eigen_assert(outer==0)
164 Возвращает insertBackUnordered(inner)
```

<a id="sym-1798275"></a>

## Eigen::SparseVector::insertBackUnordered

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 166 · function

```
Scalar & Eigen::SparseVector::insertBackUnordered(Index i)
```

Границы Ctags · строки 166–170

```
168 Вызывает m_data.append(0, i)
169 Возвращает m_data.value(m_data.size()-1)
```

<a id="sym-1798276"></a>

## Eigen::SparseVector::insert

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 172 · function

```
Scalar & Eigen::SparseVector::insert(Index row,Index col)
```

Границы Ctags · строки 172–181

```
174 Вызывает eigen_assert(IsColVector ? (col==0 && row>=0 && row<m_size) : (row==0 && col>=0 && col<m_size))
176 Объявляет — Index inner = IsColVector ? row : col;
177 Объявляет — Index outer = IsColVector ? col : row;
178 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(outer)
179 Вызывает eigen_assert(outer==0)
180 Возвращает insert(inner)
```

<a id="sym-1798277"></a>

## Eigen::SparseVector::insert

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 182 · function

```
Scalar & Eigen::SparseVector::insert(Index i)
```

Границы Ctags · строки 182–200

```
184 Вызывает eigen_assert(i>=0 && i<m_size)
186 Объявляет — Index startId = 0;
187 Объявляет — Index p = Index(m_data.size()) - 1;
189 Вызывает m_data.resize(p+2,1)
191 Цикл с условием — while ( (p >= startId) && (m_data.index(p) > i) )
193   Записывает в m_data.index(p+1) значение m_data.index(p)
194   Записывает в m_data.value(p+1) значение m_data.value(p)
195   Операция — --p
197 Записывает в m_data.index(p+1) значение convert_index(i)
198 Записывает в m_data.value(p+1) значение 0
199 Возвращает m_data.value(p+1)
```

<a id="sym-1798278"></a>

## Eigen::SparseVector::reserve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 204 · function

```
void Eigen::SparseVector::reserve(Index reserveSize)
```

Передаёт управление m_data.reserve с аргументами reserveSize. Сам вызов записан как отдельная инструкция.

AST · строки 204–204

```
204 Вызывает m_data.reserve(reserveSize)
```

<a id="sym-1798279"></a>

## Eigen::SparseVector::finalize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 207 · function

```
void Eigen::SparseVector::finalize()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1798280"></a>

## Eigen::SparseVector::prune

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 210 · function

```
void Eigen::SparseVector::prune(const Scalar & reference,const RealScalar & epsilon=NumTraits<RealScalar>::dummy_precision ())
```

Передаёт управление m_data.prune с аргументами reference,epsilon. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает m_data.prune(reference,epsilon)
```

<a id="sym-1798281"></a>

## Eigen::SparseVector::resize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 223 · function

```
void Eigen::SparseVector::resize(Index rows,Index cols)
```

AST · строки 223–227

```
225 Вызывает eigen_assert((IsColVector ? cols : rows)==1 && "Outer dimension must equal 1")
226 Вызывает resize(IsColVector ? rows : cols)
```

<a id="sym-1798282"></a>

## Eigen::SparseVector::resize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 233 · function

```
void Eigen::SparseVector::resize(Index newSize)
```

AST · строки 233–237

```
235 Записывает в m_size значение newSize
236 Вызывает m_data.clear()
```

<a id="sym-1798283"></a>

## Eigen::SparseVector::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 246 · function

```
void Eigen::SparseVector::conservativeResize(Index newSize)
```

AST · строки 246–255

```
248 Если (newSize < m_size)
250   Объявляет — Index i = 0;
251   Цикл с условием — while (i<m_data.size() && m_data.index(i)<newSize)
251     Операция — ++i
252   Вызывает m_data.resize(i)
254 Записывает в m_size значение newSize
```

<a id="sym-1798284"></a>

## Eigen::SparseVector::resizeNonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 257 · function

```
void Eigen::SparseVector::resizeNonZeros(Index size)
```

Передаёт управление m_data.resize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 257–257

```
257 Вызывает m_data.resize(size)
```

<a id="sym-1798285"></a>

## Eigen::SparseVector::SparseVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 259 · function

```
Eigen::SparseVector::SparseVector()
```

AST · строки 259–259

```
259 Инициализирует — : m_size(0)
259 Вызывает check_template_parameters()
259 Вызывает resize(0)
```

<a id="sym-1798286"></a>

## Eigen::SparseVector::SparseVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 261 · function

```
Eigen::SparseVector::SparseVector(Index size)
```

AST · строки 261–261

```
261 Инициализирует — : m_size(0)
261 Вызывает check_template_parameters()
261 Вызывает resize(size)
```

<a id="sym-1798287"></a>

## Eigen::SparseVector::SparseVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 263 · function

```
Eigen::SparseVector::SparseVector(Index rows,Index cols)
```

AST · строки 263–263

```
263 Инициализирует — : m_size(0)
263 Вызывает check_template_parameters()
263 Вызывает resize(rows,cols)
```

<a id="sym-1798288"></a>

## Eigen::SparseVector::SparseVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 266 · function

```
Eigen::SparseVector::SparseVector(const SparseMatrixBase<OtherDerived> & other)
```

AST с фрагментами · строки 266–274

```
267 Инициализирует — : m_size(0)
269 Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
270   Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
272 Вызывает check_template_parameters()
273 Записывает в *this значение other.derived()
```

<a id="sym-1798289"></a>

## Eigen::SparseVector::SparseVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 276 · function

```
Eigen::SparseVector::SparseVector(const SparseVector & other)
```

AST · строки 276–281

```
277 Инициализирует — : Base(other), m_size(0)
279 Вызывает check_template_parameters()
280 Записывает в *this значение other.derived()
```

<a id="sym-1798290"></a>

## Eigen::SparseVector::swap

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 287 · function

```
void Eigen::SparseVector::swap(SparseVector & other)
```

AST · строки 287–291

```
289 Вызывает std::swap(m_size, other.m_size)
290 Вызывает m_data.swap(other.m_data)
```

<a id="sym-1798291"></a>

## Eigen::SparseVector::swap

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 294 · function

```
void Eigen::SparseVector::swap(SparseMatrix<Scalar,OtherOptions,StorageIndex> & other)
```

AST · строки 294–299

```
296 Вызывает eigen_assert(other.outerSize()==1)
297 Вызывает std::swap(m_size, other.m_innerSize)
298 Вызывает m_data.swap(other.m_data)
```

<a id="sym-1798292"></a>

## Eigen::SparseVector::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 301 · function

```
SparseVector & Eigen::SparseVector::operator =(const SparseVector & other)
```

Границы Ctags · строки 301–313

```
303 Если (other.isRValue())
305   Вызывает swap(other.const_cast_derived())
307 Иначе
309   Вызывает resize(other.size())
310   Записывает в m_data значение other.m_data
312 Возвращает *this
```

<a id="sym-1798293"></a>

## Eigen::SparseVector::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 316 · function

```
SparseVector & Eigen::SparseVector::operator =(const SparseMatrixBase<OtherDerived> & other)
```

Границы Ctags · строки 316–322

```
318 Объявляет — SparseVector tmp(other.size());
319 Вызывает internal::sparse_vector_assign_selector<SparseVector,OtherDerived>::run(tmp,other.derived())
320 Вызывает this->swap(tmp)
321 Возвращает *this
```

<a id="sym-1798294"></a>

## Eigen::SparseVector::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 326 · function

```
SparseVector & Eigen::SparseVector::operator =(const SparseSparseProduct<Lhs,Rhs> & product)
```

Границы Ctags · строки 326–329

```
328 Возвращает Base::operator=(product)
```

<a id="sym-1798295"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 332 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const SparseVector & m)
```

Границы Ctags · строки 332–338

```
334 Цикл — for (Index i=0; i<m.nonZeros(); ++i)
335   Операция — s << "(" << m.m_data.value(i) << "," << m.m_data.index(i) << ") "
336 Операция — s << std::endl
337 Возвращает s
```

<a id="sym-1798296"></a>

## Eigen::SparseVector::~SparseVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 341 · function

```
Eigen::SparseVector::~SparseVector()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-1798297"></a>

## Eigen::SparseVector::sum

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 344 · prototype

```
Scalar Eigen::SparseVector::sum() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798126)

Комментарий исходника

```
Overloaded for performance
```

<a id="sym-1798298"></a>

## Eigen::SparseVector::startFill

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 349 · function

```
EIGEN_DEPRECATED void Eigen::SparseVector::startFill(Index reserve)
```

AST · строки 349–353

```
351 Вызывает setZero()
352 Вызывает m_data.reserve(reserve)
```

<a id="sym-1798299"></a>

## Eigen::SparseVector::fill

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 356 · function

```
EIGEN_DEPRECATED Scalar & Eigen::SparseVector::fill(Index r,Index c)
```

Границы Ctags · строки 356–360

```
358 Вызывает eigen_assert(r==0 || c==0)
359 Возвращает fill(IsColVector ? r : c)
```

<a id="sym-1798300"></a>

## Eigen::SparseVector::fill

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 363 · function

```
EIGEN_DEPRECATED Scalar & Eigen::SparseVector::fill(Index i)
```

Границы Ctags · строки 363–367

```
365 Вызывает m_data.append(0, i)
366 Возвращает m_data.value(m_data.size()-1)
```

<a id="sym-1798301"></a>

## Eigen::SparseVector::fillrand

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 370 · function

```
EIGEN_DEPRECATED Scalar & Eigen::SparseVector::fillrand(Index r,Index c)
```

Границы Ctags · строки 370–374

```
372 Вызывает eigen_assert(r==0 || c==0)
373 Возвращает fillrand(IsColVector ? r : c)
```

<a id="sym-1798302"></a>

## Eigen::SparseVector::fillrand

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 377 · function

```
EIGEN_DEPRECATED Scalar & Eigen::SparseVector::fillrand(Index i)
```

Возвращает результат insert с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 377–380

```
379 Возвращает insert(i)
```

<a id="sym-1798303"></a>

## Eigen::SparseVector::endFill

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 383 · function

```
EIGEN_DEPRECATED void Eigen::SparseVector::endFill()
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-1798304"></a>

## Eigen::SparseVector::_data

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 387 · function

```
EIGEN_DEPRECATED Storage & Eigen::SparseVector::_data()
```

Границы Ctags · строки 387–387

```
387 Возвращает m_data
```

<a id="sym-1798305"></a>

## Eigen::SparseVector::_data

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 389 · function

```
EIGEN_DEPRECATED const Storage & Eigen::SparseVector::_data() const
```

Границы Ctags · строки 389–389

```
389 Возвращает m_data
```

<a id="sym-1798306"></a>

## Eigen::SparseVector::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 397 · function

```
void Eigen::SparseVector::check_template_parameters()
```

AST · строки 397–401

```
399 Вызывает EIGEN_STATIC_ASSERT(NumTraits<StorageIndex>::IsSigned,THE_INDEX_TYPE_MUST_BE_A_SIGNED_TYPE)
400 Вызывает EIGEN_STATIC_ASSERT((_Options&(ColMajor|RowMajor))==Options,INVALID_MATRIX_TEMPLATE_PARAMETERS)
```

<a id="sym-1798307"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 423 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 423–423

```
423 Инициализирует — : Base()
423 Пустое тело функции.
```

<a id="sym-1798308"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 425 · function

```
Eigen::internal::evaluator::evaluator(const SparseVectorType & mat)
```

AST · строки 425–428

```
425 Инициализирует — : m_matrix(&mat)
427 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1798309"></a>

## Eigen::internal::evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 430 · function

```
Index Eigen::internal::evaluator::nonZerosEstimate() const
```

Возвращает результат m_matrix->nonZeros без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–432

```
431 Возвращает m_matrix->nonZeros()
```

<a id="sym-1798310"></a>

## Eigen::internal::evaluator::operator SparseVectorType&

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 434 · function

```
Eigen::internal::evaluator::operator SparseVectorType&()
```

Возвращает результат m_matrix->const_cast_derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 434–434

```
434 Возвращает m_matrix->const_cast_derived()
```

<a id="sym-1798311"></a>

## Eigen::internal::evaluator::operator const SparseVectorType&

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 435 · function

```
Eigen::internal::evaluator::operator const SparseVectorType&() const
```

Границы Ctags · строки 435–435

```
435 Возвращает *m_matrix
```

<a id="sym-1798312"></a>

## Eigen::internal::sparse_vector_assign_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 442 · function

```
void Eigen::internal::sparse_vector_assign_selector::run(Dest & dst,const Src & src)
```

AST · строки 442–448

```
443 Вызывает eigen_internal_assert(src.innerSize()==src.size())
444 Операция — typedef internal::evaluator<Src> SrcEvaluatorType;
445 Объявляет — SrcEvaluatorType srcEval(src);
446 Цикл — for(typename SrcEvaluatorType::InnerIterator it(srcEval, 0); it; ++it)
447   Записывает в dst.insert(it.index()) значение it.value()
```

<a id="sym-1798313"></a>

## Eigen::internal::sparse_vector_assign_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 453 · function

```
void Eigen::internal::sparse_vector_assign_selector::run(Dest & dst,const Src & src)
```

AST · строки 453–463

```
454 Вызывает eigen_internal_assert(src.outerSize()==src.size())
455 Операция — typedef internal::evaluator<Src> SrcEvaluatorType;
456 Объявляет — SrcEvaluatorType srcEval(src);
457 Цикл — for(Index i=0; i<src.size(); ++i)
459   Объявляет — typename SrcEvaluatorType::InnerIterator it(srcEval, i);
460   Если (it)
461     Записывает в dst.insert(i) значение it.value()
```

<a id="sym-1798314"></a>

## Eigen::internal::sparse_vector_assign_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseVector.h, строка 468 · function

```
void Eigen::internal::sparse_vector_assign_selector::run(Dest & dst,const Src & src)
```

AST · строки 468–471

```
469 Если (src.outerSize()==1)
469   Вызывает sparse_vector_assign_selector<Dest,Src,SVA_Inner>::run(dst, src)
470 Иначе
470   Вызывает sparse_vector_assign_selector<Dest,Src,SVA_Outer>::run(dst, src)
```

<a id="sym-1798315"></a>

## Eigen::SparseView::SparseView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 54 · function

```
Eigen::SparseView::SparseView(const MatrixType & mat,const Scalar & reference=Scalar (0),const RealScalar & epsilon=NumTraits<Scalar>::dummy_precision ())
```

AST · строки 54–56

```
56 Инициализирует — : m_matrix(mat), m_reference(reference), m_epsilon(epsilon)
56 Пустое тело функции.
```

<a id="sym-1798316"></a>

## Eigen::SparseView::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 58 · function

```
Index Eigen::SparseView::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает m_matrix.rows()
```

<a id="sym-1798317"></a>

## Eigen::SparseView::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 59 · function

```
Index Eigen::SparseView::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает m_matrix.cols()
```

<a id="sym-1798318"></a>

## Eigen::SparseView::innerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 61 · function

```
Index Eigen::SparseView::innerSize() const
```

Возвращает результат m_matrix.innerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает m_matrix.innerSize()
```

<a id="sym-1798319"></a>

## Eigen::SparseView::outerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 62 · function

```
Index Eigen::SparseView::outerSize() const
```

Возвращает результат m_matrix.outerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает m_matrix.outerSize()
```

<a id="sym-1798320"></a>

## Eigen::SparseView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 66 · function

```
const typename internal::remove_all<MatrixTypeNested>::type & Eigen::SparseView::nestedExpression() const
```

AST · строки 66–66

```
66 Возвращает m_matrix
```

<a id="sym-1798321"></a>

## Eigen::SparseView::reference

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 68 · function

```
Scalar Eigen::SparseView::reference() const
```

AST · строки 68–68

```
68 Возвращает m_reference
```

<a id="sym-1798322"></a>

## Eigen::SparseView::epsilon

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 69 · function

```
RealScalar Eigen::SparseView::epsilon() const
```

AST · строки 69–69

```
69 Возвращает m_epsilon
```

<a id="sym-1798323"></a>

## Eigen::internal::unary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 97 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::InnerIterator(const unary_evaluator & sve,Index outer)
```

Передаёт управление incrementToNonZero без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 97–101

```
100 Вызывает incrementToNonZero()
```

<a id="sym-1798324"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 103 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::unary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 103–108

```
105 Вызывает EvalIterator::operator++()
106 Вызывает incrementToNonZero()
107 Возвращает *this
```

<a id="sym-1798325"></a>

## Eigen::internal::unary_evaluator::InnerIterator::incrementToNonZero

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 116 · function

```
void Eigen::internal::unary_evaluator::InnerIterator::incrementToNonZero()
```

AST · строки 116–122

```
118 Цикл с условием — while((bool(*this)) && internal::isMuchSmallerThan(value(), m_view.reference(), m_view.epsilon()))
120   Вызывает EvalIterator::operator++()
```

<a id="sym-1798326"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 130 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 130–130

```
130 Инициализирует — : m_argImpl(xpr.nestedExpression()), m_view(xpr)
130 Пустое тело функции.
```

<a id="sym-1798327"></a>

## Eigen::internal::unary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 153 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::InnerIterator(const unary_evaluator & sve,Index outer)
```

Передаёт управление incrementToNonZero без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 153–157

```
156 Вызывает incrementToNonZero()
```

<a id="sym-1798328"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 159 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::unary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 159–164

```
161 Операция — m_inner++
162 Вызывает incrementToNonZero()
163 Возвращает *this
```

<a id="sym-1798329"></a>

## Eigen::internal::unary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 166 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::unary_evaluator::InnerIterator::value() const
```

AST · строки 166–170

```
168 Возвращает (IsRowMajor) ? m_sve.m_argImpl.coeff(m_outer, m_inner) : m_sve.m_argImpl.coeff(m_inner, m_outer)
```

<a id="sym-1798330"></a>

## Eigen::internal::unary_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 172 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::unary_evaluator::InnerIterator::index() const
```

AST · строки 172–172

```
172 Возвращает m_inner
```

<a id="sym-1798331"></a>

## Eigen::internal::unary_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 173 · function

```
Index Eigen::internal::unary_evaluator::InnerIterator::row() const
```

AST · строки 173–173

```
173 Возвращает IsRowMajor ? m_outer : index()
```

<a id="sym-1798332"></a>

## Eigen::internal::unary_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 174 · function

```
Index Eigen::internal::unary_evaluator::InnerIterator::col() const
```

AST · строки 174–174

```
174 Возвращает IsRowMajor ? index() : m_outer
```

<a id="sym-1798333"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 176 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::operator bool() const
```

Границы Ctags · строки 176–176

```
176 Возвращает m_inner < m_end && m_inner>=0
```

<a id="sym-1798334"></a>

## Eigen::internal::unary_evaluator::InnerIterator::incrementToNonZero

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 185 · function

```
void Eigen::internal::unary_evaluator::InnerIterator::incrementToNonZero()
```

AST · строки 185–191

```
187 Цикл с условием — while((bool(*this)) && internal::isMuchSmallerThan(value(), m_sve.m_view.reference(), m_sve.m_view.epsilon()))
189   Операция — m_inner++
```

<a id="sym-1798335"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 199 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 199–199

```
199 Инициализирует — : m_argImpl(xpr.nestedExpression()), m_view(xpr)
199 Пустое тело функции.
```

<a id="sym-1798336"></a>

## Eigen::MatrixBase::sparseView

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 226 · function

```
const SparseView<Derived> Eigen::MatrixBase::sparseView(const Scalar & reference,const typename NumTraits<Scalar>::Real & epsilon) const
```

AST · строки 226–230

```
229 Возвращает SparseView<Derived>(derived(), reference, epsilon)
```

<a id="sym-1798337"></a>

## Eigen::SparseMatrixBase::pruned

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseView.h, строка 246 · function

```
const SparseView<Derived> Eigen::SparseMatrixBase::pruned(const Scalar & reference,const RealScalar & epsilon) const
```

AST · строки 246–250

```
249 Возвращает SparseView<Derived>(derived(), reference, epsilon)
```

<a id="sym-1798338"></a>

## Eigen::internal::sparse_solve_triangular_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 33 · function

```
void Eigen::internal::sparse_solve_triangular_selector::run(const Lhs & lhs,Rhs & other)
```

AST · строки 33–60

```
35 Объявляет — LhsEval lhsEval(lhs);
36 Цикл — for(Index col=0 ; col<other.cols() ; ++col)
38   Цикл — for(Index i=0; i<lhs.rows(); ++i)
40     Объявляет — Scalar tmp = other.coeff(i,col);
41     Объявляет — Scalar lastVal(0);
42     Объявляет — Index lastIndex = 0;
43     Цикл — for(LhsIterator it(lhsEval, i); it; ++it)
45       Записывает в lastVal значение it.value()
46       Записывает в lastIndex значение it.index()
47       Если (lastIndex==i)
48         Выходит из ближайшего цикла или switch — break;
49       Обновляет tmp операцией -= с lastVal * other.coeff(lastIndex,col)
51     Если (Mode & UnitDiag)
52       Записывает в other.coeffRef(i,col) значение tmp
53     Иначе
55       Вызывает eigen_assert(lastIndex==i)
56       Записывает в other.coeffRef(i,col) значение tmp/lastVal
```

<a id="sym-1798339"></a>

## Eigen::internal::sparse_solve_triangular_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 70 · function

```
void Eigen::internal::sparse_solve_triangular_selector::run(const Lhs & lhs,Rhs & other)
```

AST · строки 70–99

```
72 Объявляет — LhsEval lhsEval(lhs);
73 Цикл — for(Index col=0 ; col<other.cols() ; ++col)
75   Цикл — for(Index i=lhs.rows()-1 ; i>=0 ; --i)
77     Объявляет — Scalar tmp = other.coeff(i,col);
78     Объявляет — Scalar l_ii(0);
79     Объявляет — LhsIterator it(lhsEval, i);
80     Цикл с условием — while(it && it.index()<i)
81       Операция — ++it
82     Если (!(Mode & UnitDiag))
84       Вызывает eigen_assert(it && it.index()==i)
85       Записывает в l_ii значение it.value()
86       Операция — ++it
88     Иначе
88       Если (it && it.index() == i)
89         Операция — ++it
90     Цикл — for(; it; ++it)
92       Обновляет tmp операцией -= с it.value() * other.coeff(it.index(),col)
95     Если (Mode & UnitDiag)
95       Записывает в other.coeffRef(i,col) значение tmp
96     Иначе
96       Записывает в other.coeffRef(i,col) значение tmp/l_ii
```

<a id="sym-1798340"></a>

## Eigen::internal::sparse_solve_triangular_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 109 · function

```
void Eigen::internal::sparse_solve_triangular_selector::run(const Lhs & lhs,Rhs & other)
```

AST · строки 109–134

```
111 Объявляет — LhsEval lhsEval(lhs);
112 Цикл — for(Index col=0 ; col<other.cols() ; ++col)
114   Цикл — for(Index i=0; i<lhs.cols(); ++i)
116     Объявляет — Scalar& tmp = other.coeffRef(i,col);
117     Если (tmp!=Scalar(0))
119       Объявляет — LhsIterator it(lhsEval, i);
120       Цикл с условием — while(it && it.index()<i)
121         Операция — ++it
122       Если (!(Mode & UnitDiag))
124         Вызывает eigen_assert(it && it.index()==i)
125         Обновляет tmp операцией /= с it.value()
127       Если (it && it.index()==i)
128         Операция — ++it
129       Цикл — for(; it; ++it)
130         Обновляет other.coeffRef(it.index(), col) операцией -= с tmp * it.value()
```

<a id="sym-1798341"></a>

## Eigen::internal::sparse_solve_triangular_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 144 · function

```
void Eigen::internal::sparse_solve_triangular_selector::run(const Lhs & lhs,Rhs & other)
```

AST · строки 144–169

```
146 Объявляет — LhsEval lhsEval(lhs);
147 Цикл — for(Index col=0 ; col<other.cols() ; ++col)
149   Цикл — for(Index i=lhs.cols()-1; i>=0; --i)
151     Объявляет — Scalar& tmp = other.coeffRef(i,col);
152     Если (tmp!=Scalar(0))
154       Если (!(Mode & UnitDiag))
157         Объявляет — LhsIterator it(lhsEval, i);
158         Цикл с условием — while(it && it.index()!=i)
159           Операция — ++it
160         Вызывает eigen_assert(it && it.index()==i)
161         Обновляет other.coeffRef(i,col) операцией /= с it.value()
163       Объявляет — LhsIterator it(lhsEval, i);
164       Цикл — for(; it && it.index()<i; ++it)
165         Обновляет other.coeffRef(it.index(), col) операцией -= с tmp * it.value()
```

<a id="sym-1798342"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 178 · function

```
void Eigen::TriangularViewImpl::solveInPlace(MatrixBase<OtherDerived> & other) const
```

AST · строки 178–193

```
180 Вызывает eigen_assert(derived().cols() == derived().rows() && derived().cols() == other.rows())
181 Вызывает eigen_assert((!(Mode & ZeroDiag)) && bool(Mode & (Upper|Lower)))
183 Операция — enum { copy = internal::traits<OtherDerived>::Flags & RowMajorBit }
185 Операция — typedef typename internal::conditional<copy, typename internal::plain_matrix_type_column_major<OtherDerived>::type, OtherDerived&>::type OtherCopy;
187 Объявляет — OtherCopy otherCopy(other.derived());
189 Вызывает internal::sparse_solve_triangular_selector<ExpressionType, typename internal::remove_reference<OtherCopy>::type, Mode>::run(derived().nestedExpression(), otherCopy)
191 Если (copy)
192   Записывает в other значение otherCopy
```

<a id="sym-1798343"></a>

## Eigen::internal::sparse_solve_triangular_sparse_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 216 · function

```
void Eigen::internal::sparse_solve_triangular_sparse_selector::run(const Lhs & lhs,Rhs & other)
```

AST · строки 216–287

```
218 Объявляет — const bool IsLower = (UpLo==Lower);
219 Объявляет — AmbiVector<Scalar,StorageIndex> tempVector(other.rows()*2);
220 Вызывает tempVector.setBounds(0,other.rows())
222 Объявляет — Rhs res(other.rows(), other.cols());
223 Вызывает res.reserve(other.nonZeros())
225 Цикл — for(Index col=0 ; col<other.cols() ; ++col)
228   Вызывает tempVector.init(.99/*float(other.col(col).nonZeros())/float(other.rows())*/)
229   Вызывает tempVector.setZero()
230   Вызывает tempVector.restart()
231   Цикл — for (typename Rhs::InnerIterator rhsIt(other, col); rhsIt; ++rhsIt)
233     Записывает в tempVector.coeffRef(rhsIt.index()) значение rhsIt.value()
236   Цикл — for(Index i=IsLower?0:lhs.cols()-1; IsLower?i<lhs.cols():i>=0; i+=IsLower?1:-1)
240     Вызывает tempVector.restart()
241     Объявляет — Scalar& ci = tempVector.coeffRef(i);
242     Если (ci!=Scalar(0))
245       Объявляет — typename Lhs::InnerIterator it(lhs, i);
246       Если (!(Mode & UnitDiag))
248         Если (IsLower)
250           Вызывает eigen_assert(it.index()==i)
251           Обновляет ci операцией /= с it.value()
253         Иначе
254           Обновляет ci операцией /= с lhs.coeff(i,i)
256       Вызывает tempVector.restart()
257       Если (IsLower)
259         Если (it.index()==i)
260           Операция — ++it
261         Цикл — for(; it; ++it)
262           Обновляет tempVector.coeffRef(it.index()) операцией -= с ci * it.value()
264       Иначе
266         Цикл — for(; it && it.index()<i; ++it)
267           Обновляет tempVector.coeffRef(it.index()) операцией -= с ci * it.value()
273   Объявляет — Index count = 0;
275   Цикл — for (typename AmbiVector<Scalar,StorageIndex>::Iterator it(tempVector/*,1e-12*/); it; ++it)
277     Операция — ++ count
281     Записывает в res.insert(it.index(), col) значение it.value()
285 Вызывает res.finalize()
286 Записывает в other значение res.markAsRValue()
```

<a id="sym-1798344"></a>

## Eigen::TriangularViewImpl::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseCore/TriangularSolver.h, строка 295 · function

```
void Eigen::TriangularViewImpl::solveInPlace(SparseMatrixBase<OtherDerived> & other) const
```

AST · строки 295–310

```
297 Вызывает eigen_assert(derived().cols() == derived().rows() && derived().cols() == other.rows())
298 Вызывает eigen_assert( (!(Mode & ZeroDiag)) && bool(Mode & (Upper|Lower)))
306 Вызывает internal::sparse_solve_triangular_sparse_selector<ExpressionType, OtherDerived, Mode>::run(derived().nestedExpression(), other.derived())
```

<a id="sym-1798345"></a>

## Eigen::SparseLUTransposeView::SparseLUTransposeView

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 38 · function

```
Eigen::SparseLUTransposeView::SparseLUTransposeView()
```

AST · строки 38–38

```
38 Инициализирует — : m_sparseLU(NULL)
38 Пустое тело функции.
```

<a id="sym-1798346"></a>

## Eigen::SparseLUTransposeView::SparseLUTransposeView

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 39 · function

```
Eigen::SparseLUTransposeView::SparseLUTransposeView(const SparseLUTransposeView & view)
```

Выполняет присваивание this->m_sparseLU из view.m_sparseLU. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–41

```
40 Записывает в this->m_sparseLU значение view.m_sparseLU
```

<a id="sym-1798347"></a>

## Eigen::SparseLUTransposeView::setIsInitialized

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 42 · function

```
void Eigen::SparseLUTransposeView::setIsInitialized(const bool isInitialized)
```

Выполняет присваивание this->m_isInitialized из isInitialized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в this->m_isInitialized значение isInitialized
```

<a id="sym-1798348"></a>

## Eigen::SparseLUTransposeView::setSparseLU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 43 · function

```
void Eigen::SparseLUTransposeView::setSparseLU(SparseLUType * sparseLU)
```

Выполняет присваивание m_sparseLU из sparseLU. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в m_sparseLU значение sparseLU
```

<a id="sym-1798349"></a>

## Eigen::SparseLUTransposeView::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 46 · function

```
bool Eigen::SparseLUTransposeView::_solve_impl(const MatrixBase<Rhs> & B,MatrixBase<Dest> & X_base) const
```

AST · строки 46–68

```
48 Операция — Dest& X(X_base.derived())
49 Вызывает eigen_assert(m_sparseLU->info() == Success && "The matrix should be factorized first")
50 Вызывает EIGEN_STATIC_ASSERT((Dest::Flags&RowMajorBit)==0, THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
55 Цикл — for(Index j = 0; j < B.cols(); ++j)
56   Записывает в X.col(j) значение m_sparseLU->colsPermutation() * B.const_cast_derived().col(j)
59 Вызывает m_sparseLU->matrixU().template solveTransposedInPlace<Conjugate>(X)
62 Вызывает m_sparseLU->matrixL().template solveTransposedInPlace<Conjugate>(X)
65 Цикл — for (Index j = 0; j < B.cols(); ++j)
66   Записывает в X.col(j) значение m_sparseLU->rowsPermutation().transpose() * X.col(j)
67 Возвращает true
```

<a id="sym-1798350"></a>

## Eigen::SparseLUTransposeView::rows

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 69 · function

```
Index Eigen::SparseLUTransposeView::rows() const
```

Возвращает результат m_sparseLU->rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает m_sparseLU->rows()
```

<a id="sym-1798351"></a>

## Eigen::SparseLUTransposeView::cols

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 70 · function

```
Index Eigen::SparseLUTransposeView::cols() const
```

Возвращает результат m_sparseLU->cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает m_sparseLU->cols()
```

<a id="sym-1798352"></a>

## Eigen::SparseLUTransposeView::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 74 · prototype

```
SparseLUTransposeView & Eigen::SparseLUTransposeView::operator =(const SparseLUTransposeView &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798353"></a>

## Eigen::SparseLU::SparseLU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 158 · function

```
Eigen::SparseLU::SparseLU()
```

AST · строки 158–161

```
158 Инициализирует — :m_lastError(""),m_Ustore(0,0,0,0,0,0),m_symmetricmode(false),m_diagpivotthresh(1.0),m_detPermR(1)
160 Вызывает initperfvalues()
```

<a id="sym-1798354"></a>

## Eigen::SparseLU::SparseLU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 162 · function

```
Eigen::SparseLU::SparseLU(const MatrixType & matrix)
```

AST · строки 162–167

```
163 Инициализирует — : m_lastError(""),m_Ustore(0,0,0,0,0,0),m_symmetricmode(false),m_diagpivotthresh(1.0),m_detPermR(1)
165 Вызывает initperfvalues()
166 Вызывает compute(matrix)
```

<a id="sym-1798355"></a>

## Eigen::SparseLU::~SparseLU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 169 · function

```
Eigen::SparseLU::~SparseLU()
```

AST · строки 169–172

```
170 Пустое тело функции.
```

<a id="sym-1798356"></a>

## Eigen::SparseLU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 174 · prototype

```
void Eigen::SparseLU::analyzePattern(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798382)

<a id="sym-1798357"></a>

## Eigen::SparseLU::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 175 · prototype

```
void Eigen::SparseLU::factorize(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798383)

<a id="sym-1798358"></a>

## Eigen::SparseLU::simplicialfactorize

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 176 · prototype

```
void Eigen::SparseLU::simplicialfactorize(const MatrixType & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798359"></a>

## Eigen::SparseLU::compute

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 182 · function

```
void Eigen::SparseLU::compute(const MatrixType & matrix)
```

AST · строки 182–188

```
185 Вызывает analyzePattern(matrix)
187 Вызывает factorize(matrix)
```

<a id="sym-1798360"></a>

## Eigen::SparseLU::transpose

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 200 · function

```
const SparseLUTransposeView<false,SparseLU<_MatrixType,_OrderingType>> Eigen::SparseLU::transpose()
```

AST · строки 200–206

```
202 Объявляет — SparseLUTransposeView<false, SparseLU<_MatrixType,_OrderingType> > transposeView;
203 Вызывает transposeView.setSparseLU(this)
204 Вызывает transposeView.setIsInitialized(this->m_isInitialized)
205 Возвращает transposeView
```

<a id="sym-1798361"></a>

## Eigen::SparseLU::adjoint

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 221 · function

```
const SparseLUTransposeView<true,SparseLU<_MatrixType,_OrderingType>> Eigen::SparseLU::adjoint()
```

AST · строки 221–227

```
223 Объявляет — SparseLUTransposeView<true, SparseLU<_MatrixType,_OrderingType> > adjointView;
224 Вызывает adjointView.setSparseLU(this)
225 Вызывает adjointView.setIsInitialized(this->m_isInitialized)
226 Возвращает adjointView
```

<a id="sym-1798362"></a>

## Eigen::SparseLU::rows

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 229 · function

```
Index Eigen::SparseLU::rows() const
```

Возвращает результат m_mat.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает m_mat.rows()
```

<a id="sym-1798363"></a>

## Eigen::SparseLU::cols

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 230 · function

```
Index Eigen::SparseLU::cols() const
```

Возвращает результат m_mat.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает m_mat.cols()
```

<a id="sym-1798364"></a>

## Eigen::SparseLU::isSymmetric

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 232 · function

```
void Eigen::SparseLU::isSymmetric(bool sym)
```

Выполняет присваивание m_symmetricmode из sym. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в m_symmetricmode значение sym
```

<a id="sym-1798365"></a>

## Eigen::SparseLU::matrixL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 243 · function

```
SparseLUMatrixLReturnType<SCMatrix> Eigen::SparseLU::matrixL() const
```

AST · строки 243–246

```
245 Возвращает SparseLUMatrixLReturnType<SCMatrix>(m_Lstore)
```

<a id="sym-1798366"></a>

## Eigen::SparseLU::matrixU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 253 · function

```
SparseLUMatrixUReturnType<SCMatrix,MappedSparseMatrix<Scalar,ColMajor,StorageIndex>> Eigen::SparseLU::matrixU() const
```

AST · строки 253–256

```
255 Возвращает SparseLUMatrixUReturnType<SCMatrix, MappedSparseMatrix<Scalar,ColMajor,StorageIndex> >(m_Lstore, m_Ustore)
```

<a id="sym-1798367"></a>

## Eigen::SparseLU::rowsPermutation

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 262 · function

```
const PermutationType & Eigen::SparseLU::rowsPermutation() const
```

Границы Ctags · строки 262–265

```
264 Возвращает m_perm_r
```

<a id="sym-1798368"></a>

## Eigen::SparseLU::colsPermutation

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 270 · function

```
const PermutationType & Eigen::SparseLU::colsPermutation() const
```

Границы Ctags · строки 270–273

```
272 Возвращает m_perm_c
```

<a id="sym-1798369"></a>

## Eigen::SparseLU::setPivotThreshold

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 275 · function

```
void Eigen::SparseLU::setPivotThreshold(const RealScalar & thresh)
```

Выполняет присваивание m_diagpivotthresh из thresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–278

```
277 Записывает в m_diagpivotthresh значение thresh
```

<a id="sym-1798370"></a>

## Eigen::SparseLU::solve

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 288 · prototype

```
const Solve<SparseLU,Rhs> Eigen::SparseLU::solve(const MatrixBase<Rhs> & B) const
```

Комментарий исходника

```
\returns the solution X of \f$ A X = B \f$ using the current decomposition of A.

\warning the destination matrix X in X = this->solve(B) must be colmun-major.

\sa compute()
```

<a id="sym-1798371"></a>

## Eigen::SparseLU::info

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 299 · function

```
ComputationInfo Eigen::SparseLU::info() const
```

AST · строки 299–303

```
301 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
302 Возвращает m_info
```

<a id="sym-1798372"></a>

## Eigen::SparseLU::lastErrorMessage

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 308 · function

```
std::string Eigen::SparseLU::lastErrorMessage() const
```

AST · строки 308–311

```
310 Возвращает m_lastError
```

<a id="sym-1798373"></a>

## Eigen::SparseLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 314 · function

```
bool Eigen::SparseLU::_solve_impl(const MatrixBase<Rhs> & B,MatrixBase<Dest> & X_base) const
```

AST · строки 314–338

```
316 Операция — Dest& X(X_base.derived())
317 Вызывает eigen_assert(m_factorizationIsOk && "The matrix should be factorized first")
318 Вызывает EIGEN_STATIC_ASSERT((Dest::Flags&RowMajorBit)==0, THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
323 Вызывает X.resize(B.rows(),B.cols())
326 Цикл — for(Index j = 0; j < B.cols(); ++j)
327   Записывает в X.col(j) значение rowsPermutation() * B.const_cast_derived().col(j)
330 Вызывает this->matrixL().solveInPlace(X)
331 Вызывает this->matrixU().solveInPlace(X)
334 Цикл — for (Index j = 0; j < B.cols(); ++j)
335   Записывает в X.col(j) значение colsPermutation().inverse() * X.col(j)
337 Возвращает true
```

<a id="sym-1798374"></a>

## Eigen::SparseLU::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 350 · function

```
Scalar Eigen::SparseLU::absDeterminant()
```

AST · строки 350–370

```
352 Объявляет — using std::abs;
353 Вызывает eigen_assert(m_factorizationIsOk && "The matrix should be factorized first.")
355 Объявляет — Scalar det = Scalar(1.);
358 Цикл — for (Index j = 0; j < this->cols(); ++j)
360   Цикл — for (typename SCMatrix::InnerIterator it(m_Lstore, j); it; ++it)
362     Если (it.index() == j)
364       Обновляет det операцией *= с abs(it.value())
365       Выходит из ближайшего цикла или switch — break;
369 Возвращает det
```

<a id="sym-1798375"></a>

## Eigen::SparseLU::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 380 · function

```
Scalar Eigen::SparseLU::logAbsDeterminant() const
```

AST · строки 380–400

```
382 Объявляет — using std::log;
383 Объявляет — using std::abs;
385 Вызывает eigen_assert(m_factorizationIsOk && "The matrix should be factorized first.")
386 Объявляет — Scalar det = Scalar(0.);
387 Цикл — for (Index j = 0; j < this->cols(); ++j)
389   Цикл — for (typename SCMatrix::InnerIterator it(m_Lstore, j); it; ++it)
391     Если (it.row() < j)
391       Переходит к следующей итерации — continue;
392     Если (it.row() == j)
394       Обновляет det операцией += с log(abs(it.value()))
395       Выходит из ближайшего цикла или switch — break;
399 Возвращает det
```

<a id="sym-1798376"></a>

## Eigen::SparseLU::signDeterminant

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 406 · function

```
Scalar Eigen::SparseLU::signDeterminant()
```

AST · строки 406–428

```
408 Вызывает eigen_assert(m_factorizationIsOk && "The matrix should be factorized first.")
410 Объявляет — Index det = 1;
413 Цикл — for (Index j = 0; j < this->cols(); ++j)
415   Цикл — for (typename SCMatrix::InnerIterator it(m_Lstore, j); it; ++it)
417     Если (it.index() == j)
419       Если (it.value()<0)
420         Записывает в det значение -det
421       Иначе
421         Если (it.value()==0)
422           Возвращает 0
423       Выходит из ближайшего цикла или switch — break;
427 Возвращает det * m_detPermR * m_detPermC
```

<a id="sym-1798377"></a>

## Eigen::SparseLU::determinant

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 434 · function

```
Scalar Eigen::SparseLU::determinant()
```

AST · строки 434–453

```
436 Вызывает eigen_assert(m_factorizationIsOk && "The matrix should be factorized first.")
438 Объявляет — Scalar det = Scalar(1.);
441 Цикл — for (Index j = 0; j < this->cols(); ++j)
443   Цикл — for (typename SCMatrix::InnerIterator it(m_Lstore, j); it; ++it)
445     Если (it.index() == j)
447       Обновляет det операцией *= с it.value()
448       Выходит из ближайшего цикла или switch — break;
452 Возвращает (m_detPermR * m_detPermC) > 0 ? det : -det
```

<a id="sym-1798378"></a>

## Eigen::SparseLU::nnzL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 455 · function

```
Index Eigen::SparseLU::nnzL() const
```

AST · строки 455–455

```
455 Возвращает m_nnzL
```

<a id="sym-1798379"></a>

## Eigen::SparseLU::nnzU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 456 · function

```
Index Eigen::SparseLU::nnzU() const
```

AST · строки 456–456

```
456 Возвращает m_nnzU
```

<a id="sym-1798380"></a>

## Eigen::SparseLU::initperfvalues

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 460 · function

```
void Eigen::SparseLU::initperfvalues()
```

AST · строки 460–468

```
462 Записывает в m_perfv.panel_size значение 16
463 Записывает в m_perfv.relax значение 1
464 Записывает в m_perfv.maxsuper значение 128
465 Записывает в m_perfv.rowblk значение 16
466 Записывает в m_perfv.colblk значение 8
467 Записывает в m_perfv.fillfactor значение 20
```

<a id="sym-1798381"></a>

## Eigen::SparseLU::SparseLU

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 493 · prototype

```
Eigen::SparseLU::SparseLU(const SparseLU &)
```

Комментарий исходника

```
Disable copy constructor
```

<a id="sym-1798382"></a>

## Eigen::SparseLU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 510 · function

```
void Eigen::SparseLU::analyzePattern(const MatrixType & mat)
```

AST · строки 510–571

```
516 Записывает в m_mat значение mat
519 Объявляет — OrderingType ord;
520 Вызывает ord(m_mat,m_perm_c)
523 Если (m_perm_c.size())
525   Вызывает m_mat.uncompress()
527   Вызывает ei_declare_aligned_stack_constructed_variable(StorageIndex,outerIndexPtr,mat.cols()+1,mat.isCompressed()?const_cast<StorageIndex*>(mat.outerIndexPtr()):0)
530   Если (!mat.isCompressed())
531     Записывает в IndexVector::Map(outerIndexPtr, mat.cols()+1) значение IndexVector::Map(m_mat.outerIndexPtr(),mat.cols()+1)
534   Цикл — for (Index i = 0; i < mat.cols(); i++)
536     Записывает в m_mat.outerIndexPtr()[m_perm_c.indices()(i)] значение outerIndexPtr[i]
537     Записывает в m_mat.innerNonZeroPtr()[m_perm_c.indices()(i)] значение outerIndexPtr[i+1] - outerIndexPtr[i]
542 Объявляет — IndexVector firstRowElt;
543 Вызывает internal::coletree(m_mat, m_etree,firstRowElt)
546 Если (!m_symmetricmode)
547   Объявляет — IndexVector post, iwork;
549   Вызывает internal::treePostorder(StorageIndex(m_mat.cols()), m_etree, post)
553   Объявляет — Index m = m_mat.cols();
554   Вызывает iwork.resize(m+1)
555   Цикл — for (Index i = 0; i < m; ++i)
555     Записывает в iwork(post(i)) значение post(m_etree(i))
556   Записывает в m_etree значение iwork
559   Объявляет — PermutationType post_perm(m);
560   Цикл — for (Index i = 0; i < m; i++)
561     Записывает в post_perm.indices()(i) значение post(i)
564   Если (m_perm_c.size())
565     Записывает в m_perm_c значение post_perm * m_perm_c
570 Записывает в m_analysisIsOk значение true
```

<a id="sym-1798383"></a>

## Eigen::SparseLU::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 595 · function

```
void Eigen::SparseLU::factorize(const MatrixType & matrix)
```

AST · строки 595–796

```
597 Объявляет — using internal::emptyIdxLU;
598 Вызывает eigen_assert(m_analysisIsOk && "analyzePattern() should be called first")
599 Вызывает eigen_assert((matrix.rows() == matrix.cols()) && "Only for squared matrices")
601 Записывает в m_isInitialized значение true
605 Записывает в m_mat значение matrix
606 Если (m_perm_c.size())
608   Вызывает m_mat.uncompress()
610   Объявляет — const StorageIndex * outerIndexPtr;
611   Если (matrix.isCompressed())
611     Записывает в outerIndexPtr значение matrix.outerIndexPtr()
612   Иначе
614     Объявляет — StorageIndex* outerIndexPtr_t = new StorageIndex[matrix.cols()+1];
615     Цикл — for(Index i = 0; i <= matrix.cols(); i++)
615       Записывает в outerIndexPtr_t[i] значение m_mat.outerIndexPtr()[i]
616     Записывает в outerIndexPtr значение outerIndexPtr_t
618   Цикл — for (Index i = 0; i < matrix.cols(); i++)
620     Записывает в m_mat.outerIndexPtr()[m_perm_c.indices()(i)] значение outerIndexPtr[i]
621     Записывает в m_mat.innerNonZeroPtr()[m_perm_c.indices()(i)] значение outerIndexPtr[i+1] - outerIndexPtr[i]
623   Если (!matrix.isCompressed())
623     Операция — delete[] outerIndexPtr
625 Иначе
627   Вызывает m_perm_c.resize(matrix.cols())
628   Цикл — for(StorageIndex i = 0; i < matrix.cols(); ++i)
628     Записывает в m_perm_c.indices()(i) значение i
631 Объявляет — Index m = m_mat.rows();
632 Объявляет — Index n = m_mat.cols();
633 Объявляет — Index nnz = m_mat.nonZeros();
634 Объявляет — Index maxpanel = m_perfv.panel_size * m;
636 Объявляет — Index lwork = 0;
637 Объявляет — Index info = Base::memInit(m, n, nnz, lwork, m_perfv.fillfactor, m_perfv.panel_size, m_glu);
638 Если (info)
640   Записывает в m_lastError значение "UNABLE TO ALLOCATE WORKING MEMORY\n\n"
641   Записывает в m_factorizationIsOk значение false
642   Завершает вызов без значения
646 Объявляет — IndexVector segrep(m);
646 Вызывает segrep.setZero()
647 Объявляет — IndexVector parent(m);
647 Вызывает parent.setZero()
648 Объявляет — IndexVector xplore(m);
648 Вызывает xplore.setZero()
649 Объявляет — IndexVector repfnz(maxpanel);
650 Объявляет — IndexVector panel_lsub(maxpanel);
651 Объявляет — IndexVector xprune(n);
651 Вызывает xprune.setZero()
652 Объявляет — IndexVector marker(m*internal::LUNoMarker);
652 Вызывает marker.setZero()
654 Вызывает repfnz.setConstant(-1)
655 Вызывает panel_lsub.setConstant(-1)
658 Объявляет — ScalarVector dense;
659 Вызывает dense.setZero(maxpanel)
660 Объявляет — ScalarVector tempv;
661 Вызывает tempv.setZero(internal::LUnumTempV(m, m_perfv.panel_size, m_perfv.maxsuper, /*m_perfv.rowblk*/m) )
664 Объявляет — PermutationType iperm_c(m_perm_c.inverse());
667 Объявляет — IndexVector relax_end(n);
668 Если ( m_symmetricmode == true )
669   Вызывает Base::heap_relax_snode(n, m_etree, m_perfv.relax, marker, relax_end)
670 Иначе
671   Вызывает Base::relax_snode(n, m_etree, m_perfv.relax, marker, relax_end)
674 Вызывает m_perm_r.resize(m)
675 Вызывает m_perm_r.indices().setConstant(-1)
676 Вызывает marker.setConstant(-1)
677 Записывает в m_detPermR значение 1
679 Записывает в m_glu.supno(0) значение emptyIdxLU
679 Вызывает m_glu.xsup.setConstant(0)
680 Записывает в m_glu.xsup(0) значение m_glu.xlsub(0) = m_glu.xusub(0) = m_glu.xlusup(0) = Index(0)
685 Объявляет — Index jcol;
686 Объявляет — Index pivrow;
687 Объявляет — Index nseg1;
688 Объявляет — Index nseg;
689 Объявляет — Index irep;
690 Объявляет — Index i, k, jj;
691 Цикл — for (jcol = 0; jcol < n; )
694   Объявляет — Index panel_size = m_perfv.panel_size;
695   Цикл — for (k = jcol + 1; k < (std::min)(jcol+panel_size, n); k++)
697     Если (relax_end(k) != emptyIdxLU)
699       Записывает в panel_size значение k - jcol
700       Выходит из ближайшего цикла или switch — break;
703   Если (k == n)
704     Записывает в panel_size значение n - jcol
707   Вызывает Base::panel_dfs(m, panel_size, jcol, m_mat, m_perm_r.indices(), nseg1, dense, panel_lsub, segrep, repfnz, xprune, marker, parent, xplore, m_glu)
710   Вызывает Base::panel_bmod(m, panel_size, jcol, nseg1, dense, tempv, segrep, repfnz, m_glu)
713   Цикл — for ( jj = jcol; jj< jcol + panel_size; jj++)
715     Записывает в k значение (jj - jcol) * m
717     Записывает в nseg значение nseg1
719     Объявляет — VectorBlock<IndexVector> panel_lsubk(panel_lsub, k, m);
720     Объявляет — VectorBlock<IndexVector> repfnz_k(repfnz, k, m);
721     Записывает в info значение Base::column_dfs(m, jj, m_perm_r.indices(), m_perfv.maxsuper, nseg, panel_lsubk, segrep, repfnz_k, xprune, marker, parent, xplore, m_glu)
722     Если ( info )
724       Записывает в m_lastError значение "UNABLE TO EXPAND MEMORY IN COLUMN_DFS() "
725       Записывает в m_info значение NumericalIssue
726       Записывает в m_factorizationIsOk значение false
727       Завершает вызов без значения
730     Объявляет — VectorBlock<ScalarVector> dense_k(dense, k, m);
731     Объявляет — VectorBlock<IndexVector> segrep_k(segrep, nseg1, m-nseg1);
732     Записывает в info значение Base::column_bmod(jj, (nseg - nseg1), dense_k, tempv, segrep_k, repfnz_k, jcol, m_glu)
733     Если ( info )
735       Записывает в m_lastError значение "UNABLE TO EXPAND MEMORY IN COLUMN_BMOD() "
736       Записывает в m_info значение NumericalIssue
737       Записывает в m_factorizationIsOk значение false
738       Завершает вызов без значения
742     Записывает в info значение Base::copy_to_ucol(jj, nseg, segrep, repfnz_k ,m_perm_r.indices(), dense_k, m_glu)
743     Если ( info )
745       Записывает в m_lastError значение "UNABLE TO EXPAND MEMORY IN COPY_TO_UCOL() "
746       Записывает в m_info значение NumericalIssue
747       Записывает в m_factorizationIsOk значение false
748       Завершает вызов без значения
752     Записывает в info значение Base::pivotL(jj, m_diagpivotthresh, m_perm_r.indices(), iperm_c.indices(), pivrow, m_glu)
753     Если ( info )
755       Записывает в m_lastError значение "THE MATRIX IS STRUCTURALLY SINGULAR ... ZERO COLUMN AT "
756       Объявляет — std::ostringstream returnInfo;
757       Операция — returnInfo << info
758       Обновляет m_lastError операцией += с returnInfo.str()
759       Записывает в m_info значение NumericalIssue
760       Записывает в m_factorizationIsOk значение false
761       Завершает вызов без значения
766     Если (pivrow != jj)
766       Записывает в m_detPermR значение -m_detPermR
769     Вызывает Base::pruneL(jj, m_perm_r.indices(), pivrow, nseg, segrep, repfnz_k, xprune, m_glu)
772     Цикл — for (i = 0; i < nseg; i++)
774       Записывает в irep значение segrep(i)
775       Записывает в repfnz_k(irep) значение emptyIdxLU
778   Обновляет jcol операцией += с panel_size
781 Записывает в m_detPermR значение m_perm_r.determinant()
782 Записывает в m_detPermC значение m_perm_c.determinant()
785 Вызывает Base::countnz(n, m_nnzL, m_nnzU, m_glu)
787 Вызывает Base::fixupL(n, m_perm_r.indices(), m_glu)
790 Вызывает m_Lstore.setInfos(m, n, m_glu.lusup, m_glu.xlusup, m_glu.lsub, m_glu.xlsub, m_glu.supno, m_glu.xsup)
792 Операция — new (&m_Ustore) MappedSparseMatrix<Scalar, ColMajor, StorageIndex> ( m, n, m_nnzU, m_glu.xusub.data(), m_glu.usub.data(), m_glu.ucol.data() )
794 Записывает в m_info значение Success
795 Записывает в m_factorizationIsOk значение true
```

<a id="sym-1798384"></a>

## Eigen::SparseLUMatrixLReturnType::SparseLUMatrixLReturnType

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 802 · function

```
Eigen::SparseLUMatrixLReturnType::SparseLUMatrixLReturnType(const MappedSupernodalType & mapL)
```

AST · строки 802–803

```
802 Инициализирует — : m_mapL(mapL)
803 Пустое тело функции.
```

<a id="sym-1798385"></a>

## Eigen::SparseLUMatrixLReturnType::rows

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 804 · function

```
Index Eigen::SparseLUMatrixLReturnType::rows() const
```

Возвращает результат m_mapL.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–804

```
804 Возвращает m_mapL.rows()
```

<a id="sym-1798386"></a>

## Eigen::SparseLUMatrixLReturnType::cols

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 805 · function

```
Index Eigen::SparseLUMatrixLReturnType::cols() const
```

Возвращает результат m_mapL.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–805

```
805 Возвращает m_mapL.cols()
```

<a id="sym-1798387"></a>

## Eigen::SparseLUMatrixLReturnType::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 807 · function

```
void Eigen::SparseLUMatrixLReturnType::solveInPlace(MatrixBase<Dest> & X) const
```

Передаёт управление m_mapL.solveInPlace с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 807–810

```
809 Вызывает m_mapL.solveInPlace(X)
```

<a id="sym-1798388"></a>

## Eigen::SparseLUMatrixLReturnType::solveTransposedInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 812 · function

```
void Eigen::SparseLUMatrixLReturnType::solveTransposedInPlace(MatrixBase<Dest> & X) const
```

AST · строки 812–815

```
814 Вызывает m_mapL.template solveTransposedInPlace<Conjugate>(X)
```

<a id="sym-1798389"></a>

## Eigen::SparseLUMatrixUReturnType::SparseLUMatrixUReturnType

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 824 · function

```
Eigen::SparseLUMatrixUReturnType::SparseLUMatrixUReturnType(const MatrixLType & mapL,const MatrixUType & mapU)
```

AST · строки 824–826

```
825 Инициализирует — : m_mapL(mapL),m_mapU(mapU)
826 Пустое тело функции.
```

<a id="sym-1798390"></a>

## Eigen::SparseLUMatrixUReturnType::rows

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 827 · function

```
Index Eigen::SparseLUMatrixUReturnType::rows() const
```

Возвращает результат m_mapL.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–827

```
827 Возвращает m_mapL.rows()
```

<a id="sym-1798391"></a>

## Eigen::SparseLUMatrixUReturnType::cols

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 828 · function

```
Index Eigen::SparseLUMatrixUReturnType::cols() const
```

Возвращает результат m_mapL.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает m_mapL.cols()
```

<a id="sym-1798392"></a>

## Eigen::SparseLUMatrixUReturnType::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 830 · function

```
void Eigen::SparseLUMatrixUReturnType::solveInPlace(MatrixBase<Dest> & X) const
```

AST · строки 830–870

```
832 Объявляет — Index nrhs = X.cols();
833 Объявляет — Index n = X.rows();
835 Цикл — for (Index k = m_mapL.nsuper(); k >= 0; k--)
837   Объявляет — Index fsupc = m_mapL.supToCol()[k];
838   Объявляет — Index lda = m_mapL.colIndexPtr()[fsupc+1] - m_mapL.colIndexPtr()[fsupc];
839   Объявляет — Index nsupc = m_mapL.supToCol()[k+1] - fsupc;
840   Объявляет — Index luptr = m_mapL.colIndexPtr()[fsupc];
842   Если (nsupc == 1)
844     Цикл — for (Index j = 0; j < nrhs; j++)
846       Обновляет X(fsupc, j) операцией /= с m_mapL.valuePtr()[luptr]
849   Иначе
852     Объявляет — Map<const Matrix<Scalar,Dynamic,Dynamic, ColMajor>, 0, OuterStride<> > A( &(m_mapL.valuePtr()[luptr]), nsupc, nsupc, OuterStride<>(lda) );
853     Объявляет — Map< Matrix<Scalar,Dynamic,Dest::ColsAtCompileTime, ColMajor>, 0, OuterStride<> > U (&(X.coeffRef(fsupc,0)), nsupc, nrhs, OuterStride<>(n) );
854     Записывает в U значение A.template triangularView<Upper>().solve(U)
857   Цикл — for (Index j = 0; j < nrhs; ++j)
859     Цикл — for (Index jcol = fsupc; jcol < fsupc + nsupc; jcol++)
861       Объявляет — typename MatrixUType::InnerIterator it(m_mapU, jcol);
862       Цикл — for ( ; it; ++it)
864         Объявляет — Index irow = it.index();
865         Обновляет X(irow, j) операцией -= с X(jcol, j) * it.value()
```

<a id="sym-1798393"></a>

## Eigen::SparseLUMatrixUReturnType::solveTransposedInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU.h, строка 872 · function

```
void Eigen::SparseLUMatrixUReturnType::solveTransposedInPlace(MatrixBase<Dest> & X) const
```

AST · строки 872–914

```
874 Объявляет — using numext::conj;
875 Объявляет — Index nrhs = X.cols();
876 Объявляет — Index n = X.rows();
878 Цикл — for (Index k = 0; k <= m_mapL.nsuper(); k++)
880   Объявляет — Index fsupc = m_mapL.supToCol()[k];
881   Объявляет — Index lda = m_mapL.colIndexPtr()[fsupc+1] - m_mapL.colIndexPtr()[fsupc];
882   Объявляет — Index nsupc = m_mapL.supToCol()[k+1] - fsupc;
883   Объявляет — Index luptr = m_mapL.colIndexPtr()[fsupc];
885   Цикл — for (Index j = 0; j < nrhs; ++j)
887     Цикл — for (Index jcol = fsupc; jcol < fsupc + nsupc; jcol++)
889       Объявляет — typename MatrixUType::InnerIterator it(m_mapU, jcol);
890       Цикл — for ( ; it; ++it)
892         Объявляет — Index irow = it.index();
893         Обновляет X(jcol, j) операцией -= с X(irow, j) * (Conjugate? conj(it.value()): it.value())
897   Если (nsupc == 1)
899     Цикл — for (Index j = 0; j < nrhs; j++)
901       Обновляет X(fsupc, j) операцией /= с (Conjugate? conj(m_mapL.valuePtr()[luptr]) : m_mapL.valuePtr()[luptr])
904   Иначе
906     Объявляет — Map<const Matrix<Scalar,Dynamic,Dynamic, ColMajor>, 0, OuterStride<> > A( &(m_mapL.valuePtr()[luptr]), nsupc, nsupc, OuterStride<>(lda) );
907     Объявляет — Map< Matrix<Scalar,Dynamic,Dest::ColsAtCompileTime, ColMajor>, 0, OuterStride<> > U (&(X(fsupc,0)), nsupc, nrhs, OuterStride<>(n) );
908     Если (Conjugate)
909       Записывает в U значение A.adjoint().template triangularView<Lower>().solve(U)
910     Иначе
911       Записывает в U значение A.transpose().template triangularView<Lower>().solve(U)
```

<a id="sym-1798394"></a>

## Eigen::internal::SparseLUImpl::expand

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 35 · prototype

```
Index Eigen::internal::SparseLUImpl::expand(VectorType & vec,Index & length,Index nbElts,Index keep_prev,Index & num_expansions)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798413)

<a id="sym-1798395"></a>

## Eigen::internal::SparseLUImpl::memInit

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 36 · prototype

```
Index Eigen::internal::SparseLUImpl::memInit(Index m,Index n,Index annz,Index lwork,Index fillratio,Index panel_size,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798414)

<a id="sym-1798396"></a>

## Eigen::internal::SparseLUImpl::memXpand

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 38 · prototype

```
Index Eigen::internal::SparseLUImpl::memXpand(VectorType & vec,Index & maxlen,Index nbElts,MemType memtype,Index & num_expansions)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798415)

<a id="sym-1798397"></a>

## Eigen::internal::SparseLUImpl::heap_relax_snode

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 39 · prototype

```
void Eigen::internal::SparseLUImpl::heap_relax_snode(const Index n,IndexVector & et,const Index relax_columns,IndexVector & descendants,IndexVector & relax_end)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798457)

<a id="sym-1798398"></a>

## Eigen::internal::SparseLUImpl::relax_snode

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 40 · prototype

```
void Eigen::internal::SparseLUImpl::relax_snode(const Index n,IndexVector & et,const Index relax_columns,IndexVector & descendants,IndexVector & relax_end)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798470)

<a id="sym-1798399"></a>

## Eigen::internal::SparseLUImpl::snode_dfs

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 41 · prototype

```
Index Eigen::internal::SparseLUImpl::snode_dfs(const Index jcol,const Index kcol,const MatrixType & mat,IndexVector & xprune,IndexVector & marker,GlobalLU_t & glu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798400"></a>

## Eigen::internal::SparseLUImpl::snode_bmod

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 42 · prototype

```
Index Eigen::internal::SparseLUImpl::snode_bmod(const Index jcol,const Index fsupc,ScalarVector & dense,GlobalLU_t & glu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1798401"></a>

## Eigen::internal::SparseLUImpl::pivotL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 43 · prototype

```
Index Eigen::internal::SparseLUImpl::pivotL(const Index jcol,const RealScalar & diagpivotthresh,IndexVector & perm_r,IndexVector & iperm_c,Index & pivrow,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798468)

<a id="sym-1798402"></a>

## Eigen::internal::SparseLUImpl::dfs_kernel

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 45 · prototype

```
void Eigen::internal::SparseLUImpl::dfs_kernel(const StorageIndex jj,IndexVector & perm_r,Index & nseg,IndexVector & panel_lsub,IndexVector & segrep,Ref<IndexVector> repfnz_col,IndexVector & xprune,Ref<IndexVector> marker,IndexVector & parent,IndexVector & xplore,GlobalLU_t & glu,Index & nextl_col,Index krow,Traits & traits)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798466)

<a id="sym-1798403"></a>

## Eigen::internal::SparseLUImpl::panel_dfs

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 49 · prototype

```
void Eigen::internal::SparseLUImpl::panel_dfs(const Index m,const Index w,const Index jcol,MatrixType & A,IndexVector & perm_r,Index & nseg,ScalarVector & dense,IndexVector & panel_lsub,IndexVector & segrep,IndexVector & repfnz,IndexVector & xprune,IndexVector & marker,IndexVector & parent,IndexVector & xplore,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798467)

<a id="sym-1798404"></a>

## Eigen::internal::SparseLUImpl::panel_bmod

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 51 · prototype

```
void Eigen::internal::SparseLUImpl::panel_bmod(const Index m,const Index w,const Index jcol,const Index nseg,ScalarVector & dense,ScalarVector & tempv,IndexVector & segrep,IndexVector & repfnz,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798462)

<a id="sym-1798405"></a>

## Eigen::internal::SparseLUImpl::column_dfs

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 52 · prototype

```
Index Eigen::internal::SparseLUImpl::column_dfs(const Index m,const Index jcol,IndexVector & perm_r,Index maxsuper,Index & nseg,BlockIndexVector lsub_col,IndexVector & segrep,BlockIndexVector repfnz,IndexVector & xprune,IndexVector & marker,IndexVector & parent,IndexVector & xplore,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798454)

<a id="sym-1798406"></a>

## Eigen::internal::SparseLUImpl::column_bmod

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 53 · prototype

```
Index Eigen::internal::SparseLUImpl::column_bmod(const Index jcol,const Index nseg,BlockScalarVector dense,ScalarVector & tempv,BlockIndexVector segrep,BlockIndexVector repfnz,Index fpanelc,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798450)

<a id="sym-1798407"></a>

## Eigen::internal::SparseLUImpl::copy_to_ucol

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 54 · prototype

```
Index Eigen::internal::SparseLUImpl::copy_to_ucol(const Index jcol,const Index nseg,IndexVector & segrep,BlockIndexVector repfnz,IndexVector & perm_r,BlockScalarVector dense,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798455)

<a id="sym-1798408"></a>

## Eigen::internal::SparseLUImpl::pruneL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 55 · prototype

```
void Eigen::internal::SparseLUImpl::pruneL(const Index jcol,const IndexVector & perm_r,const Index pivrow,const Index nseg,const IndexVector & segrep,BlockIndexVector repfnz,IndexVector & xprune,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798469)

<a id="sym-1798409"></a>

## Eigen::internal::SparseLUImpl::countnz

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 56 · prototype

```
void Eigen::internal::SparseLUImpl::countnz(const Index n,Index & nnzL,Index & nnzU,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798448)

<a id="sym-1798410"></a>

## Eigen::internal::SparseLUImpl::fixupL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLUImpl.h, строка 57 · prototype

```
void Eigen::internal::SparseLUImpl::fixupL(const Index n,const IndexVector & perm_r,GlobalLU_t & glu)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798449)

<a id="sym-1798411"></a>

## Eigen::internal::LUnumTempV

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Memory.h, строка 39 · function

```
Index Eigen::internal::LUnumTempV(Index & m,Index & w,Index & t,Index & b)
```

AST · строки 39–42

```
41 Возвращает (std::max)(m, (t+b)*w)
```

<a id="sym-1798412"></a>

## Eigen::internal::LUTempSpace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Memory.h, строка 45 · function

```
Index Eigen::internal::LUTempSpace(Index & m,Index & w)
```

AST · строки 45–48

```
47 Возвращает (2*w + 4 + LUNoMarker) * m * sizeof(Index) + (w + 1) * m * sizeof(Scalar)
```

<a id="sym-1798413"></a>

## Eigen::internal::SparseLUImpl::expand

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Memory.h, строка 63 · function

```
Index Eigen::internal::SparseLUImpl::expand(VectorType & vec,Index & length,Index nbElts,Index keep_prev,Index & num_expansions)
```

AST с фрагментами · строки 63–136

```
66 Объявляет — float alpha = 1.5;
67 Объявляет — Index new_len;
69 Если (num_expansions == 0 || keep_prev)
70   Записывает в new_len значение length
71 Иначе
72   Записывает в new_len значение (std::max)(length+1,Index(alpha * length))
74 Объявляет — VectorType old_vec;
75 Если (nbElts > 0 )
76   Записывает в old_vec значение vec.segment(0,nbElts)
79 Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
80   Фрагмент с неоднозначным синтаксисом — try
83 Вызывает vec.resize(new_len)
85 Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
86   Фрагмент с неоднозначным синтаксисом — catch(std::bad_alloc& )
87   Ветка препроцессора — #else
88     Если (!vec.size())
91       Если (!num_expansions)
95         Возвращает -1
97       Если (keep_prev)
100         Возвращает new_len
102       Иначе
105         Объявляет — Index tries = 0;
106         Тело цикла — do
108           Записывает в alpha значение (alpha + 1)/2
109           Записывает в new_len значение (std::max)(length+1,Index(alpha * length))
110           Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
111             Фрагмент с неоднозначным синтаксисом — try
114           Вызывает vec.resize(new_len)
116           Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
117             Фрагмент с неоднозначным синтаксисом — catch(std::bad_alloc& )
118             Ветка препроцессора — #else
119               Если (!vec.size())
119                 Операция — 
122           Обновляет tries операцией += с 1
123           Если ( tries > 10)
123             Возвращает new_len
106         Условие продолжения — (!vec.size())
129     Если (nbElts > 0)
130       Записывает в vec.segment(0, nbElts) значение old_vec
133     Записывает в length значение new_len
134     Если (num_expansions)
134       Операция — ++num_expansions
135     Возвращает 0
```

<a id="sym-1798414"></a>

## Eigen::internal::SparseLUImpl::memInit

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Memory.h, строка 151 · function

```
Index Eigen::internal::SparseLUImpl::memInit(Index m,Index n,Index annz,Index lwork,Index fillratio,Index panel_size,GlobalLU_t & glu)
```

AST · строки 151–196

```
153 Объявляет — Index& num_expansions = glu.num_expansions;
154 Записывает в num_expansions значение 0
155 Записывает в glu.nzumax значение glu.nzlumax = (std::min)(fillratio * (annz+1) / n, m) * n
156 Записывает в glu.nzlmax значение (std::max)(Index(4), fillratio) * (annz+1) / 4
158 Объявляет — Index tempSpace;
159 Записывает в tempSpace значение (2*panel_size + 4 + LUNoMarker) * m * sizeof(Index) + (panel_size + 1) * m * sizeof(Scalar)
160 Если (lwork == emptyIdxLU)
162   Объявляет — Index estimated_size;
163   Записывает в estimated_size значение (5 * n + 5) * sizeof(Index) + tempSpace + (glu.nzlmax + glu.nzumax) * sizeof(Index) + (glu.nzlumax+glu.nzumax) * sizeof(Scalar) + n
165   Возвращает estimated_size
171 Вызывает glu.xsup.resize(n+1)
172 Вызывает glu.supno.resize(n+1)
173 Вызывает glu.xlsub.resize(n+1)
174 Вызывает glu.xlusup.resize(n+1)
175 Вызывает glu.xusub.resize(n+1)
178 Тело цикла — do
180   Если ( (expand<ScalarVector>(glu.lusup, glu.nzlumax, 0, 0, num_expansions)<0) || (expand<ScalarVector>(glu.ucol, glu.nzumax, 0, 0, num_expansions)<0) || (expand<IndexVector> (glu.lsub, glu.nzlmax, 0, 0, num_expansions)<0) || (expand<IndexVector> (glu.usub, glu.nzumax, 0, 1, num_expansions)<0) )
186     Обновляет glu.nzlumax операцией /= с 2
187     Обновляет glu.nzumax операцией /= с 2
188     Обновляет glu.nzlmax операцией /= с 2
189     Если (glu.nzlumax < annz )
189       Возвращает glu.nzlumax
178 Условие продолжения — (!glu.lusup.size() || !glu.ucol.size() || !glu.lsub.size() || !glu.usub.size())
193 Операция — ++num_expansions
194 Возвращает 0
```

<a id="sym-1798415"></a>

## Eigen::internal::SparseLUImpl::memXpand

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Memory.h, строка 209 · function

```
Index Eigen::internal::SparseLUImpl::memXpand(VectorType & vec,Index & maxlen,Index nbElts,MemType memtype,Index & num_expansions)
```

AST · строки 209–221

```
211 Объявляет — Index failed_size;
212 Если (memtype == USUB)
213   Записывает в failed_size значение this->expand<VectorType>(vec, maxlen, nbElts, 1, num_expansions)
214 Иначе
215   Записывает в failed_size значение this->expand<VectorType>(vec, maxlen, nbElts, 0, num_expansions)
217 Если (failed_size)
218   Возвращает failed_size
220 Возвращает 0
```

<a id="sym-1798416"></a>

## Eigen::internal::MappedSuperNodalMatrix::MappedSuperNodalMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 41 · function

```
Eigen::internal::MappedSuperNodalMatrix::MappedSuperNodalMatrix()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1798417"></a>

## Eigen::internal::MappedSuperNodalMatrix::MappedSuperNodalMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 45 · function

```
Eigen::internal::MappedSuperNodalMatrix::MappedSuperNodalMatrix(Index m,Index n,ScalarVector & nzval,IndexVector & nzval_colptr,IndexVector & rowind,IndexVector & rowind_colptr,IndexVector & col_to_sup,IndexVector & sup_to_col)
```

Передаёт управление setInfos с аргументами m, n, nzval, nzval_colptr, rowind, rowind_colptr, col_to_sup, sup_to_col. Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает setInfos(m, n, nzval, nzval_colptr, rowind, rowind_colptr, col_to_sup, sup_to_col)
```

<a id="sym-1798418"></a>

## Eigen::internal::MappedSuperNodalMatrix::~MappedSuperNodalMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 51 · function

```
Eigen::internal::MappedSuperNodalMatrix::~MappedSuperNodalMatrix()
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-1798419"></a>

## Eigen::internal::MappedSuperNodalMatrix::setInfos

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 61 · function

```
void Eigen::internal::MappedSuperNodalMatrix::setInfos(Index m,Index n,ScalarVector & nzval,IndexVector & nzval_colptr,IndexVector & rowind,IndexVector & rowind_colptr,IndexVector & col_to_sup,IndexVector & sup_to_col)
```

AST · строки 61–73

```
64 Записывает в m_row значение m
65 Записывает в m_col значение n
66 Записывает в m_nzval значение nzval.data()
67 Записывает в m_nzval_colptr значение nzval_colptr.data()
68 Записывает в m_rowind значение rowind.data()
69 Записывает в m_rowind_colptr значение rowind_colptr.data()
70 Записывает в m_nsuper значение col_to_sup(n)
71 Записывает в m_col_to_sup значение col_to_sup.data()
72 Записывает в m_sup_to_col значение sup_to_col.data()
```

<a id="sym-1798420"></a>

## Eigen::internal::MappedSuperNodalMatrix::rows

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 78 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::rows() const
```

AST · строки 78–78

```
78 Возвращает m_row
```

<a id="sym-1798421"></a>

## Eigen::internal::MappedSuperNodalMatrix::cols

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 83 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::cols() const
```

AST · строки 83–83

```
83 Возвращает m_col
```

<a id="sym-1798422"></a>

## Eigen::internal::MappedSuperNodalMatrix::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 90 · function

```
Scalar * Eigen::internal::MappedSuperNodalMatrix::valuePtr()
```

AST · строки 90–90

```
90 Возвращает m_nzval
```

<a id="sym-1798423"></a>

## Eigen::internal::MappedSuperNodalMatrix::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 92 · function

```
const Scalar * Eigen::internal::MappedSuperNodalMatrix::valuePtr() const
```

AST · строки 92–95

```
94 Возвращает m_nzval
```

<a id="sym-1798424"></a>

## Eigen::internal::MappedSuperNodalMatrix::colIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 99 · function

```
StorageIndex * Eigen::internal::MappedSuperNodalMatrix::colIndexPtr()
```

AST · строки 99–102

```
101 Возвращает m_nzval_colptr
```

<a id="sym-1798425"></a>

## Eigen::internal::MappedSuperNodalMatrix::colIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 104 · function

```
const StorageIndex * Eigen::internal::MappedSuperNodalMatrix::colIndexPtr() const
```

AST · строки 104–107

```
106 Возвращает m_nzval_colptr
```

<a id="sym-1798426"></a>

## Eigen::internal::MappedSuperNodalMatrix::rowIndex

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 112 · function

```
StorageIndex * Eigen::internal::MappedSuperNodalMatrix::rowIndex()
```

AST · строки 112–112

```
112 Возвращает m_rowind
```

<a id="sym-1798427"></a>

## Eigen::internal::MappedSuperNodalMatrix::rowIndex

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 114 · function

```
const StorageIndex * Eigen::internal::MappedSuperNodalMatrix::rowIndex() const
```

AST · строки 114–117

```
116 Возвращает m_rowind
```

<a id="sym-1798428"></a>

## Eigen::internal::MappedSuperNodalMatrix::rowIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 122 · function

```
StorageIndex * Eigen::internal::MappedSuperNodalMatrix::rowIndexPtr()
```

AST · строки 122–122

```
122 Возвращает m_rowind_colptr
```

<a id="sym-1798429"></a>

## Eigen::internal::MappedSuperNodalMatrix::rowIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 124 · function

```
const StorageIndex * Eigen::internal::MappedSuperNodalMatrix::rowIndexPtr() const
```

AST · строки 124–127

```
126 Возвращает m_rowind_colptr
```

<a id="sym-1798430"></a>

## Eigen::internal::MappedSuperNodalMatrix::colToSup

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 132 · function

```
StorageIndex * Eigen::internal::MappedSuperNodalMatrix::colToSup()
```

AST · строки 132–132

```
132 Возвращает m_col_to_sup
```

<a id="sym-1798431"></a>

## Eigen::internal::MappedSuperNodalMatrix::colToSup

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 134 · function

```
const StorageIndex * Eigen::internal::MappedSuperNodalMatrix::colToSup() const
```

AST · строки 134–137

```
136 Возвращает m_col_to_sup
```

<a id="sym-1798432"></a>

## Eigen::internal::MappedSuperNodalMatrix::supToCol

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 141 · function

```
StorageIndex * Eigen::internal::MappedSuperNodalMatrix::supToCol()
```

AST · строки 141–141

```
141 Возвращает m_sup_to_col
```

<a id="sym-1798433"></a>

## Eigen::internal::MappedSuperNodalMatrix::supToCol

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 143 · function

```
const StorageIndex * Eigen::internal::MappedSuperNodalMatrix::supToCol() const
```

AST · строки 143–146

```
145 Возвращает m_sup_to_col
```

<a id="sym-1798434"></a>

## Eigen::internal::MappedSuperNodalMatrix::nsuper

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 151 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::nsuper() const
```

AST · строки 151–154

```
153 Возвращает m_nsuper
```

<a id="sym-1798435"></a>

## Eigen::internal::MappedSuperNodalMatrix::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 158 · prototype

```
void Eigen::internal::MappedSuperNodalMatrix::solveInPlace(MatrixBase<Dest> & X) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798446)

<a id="sym-1798436"></a>

## Eigen::internal::MappedSuperNodalMatrix::solveTransposedInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 160 · prototype

```
void Eigen::internal::MappedSuperNodalMatrix::solveTransposedInPlace(MatrixBase<Dest> & X) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798447)

<a id="sym-1798437"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 188 · function

```
Eigen::internal::MappedSuperNodalMatrix::InnerIterator::InnerIterator(const MappedSuperNodalMatrix & mat,Index outer)
```

AST · строки 188–197

```
189 Инициализирует — : m_matrix(mat), m_outer(outer), m_supno(mat.colToSup()[outer]), m_idval(mat.colIndexPtr()[outer]), m_startidval(m_idval), m_endidval(mat.colIndexPtr()[outer+1]), m_idrow(mat.rowIndexPtr()[mat.supToCol()[mat.colToSup()[outer]]]), m_endidrow(mat.rowIndexPtr()[mat.supToCol()[mat.colToSup()[outer]]+1])
197 Пустое тело функции.
```

<a id="sym-1798438"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 198 · function

```
InnerIterator & Eigen::internal::MappedSuperNodalMatrix::InnerIterator::operator ++()
```

Границы Ctags · строки 198–203

```
200 Операция — m_idval++
201 Операция — m_idrow++
202 Возвращает *this
```

<a id="sym-1798439"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 204 · function

```
Scalar Eigen::internal::MappedSuperNodalMatrix::InnerIterator::value() const
```

AST · строки 204–204

```
204 Возвращает m_matrix.valuePtr()[m_idval]
```

<a id="sym-1798440"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 206 · function

```
Scalar & Eigen::internal::MappedSuperNodalMatrix::InnerIterator::valueRef()
```

Границы Ctags · строки 206–206

```
206 Возвращает const_cast<Scalar&>(m_matrix.valuePtr()[m_idval])
```

<a id="sym-1798441"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 208 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::InnerIterator::index() const
```

AST · строки 208–208

```
208 Возвращает m_matrix.rowIndex()[m_idrow]
```

<a id="sym-1798442"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 209 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::InnerIterator::row() const
```

Возвращает результат index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает index()
```

<a id="sym-1798443"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 210 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::InnerIterator::col() const
```

AST · строки 210–210

```
210 Возвращает m_outer
```

<a id="sym-1798444"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::supIndex

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 212 · function

```
Index Eigen::internal::MappedSuperNodalMatrix::InnerIterator::supIndex() const
```

AST · строки 212–212

```
212 Возвращает m_supno
```

<a id="sym-1798445"></a>

## Eigen::internal::MappedSuperNodalMatrix::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 214 · function

```
Eigen::internal::MappedSuperNodalMatrix::InnerIterator::operator bool() const
```

Границы Ctags · строки 214–218

```
216 Возвращает ( (m_idval < m_endidval) && (m_idval >= m_startidval) && (m_idrow < m_endidrow) )
```

<a id="sym-1798446"></a>

## Eigen::internal::MappedSuperNodalMatrix::solveInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 237 · function

```
void Eigen::internal::MappedSuperNodalMatrix::solveInPlace(MatrixBase<Dest> & X) const
```

AST · строки 237–298

```
242 Объявляет — Index n = int(X.rows());
243 Объявляет — Index nrhs = Index(X.cols());
244 Объявляет — const Scalar * Lval = valuePtr();
245 Объявляет — Matrix<Scalar,Dynamic,Dest::ColsAtCompileTime, ColMajor> work(n, nrhs);
246 Вызывает work.setZero()
247 Цикл — for (Index k = 0; k <= nsuper(); k ++)
249   Объявляет — Index fsupc = supToCol()[k];
250   Объявляет — Index istart = rowIndexPtr()[fsupc];
251   Объявляет — Index nsupr = rowIndexPtr()[fsupc+1] - istart;
252   Объявляет — Index nsupc = supToCol()[k+1] - fsupc;
253   Объявляет — Index nrow = nsupr - nsupc;
254   Объявляет — Index irow;
256   Если (nsupc == 1 )
258     Цикл — for (Index j = 0; j < nrhs; j++)
260       Объявляет — InnerIterator it(*this, fsupc);
261       Операция — ++it
262       Цикл — for (; it; ++it)
264         Записывает в irow значение it.row()
265         Обновляет X(irow, j) операцией -= с X(fsupc, j) * it.value()
269   Иначе
272     Объявляет — Index luptr = colIndexPtr()[fsupc];
273     Объявляет — Index lda = colIndexPtr()[fsupc+1] - luptr;
276     Объявляет — Map<const Matrix<Scalar,Dynamic,Dynamic, ColMajor>, 0, OuterStride<> > A( &(Lval[luptr]), nsupc, nsupc, OuterStride<>(lda) );
277     Объявляет — Map< Matrix<Scalar,Dynamic,Dest::ColsAtCompileTime, ColMajor>, 0, OuterStride<> > U (&(X(fsupc,0)), nsupc, nrhs, OuterStride<>(n) );
278     Записывает в U значение A.template triangularView<UnitLower>().solve(U)
281     Операция — new (&A) Map<const Matrix<Scalar,Dynamic,Dynamic, ColMajor>, 0, OuterStride<> > ( &(Lval[luptr+nsupc]), nrow, nsupc, OuterStride<>(lda) )
282     Записывает в work.topRows(nrow).noalias() значение A * U
285     Цикл — for (Index j = 0; j < nrhs; j++)
287       Объявляет — Index iptr = istart + nsupc;
288       Цикл — for (Index i = 0; i < nrow; i++)
290         Записывает в irow значение rowIndex()[iptr]
291         Обновляет X(irow, j) операцией -= с work(i, j)
292         Записывает в work(i, j) значение Scalar(0)
293         Операция — iptr++
```

<a id="sym-1798447"></a>

## Eigen::internal::MappedSuperNodalMatrix::solveTransposedInPlace

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_SupernodalMatrix.h, строка 302 · function

```
void Eigen::internal::MappedSuperNodalMatrix::solveTransposedInPlace(MatrixBase<Dest> & X) const
```

AST · строки 302–368

```
304 Объявляет — using numext::conj;
305 Объявляет — Index n = int(X.rows());
306 Объявляет — Index nrhs = Index(X.cols());
307 Объявляет — const Scalar * Lval = valuePtr();
308 Объявляет — Matrix<Scalar,Dynamic,Dest::ColsAtCompileTime, ColMajor> work(n, nrhs);
309 Вызывает work.setZero()
310 Цикл — for (Index k = nsuper(); k >= 0; k--)
312   Объявляет — Index fsupc = supToCol()[k];
313   Объявляет — Index istart = rowIndexPtr()[fsupc];
314   Объявляет — Index nsupr = rowIndexPtr()[fsupc+1] - istart;
315   Объявляет — Index nsupc = supToCol()[k+1] - fsupc;
316   Объявляет — Index nrow = nsupr - nsupc;
317   Объявляет — Index irow;
319   Если (nsupc == 1 )
321     Цикл — for (Index j = 0; j < nrhs; j++)
323       Объявляет — InnerIterator it(*this, fsupc);
324       Операция — ++it
325       Цикл — for (; it; ++it)
327         Записывает в irow значение it.row()
328         Обновляет X(fsupc,j) операцией -= с X(irow, j) * (Conjugate?conj(it.value()):it.value())
332   Иначе
335     Объявляет — Index luptr = colIndexPtr()[fsupc];
336     Объявляет — Index lda = colIndexPtr()[fsupc+1] - luptr;
339     Цикл — for (Index j = 0; j < nrhs; j++)
341       Объявляет — Index iptr = istart + nsupc;
342       Цикл — for (Index i = 0; i < nrow; i++)
344         Записывает в irow значение rowIndex()[iptr]
345         Записывает в work.topRows(nrow)(i,j) значение X(irow,j)
346         Операция — iptr++
351     Объявляет — Map<const Matrix<Scalar,Dynamic,Dynamic, ColMajor>, 0, OuterStride<> > A( &(Lval[luptr+nsupc]), nrow, nsupc, OuterStride<>(lda) );
352     Объявляет — Map< Matrix<Scalar,Dynamic,Dest::ColsAtCompileTime, ColMajor>, 0, OuterStride<> > U (&(X(fsupc,0)), nsupc, nrhs, OuterStride<>(n) );
353     Если (Conjugate)
354       Записывает в U значение U - A.adjoint() * work.topRows(nrow)
355     Иначе
356       Записывает в U значение U - A.transpose() * work.topRows(nrow)
359     Операция — new (&A) Map<const Matrix<Scalar,Dynamic,Dynamic, ColMajor>, 0, OuterStride<> > ( &(Lval[luptr]), nsupc, nsupc, OuterStride<>(lda) )
360     Если (Conjugate)
361       Записывает в U значение A.adjoint().template triangularView<UnitUpper>().solve(U)
362     Иначе
363       Записывает в U значение A.transpose().template triangularView<UnitUpper>().solve(U)
```

<a id="sym-1798448"></a>

## Eigen::internal::SparseLUImpl::countnz

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Utils.h, строка 21 · function

```
void Eigen::internal::SparseLUImpl::countnz(const Index n,Index & nnzL,Index & nnzU,GlobalLU_t & glu)
```

AST · строки 21–42

```
23 Записывает в nnzL значение 0
24 Записывает в nnzU значение (glu.xusub)(n)
25 Объявляет — Index nsuper = (glu.supno)(n);
26 Объявляет — Index jlen;
27 Объявляет — Index i, j, fsupc;
28 Если (n <= 0 )
28   Завершает вызов без значения
30 Цикл — for (i = 0; i <= nsuper; i++)
32   Записывает в fsupc значение glu.xsup(i)
33   Записывает в jlen значение glu.xlsub(fsupc+1) - glu.xlsub(fsupc)
35   Цикл — for (j = fsupc; j < glu.xsup(i+1); j++)
37     Обновляет nnzL операцией += с jlen
38     Обновляет nnzU операцией += с j - fsupc + 1
39     Операция — jlen--
```

<a id="sym-1798449"></a>

## Eigen::internal::SparseLUImpl::fixupL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_Utils.h, строка 52 · function

```
void Eigen::internal::SparseLUImpl::fixupL(const Index n,const IndexVector & perm_r,GlobalLU_t & glu)
```

AST · строки 52–75

```
54 Объявляет — Index fsupc, i, j, k, jstart;
56 Объявляет — StorageIndex nextl = 0;
57 Объявляет — Index nsuper = (glu.supno)(n);
60 Цикл — for (i = 0; i <= nsuper; i++)
62   Записывает в fsupc значение glu.xsup(i)
63   Записывает в jstart значение glu.xlsub(fsupc)
64   Записывает в glu.xlsub(fsupc) значение nextl
65   Цикл — for (j = jstart; j < glu.xlsub(fsupc + 1); j++)
67     Записывает в glu.lsub(nextl) значение perm_r(glu.lsub(j))
68     Операция — nextl++
70   Цикл — for (k = fsupc+1; k < glu.xsup(i+1); k++)
71     Записывает в glu.xlsub(k) значение nextl
74 Записывает в glu.xlsub(n) значение nextl
```

<a id="sym-1798450"></a>

## Eigen::internal::SparseLUImpl::column_bmod

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_column_bmod.h, строка 53 · function

```
Index Eigen::internal::SparseLUImpl::column_bmod(const Index jcol,const Index nseg,BlockScalarVector dense,ScalarVector & tempv,BlockIndexVector segrep,BlockIndexVector repfnz,Index fpanelc,GlobalLU_t & glu)
```

AST · строки 53–176

```
56 Объявляет — Index jsupno, k, ksub, krep, ksupno;
57 Объявляет — Index lptr, nrow, isub, irow, nextlu, new_next, ufirst;
58 Объявляет — Index fsupc, nsupc, nsupr, luptr, kfnz, no_zeros;
68 Записывает в jsupno значение glu.supno(jcol)
70 Записывает в k значение nseg - 1
71 Объявляет — Index d_fsupc;
73 Объявляет — Index fst_col;
74 Объявляет — Index segsize;
75 Цикл — for (ksub = 0; ksub < nseg; ksub++)
77   Записывает в krep значение segrep(k)
77   Операция — k--
78   Записывает в ksupno значение glu.supno(krep)
79   Если (jsupno != ksupno )
82     Записывает в fsupc значение glu.xsup(ksupno)
83     Записывает в fst_col значение (std::max)(fsupc, fpanelc)
87     Записывает в d_fsupc значение fst_col - fsupc
89     Записывает в luptr значение glu.xlusup(fst_col) + d_fsupc
90     Записывает в lptr значение glu.xlsub(fsupc) + d_fsupc
92     Записывает в kfnz значение repfnz(krep)
93     Записывает в kfnz значение (std::max)(kfnz, fpanelc)
95     Записывает в segsize значение krep - kfnz + 1
96     Записывает в nsupc значение krep - fst_col + 1
97     Записывает в nsupr значение glu.xlsub(fsupc+1) - glu.xlsub(fsupc)
98     Записывает в nrow значение nsupr - d_fsupc - nsupc
99     Объявляет — Index lda = glu.xlusup(fst_col+1) - glu.xlusup(fst_col);
104     Записывает в no_zeros значение kfnz - fst_col
105     Если (segsize==1)
106       Вызывает LU_kernel_bmod<1>::run(segsize, dense, tempv, glu.lusup, luptr, lda, nrow, glu.lsub, lptr, no_zeros)
107     Иначе
108       Вызывает LU_kernel_bmod<Dynamic>::run(segsize, dense, tempv, glu.lusup, luptr, lda, nrow, glu.lsub, lptr, no_zeros)
113 Записывает в nextlu значение glu.xlusup(jcol)
114 Записывает в fsupc значение glu.xsup(jsupno)
117 Объявляет — Index mem;
118 Записывает в new_next значение nextlu + glu.xlsub(fsupc + 1) - glu.xlsub(fsupc)
119 Объявляет — Index offset = internal::first_multiple<Index>(new_next, internal::packet_traits<Scalar>::size) - new_next;
120 Если (offset)
121   Обновляет new_next операцией += с offset
122 Цикл с условием — while (new_next > glu.nzlumax )
124   Записывает в mem значение memXpand<ScalarVector>(glu.lusup, glu.nzlumax, nextlu, LUSUP, glu.num_expansions)
125   Если (mem)
125     Возвращает mem
128 Цикл — for (isub = glu.xlsub(fsupc); isub < glu.xlsub(fsupc+1); isub++)
130   Записывает в irow значение glu.lsub(isub)
131   Записывает в glu.lusup(nextlu) значение dense(irow)
132   Записывает в dense(irow) значение Scalar(0.0)
133   Операция — ++nextlu
136 Если (offset)
138   Вызывает glu.lusup.segment(nextlu,offset).setZero()
139   Обновляет nextlu операцией += с offset
141 Записывает в glu.xlusup(jcol + 1) значение StorageIndex(nextlu)
149 Записывает в fst_col значение (std::max)(fsupc, fpanelc)
151 Если (fst_col < jcol)
155   Записывает в d_fsupc значение fst_col - fsupc
157   Записывает в lptr значение glu.xlsub(fsupc) + d_fsupc
158   Записывает в luptr значение glu.xlusup(fst_col) + d_fsupc
159   Записывает в nsupr значение glu.xlsub(fsupc+1) - glu.xlsub(fsupc)
160   Записывает в nsupc значение jcol - fst_col
161   Записывает в nrow значение nsupr - d_fsupc - nsupc
164   Записывает в ufirst значение glu.xlusup(jcol) + d_fsupc
165   Объявляет — Index lda = glu.xlusup(jcol+1) - glu.xlusup(jcol);
166   Объявляет — MappedMatrixBlock A( &(glu.lusup.data()[luptr]), nsupc, nsupc, OuterStride<>(lda) );
167   Объявляет — VectorBlock<ScalarVector> u(glu.lusup, ufirst, nsupc);
168   Записывает в u значение A.template triangularView<UnitLower>().solve(u)
170   Операция — new (&A) MappedMatrixBlock ( &(glu.lusup.data()[luptr+nsupc]), nrow, nsupc, OuterStride<>(lda) )
171   Объявляет — VectorBlock<ScalarVector> l(glu.lusup, ufirst+nsupc, nrow);
172   Обновляет l.noalias() операцией -= с A * u
175 Возвращает 0
```

<a id="sym-1798451"></a>

## Eigen::internal::column_dfs_traits::column_dfs_traits

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_column_dfs.h, строка 43 · function

```
Eigen::internal::column_dfs_traits::column_dfs_traits(Index jcol,Index & jsuper,typename SparseLUImpl<Scalar,StorageIndex>::GlobalLU_t & glu,SparseLUImpl<Scalar,StorageIndex> & luImpl)
```

AST · строки 43–45

```
44 Инициализирует — : m_jcol(jcol), m_jsuper_ref(jsuper), m_glu(glu), m_luImpl(luImpl)
45 Пустое тело функции.
```

<a id="sym-1798452"></a>

## Eigen::internal::column_dfs_traits::update_segrep

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_column_dfs.h, строка 46 · function

```
bool Eigen::internal::column_dfs_traits::update_segrep(Index,Index)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-1798453"></a>

## Eigen::internal::column_dfs_traits::mem_expand

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_column_dfs.h, строка 50 · function

```
void Eigen::internal::column_dfs_traits::mem_expand(IndexVector & lsub,Index & nextl,Index chmark)
```

AST · строки 50–55

```
52 Если (nextl >= m_glu.nzlmax)
53   Вызывает m_luImpl.memXpand(lsub, m_glu.nzlmax, nextl, LSUB, m_glu.num_expansions)
54 Если (chmark != (m_jcol-1))
54   Записывает в m_jsuper_ref значение emptyIdxLU
```

<a id="sym-1798454"></a>

## Eigen::internal::SparseLUImpl::column_dfs

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_column_dfs.h, строка 93 · function

```
Index Eigen::internal::SparseLUImpl::column_dfs(const Index m,const Index jcol,IndexVector & perm_r,Index maxsuper,Index & nseg,BlockIndexVector lsub_col,IndexVector & segrep,BlockIndexVector repfnz,IndexVector & xprune,IndexVector & marker,IndexVector & parent,IndexVector & xplore,GlobalLU_t & glu)
```

AST · строки 93–173

```
98 Объявляет — Index jsuper = glu.supno(jcol);
99 Объявляет — Index nextl = glu.xlsub(jcol);
100 Объявляет — VectorBlock<IndexVector> marker2(marker, 2*m, m);
103 Объявляет — column_dfs_traits<IndexVector, ScalarVector> traits(jcol, jsuper, glu, *this);
106 Цикл — for (Index k = 0; ((k < m) ? lsub_col[k] != emptyIdxLU : false) ; k++)
108   Объявляет — Index krow = lsub_col(k);
109   Записывает в lsub_col(k) значение emptyIdxLU
110   Объявляет — Index kmark = marker2(krow);
113   Если (kmark == jcol)
113     Переходит к следующей итерации — continue;
115   Вызывает dfs_kernel(StorageIndex(jcol), perm_r, nseg, glu.lsub, segrep, repfnz, xprune, marker2, parent, xplore, glu, nextl, krow, traits)
119 Объявляет — Index fsupc;
120 Объявляет — StorageIndex nsuper = glu.supno(jcol);
121 Объявляет — StorageIndex jcolp1 = StorageIndex(jcol) + 1;
122 Объявляет — Index jcolm1 = jcol - 1;
125 Если ( jcol == 0 )
127   Записывает в nsuper значение glu.supno(0) = 0
129 Иначе
131   Записывает в fsupc значение glu.xsup(nsuper)
132   Объявляет — StorageIndex jptr = glu.xlsub(jcol);
133   Объявляет — StorageIndex jm1ptr = glu.xlsub(jcolm1);
136   Если ( (nextl-jptr != jptr-jm1ptr-1) )
136     Записывает в jsuper значение emptyIdxLU
140   Если ( (jcol - fsupc) >= maxsuper)
140     Записывает в jsuper значение emptyIdxLU
147   Если (jsuper == emptyIdxLU)
149     Если ( (fsupc < jcolm1-1) )
151       Объявляет — StorageIndex ito = glu.xlsub(fsupc+1);
152       Записывает в glu.xlsub(jcolm1) значение ito
153       Объявляет — StorageIndex istop = ito + jptr - jm1ptr;
154       Записывает в xprune(jcolm1) значение istop
155       Записывает в glu.xlsub(jcol) значение istop
157       Цикл — for (StorageIndex ifrom = jm1ptr; ifrom < nextl; ++ifrom, ++ito)
158         Записывает в glu.lsub(ito) значение glu.lsub(ifrom)
159       Записывает в nextl значение ito
161     Операция — nsuper++
162     Записывает в glu.supno(jcol) значение nsuper
167 Записывает в glu.xsup(nsuper+1) значение jcolp1
168 Записывает в glu.supno(jcolp1) значение nsuper
169 Записывает в xprune(jcol) значение StorageIndex(nextl)
170 Записывает в glu.xlsub(jcolp1) значение StorageIndex(nextl)
172 Возвращает 0
```

<a id="sym-1798455"></a>

## Eigen::internal::SparseLUImpl::copy_to_ucol

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_copy_to_ucol.h, строка 50 · function

```
Index Eigen::internal::SparseLUImpl::copy_to_ucol(const Index jcol,const Index nseg,IndexVector & segrep,BlockIndexVector repfnz,IndexVector & perm_r,BlockScalarVector dense,GlobalLU_t & glu)
```

AST · строки 50–102

```
53 Объявляет — Index ksub, krep, ksupno;
55 Объявляет — Index jsupno = glu.supno(jcol);
58 Объявляет — Index k = nseg - 1, i;
59 Объявляет — StorageIndex nextu = glu.xusub(jcol);
60 Объявляет — Index kfnz, isub, segsize;
61 Объявляет — Index new_next,irow;
62 Объявляет — Index fsupc, mem;
63 Цикл — for (ksub = 0; ksub < nseg; ksub++)
65   Записывает в krep значение segrep(k)
65   Операция — k--
66   Записывает в ksupno значение glu.supno(krep)
67   Если (jsupno != ksupno )
69     Записывает в kfnz значение repfnz(krep)
70     Если (kfnz != emptyIdxLU)
72       Записывает в fsupc значение glu.xsup(ksupno)
73       Записывает в isub значение glu.xlsub(fsupc) + kfnz - fsupc
74       Записывает в segsize значение krep - kfnz + 1
75       Записывает в new_next значение nextu + segsize
76       Цикл с условием — while (new_next > glu.nzumax)
78         Записывает в mem значение memXpand<ScalarVector>(glu.ucol, glu.nzumax, nextu, UCOL, glu.num_expansions)
79         Если (mem)
79           Возвращает mem
80         Записывает в mem значение memXpand<IndexVector>(glu.usub, glu.nzumax, nextu, USUB, glu.num_expansions)
81         Если (mem)
81           Возвращает mem
85       Цикл — for (i = 0; i < segsize; i++)
87         Записывает в irow значение glu.lsub(isub)
88         Записывает в glu.usub(nextu) значение perm_r(irow)
89         Записывает в glu.ucol(nextu) значение dense(irow)
90         Записывает в dense(irow) значение Scalar(0.0)
91         Операция — nextu++
92         Операция — isub++
100 Записывает в glu.xusub(jcol + 1) значение nextu
101 Возвращает 0
```

<a id="sym-1798456"></a>

## Eigen::internal::sparselu_gemm

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_gemm_kernel.h, строка 26 · function

```
EIGEN_DONT_INLINE void Eigen::internal::sparselu_gemm(Index m,Index n,Index d,const Scalar * A,Index lda,const Scalar * B,Index ldb,Scalar * C,Index ldc)
```

AST · строки 26–273

```
28 Объявляет — using namespace Eigen::internal;
30 Операция — typedef typename packet_traits<Scalar>::type Packet;
31 Операция — enum { NumberOfRegisters = EIGEN_ARCH_DEFAULT_NUMBER_OF_REGISTERS, PacketSize = packet_traits<Scalar>::size, PM = 8, // peeling in M RN = 2, // register blocking RK = NumberOfRegisters>=16 ? 4 : 2, // register blocking BM = 4096/sizeof(Scalar), // number of rows of A-C per chunk SM = PM*PacketSize // step along M }
40 Объявляет — Index d_end = (d/RK)*RK;
41 Объявляет — Index n_end = (n/RN)*RN;
42 Объявляет — Index i0 = internal::first_default_aligned(A,m);
44 Вызывает eigen_internal_assert(((lda%PacketSize)==0) && ((ldc%PacketSize)==0) && (i0==internal::first_default_aligned(C,m)))
47 Цикл — for(Index i=0; i<i0; ++i)
49   Цикл — for(Index j=0; j<n; ++j)
51     Объявляет — Scalar c = C[i+j*ldc];
52     Цикл — for(Index k=0; k<d; ++k)
53       Обновляет c операцией += с B[k+j*ldb] * A[i+k*lda]
54     Записывает в C[i+j*ldc] значение c
58 Цикл — for(Index ib=i0; ib<m; ib+=BM)
60   Объявляет — Index actual_b = std::min<Index>(BM, m-ib);
61   Объявляет — Index actual_b_end1 = (actual_b/SM)*SM;
62   Объявляет — Index actual_b_end2 = (actual_b/PacketSize)*PacketSize;
65   Цикл — for(Index j=0; j<n_end; j+=RN)
67     Объявляет — const Scalar* Bc0 = B+(j+0)*ldb;
68     Объявляет — const Scalar* Bc1 = B+(j+1)*ldb;
70     Цикл — for(Index k=0; k<d_end; k+=RK)
74       Объявляет — Packet b00, b10, b20, b30, b01, b11, b21, b31;
75       Записывает в b00 значение pset1<Packet>(Bc0[0])
76       Записывает в b10 значение pset1<Packet>(Bc0[1])
77       Если (RK==4)
77         Записывает в b20 значение pset1<Packet>(Bc0[2])
78       Если (RK==4)
78         Записывает в b30 значение pset1<Packet>(Bc0[3])
79       Записывает в b01 значение pset1<Packet>(Bc1[0])
80       Записывает в b11 значение pset1<Packet>(Bc1[1])
81       Если (RK==4)
81         Записывает в b21 значение pset1<Packet>(Bc1[2])
82       Если (RK==4)
82         Записывает в b31 значение pset1<Packet>(Bc1[3])
84       Объявляет — Packet a0, a1, a2, a3, c0, c1, t0, t1;
86       Объявляет — const Scalar* A0 = A+ib+(k+0)*lda;
87       Объявляет — const Scalar* A1 = A+ib+(k+1)*lda;
88       Объявляет — const Scalar* A2 = A+ib+(k+2)*lda;
89       Объявляет — const Scalar* A3 = A+ib+(k+3)*lda;
91       Объявляет — Scalar* C0 = C+ib+(j+0)*ldc;
92       Объявляет — Scalar* C1 = C+ib+(j+1)*ldc;
94       Записывает в a0 значение pload<Packet>(A0)
95       Записывает в a1 значение pload<Packet>(A1)
96       Если (RK==4)
98         Записывает в a2 значение pload<Packet>(A2)
99         Записывает в a3 значение pload<Packet>(A3)
101       Иначе
104         Записывает в a2 значение a3 = a0
107       Операция — #define KMADD(c, a, b, tmp) {tmp = b; tmp = pmul(a,tmp); c = padd(c,tmp);}
108       Операция — #define WORK(I) \ c0 = pload<Packet>(C0+i+(I)*PacketSize); \ c1 = pload<Packet>(C1+i+(I)*PacketSize); \ KMADD(c0, a0, b00, t0) \ KMADD(c1, a0, b01, t1) \ a0 = pload<Packet>(A0+i+(I+1)*PacketSize); \ KMADD(c0, a1, b10, t0) \ KMADD(c1, a1, b11, t1) \ a1 = pload<Packet>(A1+i+(I+1)*PacketSize); \ if(RK==4){ KMADD(c0, a2, b20, t0) }\ if(RK==4){ KMADD(c1, a2, b21, t1) }\ if(RK==4){ a2 = pload<Packet>(A2+i+(I+1)*PacketSize); }\ if(RK==4){ KMADD(c0, a3, b30, t0) }\ if(RK==4){ KMADD(c1, a3, b31, t1) }\ if(RK==4){ a3 = pload<Packet>(A3+i+(I+1)*PacketSize); }\ pstore(C0+i+(I)*PacketSize, c0); \ pstore(C1+i+(I)*PacketSize, c1)
127       Цикл — for(Index i=0; i<actual_b_end1; i+=PacketSize*8)
129         Вызывает EIGEN_ASM_COMMENT("SPARSELU_GEMML_KERNEL1")
130         Вызывает prefetch((A0+i+(5)*PacketSize))
131         Вызывает prefetch((A1+i+(5)*PacketSize))
132         Если (RK==4)
132           Вызывает prefetch((A2+i+(5)*PacketSize))
133         Если (RK==4)
133           Вызывает prefetch((A3+i+(5)*PacketSize))
135         Вызывает WORK(0)
136         Вызывает WORK(1)
137         Вызывает WORK(2)
138         Вызывает WORK(3)
139         Вызывает WORK(4)
140         Вызывает WORK(5)
141         Вызывает WORK(6)
142         Вызывает WORK(7)
145       Цикл — for(Index i=actual_b_end1; i<actual_b_end2; i+=PacketSize)
147         Вызывает WORK(0)
149       Операция — #undef WORK
151       Цикл — for(Index i=actual_b_end2; i<actual_b; ++i)
153         Если (RK==4)
155           Обновляет C0[i] операцией += с A0[i]*Bc0[0]+A1[i]*Bc0[1]+A2[i]*Bc0[2]+A3[i]*Bc0[3]
156           Обновляет C1[i] операцией += с A0[i]*Bc1[0]+A1[i]*Bc1[1]+A2[i]*Bc1[2]+A3[i]*Bc1[3]
158         Иначе
160           Обновляет C0[i] операцией += с A0[i]*Bc0[0]+A1[i]*Bc0[1]
161           Обновляет C1[i] операцией += с A0[i]*Bc1[0]+A1[i]*Bc1[1]
165       Обновляет Bc0 операцией += с RK
166       Обновляет Bc1 операцией += с RK
170   Если ((n-n_end)>0)
172     Объявляет — const Scalar* Bc0 = B+(n-1)*ldb;
174     Цикл — for(Index k=0; k<d_end; k+=RK)
178       Объявляет — Packet b00, b10, b20, b30;
179       Записывает в b00 значение pset1<Packet>(Bc0[0])
180       Записывает в b10 значение pset1<Packet>(Bc0[1])
181       Если (RK==4)
181         Записывает в b20 значение pset1<Packet>(Bc0[2])
182       Если (RK==4)
182         Записывает в b30 значение pset1<Packet>(Bc0[3])
184       Объявляет — Packet a0, a1, a2, a3, c0, t0/*, t1*/;
186       Объявляет — const Scalar* A0 = A+ib+(k+0)*lda;
187       Объявляет — const Scalar* A1 = A+ib+(k+1)*lda;
188       Объявляет — const Scalar* A2 = A+ib+(k+2)*lda;
189       Объявляет — const Scalar* A3 = A+ib+(k+3)*lda;
191       Объявляет — Scalar* C0 = C+ib+(n_end)*ldc;
193       Записывает в a0 значение pload<Packet>(A0)
194       Записывает в a1 значение pload<Packet>(A1)
195       Если (RK==4)
197         Записывает в a2 значение pload<Packet>(A2)
198         Записывает в a3 значение pload<Packet>(A3)
200       Иначе
203         Записывает в a2 значение a3 = a0
206       Операция — #define WORK(I) \ c0 = pload<Packet>(C0+i+(I)*PacketSize); \ KMADD(c0, a0, b00, t0) \ a0 = pload<Packet>(A0+i+(I+1)*PacketSize); \ KMADD(c0, a1, b10, t0) \ a1 = pload<Packet>(A1+i+(I+1)*PacketSize); \ if(RK==4){ KMADD(c0, a2, b20, t0) }\ if(RK==4){ a2 = pload<Packet>(A2+i+(I+1)*PacketSize); }\ if(RK==4){ KMADD(c0, a3, b30, t0) }\ if(RK==4){ a3 = pload<Packet>(A3+i+(I+1)*PacketSize); }\ pstore(C0+i+(I)*PacketSize, c0);
219       Цикл — for(Index i=0; i<actual_b_end1; i+=PacketSize*8)
221         Вызывает EIGEN_ASM_COMMENT("SPARSELU_GEMML_KERNEL2")
222         Вызывает WORK(0)
223         Вызывает WORK(1)
224         Вызывает WORK(2)
225         Вызывает WORK(3)
226         Вызывает WORK(4)
227         Вызывает WORK(5)
228         Вызывает WORK(6)
229         Вызывает WORK(7)
232       Цикл — for(Index i=actual_b_end1; i<actual_b_end2; i+=PacketSize)
234         Вызывает WORK(0)
237       Цикл — for(Index i=actual_b_end2; i<actual_b; ++i)
239         Если (RK==4)
240           Обновляет C0[i] операцией += с A0[i]*Bc0[0]+A1[i]*Bc0[1]+A2[i]*Bc0[2]+A3[i]*Bc0[3]
241         Иначе
242           Обновляет C0[i] операцией += с A0[i]*Bc0[0]+A1[i]*Bc0[1]
245       Обновляет Bc0 операцией += с RK
246       Операция — #undef WORK
251   Объявляет — Index rd = d-d_end;
252   Если (rd>0)
254     Цикл — for(Index j=0; j<n; ++j)
256       Операция — enum { Alignment = PacketSize>1 ? Aligned : 0 }
259       Операция — typedef Map<Matrix<Scalar,Dynamic,1>, Alignment > MapVector;
260       Операция — typedef Map<const Matrix<Scalar,Dynamic,1>, Alignment > ConstMapVector;
261       Если (rd==1)
261         Обновляет MapVector(C+j*ldc+ib,actual_b) операцией += с B[0+d_end+j*ldb] * ConstMapVector(A+(d_end+0)*lda+ib, actual_b)
263       Иначе
263         Если (rd==2)
263           Обновляет MapVector(C+j*ldc+ib,actual_b) операцией += с B[0+d_end+j*ldb] * ConstMapVector(A+(d_end+0)*lda+ib, actual_b) + B[1+d_end+j*ldb] * ConstMapVector(A+(d_end+1)*lda+ib, actual_b)
266         Иначе
266           Обновляет MapVector(C+j*ldc+ib,actual_b) операцией += с B[0+d_end+j*ldb] * ConstMapVector(A+(d_end+0)*lda+ib, actual_b) + B[1+d_end+j*ldb] * ConstMapVector(A+(d_end+1)*lda+ib, actual_b) + B[2+d_end+j*ldb] * ConstMapVector(A+(d_end+2)*lda+ib, actual_b)
```

<a id="sym-1798457"></a>

## Eigen::internal::SparseLUImpl::heap_relax_snode

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_heap_relax_snode.h, строка 46 · function

```
void Eigen::internal::SparseLUImpl::heap_relax_snode(const Index n,IndexVector & et,const Index relax_columns,IndexVector & descendants,IndexVector & relax_end)
```

AST · строки 46–121

```
50 Объявляет — IndexVector post;
51 Вызывает internal::treePostorder(StorageIndex(n), et, post)
52 Объявляет — IndexVector inv_post(n+1);
53 Цикл — for (StorageIndex i = 0; i < n+1; ++i)
53   Записывает в inv_post(post(i)) значение i
56 Объявляет — IndexVector iwork(n);
57 Объявляет — IndexVector et_save(n+1);
58 Цикл — for (Index i = 0; i < n; ++i)
60   Записывает в iwork(post(i)) значение post(et(i))
62 Записывает в et_save значение et
63 Записывает в et значение iwork
66 Вызывает relax_end.setConstant(emptyIdxLU)
67 Объявляет — Index j, parent;
68 Вызывает descendants.setZero()
69 Цикл — for (j = 0; j < n; j++)
71   Записывает в parent значение et(j)
72   Если (parent != n)
73     Обновляет descendants(parent) операцией += с descendants(j) + 1
76 Объявляет — Index snode_start;
77 Объявляет — StorageIndex k;
78 Объявляет — Index nsuper_et_post = 0;
79 Объявляет — Index nsuper_et = 0;
80 Объявляет — StorageIndex l;
81 Цикл — for (j = 0; j < n; )
83   Записывает в parent значение et(j)
84   Записывает в snode_start значение j
85   Цикл с условием — while ( parent != n && descendants(parent) < relax_columns )
87     Записывает в j значение parent
88     Записывает в parent значение et(j)
91   Операция — ++nsuper_et_post
92   Записывает в k значение StorageIndex(n)
93   Цикл — for (Index i = snode_start; i <= j; ++i)
94     Записывает в k значение (std::min)(k, inv_post(i))
95   Записывает в l значение inv_post(j)
96   Если ( (l - k) == (j - snode_start) )
99     Записывает в relax_end(k) значение l
100     Операция — ++nsuper_et
102   Иначе
104     Цикл — for (Index i = snode_start; i <= j; ++i)
106       Записывает в l значение inv_post(i)
107       Если (descendants(i) == 0)
109         Записывает в relax_end(l) значение l
110         Операция — ++nsuper_et
114   Операция — j++
116   Цикл с условием — while (descendants(j) != 0 && j < n)
116     Операция — j++
120 Записывает в et значение et_save
```

<a id="sym-1798458"></a>

## Eigen::internal::LU_kernel_bmod::run

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_kernel_bmod.h, строка 33 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::LU_kernel_bmod::run(const Index segsize,BlockScalarVector & dense,ScalarVector & tempv,ScalarVector & lusup,Index & luptr,const Index lda,const Index nrow,IndexVector & lsub,const Index lptr,const Index no_zeros)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798459)

Комментарий исходника

```
\internal
\brief Performs numeric block updates from a given supernode to a single column

\param segsize Size of the segment (and blocks ) to use for updates
\param[in,out] dense Packed values of the original matrix
\param tempv temporary vector to use for updates
\param lusup array containing the supernodes
\param lda Leading dimension in the supernode
\param nrow Number of rows in the rectangular part of the supernode
\param lsub compressed row subscripts of supernodes
\param lptr pointer to the first column of the current supernode in lsub
\param no_zeros Number of nonzeros elements before the diagonal part of the supernode
```

<a id="sym-1798459"></a>

## Eigen::internal::LU_kernel_bmod::run

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_kernel_bmod.h, строка 39 · function

```
EIGEN_DONT_INLINE void Eigen::internal::LU_kernel_bmod::run(const Index segsize,BlockScalarVector & dense,ScalarVector & tempv,ScalarVector & lusup,Index & luptr,const Index lda,const Index nrow,IndexVector & lsub,const Index lptr,const Index no_zeros)
```

AST · строки 39–89

```
42 Операция — typedef typename ScalarVector::Scalar Scalar;
46 Объявляет — Index isub = lptr + no_zeros;
47 Объявляет — Index i;
48 Объявляет — Index irow;
49 Цикл — for (i = 0; i < ((SegSizeAtCompileTime==Dynamic)?segsize:SegSizeAtCompileTime); i++)
51   Записывает в irow значение lsub(isub)
52   Записывает в tempv(i) значение dense(irow)
53   Операция — ++isub
56 Обновляет luptr операцией += с lda * no_zeros + no_zeros
58 Объявляет — Map<Matrix<Scalar,SegSizeAtCompileTime,SegSizeAtCompileTime, ColMajor>, 0, OuterStride<> > A( &(lusup.data()[luptr]), segsize, segsize, OuterStride<>(lda) );
59 Объявляет — Map<Matrix<Scalar,SegSizeAtCompileTime,1> > u(tempv.data(), segsize);
61 Записывает в u значение A.template triangularView<UnitLower>().solve(u)
64 Обновляет luptr операцией += с segsize
65 Объявляет — const Index PacketSize = internal::packet_traits<Scalar>::size;
66 Объявляет — Index ldl = internal::first_multiple(nrow, PacketSize);
67 Объявляет — Map<Matrix<Scalar,Dynamic,SegSizeAtCompileTime, ColMajor>, 0, OuterStride<> > B( &(lusup.data()[luptr]), nrow, segsize, OuterStride<>(lda) );
68 Объявляет — Index aligned_offset = internal::first_default_aligned(tempv.data()+segsize, PacketSize);
69 Объявляет — Index aligned_with_B_offset = (PacketSize-internal::first_default_aligned(B.data(), PacketSize))%PacketSize;
70 Объявляет — Map<Matrix<Scalar,Dynamic,1>, 0, OuterStride<> > l(tempv.data()+segsize+aligned_offset+aligned_with_B_offset, nrow, OuterStride<>(ldl) );
72 Вызывает l.setZero()
73 Вызывает internal::sparselu_gemm<Scalar>(l.rows(), l.cols(), B.cols(), B.data(), B.outerStride(), u.data(), u.outerStride(), l.data(), l.outerStride())
76 Записывает в isub значение lptr + no_zeros
77 Цикл — for (i = 0; i < ((SegSizeAtCompileTime==Dynamic)?segsize:SegSizeAtCompileTime); i++)
79   Записывает в irow значение lsub(isub++)
80   Записывает в dense(irow) значение tempv(i)
84 Цикл — for (i = 0; i < nrow; i++)
86   Записывает в irow значение lsub(isub++)
87   Обновляет dense(irow) операцией -= с l(i)
```

<a id="sym-1798460"></a>

## Eigen::internal::LU_kernel_bmod::run

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_kernel_bmod.h, строка 94 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::LU_kernel_bmod::run(const Index,BlockScalarVector & dense,ScalarVector &,ScalarVector & lusup,Index & luptr,const Index lda,const Index nrow,IndexVector & lsub,const Index lptr,const Index no_zeros)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798461)

<a id="sym-1798461"></a>

## Eigen::internal::LU_kernel_bmod::run

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_kernel_bmod.h, строка 100 · function

```
EIGEN_DONT_INLINE void Eigen::internal::LU_kernel_bmod::run(const Index,BlockScalarVector & dense,ScalarVector &,ScalarVector & lusup,Index & luptr,const Index lda,const Index nrow,IndexVector & lsub,const Index lptr,const Index no_zeros)
```

AST с фрагментами · строки 100–125

```
103 Операция — typedef typename ScalarVector::Scalar Scalar;
104 Операция — typedef typename IndexVector::Scalar StorageIndex;
105 Объявляет — Scalar f = dense(lsub(lptr + no_zeros));
106 Обновляет luptr операцией += с lda * no_zeros + no_zeros + 1
107 Объявляет — const Scalar* a(lusup.data() + luptr);
108 Объявляет — const StorageIndex* irow(lsub.data()+lptr + no_zeros + 1);
109 Объявляет — Index i = 0;
110 Цикл — for (; i+1 < nrow; i+=2)
112   Объявляет — Index i0 = *(irow++);
113   Объявляет — Index i1 = *(irow++);
114   Объявляет — Scalar a0 = *(a++);
115   Объявляет — Scalar a1 = *(a++);
116   Объявляет — Scalar d0 = dense.coeff(i0);
117   Объявляет — Scalar d1 = dense.coeff(i1);
118   Обновляет d0 операцией -= с f*a0
119   Обновляет d1 операцией -= с f*a1
120   Записывает в dense.coeffRef(i0) значение d0
121   Записывает в dense.coeffRef(i1) значение d1
123 Если (i<nrow)
124   Обновляет dense.coeffRef(*(irow++)) операцией -= с f * *(a++)
```

<a id="sym-1798462"></a>

## Eigen::internal::SparseLUImpl::panel_bmod

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_panel_bmod.h, строка 56 · function

```
void Eigen::internal::SparseLUImpl::panel_bmod(const Index m,const Index w,const Index jcol,const Index nseg,ScalarVector & dense,ScalarVector & tempv,IndexVector & segrep,IndexVector & repfnz,GlobalLU_t & glu)
```

AST · строки 56–217

```
61 Объявляет — Index ksub,jj,nextl_col;
62 Объявляет — Index fsupc, nsupc, nsupr, nrow;
63 Объявляет — Index krep, kfnz;
64 Объявляет — Index lptr;
65 Объявляет — Index luptr;
66 Объявляет — Index segsize,no_zeros ;
68 Объявляет — Index k = nseg - 1;
69 Объявляет — const Index PacketSize = internal::packet_traits<Scalar>::size;
71 Цикл — for (ksub = 0; ksub < nseg; ksub++)
78   Записывает в krep значение segrep(k)
78   Операция — k--
79   Записывает в fsupc значение glu.xsup(glu.supno(krep))
80   Записывает в nsupc значение krep - fsupc + 1
81   Записывает в nsupr значение glu.xlsub(fsupc+1) - glu.xlsub(fsupc)
82   Записывает в nrow значение nsupr - nsupc
83   Записывает в lptr значение glu.xlsub(fsupc)
86   Объявляет — Index u_rows = 0;
87   Объявляет — Index u_cols = 0;
88   Цикл — for (jj = jcol; jj < jcol + w; jj++)
90     Записывает в nextl_col значение (jj-jcol) * m
91     Объявляет — VectorBlock<IndexVector> repfnz_col(repfnz, nextl_col, m);
93     Записывает в kfnz значение repfnz_col(krep)
94     Если ( kfnz == emptyIdxLU )
95       Переходит к следующей итерации — continue;
97     Записывает в segsize значение krep - kfnz + 1
98     Операция — u_cols++
99     Записывает в u_rows значение (std::max)(segsize,u_rows)
102   Если (nsupc >= 2)
104     Объявляет — Index ldu = internal::first_multiple<Index>(u_rows, PacketSize);
105     Объявляет — Map<ScalarMatrix, Aligned, OuterStride<> > U(tempv.data(), u_rows, u_cols, OuterStride<>(ldu));
108     Объявляет — Index u_col = 0;
109     Цикл — for (jj = jcol; jj < jcol + w; jj++)
111       Записывает в nextl_col значение (jj-jcol) * m
112       Объявляет — VectorBlock<IndexVector> repfnz_col(repfnz, nextl_col, m);
113       Объявляет — VectorBlock<ScalarVector> dense_col(dense, nextl_col, m);
115       Записывает в kfnz значение repfnz_col(krep)
116       Если ( kfnz == emptyIdxLU )
117         Переходит к следующей итерации — continue;
119       Записывает в segsize значение krep - kfnz + 1
120       Записывает в luptr значение glu.xlusup(fsupc)
121       Записывает в no_zeros значение kfnz - fsupc
123       Объявляет — Index isub = lptr + no_zeros;
124       Объявляет — Index off = u_rows-segsize;
125       Цикл — for (Index i = 0; i < off; i++)
125         Записывает в U(i,u_col) значение 0
126       Цикл — for (Index i = 0; i < segsize; i++)
128         Объявляет — Index irow = glu.lsub(isub);
129         Записывает в U(i+off,u_col) значение dense_col(irow)
130         Операция — ++isub
132       Операция — u_col++
135     Записывает в luptr значение glu.xlusup(fsupc)
136     Объявляет — Index lda = glu.xlusup(fsupc+1) - glu.xlusup(fsupc);
137     Записывает в no_zeros значение (krep - u_rows + 1) - fsupc
138     Обновляет luptr операцией += с lda * no_zeros + no_zeros
139     Объявляет — MappedMatrixBlock A(glu.lusup.data()+luptr, u_rows, u_rows, OuterStride<>(lda) );
140     Записывает в U значение A.template triangularView<UnitLower>().solve(U)
143     Обновляет luptr операцией += с u_rows
144     Объявляет — MappedMatrixBlock B(glu.lusup.data()+luptr, nrow, u_rows, OuterStride<>(lda) );
145     Вызывает eigen_assert(tempv.size()>w*ldu + nrow*w + 1)
147     Объявляет — Index ldl = internal::first_multiple<Index>(nrow, PacketSize);
148     Объявляет — Index offset = (PacketSize-internal::first_default_aligned(B.data(), PacketSize)) % PacketSize;
149     Объявляет — MappedMatrixBlock L(tempv.data()+w*ldu+offset, nrow, u_cols, OuterStride<>(ldl));
151     Вызывает L.setZero()
152     Вызывает internal::sparselu_gemm<Scalar>(L.rows(), L.cols(), B.cols(), B.data(), B.outerStride(), U.data(), U.outerStride(), L.data(), L.outerStride())
155     Записывает в u_col значение 0
156     Цикл — for (jj = jcol; jj < jcol + w; jj++)
158       Записывает в nextl_col значение (jj-jcol) * m
159       Объявляет — VectorBlock<IndexVector> repfnz_col(repfnz, nextl_col, m);
160       Объявляет — VectorBlock<ScalarVector> dense_col(dense, nextl_col, m);
162       Записывает в kfnz значение repfnz_col(krep)
163       Если ( kfnz == emptyIdxLU )
164         Переходит к следующей итерации — continue;
166       Записывает в segsize значение krep - kfnz + 1
167       Записывает в no_zeros значение kfnz - fsupc
168       Объявляет — Index isub = lptr + no_zeros;
170       Объявляет — Index off = u_rows-segsize;
171       Цикл — for (Index i = 0; i < segsize; i++)
173         Объявляет — Index irow = glu.lsub(isub++);
174         Записывает в dense_col(irow) значение U.coeff(i+off,u_col)
175         Записывает в U.coeffRef(i+off,u_col) значение 0
179       Цикл — for (Index i = 0; i < nrow; i++)
181         Объявляет — Index irow = glu.lsub(isub++);
182         Обновляет dense_col(irow) операцией -= с L.coeff(i,u_col)
183         Записывает в L.coeffRef(i,u_col) значение 0
185       Операция — u_col++
188   Иначе
191     Цикл — for (jj = jcol; jj < jcol + w; jj++)
193       Записывает в nextl_col значение (jj-jcol) * m
194       Объявляет — VectorBlock<IndexVector> repfnz_col(repfnz, nextl_col, m);
195       Объявляет — VectorBlock<ScalarVector> dense_col(dense, nextl_col, m);
197       Записывает в kfnz значение repfnz_col(krep)
198       Если ( kfnz == emptyIdxLU )
199         Переходит к следующей итерации — continue;
201       Записывает в segsize значение krep - kfnz + 1
202       Записывает в luptr значение glu.xlusup(fsupc)
204       Объявляет — Index lda = glu.xlusup(fsupc+1)-glu.xlusup(fsupc);
208       Записывает в no_zeros значение kfnz - fsupc
209       Если (segsize==1)
209         Вызывает LU_kernel_bmod<1>::run(segsize, dense_col, tempv, glu.lusup, luptr, lda, nrow, glu.lsub, lptr, no_zeros)
210       Иначе
210         Если (segsize==2)
210           Вызывает LU_kernel_bmod<2>::run(segsize, dense_col, tempv, glu.lusup, luptr, lda, nrow, glu.lsub, lptr, no_zeros)
211         Иначе
211           Если (segsize==3)
211             Вызывает LU_kernel_bmod<3>::run(segsize, dense_col, tempv, glu.lusup, luptr, lda, nrow, glu.lsub, lptr, no_zeros)
212           Иначе
212             Вызывает LU_kernel_bmod<Dynamic>::run(segsize, dense_col, tempv, glu.lusup, luptr, lda, nrow, glu.lsub, lptr, no_zeros)
```

<a id="sym-1798463"></a>

## Eigen::internal::panel_dfs_traits::panel_dfs_traits

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_panel_dfs.h, строка 41 · function

```
Eigen::internal::panel_dfs_traits::panel_dfs_traits(Index jcol,StorageIndex * marker)
```

AST · строки 41–43

```
42 Инициализирует — : m_jcol(jcol), m_marker(marker)
43 Пустое тело функции.
```

<a id="sym-1798464"></a>

## Eigen::internal::panel_dfs_traits::update_segrep

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_panel_dfs.h, строка 44 · function

```
bool Eigen::internal::panel_dfs_traits::update_segrep(Index krep,StorageIndex jj)
```

AST · строки 44–52

```
46 Если (m_marker[krep]<m_jcol)
48   Записывает в m_marker[krep] значение jj
49   Возвращает true
51 Возвращает false
```

<a id="sym-1798465"></a>

## Eigen::internal::panel_dfs_traits::mem_expand

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_panel_dfs.h, строка 53 · function

```
void Eigen::internal::panel_dfs_traits::mem_expand(IndexVector &,Index,Index)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1798466"></a>

## Eigen::internal::SparseLUImpl::dfs_kernel

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_panel_dfs.h, строка 62 · function

```
void Eigen::internal::SparseLUImpl::dfs_kernel(const StorageIndex jj,IndexVector & perm_r,Index & nseg,IndexVector & panel_lsub,IndexVector & segrep,Ref<IndexVector> repfnz_col,IndexVector & xprune,Ref<IndexVector> marker,IndexVector & parent,IndexVector & xplore,GlobalLU_t & glu,Index & nextl_col,Index krow,Traits & traits)
```

AST · строки 62–180

```
70 Объявляет — StorageIndex kmark = marker(krow);
73 Записывает в marker(krow) значение jj
74 Объявляет — StorageIndex kperm = perm_r(krow);
75 Если (kperm == emptyIdxLU )
77   Записывает в panel_lsub(nextl_col++) значение StorageIndex(krow)
79   Вызывает traits.mem_expand(panel_lsub, nextl_col, kmark)
81 Иначе
86   Объявляет — StorageIndex krep = glu.xsup(glu.supno(kperm)+1) - 1;
88   Объявляет — StorageIndex myfnz = repfnz_col(krep);
90   Если (myfnz != emptyIdxLU )
93     Если (myfnz > kperm )
93       Записывает в repfnz_col(krep) значение kperm
96   Иначе
99     Объявляет — StorageIndex oldrep = emptyIdxLU;
100     Записывает в parent(krep) значение oldrep
101     Записывает в repfnz_col(krep) значение kperm
102     Объявляет — StorageIndex xdfs = glu.xlsub(krep);
103     Объявляет — Index maxdfs = xprune(krep);
105     Объявляет — StorageIndex kpar;
106     Тело цикла — do
109       Цикл с условием — while (xdfs < maxdfs)
111         Объявляет — StorageIndex kchild = glu.lsub(xdfs);
112         Операция — xdfs++
113         Объявляет — StorageIndex chmark = marker(kchild);
115         Если (chmark != jj )
117           Записывает в marker(kchild) значение jj
118           Объявляет — StorageIndex chperm = perm_r(kchild);
120           Если (chperm == emptyIdxLU)
123             Записывает в panel_lsub(nextl_col++) значение kchild
124             Вызывает traits.mem_expand(panel_lsub, nextl_col, chmark)
126           Иначе
131             Объявляет — StorageIndex chrep = glu.xsup(glu.supno(chperm)+1) - 1;
132             Записывает в myfnz значение repfnz_col(chrep)
134             Если (myfnz != emptyIdxLU)
136               Если (myfnz > chperm)
137                 Записывает в repfnz_col(chrep) значение chperm
139             Иначе
141               Записывает в xplore(krep) значение xdfs
142               Записывает в oldrep значение krep
143               Записывает в krep значение chrep
144               Записывает в parent(krep) значение oldrep
145               Записывает в repfnz_col(krep) значение chperm
146               Записывает в xdfs значение glu.xlsub(krep)
147               Записывает в maxdfs значение xprune(krep)
160       Если (traits.update_segrep(krep,jj))
163         Записывает в segrep(nseg) значение krep
164         Операция — ++nseg
168       Записывает в kpar значение parent(krep)
169       Если (kpar == emptyIdxLU)
170         Выходит из ближайшего цикла или switch — break;
171       Записывает в krep значение kpar
172       Записывает в xdfs значение xplore(krep)
173       Записывает в maxdfs значение xprune(krep)
106     Условие продолжения — (kpar != emptyIdxLU)
```

<a id="sym-1798467"></a>

## Eigen::internal::SparseLUImpl::panel_dfs

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_panel_dfs.h, строка 219 · function

```
void Eigen::internal::SparseLUImpl::panel_dfs(const Index m,const Index w,const Index jcol,MatrixType & A,IndexVector & perm_r,Index & nseg,ScalarVector & dense,IndexVector & panel_lsub,IndexVector & segrep,IndexVector & repfnz,IndexVector & xprune,IndexVector & marker,IndexVector & parent,IndexVector & xplore,GlobalLU_t & glu)
```

AST · строки 219–253

```
221 Объявляет — Index nextl_col;
224 Объявляет — VectorBlock<IndexVector> marker1(marker, m, m);
225 Записывает в nseg значение 0
227 Объявляет — panel_dfs_traits<IndexVector> traits(jcol, marker1.data());
230 Цикл — for (StorageIndex jj = StorageIndex(jcol); jj < jcol + w; jj++)
232   Записывает в nextl_col значение (jj - jcol) * m
234   Объявляет — VectorBlock<IndexVector> repfnz_col(repfnz, nextl_col, m);
235   Объявляет — VectorBlock<ScalarVector> dense_col(dense,nextl_col, m);
239   Цикл — for (typename MatrixType::InnerIterator it(A, jj); it; ++it)
241     Объявляет — Index krow = it.row();
242     Записывает в dense_col(krow) значение it.value()
244     Объявляет — StorageIndex kmark = marker(krow);
245     Если (kmark == jj)
246       Переходит к следующей итерации — continue;
248     Вызывает dfs_kernel(jj, perm_r, nseg, panel_lsub, segrep, repfnz_col, xprune, marker, parent, xplore, glu, nextl_col, krow, traits)
```

<a id="sym-1798468"></a>

## Eigen::internal::SparseLUImpl::pivotL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_pivotL.h, строка 60 · function

```
Index Eigen::internal::SparseLUImpl::pivotL(const Index jcol,const RealScalar & diagpivotthresh,IndexVector & perm_r,IndexVector & iperm_c,Index & pivrow,GlobalLU_t & glu)
```

AST · строки 60–132

```
63 Объявляет — Index fsupc = (glu.xsup)((glu.supno)(jcol));
64 Объявляет — Index nsupc = jcol - fsupc;
65 Объявляет — Index lptr = glu.xlsub(fsupc);
66 Объявляет — Index nsupr = glu.xlsub(fsupc+1) - lptr;
67 Объявляет — Index lda = glu.xlusup(fsupc+1) - glu.xlusup(fsupc);
68 Объявляет — Scalar* lu_sup_ptr = &(glu.lusup.data()[glu.xlusup(fsupc)]);
69 Объявляет — Scalar* lu_col_ptr = &(glu.lusup.data()[glu.xlusup(jcol)]);
70 Объявляет — StorageIndex* lsub_ptr = &(glu.lsub.data()[lptr]);
73 Объявляет — Index diagind = iperm_c(jcol);
74 Объявляет — RealScalar pivmax(-1.0);
75 Объявляет — Index pivptr = nsupc;
76 Объявляет — Index diag = emptyIdxLU;
77 Объявляет — RealScalar rtemp;
78 Объявляет — Index isub, icol, itemp, k;
79 Цикл — for (isub = nsupc; isub < nsupr; ++isub)
80   Объявляет — using std::abs;
81   Записывает в rtemp значение abs(lu_col_ptr[isub])
82   Если (rtemp > pivmax)
83     Записывает в pivmax значение rtemp
84     Записывает в pivptr значение isub
86   Если (lsub_ptr[isub] == diagind)
86     Записывает в diag значение isub
90 Если ( pivmax <= RealScalar(0.0) )
92   Записывает в pivrow значение pivmax < RealScalar(0.0) ? diagind : lsub_ptr[pivptr]
93   Записывает в perm_r(pivrow) значение StorageIndex(jcol)
94   Возвращает (jcol+1)
97 Объявляет — RealScalar thresh = diagpivotthresh * pivmax;
103 Если (diag >= 0 )
106   Объявляет — using std::abs;
107   Записывает в rtemp значение abs(lu_col_ptr[diag])
108   Если (rtemp != RealScalar(0.0) && rtemp >= thresh)
108     Записывает в pivptr значение diag
110 Записывает в pivrow значение lsub_ptr[pivptr]
114 Записывает в perm_r(pivrow) значение StorageIndex(jcol)
116 Если (pivptr != nsupc )
118   Вызывает std::swap( lsub_ptr[pivptr], lsub_ptr[nsupc] )
121   Цикл — for (icol = 0; icol <= nsupc; icol++)
123     Записывает в itemp значение pivptr + icol * lda
124     Вызывает std::swap(lu_sup_ptr[itemp], lu_sup_ptr[nsupc + icol * lda])
128 Объявляет — Scalar temp = Scalar(1.0) / lu_col_ptr[nsupc];
129 Цикл — for (k = nsupc+1; k < nsupr; k++)
130   Обновляет lu_col_ptr[k] операцией *= с temp
131 Возвращает 0
```

<a id="sym-1798469"></a>

## Eigen::internal::SparseLUImpl::pruneL

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_pruneL.h, строка 53 · function

```
void Eigen::internal::SparseLUImpl::pruneL(const Index jcol,const IndexVector & perm_r,const Index pivrow,const Index nseg,const IndexVector & segrep,BlockIndexVector repfnz,IndexVector & xprune,GlobalLU_t & glu)
```

AST · строки 53–131

```
57 Объявляет — Index jsupno = glu.supno(jcol);
58 Объявляет — Index i,irep,irep1;
59 Объявляет — bool movnum, do_prune = false;
60 Объявляет — Index kmin = 0, kmax = 0, minloc, maxloc,krow;
61 Цикл — for (i = 0; i < nseg; i++)
63   Записывает в irep значение segrep(i)
64   Записывает в irep1 значение irep + 1
65   Записывает в do_prune значение false
68   Если (repfnz(irep) == emptyIdxLU)
68     Переходит к следующей итерации — continue;
73   Если (glu.supno(irep) == glu.supno(irep1) )
73     Переходит к следующей итерации — continue;
76   Если (glu.supno(irep) != jsupno )
78     Если ( xprune (irep) >= glu.xlsub(irep1) )
80       Записывает в kmin значение glu.xlsub(irep)
81       Записывает в kmax значение glu.xlsub(irep1) - 1
82       Цикл — for (krow = kmin; krow <= kmax; krow++)
84         Если (glu.lsub(krow) == pivrow)
86           Записывает в do_prune значение true
87           Выходит из ближайшего цикла или switch — break;
92     Если (do_prune)
96       Записывает в movnum значение false
97       Если (irep == glu.xsup(glu.supno(irep)) )
98         Записывает в movnum значение true
100       Цикл с условием — while (kmin <= kmax)
102         Если (perm_r(glu.lsub(kmax)) == emptyIdxLU)
103           Операция — kmax--
104         Иначе
104           Если ( perm_r(glu.lsub(kmin)) != emptyIdxLU)
105             Операция — kmin++
106           Иначе
110             Вызывает std::swap(glu.lsub(kmin), glu.lsub(kmax))
116             Если (movnum)
118               Записывает в minloc значение glu.xlusup(irep) + ( kmin - glu.xlsub(irep) )
119               Записывает в maxloc значение glu.xlusup(irep) + ( kmax - glu.xlsub(irep) )
120               Вызывает std::swap(glu.lusup(minloc), glu.lusup(maxloc))
122             Операция — kmin++
123             Операция — kmax--
127       Записывает в xprune(irep) значение StorageIndex(kmin)
```

<a id="sym-1798470"></a>

## Eigen::internal::SparseLUImpl::relax_snode

Source/ThirdParty/Eigen/Eigen/src/SparseLU/SparseLU_relax_snode.h, строка 47 · function

```
void Eigen::internal::SparseLUImpl::relax_snode(const Index n,IndexVector & et,const Index relax_columns,IndexVector & descendants,IndexVector & relax_end)
```

AST · строки 47–78

```
51 Объявляет — Index parent;
52 Вызывает relax_end.setConstant(emptyIdxLU)
53 Вызывает descendants.setZero()
54 Цикл — for (Index j = 0; j < n; j++)
56   Записывает в parent значение et(j)
57   Если (parent != n)
58     Обновляет descendants(parent) операцией += с descendants(j) + 1
61 Объявляет — Index snode_start;
62 Цикл — for (Index j = 0; j < n; )
64   Записывает в parent значение et(j)
65   Записывает в snode_start значение j
66   Цикл с условием — while ( parent != n && descendants(parent) < relax_columns )
68     Записывает в j значение parent
69     Записывает в parent значение et(j)
72   Записывает в relax_end(snode_start) значение StorageIndex(j)
73   Операция — j++
75   Цикл с условием — while (descendants(j) != 0 && j < n)
75     Операция — j++
```

<a id="sym-1798471"></a>

## Eigen::SparseQR::SparseQR

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 107 · function

```
Eigen::SparseQR::SparseQR()
```

AST · строки 107–108

```
107 Инициализирует — : m_analysisIsok(false), m_lastError(""), m_useDefaultThreshold(true),m_isQSorted(false),m_isEtreeOk(false)
108 Пустое тело функции.
```

<a id="sym-1798472"></a>

## Eigen::SparseQR::SparseQR

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 116 · function

```
Eigen::SparseQR::SparseQR(const MatrixType & mat)
```

AST · строки 116–119

```
116 Инициализирует — : m_analysisIsok(false), m_lastError(""), m_useDefaultThreshold(true),m_isQSorted(false),m_isEtreeOk(false)
118 Вызывает compute(mat)
```

<a id="sym-1798473"></a>

## Eigen::SparseQR::compute

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 127 · function

```
void Eigen::SparseQR::compute(const MatrixType & mat)
```

AST · строки 127–131

```
129 Вызывает analyzePattern(mat)
130 Вызывает factorize(mat)
```

<a id="sym-1798474"></a>

## Eigen::SparseQR::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 132 · prototype

```
void Eigen::SparseQR::analyzePattern(const MatrixType & mat)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798489)

<a id="sym-1798475"></a>

## Eigen::SparseQR::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 133 · prototype

```
void Eigen::SparseQR::factorize(const MatrixType & mat)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798490)

<a id="sym-1798476"></a>

## Eigen::SparseQR::rows

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 137 · function

```
Index Eigen::SparseQR::rows() const
```

Возвращает результат m_pmat.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает m_pmat.rows()
```

<a id="sym-1798477"></a>

## Eigen::SparseQR::cols

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 141 · function

```
Index Eigen::SparseQR::cols() const
```

Возвращает результат m_pmat.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает m_pmat.cols()
```

<a id="sym-1798478"></a>

## Eigen::SparseQR::matrixR

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 156 · function

```
const QRMatrixType & Eigen::SparseQR::matrixR() const
```

Границы Ctags · строки 156–156

```
156 Возвращает m_R
```

<a id="sym-1798479"></a>

## Eigen::SparseQR::rank

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 162 · function

```
Index Eigen::SparseQR::rank() const
```

AST · строки 162–166

```
164 Вызывает eigen_assert(m_isInitialized && "The factorization should be called first, use compute()")
165 Возвращает m_nonzeropivots
```

<a id="sym-1798480"></a>

## Eigen::SparseQR::matrixQ

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 186 · function

```
SparseQRMatrixQReturnType<SparseQR> Eigen::SparseQR::matrixQ() const
```

AST · строки 186–187

```
187 Возвращает SparseQRMatrixQReturnType<SparseQR>(*this)
```

<a id="sym-1798481"></a>

## Eigen::SparseQR::colsPermutation

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 192 · function

```
const PermutationType & Eigen::SparseQR::colsPermutation() const
```

Границы Ctags · строки 192–196

```
194 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
195 Возвращает m_outputPerm_c
```

<a id="sym-1798482"></a>

## Eigen::SparseQR::lastErrorMessage

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 201 · function

```
std::string Eigen::SparseQR::lastErrorMessage() const
```

AST · строки 201–201

```
201 Возвращает m_lastError
```

<a id="sym-1798483"></a>

## Eigen::SparseQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 205 · function

```
bool Eigen::SparseQR::_solve_impl(const MatrixBase<Rhs> & B,MatrixBase<Dest> & dest) const
```

AST · строки 205–228

```
207 Вызывает eigen_assert(m_isInitialized && "The factorization should be called first, use compute()")
208 Вызывает eigen_assert(this->rows() == B.rows() && "SparseQR::solve() : invalid number of rows in the right hand side matrix")
210 Объявляет — Index rank = this->rank();
213 Объявляет — typename Dest::PlainObject y, b;
214 Записывает в y значение this->matrixQ().adjoint() * B
215 Записывает в b значение y
218 Вызывает y.resize((std::max<Index>)(cols(),y.rows()),y.cols())
219 Записывает в y.topRows(rank) значение this->matrixR().topLeftCorner(rank, rank).template triangularView<Upper>().solve(b.topRows(rank))
220 Вызывает y.bottomRows(y.rows()-rank).setZero()
223 Если (m_perm_c.size())
223   Записывает в dest значение colsPermutation() * y.topRows(cols())
224 Иначе
224   Записывает в dest значение y.topRows(cols())
226 Записывает в m_info значение Success
227 Возвращает true
```

<a id="sym-1798484"></a>

## Eigen::SparseQR::setPivotThreshold

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 235 · function

```
void Eigen::SparseQR::setPivotThreshold(const RealScalar & threshold)
```

AST · строки 235–239

```
237 Записывает в m_useDefaultThreshold значение false
238 Записывает в m_threshold значение threshold
```

<a id="sym-1798485"></a>

## Eigen::SparseQR::solve

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 246 · function

```
const Solve<SparseQR,Rhs> Eigen::SparseQR::solve(const MatrixBase<Rhs> & B) const
```

AST · строки 246–251

```
248 Вызывает eigen_assert(m_isInitialized && "The factorization should be called first, use compute()")
249 Вызывает eigen_assert(this->rows() == B.rows() && "SparseQR::solve() : invalid number of rows in the right hand side matrix")
250 Возвращает Solve<SparseQR, Rhs>(*this, B.derived())
```

<a id="sym-1798486"></a>

## Eigen::SparseQR::solve

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 253 · function

```
const Solve<SparseQR,Rhs> Eigen::SparseQR::solve(const SparseMatrixBase<Rhs> & B) const
```

AST · строки 253–258

```
255 Вызывает eigen_assert(m_isInitialized && "The factorization should be called first, use compute()")
256 Вызывает eigen_assert(this->rows() == B.rows() && "SparseQR::solve() : invalid number of rows in the right hand side matrix")
257 Возвращает Solve<SparseQR, Rhs>(*this, B.derived())
```

<a id="sym-1798487"></a>

## Eigen::SparseQR::info

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 268 · function

```
ComputationInfo Eigen::SparseQR::info() const
```

AST · строки 268–272

```
270 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
271 Возвращает m_info
```

<a id="sym-1798488"></a>

## Eigen::SparseQR::_sort_matrix_Q

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 276 · function

```
void Eigen::SparseQR::_sort_matrix_Q()
```

AST · строки 276–283

```
278 Если (this->m_isQSorted)
278   Завершает вызов без значения
280 Объявляет — SparseMatrix<Scalar, RowMajor, Index> mQrm(this->m_Q);
281 Записывает в this->m_Q значение mQrm
282 Записывает в this->m_isQSorted значение true
```

<a id="sym-1798489"></a>

## Eigen::SparseQR::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 320 · function

```
void Eigen::SparseQR::analyzePattern(const MatrixType & mat)
```

AST · строки 320–351

```
322 Вызывает eigen_assert(mat.isCompressed() && "SparseQR requires a sparse matrix in compressed mode. Call .makeCompressed() before passing it to SparseQR")
324 Объявляет — typename internal::conditional<MatrixType::IsRowMajor,QRMatrixType,const MatrixType&>::type matCpy(mat);
326 Объявляет — OrderingType ord;
327 Вызывает ord(matCpy, m_perm_c)
328 Объявляет — Index n = mat.cols();
329 Объявляет — Index m = mat.rows();
330 Объявляет — Index diagSize = (std::min)(m,n);
332 Если (!m_perm_c.size())
334   Вызывает m_perm_c.resize(n)
335   Вызывает m_perm_c.indices().setLinSpaced(n, 0,StorageIndex(n-1))
339 Записывает в m_outputPerm_c значение m_perm_c.inverse()
340 Вызывает internal::coletree(matCpy, m_etree, m_firstRowElt, m_outputPerm_c.indices().data())
341 Записывает в m_isEtreeOk значение true
343 Вызывает m_R.resize(m, n)
344 Вызывает m_Q.resize(m, diagSize)
347 Вызывает m_R.reserve(2*mat.nonZeros())
348 Вызывает m_Q.reserve(2*mat.nonZeros())
349 Вызывает m_hcoeffs.resize(diagSize)
350 Записывает в m_analysisIsok значение true
```

<a id="sym-1798490"></a>

## Eigen::SparseQR::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 361 · function

```
void Eigen::SparseQR::factorize(const MatrixType & mat)
```

AST · строки 361–610

```
363 Объявляет — using std::abs;
365 Вызывает eigen_assert(m_analysisIsok && "analyzePattern() should be called before this step")
366 Объявляет — StorageIndex m = StorageIndex(mat.rows());
367 Объявляет — StorageIndex n = StorageIndex(mat.cols());
368 Объявляет — StorageIndex diagSize = (std::min)(m,n);
369 Объявляет — IndexVector mark((std::max)(m,n));
369 Вызывает mark.setConstant(-1)
370 Объявляет — IndexVector Ridx(n), Qidx(m);
371 Объявляет — Index nzcolR, nzcolQ;
372 Объявляет — ScalarVector tval(m);
373 Объявляет — RealScalar pivotThreshold = m_threshold;
375 Вызывает m_R.setZero()
376 Вызывает m_Q.setZero()
377 Записывает в m_pmat значение mat
378 Если (!m_isEtreeOk)
380   Записывает в m_outputPerm_c значение m_perm_c.inverse()
381   Вызывает internal::coletree(m_pmat, m_etree, m_firstRowElt, m_outputPerm_c.indices().data())
382   Записывает в m_isEtreeOk значение true
385 Вызывает m_pmat.uncompress()
392 Объявляет — IndexVector originalOuterIndicesCpy;
393 Объявляет — const StorageIndex *originalOuterIndices = mat.outerIndexPtr();
394 Если (MatrixType::IsRowMajor)
396   Записывает в originalOuterIndicesCpy значение IndexVector::Map(m_pmat.outerIndexPtr(),n+1)
397   Записывает в originalOuterIndices значение originalOuterIndicesCpy.data()
400 Цикл — for (int i = 0; i < n; i++)
402   Объявляет — Index p = m_perm_c.size() ? m_perm_c.indices()(i) : i;
403   Записывает в m_pmat.outerIndexPtr()[p] значение originalOuterIndices[i]
404   Записывает в m_pmat.innerNonZeroPtr()[p] значение originalOuterIndices[i+1] - originalOuterIndices[i]
412 Если (m_useDefaultThreshold)
414   Объявляет — RealScalar max2Norm = 0.0;
415   Цикл — for (int j = 0; j < n; j++)
415     Записывает в max2Norm значение numext::maxi(max2Norm, m_pmat.col(j).norm())
416   Если (max2Norm==RealScalar(0))
417     Записывает в max2Norm значение RealScalar(1)
418   Записывает в pivotThreshold значение 20 * (m + n) * max2Norm * NumTraits<RealScalar>::epsilon()
422 Вызывает m_pivotperm.setIdentity(n)
424 Объявляет — StorageIndex nonzeroCol = 0;
425 Вызывает m_Q.startVec(0)
428 Цикл — for (StorageIndex col = 0; col < n; ++col)
430   Вызывает mark.setConstant(-1)
431   Вызывает m_R.startVec(col)
432   Записывает в mark(nonzeroCol) значение col
433   Записывает в Qidx(0) значение nonzeroCol
434   Записывает в nzcolR значение 0
434   Записывает в nzcolQ значение 1
435   Объявляет — bool found_diag = nonzeroCol>=m;
436   Вызывает tval.setZero()
442   Цикл — for (typename QRMatrixType::InnerIterator itp(m_pmat, col); itp || !found_diag; ++itp)
444     Объявляет — StorageIndex curIdx = nonzeroCol;
445     Если (itp)
445       Записывает в curIdx значение StorageIndex(itp.row())
446     Если (curIdx == nonzeroCol)
446       Записывает в found_diag значение true
449     Объявляет — StorageIndex st = m_firstRowElt(curIdx);
450     Если (st < 0 )
452       Записывает в m_lastError значение "Empty row found during numerical factorization"
453       Записывает в m_info значение InvalidInput
454       Завершает вызов без значения
458     Объявляет — Index bi = nzcolR;
459     Цикл — for (; mark(st) != col; st = m_etree(st))
461       Записывает в Ridx(nzcolR) значение st
462       Записывает в mark(st) значение col
463       Операция — nzcolR++
467     Объявляет — Index nt = nzcolR-bi;
468     Цикл — for(Index i = 0; i < nt/2; i++)
468       Вызывает std::swap(Ridx(bi+i), Ridx(nzcolR-i-1))
471     Если (itp)
471       Записывает в tval(curIdx) значение itp.value()
472     Иначе
472       Записывает в tval(curIdx) значение Scalar(0)
475     Если (curIdx > nonzeroCol && mark(curIdx) != col )
477       Записывает в Qidx(nzcolQ) значение curIdx
478       Записывает в mark(curIdx) значение col
479       Операция — nzcolQ++
484   Цикл — for (Index i = nzcolR-1; i >= 0; i--)
486     Объявляет — Index curIdx = Ridx(i);
489     Объявляет — Scalar tdot(0);
492     Записывает в tdot значение m_Q.col(curIdx).dot(tval)
494     Обновляет tdot операцией *= с m_hcoeffs(curIdx)
498     Цикл — for (typename QRMatrixType::InnerIterator itq(m_Q, curIdx); itq; ++itq)
499       Обновляет tval(itq.row()) операцией -= с itq.value() * tdot
502     Если (m_etree(Ridx(i)) == nonzeroCol)
504       Цикл — for (typename QRMatrixType::InnerIterator itq(m_Q, curIdx); itq; ++itq)
506         Объявляет — StorageIndex iQ = StorageIndex(itq.row());
507         Если (mark(iQ) != col)
509           Записывает в Qidx(nzcolQ++) значение iQ
510           Записывает в mark(iQ) значение col
516   Объявляет — Scalar tau = RealScalar(0);
517   Объявляет — RealScalar beta = 0;
519   Если (nonzeroCol < diagSize)
523     Объявляет — Scalar c0 = nzcolQ ? tval(Qidx(0)) : Scalar(0);
526     Объявляет — RealScalar sqrNorm = 0.;
527     Цикл — for (Index itq = 1; itq < nzcolQ; ++itq)
527       Обновляет sqrNorm операцией += с numext::abs2(tval(Qidx(itq)))
528     Если (sqrNorm == RealScalar(0) && numext::imag(c0) == RealScalar(0))
530       Записывает в beta значение numext::real(c0)
531       Записывает в tval(Qidx(0)) значение 1
533     Иначе
535       Объявляет — using std::sqrt;
536       Записывает в beta значение sqrt(numext::abs2(c0) + sqrNorm)
537       Если (numext::real(c0) >= RealScalar(0))
538         Записывает в beta значение -beta
539       Записывает в tval(Qidx(0)) значение 1
540       Цикл — for (Index itq = 1; itq < nzcolQ; ++itq)
541         Обновляет tval(Qidx(itq)) операцией /= с (c0 - beta)
542       Записывает в tau значение numext::conj((beta-c0) / beta)
548   Цикл — for (Index i = nzcolR-1; i >= 0; i--)
550     Объявляет — Index curIdx = Ridx(i);
551     Если (curIdx < nonzeroCol)
553       Записывает в m_R.insertBackByOuterInnerUnordered(col, curIdx) значение tval(curIdx)
554       Записывает в tval(curIdx) значение Scalar(0.)
558   Если (nonzeroCol < diagSize && abs(beta) >= pivotThreshold)
560     Записывает в m_R.insertBackByOuterInner(col, nonzeroCol) значение beta
562     Записывает в m_hcoeffs(nonzeroCol) значение tau
564     Цикл — for (Index itq = 0; itq < nzcolQ; ++itq)
566       Объявляет — Index iQ = Qidx(itq);
567       Записывает в m_Q.insertBackByOuterInnerUnordered(nonzeroCol,iQ) значение tval(iQ)
568       Записывает в tval(iQ) значение Scalar(0.)
570     Операция — nonzeroCol++
571     Если (nonzeroCol<diagSize)
572       Вызывает m_Q.startVec(nonzeroCol)
574   Иначе
577     Цикл — for (Index j = nonzeroCol; j < n-1; j++)
578       Вызывает std::swap(m_pivotperm.indices()(j), m_pivotperm.indices()[j+1])
581     Вызывает internal::coletree(m_pmat, m_etree, m_firstRowElt, m_pivotperm.indices().data())
582     Записывает в m_isEtreeOk значение false
586 Вызывает m_hcoeffs.tail(diagSize-nonzeroCol).setZero()
589 Вызывает m_Q.finalize()
590 Вызывает m_Q.makeCompressed()
591 Вызывает m_R.finalize()
592 Вызывает m_R.makeCompressed()
593 Записывает в m_isQSorted значение false
595 Записывает в m_nonzeropivots значение nonzeroCol
597 Если (nonzeroCol<n)
600   Объявляет — QRMatrixType tempR(m_R);
601   Записывает в m_R значение tempR * m_pivotperm
604   Записывает в m_outputPerm_c значение m_outputPerm_c * m_pivotperm
607 Записывает в m_isInitialized значение true
608 Записывает в m_factorizationIsok значение true
609 Записывает в m_info значение Success
```

<a id="sym-1798491"></a>

## Eigen::SparseQR_QProduct::SparseQR_QProduct

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 618 · function

```
Eigen::SparseQR_QProduct::SparseQR_QProduct(const SparseQRType & qr,const Derived & other,bool transpose)
```

AST · строки 618–619

```
618 Инициализирует — : m_qr(qr),m_other(other),m_transpose(transpose)
619 Пустое тело функции.
```

<a id="sym-1798492"></a>

## Eigen::SparseQR_QProduct::rows

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 620 · function

```
Index Eigen::SparseQR_QProduct::rows() const
```

AST · строки 620–620

```
620 Возвращает m_qr.matrixQ().rows()
```

<a id="sym-1798493"></a>

## Eigen::SparseQR_QProduct::cols

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 621 · function

```
Index Eigen::SparseQR_QProduct::cols() const
```

Возвращает результат m_other.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает m_other.cols()
```

<a id="sym-1798494"></a>

## Eigen::SparseQR_QProduct::evalTo

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 625 · function

```
void Eigen::SparseQR_QProduct::evalTo(DesType & res) const
```

AST · строки 625–666

```
627 Объявляет — Index m = m_qr.rows();
628 Объявляет — Index n = m_qr.cols();
629 Объявляет — Index diagSize = (std::min)(m,n);
630 Записывает в res значение m_other
631 Если (m_transpose)
633   Вызывает eigen_assert(m_qr.m_Q.rows() == m_other.rows() && "Non conforming object sizes")
635   Цикл — for(Index j = 0; j < res.cols(); j++)
636     Цикл — for (Index k = 0; k < diagSize; k++)
638       Объявляет — Scalar tau = Scalar(0);
639       Записывает в tau значение m_qr.m_Q.col(k).dot(res.col(j))
640       Если (tau==Scalar(0))
640         Переходит к следующей итерации — continue;
641       Записывает в tau значение tau * m_qr.m_hcoeffs(k)
642       Обновляет res.col(j) операцией -= с tau * m_qr.m_Q.col(k)
646 Иначе
648   Вызывает eigen_assert(m_qr.matrixQ().cols() == m_other.rows() && "Non conforming object sizes")
650   Вызывает res.conservativeResize(rows(), cols())
653   Цикл — for(Index j = 0; j < res.cols(); j++)
655     Объявляет — Index start_k = internal::is_identity<Derived>::value ? numext::mini(j,diagSize-1) : diagSize-1;
656     Цикл — for (Index k = start_k; k >=0; k--)
658       Объявляет — Scalar tau = Scalar(0);
659       Записывает в tau значение m_qr.m_Q.col(k).dot(res.col(j))
660       Если (tau==Scalar(0))
660         Переходит к следующей итерации — continue;
661       Записывает в tau значение tau * numext::conj(m_qr.m_hcoeffs(k))
662       Обновляет res.col(j) операцией -= с tau * m_qr.m_Q.col(k)
```

<a id="sym-1798495"></a>

## Eigen::SparseQRMatrixQReturnType::SparseQRMatrixQReturnType

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 682 · function

```
Eigen::SparseQRMatrixQReturnType::SparseQRMatrixQReturnType(const SparseQRType & qr)
```

AST · строки 682–682

```
682 Инициализирует — : m_qr(qr)
682 Пустое тело функции.
```

<a id="sym-1798496"></a>

## Eigen::SparseQRMatrixQReturnType::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 684 · function

```
SparseQR_QProduct<SparseQRType,Derived> Eigen::SparseQRMatrixQReturnType::operator *(const MatrixBase<Derived> & other)
```

AST · строки 684–687

```
686 Возвращает SparseQR_QProduct<SparseQRType,Derived>(m_qr,other.derived(),false)
```

<a id="sym-1798497"></a>

## Eigen::SparseQRMatrixQReturnType::adjoint

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 689 · function

```
SparseQRMatrixQTransposeReturnType<SparseQRType> Eigen::SparseQRMatrixQReturnType::adjoint() const
```

AST · строки 689–692

```
691 Возвращает SparseQRMatrixQTransposeReturnType<SparseQRType>(m_qr)
```

<a id="sym-1798498"></a>

## Eigen::SparseQRMatrixQReturnType::rows

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 693 · function

```
Index Eigen::SparseQRMatrixQReturnType::rows() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–693

```
693 Возвращает m_qr.rows()
```

<a id="sym-1798499"></a>

## Eigen::SparseQRMatrixQReturnType::cols

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 694 · function

```
Index Eigen::SparseQRMatrixQReturnType::cols() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает m_qr.rows()
```

<a id="sym-1798500"></a>

## Eigen::SparseQRMatrixQReturnType::transpose

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 696 · function

```
SparseQRMatrixQTransposeReturnType<SparseQRType> Eigen::SparseQRMatrixQReturnType::transpose() const
```

AST · строки 696–699

```
698 Возвращает SparseQRMatrixQTransposeReturnType<SparseQRType>(m_qr)
```

<a id="sym-1798501"></a>

## Eigen::SparseQRMatrixQTransposeReturnType::SparseQRMatrixQTransposeReturnType

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 707 · function

```
Eigen::SparseQRMatrixQTransposeReturnType::SparseQRMatrixQTransposeReturnType(const SparseQRType & qr)
```

AST · строки 707–707

```
707 Инициализирует — : m_qr(qr)
707 Пустое тело функции.
```

<a id="sym-1798502"></a>

## Eigen::SparseQRMatrixQTransposeReturnType::operator *

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 709 · function

```
SparseQR_QProduct<SparseQRType,Derived> Eigen::SparseQRMatrixQTransposeReturnType::operator *(const MatrixBase<Derived> & other)
```

AST · строки 709–712

```
711 Возвращает SparseQR_QProduct<SparseQRType,Derived>(m_qr,other.derived(), true)
```

<a id="sym-1798503"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 732 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 732–739

```
734 Объявляет — typename DstXprType::PlainObject idMat(src.rows(), src.cols());
735 Вызывает idMat.setIdentity()
737 Вызывает const_cast<SparseQRType *>(&src.m_qr)->_sort_matrix_Q()
738 Записывает в dst значение SparseQR_QProduct<SparseQRType, DstXprType>(src.m_qr, idMat, false)
```

<a id="sym-1798504"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseQR/SparseQR.h, строка 748 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 748–751

```
750 Записывает в dst значение src.m_qr.matrixQ() * DstXprType::Identity(src.m_qr.rows(), src.m_qr.rows())
```

<a id="sym-1798505"></a>

## std::deque::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 80 · function

```
EIGEN_STD_DEQUE_SPECIALIZATION_BODY void std::deque::resize(size_type new_size)
```

AST · строки 80–81

```
81 Вызывает resize(new_size, T())
```

<a id="sym-1798506"></a>

## std::deque::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 85 · function

```
void std::deque::resize(size_type new_size,const value_type & x)
```

AST · строки 85–91

```
87 Если (deque_base::size() < new_size)
88   Вызывает deque_base::_Insert_n(deque_base::end(), new_size - deque_base::size(), x)
89 Иначе
89   Если (new_size < deque_base::size())
90     Вызывает deque_base::erase(deque_base::begin() + new_size, deque_base::end())
```

<a id="sym-1798507"></a>

## std::deque::push_back

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 92 · function

```
void std::deque::push_back(const value_type & x)
```

Передаёт управление deque_base::push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 92–93

```
93 Вызывает deque_base::push_back(x)
```

<a id="sym-1798508"></a>

## std::deque::push_front

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 94 · function

```
void std::deque::push_front(const value_type & x)
```

Передаёт управление deque_base::push_front с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 94–95

```
95 Вызывает deque_base::push_front(x)
```

<a id="sym-1798509"></a>

## std::deque::insert

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 97 · function

```
iterator std::deque::insert(const_iterator position,const value_type & x)
```

Возвращает результат deque_base::insert с аргументами position,x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–98

```
98 Возвращает deque_base::insert(position,x)
```

<a id="sym-1798510"></a>

## std::deque::insert

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 99 · function

```
void std::deque::insert(const_iterator position,size_type new_size,const value_type & x)
```

Передаёт управление deque_base::insert с аргументами position, new_size, x. Сам вызов записан как отдельная инструкция.

AST · строки 99–100

```
100 Вызывает deque_base::insert(position, new_size, x)
```

<a id="sym-1798511"></a>

## std::deque::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdDeque.h, строка 103 · function

```
void std::deque::resize(size_type new_size,const value_type & x)
```

AST · строки 103–109

```
105 Если (new_size < deque_base::size())
106   Вызывает deque_base::erase(deque_base::begin() + new_size, deque_base::end())
107 Иначе
107   Если (new_size > deque_base::size())
108     Вызывает deque_base::insert(deque_base::end(), new_size - deque_base::size(), x)
```

<a id="sym-1798512"></a>

## std::list::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdList.h, строка 80 · function

```
EIGEN_STD_LIST_SPECIALIZATION_BODY void std::list::resize(size_type new_size)
```

AST · строки 80–81

```
81 Вызывает resize(new_size, T())
```

<a id="sym-1798513"></a>

## std::list::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdList.h, строка 83 · function

```
void std::list::resize(size_type new_size,const value_type & x)
```

AST · строки 83–89

```
85 Если (list_base::size() < new_size)
86   Вызывает list_base::insert(list_base::end(), new_size - list_base::size(), x)
87 Иначе
88   Цикл с условием — while (new_size < list_base::size())
88     Вызывает list_base::pop_back()
```

<a id="sym-1798514"></a>

## std::list::push_back

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdList.h, строка 93 · function

```
void std::list::push_back(const value_type & x)
```

Передаёт управление list_base::push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 93–94

```
94 Вызывает list_base::push_back(x)
```

<a id="sym-1798515"></a>

## std::list::insert

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdList.h, строка 96 · function

```
iterator std::list::insert(const_iterator position,const value_type & x)
```

Возвращает результат list_base::insert с аргументами position,x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–97

```
97 Возвращает list_base::insert(position,x)
```

<a id="sym-1798516"></a>

## std::list::insert

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdList.h, строка 98 · function

```
void std::list::insert(const_iterator position,size_type new_size,const value_type & x)
```

Передаёт управление list_base::insert с аргументами position, new_size, x. Сам вызов записан как отдельная инструкция.

AST · строки 98–99

```
99 Вызывает list_base::insert(position, new_size, x)
```

<a id="sym-1798517"></a>

## std::vector::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 80 · function

```
EIGEN_STD_VECTOR_SPECIALIZATION_BODY void std::vector::resize(size_type new_size)
```

AST · строки 80–81

```
81 Вызывает resize(new_size, T())
```

<a id="sym-1798518"></a>

## std::vector::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 85 · function

```
void std::vector::resize(size_type new_size,const value_type & x)
```

AST · строки 85–91

```
87 Если (vector_base::size() < new_size)
88   Вызывает vector_base::_Insert_n(vector_base::end(), new_size - vector_base::size(), x)
89 Иначе
89   Если (new_size < vector_base::size())
90     Вызывает vector_base::erase(vector_base::begin() + new_size, vector_base::end())
```

<a id="sym-1798519"></a>

## std::vector::push_back

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 92 · function

```
void std::vector::push_back(const value_type & x)
```

Передаёт управление vector_base::push_back с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 92–93

```
93 Вызывает vector_base::push_back(x)
```

<a id="sym-1798520"></a>

## std::vector::insert

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 95 · function

```
iterator std::vector::insert(const_iterator position,const value_type & x)
```

Возвращает результат vector_base::insert с аргументами position,x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–96

```
96 Возвращает vector_base::insert(position,x)
```

<a id="sym-1798521"></a>

## std::vector::insert

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 97 · function

```
void std::vector::insert(const_iterator position,size_type new_size,const value_type & x)
```

Передаёт управление vector_base::insert с аргументами position, new_size, x. Сам вызов записан как отдельная инструкция.

AST · строки 97–98

```
98 Вызывает vector_base::insert(position, new_size, x)
```

<a id="sym-1798522"></a>

## std::vector::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 102 · function

```
void std::vector::resize(size_type new_size,const value_type & x)
```

Передаёт управление vector_base::resize с аргументами new_size,x. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает vector_base::resize(new_size,x)
```

<a id="sym-1798523"></a>

## std::vector::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 108 · function

```
void std::vector::resize(size_type new_size,const value_type & x)
```

AST · строки 108–114

```
110 Если (new_size < vector_base::size())
111   Вызывает vector_base::_M_erase_at_end(this->_M_impl._M_start + new_size)
112 Иначе
113   Вызывает vector_base::insert(vector_base::end(), new_size - vector_base::size(), x)
```

<a id="sym-1798524"></a>

## std::vector::resize

Source/ThirdParty/Eigen/Eigen/src/StlSupport/StdVector.h, строка 118 · function

```
void std::vector::resize(size_type new_size,const value_type & x)
```

AST · строки 118–124

```
120 Если (new_size < vector_base::size())
121   Вызывает vector_base::erase(vector_base::begin() + new_size, vector_base::end())
122 Иначе
122   Если (new_size > vector_base::size())
123     Вызывает vector_base::insert(vector_base::end(), new_size - vector_base::size(), x)
```

<a id="sym-1798525"></a>

## Eigen::aligned_allocator_indirection::aligned_allocator_indirection

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 39 · function

```
Eigen::aligned_allocator_indirection::aligned_allocator_indirection()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1798526"></a>

## Eigen::aligned_allocator_indirection::aligned_allocator_indirection

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 40 · function

```
Eigen::aligned_allocator_indirection::aligned_allocator_indirection(const aligned_allocator_indirection &)
```

AST · строки 40–40

```
40 Инициализирует — : EIGEN_ALIGNED_ALLOCATOR<T>()
40 Пустое тело функции.
```

<a id="sym-1798527"></a>

## Eigen::aligned_allocator_indirection::aligned_allocator_indirection

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 41 · function

```
Eigen::aligned_allocator_indirection::aligned_allocator_indirection(const EIGEN_ALIGNED_ALLOCATOR<T> &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1798528"></a>

## Eigen::aligned_allocator_indirection::aligned_allocator_indirection

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 43 · function

```
Eigen::aligned_allocator_indirection::aligned_allocator_indirection(const aligned_allocator_indirection<U> &)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1798529"></a>

## Eigen::aligned_allocator_indirection::aligned_allocator_indirection

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 45 · function

```
Eigen::aligned_allocator_indirection::aligned_allocator_indirection(const EIGEN_ALIGNED_ALLOCATOR<U> &)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1798530"></a>

## Eigen::aligned_allocator_indirection::~aligned_allocator_indirection

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 46 · function

```
Eigen::aligned_allocator_indirection::~aligned_allocator_indirection()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1798531"></a>

## Eigen::internal::workaround_msvc_stl_support::workaround_msvc_stl_support

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 64 · function

```
Eigen::internal::workaround_msvc_stl_support::workaround_msvc_stl_support()
```

AST · строки 64–64

```
64 Инициализирует — : T()
64 Пустое тело функции.
```

<a id="sym-1798532"></a>

## Eigen::internal::workaround_msvc_stl_support::workaround_msvc_stl_support

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 65 · function

```
Eigen::internal::workaround_msvc_stl_support::workaround_msvc_stl_support(const T & other)
```

AST · строки 65–65

```
65 Инициализирует — : T(other)
65 Пустое тело функции.
```

<a id="sym-1798533"></a>

## Eigen::internal::workaround_msvc_stl_support::operator T&

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 66 · function

```
Eigen::internal::workaround_msvc_stl_support::operator T&()
```

Границы Ctags · строки 66–66

```
66 Возвращает *static_cast<T*>(this)
```

<a id="sym-1798534"></a>

## Eigen::internal::workaround_msvc_stl_support::operator const T&

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 67 · function

```
Eigen::internal::workaround_msvc_stl_support::operator const T&() const
```

Границы Ctags · строки 67–67

```
67 Возвращает *static_cast<const T*>(this)
```

<a id="sym-1798535"></a>

## Eigen::internal::workaround_msvc_stl_support::operator =

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 69 · function

```
T & Eigen::internal::workaround_msvc_stl_support::operator =(const OtherT & other)
```

Границы Ctags · строки 69–70

```
70 Вызывает T::operator=(other)
70 Возвращает *this
```

<a id="sym-1798536"></a>

## Eigen::internal::workaround_msvc_stl_support::operator =

Source/ThirdParty/Eigen/Eigen/src/StlSupport/details.h, строка 71 · function

```
workaround_msvc_stl_support & Eigen::internal::workaround_msvc_stl_support::operator =(const workaround_msvc_stl_support & other)
```

Границы Ctags · строки 71–72

```
72 Вызывает T::operator=(other)
72 Возвращает *this
```

<a id="sym-1798537"></a>

## Eigen::SluMatrix::SluMatrix

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 117 · function

```
Eigen::SluMatrix::SluMatrix()
```

AST · строки 117–120

```
119 Записывает в Store значение &storage
```

<a id="sym-1798538"></a>

## Eigen::SluMatrix::SluMatrix

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 122 · function

```
Eigen::SluMatrix::SluMatrix(const SluMatrix & other)
```

AST · строки 122–127

```
123 Инициализирует — : SuperMatrix(other)
125 Записывает в Store значение &storage
126 Записывает в storage значение other.storage
```

<a id="sym-1798539"></a>

## Eigen::SluMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 129 · function

```
SluMatrix & Eigen::SluMatrix::operator =(const SluMatrix & other)
```

Границы Ctags · строки 129–135

```
131 Вызывает SuperMatrix::operator=(static_cast<const SuperMatrix&>(other))
132 Записывает в Store значение &storage
133 Записывает в storage значение other.storage
134 Возвращает *this
```

<a id="sym-1798540"></a>

## Eigen::SluMatrix::setStorageType

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 145 · function

```
void Eigen::SluMatrix::setStorageType(Stype_t t)
```

AST · строки 145–155

```
147 Записывает в Stype значение t
148 Если (t==SLU_NC || t==SLU_NR || t==SLU_DN)
149   Записывает в Store значение &storage
150 Иначе
152   Вызывает eigen_assert(false && "storage type not supported")
153   Записывает в Store значение 0
```

<a id="sym-1798541"></a>

## Eigen::SluMatrix::setScalarType

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 158 · function

```
void Eigen::SluMatrix::setScalarType()
```

AST · строки 158–172

```
160 Если (internal::is_same<Scalar,float>::value)
161   Записывает в Dtype значение SLU_S
162 Иначе
162   Если (internal::is_same<Scalar,double>::value)
163     Записывает в Dtype значение SLU_D
164   Иначе
164     Если (internal::is_same<Scalar,std::complex<float> >::value)
165       Записывает в Dtype значение SLU_C
166     Иначе
166       Если (internal::is_same<Scalar,std::complex<double> >::value)
167         Записывает в Dtype значение SLU_Z
168       Иначе
170         Вызывает eigen_assert(false && "Scalar type not supported by SuperLU")
```

<a id="sym-1798542"></a>

## Eigen::SluMatrix::Map

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 175 · function

```
SluMatrix Eigen::SluMatrix::Map(MatrixBase<MatrixType> & _mat)
```

AST · строки 175–190

```
177 Операция — MatrixType& mat(_mat.derived())
178 Вызывает eigen_assert( ((MatrixType::Flags&RowMajorBit)!=RowMajorBit) && "row-major dense matrices are not supported by SuperLU")
179 Объявляет — SluMatrix res;
180 Вызывает res.setStorageType(SLU_DN)
181 Вызывает res.setScalarType<typename MatrixType::Scalar>()
182 Записывает в res.Mtype значение SLU_GE
184 Записывает в res.nrow значение internal::convert_index<int>(mat.rows())
185 Записывает в res.ncol значение internal::convert_index<int>(mat.cols())
187 Записывает в res.storage.lda значение internal::convert_index<int>(MatrixType::IsVectorAtCompileTime ? mat.size() : mat.outerStride())
188 Записывает в res.storage.values значение (void*)(mat.data())
189 Возвращает res
```

<a id="sym-1798543"></a>

## Eigen::SluMatrix::Map

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 193 · function

```
SluMatrix Eigen::SluMatrix::Map(SparseMatrixBase<MatrixType> & a_mat)
```

AST · строки 193–228

```
195 Операция — MatrixType &mat(a_mat.derived())
196 Объявляет — SluMatrix res;
197 Если ((MatrixType::Flags&RowMajorBit)==RowMajorBit)
199   Вызывает res.setStorageType(SLU_NR)
200   Записывает в res.nrow значение internal::convert_index<int>(mat.cols())
201   Записывает в res.ncol значение internal::convert_index<int>(mat.rows())
203 Иначе
205   Вызывает res.setStorageType(SLU_NC)
206   Записывает в res.nrow значение internal::convert_index<int>(mat.rows())
207   Записывает в res.ncol значение internal::convert_index<int>(mat.cols())
210 Записывает в res.Mtype значение SLU_GE
212 Записывает в res.storage.nnz значение internal::convert_index<int>(mat.nonZeros())
213 Записывает в res.storage.values значение mat.valuePtr()
214 Записывает в res.storage.innerInd значение mat.innerIndexPtr()
215 Записывает в res.storage.outerInd значение mat.outerIndexPtr()
217 Вызывает res.setScalarType<typename MatrixType::Scalar>()
220 Если (int(MatrixType::Flags) & int(Upper))
221   Записывает в res.Mtype значение SLU_TRU
222 Если (int(MatrixType::Flags) & int(Lower))
223   Записывает в res.Mtype значение SLU_TRL
225 Вызывает eigen_assert(((int(MatrixType::Flags) & int(SelfAdjoint))==0) && "SelfAdjoint matrix shape not supported by SuperLU")
227 Возвращает res
```

<a id="sym-1798544"></a>

## Eigen::SluMatrixMapHelper::run

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 235 · function

```
void Eigen::SluMatrixMapHelper::run(MatrixType & mat,SluMatrix & res)
```

AST · строки 235–247

```
237 Вызывает eigen_assert( ((Options&RowMajor)!=RowMajor) && "row-major dense matrices is not supported by SuperLU")
238 Вызывает res.setStorageType(SLU_DN)
239 Вызывает res.setScalarType<Scalar>()
240 Записывает в res.Mtype значение SLU_GE
242 Записывает в res.nrow значение mat.rows()
243 Записывает в res.ncol значение mat.cols()
245 Записывает в res.storage.lda значение mat.outerStride()
246 Записывает в res.storage.values значение mat.data()
```

<a id="sym-1798545"></a>

## Eigen::SluMatrixMapHelper::run

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 254 · function

```
void Eigen::SluMatrixMapHelper::run(MatrixType & mat,SluMatrix & res)
```

AST · строки 254–285

```
256 Если ((MatrixType::Flags&RowMajorBit)==RowMajorBit)
258   Вызывает res.setStorageType(SLU_NR)
259   Записывает в res.nrow значение mat.cols()
260   Записывает в res.ncol значение mat.rows()
262 Иначе
264   Вызывает res.setStorageType(SLU_NC)
265   Записывает в res.nrow значение mat.rows()
266   Записывает в res.ncol значение mat.cols()
269 Записывает в res.Mtype значение SLU_GE
271 Записывает в res.storage.nnz значение mat.nonZeros()
272 Записывает в res.storage.values значение mat.valuePtr()
273 Записывает в res.storage.innerInd значение mat.innerIndexPtr()
274 Записывает в res.storage.outerInd значение mat.outerIndexPtr()
276 Вызывает res.setScalarType<typename MatrixType::Scalar>()
279 Если (MatrixType::Flags & Upper)
280   Записывает в res.Mtype значение SLU_TRU
281 Если (MatrixType::Flags & Lower)
282   Записывает в res.Mtype значение SLU_TRL
284 Вызывает eigen_assert(((MatrixType::Flags & SelfAdjoint)==0) && "SelfAdjoint matrix shape not supported by SuperLU")
```

<a id="sym-1798546"></a>

## Eigen::internal::asSluMatrix

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 291 · function

```
SluMatrix Eigen::internal::asSluMatrix(MatrixType & mat)
```

Возвращает результат SluMatrix::Map с аргументами mat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает SluMatrix::Map(mat)
```

<a id="sym-1798547"></a>

## Eigen::internal::map_superlu

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 298 · function

```
MappedSparseMatrix<Scalar,Flags,Index> Eigen::internal::map_superlu(SluMatrix & sluMat)
```

AST · строки 298–308

```
300 Вызывает eigen_assert(((Flags&RowMajor)==RowMajor && sluMat.Stype == SLU_NR) || ((Flags&ColMajor)==ColMajor && sluMat.Stype == SLU_NC))
303 Объявляет — Index outerSize = (Flags&RowMajor)==RowMajor ? sluMat.ncol : sluMat.nrow;
305 Возвращает MappedSparseMatrix<Scalar,Flags,Index>( sluMat.nrow, sluMat.ncol, sluMat.storage.outerInd[outerSize], sluMat.storage.outerInd, sluMat.storage.innerInd, reinterpret_cast<Scalar*>(sluMat.storage.values) )
```

<a id="sym-1798548"></a>

## Eigen::SuperLUBase::SuperLUBase

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 340 · function

```
Eigen::SuperLUBase::SuperLUBase()
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1798549"></a>

## Eigen::SuperLUBase::~SuperLUBase

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 342 · function

```
Eigen::SuperLUBase::~SuperLUBase()
```

Передаёт управление clearFactors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает clearFactors()
```

<a id="sym-1798550"></a>

## Eigen::SuperLUBase::rows

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 347 · function

```
Index Eigen::SuperLUBase::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает m_matrix.rows()
```

<a id="sym-1798551"></a>

## Eigen::SuperLUBase::cols

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 348 · function

```
Index Eigen::SuperLUBase::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает m_matrix.cols()
```

<a id="sym-1798552"></a>

## Eigen::SuperLUBase::options

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 351 · function

```
superlu_options_t & Eigen::SuperLUBase::options()
```

Границы Ctags · строки 351–351

```
351 Возвращает m_sluOptions
```

<a id="sym-1798553"></a>

## Eigen::SuperLUBase::info

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 358 · function

```
ComputationInfo Eigen::SuperLUBase::info() const
```

AST · строки 358–362

```
360 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
361 Возвращает m_info
```

<a id="sym-1798554"></a>

## Eigen::SuperLUBase::compute

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 365 · function

```
void Eigen::SuperLUBase::compute(const MatrixType & matrix)
```

AST · строки 365–369

```
367 Вызывает derived().analyzePattern(matrix)
368 Вызывает derived().factorize(matrix)
```

<a id="sym-1798555"></a>

## Eigen::SuperLUBase::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 377 · function

```
void Eigen::SuperLUBase::analyzePattern(const MatrixType &)
```

AST · строки 377–383

```
379 Записывает в m_isInitialized значение true
380 Записывает в m_info значение Success
381 Записывает в m_analysisIsOk значение true
382 Записывает в m_factorizationIsOk значение false
```

<a id="sym-1798556"></a>

## Eigen::SuperLUBase::dumpMemory

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 386 · function

```
void Eigen::SuperLUBase::dumpMemory(Stream &)
```

AST · строки 386–387

```
387 Пустое тело функции.
```

<a id="sym-1798557"></a>

## Eigen::SuperLUBase::initFactorization

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 391 · function

```
void Eigen::SuperLUBase::initFactorization(const MatrixType & a)
```

AST · строки 391–418

```
393 Вызывает set_default_options(&this->m_sluOptions)
395 Объявляет — const Index size = a.rows();
396 Записывает в m_matrix значение a
398 Записывает в m_sluA значение internal::asSluMatrix(m_matrix)
399 Вызывает clearFactors()
401 Вызывает m_p.resize(size)
402 Вызывает m_q.resize(size)
403 Вызывает m_sluRscale.resize(size)
404 Вызывает m_sluCscale.resize(size)
405 Вызывает m_sluEtree.resize(size)
408 Вызывает m_sluB.setStorageType(SLU_DN)
409 Вызывает m_sluB.setScalarType<Scalar>()
410 Записывает в m_sluB.Mtype значение SLU_GE
411 Записывает в m_sluB.storage.values значение 0
412 Записывает в m_sluB.nrow значение 0
413 Записывает в m_sluB.ncol значение 0
414 Записывает в m_sluB.storage.lda значение internal::convert_index<int>(size)
415 Записывает в m_sluX значение m_sluB
417 Записывает в m_extractedDataAreDirty значение true
```

<a id="sym-1798558"></a>

## Eigen::SuperLUBase::init

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 420 · function

```
void Eigen::SuperLUBase::init()
```

AST · строки 420–426

```
422 Записывает в m_info значение InvalidInput
423 Записывает в m_isInitialized значение false
424 Записывает в m_sluL.Store значение 0
425 Записывает в m_sluU.Store значение 0
```

<a id="sym-1798559"></a>

## Eigen::SuperLUBase::extractData

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 428 · prototype

```
void Eigen::SuperLUBase::extractData() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798577)

<a id="sym-1798560"></a>

## Eigen::SuperLUBase::clearFactors

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 430 · function

```
void Eigen::SuperLUBase::clearFactors()
```

AST · строки 430–442

```
432 Если (m_sluL.Store)
433   Вызывает Destroy_SuperNode_Matrix(&m_sluL)
434 Если (m_sluU.Store)
435   Вызывает Destroy_CompCol_Matrix(&m_sluU)
437 Записывает в m_sluL.Store значение 0
438 Записывает в m_sluU.Store значение 0
440 Вызывает memset(&m_sluL,0,sizeof m_sluL)
441 Вызывает memset(&m_sluU,0,sizeof m_sluU)
```

<a id="sym-1798561"></a>

## Eigen::SuperLUBase::SuperLUBase

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 467 · function

```
Eigen::SuperLUBase::SuperLUBase(SuperLUBase &)
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-1798562"></a>

## Eigen::SuperLU::SuperLU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 506 · function

```
Eigen::SuperLU::SuperLU()
```

AST · строки 506–506

```
506 Инициализирует — : Base()
506 Вызывает init()
```

<a id="sym-1798563"></a>

## Eigen::SuperLU::SuperLU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 508 · function

```
Eigen::SuperLU::SuperLU(const MatrixType & matrix)
```

AST · строки 508–512

```
508 Инициализирует — : Base()
510 Вызывает init()
511 Вызывает Base::compute(matrix)
```

<a id="sym-1798564"></a>

## Eigen::SuperLU::~SuperLU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 514 · function

```
Eigen::SuperLU::~SuperLU()
```

AST · строки 514–516

```
515 Пустое тело функции.
```

<a id="sym-1798565"></a>

## Eigen::SuperLU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 524 · function

```
void Eigen::SuperLU::analyzePattern(const MatrixType & matrix)
```

AST · строки 524–529

```
526 Записывает в m_info значение InvalidInput
527 Записывает в m_isInitialized значение false
528 Вызывает Base::analyzePattern(matrix)
```

<a id="sym-1798566"></a>

## Eigen::SuperLU::factorize

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 537 · prototype

```
void Eigen::SuperLU::factorize(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798575)

Комментарий исходника

```
Performs a numeric decomposition of \a matrix

The given matrix must has the same sparcity than the matrix on which the symbolic decomposition has been performed.

\sa analyzePattern()
```

<a id="sym-1798567"></a>

## Eigen::SuperLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 541 · prototype

```
void Eigen::SuperLU::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798576)

Комментарий исходника

```
\internal
```

<a id="sym-1798568"></a>

## Eigen::SuperLU::matrixL

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 543 · function

```
const LMatrixType & Eigen::SuperLU::matrixL() const
```

Границы Ctags · строки 543–547

```
545 Если (m_extractedDataAreDirty)
545   Вызывает this->extractData()
546 Возвращает m_l
```

<a id="sym-1798569"></a>

## Eigen::SuperLU::matrixU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 549 · function

```
const UMatrixType & Eigen::SuperLU::matrixU() const
```

Границы Ctags · строки 549–553

```
551 Если (m_extractedDataAreDirty)
551   Вызывает this->extractData()
552 Возвращает m_u
```

<a id="sym-1798570"></a>

## Eigen::SuperLU::permutationP

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 555 · function

```
const IntColVectorType & Eigen::SuperLU::permutationP() const
```

Границы Ctags · строки 555–559

```
557 Если (m_extractedDataAreDirty)
557   Вызывает this->extractData()
558 Возвращает m_p
```

<a id="sym-1798571"></a>

## Eigen::SuperLU::permutationQ

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 561 · function

```
const IntRowVectorType & Eigen::SuperLU::permutationQ() const
```

Границы Ctags · строки 561–565

```
563 Если (m_extractedDataAreDirty)
563   Вызывает this->extractData()
564 Возвращает m_q
```

<a id="sym-1798572"></a>

## Eigen::SuperLU::determinant

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 567 · prototype

```
Scalar Eigen::SuperLU::determinant() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798578)

<a id="sym-1798573"></a>

## Eigen::SuperLU::init

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 596 · function

```
void Eigen::SuperLU::init()
```

AST · строки 596–605

```
598 Вызывает Base::init()
600 Вызывает set_default_options(&this->m_sluOptions)
601 Записывает в m_sluOptions.PrintStat значение NO
602 Записывает в m_sluOptions.ConditionNumber значение NO
603 Записывает в m_sluOptions.Trans значение NOTRANS
604 Записывает в m_sluOptions.ColPerm значение COLAMD
```

<a id="sym-1798574"></a>

## Eigen::SuperLU::SuperLU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 609 · function

```
Eigen::SuperLU::SuperLU(SuperLU &)
```

AST · строки 609–609

```
609 Пустое тело функции.
```

<a id="sym-1798575"></a>

## Eigen::SuperLU::factorize

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 613 · function

```
void Eigen::SuperLU::factorize(const MatrixType & a)
```

AST · строки 613–645

```
615 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
616 Если (!m_analysisIsOk)
618   Записывает в m_info значение InvalidInput
619   Завершает вызов без значения
622 Вызывает this->initFactorization(a)
624 Записывает в m_sluOptions.ColPerm значение COLAMD
625 Объявляет — int info = 0;
626 Объявляет — RealScalar recip_pivot_growth, rcond;
627 Объявляет — RealScalar ferr, berr;
629 Вызывает StatInit(&m_sluStat)
630 Вызывает SuperLU_gssvx(&m_sluOptions, &m_sluA, m_q.data(), m_p.data(), &m_sluEtree[0], &m_sluEqued, &m_sluRscale[0], &m_sluCscale[0], &m_sluL, &m_sluU, NULL, 0, &m_sluB, &m_sluX, &recip_pivot_growth, &rcond, &ferr, &berr, &m_sluStat, &info, Scalar())
638 Вызывает StatFree(&m_sluStat)
640 Записывает в m_extractedDataAreDirty значение true
643 Записывает в m_info значение info == 0 ? Success : NumericalIssue
644 Записывает в m_factorizationIsOk значение true
```

<a id="sym-1798576"></a>

## Eigen::SuperLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 649 · function

```
void Eigen::SuperLU::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & x) const
```

AST · строки 649–696

```
651 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or analyzePattern()/factorize()")
653 Объявляет — const Index rhsCols = b.cols();
654 Вызывает eigen_assert(m_matrix.rows()==b.rows())
656 Записывает в m_sluOptions.Trans значение NOTRANS
657 Записывает в m_sluOptions.Fact значение FACTORED
658 Записывает в m_sluOptions.IterRefine значение NOREFINE
661 Вызывает m_sluFerr.resize(rhsCols)
662 Вызывает m_sluBerr.resize(rhsCols)
664 Объявляет — Ref<const Matrix<typename Rhs::Scalar,Dynamic,Dynamic,ColMajor> > b_ref(b);
665 Объявляет — Ref<const Matrix<typename Dest::Scalar,Dynamic,Dynamic,ColMajor> > x_ref(x);
667 Записывает в m_sluB значение SluMatrix::Map(b_ref.const_cast_derived())
668 Записывает в m_sluX значение SluMatrix::Map(x_ref.const_cast_derived())
670 Объявляет — typename Rhs::PlainObject b_cpy;
671 Если (m_sluEqued!='N')
673   Записывает в b_cpy значение b
674   Записывает в m_sluB значение SluMatrix::Map(b_cpy.const_cast_derived())
677 Вызывает StatInit(&m_sluStat)
678 Объявляет — int info = 0;
679 Объявляет — RealScalar recip_pivot_growth, rcond;
680 Вызывает SuperLU_gssvx(&m_sluOptions, &m_sluA, m_q.data(), m_p.data(), &m_sluEtree[0], &m_sluEqued, &m_sluRscale[0], &m_sluCscale[0], &m_sluL, &m_sluU, NULL, 0, &m_sluB, &m_sluX, &recip_pivot_growth, &rcond, &m_sluFerr[0], &m_sluBerr[0], &m_sluStat, &info, Scalar())
690 Вызывает StatFree(&m_sluStat)
692 Если (x.derived().data() != x_ref.data())
693   Записывает в x значение x_ref
695 Записывает в m_info значение info==0 ? Success : NumericalIssue
```

<a id="sym-1798577"></a>

## Eigen::SuperLUBase::extractData

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 706 · function

```
void Eigen::SuperLUBase::extractData() const
```

AST · строки 706–789

```
708 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for extracting factors, you must first call either compute() or analyzePattern()/factorize()")
709 Если (m_extractedDataAreDirty)
711   Объявляет — int upper;
712   Объявляет — int fsupc, istart, nsupr;
713   Объявляет — int lastl = 0, lastu = 0;
714   Объявляет — SCformat *Lstore = static_cast<SCformat*>(m_sluL.Store);
715   Объявляет — NCformat *Ustore = static_cast<NCformat*>(m_sluU.Store);
716   Объявляет — Scalar *SNptr;
718   Объявляет — const Index size = m_matrix.rows();
719   Вызывает m_l.resize(size,size)
720   Вызывает m_l.resizeNonZeros(Lstore->nnz)
721   Вызывает m_u.resize(size,size)
722   Вызывает m_u.resizeNonZeros(Ustore->nnz)
724   Объявляет — int* Lcol = m_l.outerIndexPtr();
725   Объявляет — int* Lrow = m_l.innerIndexPtr();
726   Объявляет — Scalar* Lval = m_l.valuePtr();
728   Объявляет — int* Ucol = m_u.outerIndexPtr();
729   Объявляет — int* Urow = m_u.innerIndexPtr();
730   Объявляет — Scalar* Uval = m_u.valuePtr();
732   Записывает в Ucol[0] значение 0
733   Записывает в Ucol[0] значение 0
736   Цикл — for (int k = 0; k <= Lstore->nsuper; ++k)
738     Записывает в fsupc значение L_FST_SUPC(k)
739     Записывает в istart значение L_SUB_START(fsupc)
740     Записывает в nsupr значение L_SUB_START(fsupc+1) - istart
741     Записывает в upper значение 1
744     Цикл — for (int j = fsupc; j < L_FST_SUPC(k+1); ++j)
746       Записывает в SNptr значение &((Scalar*)Lstore->nzval)[L_NZ_START(j)]
749       Цикл — for (int i = U_NZ_START(j); i < U_NZ_START(j+1); ++i)
751         Записывает в Uval[lastu] значение ((Scalar*)Ustore->nzval)[i]
753         Если (Uval[lastu] != 0.0)
754           Записывает в Urow[lastu++] значение U_SUB(i)
756       Цикл — for (int i = 0; i < upper; ++i)
759         Записывает в Uval[lastu] значение SNptr[i]
761         Если (Uval[lastu] != 0.0)
762           Записывает в Urow[lastu++] значение L_SUB(istart+i)
764       Записывает в Ucol[j+1] значение lastu
767       Записывает в Lval[lastl] значение 1.0
768       Записывает в Lrow[lastl++] значение L_SUB(istart + upper - 1)
769       Цикл — for (int i = upper; i < nsupr; ++i)
771         Записывает в Lval[lastl] значение SNptr[i]
773         Если (Lval[lastl] != 0.0)
774           Записывает в Lrow[lastl++] значение L_SUB(istart+i)
776       Записывает в Lcol[j+1] значение lastl
778       Операция — ++upper
784   Вызывает m_l.resizeNonZeros(lastl)
785   Вызывает m_u.resizeNonZeros(lastu)
787   Записывает в m_extractedDataAreDirty значение false
```

<a id="sym-1798578"></a>

## Eigen::SuperLU::determinant

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 792 · function

```
SuperLU<MatrixType>::Scalar Eigen::SuperLU::determinant() const
```

AST · строки 792–816

```
794 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for computing the determinant, you must first call either compute() or analyzePattern()/factorize()")
796 Если (m_extractedDataAreDirty)
797   Вызывает this->extractData()
799 Объявляет — Scalar det = Scalar(1);
800 Цикл — for (int j=0; j<m_u.cols(); ++j)
802   Если (m_u.outerIndexPtr()[j+1]-m_u.outerIndexPtr()[j] > 0)
804     Объявляет — int lastId = m_u.outerIndexPtr()[j+1]-1;
805     Вызывает eigen_assert(m_u.innerIndexPtr()[lastId]<=j)
806     Если (m_u.innerIndexPtr()[lastId]==j)
807       Обновляет det операцией *= с m_u.valuePtr()[lastId]
810 Если (PermutationMap(m_p.data(),m_p.size()).determinant()*PermutationMap(m_q.data(),m_q.size()).determinant()<0)
811   Записывает в det значение -det
812 Если (m_sluEqued!='N')
813   Возвращает det/m_sluRscale.prod()/m_sluCscale.prod()
814 Иначе
815   Возвращает det
```

<a id="sym-1798579"></a>

## Eigen::SuperILU::SuperILU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 852 · function

```
Eigen::SuperILU::SuperILU()
```

AST · строки 852–852

```
852 Инициализирует — : Base()
852 Вызывает init()
```

<a id="sym-1798580"></a>

## Eigen::SuperILU::SuperILU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 854 · function

```
Eigen::SuperILU::SuperILU(const MatrixType & matrix)
```

AST · строки 854–858

```
854 Инициализирует — : Base()
856 Вызывает init()
857 Вызывает Base::compute(matrix)
```

<a id="sym-1798581"></a>

## Eigen::SuperILU::~SuperILU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 860 · function

```
Eigen::SuperILU::~SuperILU()
```

AST · строки 860–862

```
861 Пустое тело функции.
```

<a id="sym-1798582"></a>

## Eigen::SuperILU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 870 · function

```
void Eigen::SuperILU::analyzePattern(const MatrixType & matrix)
```

Передаёт управление Base::analyzePattern с аргументами matrix. Сам вызов записан как отдельная инструкция.

AST · строки 870–873

```
872 Вызывает Base::analyzePattern(matrix)
```

<a id="sym-1798583"></a>

## Eigen::SuperILU::factorize

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 881 · prototype

```
void Eigen::SuperILU::factorize(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798587)

Комментарий исходника

```
Performs a numeric decomposition of \a matrix

The given matrix must has the same sparcity than the matrix on which the symbolic decomposition has been performed.

\sa analyzePattern()
```

<a id="sym-1798584"></a>

## Eigen::SuperILU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 886 · prototype

```
void Eigen::SuperILU::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798588)

Комментарий исходника

```
\internal
```

<a id="sym-1798585"></a>

## Eigen::SuperILU::init

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 916 · function

```
void Eigen::SuperILU::init()
```

AST · строки 916–933

```
918 Вызывает Base::init()
920 Вызывает ilu_set_default_options(&m_sluOptions)
921 Записывает в m_sluOptions.PrintStat значение NO
922 Записывает в m_sluOptions.ConditionNumber значение NO
923 Записывает в m_sluOptions.Trans значение NOTRANS
924 Записывает в m_sluOptions.ColPerm значение MMD_AT_PLUS_A
927 Записывает в m_sluOptions.ILU_MILU значение SILU
931 Записывает в m_sluOptions.ILU_DropRule значение DROP_BASIC
932 Записывает в m_sluOptions.ILU_DropTol значение NumTraits<Scalar>::dummy_precision()*10
```

<a id="sym-1798586"></a>

## Eigen::SuperILU::SuperILU

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 936 · function

```
Eigen::SuperILU::SuperILU(SuperILU &)
```

AST · строки 936–936

```
936 Пустое тело функции.
```

<a id="sym-1798587"></a>

## Eigen::SuperILU::factorize

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 940 · function

```
void Eigen::SuperILU::factorize(const MatrixType & a)
```

AST · строки 940–967

```
942 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
943 Если (!m_analysisIsOk)
945   Записывает в m_info значение InvalidInput
946   Завершает вызов без значения
949 Вызывает this->initFactorization(a)
951 Объявляет — int info = 0;
952 Объявляет — RealScalar recip_pivot_growth, rcond;
954 Вызывает StatInit(&m_sluStat)
955 Вызывает SuperLU_gsisx(&m_sluOptions, &m_sluA, m_q.data(), m_p.data(), &m_sluEtree[0], &m_sluEqued, &m_sluRscale[0], &m_sluCscale[0], &m_sluL, &m_sluU, NULL, 0, &m_sluB, &m_sluX, &recip_pivot_growth, &rcond, &m_sluStat, &info, Scalar())
962 Вызывает StatFree(&m_sluStat)
965 Записывает в m_info значение info == 0 ? Success : NumericalIssue
966 Записывает в m_factorizationIsOk значение true
```

<a id="sym-1798588"></a>

## Eigen::SuperILU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SuperLUSupport/SuperLUSupport.h, строка 972 · function

```
void Eigen::SuperILU::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & x) const
```

AST · строки 972–1018

```
974 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or analyzePattern()/factorize()")
976 Объявляет — const int rhsCols = b.cols();
977 Вызывает eigen_assert(m_matrix.rows()==b.rows())
979 Записывает в m_sluOptions.Trans значение NOTRANS
980 Записывает в m_sluOptions.Fact значение FACTORED
981 Записывает в m_sluOptions.IterRefine значение NOREFINE
983 Вызывает m_sluFerr.resize(rhsCols)
984 Вызывает m_sluBerr.resize(rhsCols)
986 Объявляет — Ref<const Matrix<typename Rhs::Scalar,Dynamic,Dynamic,ColMajor> > b_ref(b);
987 Объявляет — Ref<const Matrix<typename Dest::Scalar,Dynamic,Dynamic,ColMajor> > x_ref(x);
989 Записывает в m_sluB значение SluMatrix::Map(b_ref.const_cast_derived())
990 Записывает в m_sluX значение SluMatrix::Map(x_ref.const_cast_derived())
992 Объявляет — typename Rhs::PlainObject b_cpy;
993 Если (m_sluEqued!='N')
995   Записывает в b_cpy значение b
996   Записывает в m_sluB значение SluMatrix::Map(b_cpy.const_cast_derived())
999 Объявляет — int info = 0;
1000 Объявляет — RealScalar recip_pivot_growth, rcond;
1002 Вызывает StatInit(&m_sluStat)
1003 Вызывает SuperLU_gsisx(&m_sluOptions, &m_sluA, m_q.data(), m_p.data(), &m_sluEtree[0], &m_sluEqued, &m_sluRscale[0], &m_sluCscale[0], &m_sluL, &m_sluU, NULL, 0, &m_sluB, &m_sluX, &recip_pivot_growth, &rcond, &m_sluStat, &info, Scalar())
1012 Вызывает StatFree(&m_sluStat)
1014 Если (x.derived().data() != x_ref.data())
1015   Записывает в x значение x_ref
1017 Записывает в m_info значение info==0 ? Success : NumericalIssue
```

<a id="sym-1798589"></a>

## Eigen::umfpack_defaults

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 31 · function

```
void Eigen::umfpack_defaults(double control[UMFPACK_CONTROL],double,int)
```

Передаёт управление umfpack_di_defaults с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 31–32

```
32 Вызывает umfpack_di_defaults(control)
```

<a id="sym-1798590"></a>

## Eigen::umfpack_defaults

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 34 · function

```
void Eigen::umfpack_defaults(double control[UMFPACK_CONTROL],std::complex<double>,int)
```

Передаёт управление umfpack_zi_defaults с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 34–35

```
35 Вызывает umfpack_zi_defaults(control)
```

<a id="sym-1798591"></a>

## Eigen::umfpack_defaults

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 37 · function

```
void Eigen::umfpack_defaults(double control[UMFPACK_CONTROL],double,SuiteSparse_long)
```

Передаёт управление umfpack_dl_defaults с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 37–38

```
38 Вызывает umfpack_dl_defaults(control)
```

<a id="sym-1798592"></a>

## Eigen::umfpack_defaults

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 40 · function

```
void Eigen::umfpack_defaults(double control[UMFPACK_CONTROL],std::complex<double>,SuiteSparse_long)
```

Передаёт управление umfpack_zl_defaults с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 40–41

```
41 Вызывает umfpack_zl_defaults(control)
```

<a id="sym-1798593"></a>

## Eigen::umfpack_report_info

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 44 · function

```
void Eigen::umfpack_report_info(double control[UMFPACK_CONTROL],double info[UMFPACK_INFO],double,int)
```

Передаёт управление umfpack_di_report_info с аргументами control, info. Сам вызов записан как отдельная инструкция.

AST · строки 44–45

```
45 Вызывает umfpack_di_report_info(control, info)
```

<a id="sym-1798594"></a>

## Eigen::umfpack_report_info

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 47 · function

```
void Eigen::umfpack_report_info(double control[UMFPACK_CONTROL],double info[UMFPACK_INFO],std::complex<double>,int)
```

Передаёт управление umfpack_zi_report_info с аргументами control, info. Сам вызов записан как отдельная инструкция.

AST · строки 47–48

```
48 Вызывает umfpack_zi_report_info(control, info)
```

<a id="sym-1798595"></a>

## Eigen::umfpack_report_info

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 50 · function

```
void Eigen::umfpack_report_info(double control[UMFPACK_CONTROL],double info[UMFPACK_INFO],double,SuiteSparse_long)
```

Передаёт управление umfpack_dl_report_info с аргументами control, info. Сам вызов записан как отдельная инструкция.

AST · строки 50–51

```
51 Вызывает umfpack_dl_report_info(control, info)
```

<a id="sym-1798596"></a>

## Eigen::umfpack_report_info

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 53 · function

```
void Eigen::umfpack_report_info(double control[UMFPACK_CONTROL],double info[UMFPACK_INFO],std::complex<double>,SuiteSparse_long)
```

Передаёт управление umfpack_zl_report_info с аргументами control, info. Сам вызов записан как отдельная инструкция.

AST · строки 53–54

```
54 Вызывает umfpack_zl_report_info(control, info)
```

<a id="sym-1798597"></a>

## Eigen::umfpack_report_status

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 57 · function

```
void Eigen::umfpack_report_status(double control[UMFPACK_CONTROL],int status,double,int)
```

Передаёт управление umfpack_di_report_status с аргументами control, status. Сам вызов записан как отдельная инструкция.

AST · строки 57–58

```
58 Вызывает umfpack_di_report_status(control, status)
```

<a id="sym-1798598"></a>

## Eigen::umfpack_report_status

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 60 · function

```
void Eigen::umfpack_report_status(double control[UMFPACK_CONTROL],int status,std::complex<double>,int)
```

Передаёт управление umfpack_zi_report_status с аргументами control, status. Сам вызов записан как отдельная инструкция.

AST · строки 60–61

```
61 Вызывает umfpack_zi_report_status(control, status)
```

<a id="sym-1798599"></a>

## Eigen::umfpack_report_status

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 63 · function

```
void Eigen::umfpack_report_status(double control[UMFPACK_CONTROL],int status,double,SuiteSparse_long)
```

Передаёт управление umfpack_dl_report_status с аргументами control, status. Сам вызов записан как отдельная инструкция.

AST · строки 63–64

```
64 Вызывает umfpack_dl_report_status(control, status)
```

<a id="sym-1798600"></a>

## Eigen::umfpack_report_status

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 66 · function

```
void Eigen::umfpack_report_status(double control[UMFPACK_CONTROL],int status,std::complex<double>,SuiteSparse_long)
```

Передаёт управление umfpack_zl_report_status с аргументами control, status. Сам вызов записан как отдельная инструкция.

AST · строки 66–67

```
67 Вызывает umfpack_zl_report_status(control, status)
```

<a id="sym-1798601"></a>

## Eigen::umfpack_report_control

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 70 · function

```
void Eigen::umfpack_report_control(double control[UMFPACK_CONTROL],double,int)
```

Передаёт управление umfpack_di_report_control с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 70–71

```
71 Вызывает umfpack_di_report_control(control)
```

<a id="sym-1798602"></a>

## Eigen::umfpack_report_control

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 73 · function

```
void Eigen::umfpack_report_control(double control[UMFPACK_CONTROL],std::complex<double>,int)
```

Передаёт управление umfpack_zi_report_control с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 73–74

```
74 Вызывает umfpack_zi_report_control(control)
```

<a id="sym-1798603"></a>

## Eigen::umfpack_report_control

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 76 · function

```
void Eigen::umfpack_report_control(double control[UMFPACK_CONTROL],double,SuiteSparse_long)
```

Передаёт управление umfpack_dl_report_control с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 76–77

```
77 Вызывает umfpack_dl_report_control(control)
```

<a id="sym-1798604"></a>

## Eigen::umfpack_report_control

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 79 · function

```
void Eigen::umfpack_report_control(double control[UMFPACK_CONTROL],std::complex<double>,SuiteSparse_long)
```

Передаёт управление umfpack_zl_report_control с аргументами control. Сам вызов записан как отдельная инструкция.

AST · строки 79–80

```
80 Вызывает umfpack_zl_report_control(control)
```

<a id="sym-1798605"></a>

## Eigen::umfpack_free_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 83 · function

```
void Eigen::umfpack_free_numeric(void ** Numeric,double,int)
```

AST · строки 83–84

```
84 Вызывает umfpack_di_free_numeric(Numeric)
84 Записывает в *Numeric значение 0
```

<a id="sym-1798606"></a>

## Eigen::umfpack_free_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 86 · function

```
void Eigen::umfpack_free_numeric(void ** Numeric,std::complex<double>,int)
```

AST · строки 86–87

```
87 Вызывает umfpack_zi_free_numeric(Numeric)
87 Записывает в *Numeric значение 0
```

<a id="sym-1798607"></a>

## Eigen::umfpack_free_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 89 · function

```
void Eigen::umfpack_free_numeric(void ** Numeric,double,SuiteSparse_long)
```

AST · строки 89–90

```
90 Вызывает umfpack_dl_free_numeric(Numeric)
90 Записывает в *Numeric значение 0
```

<a id="sym-1798608"></a>

## Eigen::umfpack_free_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 92 · function

```
void Eigen::umfpack_free_numeric(void ** Numeric,std::complex<double>,SuiteSparse_long)
```

AST · строки 92–93

```
93 Вызывает umfpack_zl_free_numeric(Numeric)
93 Записывает в *Numeric значение 0
```

<a id="sym-1798609"></a>

## Eigen::umfpack_free_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 96 · function

```
void Eigen::umfpack_free_symbolic(void ** Symbolic,double,int)
```

AST · строки 96–97

```
97 Вызывает umfpack_di_free_symbolic(Symbolic)
97 Записывает в *Symbolic значение 0
```

<a id="sym-1798610"></a>

## Eigen::umfpack_free_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 99 · function

```
void Eigen::umfpack_free_symbolic(void ** Symbolic,std::complex<double>,int)
```

AST · строки 99–100

```
100 Вызывает umfpack_zi_free_symbolic(Symbolic)
100 Записывает в *Symbolic значение 0
```

<a id="sym-1798611"></a>

## Eigen::umfpack_free_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 102 · function

```
void Eigen::umfpack_free_symbolic(void ** Symbolic,double,SuiteSparse_long)
```

AST · строки 102–103

```
103 Вызывает umfpack_dl_free_symbolic(Symbolic)
103 Записывает в *Symbolic значение 0
```

<a id="sym-1798612"></a>

## Eigen::umfpack_free_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 105 · function

```
void Eigen::umfpack_free_symbolic(void ** Symbolic,std::complex<double>,SuiteSparse_long)
```

AST · строки 105–106

```
106 Вызывает umfpack_zl_free_symbolic(Symbolic)
106 Записывает в *Symbolic значение 0
```

<a id="sym-1798613"></a>

## Eigen::umfpack_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 109 · function

```
int Eigen::umfpack_symbolic(int n_row,int n_col,const int Ap[],const int Ai[],const double Ax[],void ** Symbolic,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

Возвращает результат umfpack_di_symbolic с аргументами n_row,n_col,Ap,Ai,Ax,Symbolic,Control,Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–114

```
113 Возвращает umfpack_di_symbolic(n_row,n_col,Ap,Ai,Ax,Symbolic,Control,Info)
```

<a id="sym-1798614"></a>

## Eigen::umfpack_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 116 · function

```
int Eigen::umfpack_symbolic(int n_row,int n_col,const int Ap[],const int Ai[],const std::complex<double> Ax[],void ** Symbolic,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

AST · строки 116–121

```
120 Возвращает umfpack_zi_symbolic(n_row,n_col,Ap,Ai,&numext::real_ref(Ax[0]),0,Symbolic,Control,Info)
```

<a id="sym-1798615"></a>

## Eigen::umfpack_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 122 · function

```
SuiteSparse_long Eigen::umfpack_symbolic(SuiteSparse_long n_row,SuiteSparse_long n_col,const SuiteSparse_long Ap[],const SuiteSparse_long Ai[],const double Ax[],void ** Symbolic,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

Возвращает результат umfpack_dl_symbolic с аргументами n_row,n_col,Ap,Ai,Ax,Symbolic,Control,Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–127

```
126 Возвращает umfpack_dl_symbolic(n_row,n_col,Ap,Ai,Ax,Symbolic,Control,Info)
```

<a id="sym-1798616"></a>

## Eigen::umfpack_symbolic

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 129 · function

```
SuiteSparse_long Eigen::umfpack_symbolic(SuiteSparse_long n_row,SuiteSparse_long n_col,const SuiteSparse_long Ap[],const SuiteSparse_long Ai[],const std::complex<double> Ax[],void ** Symbolic,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

AST · строки 129–134

```
133 Возвращает umfpack_zl_symbolic(n_row,n_col,Ap,Ai,&numext::real_ref(Ax[0]),0,Symbolic,Control,Info)
```

<a id="sym-1798617"></a>

## Eigen::umfpack_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 137 · function

```
int Eigen::umfpack_numeric(const int Ap[],const int Ai[],const double Ax[],void * Symbolic,void ** Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

Возвращает результат umfpack_di_numeric с аргументами Ap,Ai,Ax,Symbolic,Numeric,Control,Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–142

```
141 Возвращает umfpack_di_numeric(Ap,Ai,Ax,Symbolic,Numeric,Control,Info)
```

<a id="sym-1798618"></a>

## Eigen::umfpack_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 144 · function

```
int Eigen::umfpack_numeric(const int Ap[],const int Ai[],const std::complex<double> Ax[],void * Symbolic,void ** Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

AST · строки 144–149

```
148 Возвращает umfpack_zi_numeric(Ap,Ai,&numext::real_ref(Ax[0]),0,Symbolic,Numeric,Control,Info)
```

<a id="sym-1798619"></a>

## Eigen::umfpack_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 150 · function

```
SuiteSparse_long Eigen::umfpack_numeric(const SuiteSparse_long Ap[],const SuiteSparse_long Ai[],const double Ax[],void * Symbolic,void ** Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

Возвращает результат umfpack_dl_numeric с аргументами Ap,Ai,Ax,Symbolic,Numeric,Control,Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–155

```
154 Возвращает umfpack_dl_numeric(Ap,Ai,Ax,Symbolic,Numeric,Control,Info)
```

<a id="sym-1798620"></a>

## Eigen::umfpack_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 157 · function

```
SuiteSparse_long Eigen::umfpack_numeric(const SuiteSparse_long Ap[],const SuiteSparse_long Ai[],const std::complex<double> Ax[],void * Symbolic,void ** Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

AST · строки 157–162

```
161 Возвращает umfpack_zl_numeric(Ap,Ai,&numext::real_ref(Ax[0]),0,Symbolic,Numeric,Control,Info)
```

<a id="sym-1798621"></a>

## Eigen::umfpack_solve

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 165 · function

```
int Eigen::umfpack_solve(int sys,const int Ap[],const int Ai[],const double Ax[],double X[],const double B[],void * Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

Возвращает результат umfpack_di_solve с аргументами sys,Ap,Ai,Ax,X,B,Numeric,Control,Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–170

```
169 Возвращает umfpack_di_solve(sys,Ap,Ai,Ax,X,B,Numeric,Control,Info)
```

<a id="sym-1798622"></a>

## Eigen::umfpack_solve

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 172 · function

```
int Eigen::umfpack_solve(int sys,const int Ap[],const int Ai[],const std::complex<double> Ax[],std::complex<double> X[],const std::complex<double> B[],void * Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

AST · строки 172–177

```
176 Возвращает umfpack_zi_solve(sys,Ap,Ai,&numext::real_ref(Ax[0]),0,&numext::real_ref(X[0]),0,&numext::real_ref(B[0]),0,Numeric,Control,Info)
```

<a id="sym-1798623"></a>

## Eigen::umfpack_solve

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 179 · function

```
SuiteSparse_long Eigen::umfpack_solve(int sys,const SuiteSparse_long Ap[],const SuiteSparse_long Ai[],const double Ax[],double X[],const double B[],void * Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

Возвращает результат umfpack_dl_solve с аргументами sys,Ap,Ai,Ax,X,B,Numeric,Control,Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–184

```
183 Возвращает umfpack_dl_solve(sys,Ap,Ai,Ax,X,B,Numeric,Control,Info)
```

<a id="sym-1798624"></a>

## Eigen::umfpack_solve

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 186 · function

```
SuiteSparse_long Eigen::umfpack_solve(int sys,const SuiteSparse_long Ap[],const SuiteSparse_long Ai[],const std::complex<double> Ax[],std::complex<double> X[],const std::complex<double> B[],void * Numeric,const double Control[UMFPACK_CONTROL],double Info[UMFPACK_INFO])
```

AST · строки 186–191

```
190 Возвращает umfpack_zl_solve(sys,Ap,Ai,&numext::real_ref(Ax[0]),0,&numext::real_ref(X[0]),0,&numext::real_ref(B[0]),0,Numeric,Control,Info)
```

<a id="sym-1798625"></a>

## Eigen::umfpack_get_lunz

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 194 · function

```
int Eigen::umfpack_get_lunz(int * lnz,int * unz,int * n_row,int * n_col,int * nz_udiag,void * Numeric,double)
```

Возвращает результат umfpack_di_get_lunz с аргументами lnz,unz,n_row,n_col,nz_udiag,Numeric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает umfpack_di_get_lunz(lnz,unz,n_row,n_col,nz_udiag,Numeric)
```

<a id="sym-1798626"></a>

## Eigen::umfpack_get_lunz

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 199 · function

```
int Eigen::umfpack_get_lunz(int * lnz,int * unz,int * n_row,int * n_col,int * nz_udiag,void * Numeric,std::complex<double>)
```

Возвращает результат umfpack_zi_get_lunz с аргументами lnz,unz,n_row,n_col,nz_udiag,Numeric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает umfpack_zi_get_lunz(lnz,unz,n_row,n_col,nz_udiag,Numeric)
```

<a id="sym-1798627"></a>

## Eigen::umfpack_get_lunz

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 204 · function

```
SuiteSparse_long Eigen::umfpack_get_lunz(SuiteSparse_long * lnz,SuiteSparse_long * unz,SuiteSparse_long * n_row,SuiteSparse_long * n_col,SuiteSparse_long * nz_udiag,void * Numeric,double)
```

Возвращает результат umfpack_dl_get_lunz с аргументами lnz,unz,n_row,n_col,nz_udiag,Numeric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–208

```
207 Возвращает umfpack_dl_get_lunz(lnz,unz,n_row,n_col,nz_udiag,Numeric)
```

<a id="sym-1798628"></a>

## Eigen::umfpack_get_lunz

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 210 · function

```
SuiteSparse_long Eigen::umfpack_get_lunz(SuiteSparse_long * lnz,SuiteSparse_long * unz,SuiteSparse_long * n_row,SuiteSparse_long * n_col,SuiteSparse_long * nz_udiag,void * Numeric,std::complex<double>)
```

Возвращает результат umfpack_zl_get_lunz с аргументами lnz,unz,n_row,n_col,nz_udiag,Numeric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–214

```
213 Возвращает umfpack_zl_get_lunz(lnz,unz,n_row,n_col,nz_udiag,Numeric)
```

<a id="sym-1798629"></a>

## Eigen::umfpack_get_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 217 · function

```
int Eigen::umfpack_get_numeric(int Lp[],int Lj[],double Lx[],int Up[],int Ui[],double Ux[],int P[],int Q[],double Dx[],int * do_recip,double Rs[],void * Numeric)
```

Возвращает результат umfpack_di_get_numeric с аргументами Lp,Lj,Lx,Up,Ui,Ux,P,Q,Dx,do_recip,Rs,Numeric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–221

```
220 Возвращает umfpack_di_get_numeric(Lp,Lj,Lx,Up,Ui,Ux,P,Q,Dx,do_recip,Rs,Numeric)
```

<a id="sym-1798630"></a>

## Eigen::umfpack_get_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 223 · function

```
int Eigen::umfpack_get_numeric(int Lp[],int Lj[],std::complex<double> Lx[],int Up[],int Ui[],std::complex<double> Ux[],int P[],int Q[],std::complex<double> Dx[],int * do_recip,double Rs[],void * Numeric)
```

AST · строки 223–231

```
226 Объявляет — double& lx0_real = numext::real_ref(Lx[0]);
227 Объявляет — double& ux0_real = numext::real_ref(Ux[0]);
228 Объявляет — double& dx0_real = numext::real_ref(Dx[0]);
229 Возвращает umfpack_zi_get_numeric(Lp,Lj,Lx?&lx0_real:0,0,Up,Ui,Ux?&ux0_real:0,0,P,Q, Dx?&dx0_real:0,0,do_recip,Rs,Numeric)
```

<a id="sym-1798631"></a>

## Eigen::umfpack_get_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 232 · function

```
SuiteSparse_long Eigen::umfpack_get_numeric(SuiteSparse_long Lp[],SuiteSparse_long Lj[],double Lx[],SuiteSparse_long Up[],SuiteSparse_long Ui[],double Ux[],SuiteSparse_long P[],SuiteSparse_long Q[],double Dx[],SuiteSparse_long * do_recip,double Rs[],void * Numeric)
```

Возвращает результат umfpack_dl_get_numeric с аргументами Lp,Lj,Lx,Up,Ui,Ux,P,Q,Dx,do_recip,Rs,Numeric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–236

```
235 Возвращает umfpack_dl_get_numeric(Lp,Lj,Lx,Up,Ui,Ux,P,Q,Dx,do_recip,Rs,Numeric)
```

<a id="sym-1798632"></a>

## Eigen::umfpack_get_numeric

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 238 · function

```
SuiteSparse_long Eigen::umfpack_get_numeric(SuiteSparse_long Lp[],SuiteSparse_long Lj[],std::complex<double> Lx[],SuiteSparse_long Up[],SuiteSparse_long Ui[],std::complex<double> Ux[],SuiteSparse_long P[],SuiteSparse_long Q[],std::complex<double> Dx[],SuiteSparse_long * do_recip,double Rs[],void * Numeric)
```

AST · строки 238–246

```
241 Объявляет — double& lx0_real = numext::real_ref(Lx[0]);
242 Объявляет — double& ux0_real = numext::real_ref(Ux[0]);
243 Объявляет — double& dx0_real = numext::real_ref(Dx[0]);
244 Возвращает umfpack_zl_get_numeric(Lp,Lj,Lx?&lx0_real:0,0,Up,Ui,Ux?&ux0_real:0,0,P,Q, Dx?&dx0_real:0,0,do_recip,Rs,Numeric)
```

<a id="sym-1798633"></a>

## Eigen::umfpack_get_determinant

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 249 · function

```
int Eigen::umfpack_get_determinant(double * Mx,double * Ex,void * NumericHandle,double User_Info[UMFPACK_INFO],int)
```

Возвращает результат umfpack_di_get_determinant с аргументами Mx,Ex,NumericHandle,User_Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает umfpack_di_get_determinant(Mx,Ex,NumericHandle,User_Info)
```

<a id="sym-1798634"></a>

## Eigen::umfpack_get_determinant

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 254 · function

```
int Eigen::umfpack_get_determinant(std::complex<double> * Mx,double * Ex,void * NumericHandle,double User_Info[UMFPACK_INFO],int)
```

AST · строки 254–258

```
256 Объявляет — double& mx_real = numext::real_ref(*Mx);
257 Возвращает umfpack_zi_get_determinant(&mx_real,0,Ex,NumericHandle,User_Info)
```

<a id="sym-1798635"></a>

## Eigen::umfpack_get_determinant

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 260 · function

```
SuiteSparse_long Eigen::umfpack_get_determinant(double * Mx,double * Ex,void * NumericHandle,double User_Info[UMFPACK_INFO],SuiteSparse_long)
```

Возвращает результат umfpack_dl_get_determinant с аргументами Mx,Ex,NumericHandle,User_Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает umfpack_dl_get_determinant(Mx,Ex,NumericHandle,User_Info)
```

<a id="sym-1798636"></a>

## Eigen::umfpack_get_determinant

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 265 · function

```
SuiteSparse_long Eigen::umfpack_get_determinant(std::complex<double> * Mx,double * Ex,void * NumericHandle,double User_Info[UMFPACK_INFO],SuiteSparse_long)
```

AST · строки 265–269

```
267 Объявляет — double& mx_real = numext::real_ref(*Mx);
268 Возвращает umfpack_zl_get_determinant(&mx_real,0,Ex,NumericHandle,User_Info)
```

<a id="sym-1798637"></a>

## Eigen::UmfPackLU::UmfPackLU

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 315 · function

```
Eigen::UmfPackLU::UmfPackLU()
```

AST · строки 315–319

```
316 Инициализирует — : m_dummy(0,0), mp_matrix(m_dummy)
318 Вызывает init()
```

<a id="sym-1798638"></a>

## Eigen::UmfPackLU::UmfPackLU

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 322 · function

```
Eigen::UmfPackLU::UmfPackLU(const InputMatrixType & matrix)
```

AST · строки 322–327

```
323 Инициализирует — : mp_matrix(matrix)
325 Вызывает init()
326 Вызывает compute(matrix)
```

<a id="sym-1798639"></a>

## Eigen::UmfPackLU::~UmfPackLU

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 329 · function

```
Eigen::UmfPackLU::~UmfPackLU()
```

AST · строки 329–333

```
331 Если (m_symbolic)
331   Вызывает umfpack_free_symbolic(&m_symbolic,Scalar(), StorageIndex())
332 Если (m_numeric)
332   Вызывает umfpack_free_numeric(&m_numeric,Scalar(), StorageIndex())
```

<a id="sym-1798640"></a>

## Eigen::UmfPackLU::rows

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 335 · function

```
Index Eigen::UmfPackLU::rows() const
```

Возвращает результат mp_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает mp_matrix.rows()
```

<a id="sym-1798641"></a>

## Eigen::UmfPackLU::cols

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 336 · function

```
Index Eigen::UmfPackLU::cols() const
```

Возвращает результат mp_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает mp_matrix.cols()
```

<a id="sym-1798642"></a>

## Eigen::UmfPackLU::info

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 343 · function

```
ComputationInfo Eigen::UmfPackLU::info() const
```

AST · строки 343–347

```
345 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
346 Возвращает m_info
```

<a id="sym-1798643"></a>

## Eigen::UmfPackLU::matrixL

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 349 · function

```
const LUMatrixType & Eigen::UmfPackLU::matrixL() const
```

Границы Ctags · строки 349–353

```
351 Если (m_extractedDataAreDirty)
351   Вызывает extractData()
352 Возвращает m_l
```

<a id="sym-1798644"></a>

## Eigen::UmfPackLU::matrixU

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 355 · function

```
const LUMatrixType & Eigen::UmfPackLU::matrixU() const
```

Границы Ctags · строки 355–359

```
357 Если (m_extractedDataAreDirty)
357   Вызывает extractData()
358 Возвращает m_u
```

<a id="sym-1798645"></a>

## Eigen::UmfPackLU::permutationP

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 361 · function

```
const IntColVectorType & Eigen::UmfPackLU::permutationP() const
```

Границы Ctags · строки 361–365

```
363 Если (m_extractedDataAreDirty)
363   Вызывает extractData()
364 Возвращает m_p
```

<a id="sym-1798646"></a>

## Eigen::UmfPackLU::permutationQ

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 367 · function

```
const IntRowVectorType & Eigen::UmfPackLU::permutationQ() const
```

Границы Ctags · строки 367–371

```
369 Если (m_extractedDataAreDirty)
369   Вызывает extractData()
370 Возвращает m_q
```

<a id="sym-1798647"></a>

## Eigen::UmfPackLU::compute

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 378 · function

```
void Eigen::UmfPackLU::compute(const InputMatrixType & matrix)
```

AST · строки 378–385

```
380 Если (m_symbolic)
380   Вызывает umfpack_free_symbolic(&m_symbolic,Scalar(),StorageIndex())
381 Если (m_numeric)
381   Вызывает umfpack_free_numeric(&m_numeric,Scalar(),StorageIndex())
382 Вызывает grab(matrix.derived())
383 Вызывает analyzePattern_impl()
384 Вызывает factorize_impl()
```

<a id="sym-1798648"></a>

## Eigen::UmfPackLU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 394 · function

```
void Eigen::UmfPackLU::analyzePattern(const InputMatrixType & matrix)
```

AST · строки 394–402

```
396 Если (m_symbolic)
396   Вызывает umfpack_free_symbolic(&m_symbolic,Scalar(),StorageIndex())
397 Если (m_numeric)
397   Вызывает umfpack_free_numeric(&m_numeric,Scalar(),StorageIndex())
399 Вызывает grab(matrix.derived())
401 Вызывает analyzePattern_impl()
```

<a id="sym-1798649"></a>

## Eigen::UmfPackLU::umfpackFactorizeReturncode

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 409 · function

```
int Eigen::UmfPackLU::umfpackFactorizeReturncode() const
```

AST · строки 409–413

```
411 Вызывает eigen_assert(m_numeric && "UmfPackLU: you must first call factorize()")
412 Возвращает m_fact_errorCode
```

<a id="sym-1798650"></a>

## Eigen::UmfPackLU::umfpackControl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 421 · function

```
const UmfpackControl & Eigen::UmfPackLU::umfpackControl() const
```

Границы Ctags · строки 421–424

```
423 Возвращает m_control
```

<a id="sym-1798651"></a>

## Eigen::UmfPackLU::umfpackControl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 432 · function

```
UmfpackControl & Eigen::UmfPackLU::umfpackControl()
```

Границы Ctags · строки 432–435

```
434 Возвращает m_control
```

<a id="sym-1798652"></a>

## Eigen::UmfPackLU::factorize

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 444 · function

```
void Eigen::UmfPackLU::factorize(const InputMatrixType & matrix)
```

AST · строки 444–453

```
446 Вызывает eigen_assert(m_analysisIsOk && "UmfPackLU: you must first call analyzePattern()")
447 Если (m_numeric)
448   Вызывает umfpack_free_numeric(&m_numeric,Scalar(),StorageIndex())
450 Вызывает grab(matrix.derived())
452 Вызывает factorize_impl()
```

<a id="sym-1798653"></a>

## Eigen::UmfPackLU::printUmfpackControl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 459 · function

```
void Eigen::UmfPackLU::printUmfpackControl()
```

AST · строки 459–462

```
461 Вызывает umfpack_report_control(m_control.data(), Scalar(),StorageIndex())
```

<a id="sym-1798654"></a>

## Eigen::UmfPackLU::printUmfpackInfo

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 468 · function

```
void Eigen::UmfPackLU::printUmfpackInfo()
```

AST · строки 468–472

```
470 Вызывает eigen_assert(m_analysisIsOk && "UmfPackLU: you must first call analyzePattern()")
471 Вызывает umfpack_report_info(m_control.data(), m_umfpackInfo.data(), Scalar(),StorageIndex())
```

<a id="sym-1798655"></a>

## Eigen::UmfPackLU::printUmfpackStatus

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 478 · function

```
void Eigen::UmfPackLU::printUmfpackStatus()
```

AST · строки 478–481

```
479 Вызывает eigen_assert(m_analysisIsOk && "UmfPackLU: you must first call analyzePattern()")
480 Вызывает umfpack_report_status(m_control.data(), m_fact_errorCode, Scalar(),StorageIndex())
```

<a id="sym-1798656"></a>

## Eigen::UmfPackLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 485 · prototype

```
bool Eigen::UmfPackLU::_solve_impl(const MatrixBase<BDerived> & b,MatrixBase<XDerived> & x) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798667)

Комментарий исходника

```
\internal
```

<a id="sym-1798657"></a>

## Eigen::UmfPackLU::determinant

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 487 · prototype

```
Scalar Eigen::UmfPackLU::determinant() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798666)

<a id="sym-1798658"></a>

## Eigen::UmfPackLU::extractData

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 489 · prototype

```
void Eigen::UmfPackLU::extractData() const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798665)

<a id="sym-1798659"></a>

## Eigen::UmfPackLU::init

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 493 · function

```
void Eigen::UmfPackLU::init()
```

AST · строки 493–502

```
495 Записывает в m_info значение InvalidInput
496 Записывает в m_isInitialized значение false
497 Записывает в m_numeric значение 0
498 Записывает в m_symbolic значение 0
499 Записывает в m_extractedDataAreDirty значение true
501 Вызывает umfpack_defaults(m_control.data(), Scalar(),StorageIndex())
```

<a id="sym-1798660"></a>

## Eigen::UmfPackLU::analyzePattern_impl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 504 · function

```
void Eigen::UmfPackLU::analyzePattern_impl()
```

AST · строки 504–516

```
506 Записывает в m_fact_errorCode значение umfpack_symbolic(internal::convert_index<StorageIndex>(mp_matrix.rows()), internal::convert_index<StorageIndex>(mp_matrix.cols()), mp_matrix.outerIndexPtr(), mp_matrix.innerIndexPtr(), mp_matrix.valuePtr(), &m_symbolic, m_control.data(), m_umfpackInfo.data())
511 Записывает в m_isInitialized значение true
512 Записывает в m_info значение m_fact_errorCode ? InvalidInput : Success
513 Записывает в m_analysisIsOk значение true
514 Записывает в m_factorizationIsOk значение false
515 Записывает в m_extractedDataAreDirty значение true
```

<a id="sym-1798661"></a>

## Eigen::UmfPackLU::factorize_impl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 518 · function

```
void Eigen::UmfPackLU::factorize_impl()
```

AST · строки 518–527

```
521 Записывает в m_fact_errorCode значение umfpack_numeric(mp_matrix.outerIndexPtr(), mp_matrix.innerIndexPtr(), mp_matrix.valuePtr(), m_symbolic, &m_numeric, m_control.data(), m_umfpackInfo.data())
524 Записывает в m_info значение m_fact_errorCode == UMFPACK_OK ? Success : NumericalIssue
525 Записывает в m_factorizationIsOk значение true
526 Записывает в m_extractedDataAreDirty значение true
```

<a id="sym-1798662"></a>

## Eigen::UmfPackLU::grab

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 530 · function

```
void Eigen::UmfPackLU::grab(const EigenBase<MatrixDerived> & A)
```

AST · строки 530–534

```
532 Вызывает mp_matrix.~UmfpackMatrixRef()
533 Операция — ::new (&mp_matrix) UmfpackMatrixRef(A.derived())
```

<a id="sym-1798663"></a>

## Eigen::UmfPackLU::grab

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 536 · function

```
void Eigen::UmfPackLU::grab(const UmfpackMatrixRef & A)
```

AST · строки 536–543

```
538 Если (&(A.derived()) != &mp_matrix)
540   Вызывает mp_matrix.~UmfpackMatrixRef()
541   Операция — ::new (&mp_matrix) UmfpackMatrixRef(A)
```

<a id="sym-1798664"></a>

## Eigen::UmfPackLU::UmfPackLU

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 567 · function

```
Eigen::UmfPackLU::UmfPackLU(const UmfPackLU &)
```

AST · строки 567–567

```
567 Пустое тело функции.
```

<a id="sym-1798665"></a>

## Eigen::UmfPackLU::extractData

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 572 · function

```
void Eigen::UmfPackLU::extractData() const
```

AST · строки 572–597

```
574 Если (m_extractedDataAreDirty)
577   Объявляет — StorageIndex lnz, unz, rows, cols, nz_udiag;
578   Вызывает umfpack_get_lunz(&lnz, &unz, &rows, &cols, &nz_udiag, m_numeric, Scalar())
581   Вызывает m_l.resize(rows,(std::min)(rows,cols))
582   Вызывает m_l.resizeNonZeros(lnz)
584   Вызывает m_u.resize((std::min)(rows,cols),cols)
585   Вызывает m_u.resizeNonZeros(unz)
587   Вызывает m_p.resize(rows)
588   Вызывает m_q.resize(cols)
591   Вызывает umfpack_get_numeric(m_l.outerIndexPtr(), m_l.innerIndexPtr(), m_l.valuePtr(), m_u.outerIndexPtr(), m_u.innerIndexPtr(), m_u.valuePtr(), m_p.data(), m_q.data(), 0, 0, 0, m_numeric)
595   Записывает в m_extractedDataAreDirty значение false
```

<a id="sym-1798666"></a>

## Eigen::UmfPackLU::determinant

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 600 · function

```
UmfPackLU<MatrixType>::Scalar Eigen::UmfPackLU::determinant() const
```

AST · строки 600–605

```
602 Объявляет — Scalar det;
603 Вызывает umfpack_get_determinant(&det, 0, m_numeric, 0, StorageIndex())
604 Возвращает det
```

<a id="sym-1798667"></a>

## Eigen::UmfPackLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/UmfPackSupport/UmfPackSupport.h, строка 609 · function

```
bool Eigen::UmfPackLU::_solve_impl(const MatrixBase<BDerived> & b,MatrixBase<XDerived> & x) const
```

AST · строки 609–638

```
611 Объявляет — Index rhsCols = b.cols();
612 Вызывает eigen_assert((BDerived::Flags&RowMajorBit)==0 && "UmfPackLU backend does not support non col-major rhs yet")
613 Вызывает eigen_assert((XDerived::Flags&RowMajorBit)==0 && "UmfPackLU backend does not support non col-major result yet")
614 Вызывает eigen_assert(b.derived().data() != x.derived().data() && " Umfpack does not support inplace solve")
616 Объявляет — Scalar* x_ptr = 0;
617 Объявляет — Matrix<Scalar,Dynamic,1> x_tmp;
618 Если (x.innerStride()!=1)
620   Вызывает x_tmp.resize(x.rows())
621   Записывает в x_ptr значение x_tmp.data()
623 Цикл — for (int j=0; j<rhsCols; ++j)
625   Если (x.innerStride()==1)
626     Записывает в x_ptr значение &x.col(j).coeffRef(0)
627   Объявляет — StorageIndex errorCode = umfpack_solve(UMFPACK_A, mp_matrix.outerIndexPtr(), mp_matrix.innerIndexPtr(), mp_matrix.valuePtr(), x_ptr, &b.const_cast_derived().col(j).coeffRef(0), m_numeric, m_control.data(), m_umfpackInfo.data());
631   Если (x.innerStride()!=1)
632     Записывает в x.col(j) значение x_tmp
633   Если (errorCode!=0)
634     Возвращает false
637 Возвращает true
```

<a id="sym-1798668"></a>

## Eigen::internal::image_retval_base::image_retval_base

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 42 · function

```
Eigen::internal::image_retval_base::image_retval_base(const DecompositionType & dec,const MatrixType & originalMatrix)
```

AST · строки 42–46

```
43 Инициализирует — : m_dec(dec), m_rank(dec.rank()), m_cols(m_rank == 0 ? 1 : m_rank), m_originalMatrix(originalMatrix)
46 Пустое тело функции.
```

<a id="sym-1798669"></a>

## Eigen::internal::image_retval_base::rows

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 48 · function

```
Index Eigen::internal::image_retval_base::rows() const
```

Возвращает результат m_dec.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает m_dec.rows()
```

<a id="sym-1798670"></a>

## Eigen::internal::image_retval_base::cols

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 49 · function

```
Index Eigen::internal::image_retval_base::cols() const
```

AST · строки 49–49

```
49 Возвращает m_cols
```

<a id="sym-1798671"></a>

## Eigen::internal::image_retval_base::rank

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 50 · function

```
Index Eigen::internal::image_retval_base::rank() const
```

AST · строки 50–50

```
50 Возвращает m_rank
```

<a id="sym-1798672"></a>

## Eigen::internal::image_retval_base::dec

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 51 · function

```
const DecompositionType & Eigen::internal::image_retval_base::dec() const
```

Границы Ctags · строки 51–51

```
51 Возвращает m_dec
```

<a id="sym-1798673"></a>

## Eigen::internal::image_retval_base::originalMatrix

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 52 · function

```
const MatrixType & Eigen::internal::image_retval_base::originalMatrix() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_originalMatrix
```

<a id="sym-1798674"></a>

## Eigen::internal::image_retval_base::evalTo

Source/ThirdParty/Eigen/Eigen/src/misc/Image.h, строка 54 · function

```
void Eigen::internal::image_retval_base::evalTo(Dest & dst) const
```

AST · строки 54–57

```
56 Вызывает static_cast<const image_retval<DecompositionType>*>(this)->evalTo(dst)
```

<a id="sym-1798675"></a>

## Eigen::internal::kernel_retval_base::kernel_retval_base

Source/ThirdParty/Eigen/Eigen/src/misc/Kernel.h, строка 43 · function

```
Eigen::internal::kernel_retval_base::kernel_retval_base(const DecompositionType & dec)
```

AST · строки 43–47

```
44 Инициализирует — : m_dec(dec), m_rank(dec.rank()), m_cols(m_rank==dec.cols() ? 1 : dec.cols() - m_rank)
47 Пустое тело функции.
```

<a id="sym-1798676"></a>

## Eigen::internal::kernel_retval_base::rows

Source/ThirdParty/Eigen/Eigen/src/misc/Kernel.h, строка 49 · function

```
Index Eigen::internal::kernel_retval_base::rows() const
```

Возвращает результат m_dec.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает m_dec.cols()
```

<a id="sym-1798677"></a>

## Eigen::internal::kernel_retval_base::cols

Source/ThirdParty/Eigen/Eigen/src/misc/Kernel.h, строка 50 · function

```
Index Eigen::internal::kernel_retval_base::cols() const
```

AST · строки 50–50

```
50 Возвращает m_cols
```

<a id="sym-1798678"></a>

## Eigen::internal::kernel_retval_base::rank

Source/ThirdParty/Eigen/Eigen/src/misc/Kernel.h, строка 51 · function

```
Index Eigen::internal::kernel_retval_base::rank() const
```

AST · строки 51–51

```
51 Возвращает m_rank
```

<a id="sym-1798679"></a>

## Eigen::internal::kernel_retval_base::dec

Source/ThirdParty/Eigen/Eigen/src/misc/Kernel.h, строка 52 · function

```
const DecompositionType & Eigen::internal::kernel_retval_base::dec() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_dec
```

<a id="sym-1798680"></a>

## Eigen::internal::kernel_retval_base::evalTo

Source/ThirdParty/Eigen/Eigen/src/misc/Kernel.h, строка 54 · function

```
void Eigen::internal::kernel_retval_base::evalTo(Dest & dst) const
```

AST · строки 54–57

```
56 Вызывает static_cast<const kernel_retval<DecompositionType>*>(this)->evalTo(dst)
```

<a id="sym-1798681"></a>

## Eigen::internal::real_2x2_jacobi_svd

Source/ThirdParty/Eigen/Eigen/src/misc/RealSvd2x2.h, строка 19 · function

```
void Eigen::internal::real_2x2_jacobi_svd(const MatrixType & matrix,Index p,Index q,JacobiRotation<RealScalar> * j_left,JacobiRotation<RealScalar> * j_right)
```

AST · строки 19–49

```
23 Объявляет — using std::sqrt;
24 Объявляет — using std::abs;
25 Объявляет — Matrix<RealScalar,2,2> m;
26 Операция — m << numext::real(matrix.coeff(p,p)), numext::real(matrix.coeff(p,q)), numext::real(matrix.coeff(q,p)), numext::real(matrix.coeff(q,q))
28 Объявляет — JacobiRotation<RealScalar> rot1;
29 Объявляет — RealScalar t = m.coeff(0,0) + m.coeff(1,1);
30 Объявляет — RealScalar d = m.coeff(1,0) - m.coeff(0,1);
32 Если (abs(d) < (std::numeric_limits<RealScalar>::min)())
34   Записывает в rot1.s() значение RealScalar(0)
35   Записывает в rot1.c() значение RealScalar(1)
37 Иначе
41   Объявляет — RealScalar u = t / d;
42   Объявляет — RealScalar tmp = sqrt(RealScalar(1) + numext::abs2(u));
43   Записывает в rot1.s() значение RealScalar(1) / tmp
44   Записывает в rot1.c() значение u / tmp
46 Вызывает m.applyOnTheLeft(0,1,rot1)
47 Вызывает j_right->makeJacobi(m,0,1)
48 Записывает в *j_left значение rot1 * j_right->transpose()
```

<a id="sym-1798682"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 19 · prototype

```
int BLASFUNC(xerbla)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798683"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 21 · prototype

```
float BLASFUNC(sdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798684"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 22 · prototype

```
float BLASFUNC(sdsdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798685"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 24 · prototype

```
double BLASFUNC(dsdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798686"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 25 · prototype

```
double BLASFUNC(ddot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798687"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 26 · prototype

```
double BLASFUNC(qdot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798688"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 28 · prototype

```
int BLASFUNC(cdotuw)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798689"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 29 · prototype

```
int BLASFUNC(cdotcw)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798690"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 30 · prototype

```
int BLASFUNC(zdotuw)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798691"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 31 · prototype

```
int BLASFUNC(zdotcw)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798692"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 33 · prototype

```
int BLASFUNC(saxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798693"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 34 · prototype

```
int BLASFUNC(daxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798694"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 35 · prototype

```
int BLASFUNC(qaxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798695"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 36 · prototype

```
int BLASFUNC(caxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798696"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 37 · prototype

```
int BLASFUNC(zaxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798697"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 38 · prototype

```
int BLASFUNC(xaxpy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798698"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 39 · prototype

```
int BLASFUNC(caxpyc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798699"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 40 · prototype

```
int BLASFUNC(zaxpyc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798700"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 41 · prototype

```
int BLASFUNC(xaxpyc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798701"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 43 · prototype

```
int BLASFUNC(scopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798702"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 44 · prototype

```
int BLASFUNC(dcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798703"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 45 · prototype

```
int BLASFUNC(qcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798704"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 46 · prototype

```
int BLASFUNC(ccopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798705"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 47 · prototype

```
int BLASFUNC(zcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798706"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 48 · prototype

```
int BLASFUNC(xcopy)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798707"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 50 · prototype

```
int BLASFUNC(sswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798708"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 51 · prototype

```
int BLASFUNC(dswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798709"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 52 · prototype

```
int BLASFUNC(qswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798710"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 53 · prototype

```
int BLASFUNC(cswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798711"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 54 · prototype

```
int BLASFUNC(zswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798712"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 55 · prototype

```
int BLASFUNC(xswap)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798713"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 57 · prototype

```
float BLASFUNC(sasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798714"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 58 · prototype

```
float BLASFUNC(scasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798715"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 59 · prototype

```
double BLASFUNC(dasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798716"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 60 · prototype

```
double BLASFUNC(qasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798717"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 61 · prototype

```
double BLASFUNC(dzasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798718"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 62 · prototype

```
double BLASFUNC(qxasum)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798719"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 64 · prototype

```
int BLASFUNC(isamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798720"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 65 · prototype

```
int BLASFUNC(idamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798721"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 66 · prototype

```
int BLASFUNC(iqamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798722"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 67 · prototype

```
int BLASFUNC(icamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798723"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 68 · prototype

```
int BLASFUNC(izamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798724"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 69 · prototype

```
int BLASFUNC(ixamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798725"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 71 · prototype

```
int BLASFUNC(ismax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798726"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 72 · prototype

```
int BLASFUNC(idmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798727"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 73 · prototype

```
int BLASFUNC(iqmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798728"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 74 · prototype

```
int BLASFUNC(icmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798729"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 75 · prototype

```
int BLASFUNC(izmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798730"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 76 · prototype

```
int BLASFUNC(ixmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798731"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 78 · prototype

```
int BLASFUNC(isamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798732"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 79 · prototype

```
int BLASFUNC(idamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798733"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 80 · prototype

```
int BLASFUNC(iqamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798734"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 81 · prototype

```
int BLASFUNC(icamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798735"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 82 · prototype

```
int BLASFUNC(izamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798736"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 83 · prototype

```
int BLASFUNC(ixamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798737"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 85 · prototype

```
int BLASFUNC(ismin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798738"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 86 · prototype

```
int BLASFUNC(idmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798739"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 87 · prototype

```
int BLASFUNC(iqmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798740"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 88 · prototype

```
int BLASFUNC(icmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798741"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 89 · prototype

```
int BLASFUNC(izmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798742"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 90 · prototype

```
int BLASFUNC(ixmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798743"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 92 · prototype

```
float BLASFUNC(samax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798744"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 93 · prototype

```
double BLASFUNC(damax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798745"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 94 · prototype

```
double BLASFUNC(qamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798746"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 95 · prototype

```
float BLASFUNC(scamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798747"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 96 · prototype

```
double BLASFUNC(dzamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798748"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 97 · prototype

```
double BLASFUNC(qxamax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798749"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 99 · prototype

```
float BLASFUNC(samin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798750"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 100 · prototype

```
double BLASFUNC(damin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798751"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 101 · prototype

```
double BLASFUNC(qamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798752"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 102 · prototype

```
float BLASFUNC(scamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798753"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 103 · prototype

```
double BLASFUNC(dzamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798754"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 104 · prototype

```
double BLASFUNC(qxamin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798755"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 106 · prototype

```
float BLASFUNC(smax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798756"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 107 · prototype

```
double BLASFUNC(dmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798757"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 108 · prototype

```
double BLASFUNC(qmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798758"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 109 · prototype

```
float BLASFUNC(scmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798759"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 110 · prototype

```
double BLASFUNC(dzmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798760"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 111 · prototype

```
double BLASFUNC(qxmax)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798761"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 113 · prototype

```
float BLASFUNC(smin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798762"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 114 · prototype

```
double BLASFUNC(dmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798763"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 115 · prototype

```
double BLASFUNC(qmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798764"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 116 · prototype

```
float BLASFUNC(scmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798765"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 117 · prototype

```
double BLASFUNC(dzmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798766"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 118 · prototype

```
double BLASFUNC(qxmin)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798767"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 120 · prototype

```
int BLASFUNC(sscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798768"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 121 · prototype

```
int BLASFUNC(dscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798769"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 122 · prototype

```
int BLASFUNC(qscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798770"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 123 · prototype

```
int BLASFUNC(cscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798771"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 124 · prototype

```
int BLASFUNC(zscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798772"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 125 · prototype

```
int BLASFUNC(xscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798773"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 126 · prototype

```
int BLASFUNC(csscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798774"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 127 · prototype

```
int BLASFUNC(zdscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798775"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 128 · prototype

```
int BLASFUNC(xqscal)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798776"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 130 · prototype

```
float BLASFUNC(snrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798777"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 131 · prototype

```
float BLASFUNC(scnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798778"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 133 · prototype

```
double BLASFUNC(dnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798779"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 134 · prototype

```
double BLASFUNC(qnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798780"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 135 · prototype

```
double BLASFUNC(dznrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798781"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 136 · prototype

```
double BLASFUNC(qxnrm2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798782"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 138 · prototype

```
int BLASFUNC(srot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798783"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 139 · prototype

```
int BLASFUNC(drot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798784"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 140 · prototype

```
int BLASFUNC(qrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798785"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 141 · prototype

```
int BLASFUNC(csrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798786"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 142 · prototype

```
int BLASFUNC(zdrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798787"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 143 · prototype

```
int BLASFUNC(xqrot)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798788"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 145 · prototype

```
int BLASFUNC(srotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798789"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 146 · prototype

```
int BLASFUNC(drotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798790"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 147 · prototype

```
int BLASFUNC(qrotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798791"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 148 · prototype

```
int BLASFUNC(crotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798792"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 149 · prototype

```
int BLASFUNC(zrotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798793"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 150 · prototype

```
int BLASFUNC(xrotg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798794"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 152 · prototype

```
int BLASFUNC(srotmg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798795"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 153 · prototype

```
int BLASFUNC(drotmg)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798796"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 155 · prototype

```
int BLASFUNC(srotm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798797"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 156 · prototype

```
int BLASFUNC(drotm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798798"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 157 · prototype

```
int BLASFUNC(qrotm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798799"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 161 · prototype

```
int BLASFUNC(sger)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798800"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 163 · prototype

```
int BLASFUNC(dger)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798801"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 165 · prototype

```
int BLASFUNC(qger)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798802"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 167 · prototype

```
int BLASFUNC(cgeru)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798803"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 169 · prototype

```
int BLASFUNC(cgerc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798804"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 171 · prototype

```
int BLASFUNC(zgeru)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798805"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 173 · prototype

```
int BLASFUNC(zgerc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798806"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 175 · prototype

```
int BLASFUNC(xgeru)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798807"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 177 · prototype

```
int BLASFUNC(xgerc)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798808"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 180 · prototype

```
int BLASFUNC(sgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798809"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 181 · prototype

```
int BLASFUNC(dgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798810"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 182 · prototype

```
int BLASFUNC(qgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798811"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 183 · prototype

```
int BLASFUNC(cgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798812"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 184 · prototype

```
int BLASFUNC(zgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798813"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 185 · prototype

```
int BLASFUNC(xgemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798814"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 187 · prototype

```
int BLASFUNC(strsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798815"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 188 · prototype

```
int BLASFUNC(dtrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798816"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 189 · prototype

```
int BLASFUNC(qtrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798817"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 190 · prototype

```
int BLASFUNC(ctrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798818"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 191 · prototype

```
int BLASFUNC(ztrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798819"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 192 · prototype

```
int BLASFUNC(xtrsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798820"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 194 · prototype

```
int BLASFUNC(stpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798821"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 195 · prototype

```
int BLASFUNC(dtpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798822"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 196 · prototype

```
int BLASFUNC(qtpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798823"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 197 · prototype

```
int BLASFUNC(ctpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798824"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 198 · prototype

```
int BLASFUNC(ztpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798825"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 199 · prototype

```
int BLASFUNC(xtpsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798826"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 201 · prototype

```
int BLASFUNC(strmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798827"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 202 · prototype

```
int BLASFUNC(dtrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798828"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 203 · prototype

```
int BLASFUNC(qtrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798829"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 204 · prototype

```
int BLASFUNC(ctrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798830"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 205 · prototype

```
int BLASFUNC(ztrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798831"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 206 · prototype

```
int BLASFUNC(xtrmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798832"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 208 · prototype

```
int BLASFUNC(stpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798833"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 209 · prototype

```
int BLASFUNC(dtpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798834"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 210 · prototype

```
int BLASFUNC(qtpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798835"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 211 · prototype

```
int BLASFUNC(ctpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798836"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 212 · prototype

```
int BLASFUNC(ztpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798837"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 213 · prototype

```
int BLASFUNC(xtpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798838"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 215 · prototype

```
int BLASFUNC(stbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798839"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 216 · prototype

```
int BLASFUNC(dtbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798840"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 217 · prototype

```
int BLASFUNC(qtbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798841"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 218 · prototype

```
int BLASFUNC(ctbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798842"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 219 · prototype

```
int BLASFUNC(ztbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798843"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 220 · prototype

```
int BLASFUNC(xtbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798844"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 222 · prototype

```
int BLASFUNC(stbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798845"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 223 · prototype

```
int BLASFUNC(dtbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798846"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 224 · prototype

```
int BLASFUNC(qtbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798847"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 225 · prototype

```
int BLASFUNC(ctbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798848"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 226 · prototype

```
int BLASFUNC(ztbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798849"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 227 · prototype

```
int BLASFUNC(xtbsv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798850"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 229 · prototype

```
int BLASFUNC(ssymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798851"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 230 · prototype

```
int BLASFUNC(dsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798852"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 231 · prototype

```
int BLASFUNC(qsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798853"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 233 · prototype

```
int BLASFUNC(sspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798854"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 235 · prototype

```
int BLASFUNC(dspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798855"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 237 · prototype

```
int BLASFUNC(qspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798856"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 240 · prototype

```
int BLASFUNC(ssyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798857"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 241 · prototype

```
int BLASFUNC(dsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798858"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 242 · prototype

```
int BLASFUNC(qsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798859"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 244 · prototype

```
int BLASFUNC(ssyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798860"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 245 · prototype

```
int BLASFUNC(dsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798861"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 246 · prototype

```
int BLASFUNC(qsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798862"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 247 · prototype

```
int BLASFUNC(csyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798863"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 248 · prototype

```
int BLASFUNC(zsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798864"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 249 · prototype

```
int BLASFUNC(xsyr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798865"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 251 · prototype

```
int BLASFUNC(sspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798866"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 253 · prototype

```
int BLASFUNC(dspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798867"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 255 · prototype

```
int BLASFUNC(qspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798868"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 258 · prototype

```
int BLASFUNC(sspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798869"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 260 · prototype

```
int BLASFUNC(dspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798870"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 262 · prototype

```
int BLASFUNC(qspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798871"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 264 · prototype

```
int BLASFUNC(cspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798872"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 266 · prototype

```
int BLASFUNC(zspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798873"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 268 · prototype

```
int BLASFUNC(xspr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798874"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 271 · prototype

```
int BLASFUNC(cher)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798875"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 273 · prototype

```
int BLASFUNC(zher)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798876"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 275 · prototype

```
int BLASFUNC(xher)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798877"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 278 · prototype

```
int BLASFUNC(chpr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798878"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 279 · prototype

```
int BLASFUNC(zhpr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798879"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 280 · prototype

```
int BLASFUNC(xhpr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798880"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 282 · prototype

```
int BLASFUNC(cher2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798881"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 284 · prototype

```
int BLASFUNC(zher2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798882"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 286 · prototype

```
int BLASFUNC(xher2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798883"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 289 · prototype

```
int BLASFUNC(chpr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798884"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 291 · prototype

```
int BLASFUNC(zhpr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798885"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 293 · prototype

```
int BLASFUNC(xhpr2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798886"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 296 · prototype

```
int BLASFUNC(chemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798887"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 297 · prototype

```
int BLASFUNC(zhemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798888"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 298 · prototype

```
int BLASFUNC(xhemv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798889"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 300 · prototype

```
int BLASFUNC(chpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798890"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 302 · prototype

```
int BLASFUNC(zhpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798891"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 304 · prototype

```
int BLASFUNC(xhpmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798892"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 307 · prototype

```
int BLASFUNC(snorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798893"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 308 · prototype

```
int BLASFUNC(dnorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798894"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 309 · prototype

```
int BLASFUNC(cnorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798895"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 310 · prototype

```
int BLASFUNC(znorm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798896"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 312 · prototype

```
int BLASFUNC(sgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798897"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 314 · prototype

```
int BLASFUNC(dgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798898"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 316 · prototype

```
int BLASFUNC(qgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798899"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 318 · prototype

```
int BLASFUNC(cgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798900"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 320 · prototype

```
int BLASFUNC(zgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798901"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 322 · prototype

```
int BLASFUNC(xgbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798902"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 325 · prototype

```
int BLASFUNC(ssbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798903"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 327 · prototype

```
int BLASFUNC(dsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798904"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 329 · prototype

```
int BLASFUNC(qsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798905"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 331 · prototype

```
int BLASFUNC(csbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798906"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 333 · prototype

```
int BLASFUNC(zsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798907"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 335 · prototype

```
int BLASFUNC(xsbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798908"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 338 · prototype

```
int BLASFUNC(chbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798909"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 340 · prototype

```
int BLASFUNC(zhbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798910"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 342 · prototype

```
int BLASFUNC(xhbmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798911"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 347 · prototype

```
int BLASFUNC(sgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798912"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 348 · prototype

```
int BLASFUNC(dgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798913"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 349 · prototype

```
int BLASFUNC(qgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798914"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 350 · prototype

```
int BLASFUNC(cgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798915"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 351 · prototype

```
int BLASFUNC(zgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798916"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 352 · prototype

```
int BLASFUNC(xgemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798917"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 354 · prototype

```
int BLASFUNC(cgemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798918"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 356 · prototype

```
int BLASFUNC(zgemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798919"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 358 · prototype

```
int BLASFUNC(xgemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798920"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 361 · prototype

```
int BLASFUNC(sge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798921"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 364 · prototype

```
int BLASFUNC(dge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798922"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 367 · prototype

```
int BLASFUNC(cge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798923"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 370 · prototype

```
int BLASFUNC(zge2mm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798924"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 374 · prototype

```
int BLASFUNC(strsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798925"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 375 · prototype

```
int BLASFUNC(dtrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798926"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 376 · prototype

```
int BLASFUNC(qtrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798927"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 377 · prototype

```
int BLASFUNC(ctrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798928"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 378 · prototype

```
int BLASFUNC(ztrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798929"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 379 · prototype

```
int BLASFUNC(xtrsm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798930"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 381 · prototype

```
int BLASFUNC(strmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798931"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 382 · prototype

```
int BLASFUNC(dtrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798932"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 383 · prototype

```
int BLASFUNC(qtrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798933"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 384 · prototype

```
int BLASFUNC(ctrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798934"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 385 · prototype

```
int BLASFUNC(ztrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798935"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 386 · prototype

```
int BLASFUNC(xtrmm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798936"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 388 · prototype

```
int BLASFUNC(ssymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798937"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 389 · prototype

```
int BLASFUNC(dsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798938"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 390 · prototype

```
int BLASFUNC(qsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798939"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 391 · prototype

```
int BLASFUNC(csymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798940"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 392 · prototype

```
int BLASFUNC(zsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798941"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 393 · prototype

```
int BLASFUNC(xsymm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798942"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 395 · prototype

```
int BLASFUNC(csymm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798943"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 396 · prototype

```
int BLASFUNC(zsymm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798944"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 397 · prototype

```
int BLASFUNC(xsymm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798945"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 399 · prototype

```
int BLASFUNC(ssyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798946"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 400 · prototype

```
int BLASFUNC(dsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798947"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 401 · prototype

```
int BLASFUNC(qsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798948"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 402 · prototype

```
int BLASFUNC(csyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798949"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 403 · prototype

```
int BLASFUNC(zsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798950"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 404 · prototype

```
int BLASFUNC(xsyrk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798951"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 406 · prototype

```
int BLASFUNC(ssyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798952"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 407 · prototype

```
int BLASFUNC(dsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798953"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 408 · prototype

```
int BLASFUNC(qsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798954"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 409 · prototype

```
int BLASFUNC(csyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798955"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 410 · prototype

```
int BLASFUNC(zsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798956"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 411 · prototype

```
int BLASFUNC(xsyr2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798957"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 413 · prototype

```
int BLASFUNC(chemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798958"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 414 · prototype

```
int BLASFUNC(zhemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798959"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 415 · prototype

```
int BLASFUNC(xhemm)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798960"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 417 · prototype

```
int BLASFUNC(chemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798961"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 419 · prototype

```
int BLASFUNC(zhemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798962"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 421 · prototype

```
int BLASFUNC(xhemm3m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798963"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 424 · prototype

```
int BLASFUNC(cherk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798964"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 425 · prototype

```
int BLASFUNC(zherk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798965"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 426 · prototype

```
int BLASFUNC(xherk)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798966"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 428 · prototype

```
int BLASFUNC(cher2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798967"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 429 · prototype

```
int BLASFUNC(zher2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798968"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 430 · prototype

```
int BLASFUNC(xher2k)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798969"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 431 · prototype

```
int BLASFUNC(cher2m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798970"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 432 · prototype

```
int BLASFUNC(zher2m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798971"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/blas.h, строка 433 · prototype

```
int BLASFUNC(xher2m)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798972"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 11 · prototype

```
int BLASFUNC(csymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798973"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 12 · prototype

```
int BLASFUNC(zsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798974"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 13 · prototype

```
int BLASFUNC(xsymv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798975"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 16 · prototype

```
int BLASFUNC(cspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798976"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 18 · prototype

```
int BLASFUNC(zspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798977"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 20 · prototype

```
int BLASFUNC(xspmv)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798978"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 23 · prototype

```
int BLASFUNC(csyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798979"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 25 · prototype

```
int BLASFUNC(zsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798980"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 27 · prototype

```
int BLASFUNC(xsyr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798981"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 30 · prototype

```
int BLASFUNC(cspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798982"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 32 · prototype

```
int BLASFUNC(zspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798983"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 34 · prototype

```
int BLASFUNC(xspr)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798984"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 37 · prototype

```
int BLASFUNC(sgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798985"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 39 · prototype

```
int BLASFUNC(dgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798986"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 41 · prototype

```
int BLASFUNC(cgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798987"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 43 · prototype

```
int BLASFUNC(zgemt)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798988"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 46 · prototype

```
int BLASFUNC(sgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798989"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 48 · prototype

```
int BLASFUNC(dgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798990"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 50 · prototype

```
int BLASFUNC(cgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798991"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 52 · prototype

```
int BLASFUNC(zgema)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798992"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 55 · prototype

```
int BLASFUNC(sgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798993"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 57 · prototype

```
int BLASFUNC(dgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798994"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 59 · prototype

```
int BLASFUNC(cgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798995"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 61 · prototype

```
int BLASFUNC(zgems)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798996"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 64 · prototype

```
int BLASFUNC(sgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798997"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 65 · prototype

```
int BLASFUNC(dgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798998"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 66 · prototype

```
int BLASFUNC(qgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1798999"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 67 · prototype

```
int BLASFUNC(cgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

<a id="sym-1799000"></a>

## BLASFUNC

Source/ThirdParty/Eigen/Eigen/src/misc/lapack.h, строка 68 · prototype

```
int BLASFUNC(zgetf2)
```

[Одноимённые определения макроса](macros.md#macro-45)

