# Записи 1868001–1869000

[По модулям](README.md) · [Предыдущий том](symbols-1868.md) · [Следующий том](symbols-1870.md)

<a id="sym-1868001"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 588 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::resize(SizeType n)
```

AST · строки 588–595

```
590 Если (n != mSize)
591   Операция — delete[] mData
592   Записывает в mData значение new T[n]
593   Записывает в mSize значение n
```

<a id="sym-1868002"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 600 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::fill(const ValueType & value)
```

AST · строки 600–603

```
602 Вызывает tbb::parallel_for(SizeRange(0, mSize), internal::FillOp<T>(mData, value))
```

<a id="sym-1868003"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::ScaleOp::ScaleOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 610 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::ScaleOp::ScaleOp(T * data_,const Scalar & s_)
```

AST · строки 610–610

```
610 Инициализирует — : data(data_), s(s_)
610 Пустое тело функции.
```

<a id="sym-1868004"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::ScaleOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 612 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::ScaleOp::operator ()(const SizeRange & range) const
```

AST · строки 612–614

```
613 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
613   Обновляет data[n] операцией *= с s
```

<a id="sym-1868005"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 624 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::scale(const Scalar & s)
```

AST · строки 624–627

```
626 Вызывает tbb::parallel_for(SizeRange(0, mSize), ScaleOp<Scalar>(mData, s))
```

<a id="sym-1868006"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::DeterministicDotProductOp::DeterministicDotProductOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 633 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::DeterministicDotProductOp::DeterministicDotProductOp(const T * a_,const T * b_,const SizeType binCount_,const SizeType arraySize_,T * reducetmp_)
```

AST · строки 633–635

```
634 Инициализирует — : a(a_), b(b_), binCount(binCount_), arraySize(arraySize_), reducetmp(reducetmp_)
635 Пустое тело функции.
```

<a id="sym-1868007"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::DeterministicDotProductOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 637 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::DeterministicDotProductOp::operator ()(const SizeRange & range) const
```

AST · строки 637–652

```
639 Объявляет — const SizeType binSize = arraySize / binCount;
642 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
643   Объявляет — const SizeType begin = n * binSize;
644   Объявляет — const SizeType end = (n == binCount-1) ? arraySize : begin + binSize;
647   Объявляет — T sum = zeroVal<T>();
648   Цикл — for (SizeType i = begin; i < end; ++i)
648     Обновляет sum операцией += с a[i] * b[i]
650   Записывает в reducetmp[n] значение sum
```

<a id="sym-1868008"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 664 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::dot(const Vector<T> & other) const
```

AST · строки 664–701

```
666 Вызывает OPENVDB_ASSERT(this->size() == other.size())
668 Объявляет — const T* aData = this->data();
669 Объявляет — const T* bData = other.data();
671 Объявляет — SizeType arraySize = this->size();
673 Объявляет — T result = zeroVal<T>();
675 Если (arraySize < 1024)
679   Цикл — for (SizeType n = 0; n < arraySize; ++n)
680     Обновляет result операцией += с aData[n] * bData[n]
683 Иначе
689   Объявляет — const SizeType binCount = 100;
690   Объявляет — T partialSums[100];
692   Вызывает tbb::parallel_for(SizeRange(0, binCount), DeterministicDotProductOp(aData, bData, binCount, arraySize, partialSums))
695   Цикл — for (SizeType n = 0; n < binCount; ++n)
696     Обновляет result операцией += с partialSums[n]
700 Возвращает result
```

<a id="sym-1868009"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::InfNormOp::InfNormOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 707 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::InfNormOp::InfNormOp(const T * data_)
```

AST · строки 707–707

```
707 Инициализирует — : data(data_)
707 Пустое тело функции.
```

<a id="sym-1868010"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::InfNormOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 709 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::InfNormOp::operator ()(const SizeRange & range,T maxValue) const
```

AST · строки 709–715

```
711 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
712   Записывает в maxValue значение Max(maxValue, Abs(data[n]))
714 Возвращает maxValue
```

<a id="sym-1868011"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::infNorm

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 723 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::infNorm() const
```

AST · строки 723–729

```
726 Объявляет — T result = tbb::parallel_reduce(SizeRange(0, this->size()), /*seed=*/zeroVal<T>(), InfNormOp(this->data()), /*join=*/[](T max1, T max2) { return Max(max1, max2); });
728 Возвращает result
```

<a id="sym-1868012"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::infNorm::__anon1808e5990102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 727 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::infNorm::__anon1808e5990102(T max1, T max2)
```

Лямбда AST · строки 727–727

```
727 Захват лямбды — []
727 Возвращает Max(max1, max2)
```

<a id="sym-1868013"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::IsFiniteOp::IsFiniteOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 735 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::IsFiniteOp::IsFiniteOp(const T * data_)
```

AST · строки 735–735

```
735 Инициализирует — : data(data_)
735 Пустое тело функции.
```

<a id="sym-1868014"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::IsFiniteOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 737 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::IsFiniteOp::operator ()(const SizeRange & range,bool finite) const
```

AST · строки 737–745

```
739 Если (finite)
740   Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
741     Если (!std::isfinite(data[n]))
741       Возвращает false
744 Возвращает finite
```

<a id="sym-1868015"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 753 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::isFinite() const
```

AST · строки 753–760

```
756 Объявляет — bool finite = tbb::parallel_reduce(SizeRange(0, this->size()), /*seed=*/true, IsFiniteOp(this->data()), /*join=*/[](bool finite1, bool finite2) { return (finite1 && finite2); });
759 Возвращает finite
```

<a id="sym-1868016"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::isFinite::__anon1808e5990202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 758 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::isFinite::__anon1808e5990202(bool finite1, bool finite2)
```

Лямбда AST · строки 758–758

```
758 Захват лямбды — []
758 Возвращает (finite1 && finite2)
```

<a id="sym-1868017"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::EqOp::EqOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 767 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::EqOp::EqOp(const T * a_,const OtherValueType * b_,T e)
```

AST · строки 767–767

```
767 Инициализирует — : a(a_), b(b_), eps(e)
767 Пустое тело функции.
```

<a id="sym-1868018"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::EqOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 769 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::EqOp::operator ()(const SizeRange & range,bool equal) const
```

AST · строки 769–777

```
771 Если (equal)
772   Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
773     Если (!isApproxEqual(a[n], b[n], eps))
773       Возвращает false
776 Возвращает equal
```

<a id="sym-1868019"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 788 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::eq(const Vector<OtherValueType> & other,ValueType eps) const
```

AST · строки 788–795

```
790 Если (this->size() != other.size())
790   Возвращает false
791 Объявляет — bool equal = tbb::parallel_reduce(SizeRange(0, this->size()), /*seed=*/true, EqOp<OtherValueType>(this->data(), other.data(), eps), /*join=*/[](bool eq1, bool eq2) { return (eq1 && eq2); });
794 Возвращает equal
```

<a id="sym-1868020"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::eq::__anon1808e5990302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 793 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::eq::__anon1808e5990302(bool eq1, bool eq2)
```

Лямбда AST · строки 793–793

```
793 Захват лямбды — []
793 Возвращает (eq1 && eq2)
```

<a id="sym-1868021"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 800 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::pcg::Vector::str() const
```

AST · строки 800–811

```
802 Объявляет — std::ostringstream ostr;
803 Операция — ostr << "["
804 Объявляет — std::string sep;
805 Цикл — for (SizeType n = 0, N = this->size(); n < N; ++n)
806   Операция — ostr << sep << (*this)[n]
807   Записывает в sep значение ", "
809 Операция — ostr << "]"
810 Возвращает ostr.str()
```

<a id="sym-1868022"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 819 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix(SizeType numRows)
```

AST · строки 819–828

```
820 Инициализирует — : mNumRows(numRows) , mValueArray(new ValueType[mNumRows * STENCIL_SIZE]) , mColumnIdxArray(new SizeType[mNumRows * STENCIL_SIZE]) , mRowSizeArray(new SizeType[mNumRows])
826 Вызывает tbb::parallel_for(SizeRange(0, mNumRows), internal::FillOp<SizeType>(mRowSizeArray.get(), /*value=*/0))
```

<a id="sym-1868023"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::MatrixCopyOp::MatrixCopyOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 834 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::MatrixCopyOp::MatrixCopyOp(const SparseStencilMatrix & from_,SparseStencilMatrix & to_)
```

AST · строки 834–835

```
834 Инициализирует — : from(&from_), to(&to_)
835 Пустое тело функции.
```

<a id="sym-1868024"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::MatrixCopyOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 837 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::MatrixCopyOp::operator ()(const SizeRange & range) const
```

AST · строки 837–847

```
839 Объявляет — const ValueType* fromVal = from->mValueArray.get();
840 Объявляет — const SizeType* fromCol = from->mColumnIdxArray.get();
841 Объявляет — ValueType* toVal = to->mValueArray.get();
842 Объявляет — SizeType* toCol = to->mColumnIdxArray.get();
843 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
844   Записывает в toVal[n] значение fromVal[n]
845   Записывает в toCol[n] значение fromCol[n]
```

<a id="sym-1868025"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 855 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::SparseStencilMatrix(const SparseStencilMatrix & other)
```

AST · строки 855–869

```
856 Инициализирует — : mNumRows(other.mNumRows) , mValueArray(new ValueType[mNumRows * STENCIL_SIZE]) , mColumnIdxArray(new SizeType[mNumRows * STENCIL_SIZE]) , mRowSizeArray(new SizeType[mNumRows])
861 Объявляет — SizeType size = mNumRows * STENCIL_SIZE;
864 Вызывает tbb::parallel_for(SizeRange(0, size), MatrixCopyOp(/*from=*/other, /*to=*/*this))
867 Вызывает tbb::parallel_for(SizeRange(0, mNumRows), internal::CopyOp<SizeType>(/*from=*/other.mRowSizeArray.get(), /*to=*/mRowSizeArray.get()))
```

<a id="sym-1868026"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 874 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::setValue(SizeType row,SizeType col,const ValueType & val)
```

AST · строки 874–879

```
877 Вызывает OPENVDB_ASSERT(row < mNumRows)
878 Вызывает this->getRowEditor(row).setValue(col, val)
```

<a id="sym-1868027"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 884 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getValue(SizeType row,SizeType col) const
```

AST · строки 884–888

```
886 Вызывает OPENVDB_ASSERT(row < mNumRows)
887 Возвращает this->getConstRow(row).getValue(col)
```

<a id="sym-1868028"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 893 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::operator ()(SizeType row,SizeType col) const
```

Возвращает результат this->getValue с аргументами row,col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает this->getValue(row,col)
```

<a id="sym-1868029"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowScaleOp::RowScaleOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 903 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowScaleOp::RowScaleOp(SparseStencilMatrix & m,const Scalar & s_)
```

AST · строки 903–903

```
903 Инициализирует — : mat(&m), s(s_)
903 Пустое тело функции.
```

<a id="sym-1868030"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowScaleOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 905 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowScaleOp::operator ()(const SizeRange & range) const
```

AST · строки 905–911

```
907 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
908   Объявляет — RowEditor row = mat->getRowEditor(n);
909   Вызывает row.scale(s)
```

<a id="sym-1868031"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 921 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::scale(const Scalar & s)
```

AST · строки 921–925

```
924 Вызывает tbb::parallel_for(SizeRange(0, mNumRows), RowScaleOp<Scalar>(*this, s))
```

<a id="sym-1868032"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::VecMultOp::VecMultOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 932 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::VecMultOp::VecMultOp(const SparseStencilMatrix & m,const VecValueType * i,VecValueType * o)
```

AST · строки 932–933

```
932 Инициализирует — : mat(&m), in(i), out(o)
933 Пустое тело функции.
```

<a id="sym-1868033"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::VecMultOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 935 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::VecMultOp::operator ()(const SizeRange & range) const
```

AST · строки 935–941

```
937 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
938   Объявляет — ConstRow row = mat->getConstRow(n);
939   Записывает в out[n] значение row.dot(in, mat->numRows())
```

<a id="sym-1868034"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 952 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply(const Vector<VecValueType> & inVec,Vector<VecValueType> & resultVec) const
```

AST · строки 952–965

```
955 Если (inVec.size() != mNumRows)
956   Вызывает OPENVDB_THROW(ArithmeticError, "matrix and input vector have incompatible sizes (" << mNumRows << "x" << mNumRows << " vs. " << inVec.size() << ")")
959 Если (resultVec.size() != mNumRows)
960   Вызывает OPENVDB_THROW(ArithmeticError, "matrix and result vector have incompatible sizes (" << mNumRows << "x" << mNumRows << " vs. " << resultVec.size() << ")")
964 Вызывает vectorMultiply(inVec.data(), resultVec.data())
```

<a id="sym-1868035"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 971 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::vectorMultiply(const VecValueType * inVec,VecValueType * resultVec) const
```

AST · строки 971–977

```
975 Вызывает tbb::parallel_for(SizeRange(0, mNumRows), VecMultOp<VecValueType>(*this, inVec, resultVec))
```

<a id="sym-1868036"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::EqOp::EqOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 984 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::EqOp::EqOp(const SparseStencilMatrix & a_,const SparseStencilMatrix<OtherValueType,STENCIL_SIZE> & b_,ValueType e)
```

AST · строки 984–986

```
985 Инициализирует — : a(&a_), b(&b_), eps(e)
986 Пустое тело функции.
```

<a id="sym-1868037"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::EqOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 988 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::EqOp::operator ()(const SizeRange & range,bool equal) const
```

AST · строки 988–996

```
990 Если (equal)
991   Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
992     Если (!a->getConstRow(n).eq(b->getConstRow(n), eps))
992       Возвращает false
995 Возвращает equal
```

<a id="sym-1868038"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1007 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::eq(const SparseStencilMatrix<OtherValueType,STENCIL_SIZE> & other,ValueType eps) const
```

AST · строки 1007–1015

```
1010 Если (this->numRows() != other.numRows())
1010   Возвращает false
1011 Объявляет — bool equal = tbb::parallel_reduce(SizeRange(0, this->numRows()), /*seed=*/true, EqOp<OtherValueType>(*this, other, eps), /*join=*/[](bool eq1, bool eq2) { return (eq1 && eq2); });
1014 Возвращает equal
```

<a id="sym-1868039"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::eq::__anon1808e5990402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1013 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::eq::__anon1808e5990402(bool eq1, bool eq2)
```

Лямбда AST · строки 1013–1013

```
1013 Захват лямбды — []
1013 Возвращает (eq1 && eq2)
```

<a id="sym-1868040"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::IsFiniteOp::IsFiniteOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1021 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::IsFiniteOp::IsFiniteOp(const SparseStencilMatrix & m)
```

AST · строки 1021–1021

```
1021 Инициализирует — : mat(&m)
1021 Пустое тело функции.
```

<a id="sym-1868041"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::IsFiniteOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1023 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::IsFiniteOp::operator ()(const SizeRange & range,bool finite) const
```

AST · строки 1023–1034

```
1025 Если (finite)
1026   Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
1027     Объявляет — const ConstRow row = mat->getConstRow(n);
1028     Цикл — for (ConstValueIter it = row.cbegin(); it; ++it)
1029       Если (!std::isfinite(*it))
1029         Возвращает false
1033 Возвращает finite
```

<a id="sym-1868042"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1042 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::isFinite() const
```

AST · строки 1042–1048

```
1045 Объявляет — bool finite = tbb::parallel_reduce(SizeRange(0, this->numRows()), /*seed=*/true, IsFiniteOp(*this), /*join=*/[](bool finite1, bool finite2) { return (finite1&&finite2); });
1047 Возвращает finite
```

<a id="sym-1868043"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::isFinite::__anon1808e5990502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1046 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::isFinite::__anon1808e5990502(bool finite1, bool finite2)
```

Лямбда AST · строки 1046–1046

```
1046 Захват лямбды — []
1046 Возвращает (finite1&&finite2)
```

<a id="sym-1868044"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1053 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::str() const
```

AST · строки 1053–1060

```
1055 Объявляет — std::ostringstream ostr;
1056 Цикл — for (SizeType n = 0, N = this->size(); n < N; ++n)
1057   Операция — ostr << n << ": " << this->getConstRow(n).str() << "\n"
1059 Возвращает ostr.str()
```

<a id="sym-1868045"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getRowEditor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1065 · function

```
SparseStencilMatrix<ValueType,STENCIL_SIZE>::RowEditor openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getRowEditor(SizeType i)
```

AST · строки 1065–1070

```
1067 Вызывает OPENVDB_ASSERT(i < mNumRows)
1068 Объявляет — const SizeType head = i * STENCIL_SIZE;
1069 Возвращает RowEditor(&mValueArray[head], &mColumnIdxArray[head], mRowSizeArray[i], mNumRows)
```

<a id="sym-1868046"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getConstRow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1075 · function

```
SparseStencilMatrix<ValueType,STENCIL_SIZE>::ConstRow openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::getConstRow(SizeType i) const
```

AST · строки 1075–1080

```
1077 Вызывает OPENVDB_ASSERT(i < mNumRows)
1078 Объявляет — const SizeType head = i * STENCIL_SIZE;
1079 Возвращает ConstRow(&mValueArray[head], &mColumnIdxArray[head], mRowSizeArray[i])
```

<a id="sym-1868047"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::find

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1086 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::find(SizeType columnIdx) const
```

Границы Ctags · строки 1086–1095

```
1088 Если (this->empty())
1088   Возвращает mData.mSize
1092 Объявляет — const SizeType* colPtr = std::lower_bound(mData.mCols, mData.mCols + mData.mSize, columnIdx);
1094 Возвращает static_cast<SizeType>(colPtr - mData.mCols)
```

<a id="sym-1868048"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1101 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue(SizeType columnIdx,bool & active) const
```

Границы Ctags · строки 1101–1111

```
1104 Записывает в active значение false
1105 Объявляет — SizeType idx = this->find(columnIdx);
1106 Если (idx < this->size() && this->column(idx) == columnIdx)
1107   Записывает в active значение true
1108   Возвращает this->value(idx)
1110 Возвращает SparseStencilMatrix::sZeroValue
```

<a id="sym-1868049"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1116 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::getValue(SizeType columnIdx) const
```

Границы Ctags · строки 1116–1123

```
1118 Объявляет — SizeType idx = this->find(columnIdx);
1119 Если (idx < this->size() && this->column(idx) == columnIdx)
1120   Возвращает this->value(idx)
1122 Возвращает SparseStencilMatrix::sZeroValue
```

<a id="sym-1868050"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::cbegin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1129 · function

```
SparseStencilMatrix<ValueType,STENCIL_SIZE>::ConstValueIter openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::cbegin() const
```

Возвращает результат ConstValueIter с аргументами mData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1129–1132

```
1131 Возвращает ConstValueIter(mData)
```

<a id="sym-1868051"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1139 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::eq(const RowBase<OtherDataType> & other,ValueType eps) const
```

Границы Ctags · строки 1139–1148

```
1142 Если (this->size() != other.size())
1142   Возвращает false
1143 Цикл — for (ConstValueIter it = cbegin(), oit = other.cbegin(); it || oit; ++it, ++oit)
1144   Если (it.column() != oit.column())
1144     Возвращает false
1145   Если (!isApproxEqual(*it, *oit, eps))
1145     Возвращает false
1147 Возвращает true
```

<a id="sym-1868052"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1155 · function

```
VecValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot(const VecValueType * inVec,SizeType vecSize) const
```

Границы Ctags · строки 1155–1163

```
1158 Объявляет — VecValueType result = zeroVal<VecValueType>();
1159 Цикл — for (SizeType idx = 0, N = std::min(vecSize, this->size()); idx < N; ++idx)
1160   Обновляет result операцией += с static_cast<VecValueType>(this->value(idx) * inVec[this->column(idx)])
1162 Возвращает result
```

<a id="sym-1868053"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1169 · function

```
VecValueType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::dot(const Vector<VecValueType> & inVec) const
```

Границы Ctags · строки 1169–1173

```
1172 Возвращает dot(inVec.data(), inVec.size())
```

<a id="sym-1868054"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1179 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowBase::str() const
```

Границы Ctags · строки 1179–1188

```
1181 Объявляет — std::ostringstream ostr;
1182 Объявляет — std::string sep;
1183 Цикл — for (SizeType n = 0, N = this->size(); n < N; ++n)
1184   Операция — ostr << sep << "(" << this->column(n) << ", " << this->value(n) << ")"
1185   Записывает в sep значение ", "
1187 Возвращает ostr.str()
```

<a id="sym-1868055"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstRow::ConstRow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1193 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::ConstRow::ConstRow(const ValueType * valueHead,const SizeType * columnHead,const SizeType & rowSize)
```

Границы Ctags · строки 1193–1198

```
1197 Пустое тело функции.
```

<a id="sym-1868056"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::RowEditor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1203 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::RowEditor(ValueType * valueHead,SizeType * columnHead,SizeType & rowSize,SizeType colSize)
```

Границы Ctags · строки 1203–1207

```
1206 Пустое тело функции.
```

<a id="sym-1868057"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1212 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::clear()
```

Границы Ctags · строки 1212–1216

```
1215 Записывает в RowBase<>::mData.mSize значение 0
```

<a id="sym-1868058"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1221 · function

```
SizeType openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::setValue(SizeType column,const ValueType & value)
```

Границы Ctags · строки 1221–1257

```
1224 Вызывает OPENVDB_ASSERT(column < mNumColumns)
1226 Объявляет — RowData& data = RowBase<>::mData;
1230 Объявляет — SizeType offset = this->find(column);
1232 Если (offset < data.mSize && data.mCols[offset] == column)
1234   Записывает в data.mVals[offset] значение value
1235   Возвращает data.mSize
1239 Вызывает OPENVDB_ASSERT(data.mSize < this->capacity())
1241 Если (offset >= data.mSize)
1243   Записывает в data.mVals[data.mSize] значение value
1244   Записывает в data.mCols[data.mSize] значение column
1245 Иначе
1247   Цикл — for (SizeType i = data.mSize; i > offset; --i)
1248     Записывает в data.mVals[i] значение data.mVals[i - 1]
1249     Записывает в data.mCols[i] значение data.mCols[i - 1]
1251   Записывает в data.mVals[offset] значение value
1252   Записывает в data.mCols[offset] значение column
1254 Операция — ++data.mSize
1256 Возвращает data.mSize
```

<a id="sym-1868059"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1263 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::SparseStencilMatrix::RowEditor::scale(const Scalar & s)
```

Границы Ctags · строки 1263–1268

```
1265 Цикл — for (int idx = 0, N = this->size(); idx < N; ++idx)
1266   Обновляет RowBase<>::mData.mVals[idx] операцией *= с s
```

<a id="sym-1868060"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::JacobiPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1288 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::JacobiPreconditioner(const MatrixType & A)
```

AST · строки 1288–1292

```
1288 Инициализирует — : BaseType(A), mDiag(A.numRows())
1291 Вызывает tbb::parallel_for(SizeRange(0, A.numRows()), InitOp(A, mDiag.data()))
```

<a id="sym-1868061"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::~JacobiPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1294 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::~JacobiPreconditioner()
```

Явное объявление · строки 1294–1294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868062"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1296 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::apply(const Vector<ValueType> & r,Vector<ValueType> & z)
```

AST · строки 1296–1304

```
1298 Объявляет — const SizeType size = mDiag.size();
1300 Вызывает OPENVDB_ASSERT(r.size() == z.size())
1301 Вызывает OPENVDB_ASSERT(r.size() == size)
1303 Вызывает tbb::parallel_for(SizeRange(0, size), ApplyOp(mDiag.data(), r.data(), z.data()))
```

<a id="sym-1868063"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1307 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::isFinite() const
```

Возвращает результат mDiag.isFinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1307

```
1307 Возвращает mDiag.isFinite()
```

<a id="sym-1868064"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::InitOp::InitOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1313 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::InitOp::InitOp(const MatrixType & m,ValueType * v)
```

AST · строки 1313–1313

```
1313 Инициализирует — : mat(&m), vec(v)
1313 Пустое тело функции.
```

<a id="sym-1868065"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::InitOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1314 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::InitOp::operator ()(const SizeRange & range) const
```

AST · строки 1314–1320

```
1315 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
1316   Объявляет — const ValueType val = mat->getValue(n, n);
1317   Вызывает OPENVDB_ASSERT(!isApproxZero(val, ValueType(0.0001)))
1318   Записывает в vec[n] значение static_cast<ValueType>(1.0 / val)
```

<a id="sym-1868066"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::ApplyOp::ApplyOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1327 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::ApplyOp::ApplyOp(const ValueType * x_,const ValueType * y_,ValueType * out_)
```

AST · строки 1327–1328

```
1327 Инициализирует — : x(x_), y(y_), out(out_)
1328 Пустое тело функции.
```

<a id="sym-1868067"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::ApplyOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1329 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::JacobiPreconditioner::ApplyOp::operator ()(const SizeRange & range) const
```

AST · строки 1329–1331

```
1330 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
1330   Записывает в out[n] значение x[n] * y[n]
```

<a id="sym-1868068"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::IncompleteCholeskyPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1357 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::IncompleteCholeskyPreconditioner(const MatrixType & matrix)
```

AST · строки 1357–1448

```
1358 Инициализирует — : BaseType(matrix) , mLowerTriangular(matrix.numRows()) , mUpperTriangular(matrix.numRows()) , mTempVec(matrix.numRows())
1364 Объявляет — const SizeType numRows = mLowerTriangular.numRows();
1367 Вызывает tbb::parallel_for(SizeRange(0, numRows), CopyToLowerOp(matrix, mLowerTriangular))
1387 Записывает в mPassedCompatibilityCondition значение true
1389 Цикл — for (SizeType k = 0; k < numRows; ++k)
1391   Объявляет — TriangleConstRow crow_k = mLowerTriangular.getConstRow(k);
1392   Объявляет — ValueType diagonalValue = crow_k.getValue(k);
1395   Если (diagonalValue < 1.e-5)
1396     Записывает в mPassedCompatibilityCondition значение false
1397     Выходит из ближайшего цикла или switch — break;
1400   Записывает в diagonalValue значение Sqrt(diagonalValue)
1402   Объявляет — TriangleRowEditor row_k = mLowerTriangular.getRowEditor(k);
1403   Вызывает row_k.setValue(k, diagonalValue)
1406   Объявляет — typename MatrixType::ConstRow srcRow = matrix.getConstRow(k);
1407   Объявляет — typename MatrixType::ConstValueIter citer = srcRow.cbegin();
1408   Цикл — for ( ; citer; ++citer)
1409     Объявляет — SizeType ii = citer.column();
1410     Если (ii < k+1)
1410       Переходит к следующей итерации — continue;
1412     Объявляет — TriangleRowEditor row_ii = mLowerTriangular.getRowEditor(ii);
1414     Вызывает row_ii.setValue(k, *citer / diagonalValue)
1418   Вызывает citer.reset()
1419   Цикл — for ( ; citer; ++citer)
1420     Объявляет — SizeType j = citer.column();
1421     Если (j < k+1)
1421       Переходит к следующей итерации — continue;
1423     Объявляет — TriangleConstRow row_j = mLowerTriangular.getConstRow(j);
1424     Объявляет — ValueType a_jk = row_j.getValue(k);
1428     Объявляет — typename MatrixType::ConstRow mask = matrix.getConstRow(j);
1429     Объявляет — typename MatrixType::ConstValueIter maskIter = mask.cbegin();
1430     Цикл — for ( ; maskIter; ++maskIter)
1431       Объявляет — SizeType i = maskIter.column();
1432       Если (i < j)
1432         Переходит к следующей итерации — continue;
1434       Объявляет — TriangleConstRow crow_i = mLowerTriangular.getConstRow(i);
1435       Объявляет — ValueType a_ij = crow_i.getValue(j);
1436       Объявляет — ValueType a_ik = crow_i.getValue(k);
1437       Объявляет — TriangleRowEditor row_i = mLowerTriangular.getRowEditor(i);
1438       Обновляет a_ij операцией -= с a_ik * a_jk
1440       Вызывает row_i.setValue(j, a_ij)
1446 Вызывает tbb::parallel_for(SizeRange(0, numRows), TransposeOp(matrix, mLowerTriangular, mUpperTriangular))
```

<a id="sym-1868069"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::~IncompleteCholeskyPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1450 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::~IncompleteCholeskyPreconditioner()
```

Явное объявление · строки 1450–1450

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868070"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1452 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::isValid() const
```

AST · строки 1452–1452

```
1452 Возвращает mPassedCompatibilityCondition
```

<a id="sym-1868071"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1454 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::apply(const Vector<ValueType> & rVec,Vector<ValueType> & zVec)
```

AST · строки 1454–1500

```
1456 Если (!mPassedCompatibilityCondition)
1457   Вызывает OPENVDB_THROW(ArithmeticError, "invalid Cholesky decomposition")
1462 Объявляет — SizeType size = mLowerTriangular.numRows();
1464 Вызывает zVec.fill(zeroVal<ValueType>())
1465 Объявляет — ValueType* zData = zVec.data();
1467 Если (size == 0)
1467   Завершает вызов без значения
1469 Вызывает OPENVDB_ASSERT(rVec.size() == size)
1470 Вызывает OPENVDB_ASSERT(zVec.size() == size)
1473 Вызывает mTempVec.fill(zeroVal<ValueType>())
1474 Объявляет — ValueType* tmpData = mTempVec.data();
1475 Объявляет — const ValueType* rData = rVec.data();
1478 Цикл — for (SizeType i = 0; i < size; ++i)
1479   Объявляет — typename TriangularMatrix::ConstRow row = mLowerTriangular.getConstRow(i);
1480   Объявляет — ValueType diagonal = row.getValue(i);
1481   Объявляет — ValueType dot = row.dot(mTempVec);
1482   Записывает в tmpData[i] значение (rData[i] - dot) / diagonal
1483   Если (!std::isfinite(tmpData[i]))
1484     Вызывает OPENVDB_LOG_DEBUG_RUNTIME("1 diagonal was " << diagonal)
1485     Вызывает OPENVDB_LOG_DEBUG_RUNTIME("1a diagonal " << row.getValue(i))
1490 Цикл — for (SizeType ii = 0; ii < size; ++ii)
1491   Объявляет — SizeType i = size - 1 - ii;
1492   Объявляет — typename TriangularMatrix::ConstRow row = mUpperTriangular.getConstRow(i);
1493   Объявляет — ValueType diagonal = row.getValue(i);
1494   Объявляет — ValueType dot = row.dot(zVec);
1495   Записывает в zData[i] значение (tmpData[i] - dot) / diagonal
1496   Если (!std::isfinite(zData[i]))
1497     Вызывает OPENVDB_LOG_DEBUG_RUNTIME("2 diagonal was " << diagonal)
```

<a id="sym-1868072"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::lowerMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1502 · function

```
const TriangularMatrix & openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::lowerMatrix() const
```

Границы Ctags · строки 1502–1502

```
1502 Возвращает mLowerTriangular
```

<a id="sym-1868073"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::upperMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1503 · function

```
const TriangularMatrix & openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::upperMatrix() const
```

Границы Ctags · строки 1503–1503

```
1503 Возвращает mUpperTriangular
```

<a id="sym-1868074"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::CopyToLowerOp::CopyToLowerOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1509 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::CopyToLowerOp::CopyToLowerOp(const MatrixType & m,TriangularMatrix & l)
```

AST · строки 1509–1509

```
1509 Инициализирует — : mat(&m), lower(&l)
1509 Пустое тело функции.
```

<a id="sym-1868075"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::CopyToLowerOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1510 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::CopyToLowerOp::operator ()(const SizeRange & range) const
```

AST · строки 1510–1520

```
1511 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
1512   Объявляет — typename TriangularMatrix::RowEditor outRow = lower->getRowEditor(n);
1513   Вызывает outRow.clear()
1514   Объявляет — typename MatrixType::ConstRow inRow = mat->getConstRow(n);
1515   Цикл — for (typename MatrixType::ConstValueIter it = inRow.cbegin(); it; ++it)
1516     Если (it.column() > n)
1516       Переходит к следующей итерации — continue;
1517     Вызывает outRow.setValue(it.column(), *it)
```

<a id="sym-1868076"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::TransposeOp::TransposeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1527 · function

```
openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::TransposeOp::TransposeOp(const MatrixType & m,const TriangularMatrix & l,TriangularMatrix & u)
```

AST · строки 1527–1528

```
1527 Инициализирует — : mat(&m), lower(&l), upper(&u)
1528 Пустое тело функции.
```

<a id="sym-1868077"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::TransposeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1529 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::IncompleteCholeskyPreconditioner::TransposeOp::operator ()(const SizeRange & range) const
```

AST · строки 1529–1541

```
1530 Цикл — for (SizeType n = range.begin(), N = range.end(); n < N; ++n)
1531   Объявляет — typename TriangularMatrix::RowEditor outRow = upper->getRowEditor(n);
1532   Вызывает outRow.clear()
1534   Объявляет — typename MatrixType::ConstRow inRow = mat->getConstRow(n);
1535   Цикл — for (typename MatrixType::ConstValueIter it = inRow.cbegin(); it; ++it)
1536     Объявляет — const SizeType column = it.column();
1537     Если (column < n)
1537       Переходит к следующей итерации — continue;
1538     Вызывает outRow.setValue(column, lower->getValue(column, n))
```

<a id="sym-1868078"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::axpy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1560 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::axpy(const T & a,const T * xVec,const T * yVec,T * resultVec,SizeType size)
```

AST · строки 1560–1563

```
1562 Вызывает tbb::parallel_for(SizeRange(0, size), LinearOp<T>(a, xVec, yVec, resultVec))
```

<a id="sym-1868079"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::axpy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1568 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::axpy(const T & a,const Vector<T> & xVec,const Vector<T> & yVec,Vector<T> & result)
```

AST · строки 1568–1573

```
1570 Вызывает OPENVDB_ASSERT(xVec.size() == yVec.size())
1571 Вызывает OPENVDB_ASSERT(xVec.size() == result.size())
1572 Вызывает axpy(a, xVec.data(), yVec.data(), result.data(), xVec.size())
```

<a id="sym-1868080"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::computeResidual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1579 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::computeResidual(const MatrixOperator & A,const VecValueType * x,const VecValueType * b,VecValueType * r)
```

AST · строки 1579–1586

```
1583 Вызывает A.vectorMultiply(x, r)
1585 Вызывает tbb::parallel_for(SizeRange(0, A.numRows()), LinearOp<VecValueType>(-1.0, r, b, r))
```

<a id="sym-1868081"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::computeResidual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1591 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::pcg::internal::computeResidual(const MatrixOperator & A,const Vector<T> & x,const Vector<T> & b,Vector<T> & r)
```

AST · строки 1591–1598

```
1593 Вызывает OPENVDB_ASSERT(x.size() == b.size())
1594 Вызывает OPENVDB_ASSERT(x.size() == r.size())
1595 Вызывает OPENVDB_ASSERT(x.size() == A.numRows())
1597 Вызывает computeResidual(A, x.data(), b.data(), r.data())
```

<a id="sym-1868082"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1608 · function

```
State openvdb::OPENVDB_VERSION_NAME::math::pcg::solve(const PositiveDefMatrix & Amat,const Vector<typename PositiveDefMatrix::ValueType> & bVec,Vector<typename PositiveDefMatrix::ValueType> & xVec,Preconditioner<typename PositiveDefMatrix::ValueType> & precond,const State & termination)
```

AST · строки 1608–1617

```
1615 Объявляет — util::NullInterrupter interrupter;
1616 Возвращает solve(Amat, bVec, xVec, precond, interrupter, termination)
```

<a id="sym-1868083"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pcg::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/ConjGradient.h, строка 1622 · function

```
State openvdb::OPENVDB_VERSION_NAME::math::pcg::solve(const PositiveDefMatrix & Amat,const Vector<typename PositiveDefMatrix::ValueType> & bVec,Vector<typename PositiveDefMatrix::ValueType> & xVec,Preconditioner<typename PositiveDefMatrix::ValueType> & precond,Interrupter & interrupter,const State & termination)
```

AST · строки 1622–1760

```
1630 Операция — using ValueType = typename PositiveDefMatrix::ValueType;
1631 Операция — using VectorType = Vector<ValueType>;
1633 Объявляет — State result;
1634 Записывает в result.success значение false
1635 Записывает в result.iterations значение 0
1636 Записывает в result.relativeError значение 0.0
1637 Записывает в result.absoluteError значение 0.0
1639 Объявляет — const SizeType size = Amat.numRows();
1640 Если (size == 0)
1641   Вызывает OPENVDB_LOG_WARN("pcg::solve(): matrix has dimension zero")
1642   Возвращает result
1644 Если (size != bVec.size())
1645   Вызывает OPENVDB_THROW(ArithmeticError, "A and b have incompatible sizes" << size << "x" << size << " vs. " << bVec.size() << ")")
1648 Если (size != xVec.size())
1649   Вызывает OPENVDB_THROW(ArithmeticError, "A and x have incompatible sizes" << size << "x" << size << " vs. " << xVec.size() << ")")
1654 Объявляет — VectorType zVec(size);
1655 Объявляет — VectorType pVec(size);
1656 Объявляет — VectorType qVec(size);
1659 Объявляет — const ValueType tmp = bVec.infNorm();
1660 Объявляет — const ValueType infNormOfB = isZero(tmp) ? ValueType(1) : tmp;
1663 Объявляет — VectorType rVec(size);
1665 Вызывает internal::computeResidual(Amat, xVec, bVec, rVec)
1667 Вызывает OPENVDB_ASSERT(rVec.isFinite())
1670 Записывает в result.absoluteError значение static_cast<double>(rVec.infNorm())
1671 Записывает в result.relativeError значение static_cast<double>(result.absoluteError / infNormOfB)
1672 Если (result.relativeError <= termination.relativeError)
1673   Записывает в result.success значение true
1674   Возвращает result
1679 Объявляет — ValueType rDotZPrev(1);
1682 Объявляет — ValueType minL2Error = std::numeric_limits<ValueType>::max();
1683 Объявляет — ValueType l2Error;
1685 Объявляет — int iteration = 0;
1686 Цикл — for ( ; iteration < termination.iterations; ++iteration)
1688   Если (interrupter.wasInterrupted())
1689     Вызывает OPENVDB_THROW(RuntimeError, "conjugate gradient solver was interrupted")
1692   Вызывает OPENVDB_LOG_DEBUG_RUNTIME("pcg::solve() " << result)
1694   Записывает в result.iterations значение iteration + 1
1698   Вызывает precond.apply(rVec, zVec)
1701   Объявляет — const ValueType rDotZ = rVec.dot(zVec);
1702   Вызывает OPENVDB_ASSERT(std::isfinite(rDotZ))
1704   Если (0 == iteration)
1706     Записывает в pVec значение zVec
1707   Иначе
1708     Объявляет — const ValueType beta = rDotZ / rDotZPrev;
1710     Вызывает internal::axpy(beta, pVec, zVec, /*result */pVec)
1714   Вызывает Amat.vectorMultiply(pVec, qVec)
1717   Объявляет — const ValueType pAp = pVec.dot(qVec);
1718   Вызывает OPENVDB_ASSERT(std::isfinite(pAp))
1720   Объявляет — const ValueType alpha = rDotZ / pAp;
1721   Записывает в rDotZPrev значение rDotZ
1724   Вызывает internal::axpy(alpha, pVec, xVec, /*result=*/xVec)
1727   Вызывает internal::axpy(-alpha, qVec, rVec, /*result=*/rVec)
1730   Записывает в l2Error значение rVec.l2Norm()
1731   Записывает в minL2Error значение Min(l2Error, minL2Error)
1733   Записывает в result.absoluteError значение static_cast<double>(rVec.infNorm())
1734   Записывает в result.relativeError значение static_cast<double>(result.absoluteError / infNormOfB)
1736   Если (l2Error > 2 * minL2Error)
1738     Записывает в result.success значение false
1739     Выходит из ближайшего цикла или switch — break;
1741   Если (!std::isfinite(result.absoluteError))
1743     Записывает в result.success значение false
1744     Выходит из ближайшего цикла или switch — break;
1746   Если (result.absoluteError <= termination.absoluteError)
1748     Записывает в result.success значение true
1749     Выходит из ближайшего цикла или switch — break;
1751   Если (result.relativeError <= termination.relativeError)
1753     Записывает в result.success значение true
1754     Выходит из ближайшего цикла или switch — break;
1757 Вызывает OPENVDB_LOG_DEBUG_RUNTIME("pcg::solve() " << result)
1759 Возвращает result
```

<a id="sym-1868084"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 36 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord()
```

AST · строки 36–36

```
36 Инициализирует — : mVec{{0, 0, 0}}
36 Пустое тело функции.
```

<a id="sym-1868085"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 37 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord(Int32 xyz)
```

AST · строки 37–37

```
37 Инициализирует — : mVec{{xyz, xyz, xyz}}
37 Пустое тело функции.
```

<a id="sym-1868086"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 38 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord(Int32 x,Int32 y,Int32 z)
```

AST · строки 38–38

```
38 Инициализирует — : mVec{{x, y, z}}
38 Пустое тело функции.
```

<a id="sym-1868087"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 39 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord(const Vec3i & v)
```

AST · строки 39–39

```
39 Инициализирует — : mVec{{v[0], v[1], v[2]}}
39 Пустое тело функции.
```

<a id="sym-1868088"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 40 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord(const Vec3I & v)
```

AST · строки 40–40

```
40 Инициализирует — : mVec{{Int32(v[0]), Int32(v[1]), Int32(v[2])}}
40 Пустое тело функции.
```

<a id="sym-1868089"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 41 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Coord::Coord(const Int32 * v)
```

AST · строки 41–41

```
41 Инициализирует — : mVec{{v[0], v[1], v[2]}}
41 Пустое тело функции.
```

<a id="sym-1868090"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 44 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::min()
```

AST · строки 44–44

```
44 Возвращает Coord(Limits::min())
```

<a id="sym-1868091"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 47 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::max()
```

AST · строки 47–47

```
47 Возвращает Coord(Limits::max())
```

<a id="sym-1868092"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::round

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 51 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::round(const Vec3<T> & xyz)
```

AST · строки 51–54

```
53 Возвращает Coord(Int32(Round(xyz[0])), Int32(Round(xyz[1])), Int32(Round(xyz[2])))
```

<a id="sym-1868093"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::floor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 57 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::floor(const Vec3<T> & xyz)
```

AST · строки 57–60

```
59 Возвращает Coord(Int32(Floor(xyz[0])), Int32(Floor(xyz[1])), Int32(Floor(xyz[2])))
```

<a id="sym-1868094"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::ceil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 64 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::ceil(const Vec3<T> & xyz)
```

AST · строки 64–67

```
66 Возвращает Coord(Int32(Ceil(xyz[0])), Int32(Ceil(xyz[1])), Int32(Ceil(xyz[2])))
```

<a id="sym-1868095"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 70 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::reset(Int32 x,Int32 y,Int32 z)
```

Границы Ctags · строки 70–76

```
72 Записывает в mVec[0] значение x
73 Записывает в mVec[1] значение y
74 Записывает в mVec[2] значение z
75 Возвращает *this
```

<a id="sym-1868096"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 78 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::reset(Int32 xyz)
```

Возвращает результат this->reset с аргументами xyz, xyz, xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–78

```
78 Возвращает this->reset(xyz, xyz, xyz)
```

<a id="sym-1868097"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::setX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 80 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::setX(Int32 x)
```

Границы Ctags · строки 80–80

```
80 Записывает в mVec[0] значение x
80 Возвращает *this
```

<a id="sym-1868098"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::setY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 81 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::setY(Int32 y)
```

Границы Ctags · строки 81–81

```
81 Записывает в mVec[1] значение y
81 Возвращает *this
```

<a id="sym-1868099"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::setZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 82 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::setZ(Int32 z)
```

Границы Ctags · строки 82–82

```
82 Записывает в mVec[2] значение z
82 Возвращает *this
```

<a id="sym-1868100"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 84 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::offset(Int32 dx,Int32 dy,Int32 dz)
```

Границы Ctags · строки 84–90

```
86 Обновляет mVec[0] операцией += с dx
87 Обновляет mVec[1] операцией += с dy
88 Обновляет mVec[2] операцией += с dz
89 Возвращает *this
```

<a id="sym-1868101"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 91 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::offset(Int32 n)
```

Возвращает результат this->offset с аргументами n, n, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает this->offset(n, n, n)
```

<a id="sym-1868102"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::offsetBy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 92 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::offsetBy(Int32 dx,Int32 dy,Int32 dz) const
```

Возвращает результат Coord с аргументами mVec[0] + dx, mVec[1] + dy, mVec[2] + dz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Coord(mVec[0] + dx, mVec[1] + dy, mVec[2] + dz)
```

<a id="sym-1868103"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::offsetBy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 96 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::offsetBy(Int32 n) const
```

Возвращает результат offsetBy с аргументами n, n, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает offsetBy(n, n, n)
```

<a id="sym-1868104"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 98 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator +=(const Coord & rhs)
```

Границы Ctags · строки 98–104

```
100 Обновляет mVec[0] операцией += с rhs[0]
101 Обновляет mVec[1] операцией += с rhs[1]
102 Обновляет mVec[2] операцией += с rhs[2]
103 Возвращает *this
```

<a id="sym-1868105"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 105 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator -=(const Coord & rhs)
```

Границы Ctags · строки 105–111

```
107 Обновляет mVec[0] операцией -= с rhs[0]
108 Обновляет mVec[1] операцией -= с rhs[1]
109 Обновляет mVec[2] операцией -= с rhs[2]
110 Возвращает *this
```

<a id="sym-1868106"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 112 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator +(const Coord & rhs) const
```

Возвращает результат Coord с аргументами mVec[0] + rhs[0], mVec[1] + rhs[1], mVec[2] + rhs[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Coord(mVec[0] + rhs[0], mVec[1] + rhs[1], mVec[2] + rhs[2])
```

<a id="sym-1868107"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 116 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator -(const Coord & rhs) const
```

Возвращает результат Coord с аргументами mVec[0] - rhs[0], mVec[1] - rhs[1], mVec[2] - rhs[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Coord(mVec[0] - rhs[0], mVec[1] - rhs[1], mVec[2] - rhs[2])
```

<a id="sym-1868108"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 120 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator -() const
```

Возвращает результат Coord с аргументами -mVec[0], -mVec[1], -mVec[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Coord(-mVec[0], -mVec[1], -mVec[2])
```

<a id="sym-1868109"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >>

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 122 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >>(size_t n) const
```

Возвращает результат Coord с аргументами mVec[0]>>n, mVec[1]>>n, mVec[2]>>n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает Coord(mVec[0]>>n, mVec[1]>>n, mVec[2]>>n)
```

<a id="sym-1868110"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 123 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <<(size_t n) const
```

Возвращает результат Coord с аргументами mVec[0]<<n, mVec[1]<<n, mVec[2]<<n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Coord(mVec[0]<<n, mVec[1]<<n, mVec[2]<<n)
```

<a id="sym-1868111"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <<=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 124 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <<=(size_t n)
```

Границы Ctags · строки 124–124

```
124 Обновляет mVec[0] операцией <<= с n
124 Обновляет mVec[1] операцией <<= с n
124 Обновляет mVec[2] операцией <<= с n
124 Возвращает *this
```

<a id="sym-1868112"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >>=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 125 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >>=(size_t n)
```

Границы Ctags · строки 125–125

```
125 Обновляет mVec[0] операцией >>= с n
125 Обновляет mVec[1] операцией >>= с n
125 Обновляет mVec[2] операцией >>= с n
125 Возвращает *this
```

<a id="sym-1868113"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator &

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 126 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator &(Int32 n) const
```

Возвращает результат Coord с аргументами mVec[0] & n, mVec[1] & n, mVec[2] & n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает Coord(mVec[0] & n, mVec[1] & n, mVec[2] & n)
```

<a id="sym-1868114"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator |

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 127 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::operator |(Int32 n) const
```

Возвращает результат Coord с аргументами mVec[0] | n, mVec[1] | n, mVec[2] | n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает Coord(mVec[0] | n, mVec[1] | n, mVec[2] | n)
```

<a id="sym-1868115"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator &=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 128 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator &=(Int32 n)
```

Границы Ctags · строки 128–128

```
128 Обновляет mVec[0] операцией &= с n
128 Обновляет mVec[1] операцией &= с n
128 Обновляет mVec[2] операцией &= с n
128 Возвращает *this
```

<a id="sym-1868116"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator |=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 129 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator |=(Int32 n)
```

Границы Ctags · строки 129–129

```
129 Обновляет mVec[0] операцией |= с n
129 Обновляет mVec[1] операцией |= с n
129 Обновляет mVec[2] операцией |= с n
129 Возвращает *this
```

<a id="sym-1868117"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 131 · function

```
Int32 openvdb::OPENVDB_VERSION_NAME::math::Coord::x() const
```

Возвращает результат индексирования mVec значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

AST · строки 131–131

```
131 Возвращает mVec[0]
```

<a id="sym-1868118"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 132 · function

```
Int32 openvdb::OPENVDB_VERSION_NAME::math::Coord::y() const
```

Возвращает результат индексирования mVec значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

AST · строки 132–132

```
132 Возвращает mVec[1]
```

<a id="sym-1868119"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 133 · function

```
Int32 openvdb::OPENVDB_VERSION_NAME::math::Coord::z() const
```

Возвращает результат индексирования mVec значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

AST · строки 133–133

```
133 Возвращает mVec[2]
```

<a id="sym-1868120"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 134 · function

```
Int32 openvdb::OPENVDB_VERSION_NAME::math::Coord::operator [](size_t i) const
```

AST · строки 134–134

```
134 Вызывает OPENVDB_ASSERT(i < 3)
134 Возвращает mVec[i]
```

<a id="sym-1868121"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 135 · function

```
Int32 & openvdb::OPENVDB_VERSION_NAME::math::Coord::x()
```

Возвращает результат индексирования mVec значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

Границы Ctags · строки 135–135

```
135 Возвращает mVec[0]
```

<a id="sym-1868122"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 136 · function

```
Int32 & openvdb::OPENVDB_VERSION_NAME::math::Coord::y()
```

Возвращает результат индексирования mVec значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

Границы Ctags · строки 136–136

```
136 Возвращает mVec[1]
```

<a id="sym-1868123"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 137 · function

```
Int32 & openvdb::OPENVDB_VERSION_NAME::math::Coord::z()
```

Возвращает результат индексирования mVec значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа mVec.

Границы Ctags · строки 137–137

```
137 Возвращает mVec[2]
```

<a id="sym-1868124"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 138 · function

```
Int32 & openvdb::OPENVDB_VERSION_NAME::math::Coord::operator [](size_t i)
```

Границы Ctags · строки 138–138

```
138 Вызывает OPENVDB_ASSERT(i < 3)
138 Возвращает mVec[i]
```

<a id="sym-1868125"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 140 · function

```
const Int32 * openvdb::OPENVDB_VERSION_NAME::math::Coord::data() const
```

Возвращает результат mVec.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает mVec.data()
```

<a id="sym-1868126"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 141 · function

```
Int32 * openvdb::OPENVDB_VERSION_NAME::math::Coord::data()
```

Возвращает результат mVec.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает mVec.data()
```

<a id="sym-1868127"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 142 · function

```
const Int32 * openvdb::OPENVDB_VERSION_NAME::math::Coord::asPointer() const
```

Возвращает результат mVec.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает mVec.data()
```

<a id="sym-1868128"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 143 · function

```
Int32 * openvdb::OPENVDB_VERSION_NAME::math::Coord::asPointer()
```

Возвращает результат mVec.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает mVec.data()
```

<a id="sym-1868129"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3d

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 144 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3d() const
```

AST · строки 144–144

```
144 Возвращает Vec3d(double(mVec[0]), double(mVec[1]), double(mVec[2]))
```

<a id="sym-1868130"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3s

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 145 · function

```
Vec3s openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3s() const
```

AST · строки 145–145

```
145 Возвращает Vec3s(float(mVec[0]), float(mVec[1]), float(mVec[2]))
```

<a id="sym-1868131"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3i

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 146 · function

```
Vec3i openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3i() const
```

AST · строки 146–146

```
146 Возвращает Vec3i(mVec.data())
```

<a id="sym-1868132"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3I

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 147 · function

```
Vec3I openvdb::OPENVDB_VERSION_NAME::math::Coord::asVec3I() const
```

AST · строки 147–147

```
147 Возвращает Vec3I(Index32(mVec[0]), Index32(mVec[1]), Index32(mVec[2]))
```

<a id="sym-1868133"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::asXYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 148 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Coord::asXYZ(Int32 & x,Int32 & y,Int32 & z) const
```

AST · строки 148–148

```
148 Записывает в x значение mVec[0]
148 Записывает в y значение mVec[1]
148 Записывает в z значение mVec[2]
```

<a id="sym-1868134"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 150 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::operator ==(const Coord & rhs) const
```

AST · строки 150–153

```
152 Возвращает (mVec[0] == rhs.mVec[0] && mVec[1] == rhs.mVec[1] && mVec[2] == rhs.mVec[2])
```

<a id="sym-1868135"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 154 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::operator !=(const Coord & rhs) const
```

AST · строки 154–154

```
154 Возвращает !(*this == rhs)
```

<a id="sym-1868136"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 157 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <(const Coord & rhs) const
```

AST · строки 157–162

```
159 Возвращает this->x() < rhs.x() ? true : this->x() > rhs.x() ? false : this->y() < rhs.y() ? true : this->y() > rhs.y() ? false : this->z() < rhs.z() ? true : false
```

<a id="sym-1868137"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 164 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::operator <=(const Coord & rhs) const
```

AST · строки 164–169

```
166 Возвращает this->x() < rhs.x() ? true : this->x() > rhs.x() ? false : this->y() < rhs.y() ? true : this->y() > rhs.y() ? false : this->z() <=rhs.z() ? true : false
```

<a id="sym-1868138"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 171 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >(const Coord & rhs) const
```

AST · строки 171–171

```
171 Возвращает !(*this <= rhs)
```

<a id="sym-1868139"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 173 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::operator >=(const Coord & rhs) const
```

AST · строки 173–173

```
173 Возвращает !(*this < rhs)
```

<a id="sym-1868140"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::minComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 176 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Coord::minComponent(const Coord & other)
```

AST · строки 176–181

```
178 Записывает в mVec[0] значение std::min(mVec[0], other.mVec[0])
179 Записывает в mVec[1] значение std::min(mVec[1], other.mVec[1])
180 Записывает в mVec[2] значение std::min(mVec[2], other.mVec[2])
```

<a id="sym-1868141"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::maxComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 184 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Coord::maxComponent(const Coord & other)
```

AST · строки 184–189

```
186 Записывает в mVec[0] значение std::max(mVec[0], other.mVec[0])
187 Записывает в mVec[1] значение std::max(mVec[1], other.mVec[1])
188 Записывает в mVec[2] значение std::max(mVec[2], other.mVec[2])
```

<a id="sym-1868142"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::minComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 192 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::minComponent(const Coord & lhs,const Coord & rhs)
```

AST · строки 192–197

```
194 Возвращает Coord(std::min(lhs.x(), rhs.x()), std::min(lhs.y(), rhs.y()), std::min(lhs.z(), rhs.z()))
```

<a id="sym-1868143"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::maxComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 200 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Coord::maxComponent(const Coord & lhs,const Coord & rhs)
```

AST · строки 200–205

```
202 Возвращает Coord(std::max(lhs.x(), rhs.x()), std::max(lhs.y(), rhs.y()), std::max(lhs.z(), rhs.z()))
```

<a id="sym-1868144"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::lessThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 209 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Coord::lessThan(const Coord & a,const Coord & b)
```

AST · строки 209–212

```
211 Возвращает (a[0] < b[0] || a[1] < b[1] || a[2] < b[2])
```

<a id="sym-1868145"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::minIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 215 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::Coord::minIndex() const
```

Возвращает результат MinIndex с аргументами mVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает MinIndex(mVec)
```

<a id="sym-1868146"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::maxIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 218 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::Coord::maxIndex() const
```

Возвращает результат MaxIndex с аргументами mVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает MaxIndex(mVec)
```

<a id="sym-1868147"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 220 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Coord::read(std::istream & is)
```

AST · строки 220–220

```
220 Вызывает is.read(reinterpret_cast<char*>(mVec.data()), sizeof(mVec))
```

<a id="sym-1868148"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 221 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Coord::write(std::ostream & os) const
```

AST · строки 221–224

```
223 Вызывает os.write(reinterpret_cast<const char*>(mVec.data()), sizeof(mVec))
```

<a id="sym-1868149"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Coord::hash

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 233 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::Coord::hash() const
```

AST · строки 233–237

```
235 Объявляет — const uint32_t* vec = reinterpret_cast<const uint32_t*>(mVec.data());
236 Возвращает ((1<<Log2N)-1) & (vec[0]*73856093 ^ vec[1]*19349669 ^ vec[2]*83492791)
```

<a id="sym-1868150"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 265 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::Iterator(const CoordBBox & b)
```

AST · строки 265–265

```
265 Инициализирует — : mPos(b.min()), mMin(b.min()), mMax(b.max())
265 Пустое тело функции.
```

<a id="sym-1868151"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 269 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator ++()
```

Границы Ctags · строки 269–269

```
269 Операция — ZYXOrder ? next<2,1,0>() : next<0,1,2>()
269 Возвращает *this
```

<a id="sym-1868152"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 271 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator bool() const
```

Границы Ctags · строки 271–271

```
271 Возвращает ZYXOrder ? (mPos[0] <= mMax[0]) : (mPos[2] <= mMax[2])
```

<a id="sym-1868153"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 273 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator *() const
```

Границы Ctags · строки 273–273

```
273 Возвращает mPos
```

<a id="sym-1868154"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 275 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator ==(const Iterator & other) const
```

AST · строки 275–278

```
277 Возвращает ((mPos == other.mPos) && (mMin == other.mMin) && (mMax == other.mMax))
```

<a id="sym-1868155"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 280 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::operator !=(const Iterator & other) const
```

AST · строки 280–280

```
280 Возвращает !(*this == other)
```

<a id="sym-1868156"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 283 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::Iterator::next()
```

AST · строки 283–288

```
285 Если (mPos[a] < mMax[a])
285   Операция — ++mPos[a]
286 Иначе
286   Если (mPos[b] < mMax[b])
286     Записывает в mPos[a] значение mMin[a]
286     Операция — ++mPos[b]
287   Иначе
287     Если (mPos[c] <= mMax[c])
287       Записывает в mPos[a] значение mMin[a]
287       Записывает в mPos[b] значение mMin[b]
287       Операция — ++mPos[c]
```

<a id="sym-1868157"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 297 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox()
```

AST · строки 297–297

```
297 Инициализирует — : mMin(Coord::max()), mMax(Coord::min())
297 Пустое тело функции.
```

<a id="sym-1868158"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 299 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox(const Coord & min,const Coord & max)
```

AST · строки 299–299

```
299 Инициализирует — : mMin(min), mMax(max)
299 Пустое тело функции.
```

<a id="sym-1868159"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 301 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox(ValueType xMin,ValueType yMin,ValueType zMin,ValueType xMax,ValueType yMax,ValueType zMax)
```

AST · строки 301–305

```
303 Инициализирует — : mMin(xMin, yMin, zMin), mMax(xMax, yMax, zMax)
304 Пустое тело функции.
```

<a id="sym-1868160"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 308 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::CoordBBox(CoordBBox & other,const tbb::split &)
```

AST · строки 308–314

```
308 Инициализирует — : mMin(other.mMin), mMax(other.mMax)
310 Вызывает OPENVDB_ASSERT(this->is_divisible())
311 Объявляет — const size_t n = this->maxExtent();
312 Записывает в mMax[n] значение (mMin[n] + mMax[n]) >> 1
313 Записывает в other.mMin[n] значение mMax[n] + 1
```

<a id="sym-1868161"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::createCube

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 316 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::createCube(const Coord & min,ValueType dim)
```

AST · строки 316–319

```
318 Возвращает CoordBBox(min, min.offsetBy(dim - 1))
```

<a id="sym-1868162"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::inf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 322 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::inf()
```

AST · строки 322–322

```
322 Возвращает CoordBBox(Coord::min(), Coord::max())
```

<a id="sym-1868163"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 324 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::min() const
```

Границы Ctags · строки 324–324

```
324 Возвращает mMin
```

<a id="sym-1868164"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 325 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::max() const
```

Границы Ctags · строки 325–325

```
325 Возвращает mMax
```

<a id="sym-1868165"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 327 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::min()
```

Границы Ctags · строки 327–327

```
327 Возвращает mMin
```

<a id="sym-1868166"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 328 · function

```
Coord & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::max()
```

Границы Ctags · строки 328–328

```
328 Возвращает mMax
```

<a id="sym-1868167"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 330 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::reset()
```

AST · строки 330–330

```
330 Записывает в mMin значение Coord::max()
330 Записывает в mMax значение Coord::min()
```

<a id="sym-1868168"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 331 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::reset(const Coord & min,const Coord & max)
```

AST · строки 331–331

```
331 Записывает в mMin значение min
331 Записывает в mMax значение max
```

<a id="sym-1868169"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::resetToCube

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 332 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::resetToCube(const Coord & min,ValueType dim)
```

AST · строки 332–332

```
332 Записывает в mMin значение min
332 Записывает в mMax значение min.offsetBy(dim - 1)
```

<a id="sym-1868170"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getStart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 336 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getStart() const
```

AST · строки 336–336

```
336 Возвращает mMin
```

<a id="sym-1868171"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getEnd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 339 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getEnd() const
```

Возвращает результат mMax.offsetBy с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает mMax.offsetBy(1)
```

<a id="sym-1868172"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 342 · function

```
ZYXIterator openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::begin() const
```

AST · строки 342–342

```
342 Возвращает ZYXIterator{*this}
```

<a id="sym-1868173"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::beginZYX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 344 · function

```
ZYXIterator openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::beginZYX() const
```

AST · строки 344–344

```
344 Возвращает ZYXIterator{*this}
```

<a id="sym-1868174"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::beginXYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 346 · function

```
XYZIterator openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::beginXYZ() const
```

AST · строки 346–346

```
346 Возвращает XYZIterator{*this}
```

<a id="sym-1868175"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 349 · function

```
ZYXIterator openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::end() const
```

AST · строки 349–349

```
349 Объявляет — ZYXIterator it{*this};
349 Записывает в it.mPos[0] значение mMax[0] + 1
349 Возвращает it
```

<a id="sym-1868176"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::endZYX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 351 · function

```
ZYXIterator openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::endZYX() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает end()
```

<a id="sym-1868177"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::endXYZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 353 · function

```
XYZIterator openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::endXYZ() const
```

AST · строки 353–353

```
353 Объявляет — XYZIterator it{*this};
353 Записывает в it.mPos[2] значение mMax[2] + 1
353 Возвращает it
```

<a id="sym-1868178"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 355 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator ==(const CoordBBox & rhs) const
```

AST · строки 355–355

```
355 Возвращает mMin == rhs.mMin && mMax == rhs.mMax
```

<a id="sym-1868179"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 356 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator !=(const CoordBBox & rhs) const
```

AST · строки 356–356

```
356 Возвращает !(*this == rhs)
```

<a id="sym-1868180"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 359 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::empty() const
```

AST · строки 359–369

```
361 Ветка препроцессора — #if defined(__GNUC__) && !defined(__INTEL_COMPILER)
362   Операция — #pragma GCC diagnostic push
363   Операция — #pragma GCC diagnostic ignored "-Wstrict-overflow"
365 Возвращает (mMin[0] > mMax[0] || mMin[1] > mMax[1] || mMin[2] > mMax[2])
366 Ветка препроцессора — #if defined(__GNUC__) && !defined(__INTEL_COMPILER)
367   Операция — #pragma GCC diagnostic pop
```

<a id="sym-1868181"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 372 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator bool() const
```

Границы Ctags · строки 372–372

```
372 Возвращает !this->empty()
```

<a id="sym-1868182"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::hasVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 375 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::hasVolume() const
```

AST · строки 375–375

```
375 Возвращает !this->empty()
```

<a id="sym-1868183"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getCenter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 378 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getCenter() const
```

AST · строки 378–378

```
378 Возвращает 0.5 * Vec3d((mMin + mMax).asPointer())
```

<a id="sym-1868184"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::dim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 383 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::dim() const
```

AST · строки 383–383

```
383 Возвращает empty() ? Coord(0) : (mMax.offsetBy(1) - mMin)
```

<a id="sym-1868185"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::extents

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 385 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::extents() const
```

Возвращает результат this->dim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает this->dim()
```

<a id="sym-1868186"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::volume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 388 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::volume() const
```

AST · строки 388–392

```
390 Объявляет — const Coord d = this->dim();
391 Возвращает Index64(d[0]) * Index64(d[1]) * Index64(d[2])
```

<a id="sym-1868187"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::is_divisible

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 394 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::is_divisible() const
```

AST · строки 394–394

```
394 Возвращает mMin[0]<mMax[0] && mMin[1]<mMax[1] && mMin[2]<mMax[2]
```

<a id="sym-1868188"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::minExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 397 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::minExtent() const
```

AST · строки 397–397

```
397 Возвращает this->dim().minIndex()
```

<a id="sym-1868189"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::maxExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 400 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::maxExtent() const
```

AST · строки 400–400

```
400 Возвращает this->dim().maxIndex()
```

<a id="sym-1868190"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::isInside

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 403 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::isInside(const Coord & xyz) const
```

AST · строки 403–406

```
405 Возвращает !(Coord::lessThan(xyz,mMin) || Coord::lessThan(mMax,xyz))
```

<a id="sym-1868191"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::isInside

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 409 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::isInside(const CoordBBox & b) const
```

AST · строки 409–412

```
411 Возвращает !(Coord::lessThan(b.mMin,mMin) || Coord::lessThan(mMax,b.mMax))
```

<a id="sym-1868192"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::hasOverlap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 415 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::hasOverlap(const CoordBBox & b) const
```

AST · строки 415–418

```
417 Возвращает !(Coord::lessThan(mMax,b.mMin) || Coord::lessThan(b.mMax,mMin))
```

<a id="sym-1868193"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 421 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand(ValueType padding)
```

AST · строки 421–425

```
423 Вызывает mMin.offset(-padding)
424 Вызывает mMax.offset( padding)
```

<a id="sym-1868194"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expandBy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 428 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expandBy(ValueType padding) const
```

AST · строки 428–431

```
430 Возвращает CoordBBox(mMin.offsetBy(-padding),mMax.offsetBy(padding))
```

<a id="sym-1868195"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 434 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand(const Coord & xyz)
```

AST · строки 434–438

```
436 Вызывает mMin.minComponent(xyz)
437 Вызывает mMax.maxComponent(xyz)
```

<a id="sym-1868196"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 441 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand(const CoordBBox & bbox)
```

AST · строки 441–445

```
443 Вызывает mMin.minComponent(bbox.min())
444 Вызывает mMax.maxComponent(bbox.max())
```

<a id="sym-1868197"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::intersect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 447 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::intersect(const CoordBBox & bbox)
```

AST · строки 447–451

```
449 Вызывает mMin.maxComponent(bbox.min())
450 Вызывает mMax.minComponent(bbox.max())
```

<a id="sym-1868198"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 454 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::expand(const Coord & min,Coord::ValueType dim)
```

AST · строки 454–458

```
456 Вызывает mMin.minComponent(min)
457 Вызывает mMax.maxComponent(min.offsetBy(dim-1))
```

<a id="sym-1868199"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::translate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 461 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::translate(const Coord & t)
```

AST · строки 461–461

```
461 Обновляет mMin операцией += с t
461 Обновляет mMax операцией += с t
```

<a id="sym-1868200"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::moveMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 464 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::moveMin(const Coord & min)
```

AST · строки 464–464

```
464 Обновляет mMax операцией += с min - mMin
464 Записывает в mMin значение min
```

<a id="sym-1868201"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::moveMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 467 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::moveMax(const Coord & max)
```

AST · строки 467–467

```
467 Обновляет mMin операцией += с max - mMax
467 Записывает в mMax значение max
```

<a id="sym-1868202"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getCornerPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 473 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::getCornerPoints(Coord * p) const
```

AST · строки 473–484

```
475 Вызывает OPENVDB_ASSERT(p != nullptr)
476 Вызывает p->reset(mMin.x(), mMin.y(), mMin.z())
476 Операция — ++p
477 Вызывает p->reset(mMin.x(), mMin.y(), mMax.z())
477 Операция — ++p
478 Вызывает p->reset(mMin.x(), mMax.y(), mMin.z())
478 Операция — ++p
479 Вызывает p->reset(mMin.x(), mMax.y(), mMax.z())
479 Операция — ++p
480 Вызывает p->reset(mMax.x(), mMin.y(), mMin.z())
480 Операция — ++p
481 Вызывает p->reset(mMax.x(), mMin.y(), mMax.z())
481 Операция — ++p
482 Вызывает p->reset(mMax.x(), mMax.y(), mMin.z())
482 Операция — ++p
483 Вызывает p->reset(mMax.x(), mMax.y(), mMax.z())
```

<a id="sym-1868203"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator >>

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 488 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator >>(size_t n) const
```

Возвращает результат CoordBBox с аргументами mMin>>n, mMax>>n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–488

```
488 Возвращает CoordBBox(mMin>>n, mMax>>n)
```

<a id="sym-1868204"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 489 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator <<(size_t n) const
```

Возвращает результат CoordBBox с аргументами mMin<<n, mMax<<n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–489

```
489 Возвращает CoordBBox(mMin<<n, mMax<<n)
```

<a id="sym-1868205"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator <<=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 490 · function

```
CoordBBox & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator <<=(size_t n)
```

Границы Ctags · строки 490–490

```
490 Обновляет mMin операцией <<= с n
490 Обновляет mMax операцией <<= с n
490 Возвращает *this
```

<a id="sym-1868206"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator >>=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 491 · function

```
CoordBBox & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator >>=(size_t n)
```

Границы Ctags · строки 491–491

```
491 Обновляет mMin операцией >>= с n
491 Обновляет mMax операцией >>= с n
491 Возвращает *this
```

<a id="sym-1868207"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator &

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 492 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator &(Coord::Int32 n) const
```

Возвращает результат CoordBBox с аргументами mMin & n, mMax & n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает CoordBBox(mMin & n, mMax & n)
```

<a id="sym-1868208"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator |

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 493 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator |(Coord::Int32 n) const
```

Возвращает результат CoordBBox с аргументами mMin | n, mMax | n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает CoordBBox(mMin | n, mMax | n)
```

<a id="sym-1868209"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator &=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 494 · function

```
CoordBBox & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator &=(Coord::Int32 n)
```

Границы Ctags · строки 494–494

```
494 Обновляет mMin операцией &= с n
494 Обновляет mMax операцией &= с n
494 Возвращает *this
```

<a id="sym-1868210"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator |=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 495 · function

```
CoordBBox & openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::operator |=(Coord::Int32 n)
```

Границы Ctags · строки 495–495

```
495 Обновляет mMin операцией |= с n
495 Обновляет mMax операцией |= с n
495 Возвращает *this
```

<a id="sym-1868211"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 499 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::read(std::istream & is)
```

AST · строки 499–499

```
499 Вызывает mMin.read(is)
499 Вызывает mMax.read(is)
```

<a id="sym-1868212"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 501 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CoordBBox::write(std::ostream & os) const
```

AST · строки 501–501

```
501 Вызывает mMin.write(os)
501 Вызывает mMax.write(os)
```

<a id="sym-1868213"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 511 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & os,const Coord & xyz)
```

Границы Ctags · строки 511–514

```
513 Операция — os << xyz.asVec3i()
513 Возвращает os
```

<a id="sym-1868214"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 518 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Abs(const Coord & xyz)
```

AST · строки 518–521

```
520 Возвращает Coord(Abs(xyz[0]), Abs(xyz[1]), Abs(xyz[2]))
```

<a id="sym-1868215"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 528 · function

```
Vec3<typename promote<T,typename Coord::ValueType>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec3<T> & v0,const Coord & v1)
```

AST · строки 528–535

```
530 Объявляет — Vec3<typename promote<T, typename Coord::ValueType>::type> result(v0);
531 Обновляет result[0] операцией += с v1[0]
532 Обновляет result[1] операцией += с v1[1]
533 Обновляет result[2] операцией += с v1[2]
534 Возвращает result
```

<a id="sym-1868216"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 539 · function

```
Vec3<typename promote<T,typename Coord::ValueType>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Coord & v1,const Vec3<T> & v0)
```

AST · строки 539–546

```
541 Объявляет — Vec3<typename promote<T, typename Coord::ValueType>::type> result(v0);
542 Обновляет result[0] операцией += с v1[0]
543 Обновляет result[1] операцией += с v1[1]
544 Обновляет result[2] операцией += с v1[2]
545 Возвращает result
```

<a id="sym-1868217"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 554 · function

```
Vec3<typename promote<T,Coord::ValueType>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec3<T> & v0,const Coord & v1)
```

AST · строки 554–561

```
556 Объявляет — Vec3<typename promote<T, Coord::ValueType>::type> result(v0);
557 Обновляет result[0] операцией -= с v1[0]
558 Обновляет result[1] операцией -= с v1[1]
559 Обновляет result[2] операцией -= с v1[2]
560 Возвращает result
```

<a id="sym-1868218"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 565 · function

```
Vec3<typename promote<T,Coord::ValueType>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Coord & v1,const Vec3<T> & v0)
```

AST · строки 565–572

```
567 Объявляет — Vec3<typename promote<T, Coord::ValueType>::type> result(v0);
568 Обновляет result[0] операцией -= с v1[0]
569 Обновляет result[1] операцией -= с v1[1]
570 Обновляет result[2] операцией -= с v1[2]
571 Возвращает -result
```

<a id="sym-1868219"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 576 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & os,const CoordBBox & b)
```

AST · строки 576–580

```
578 Операция — os << b.min() << " -> " << b.max()
579 Возвращает os
```

<a id="sym-1868220"></a>

## std::hash::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Coord.h, строка 598 · function

```
std::size_t std::hash::operator ()(const Coord & ijk) const
```

AST · строки 598–598

```
598 Возвращает ijk.Coord::hash<>()
```

<a id="sym-1868221"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 44 · function

```
openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1868222"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 46 · function

```
openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA(const RayT & ray)
```

Передаёт управление this->init с аргументами ray. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает this->init(ray)
```

<a id="sym-1868223"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 48 · function

```
openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA(const RayT & ray,RealT startTime)
```

Передаёт управление this->init с аргументами ray, startTime. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает this->init(ray, startTime)
```

<a id="sym-1868224"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 50 · function

```
openvdb::OPENVDB_VERSION_NAME::math::DDA::DDA(const RayT & ray,RealT startTime,RealT maxTime)
```

Передаёт управление this->init с аргументами ray, startTime, maxTime. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает this->init(ray, startTime, maxTime)
```

<a id="sym-1868225"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 52 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DDA::init(const RayT & ray,RealT startTime,RealT maxTime)
```

AST · строки 52–75

```
54 Вызывает OPENVDB_ASSERT(startTime <= maxTime)
55 Объявляет — static const int DIM = 1 << Log2Dim;
56 Записывает в mT0 значение startTime
57 Записывает в mT1 значение maxTime
58 Объявляет — const Vec3T &pos = ray(mT0), &dir = ray.dir(), &inv = ray.invDir();
59 Записывает в mVoxel значение Coord::floor(pos) & (~(DIM-1))
60 Цикл — for (int axis = 0; axis < 3; ++axis)
61   Если (math::isZero(dir[axis]))
62     Записывает в mStep[axis] значение 0
63     Записывает в mNext[axis] значение std::numeric_limits<RealT>::max()
64     Записывает в mDelta[axis] значение std::numeric_limits<RealT>::max()
65   Иначе
65     Если (inv[axis] > 0)
66       Записывает в mStep[axis] значение DIM
67       Записывает в mNext[axis] значение mT0 + (mVoxel[axis] + DIM - pos[axis]) * inv[axis]
68       Записывает в mDelta[axis] значение mStep[axis] * inv[axis]
69     Иначе
70       Записывает в mStep[axis] значение -DIM
71       Записывает в mNext[axis] значение mT0 + (mVoxel[axis] - pos[axis]) * inv[axis]
72       Записывает в mDelta[axis] значение mStep[axis] * inv[axis]
```

<a id="sym-1868226"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DDA::init(const RayT & ray)
```

AST · строки 77–77

```
77 Вызывает this->init(ray, ray.t0(), ray.t1())
```

<a id="sym-1868227"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 79 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DDA::init(const RayT & ray,RealT startTime)
```

AST · строки 79–79

```
79 Вызывает this->init(ray, startTime, ray.t1())
```

<a id="sym-1868228"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::step

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 83 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::DDA::step()
```

AST · строки 83–90

```
85 Объявляет — const int stepAxis = static_cast<int>(math::MinIndex(mNext));
86 Записывает в mT0 значение mNext[stepAxis]
87 Обновляет mNext[stepAxis] операцией += с mDelta[stepAxis]
88 Обновляет mVoxel[stepAxis] операцией += с mStep[stepAxis]
89 Возвращает mT0 <= mT1
```

<a id="sym-1868229"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::voxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 97 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::math::DDA::voxel() const
```

Границы Ctags · строки 97–97

```
97 Возвращает mVoxel
```

<a id="sym-1868230"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::time

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 104 · function

```
RealType openvdb::OPENVDB_VERSION_NAME::math::DDA::time() const
```

AST · строки 104–104

```
104 Возвращает mT0
```

<a id="sym-1868231"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::maxTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 107 · function

```
RealType openvdb::OPENVDB_VERSION_NAME::math::DDA::maxTime() const
```

AST · строки 107–107

```
107 Возвращает mT1
```

<a id="sym-1868232"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 112 · function

```
RealType openvdb::OPENVDB_VERSION_NAME::math::DDA::next() const
```

Возвращает результат math::Min с аргументами mT1, mNext[0], mNext[1], mNext[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает math::Min(mT1, mNext[0], mNext[1], mNext[2])
```

<a id="sym-1868233"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DDA::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 116 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DDA::print(std::ostream & os=std::cout) const
```

AST · строки 116–121

```
118 Операция — os << "Dim=" << (1<<Log2Dim) << " time=" << mT0 << " next()=" << this->next() << " voxel=" << mVoxel << " next=" << mNext << " delta=" << mDelta << " step=" << mStep << std::endl
```

<a id="sym-1868234"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 132 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & os,const DDA<RayT,Log2Dim> & dda)
```

Границы Ctags · строки 132–137

```
134 Операция — os << "Dim=" << (1<<Log2Dim) << " time=" << dda.time() << " next()=" << dda.next() << " voxel=" << dda.voxel()
136 Возвращает os
```

<a id="sym-1868235"></a>

## openvdb::OPENVDB_VERSION_NAME::math::LevelSetHDDA::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 151 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::LevelSetHDDA::test(TesterT & tester)
```

AST · строки 151–161

```
153 Объявляет — math::DDA<typename TesterT::RayT, NodeT::TOTAL> dda(tester.ray());
154 Тело цикла — do
155   Если (tester.template hasNode<NodeT>(dda.voxel()))
156     Вызывает tester.setRange(dda.time(), dda.next())
157     Если (LevelSetHDDA<TreeT, NodeLevel-1>::test(tester))
157       Возвращает true
154 Условие продолжения — (dda.step())
160 Возвращает false
```

<a id="sym-1868236"></a>

## openvdb::OPENVDB_VERSION_NAME::math::LevelSetHDDA::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 170 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::LevelSetHDDA::test(TesterT & tester)
```

AST · строки 170–176

```
172 Объявляет — math::DDA<typename TesterT::RayT, 0> dda(tester.ray());
173 Вызывает tester.init(dda.time())
174 Тело цикла — do
174   Если (tester(dda.voxel(), dda.next()))
174     Возвращает true
174 Условие продолжения — (dda.step())
175 Возвращает false
```

<a id="sym-1868237"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::VolumeHDDA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 196 · function

```
openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::VolumeHDDA()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1868238"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 199 · function

```
TimeSpanT openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march(RayT & ray,AccessorT & acc)
```

AST · строки 199–204

```
201 Объявляет — TimeSpanT t(-1, -1);
202 Если (ray.valid())
202   Вызывает this->march(ray, acc, t)
203 Возвращает t
```

<a id="sym-1868239"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 211 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits(RayT & ray,AccessorT & acc,ListT & times)
```

AST · строки 211–217

```
213 Объявляет — TimeSpanT t(-1,-1);
214 Вызывает times.clear()
215 Вызывает this->hits(ray, acc, times, t)
216 Если (t.valid())
216   Вызывает times.push_back(t)
```

<a id="sym-1868240"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 224 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march(RayT & ray,AccessorT & acc,TimeSpanT & t)
```

AST · строки 224–241

```
226 Вызывает mDDA.init(ray)
227 Тело цикла — do
228   Если (acc.template probeConstNode<NodeT>(mDDA.voxel()) != nullptr)
229     Вызывает ray.setTimes(mDDA.time(), mDDA.next())
230     Если (mHDDA.march(ray, acc, t))
230       Возвращает true
231   Иначе
231     Если (acc.isValueOn(mDDA.voxel()))
232       Если (t.t0<0)
232         Записывает в t.t0 значение mDDA.time()
233     Иначе
233       Если (t.t0>=0)
234         Записывает в t.t1 значение mDDA.time()
235         Если (t.valid())
235           Возвращает true
236         Вызывает t.set(-1, -1)
227 Условие продолжения — (mDDA.step())
239 Если (t.t0>=0)
239   Записывает в t.t1 значение mDDA.maxTime()
240 Возвращает false
```

<a id="sym-1868241"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 248 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits(RayT & ray,AccessorT & acc,ListT & times,TimeSpanT & t)
```

AST · строки 248–264

```
250 Вызывает mDDA.init(ray)
251 Тело цикла — do
252   Если (acc.template probeConstNode<NodeT>(mDDA.voxel()) != nullptr)
253     Вызывает ray.setTimes(mDDA.time(), mDDA.next())
254     Вызывает mHDDA.hits(ray, acc, times, t)
255   Иначе
255     Если (acc.isValueOn(mDDA.voxel()))
256       Если (t.t0<0)
256         Записывает в t.t0 значение mDDA.time()
257     Иначе
257       Если (t.t0>=0)
258         Записывает в t.t1 значение mDDA.time()
259         Если (t.valid())
259           Вызывает times.push_back(t)
260         Вызывает t.set(-1,-1)
251 Условие продолжения — (mDDA.step())
263 Если (t.t0>=0)
263   Записывает в t.t1 значение mDDA.maxTime()
```

<a id="sym-1868242"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::VolumeHDDA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 280 · function

```
openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::VolumeHDDA()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1868243"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 283 · function

```
TimeSpanT openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march(RayT & ray,AccessorT & acc)
```

AST · строки 283–288

```
285 Объявляет — TimeSpanT t(-1, -1);
286 Если (ray.valid())
286   Вызывает this->march(ray, acc, t)
287 Возвращает t
```

<a id="sym-1868244"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 291 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits(RayT & ray,AccessorT & acc,ListT & times)
```

AST · строки 291–297

```
293 Объявляет — TimeSpanT t(-1,-1);
294 Вызывает times.clear()
295 Вызывает this->hits(ray, acc, times, t)
296 Если (t.valid())
296   Вызывает times.push_back(t)
```

<a id="sym-1868245"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 304 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::march(RayT & ray,AccessorT & acc,TimeSpanT & t)
```

AST · строки 304–319

```
306 Вызывает mDDA.init(ray)
307 Тело цикла — do
308   Если (acc.template probeConstNode<LeafT>(mDDA.voxel()) || acc.isValueOn(mDDA.voxel()))
310     Если (t.t0<0)
310       Записывает в t.t0 значение mDDA.time()
311   Иначе
311     Если (t.t0>=0)
312       Записывает в t.t1 значение mDDA.time()
313       Если (t.valid())
313         Возвращает true
314       Вызывает t.set(-1, -1)
307 Условие продолжения — (mDDA.step())
317 Если (t.t0>=0)
317   Записывает в t.t1 значение mDDA.maxTime()
318 Возвращает false
```

<a id="sym-1868246"></a>

## openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/DDA.h, строка 322 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::VolumeHDDA::hits(RayT & ray,AccessorT & acc,ListT & times,TimeSpanT & t)
```

AST · строки 322–336

```
324 Вызывает mDDA.init(ray)
325 Тело цикла — do
326   Если (acc.template probeConstNode<LeafT>(mDDA.voxel()) || acc.isValueOn(mDDA.voxel()))
328     Если (t.t0<0)
328       Записывает в t.t0 значение mDDA.time()
329   Иначе
329     Если (t.t0>=0)
330       Записывает в t.t1 значение mDDA.time()
331       Если (t.valid())
331         Вызывает times.push_back(t)
332       Вызывает t.set(-1, -1)
325 Условие продолжения — (mDDA.step())
335 Если (t.t0>=0)
335   Записывает в t.t1 значение mDDA.maxTime()
```

<a id="sym-1868247"></a>

## openvdb::OPENVDB_VERSION_NAME::math::dsSchemeToString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 53 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::dsSchemeToString(DScheme dss)
```

AST · строки 53–74

```
55 Объявляет — std::string ret;
56 Выбор ветви — switch (dss)
57   Ветка UNKNOWN_DS
57     Записывает в ret значение "unknown_ds"
57     Выходит из ближайшего цикла или switch — break;
58   Ветка CD_2NDT
58     Записывает в ret значение "cd_2ndt"
58     Выходит из ближайшего цикла или switch — break;
59   Ветка CD_2ND
59     Записывает в ret значение "cd_2nd"
59     Выходит из ближайшего цикла или switch — break;
60   Ветка CD_4TH
60     Записывает в ret значение "cd_4th"
60     Выходит из ближайшего цикла или switch — break;
61   Ветка CD_6TH
61     Записывает в ret значение "cd_6th"
61     Выходит из ближайшего цикла или switch — break;
62   Ветка FD_1ST
62     Записывает в ret значение "fd_1st"
62     Выходит из ближайшего цикла или switch — break;
63   Ветка FD_2ND
63     Записывает в ret значение "fd_2nd"
63     Выходит из ближайшего цикла или switch — break;
64   Ветка FD_3RD
64     Записывает в ret значение "fd_3rd"
64     Выходит из ближайшего цикла или switch — break;
65   Ветка BD_1ST
65     Записывает в ret значение "bd_1st"
65     Выходит из ближайшего цикла или switch — break;
66   Ветка BD_2ND
66     Записывает в ret значение "bd_2nd"
66     Выходит из ближайшего цикла или switch — break;
67   Ветка BD_3RD
67     Записывает в ret значение "bd_3rd"
67     Выходит из ближайшего цикла или switch — break;
68   Ветка FD_WENO5
68     Записывает в ret значение "fd_weno5"
68     Выходит из ближайшего цикла или switch — break;
69   Ветка BD_WENO5
69     Записывает в ret значение "bd_weno5"
69     Выходит из ближайшего цикла или switch — break;
70   Ветка FD_HJWENO5
70     Записывает в ret значение "fd_hjweno5"
70     Выходит из ближайшего цикла или switch — break;
71   Ветка BD_HJWENO5
71     Записывает в ret значение "bd_hjweno5"
71     Выходит из ближайшего цикла или switch — break;
73 Возвращает ret
```

<a id="sym-1868248"></a>

## openvdb::OPENVDB_VERSION_NAME::math::stringToDScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 77 · function

```
DScheme openvdb::OPENVDB_VERSION_NAME::math::stringToDScheme(const std::string & s)
```

AST · строки 77–116

```
79 Объявляет — DScheme ret = UNKNOWN_DS;
81 Объявляет — std::string str = s;
82 Вызывает openvdb::string::trim(str)
83 Вызывает openvdb::string::to_lower(str)
85 Если (str == dsSchemeToString(CD_2NDT))
86   Записывает в ret значение CD_2NDT
87 Иначе
87   Если (str == dsSchemeToString(CD_2ND))
88     Записывает в ret значение CD_2ND
89   Иначе
89     Если (str == dsSchemeToString(CD_4TH))
90       Записывает в ret значение CD_4TH
91     Иначе
91       Если (str == dsSchemeToString(CD_6TH))
92         Записывает в ret значение CD_6TH
93       Иначе
93         Если (str == dsSchemeToString(FD_1ST))
94           Записывает в ret значение FD_1ST
95         Иначе
95           Если (str == dsSchemeToString(FD_2ND))
96             Записывает в ret значение FD_2ND
97           Иначе
97             Если (str == dsSchemeToString(FD_3RD))
98               Записывает в ret значение FD_3RD
99             Иначе
99               Если (str == dsSchemeToString(BD_1ST))
100                 Записывает в ret значение BD_1ST
101               Иначе
101                 Если (str == dsSchemeToString(BD_2ND))
102                   Записывает в ret значение BD_2ND
103                 Иначе
103                   Если (str == dsSchemeToString(BD_3RD))
104                     Записывает в ret значение BD_3RD
105                   Иначе
105                     Если (str == dsSchemeToString(FD_WENO5))
106                       Записывает в ret значение FD_WENO5
107                     Иначе
107                       Если (str == dsSchemeToString(BD_WENO5))
108                         Записывает в ret значение BD_WENO5
109                       Иначе
109                         Если (str == dsSchemeToString(FD_HJWENO5))
110                           Записывает в ret значение FD_HJWENO5
111                         Иначе
111                           Если (str == dsSchemeToString(BD_HJWENO5))
112                             Записывает в ret значение BD_HJWENO5
115 Возвращает ret
```

<a id="sym-1868249"></a>

## openvdb::OPENVDB_VERSION_NAME::math::dsSchemeToMenuName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 119 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::dsSchemeToMenuName(DScheme dss)
```

AST · строки 119–140

```
121 Объявляет — std::string ret;
122 Выбор ветви — switch (dss)
123   Ветка UNKNOWN_DS
123     Записывает в ret значение "Unknown DS scheme"
123     Выходит из ближайшего цикла или switch — break;
124   Ветка CD_2NDT
124     Записывает в ret значение "Twice 2nd-order center difference"
124     Выходит из ближайшего цикла или switch — break;
125   Ветка CD_2ND
125     Записывает в ret значение "2nd-order center difference"
125     Выходит из ближайшего цикла или switch — break;
126   Ветка CD_4TH
126     Записывает в ret значение "4th-order center difference"
126     Выходит из ближайшего цикла или switch — break;
127   Ветка CD_6TH
127     Записывает в ret значение "6th-order center difference"
127     Выходит из ближайшего цикла или switch — break;
128   Ветка FD_1ST
128     Записывает в ret значение "1st-order forward difference"
128     Выходит из ближайшего цикла или switch — break;
129   Ветка FD_2ND
129     Записывает в ret значение "2nd-order forward difference"
129     Выходит из ближайшего цикла или switch — break;
130   Ветка FD_3RD
130     Записывает в ret значение "3rd-order forward difference"
130     Выходит из ближайшего цикла или switch — break;
131   Ветка BD_1ST
131     Записывает в ret значение "1st-order backward difference"
131     Выходит из ближайшего цикла или switch — break;
132   Ветка BD_2ND
132     Записывает в ret значение "2nd-order backward difference"
132     Выходит из ближайшего цикла или switch — break;
133   Ветка BD_3RD
133     Записывает в ret значение "3rd-order backward difference"
133     Выходит из ближайшего цикла или switch — break;
134   Ветка FD_WENO5
134     Записывает в ret значение "5th-order WENO forward difference"
134     Выходит из ближайшего цикла или switch — break;
135   Ветка BD_WENO5
135     Записывает в ret значение "5th-order WENO backward difference"
135     Выходит из ближайшего цикла или switch — break;
136   Ветка FD_HJWENO5
136     Записывает в ret значение "5th-order HJ-WENO forward difference"
136     Выходит из ближайшего цикла или switch — break;
137   Ветка BD_HJWENO5
137     Записывает в ret значение "5th-order HJ-WENO backward difference"
137     Выходит из ближайшего цикла или switch — break;
139 Возвращает ret
```

<a id="sym-1868250"></a>

## openvdb::OPENVDB_VERSION_NAME::math::biasedGradientSchemeToString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 176 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::biasedGradientSchemeToString(BiasedGradientScheme bgs)
```

AST · строки 176–188

```
178 Объявляет — std::string ret;
179 Выбор ветви — switch (bgs)
180   Ветка UNKNOWN_BIAS
180     Записывает в ret значение "unknown_bias"
180     Выходит из ближайшего цикла или switch — break;
181   Ветка FIRST_BIAS
181     Записывает в ret значение "first_bias"
181     Выходит из ближайшего цикла или switch — break;
182   Ветка SECOND_BIAS
182     Записывает в ret значение "second_bias"
182     Выходит из ближайшего цикла или switch — break;
183   Ветка THIRD_BIAS
183     Записывает в ret значение "third_bias"
183     Выходит из ближайшего цикла или switch — break;
184   Ветка WENO5_BIAS
184     Записывает в ret значение "weno5_bias"
184     Выходит из ближайшего цикла или switch — break;
185   Ветка HJWENO5_BIAS
185     Записывает в ret значение "hjweno5_bias"
185     Выходит из ближайшего цикла или switch — break;
187 Возвращает ret
```

<a id="sym-1868251"></a>

## openvdb::OPENVDB_VERSION_NAME::math::stringToBiasedGradientScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 191 · function

```
BiasedGradientScheme openvdb::OPENVDB_VERSION_NAME::math::stringToBiasedGradientScheme(const std::string & s)
```

AST · строки 191–211

```
193 Объявляет — BiasedGradientScheme ret = UNKNOWN_BIAS;
195 Объявляет — std::string str = s;
196 Вызывает openvdb::string::trim(str)
197 Вызывает openvdb::string::to_lower(str)
199 Если (str == biasedGradientSchemeToString(FIRST_BIAS))
200   Записывает в ret значение FIRST_BIAS
201 Иначе
201   Если (str == biasedGradientSchemeToString(SECOND_BIAS))
202     Записывает в ret значение SECOND_BIAS
203   Иначе
203     Если (str == biasedGradientSchemeToString(THIRD_BIAS))
204       Записывает в ret значение THIRD_BIAS
205     Иначе
205       Если (str == biasedGradientSchemeToString(WENO5_BIAS))
206         Записывает в ret значение WENO5_BIAS
207       Иначе
207         Если (str == biasedGradientSchemeToString(HJWENO5_BIAS))
208           Записывает в ret значение HJWENO5_BIAS
210 Возвращает ret
```

<a id="sym-1868252"></a>

## openvdb::OPENVDB_VERSION_NAME::math::biasedGradientSchemeToMenuName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 214 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::biasedGradientSchemeToMenuName(BiasedGradientScheme bgs)
```

AST · строки 214–226

```
216 Объявляет — std::string ret;
217 Выбор ветви — switch (bgs)
218   Ветка UNKNOWN_BIAS
218     Записывает в ret значение "Unknown biased gradient"
218     Выходит из ближайшего цикла или switch — break;
219   Ветка FIRST_BIAS
219     Записывает в ret значение "1st-order biased gradient"
219     Выходит из ближайшего цикла или switch — break;
220   Ветка SECOND_BIAS
220     Записывает в ret значение "2nd-order biased gradient"
220     Выходит из ближайшего цикла или switch — break;
221   Ветка THIRD_BIAS
221     Записывает в ret значение "3rd-order biased gradient"
221     Выходит из ближайшего цикла или switch — break;
222   Ветка WENO5_BIAS
222     Записывает в ret значение "5th-order WENO biased gradient"
222     Выходит из ближайшего цикла или switch — break;
223   Ветка HJWENO5_BIAS
223     Записывает в ret значение "5th-order HJ-WENO biased gradient"
223     Выходит из ближайшего цикла или switch — break;
225 Возвращает ret
```

<a id="sym-1868253"></a>

## openvdb::OPENVDB_VERSION_NAME::math::temporalIntegrationSchemeToString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 243 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::temporalIntegrationSchemeToString(TemporalIntegrationScheme tis)
```

AST · строки 243–253

```
245 Объявляет — std::string ret;
246 Выбор ветви — switch (tis)
247   Ветка UNKNOWN_TIS
247     Записывает в ret значение "unknown_tis"
247     Выходит из ближайшего цикла или switch — break;
248   Ветка TVD_RK1
248     Записывает в ret значение "tvd_rk1"
248     Выходит из ближайшего цикла или switch — break;
249   Ветка TVD_RK2
249     Записывает в ret значение "tvd_rk2"
249     Выходит из ближайшего цикла или switch — break;
250   Ветка TVD_RK3
250     Записывает в ret значение "tvd_rk3"
250     Выходит из ближайшего цикла или switch — break;
252 Возвращает ret
```

<a id="sym-1868254"></a>

## openvdb::OPENVDB_VERSION_NAME::math::stringToTemporalIntegrationScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 256 · function

```
TemporalIntegrationScheme openvdb::OPENVDB_VERSION_NAME::math::stringToTemporalIntegrationScheme(const std::string & s)
```

AST · строки 256–273

```
258 Объявляет — TemporalIntegrationScheme ret = UNKNOWN_TIS;
260 Объявляет — std::string str = s;
261 Вызывает openvdb::string::trim(str)
262 Вызывает openvdb::string::to_lower(str)
264 Если (str == temporalIntegrationSchemeToString(TVD_RK1))
265   Записывает в ret значение TVD_RK1
266 Иначе
266   Если (str == temporalIntegrationSchemeToString(TVD_RK2))
267     Записывает в ret значение TVD_RK2
268   Иначе
268     Если (str == temporalIntegrationSchemeToString(TVD_RK3))
269       Записывает в ret значение TVD_RK3
272 Возвращает ret
```

<a id="sym-1868255"></a>

## openvdb::OPENVDB_VERSION_NAME::math::temporalIntegrationSchemeToMenuName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 276 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::temporalIntegrationSchemeToMenuName(TemporalIntegrationScheme tis)
```

AST · строки 276–286

```
278 Объявляет — std::string ret;
279 Выбор ветви — switch (tis)
280   Ветка UNKNOWN_TIS
280     Записывает в ret значение "Unknown temporal integration"
280     Выходит из ближайшего цикла или switch — break;
281   Ветка TVD_RK1
281     Записывает в ret значение "Forward Euler"
281     Выходит из ближайшего цикла или switch — break;
282   Ветка TVD_RK2
282     Записывает в ret значение "2nd-order Runge-Kutta"
282     Выходит из ближайшего цикла или switch — break;
283   Ветка TVD_RK3
283     Записывает в ret значение "3rd-order Runge-Kutta"
283     Выходит из ближайшего цикла или switch — break;
285 Возвращает ret
```

<a id="sym-1868256"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WENO5

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 303 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::WENO5(const ValueType & v1,const ValueType & v2,const ValueType & v3,const ValueType & v4,const ValueType & v5,float scale2=0.01f)
```

AST · строки 303–321

```
306 Объявляет — const double C = 13.0 / 12.0;
311 Объявляет — const double eps = 1.0e-6 * static_cast<double>(scale2);
313 Объявляет — const double A1=0.1/math::Pow2(C*math::Pow2(v1-2*v2+v3)+0.25*math::Pow2(v1-4*v2+3.0*v3)+eps), A2=0.6/math::Pow2(C*math::Pow2(v2-2*v3+v4)+0.25*math::Pow2(v2-v4)+eps), A3=0.3/math::Pow2(C*math::Pow2(v3-2*v4+v5)+0.25*math::Pow2(3.0*v3-4*v4+v5)+eps);
317 Возвращает static_cast<ValueType>(static_cast<ValueType>( A1*(2.0*v1 - 7.0*v2 + 11.0*v3) + A2*(5.0*v3 - v2 + 2.0*v4) + A3*(2.0*v3 + 5.0*v4 - v5))/(6.0*(A1+A2+A3)))
```

<a id="sym-1868257"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GodunovsNormSqrd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 325 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::GodunovsNormSqrd(bool isOutside,Real dP_xm,Real dP_xp,Real dP_ym,Real dP_yp,Real dP_zm,Real dP_zp)
```

AST · строки 325–346

```
330 Объявляет — using math::Max;
331 Объявляет — using math::Min;
332 Объявляет — using math::Pow2;
334 Объявляет — const Real zero(0);
335 Объявляет — Real dPLen2;
336 Если (isOutside)
337   Записывает в dPLen2 значение Max(Pow2(Max(dP_xm, zero)), Pow2(Min(dP_xp,zero)))
338   Обновляет dPLen2 операцией += с Max(Pow2(Max(dP_ym, zero)), Pow2(Min(dP_yp,zero)))
339   Обновляет dPLen2 операцией += с Max(Pow2(Max(dP_zm, zero)), Pow2(Min(dP_zp,zero)))
340 Иначе
341   Записывает в dPLen2 значение Max(Pow2(Min(dP_xm, zero)), Pow2(Max(dP_xp,zero)))
342   Обновляет dPLen2 операцией += с Max(Pow2(Min(dP_ym, zero)), Pow2(Max(dP_yp,zero)))
343   Обновляет dPLen2 операцией += с Max(Pow2(Min(dP_zm, zero)), Pow2(Max(dP_zp,zero)))
345 Возвращает dPLen2
```

<a id="sym-1868258"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GodunovsNormSqrd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 351 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::GodunovsNormSqrd(bool isOutside,const Vec3<Real> & gradient_m,const Vec3<Real> & gradient_p)
```

AST · строки 351–357

```
353 Возвращает GodunovsNormSqrd<Real>(isOutside, gradient_m[0], gradient_p[0], gradient_m[1], gradient_p[1], gradient_m[2], gradient_p[2])
```

<a id="sym-1868259"></a>

## openvdb::OPENVDB_VERSION_NAME::math::simdMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 361 · function

```
simd::Float4 openvdb::OPENVDB_VERSION_NAME::math::simdMin(const simd::Float4 & a,const simd::Float4 & b)
```

AST · строки 361–363

```
362 Возвращает simd::Float4(_mm_min_ps(a.base(), b.base()))
```

<a id="sym-1868260"></a>

## openvdb::OPENVDB_VERSION_NAME::math::simdMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 364 · function

```
simd::Float4 openvdb::OPENVDB_VERSION_NAME::math::simdMax(const simd::Float4 & a,const simd::Float4 & b)
```

AST · строки 364–366

```
365 Возвращает simd::Float4(_mm_max_ps(a.base(), b.base()))
```

<a id="sym-1868261"></a>

## openvdb::OPENVDB_VERSION_NAME::math::simdSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 368 · prototype

```
float openvdb::OPENVDB_VERSION_NAME::math::simdSum(const simd::Float4 & v)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868264)

<a id="sym-1868262"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 370 · function

```
simd::Float4 openvdb::OPENVDB_VERSION_NAME::math::Pow2(const simd::Float4 & v)
```

AST · строки 370–370

```
370 Возвращает v * v
```

<a id="sym-1868263"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WENO5

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 374 · function

```
simd::Float4 openvdb::OPENVDB_VERSION_NAME::math::WENO5(const simd::Float4 & v1,const simd::Float4 & v2,const simd::Float4 & v3,const simd::Float4 & v4,const simd::Float4 & v5,float scale2)
```

AST · строки 374–389

```
377 Объявляет — using math::Pow2;
378 Операция — using F4 = simd::Float4;
379 Объявляет — const F4 C(13.f / 12.f), eps(1.0e-6f * scale2), two(2.0), three(3.0), four(4.0), five(5.0), fourth(0.25), A1 = F4(0.1f) / Pow2(C*Pow2(v1-two*v2+v3) + fourth*Pow2(v1-four*v2+three*v3) + eps), A2 = F4(0.6f) / Pow2(C*Pow2(v2-two*v3+v4) + fourth*Pow2(v2-v4) + eps), A3 = F4(0.3f) / Pow2(C*Pow2(v3-two*v4+v5) + fourth*Pow2(three*v3-four*v4+v5) + eps);
386 Возвращает (A1 * (two * v1 - F4(7.0) * v2 + F4(11.0) * v3) + A2 * (five * v3 - v2 + two * v4) + A3 * (two * v3 + five * v4 - v5)) / (F4(6.0) * (A1 + A2 + A3))
```

<a id="sym-1868264"></a>

## openvdb::OPENVDB_VERSION_NAME::math::simdSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 393 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::simdSum(const simd::Float4 & v)
```

AST · строки 393–400

```
396 Объявляет — __m128 temp = _mm_add_ps(v.base(), _mm_movehl_ps(v.base(), v.base()));
398 Записывает в temp значение _mm_add_ss(temp, _mm_shuffle_ps(temp, temp, 1))
399 Возвращает _mm_cvtss_f32(temp)
```

<a id="sym-1868265"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GodunovsNormSqrd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 403 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::GodunovsNormSqrd(bool isOutside,const simd::Float4 & dP_m,const simd::Float4 & dP_p)
```

AST · строки 403–410

```
405 Объявляет — const simd::Float4 zero(0.0);
406 Объявляет — simd::Float4 v = isOutside ? simdMax(math::Pow2(simdMax(dP_m, zero)), math::Pow2(simdMin(dP_p, zero))) : simdMax(math::Pow2(simdMin(dP_m, zero)), math::Pow2(simdMax(dP_p, zero)));
409 Возвращает simdSum(v)
```

<a id="sym-1868266"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 419 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868273) · [вариант 2](symbols-1869.md#sym-1868281) · [вариант 3](symbols-1869.md#sym-1868288) · [вариант 4](symbols-1869.md#sym-1868295) · [вариант 5](symbols-1869.md#sym-1868302) · [вариант 6](symbols-1869.md#sym-1868309) · [вариант 7](symbols-1869.md#sym-1868316) · [вариант 8](symbols-1869.md#sym-1868323) · [вариант 9](symbols-1869.md#sym-1868330) · [вариант 10](symbols-1869.md#sym-1868337) · [вариант 11](symbols-1869.md#sym-1868344) · [вариант 12](symbols-1869.md#sym-1868351) · [вариант 13](symbols-1869.md#sym-1868358) · [вариант 14](symbols-1869.md#sym-1868365)

Комментарий исходника

```
random access version
```

<a id="sym-1868267"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 422 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868274) · [вариант 2](symbols-1869.md#sym-1868282) · [вариант 3](symbols-1869.md#sym-1868289) · [вариант 4](symbols-1869.md#sym-1868296) · [вариант 5](symbols-1869.md#sym-1868303) · [вариант 6](symbols-1869.md#sym-1868310) · [вариант 7](symbols-1869.md#sym-1868317) · [вариант 8](symbols-1869.md#sym-1868324) · [вариант 9](symbols-1869.md#sym-1868331) · [вариант 10](symbols-1869.md#sym-1868338) · [вариант 11](symbols-1869.md#sym-1868345) · [вариант 12](symbols-1869.md#sym-1868352) · [вариант 13](symbols-1869.md#sym-1868359) · [вариант 14](symbols-1869.md#sym-1868366)

<a id="sym-1868268"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 425 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868275) · [вариант 2](symbols-1869.md#sym-1868283) · [вариант 3](symbols-1869.md#sym-1868290) · [вариант 4](symbols-1869.md#sym-1868297) · [вариант 5](symbols-1869.md#sym-1868304) · [вариант 6](symbols-1869.md#sym-1868311) · [вариант 7](symbols-1869.md#sym-1868318) · [вариант 8](symbols-1869.md#sym-1868325) · [вариант 9](symbols-1869.md#sym-1868332) · [вариант 10](symbols-1869.md#sym-1868339) · [вариант 11](symbols-1869.md#sym-1868346) · [вариант 12](symbols-1869.md#sym-1868353) · [вариант 13](symbols-1869.md#sym-1868360) · [вариант 14](symbols-1869.md#sym-1868367)

<a id="sym-1868269"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 429 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868276) · [вариант 2](symbols-1869.md#sym-1868284) · [вариант 3](symbols-1869.md#sym-1868291) · [вариант 4](symbols-1869.md#sym-1868298) · [вариант 5](symbols-1869.md#sym-1868305) · [вариант 6](symbols-1869.md#sym-1868312) · [вариант 7](symbols-1869.md#sym-1868319) · [вариант 8](symbols-1869.md#sym-1868326) · [вариант 9](symbols-1869.md#sym-1868333) · [вариант 10](symbols-1869.md#sym-1868340) · [вариант 11](symbols-1869.md#sym-1868347) · [вариант 12](symbols-1869.md#sym-1868354) · [вариант 13](symbols-1869.md#sym-1868361) · [вариант 14](symbols-1869.md#sym-1868368)

Комментарий исходника

```
stencil access version
```

<a id="sym-1868270"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 432 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868277) · [вариант 2](symbols-1869.md#sym-1868285) · [вариант 3](symbols-1869.md#sym-1868292) · [вариант 4](symbols-1869.md#sym-1868299) · [вариант 5](symbols-1869.md#sym-1868306) · [вариант 6](symbols-1869.md#sym-1868313) · [вариант 7](symbols-1869.md#sym-1868320) · [вариант 8](symbols-1869.md#sym-1868327) · [вариант 9](symbols-1869.md#sym-1868334) · [вариант 10](symbols-1869.md#sym-1868341) · [вариант 11](symbols-1869.md#sym-1868348) · [вариант 12](symbols-1869.md#sym-1868355) · [вариант 13](symbols-1869.md#sym-1868362) · [вариант 14](symbols-1869.md#sym-1868369)

<a id="sym-1868271"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 435 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868278) · [вариант 2](symbols-1869.md#sym-1868286) · [вариант 3](symbols-1869.md#sym-1868293) · [вариант 4](symbols-1869.md#sym-1868300) · [вариант 5](symbols-1869.md#sym-1868307) · [вариант 6](symbols-1869.md#sym-1868314) · [вариант 7](symbols-1869.md#sym-1868321) · [вариант 8](symbols-1869.md#sym-1868328) · [вариант 9](symbols-1869.md#sym-1868335) · [вариант 10](symbols-1869.md#sym-1868342) · [вариант 11](symbols-1869.md#sym-1868349) · [вариант 12](symbols-1869.md#sym-1868356) · [вариант 13](symbols-1869.md#sym-1868363) · [вариант 14](symbols-1869.md#sym-1868370)

<a id="sym-1868272"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 443 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp1,const ValueType & xm1)
```

AST · строки 443–445

```
444 Возвращает xp1 - xm1
```

<a id="sym-1868273"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 449 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 449–454

```
451 Возвращает difference( grid.getValue(ijk.offsetBy(1, 0, 0)), grid.getValue(ijk.offsetBy(-1, 0, 0)))
```

<a id="sym-1868274"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 457 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 457–462

```
459 Возвращает difference( grid.getValue(ijk.offsetBy(0, 1, 0)), grid.getValue(ijk.offsetBy( 0, -1, 0)))
```

<a id="sym-1868275"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 465 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 465–470

```
467 Возвращает difference( grid.getValue(ijk.offsetBy(0, 0, 1)), grid.getValue(ijk.offsetBy( 0, 0, -1)))
```

<a id="sym-1868276"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 474 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 474–477

```
476 Возвращает difference( S.template getValue< 1, 0, 0>(), S.template getValue<-1, 0, 0>())
```

<a id="sym-1868277"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 480 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 480–483

```
482 Возвращает difference( S.template getValue< 0, 1, 0>(), S.template getValue< 0,-1, 0>())
```

<a id="sym-1868278"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 486 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 486–489

```
488 Возвращает difference( S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0,-1>())
```

<a id="sym-1868279"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 498 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp1,const ValueType & xm1)
```

AST · строки 498–500

```
499 Возвращает (xp1 - xm1)*ValueType(0.5)
```

<a id="sym-1868280"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 501 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const bool & xp1,const bool &)
```

AST · строки 501–503

```
502 Возвращает xp1
```

<a id="sym-1868281"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 508 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 508–513

```
510 Возвращает difference( grid.getValue(ijk.offsetBy(1, 0, 0)), grid.getValue(ijk.offsetBy(-1, 0, 0)))
```

<a id="sym-1868282"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 516 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 516–521

```
518 Возвращает difference( grid.getValue(ijk.offsetBy(0, 1, 0)), grid.getValue(ijk.offsetBy( 0, -1, 0)))
```

<a id="sym-1868283"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 524 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 524–529

```
526 Возвращает difference( grid.getValue(ijk.offsetBy(0, 0, 1)), grid.getValue(ijk.offsetBy( 0, 0, -1)))
```

<a id="sym-1868284"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 534 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 534–537

```
536 Возвращает difference(S.template getValue< 1, 0, 0>(), S.template getValue<-1, 0, 0>())
```

<a id="sym-1868285"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 539 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 539–542

```
541 Возвращает difference(S.template getValue< 0, 1, 0>(), S.template getValue< 0,-1, 0>())
```

<a id="sym-1868286"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 545 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 545–548

```
547 Возвращает difference(S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0,-1>())
```

<a id="sym-1868287"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 558 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp2,const ValueType & xp1,const ValueType & xm1,const ValueType & xm2)
```

AST · строки 558–561

```
560 Возвращает ValueType(2./3.)*(xp1 - xm1) + ValueType(1./12.)*(xm2 - xp2)
```

<a id="sym-1868288"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 566 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 566–571

```
568 Возвращает difference( grid.getValue(ijk.offsetBy( 2,0,0)), grid.getValue(ijk.offsetBy( 1,0,0)), grid.getValue(ijk.offsetBy(-1,0,0)), grid.getValue(ijk.offsetBy(-2,0,0)) )
```

<a id="sym-1868289"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 574 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 574–580

```
577 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 2, 0)), grid.getValue(ijk.offsetBy( 0, 1, 0)), grid.getValue(ijk.offsetBy( 0,-1, 0)), grid.getValue(ijk.offsetBy( 0,-2, 0)) )
```

<a id="sym-1868290"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 583 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 583–589

```
586 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 0, 2)), grid.getValue(ijk.offsetBy( 0, 0, 1)), grid.getValue(ijk.offsetBy( 0, 0,-1)), grid.getValue(ijk.offsetBy( 0, 0,-2)) )
```

<a id="sym-1868291"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 594 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 594–600

```
596 Возвращает difference( S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue<-2, 0, 0>() )
```

<a id="sym-1868292"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 603 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 603–609

```
605 Возвращает difference( S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0,-2, 0>() )
```

<a id="sym-1868293"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 612 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 612–618

```
614 Возвращает difference( S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0,-2>() )
```

<a id="sym-1868294"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 627 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp3,const ValueType & xp2,const ValueType & xp1,const ValueType & xm1,const ValueType & xm2,const ValueType & xm3)
```

AST · строки 627–632

```
630 Возвращает ValueType(3./4.)*(xp1 - xm1) - ValueType(0.15)*(xp2 - xm2) + ValueType(1./60.)*(xp3-xm3)
```

<a id="sym-1868295"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 637 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 637–643

```
639 Возвращает difference( grid.getValue(ijk.offsetBy( 3,0,0)), grid.getValue(ijk.offsetBy( 2,0,0)), grid.getValue(ijk.offsetBy( 1,0,0)), grid.getValue(ijk.offsetBy(-1,0,0)), grid.getValue(ijk.offsetBy(-2,0,0)), grid.getValue(ijk.offsetBy(-3,0,0)))
```

<a id="sym-1868296"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 646 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 646–652

```
648 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 3, 0)), grid.getValue(ijk.offsetBy( 0, 2, 0)), grid.getValue(ijk.offsetBy( 0, 1, 0)), grid.getValue(ijk.offsetBy( 0,-1, 0)), grid.getValue(ijk.offsetBy( 0,-2, 0)), grid.getValue(ijk.offsetBy( 0,-3, 0)))
```

<a id="sym-1868297"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 655 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 655–661

```
657 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 0, 3)), grid.getValue(ijk.offsetBy( 0, 0, 2)), grid.getValue(ijk.offsetBy( 0, 0, 1)), grid.getValue(ijk.offsetBy( 0, 0,-1)), grid.getValue(ijk.offsetBy( 0, 0,-2)), grid.getValue(ijk.offsetBy( 0, 0,-3)))
```

<a id="sym-1868298"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 665 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 665–673

```
667 Возвращает difference(S.template getValue< 3, 0, 0>(), S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue<-2, 0, 0>(), S.template getValue<-3, 0, 0>())
```

<a id="sym-1868299"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 676 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 676–685

```
679 Возвращает difference( S.template getValue< 0, 3, 0>(), S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0,-2, 0>(), S.template getValue< 0,-3, 0>())
```

<a id="sym-1868300"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 688 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 688–697

```
691 Возвращает difference( S.template getValue< 0, 0, 3>(), S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0,-2>(), S.template getValue< 0, 0,-3>())
```

<a id="sym-1868301"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 707 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp1,const ValueType & xp0)
```

AST · строки 707–709

```
708 Возвращает xp1 - xp0
```

<a id="sym-1868302"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 714 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 714–717

```
716 Возвращает difference(grid.getValue(ijk.offsetBy(1, 0, 0)), grid.getValue(ijk))
```

<a id="sym-1868303"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 720 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 720–723

```
722 Возвращает difference(grid.getValue(ijk.offsetBy(0, 1, 0)), grid.getValue(ijk))
```

<a id="sym-1868304"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 726 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 726–729

```
728 Возвращает difference(grid.getValue(ijk.offsetBy(0, 0, 1)), grid.getValue(ijk))
```

<a id="sym-1868305"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 733 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 733–736

```
735 Возвращает difference(S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>())
```

<a id="sym-1868306"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 739 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 739–742

```
741 Возвращает difference(S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>())
```

<a id="sym-1868307"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 745 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 745–748

```
747 Возвращает difference(S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>())
```

<a id="sym-1868308"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 757 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp2,const ValueType & xp1,const ValueType & xp0)
```

AST · строки 757–760

```
759 Возвращает ValueType(2)*xp1 -(ValueType(0.5)*xp2 + ValueType(3./2.)*xp0)
```

<a id="sym-1868309"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 765 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 765–771

```
767 Возвращает difference( grid.getValue(ijk.offsetBy(2,0,0)), grid.getValue(ijk.offsetBy(1,0,0)), grid.getValue(ijk))
```

<a id="sym-1868310"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 774 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 774–780

```
776 Возвращает difference( grid.getValue(ijk.offsetBy(0,2,0)), grid.getValue(ijk.offsetBy(0,1,0)), grid.getValue(ijk))
```

<a id="sym-1868311"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 783 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 783–789

```
785 Возвращает difference( grid.getValue(ijk.offsetBy(0,0,2)), grid.getValue(ijk.offsetBy(0,0,1)), grid.getValue(ijk))
```

<a id="sym-1868312"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 794 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 794–799

```
796 Возвращает difference( S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868313"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 802 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 802–807

```
804 Возвращает difference( S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868314"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 810 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 810–815

```
812 Возвращает difference( S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868315"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 826 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp3,const ValueType & xp2,const ValueType & xp1,const ValueType & xp0)
```

AST · строки 826–830

```
829 Возвращает static_cast<ValueType>(xp3/3.0 - 1.5*xp2 + 3.0*xp1 - 11.0*xp0/6.0)
```

<a id="sym-1868316"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 835 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 835–841

```
837 Возвращает difference( grid.getValue(ijk.offsetBy(3,0,0)), grid.getValue(ijk.offsetBy(2,0,0)), grid.getValue(ijk.offsetBy(1,0,0)), grid.getValue(ijk) )
```

<a id="sym-1868317"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 844 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 844–850

```
846 Возвращает difference( grid.getValue(ijk.offsetBy(0,3,0)), grid.getValue(ijk.offsetBy(0,2,0)), grid.getValue(ijk.offsetBy(0,1,0)), grid.getValue(ijk) )
```

<a id="sym-1868318"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 853 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 853–859

```
855 Возвращает difference( grid.getValue(ijk.offsetBy(0,0,3)), grid.getValue(ijk.offsetBy(0,0,2)), grid.getValue(ijk.offsetBy(0,0,1)), grid.getValue(ijk) )
```

<a id="sym-1868319"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 864 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 864–870

```
866 Возвращает difference(S.template getValue< 3, 0, 0>(), S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868320"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 873 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 873–879

```
875 Возвращает difference(S.template getValue< 0, 3, 0>(), S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868321"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 882 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 882–888

```
884 Возвращает difference( S.template getValue< 0, 0, 3>(), S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868322"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 898 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xm1,const ValueType & xm0)
```

AST · строки 898–900

```
899 Возвращает -D1<FD_1ST>::difference(xm1, xm0)
```

<a id="sym-1868323"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 905 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 905–908

```
907 Возвращает difference(grid.getValue(ijk.offsetBy(-1,0,0)), grid.getValue(ijk))
```

<a id="sym-1868324"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 911 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 911–914

```
913 Возвращает difference(grid.getValue(ijk.offsetBy(0,-1,0)), grid.getValue(ijk))
```

<a id="sym-1868325"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 917 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 917–920

```
919 Возвращает difference(grid.getValue(ijk.offsetBy(0, 0,-1)), grid.getValue(ijk))
```

<a id="sym-1868326"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 925 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 925–928

```
927 Возвращает difference(S.template getValue<-1, 0, 0>(), S.template getValue< 0, 0, 0>())
```

<a id="sym-1868327"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 931 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 931–934

```
933 Возвращает difference(S.template getValue< 0,-1, 0>(), S.template getValue< 0, 0, 0>())
```

<a id="sym-1868328"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 937 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 937–940

```
939 Возвращает difference(S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0, 0>())
```

<a id="sym-1868329"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 950 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xm2,const ValueType & xm1,const ValueType & xm0)
```

AST · строки 950–953

```
952 Возвращает -D1<FD_2ND>::difference(xm2, xm1, xm0)
```

<a id="sym-1868330"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 958 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 958–963

```
960 Возвращает difference( grid.getValue(ijk.offsetBy(-2,0,0)), grid.getValue(ijk.offsetBy(-1,0,0)), grid.getValue(ijk) )
```

<a id="sym-1868331"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 966 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 966–971

```
968 Возвращает difference( grid.getValue(ijk.offsetBy(0,-2,0)), grid.getValue(ijk.offsetBy(0,-1,0)), grid.getValue(ijk) )
```

<a id="sym-1868332"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 974 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 974–979

```
976 Возвращает difference( grid.getValue(ijk.offsetBy(0,0,-2)), grid.getValue(ijk.offsetBy(0,0,-1)), grid.getValue(ijk) )
```

<a id="sym-1868333"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 983 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 983–988

```
985 Возвращает difference( S.template getValue<-2, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868334"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 991 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 991–996

```
993 Возвращает difference( S.template getValue< 0,-2, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868335"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 999 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 999–1004

```
1001 Возвращает difference( S.template getValue< 0, 0,-2>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868336"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1014 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xm3,const ValueType & xm2,const ValueType & xm1,const ValueType & xm0)
```

AST · строки 1014–1018

```
1017 Возвращает -D1<FD_3RD>::difference(xm3, xm2, xm1, xm0)
```

<a id="sym-1868337"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1022 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1022–1028

```
1024 Возвращает difference( grid.getValue(ijk.offsetBy(-3,0,0)), grid.getValue(ijk.offsetBy(-2,0,0)), grid.getValue(ijk.offsetBy(-1,0,0)), grid.getValue(ijk) )
```

<a id="sym-1868338"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1031 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1031–1037

```
1033 Возвращает difference( grid.getValue(ijk.offsetBy( 0,-3,0)), grid.getValue(ijk.offsetBy( 0,-2,0)), grid.getValue(ijk.offsetBy( 0,-1,0)), grid.getValue(ijk) )
```

<a id="sym-1868339"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1040 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1040–1046

```
1042 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 0,-3)), grid.getValue(ijk.offsetBy( 0, 0,-2)), grid.getValue(ijk.offsetBy( 0, 0,-1)), grid.getValue(ijk) )
```

<a id="sym-1868340"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1050 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1050–1056

```
1052 Возвращает difference( S.template getValue<-3, 0, 0>(), S.template getValue<-2, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868341"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1059 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1059–1065

```
1061 Возвращает difference( S.template getValue< 0,-3, 0>(), S.template getValue< 0,-2, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868342"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1068 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1068–1074

```
1070 Возвращает difference( S.template getValue< 0, 0,-3>(), S.template getValue< 0, 0,-2>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0, 0>() )
```

<a id="sym-1868343"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1083 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp3,const ValueType & xp2,const ValueType & xp1,const ValueType & xp0,const ValueType & xm1,const ValueType & xm2)
```

AST · строки 1083–1088

```
1086 Возвращает WENO5<ValueType>(xp3, xp2, xp1, xp0, xm1) - WENO5<ValueType>(xp2, xp1, xp0, xm1, xm2)
```

<a id="sym-1868344"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1093 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1093–1105

```
1095 Операция — using ValueType = typename Accessor::ValueType;
1096 Объявляет — ValueType V[6];
1097 Записывает в V[0] значение grid.getValue(ijk.offsetBy(3,0,0))
1098 Записывает в V[1] значение grid.getValue(ijk.offsetBy(2,0,0))
1099 Записывает в V[2] значение grid.getValue(ijk.offsetBy(1,0,0))
1100 Записывает в V[3] значение grid.getValue(ijk)
1101 Записывает в V[4] значение grid.getValue(ijk.offsetBy(-1,0,0))
1102 Записывает в V[5] значение grid.getValue(ijk.offsetBy(-2,0,0))
1104 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868345"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1108 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1108–1120

```
1110 Операция — using ValueType = typename Accessor::ValueType;
1111 Объявляет — ValueType V[6];
1112 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,3,0))
1113 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,2,0))
1114 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,1,0))
1115 Записывает в V[3] значение grid.getValue(ijk)
1116 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,-1,0))
1117 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,-2,0))
1119 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868346"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1123 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1123–1135

```
1125 Операция — using ValueType = typename Accessor::ValueType;
1126 Объявляет — ValueType V[6];
1127 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,0,3))
1128 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,0,2))
1129 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,0,1))
1130 Записывает в V[3] значение grid.getValue(ijk)
1131 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,0,-1))
1132 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,0,-2))
1134 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868347"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1139 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1139–1150

```
1142 Возвращает static_cast<typename Stencil::ValueType>(difference( S.template getValue< 3, 0, 0>(), S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue<-2, 0, 0>() ))
```

<a id="sym-1868348"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1153 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1153–1162

```
1155 Возвращает static_cast<typename Stencil::ValueType>(difference( S.template getValue< 0, 3, 0>(), S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0,-2, 0>() ))
```

<a id="sym-1868349"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1165 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1165–1174

```
1167 Возвращает static_cast<typename Stencil::ValueType>(difference( S.template getValue< 0, 0, 3>(), S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0,-2>() ))
```

<a id="sym-1868350"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1183 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xp3,const ValueType & xp2,const ValueType & xp1,const ValueType & xp0,const ValueType & xm1,const ValueType & xm2)
```

AST · строки 1183–1187

```
1186 Возвращает WENO5<ValueType>(xp3 - xp2, xp2 - xp1, xp1 - xp0, xp0-xm1, xm1-xm2)
```

<a id="sym-1868351"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1191 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1191–1204

```
1193 Операция — using ValueType = typename Accessor::ValueType;
1194 Объявляет — ValueType V[6];
1195 Записывает в V[0] значение grid.getValue(ijk.offsetBy(3,0,0))
1196 Записывает в V[1] значение grid.getValue(ijk.offsetBy(2,0,0))
1197 Записывает в V[2] значение grid.getValue(ijk.offsetBy(1,0,0))
1198 Записывает в V[3] значение grid.getValue(ijk)
1199 Записывает в V[4] значение grid.getValue(ijk.offsetBy(-1,0,0))
1200 Записывает в V[5] значение grid.getValue(ijk.offsetBy(-2,0,0))
1202 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868352"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1207 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1207–1219

```
1209 Операция — using ValueType = typename Accessor::ValueType;
1210 Объявляет — ValueType V[6];
1211 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,3,0))
1212 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,2,0))
1213 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,1,0))
1214 Записывает в V[3] значение grid.getValue(ijk)
1215 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,-1,0))
1216 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,-2,0))
1218 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868353"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1222 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1222–1234

```
1224 Операция — using ValueType = typename Accessor::ValueType;
1225 Объявляет — ValueType V[6];
1226 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,0,3))
1227 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,0,2))
1228 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,0,1))
1229 Записывает в V[3] значение grid.getValue(ijk)
1230 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,0,-1))
1231 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,0,-2))
1233 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868354"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1238 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1238–1248

```
1241 Возвращает difference( S.template getValue< 3, 0, 0>(), S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue<-2, 0, 0>() )
```

<a id="sym-1868355"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1251 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1251–1259

```
1253 Возвращает difference( S.template getValue< 0, 3, 0>(), S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0,-2, 0>() )
```

<a id="sym-1868356"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1262 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1262–1271

```
1265 Возвращает difference( S.template getValue< 0, 0, 3>(), S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0,-2>() )
```

<a id="sym-1868357"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1280 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xm3,const ValueType & xm2,const ValueType & xm1,const ValueType & xm0,const ValueType & xp1,const ValueType & xp2)
```

AST · строки 1280–1284

```
1283 Возвращает -D1<FD_WENO5>::difference(xm3, xm2, xm1, xm0, xp1, xp2)
```

<a id="sym-1868358"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1289 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1289–1301

```
1291 Операция — using ValueType = typename Accessor::ValueType;
1292 Объявляет — ValueType V[6];
1293 Записывает в V[0] значение grid.getValue(ijk.offsetBy(-3,0,0))
1294 Записывает в V[1] значение grid.getValue(ijk.offsetBy(-2,0,0))
1295 Записывает в V[2] значение grid.getValue(ijk.offsetBy(-1,0,0))
1296 Записывает в V[3] значение grid.getValue(ijk)
1297 Записывает в V[4] значение grid.getValue(ijk.offsetBy(1,0,0))
1298 Записывает в V[5] значение grid.getValue(ijk.offsetBy(2,0,0))
1300 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868359"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1304 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1304–1316

```
1306 Операция — using ValueType = typename Accessor::ValueType;
1307 Объявляет — ValueType V[6];
1308 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,-3,0))
1309 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,-2,0))
1310 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,-1,0))
1311 Записывает в V[3] значение grid.getValue(ijk)
1312 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,1,0))
1313 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,2,0))
1315 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868360"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1319 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1319–1331

```
1321 Операция — using ValueType = typename Accessor::ValueType;
1322 Объявляет — ValueType V[6];
1323 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,0,-3))
1324 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,0,-2))
1325 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,0,-1))
1326 Записывает в V[3] значение grid.getValue(ijk)
1327 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,0,1))
1328 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,0,2))
1330 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868361"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1335 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1335–1347

```
1337 Операция — using ValueType = typename Stencil::ValueType;
1338 Объявляет — ValueType V[6];
1339 Записывает в V[0] значение S.template getValue<-3, 0, 0>()
1340 Записывает в V[1] значение S.template getValue<-2, 0, 0>()
1341 Записывает в V[2] значение S.template getValue<-1, 0, 0>()
1342 Записывает в V[3] значение S.template getValue< 0, 0, 0>()
1343 Записывает в V[4] значение S.template getValue< 1, 0, 0>()
1344 Записывает в V[5] значение S.template getValue< 2, 0, 0>()
1346 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868362"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1350 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1350–1362

```
1352 Операция — using ValueType = typename Stencil::ValueType;
1353 Объявляет — ValueType V[6];
1354 Записывает в V[0] значение S.template getValue< 0,-3, 0>()
1355 Записывает в V[1] значение S.template getValue< 0,-2, 0>()
1356 Записывает в V[2] значение S.template getValue< 0,-1, 0>()
1357 Записывает в V[3] значение S.template getValue< 0, 0, 0>()
1358 Записывает в V[4] значение S.template getValue< 0, 1, 0>()
1359 Записывает в V[5] значение S.template getValue< 0, 2, 0>()
1361 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868363"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1365 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1365–1377

```
1367 Операция — using ValueType = typename Stencil::ValueType;
1368 Объявляет — ValueType V[6];
1369 Записывает в V[0] значение S.template getValue< 0, 0,-3>()
1370 Записывает в V[1] значение S.template getValue< 0, 0,-2>()
1371 Записывает в V[2] значение S.template getValue< 0, 0,-1>()
1372 Записывает в V[3] значение S.template getValue< 0, 0, 0>()
1373 Записывает в V[4] значение S.template getValue< 0, 0, 1>()
1374 Записывает в V[5] значение S.template getValue< 0, 0, 2>()
1376 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868364"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1385 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::difference(const ValueType & xm3,const ValueType & xm2,const ValueType & xm1,const ValueType & xm0,const ValueType & xp1,const ValueType & xp2)
```

AST · строки 1385–1389

```
1388 Возвращает -D1<FD_HJWENO5>::difference(xm3, xm2, xm1, xm0, xp1, xp2)
```

<a id="sym-1868365"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1393 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1393–1405

```
1395 Операция — using ValueType = typename Accessor::ValueType;
1396 Объявляет — ValueType V[6];
1397 Записывает в V[0] значение grid.getValue(ijk.offsetBy(-3,0,0))
1398 Записывает в V[1] значение grid.getValue(ijk.offsetBy(-2,0,0))
1399 Записывает в V[2] значение grid.getValue(ijk.offsetBy(-1,0,0))
1400 Записывает в V[3] значение grid.getValue(ijk)
1401 Записывает в V[4] значение grid.getValue(ijk.offsetBy(1,0,0))
1402 Записывает в V[5] значение grid.getValue(ijk.offsetBy(2,0,0))
1404 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868366"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1408 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1408–1420

```
1410 Операция — using ValueType = typename Accessor::ValueType;
1411 Объявляет — ValueType V[6];
1412 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,-3,0))
1413 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,-2,0))
1414 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,-1,0))
1415 Записывает в V[3] значение grid.getValue(ijk)
1416 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,1,0))
1417 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,2,0))
1419 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868367"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1423 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1423–1435

```
1425 Операция — using ValueType = typename Accessor::ValueType;
1426 Объявляет — ValueType V[6];
1427 Записывает в V[0] значение grid.getValue(ijk.offsetBy(0,0,-3))
1428 Записывает в V[1] значение grid.getValue(ijk.offsetBy(0,0,-2))
1429 Записывает в V[2] значение grid.getValue(ijk.offsetBy(0,0,-1))
1430 Записывает в V[3] значение grid.getValue(ijk)
1431 Записывает в V[4] значение grid.getValue(ijk.offsetBy(0,0,1))
1432 Записывает в V[5] значение grid.getValue(ijk.offsetBy(0,0,2))
1434 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868368"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1439 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1439–1451

```
1441 Операция — using ValueType = typename Stencil::ValueType;
1442 Объявляет — ValueType V[6];
1443 Записывает в V[0] значение S.template getValue<-3, 0, 0>()
1444 Записывает в V[1] значение S.template getValue<-2, 0, 0>()
1445 Записывает в V[2] значение S.template getValue<-1, 0, 0>()
1446 Записывает в V[3] значение S.template getValue< 0, 0, 0>()
1447 Записывает в V[4] значение S.template getValue< 1, 0, 0>()
1448 Записывает в V[5] значение S.template getValue< 2, 0, 0>()
1450 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868369"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1454 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1454–1466

```
1456 Операция — using ValueType = typename Stencil::ValueType;
1457 Объявляет — ValueType V[6];
1458 Записывает в V[0] значение S.template getValue< 0,-3, 0>()
1459 Записывает в V[1] значение S.template getValue< 0,-2, 0>()
1460 Записывает в V[2] значение S.template getValue< 0,-1, 0>()
1461 Записывает в V[3] значение S.template getValue< 0, 0, 0>()
1462 Записывает в V[4] значение S.template getValue< 0, 1, 0>()
1463 Записывает в V[5] значение S.template getValue< 0, 2, 0>()
1465 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868370"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1469 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D1::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1469–1481

```
1471 Операция — using ValueType = typename Stencil::ValueType;
1472 Объявляет — ValueType V[6];
1473 Записывает в V[0] значение S.template getValue< 0, 0,-3>()
1474 Записывает в V[1] значение S.template getValue< 0, 0,-2>()
1475 Записывает в V[2] значение S.template getValue< 0, 0,-1>()
1476 Записывает в V[3] значение S.template getValue< 0, 0, 0>()
1477 Записывает в V[4] значение S.template getValue< 0, 0, 1>()
1478 Записывает в V[5] значение S.template getValue< 0, 0, 2>()
1480 Возвращает difference(V[0], V[1], V[2], V[3], V[4], V[5])
```

<a id="sym-1868371"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1491 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1491–1494

```
1493 Возвращает D1<DiffScheme>::inX(grid, ijk)[n]
```

<a id="sym-1868372"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1498 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1498–1501

```
1500 Возвращает D1<DiffScheme>::inY(grid, ijk)[n]
```

<a id="sym-1868373"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1504 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1504–1507

```
1506 Возвращает D1<DiffScheme>::inZ(grid, ijk)[n]
```

<a id="sym-1868374"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1512 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Stencil & S,int n)
```

AST · строки 1512–1515

```
1514 Возвращает D1<DiffScheme>::inX(S)[n]
```

<a id="sym-1868375"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1518 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Stencil & S,int n)
```

AST · строки 1518–1521

```
1520 Возвращает D1<DiffScheme>::inY(S)[n]
```

<a id="sym-1868376"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1524 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Stencil & S,int n)
```

AST · строки 1524–1527

```
1526 Возвращает D1<DiffScheme>::inZ(S)[n]
```

<a id="sym-1868377"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1538 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1538–1542

```
1540 Возвращает D1<CD_2NDT>::difference( grid.getValue(ijk.offsetBy( 1, 0, 0))[n], grid.getValue(ijk.offsetBy(-1, 0, 0))[n] )
```

<a id="sym-1868378"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1546 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1546–1550

```
1548 Возвращает D1<CD_2NDT>::difference( grid.getValue(ijk.offsetBy(0, 1, 0))[n], grid.getValue(ijk.offsetBy(0,-1, 0))[n] )
```

<a id="sym-1868379"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1554 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1554–1558

```
1556 Возвращает D1<CD_2NDT>::difference( grid.getValue(ijk.offsetBy(0, 0, 1))[n], grid.getValue(ijk.offsetBy(0, 0,-1))[n] )
```

<a id="sym-1868380"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1562 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Stencil & S,int n)
```

AST · строки 1562–1566

```
1564 Возвращает D1<CD_2NDT>::difference( S.template getValue< 1, 0, 0>()[n], S.template getValue<-1, 0, 0>()[n] )
```

<a id="sym-1868381"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1569 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Stencil & S,int n)
```

AST · строки 1569–1573

```
1571 Возвращает D1<CD_2NDT>::difference( S.template getValue< 0, 1, 0>()[n], S.template getValue< 0,-1, 0>()[n] )
```

<a id="sym-1868382"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1576 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Stencil & S,int n)
```

AST · строки 1576–1580

```
1578 Возвращает D1<CD_2NDT>::difference( S.template getValue< 0, 0, 1>()[n], S.template getValue< 0, 0,-1>()[n] )
```

<a id="sym-1868383"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1590 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1590–1594

```
1592 Возвращает D1<CD_2ND>::difference( grid.getValue(ijk.offsetBy( 1, 0, 0))[n] , grid.getValue(ijk.offsetBy(-1, 0, 0))[n] )
```

<a id="sym-1868384"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1598 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1598–1602

```
1600 Возвращает D1<CD_2ND>::difference( grid.getValue(ijk.offsetBy(0, 1, 0))[n] , grid.getValue(ijk.offsetBy(0,-1, 0))[n] )
```

<a id="sym-1868385"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1606 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1606–1610

```
1608 Возвращает D1<CD_2ND>::difference( grid.getValue(ijk.offsetBy(0, 0, 1))[n] , grid.getValue(ijk.offsetBy(0, 0,-1))[n] )
```

<a id="sym-1868386"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1615 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Stencil & S,int n)
```

AST · строки 1615–1619

```
1617 Возвращает D1<CD_2ND>::difference( S.template getValue< 1, 0, 0>()[n], S.template getValue<-1, 0, 0>()[n] )
```

<a id="sym-1868387"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1622 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Stencil & S,int n)
```

AST · строки 1622–1626

```
1624 Возвращает D1<CD_2ND>::difference( S.template getValue< 0, 1, 0>()[n], S.template getValue< 0,-1, 0>()[n] )
```

<a id="sym-1868388"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1629 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Stencil & S,int n)
```

AST · строки 1629–1633

```
1631 Возвращает D1<CD_2ND>::difference( S.template getValue< 0, 0, 1>()[n], S.template getValue< 0, 0,-1>()[n] )
```

<a id="sym-1868389"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1645 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1645–1650

```
1647 Возвращает D1<CD_4TH>::difference( grid.getValue(ijk.offsetBy(2, 0, 0))[n], grid.getValue(ijk.offsetBy( 1, 0, 0))[n], grid.getValue(ijk.offsetBy(-1,0, 0))[n], grid.getValue(ijk.offsetBy(-2, 0, 0))[n])
```

<a id="sym-1868390"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1654 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1654–1659

```
1656 Возвращает D1<CD_4TH>::difference( grid.getValue(ijk.offsetBy( 0, 2, 0))[n], grid.getValue(ijk.offsetBy( 0, 1, 0))[n], grid.getValue(ijk.offsetBy( 0,-1, 0))[n], grid.getValue(ijk.offsetBy( 0,-2, 0))[n])
```

<a id="sym-1868391"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1663 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1663–1668

```
1665 Возвращает D1<CD_4TH>::difference( grid.getValue(ijk.offsetBy(0,0, 2))[n], grid.getValue(ijk.offsetBy( 0, 0, 1))[n], grid.getValue(ijk.offsetBy(0,0,-1))[n], grid.getValue(ijk.offsetBy( 0, 0,-2))[n])
```

<a id="sym-1868392"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1672 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Stencil & S,int n)
```

AST · строки 1672–1677

```
1674 Возвращает D1<CD_4TH>::difference( S.template getValue< 2, 0, 0>()[n], S.template getValue< 1, 0, 0>()[n], S.template getValue<-1, 0, 0>()[n], S.template getValue<-2, 0, 0>()[n] )
```

<a id="sym-1868393"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1680 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Stencil & S,int n)
```

AST · строки 1680–1685

```
1682 Возвращает D1<CD_4TH>::difference( S.template getValue< 0, 2, 0>()[n], S.template getValue< 0, 1, 0>()[n], S.template getValue< 0,-1, 0>()[n], S.template getValue< 0,-2, 0>()[n])
```

<a id="sym-1868394"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1688 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Stencil & S,int n)
```

AST · строки 1688–1693

```
1690 Возвращает D1<CD_4TH>::difference( S.template getValue< 0, 0, 2>()[n], S.template getValue< 0, 0, 1>()[n], S.template getValue< 0, 0,-1>()[n], S.template getValue< 0, 0,-2>()[n])
```

<a id="sym-1868395"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1705 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1705–1711

```
1707 Возвращает D1<CD_6TH>::difference( grid.getValue(ijk.offsetBy( 3, 0, 0))[n], grid.getValue(ijk.offsetBy( 2, 0, 0))[n], grid.getValue(ijk.offsetBy( 1, 0, 0))[n], grid.getValue(ijk.offsetBy(-1, 0, 0))[n], grid.getValue(ijk.offsetBy(-2, 0, 0))[n], grid.getValue(ijk.offsetBy(-3, 0, 0))[n] )
```

<a id="sym-1868396"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1715 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1715–1721

```
1717 Возвращает D1<CD_6TH>::difference( grid.getValue(ijk.offsetBy( 0, 3, 0))[n], grid.getValue(ijk.offsetBy( 0, 2, 0))[n], grid.getValue(ijk.offsetBy( 0, 1, 0))[n], grid.getValue(ijk.offsetBy( 0,-1, 0))[n], grid.getValue(ijk.offsetBy( 0,-2, 0))[n], grid.getValue(ijk.offsetBy( 0,-3, 0))[n] )
```

<a id="sym-1868397"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1725 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Accessor & grid,const Coord & ijk,int n)
```

AST · строки 1725–1731

```
1727 Возвращает D1<CD_6TH>::difference( grid.getValue(ijk.offsetBy( 0, 0, 3))[n], grid.getValue(ijk.offsetBy( 0, 0, 2))[n], grid.getValue(ijk.offsetBy( 0, 0, 1))[n], grid.getValue(ijk.offsetBy( 0, 0,-1))[n], grid.getValue(ijk.offsetBy( 0, 0,-2))[n], grid.getValue(ijk.offsetBy( 0, 0,-3))[n] )
```

<a id="sym-1868398"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1736 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inX(const Stencil & S,int n)
```

AST · строки 1736–1742

```
1738 Возвращает D1<CD_6TH>::difference( S.template getValue< 3, 0, 0>()[n], S.template getValue< 2, 0, 0>()[n], S.template getValue< 1, 0, 0>()[n], S.template getValue<-1, 0, 0>()[n], S.template getValue<-2, 0, 0>()[n], S.template getValue<-3, 0, 0>()[n] )
```

<a id="sym-1868399"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1745 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inY(const Stencil & S,int n)
```

AST · строки 1745–1751

```
1747 Возвращает D1<CD_6TH>::difference( S.template getValue< 0, 3, 0>()[n], S.template getValue< 0, 2, 0>()[n], S.template getValue< 0, 1, 0>()[n], S.template getValue< 0,-1, 0>()[n], S.template getValue< 0,-2, 0>()[n], S.template getValue< 0,-3, 0>()[n] )
```

<a id="sym-1868400"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1754 · function

```
Stencil::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::D1Vec::inZ(const Stencil & S,int n)
```

AST · строки 1754–1760

```
1756 Возвращает D1<CD_6TH>::difference( S.template getValue< 0, 0, 3>()[n], S.template getValue< 0, 0, 2>()[n], S.template getValue< 0, 0, 1>()[n], S.template getValue< 0, 0,-1>()[n], S.template getValue< 0, 0,-2>()[n], S.template getValue< 0, 0,-3>()[n] )
```

<a id="sym-1868401"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1768 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868415) · [вариант 2](symbols-1869.md#sym-1868429) · [вариант 3](symbols-1869.md#sym-1868443)

<a id="sym-1868402"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1770 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868416) · [вариант 2](symbols-1869.md#sym-1868430) · [вариант 3](symbols-1869.md#sym-1868444)

<a id="sym-1868403"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1772 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868417) · [вариант 2](symbols-1869.md#sym-1868431) · [вариант 3](symbols-1869.md#sym-1868445)

<a id="sym-1868404"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1776 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868418) · [вариант 2](symbols-1869.md#sym-1868432) · [вариант 3](symbols-1869.md#sym-1868446)

Комментарий исходника

```
cross derivatives
```

<a id="sym-1868405"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1779 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868419) · [вариант 2](symbols-1869.md#sym-1868433) · [вариант 3](symbols-1869.md#sym-1868447)

<a id="sym-1868406"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1782 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868420) · [вариант 2](symbols-1869.md#sym-1868434) · [вариант 3](symbols-1869.md#sym-1868448)

<a id="sym-1868407"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1787 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868421) · [вариант 2](symbols-1869.md#sym-1868435) · [вариант 3](symbols-1869.md#sym-1868449)

Комментарий исходника

```
stencil access version
```

<a id="sym-1868408"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1789 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868422) · [вариант 2](symbols-1869.md#sym-1868436) · [вариант 3](symbols-1869.md#sym-1868450)

<a id="sym-1868409"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1791 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868423) · [вариант 2](symbols-1869.md#sym-1868437) · [вариант 3](symbols-1869.md#sym-1868451)

<a id="sym-1868410"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1795 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868424) · [вариант 2](symbols-1869.md#sym-1868438) · [вариант 3](symbols-1869.md#sym-1868452)

Комментарий исходника

```
cross derivatives
```

<a id="sym-1868411"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1798 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868425) · [вариант 2](symbols-1869.md#sym-1868439) · [вариант 3](symbols-1869.md#sym-1868453)

<a id="sym-1868412"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1801 · prototype

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Stencil & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1869.md#sym-1868426) · [вариант 2](symbols-1869.md#sym-1868440) · [вариант 3](symbols-1869.md#sym-1868454)

<a id="sym-1868413"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1810 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::difference(const ValueType & xp1,const ValueType & xp0,const ValueType & xm1)
```

AST · строки 1810–1813

```
1812 Возвращает xp1 + xm1 - ValueType(2)*xp0
```

<a id="sym-1868414"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::crossdifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1816 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::crossdifference(const ValueType & xpyp,const ValueType & xpym,const ValueType & xmyp,const ValueType & xmym)
```

AST · строки 1816–1820

```
1819 Возвращает ValueType(0.25)*(xpyp + xmym - xpym - xmyp)
```

<a id="sym-1868415"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1824 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1824–1828

```
1826 Возвращает difference( grid.getValue(ijk.offsetBy( 1,0,0)), grid.getValue(ijk), grid.getValue(ijk.offsetBy(-1,0,0)) )
```

<a id="sym-1868416"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1831 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1831–1836

```
1834 Возвращает difference( grid.getValue(ijk.offsetBy(0, 1,0)), grid.getValue(ijk), grid.getValue(ijk.offsetBy(0,-1,0)) )
```

<a id="sym-1868417"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1839 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1839–1843

```
1841 Возвращает difference( grid.getValue(ijk.offsetBy( 0,0, 1)), grid.getValue(ijk), grid.getValue(ijk.offsetBy( 0,0,-1)) )
```

<a id="sym-1868418"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1847 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1847–1853

```
1849 Возвращает crossdifference( grid.getValue(ijk.offsetBy(1, 1,0)), grid.getValue(ijk.offsetBy( 1,-1,0)), grid.getValue(ijk.offsetBy(-1,1,0)), grid.getValue(ijk.offsetBy(-1,-1,0)))
```

<a id="sym-1868419"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1856 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1856–1861

```
1858 Возвращает crossdifference( grid.getValue(ijk.offsetBy(1,0, 1)), grid.getValue(ijk.offsetBy(1, 0,-1)), grid.getValue(ijk.offsetBy(-1,0,1)), grid.getValue(ijk.offsetBy(-1,0,-1)) )
```

<a id="sym-1868420"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1864 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1864–1869

```
1866 Возвращает crossdifference( grid.getValue(ijk.offsetBy(0, 1,1)), grid.getValue(ijk.offsetBy(0, 1,-1)), grid.getValue(ijk.offsetBy(0,-1,1)), grid.getValue(ijk.offsetBy(0,-1,-1)) )
```

<a id="sym-1868421"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1874 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1874–1878

```
1876 Возвращает difference( S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue<-1, 0, 0>() )
```

<a id="sym-1868422"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1881 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1881–1885

```
1883 Возвращает difference( S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0,-1, 0>() )
```

<a id="sym-1868423"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1888 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1888–1892

```
1890 Возвращает difference( S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0, 0,-1>() )
```

<a id="sym-1868424"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1896 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1896–1900

```
1898 Возвращает crossdifference(S.template getValue< 1, 1, 0>(), S.template getValue< 1,-1, 0>(), S.template getValue<-1, 1, 0>(), S.template getValue<-1,-1, 0>() )
```

<a id="sym-1868425"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1903 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1903–1907

```
1905 Возвращает crossdifference(S.template getValue< 1, 0, 1>(), S.template getValue< 1, 0,-1>(), S.template getValue<-1, 0, 1>(), S.template getValue<-1, 0,-1>() )
```

<a id="sym-1868426"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1910 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1910–1914

```
1912 Возвращает crossdifference(S.template getValue< 0, 1, 1>(), S.template getValue< 0, 1,-1>(), S.template getValue< 0,-1, 1>(), S.template getValue< 0,-1,-1>() )
```

<a id="sym-1868427"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1924 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::difference(const ValueType & xp2,const ValueType & xp1,const ValueType & xp0,const ValueType & xm1,const ValueType & xm2)
```

AST · строки 1924–1927

```
1926 Возвращает ValueType(-1./12.)*(xp2 + xm2) + ValueType(4./3.)*(xp1 + xm1) -ValueType(2.5)*xp0
```

<a id="sym-1868428"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::crossdifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1930 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::crossdifference(const ValueType & xp2yp2,const ValueType & xp2yp1,const ValueType & xp2ym1,const ValueType & xp2ym2,const ValueType & xp1yp2,const ValueType & xp1yp1,const ValueType & xp1ym1,const ValueType & xp1ym2,const ValueType & xm2yp2,const ValueType & xm2yp1,const ValueType & xm2ym1,const ValueType & xm2ym2,const ValueType & xm1yp2,const ValueType & xm1yp1,const ValueType & xm1ym1,const ValueType & xm1ym2)
```

AST · строки 1930–1946

```
1938 Объявляет — ValueType tmp1 = ValueType(2./3.0)*(xp1yp1 - xm1yp1 - xp1ym1 + xm1ym1)- ValueType(1./12.)*(xp2yp1 - xm2yp1 - xp2ym1 + xm2ym1);
1941 Объявляет — ValueType tmp2 = ValueType(2./3.0)*(xp1yp2 - xm1yp2 - xp1ym2 + xm1ym2)- ValueType(1./12.)*(xp2yp2 - xm2yp2 - xp2ym2 + xm2ym2);
1945 Возвращает ValueType(2./3.)*tmp1 - ValueType(1./12.)*tmp2
```

<a id="sym-1868429"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1952 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1952–1958

```
1954 Возвращает difference( grid.getValue(ijk.offsetBy(2,0,0)), grid.getValue(ijk.offsetBy( 1,0,0)), grid.getValue(ijk), grid.getValue(ijk.offsetBy(-1,0,0)), grid.getValue(ijk.offsetBy(-2, 0, 0)))
```

<a id="sym-1868430"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1961 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1961–1967

```
1963 Возвращает difference( grid.getValue(ijk.offsetBy(0, 2,0)), grid.getValue(ijk.offsetBy(0, 1,0)), grid.getValue(ijk), grid.getValue(ijk.offsetBy(0,-1,0)), grid.getValue(ijk.offsetBy(0,-2, 0)))
```

<a id="sym-1868431"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1970 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1970–1976

```
1972 Возвращает difference( grid.getValue(ijk.offsetBy(0,0, 2)), grid.getValue(ijk.offsetBy(0, 0,1)), grid.getValue(ijk), grid.getValue(ijk.offsetBy(0,0,-1)), grid.getValue(ijk.offsetBy(0,0,-2)))
```

<a id="sym-1868432"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1980 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1980–1990

```
1982 Операция — using ValueType = typename Accessor::ValueType;
1983 Объявляет — typename Accessor::ValueType tmp1 = D1<CD_4TH>::inX(grid, ijk.offsetBy(0, 1, 0)) - D1<CD_4TH>::inX(grid, ijk.offsetBy(0,-1, 0));
1986 Объявляет — typename Accessor::ValueType tmp2 = D1<CD_4TH>::inX(grid, ijk.offsetBy(0, 2, 0)) - D1<CD_4TH>::inX(grid, ijk.offsetBy(0,-2, 0));
1989 Возвращает ValueType(2./3.)*tmp1 - ValueType(1./12.)*tmp2
```

<a id="sym-1868433"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 1993 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 1993–2003

```
1995 Операция — using ValueType = typename Accessor::ValueType;
1996 Объявляет — typename Accessor::ValueType tmp1 = D1<CD_4TH>::inX(grid, ijk.offsetBy(0, 0, 1)) - D1<CD_4TH>::inX(grid, ijk.offsetBy(0, 0,-1));
1999 Объявляет — typename Accessor::ValueType tmp2 = D1<CD_4TH>::inX(grid, ijk.offsetBy(0, 0, 2)) - D1<CD_4TH>::inX(grid, ijk.offsetBy(0, 0,-2));
2002 Возвращает ValueType(2./3.)*tmp1 - ValueType(1./12.)*tmp2
```

<a id="sym-1868434"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2006 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2006–2016

```
2008 Операция — using ValueType = typename Accessor::ValueType;
2009 Объявляет — typename Accessor::ValueType tmp1 = D1<CD_4TH>::inY(grid, ijk.offsetBy(0, 0, 1)) - D1<CD_4TH>::inY(grid, ijk.offsetBy(0, 0,-1));
2012 Объявляет — typename Accessor::ValueType tmp2 = D1<CD_4TH>::inY(grid, ijk.offsetBy(0, 0, 2)) - D1<CD_4TH>::inY(grid, ijk.offsetBy(0, 0,-2));
2015 Возвращает ValueType(2./3.)*tmp1 - ValueType(1./12.)*tmp2
```

<a id="sym-1868435"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2021 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2021–2026

```
2023 Возвращает difference(S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue<-2, 0, 0>() )
```

<a id="sym-1868436"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2029 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2029–2034

```
2031 Возвращает difference(S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0,-2, 0>() )
```

<a id="sym-1868437"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2037 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2037–2042

```
2039 Возвращает difference(S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0,-2>() )
```

<a id="sym-1868438"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2046 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2046–2057

```
2048 Возвращает crossdifference( S.template getValue< 2, 2, 0>(), S.template getValue< 2, 1, 0>(), S.template getValue< 2,-1, 0>(), S.template getValue< 2,-2, 0>(), S.template getValue< 1, 2, 0>(), S.template getValue< 1, 1, 0>(), S.template getValue< 1,-1, 0>(), S.template getValue< 1,-2, 0>(), S.template getValue<-2, 2, 0>(), S.template getValue<-2, 1, 0>(), S.template getValue<-2,-1, 0>(), S.template getValue<-2,-2, 0>(), S.template getValue<-1, 2, 0>(), S.template getValue<-1, 1, 0>(), S.template getValue<-1,-1, 0>(), S.template getValue<-1,-2, 0>() )
```

<a id="sym-1868439"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2060 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2060–2071

```
2062 Возвращает crossdifference( S.template getValue< 2, 0, 2>(), S.template getValue< 2, 0, 1>(), S.template getValue< 2, 0,-1>(), S.template getValue< 2, 0,-2>(), S.template getValue< 1, 0, 2>(), S.template getValue< 1, 0, 1>(), S.template getValue< 1, 0,-1>(), S.template getValue< 1, 0,-2>(), S.template getValue<-2, 0, 2>(), S.template getValue<-2, 0, 1>(), S.template getValue<-2, 0,-1>(), S.template getValue<-2, 0,-2>(), S.template getValue<-1, 0, 2>(), S.template getValue<-1, 0, 1>(), S.template getValue<-1, 0,-1>(), S.template getValue<-1, 0,-2>() )
```

<a id="sym-1868440"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2074 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2074–2085

```
2076 Возвращает crossdifference( S.template getValue< 0, 2, 2>(), S.template getValue< 0, 2, 1>(), S.template getValue< 0, 2,-1>(), S.template getValue< 0, 2,-2>(), S.template getValue< 0, 1, 2>(), S.template getValue< 0, 1, 1>(), S.template getValue< 0, 1,-1>(), S.template getValue< 0, 1,-2>(), S.template getValue< 0,-2, 2>(), S.template getValue< 0,-2, 1>(), S.template getValue< 0,-2,-1>(), S.template getValue< 0,-2,-2>(), S.template getValue< 0,-1, 2>(), S.template getValue< 0,-1, 1>(), S.template getValue< 0,-1,-1>(), S.template getValue< 0,-1,-2>() )
```

<a id="sym-1868441"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::difference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2094 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::difference(const ValueType & xp3,const ValueType & xp2,const ValueType & xp1,const ValueType & xp0,const ValueType & xm1,const ValueType & xm2,const ValueType & xm3)
```

AST · строки 2094–2100

```
2098 Возвращает ValueType(1./90.)*(xp3 + xm3) - ValueType(3./20.)*(xp2 + xm2) + ValueType(1.5)*(xp1 + xm1) - ValueType(49./18.)*xp0
```

<a id="sym-1868442"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::crossdifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2103 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::crossdifference(const ValueType & xp1yp1,const ValueType & xm1yp1,const ValueType & xp1ym1,const ValueType & xm1ym1,const ValueType & xp2yp1,const ValueType & xm2yp1,const ValueType & xp2ym1,const ValueType & xm2ym1,const ValueType & xp3yp1,const ValueType & xm3yp1,const ValueType & xp3ym1,const ValueType & xm3ym1,const ValueType & xp1yp2,const ValueType & xm1yp2,const ValueType & xp1ym2,const ValueType & xm1ym2,const ValueType & xp2yp2,const ValueType & xm2yp2,const ValueType & xp2ym2,const ValueType & xm2ym2,const ValueType & xp3yp2,const ValueType & xm3yp2,const ValueType & xp3ym2,const ValueType & xm3ym2,const ValueType & xp1yp3,const ValueType & xm1yp3,const ValueType & xp1ym3,const ValueType & xm1ym3,const ValueType & xp2yp3,const ValueType & xm2yp3,const ValueType & xp2ym3,const ValueType & xm2ym3,const ValueType & xp3yp3,const ValueType & xm3yp3,const ValueType & xp3ym3,const ValueType & xm3ym3)
```

AST · строки 2103–2138

```
2122 Объявляет — ValueType tmp1 = ValueType(0.7500)*(xp1yp1 - xm1yp1 - xp1ym1 + xm1ym1) - ValueType(0.1500)*(xp2yp1 - xm2yp1 - xp2ym1 + xm2ym1) + ValueType(1./60.)*(xp3yp1 - xm3yp1 - xp3ym1 + xm3ym1);
2127 Объявляет — ValueType tmp2 = ValueType(0.7500)*(xp1yp2 - xm1yp2 - xp1ym2 + xm1ym2) - ValueType(0.1500)*(xp2yp2 - xm2yp2 - xp2ym2 + xm2ym2) + ValueType(1./60.)*(xp3yp2 - xm3yp2 - xp3ym2 + xm3ym2);
2132 Объявляет — ValueType tmp3 = ValueType(0.7500)*(xp1yp3 - xm1yp3 - xp1ym3 + xm1ym3) - ValueType(0.1500)*(xp2yp3 - xm2yp3 - xp2ym3 + xm2ym3) + ValueType(1./60.)*(xp3yp3 - xm3yp3 - xp3ym3 + xm3ym3);
2137 Возвращает ValueType(0.75)*tmp1 - ValueType(0.15)*tmp2 + ValueType(1./60)*tmp3
```

<a id="sym-1868443"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2143 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2143–2150

```
2145 Возвращает difference( grid.getValue(ijk.offsetBy( 3, 0, 0)), grid.getValue(ijk.offsetBy( 2, 0, 0)), grid.getValue(ijk.offsetBy( 1, 0, 0)), grid.getValue(ijk), grid.getValue(ijk.offsetBy(-1, 0, 0)), grid.getValue(ijk.offsetBy(-2, 0, 0)), grid.getValue(ijk.offsetBy(-3, 0, 0)) )
```

<a id="sym-1868444"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2153 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2153–2160

```
2155 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 3, 0)), grid.getValue(ijk.offsetBy( 0, 2, 0)), grid.getValue(ijk.offsetBy( 0, 1, 0)), grid.getValue(ijk), grid.getValue(ijk.offsetBy( 0,-1, 0)), grid.getValue(ijk.offsetBy( 0,-2, 0)), grid.getValue(ijk.offsetBy( 0,-3, 0)) )
```

<a id="sym-1868445"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2163 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2163–2171

```
2166 Возвращает difference( grid.getValue(ijk.offsetBy( 0, 0, 3)), grid.getValue(ijk.offsetBy( 0, 0, 2)), grid.getValue(ijk.offsetBy( 0, 0, 1)), grid.getValue(ijk), grid.getValue(ijk.offsetBy( 0, 0,-1)), grid.getValue(ijk.offsetBy( 0, 0,-2)), grid.getValue(ijk.offsetBy( 0, 0,-3)) )
```

<a id="sym-1868446"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2174 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2174–2187

```
2176 Операция — using ValueT = typename Accessor::ValueType;
2177 Объявляет — ValueT tmp1 = D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 1, 0)) - D1<CD_6TH>::inX(grid, ijk.offsetBy(0,-1, 0));
2180 Объявляет — ValueT tmp2 = D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 2, 0)) - D1<CD_6TH>::inX(grid, ijk.offsetBy(0,-2, 0));
2183 Объявляет — ValueT tmp3 = D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 3, 0)) - D1<CD_6TH>::inX(grid, ijk.offsetBy(0,-3, 0));
2186 Возвращает ValueT(0.75*tmp1 - 0.15*tmp2 + 1./60*tmp3)
```

<a id="sym-1868447"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2190 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2190–2203

```
2192 Операция — using ValueT = typename Accessor::ValueType;
2193 Объявляет — ValueT tmp1 = D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 0, 1)) - D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 0,-1));
2196 Объявляет — ValueT tmp2 = D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 0, 2)) - D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 0,-2));
2199 Объявляет — ValueT tmp3 = D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 0, 3)) - D1<CD_6TH>::inX(grid, ijk.offsetBy(0, 0,-3));
2202 Возвращает ValueT(0.75*tmp1 - 0.15*tmp2 + 1./60*tmp3)
```

<a id="sym-1868448"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2206 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2206–2219

```
2208 Операция — using ValueT = typename Accessor::ValueType;
2209 Объявляет — ValueT tmp1 = D1<CD_6TH>::inY(grid, ijk.offsetBy(0, 0, 1)) - D1<CD_6TH>::inY(grid, ijk.offsetBy(0, 0,-1));
2212 Объявляет — ValueT tmp2 = D1<CD_6TH>::inY(grid, ijk.offsetBy(0, 0, 2)) - D1<CD_6TH>::inY(grid, ijk.offsetBy(0, 0,-2));
2215 Объявляет — ValueT tmp3 = D1<CD_6TH>::inY(grid, ijk.offsetBy(0, 0, 3)) - D1<CD_6TH>::inY(grid, ijk.offsetBy(0, 0,-3));
2218 Возвращает ValueT(0.75*tmp1 - 0.15*tmp2 + 1./60*tmp3)
```

<a id="sym-1868449"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2224 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inX(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2224–2230

```
2226 Возвращает difference( S.template getValue< 3, 0, 0>(), S.template getValue< 2, 0, 0>(), S.template getValue< 1, 0, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue<-1, 0, 0>(), S.template getValue<-2, 0, 0>(), S.template getValue<-3, 0, 0>() )
```

<a id="sym-1868450"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2233 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2233–2240

```
2235 Возвращает difference( S.template getValue< 0, 3, 0>(), S.template getValue< 0, 2, 0>(), S.template getValue< 0, 1, 0>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0,-1, 0>(), S.template getValue< 0,-2, 0>(), S.template getValue< 0,-3, 0>() )
```

<a id="sym-1868451"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2243 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2243–2249

```
2245 Возвращает difference( S.template getValue< 0, 0, 3>(), S.template getValue< 0, 0, 2>(), S.template getValue< 0, 0, 1>(), S.template getValue< 0, 0, 0>(), S.template getValue< 0, 0,-1>(), S.template getValue< 0, 0,-2>(), S.template getValue< 0, 0,-3>() )
```

<a id="sym-1868452"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2252 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandY(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2252–2272

```
2254 Возвращает crossdifference( S.template getValue< 1, 1, 0>(), S.template getValue<-1, 1, 0>(), S.template getValue< 1,-1, 0>(), S.template getValue<-1,-1, 0>(), S.template getValue< 2, 1, 0>(), S.template getValue<-2, 1, 0>(), S.template getValue< 2,-1, 0>(), S.template getValue<-2,-1, 0>(), S.template getValue< 3, 1, 0>(), S.template getValue<-3, 1, 0>(), S.template getValue< 3,-1, 0>(), S.template getValue<-3,-1, 0>(), S.template getValue< 1, 2, 0>(), S.template getValue<-1, 2, 0>(), S.template getValue< 1,-2, 0>(), S.template getValue<-1,-2, 0>(), S.template getValue< 2, 2, 0>(), S.template getValue<-2, 2, 0>(), S.template getValue< 2,-2, 0>(), S.template getValue<-2,-2, 0>(), S.template getValue< 3, 2, 0>(), S.template getValue<-3, 2, 0>(), S.template getValue< 3,-2, 0>(), S.template getValue<-3,-2, 0>(), S.template getValue< 1, 3, 0>(), S.template getValue<-1, 3, 0>(), S.template getValue< 1,-3, 0>(), S.template getValue<-1,-3, 0>(), S.template getValue< 2, 3, 0>(), S.template getValue<-2, 3, 0>(), S.template getValue< 2,-3, 0>(), S.template getValue<-2,-3, 0>(), S.template getValue< 3, 3, 0>(), S.template getValue<-3, 3, 0>(), S.template getValue< 3,-3, 0>(), S.template getValue<-3,-3, 0>() )
```

<a id="sym-1868453"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2275 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inXandZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2275–2295

```
2277 Возвращает crossdifference( S.template getValue< 1, 0, 1>(), S.template getValue<-1, 0, 1>(), S.template getValue< 1, 0,-1>(), S.template getValue<-1, 0,-1>(), S.template getValue< 2, 0, 1>(), S.template getValue<-2, 0, 1>(), S.template getValue< 2, 0,-1>(), S.template getValue<-2, 0,-1>(), S.template getValue< 3, 0, 1>(), S.template getValue<-3, 0, 1>(), S.template getValue< 3, 0,-1>(), S.template getValue<-3, 0,-1>(), S.template getValue< 1, 0, 2>(), S.template getValue<-1, 0, 2>(), S.template getValue< 1, 0,-2>(), S.template getValue<-1, 0,-2>(), S.template getValue< 2, 0, 2>(), S.template getValue<-2, 0, 2>(), S.template getValue< 2, 0,-2>(), S.template getValue<-2, 0,-2>(), S.template getValue< 3, 0, 2>(), S.template getValue<-3, 0, 2>(), S.template getValue< 3, 0,-2>(), S.template getValue<-3, 0,-2>(), S.template getValue< 1, 0, 3>(), S.template getValue<-1, 0, 3>(), S.template getValue< 1, 0,-3>(), S.template getValue<-1, 0,-3>(), S.template getValue< 2, 0, 3>(), S.template getValue<-2, 0, 3>(), S.template getValue< 2, 0,-3>(), S.template getValue<-2, 0,-3>(), S.template getValue< 3, 0, 3>(), S.template getValue<-3, 0, 3>(), S.template getValue< 3, 0,-3>(), S.template getValue<-3, 0,-3>() )
```

<a id="sym-1868454"></a>

## openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/FiniteDifference.h, строка 2298 · function

```
Stencil::ValueType openvdb::OPENVDB_VERSION_NAME::math::D2::inYandZ(const Stencil & S)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_FINITEDIFFERENCE_HAS_BEEN_INCLUDED
```

AST · строки 2298–2318

```
2300 Возвращает crossdifference( S.template getValue< 0, 1, 1>(), S.template getValue< 0,-1, 1>(), S.template getValue< 0, 1,-1>(), S.template getValue< 0,-1,-1>(), S.template getValue< 0, 2, 1>(), S.template getValue< 0,-2, 1>(), S.template getValue< 0, 2,-1>(), S.template getValue< 0,-2,-1>(), S.template getValue< 0, 3, 1>(), S.template getValue< 0,-3, 1>(), S.template getValue< 0, 3,-1>(), S.template getValue< 0,-3,-1>(), S.template getValue< 0, 1, 2>(), S.template getValue< 0,-1, 2>(), S.template getValue< 0, 1,-2>(), S.template getValue< 0,-1,-2>(), S.template getValue< 0, 2, 2>(), S.template getValue< 0,-2, 2>(), S.template getValue< 0, 2,-2>(), S.template getValue< 0,-2,-2>(), S.template getValue< 0, 3, 2>(), S.template getValue< 0,-3, 2>(), S.template getValue< 0, 3,-2>(), S.template getValue< 0,-3,-2>(), S.template getValue< 0, 1, 3>(), S.template getValue< 0,-1, 3>(), S.template getValue< 0, 1,-3>(), S.template getValue< 0,-1,-3>(), S.template getValue< 0, 2, 3>(), S.template getValue< 0,-2, 3>(), S.template getValue< 0, 2,-3>(), S.template getValue< 0,-2,-3>(), S.template getValue< 0, 3, 3>(), S.template getValue< 0,-3, 3>(), S.template getValue< 0, 3,-3>(), S.template getValue< 0,-3,-3>() )
```

<a id="sym-1868455"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::imath_half_to_float

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 300 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::internal::imath_half_to_float(imath_half_bits_t h)
```

AST · строки 300–378

```
302 Ветка препроцессора — #if defined(__F16C__)
308   Ветка препроцессора — # ifdef _MSC_VER
310     Возвращает _mm_cvtss_f32 (_mm_cvtph_ps (_mm_set1_epi16 (h)))
311     Ветка препроцессора — # else
312       Возвращает _cvtsh_ss (h)
314   Ветка препроцессора — #elif defined(IMATH_HALF_USE_LOOKUP_TABLE) && !defined(IMATH_HALF_NO_LOOKUP_TABLE)
315     Возвращает imath_half_to_float_table[h].f
316     Ветка препроцессора — #else
317       Объявляет — imath_half_uif_t v;
322       Объявляет — uint32_t hexpmant = ( (uint32_t)(h) << 17 ) >> 4;
323       Записывает в v.i значение ((uint32_t)(h >> 15)) << 31
326       Если (OPENVDB_LIKELY ((hexpmant >= 0x00800000)))
328         Обновляет v.i операцией |= с hexpmant
331         Если (OPENVDB_LIKELY ((hexpmant < 0x0f800000)))
332           Обновляет v.i операцией += с 0x38000000
333         Иначе
334           Обновляет v.i операцией |= с 0x7f800000
336       Иначе
336         Если (hexpmant != 0)
344           Объявляет — uint32_t lc;
345           Ветка препроцессора — # if defined(_MSC_VER)
350             Объявляет — unsigned long bsr;
351             Вызывает _BitScanReverse (&bsr, hexpmant)
352             Записывает в lc значение (31 - bsr)
353             Ветка препроцессора — # elif defined(__GNUC__) || defined(__clang__)
354               Записывает в lc значение (uint32_t) __builtin_clz (hexpmant)
355               Ветка препроцессора — # else
356                 Записывает в lc значение 0
357                 Цикл с условием — while (0 == ((hexpmant << lc) & 0x80000000))
358                   Операция — ++lc
360           Обновляет lc операцией -= с 8
369           Обновляет v.i операцией |= с 0x38800000
373           Обновляет v.i операцией |= с (hexpmant << lc)
374           Обновляет v.i операцией -= с (lc << 23)
376       Возвращает v.f
```

<a id="sym-1868456"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::imath_float_to_half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 388 · function

```
imath_half_bits_t openvdb::OPENVDB_VERSION_NAME::math::internal::imath_float_to_half(float f)
```

AST · строки 388–459

```
390 Ветка препроцессора — #if defined(__F16C__)
391   Ветка препроцессора — # ifdef _MSC_VER
393     Возвращает _mm_extract_epi16 ( _mm_cvtps_ph (_mm_set_ss (f), (_MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC)), 0)
396     Ветка препроцессора — # else
398       Возвращает _cvtss_sh (f, (_MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC))
400   Ветка препроцессора — #else
401     Объявляет — imath_half_uif_t v;
402     Объявляет — imath_half_bits_t ret;
403     Объявляет — uint32_t e, m, ui, r, shift;
405     Записывает в v.f значение f
407     Записывает в ui значение (v.i & ~0x80000000)
408     Записывает в ret значение ((v.i >> 16) & 0x8000)
411     Если (ui >= 0x38800000)
414       Если (OPENVDB_UNLIKELY (ui >= 0x7f800000))
416         Обновляет ret операцией |= с 0x7c00
417         Если (ui == 0x7f800000)
418           Возвращает ret
419         Записывает в m значение (ui & 0x7fffff) >> 13
421         Возвращает ret | (uint16_t)m | (uint16_t)(m == 0)
425       Если (OPENVDB_UNLIKELY (ui > 0x477fefff))
427         Ветка препроцессора — # ifdef IMATH_HALF_ENABLE_FP_EXCEPTIONS
428           Вызывает feraiseexcept (FE_OVERFLOW)
430         Возвращает ret | 0x7c00
433       Обновляет ui операцией -= с 0x38000000
434       Записывает в ui значение ((ui + 0x00000fff + ((ui >> 13) & 1)) >> 13)
435       Возвращает ret | (uint16_t)ui
439     Если (ui < 0x33000001)
441       Ветка препроцессора — # ifdef IMATH_HALF_ENABLE_FP_EXCEPTIONS
442         Если (ui == 0)
443           Возвращает ret
444         Вызывает feraiseexcept (FE_UNDERFLOW)
446       Возвращает ret
450     Записывает в e значение (ui >> 23)
451     Записывает в shift значение 0x7e - e
452     Записывает в m значение 0x800000 | (ui & 0x7fffff)
453     Записывает в r значение m << (32 - shift)
454     Обновляет ret операцией |= с (m >> shift)
455     Если (r > 0x80000000 || (r == 0x80000000 && (ret & 0x1) != 0))
456       Операция — ++ret
457     Возвращает ret
```

<a id="sym-1868457"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 522 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half()
```

Явное объявление · строки 522–522

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868458"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 525 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half(float f)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868492)

Комментарий исходника

```
Construct from float
```

<a id="sym-1868459"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 528 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half(FromBitsTag,uint16_t bits)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868493)

Комментарий исходника

```
Construct from bit-vector
```

<a id="sym-1868460"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 531 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half(const half &)
```

Явное объявление · строки 531–531

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868461"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 534 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half(half &&)
```

Явное объявление · строки 534–534

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868462"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::~half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 537 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::~half()
```

Явное объявление · строки 537–537

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868463"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator float

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 542 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator float() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868494)

Комментарий исходника

```
Conversion to float
```

<a id="sym-1868464"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 548 · prototype

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868496)

Комментарий исходника

```
Unary minus
```

<a id="sym-1868465"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 551 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =(const half & h)
```

Явное объявление · строки 551–551

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1868466"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 554 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =(half && h)
```

Явное объявление · строки 554–554

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1868467"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 557 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =(float f)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868497)

Комментарий исходника

```
Assignment from float
```

<a id="sym-1868468"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 560 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=(half h)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868498)

Комментарий исходника

```
Addition assignment
```

<a id="sym-1868469"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 563 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=(float f)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868499)

Комментарий исходника

```
Addition assignment from float
```

<a id="sym-1868470"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 566 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=(half h)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868500)

Комментарий исходника

```
Subtraction assignment
```

<a id="sym-1868471"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 569 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=(float f)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868501)

Комментарий исходника

```
Subtraction assignment from float
```

<a id="sym-1868472"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 572 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=(half h)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868502)

Комментарий исходника

```
Multiplication assignment
```

<a id="sym-1868473"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 575 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=(float f)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868503)

Комментарий исходника

```
Multiplication assignment from float
```

<a id="sym-1868474"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 578 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=(half h)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868504)

Комментарий исходника

```
Division assignment
```

<a id="sym-1868475"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 581 · prototype

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=(float f)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868505)

Комментарий исходника

```
Division assignment from float
```

<a id="sym-1868476"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::round

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 588 · prototype

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::round(unsigned int n) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868495)

Комментарий исходника

```
Round to n-bit precision (n should be between 0 and 10).
After rounding, the significand's 10-n least significant
bits will be zero.
```

<a id="sym-1868477"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 595 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isFinite() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868508)

Комментарий исходника

```
Return true if a normalized number, a denormalized number, or
zero.
```

<a id="sym-1868478"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNormalized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 598 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNormalized() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868509)

Комментарий исходника

```
Return true if a normalized number.
```

<a id="sym-1868479"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isDenormalized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 601 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isDenormalized() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868510)

Комментарий исходника

```
Return true if a denormalized number.
```

<a id="sym-1868480"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 604 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isZero() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868511)

Комментарий исходника

```
Return true if zero.
```

<a id="sym-1868481"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 607 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNan() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868512)

Комментарий исходника

```
Return true if NAN.
```

<a id="sym-1868482"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isInfinity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 610 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isInfinity() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868513)

Комментарий исходника

```
Return true if a positive or a negative infinity
```

<a id="sym-1868483"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNegative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 613 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNegative() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868514)

Комментарий исходника

```
Return true if the sign bit is set (negative)
```

<a id="sym-1868484"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::posInf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 621 · prototype

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::posInf()
```

[Разбор связанной реализации](symbols-1869.md#sym-1868515)

Комментарий исходника

```
Return +infinity
```

<a id="sym-1868485"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::negInf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 624 · prototype

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::negInf()
```

[Разбор связанной реализации](symbols-1869.md#sym-1868516)

Комментарий исходника

```
Return -infinity
```

<a id="sym-1868486"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::qNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 627 · prototype

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::qNan()
```

[Разбор связанной реализации](symbols-1869.md#sym-1868517)

Комментарий исходника

```
Returns a NAN with the bit pattern 0111111111111111
```

<a id="sym-1868487"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::sNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 630 · prototype

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::sNan()
```

[Разбор связанной реализации](symbols-1869.md#sym-1868518)

Комментарий исходника

```
Return a NAN with the bit pattern 0111110111111111
```

<a id="sym-1868488"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::bits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 638 · prototype

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::internal::half::bits() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868519)

Комментарий исходника

```
Return the bit pattern
```

<a id="sym-1868489"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::setBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 641 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::internal::half::setBits(uint16_t bits)
```

[Разбор связанной реализации](symbols-1869.md#sym-1868520)

Комментарий исходника

```
Set the bit pattern
```

<a id="sym-1868490"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::mantissa

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 652 · prototype

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::internal::half::mantissa() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868506)

<a id="sym-1868491"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::exponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 653 · prototype

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::internal::half::exponent() const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868507)

<a id="sym-1868492"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 662 · function

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half(float f)
```

AST · строки 662–665

```
663 Инициализирует — : _h (imath_float_to_half (f))
664 Пустое тело функции.
```

<a id="sym-1868493"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::half

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 671 · function

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::half(FromBitsTag,uint16_t bits)
```

AST · строки 671–672

```
671 Инициализирует — : _h (bits)
672 Пустое тело функции.
```

<a id="sym-1868494"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator float

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 678 · function

```
openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator float() const
```

Границы Ctags · строки 678–681

```
680 Возвращает imath_half_to_float (_h)
```

<a id="sym-1868495"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::round

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 688 · function

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::round(unsigned int n) const
```

AST · строки 688–738

```
694 Если (n >= 10)
695   Возвращает *this
702 Объявляет — uint16_t s = _h & 0x8000;
703 Объявляет — uint16_t e = _h & 0x7fff;
712 Обновляет e операцией >>= с 9 - n
713 Обновляет e операцией += с e & 1
714 Обновляет e операцией <<= с 9 - n
720 Если (e >= 0x7c00)
726   Записывает в e значение _h
727   Обновляет e операцией >>= с 10 - n
728   Обновляет e операцией <<= с 10 - n
735 Объявляет — half h (FromBits, s | e);
737 Возвращает h
```

<a id="sym-1868496"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 745 · function

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -() const
```

AST · строки 745–748

```
747 Возвращает half (FromBits, bits() ^ 0x8000)
```

<a id="sym-1868497"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 751 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator =(float f)
```

AST · строки 751–755

```
753 Записывает в *this значение half (f)
754 Возвращает *this
```

<a id="sym-1868498"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 758 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=(half h)
```

AST · строки 758–762

```
760 Записывает в *this значение half (float (*this) + float (h))
761 Возвращает *this
```

<a id="sym-1868499"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 765 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator +=(float f)
```

AST · строки 765–769

```
767 Записывает в *this значение half (float (*this) + f)
768 Возвращает *this
```

<a id="sym-1868500"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 772 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=(half h)
```

AST · строки 772–776

```
774 Записывает в *this значение half (float (*this) - float (h))
775 Возвращает *this
```

<a id="sym-1868501"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 779 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator -=(float f)
```

AST · строки 779–783

```
781 Записывает в *this значение half (float (*this) - f)
782 Возвращает *this
```

<a id="sym-1868502"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 786 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=(half h)
```

AST · строки 786–790

```
788 Записывает в *this значение half (float (*this) * float (h))
789 Возвращает *this
```

<a id="sym-1868503"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 793 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator *=(float f)
```

AST · строки 793–797

```
795 Записывает в *this значение half (float (*this) * f)
796 Возвращает *this
```

<a id="sym-1868504"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 800 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=(half h)
```

AST · строки 800–804

```
802 Записывает в *this значение half (float (*this) / float (h))
803 Возвращает *this
```

<a id="sym-1868505"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 807 · function

```
half & openvdb::OPENVDB_VERSION_NAME::math::internal::half::operator /=(float f)
```

AST · строки 807–811

```
809 Записывает в *this значение half (float (*this) / f)
810 Возвращает *this
```

<a id="sym-1868506"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::mantissa

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 814 · function

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::internal::half::mantissa() const
```

AST · строки 814–817

```
816 Возвращает _h & 0x3ff
```

<a id="sym-1868507"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::exponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 820 · function

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::internal::half::exponent() const
```

AST · строки 820–823

```
822 Возвращает (_h >> 10) & 0x001f
```

<a id="sym-1868508"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 826 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isFinite() const
```

AST · строки 826–829

```
828 Возвращает exponent() < 31
```

<a id="sym-1868509"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNormalized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 832 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNormalized() const
```

AST · строки 832–835

```
834 Возвращает exponent() > 0 && exponent() < 31
```

<a id="sym-1868510"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isDenormalized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 838 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isDenormalized() const
```

AST · строки 838–841

```
840 Возвращает exponent() == 0 && mantissa() != 0
```

<a id="sym-1868511"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 844 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isZero() const
```

AST · строки 844–847

```
846 Возвращает (_h & 0x7fff) == 0
```

<a id="sym-1868512"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 850 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNan() const
```

AST · строки 850–853

```
852 Возвращает exponent() == 31 && mantissa() != 0
```

<a id="sym-1868513"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isInfinity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 856 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isInfinity() const
```

AST · строки 856–859

```
858 Возвращает exponent() == 31 && mantissa() == 0
```

<a id="sym-1868514"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNegative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 862 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::internal::half::isNegative() const
```

AST · строки 862–865

```
864 Возвращает (_h & 0x8000) != 0
```

<a id="sym-1868515"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::posInf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 868 · function

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::posInf()
```

AST · строки 868–871

```
870 Возвращает half (FromBits, 0x7c00)
```

<a id="sym-1868516"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::negInf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 874 · function

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::negInf()
```

AST · строки 874–877

```
876 Возвращает half (FromBits, 0xfc00)
```

<a id="sym-1868517"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::qNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 880 · function

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::qNan()
```

AST · строки 880–883

```
882 Возвращает half (FromBits, 0x7fff)
```

<a id="sym-1868518"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::sNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 886 · function

```
half openvdb::OPENVDB_VERSION_NAME::math::internal::half::sNan()
```

AST · строки 886–889

```
888 Возвращает half (FromBits, 0x7dff)
```

<a id="sym-1868519"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::bits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 892 · function

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::internal::half::bits() const
```

AST · строки 892–895

```
894 Возвращает _h
```

<a id="sym-1868520"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::half::setBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 898 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::internal::half::setBits(uint16_t bits)
```

Выполняет присваивание _h из bits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 898–901

```
900 Записывает в _h значение bits
```

<a id="sym-1868521"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 907 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::internal::printBits(std::ostream & os,half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1868522"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 908 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::internal::printBits(std::ostream & os,float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1868523"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 909 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::internal::printBits(char c[19],half h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1868524"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 910 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::internal::printBits(char c[35],float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1868525"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 913 · prototype

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::internal::operator <<(std::ostream & os,half h)
```

Комментарий исходника

```
Output h to os, formatted as a float
```

<a id="sym-1868526"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::operator >>

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 916 · prototype

```
std::istream & openvdb::OPENVDB_VERSION_NAME::math::internal::operator >>(std::istream & is,half & h)
```

Комментарий исходника

```
Input h from is
```

<a id="sym-1868527"></a>

## std::numeric_limits::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 933 · function

```
openvdb::math::internal::half std::numeric_limits::min()
```

AST · строки 933–936

```
935 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x0400)
```

<a id="sym-1868528"></a>

## std::numeric_limits::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 937 · function

```
openvdb::math::internal::half std::numeric_limits::max()
```

AST · строки 937–940

```
939 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x7bff)
```

<a id="sym-1868529"></a>

## std::numeric_limits::lowest

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 941 · function

```
openvdb::math::internal::half std::numeric_limits::lowest()
```

AST · строки 941–944

```
943 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0xfbff)
```

<a id="sym-1868530"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 953 · function

```
openvdb::math::internal::half std::numeric_limits::epsilon()
```

AST · строки 953–956

```
955 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x1400)
```

<a id="sym-1868531"></a>

## std::numeric_limits::round_error

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 957 · function

```
openvdb::math::internal::half std::numeric_limits::round_error()
```

AST · строки 957–960

```
959 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x3800)
```

<a id="sym-1868532"></a>

## std::numeric_limits::infinity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 972 · function

```
openvdb::math::internal::half std::numeric_limits::infinity()
```

AST · строки 972–975

```
974 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x7c00)
```

<a id="sym-1868533"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 976 · function

```
openvdb::math::internal::half std::numeric_limits::quiet_NaN()
```

AST · строки 976–979

```
978 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x7fff)
```

<a id="sym-1868534"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 980 · function

```
openvdb::math::internal::half std::numeric_limits::signaling_NaN()
```

AST · строки 980–983

```
982 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x7dff)
```

<a id="sym-1868535"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Half.h, строка 984 · function

```
openvdb::math::internal::half std::numeric_limits::denorm_min()
```

AST · строки 984–987

```
986 Возвращает openvdb::math::internal::half (openvdb::math::internal::half::FromBits, 0x0001)
```

<a id="sym-1868536"></a>

## openvdb::OPENVDB_VERSION_NAME::math::createSymmetricMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 101 · prototype

```
SharedPtr<SymmetricMap> openvdb::OPENVDB_VERSION_NAME::math::createSymmetricMap(const Mat3d & m)
```

Комментарий исходника

```
@brief Create a SymmetricMap from a symmetric matrix.
Decomposes the map into Rotation Diagonal Rotation^T
```

<a id="sym-1868537"></a>

## openvdb::OPENVDB_VERSION_NAME::math::createFullyDecomposedMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 106 · prototype

```
SharedPtr<FullyDecomposedMap> openvdb::OPENVDB_VERSION_NAME::math::createFullyDecomposedMap(const Mat4d & m)
```

Комментарий исходника

```
@brief General decomposition of a Matrix into a Unitary (e.g. rotation)
following a Symmetric (e.g. stretch & shear)
```

<a id="sym-1868538"></a>

## openvdb::OPENVDB_VERSION_NAME::math::createPolarDecomposedMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 119 · prototype

```
SharedPtr<PolarDecomposedMap> openvdb::OPENVDB_VERSION_NAME::math::createPolarDecomposedMap(const Mat3d & m)
```

Комментарий исходника

```
@brief Decomposes a general linear into translation following polar decomposition.

T U S where:

T: Translation
U: Unitary (rotation or reflection)
S: Symmetric

@note: the Symmetric is automatically decomposed into Q D Q^T, where
Q is rotation and D is diagonal.
```

<a id="sym-1868539"></a>

## openvdb::OPENVDB_VERSION_NAME::math::simplify

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 123 · prototype

```
SharedPtr<MapBase> openvdb::OPENVDB_VERSION_NAME::math::simplify(SharedPtr<AffineMap> affine)
```

Комментарий исходника

```
@brief reduces an AffineMap to a ScaleMap or a ScaleTranslateMap when it can
```

<a id="sym-1868540"></a>

## openvdb::OPENVDB_VERSION_NAME::math::approxInverse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 127 · prototype

```
Mat4d openvdb::OPENVDB_VERSION_NAME::math::approxInverse(const Mat4d & mat)
```

Комментарий исходника

```
@brief Returns the left pseudoInverse of the input matrix when the 3x3 part is symmetric
otherwise it zeros the 3x3 and reverses the translation.
```

<a id="sym-1868541"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::MapBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 141 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::MapBase::MapBase(const MapBase &)
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868542"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::~MapBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 142 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::MapBase::~MapBase()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868543"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 144 · prototype

```
SharedPtr<AffineMap> openvdb::OPENVDB_VERSION_NAME::math::MapBase::getAffineMap() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868544"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 147 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::math::MapBase::type() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868545"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::isType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 150 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::MapBase::isType() const
```

AST · строки 150–150

```
150 Возвращает this->type() == MapT::mapType()
```

<a id="sym-1868546"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 153 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::MapBase::isEqual(const MapBase & other) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868547"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 156 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::MapBase::isLinear() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868548"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 158 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::MapBase::hasUniformScale() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868549"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 160 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyMap(const Vec3d & in) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868550"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 161 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyInverseMap(const Vec3d & in) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868551"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 167 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJT(const Vec3d & in) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868552"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 168 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJT(const Vec3d & in,const Vec3d & domainPos) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868553"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 171 · prototype

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJC(const Mat3d & m) const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868554"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 172 · prototype

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyIJC(const Mat3d & m,const Vec3d & v,const Vec3d & domainPos) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868555"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 175 · prototype

```
double openvdb::OPENVDB_VERSION_NAME::math::MapBase::determinant() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868556"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 176 · prototype

```
double openvdb::OPENVDB_VERSION_NAME::math::MapBase::determinant(const Vec3d &) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868557"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 183 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::voxelSize() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868558"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 184 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::voxelSize(const Vec3d &) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868559"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 187 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::MapBase::read(std::istream &)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868560"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 188 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::MapBase::write(std::ostream &) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868561"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 190 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::math::MapBase::str() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868562"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 192 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::copy() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868563"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 196 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::preRotate(double radians,Axis axis=X_AXIS) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868564"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 197 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::preTranslate(const Vec3d &) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868565"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 198 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::preScale(const Vec3d &) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868566"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 199 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::preShear(double shear,Axis axis0,Axis axis1) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868567"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 201 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::postRotate(double radians,Axis axis=X_AXIS) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868568"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 202 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::postTranslate(const Vec3d &) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868569"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 203 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::postScale(const Vec3d &) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868570"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 204 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::postShear(double shear,Axis axis0,Axis axis1) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868571"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 213 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJacobian(const Vec3d & in) const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868572"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 214 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJacobian(const Vec3d & in,const Vec3d & domainPos) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868573"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 223 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyInverseJacobian(const Vec3d & in) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868574"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 224 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyInverseJacobian(const Vec3d & in,const Vec3d & domainPos) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868575"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 235 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJT(const Vec3d & in) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868576"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 236 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::MapBase::applyJT(const Vec3d & in,const Vec3d & domainPos) const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868577"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 244 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapBase::inverseMap() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1868578"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::MapBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 247 · function

```
openvdb::OPENVDB_VERSION_NAME::math::MapBase::MapBase()
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1868579"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapBase::isEqualBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 250 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::MapBase::isEqualBase(const MapT & self,const MapBase & other)
```

AST · строки 250–253

```
252 Возвращает other.isType<MapT>() && (self == *static_cast<const MapT*>(&other))
```

<a id="sym-1868580"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::instance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 267 · prototype

```
MapRegistry * openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1868581"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::createMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 270 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::createMap(const Name &)
```

Комментарий исходника

```
Create a new map of the given (registered) type name.
```

<a id="sym-1868582"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 273 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::isRegistered(const Name &)
```

Комментарий исходника

```
Return @c true if the given map type name is registered.
```

<a id="sym-1868583"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 276 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::registerMap(const Name &,MapBase::MapFactory)
```

Комментарий исходника

```
Register a map type along with a factory function.
```

<a id="sym-1868584"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::unregisterMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 279 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::unregisterMap(const Name &)
```

Комментарий исходника

```
Remove a map type from the registry.
```

<a id="sym-1868585"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 282 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::clear()
```

Комментарий исходника

```
Clear the map type registry.
```

<a id="sym-1868586"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::MapRegistry

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 285 · function

```
openvdb::OPENVDB_VERSION_NAME::math::MapRegistry::MapRegistry()
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1868587"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 301 · function

```
openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap()
```

AST · строки 301–311

```
301 Инициализирует — : mMatrix(Mat4d::identity()), mMatrixInv(Mat4d::identity()), mJacobianInv(Mat3d::identity()), mDeterminant(1), mVoxelSize(Vec3d(1,1,1)), mIsDiagonal(true), mIsIdentity(true)
310 Пустое тело функции.
```

<a id="sym-1868588"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 313 · function

```
openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap(const Mat3d & m)
```

AST · строки 313–319

```
315 Объявляет — Mat4d mat4(Mat4d::identity());
316 Вызывает mat4.setMat3(m)
317 Записывает в mMatrix значение mat4
318 Вызывает updateAcceleration()
```

<a id="sym-1868589"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 321 · function

```
openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap(const Mat4d & m)
```

AST · строки 321–328

```
321 Инициализирует — : mMatrix(m)
323 Если (!isAffine(m))
324   Вызывает OPENVDB_THROW(ArithmeticError, "Tried to initialize an affine transform from a non-affine 4x4 matrix")
327 Вызывает updateAcceleration()
```

<a id="sym-1868590"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 330 · function

```
openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap(const AffineMap & other)
```

AST · строки 330–340

```
330 Инициализирует — : MapBase(other), mMatrix(other.mMatrix), mMatrixInv(other.mMatrixInv), mJacobianInv(other.mJacobianInv), mDeterminant(other.mDeterminant), mVoxelSize(other.mVoxelSize), mIsDiagonal(other.mIsDiagonal), mIsIdentity(other.mIsIdentity)
339 Пустое тело функции.
```

<a id="sym-1868591"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 343 · function

```
openvdb::OPENVDB_VERSION_NAME::math::AffineMap::AffineMap(const AffineMap & first,const AffineMap & second)
```

AST · строки 343–347

```
343 Инициализирует — : mMatrix(first.mMatrix * second.mMatrix)
346 Вызывает updateAcceleration()
```

<a id="sym-1868592"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::~AffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 349 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::AffineMap::~AffineMap()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868593"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 352 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::create()
```

AST · строки 352–352

```
352 Возвращает MapBase::Ptr(new AffineMap())
```

<a id="sym-1868594"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 354 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::copy() const
```

AST · строки 354–354

```
354 Возвращает MapBase::Ptr(new AffineMap(*this))
```

<a id="sym-1868595"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 356 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::inverseMap() const
```

AST · строки 356–356

```
356 Возвращает MapBase::Ptr(new AffineMap(mMatrixInv))
```

<a id="sym-1868596"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 358 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isRegistered()
```

AST · строки 358–358

```
358 Возвращает MapRegistry::isRegistered(AffineMap::mapType())
```

<a id="sym-1868597"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 360 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::registerMap()
```

AST · строки 360–365

```
362 Вызывает MapRegistry::registerMap( AffineMap::mapType(), AffineMap::create)
```

<a id="sym-1868598"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 367 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::AffineMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает mapType()
```

<a id="sym-1868599"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 368 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::AffineMap::mapType()
```

Возвращает результат Name с аргументами "AffineMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает Name("AffineMap")
```

<a id="sym-1868600"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 371 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isLinear() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 371–371

```
371 Возвращает true
```

<a id="sym-1868601"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 374 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::hasUniformScale() const
```

AST · строки 374–384

```
376 Объявляет — Mat3d mat = mMatrix.getMat3();
377 Объявляет — const double det = mat.det();
378 Если (isApproxEqual(det, double(0)))
379   Возвращает false
380 Иначе
381   Обновляет mat операцией *= с (1.0 / pow(std::abs(det), 1.0/3.0))
382   Возвращает isUnitary(mat)
```

<a id="sym-1868602"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 386 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868603"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 388 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::operator ==(const AffineMap & other) const
```

AST · строки 388–394

```
391 Если (!mMatrix.eq(other.mMatrix))
391   Возвращает false
392 Если (!mMatrixInv.eq(other.mMatrixInv))
392   Возвращает false
393 Возвращает true
```

<a id="sym-1868604"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 396 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::operator !=(const AffineMap & other) const
```

AST · строки 396–396

```
396 Возвращает !(*this == other)
```

<a id="sym-1868605"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 398 · function

```
AffineMap & openvdb::OPENVDB_VERSION_NAME::math::AffineMap::operator =(const AffineMap & other)
```

Границы Ctags · строки 398–409

```
400 Записывает в mMatrix значение other.mMatrix
401 Записывает в mMatrixInv значение other.mMatrixInv
403 Записывает в mJacobianInv значение other.mJacobianInv
404 Записывает в mDeterminant значение other.mDeterminant
405 Записывает в mVoxelSize значение other.mVoxelSize
406 Записывает в mIsDiagonal значение other.mIsDiagonal
407 Записывает в mIsIdentity значение other.mIsIdentity
408 Возвращает *this
```

<a id="sym-1868606"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 411 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyMap(const Vec3d & in) const
```

AST · строки 411–411

```
411 Возвращает in * mMatrix
```

<a id="sym-1868607"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 413 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyInverseMap(const Vec3d & in) const
```

AST · строки 413–413

```
413 Возвращает in * mMatrixInv
```

<a id="sym-1868608"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 416 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает applyJacobian(in)
```

<a id="sym-1868609"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 418 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJacobian(const Vec3d & in) const
```

Возвращает результат mMatrix.transform3x3 с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает mMatrix.transform3x3(in)
```

<a id="sym-1868610"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 422 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyInverseJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–424

```
423 Возвращает applyInverseJacobian(in)
```

<a id="sym-1868611"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 427 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyInverseJacobian(const Vec3d & in) const
```

Возвращает результат mMatrixInv.transform3x3 с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–429

```
428 Возвращает mMatrixInv.transform3x3(in)
```

<a id="sym-1868612"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 433 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает applyJT(in)
```

<a id="sym-1868613"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 435 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyJT(const Vec3d & in) const
```

AST · строки 435–440

```
436 Объявляет — const double* m = mMatrix.asPointer();
437 Возвращает Vec3d( m[ 0] * in[0] + m[ 1] * in[1] + m[ 2] * in[2], m[ 4] * in[0] + m[ 5] * in[1] + m[ 6] * in[2], m[ 8] * in[0] + m[ 9] * in[1] + m[10] * in[2] )
```

<a id="sym-1868614"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 443 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает applyIJT(in)
```

<a id="sym-1868615"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 445 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJT(const Vec3d & in) const
```

AST · строки 445–445

```
445 Возвращает in * mJacobianInv
```

<a id="sym-1868616"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 447 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJC(const Mat3d & m) const
```

AST · строки 447–449

```
448 Возвращает mJacobianInv.transpose()* m * mJacobianInv
```

<a id="sym-1868617"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 450 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::applyIJC(const Mat3d & in,const Vec3d &,const Vec3d &) const
```

Возвращает результат applyIJC с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает applyIJC(in)
```

<a id="sym-1868618"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 454 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::AffineMap::determinant(const Vec3d &) const
```

Возвращает результат determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–454

```
454 Возвращает determinant()
```

<a id="sym-1868619"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 456 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::AffineMap::determinant() const
```

AST · строки 456–456

```
456 Возвращает mDeterminant
```

<a id="sym-1868620"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 461 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::voxelSize() const
```

AST · строки 461–461

```
461 Возвращает mVoxelSize
```

<a id="sym-1868621"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 462 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::voxelSize(const Vec3d &) const
```

Возвращает результат voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает voxelSize()
```

<a id="sym-1868622"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 466 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isIdentity() const
```

AST · строки 466–466

```
466 Возвращает mIsIdentity
```

<a id="sym-1868623"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isDiagonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 468 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isDiagonal() const
```

AST · строки 468–468

```
468 Возвращает mIsDiagonal
```

<a id="sym-1868624"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 470 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isScale() const
```

Возвращает результат isDiagonal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает isDiagonal()
```

<a id="sym-1868625"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isScaleTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 472 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::AffineMap::isScaleTranslate() const
```

AST · строки 472–472

```
472 Возвращает math::isDiagonal(mMatrix.getMat3())
```

<a id="sym-1868626"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 479 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreRotation(Axis axis,double radians)
```

AST · строки 479–483

```
481 Вызывает mMatrix.preRotate(axis, radians)
482 Вызывает updateAcceleration()
```

<a id="sym-1868627"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 484 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreScale(const Vec3d & v)
```

AST · строки 484–488

```
486 Вызывает mMatrix.preScale(v)
487 Вызывает updateAcceleration()
```

<a id="sym-1868628"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 489 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreTranslation(const Vec3d & v)
```

AST · строки 489–493

```
491 Вызывает mMatrix.preTranslate(v)
492 Вызывает updateAcceleration()
```

<a id="sym-1868629"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 494 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPreShear(Axis axis0,Axis axis1,double shear)
```

AST · строки 494–498

```
496 Вызывает mMatrix.preShear(axis0, axis1, shear)
497 Вызывает updateAcceleration()
```

<a id="sym-1868630"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 504 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostRotation(Axis axis,double radians)
```

AST · строки 504–508

```
506 Вызывает mMatrix.postRotate(axis, radians)
507 Вызывает updateAcceleration()
```

<a id="sym-1868631"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 509 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostScale(const Vec3d & v)
```

AST · строки 509–513

```
511 Вызывает mMatrix.postScale(v)
512 Вызывает updateAcceleration()
```

<a id="sym-1868632"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 514 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostTranslation(const Vec3d & v)
```

AST · строки 514–518

```
516 Вызывает mMatrix.postTranslate(v)
517 Вызывает updateAcceleration()
```

<a id="sym-1868633"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 519 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::accumPostShear(Axis axis0,Axis axis1,double shear)
```

AST · строки 519–523

```
521 Вызывает mMatrix.postShear(axis0, axis1, shear)
522 Вызывает updateAcceleration()
```

<a id="sym-1868634"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 528 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::read(std::istream & is)
```

AST · строки 528–528

```
528 Вызывает mMatrix.read(is)
528 Вызывает updateAcceleration()
```

<a id="sym-1868635"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 530 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::write(std::ostream & os) const
```

Передаёт управление mMatrix.write с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 530–530

```
530 Вызывает mMatrix.write(os)
```

<a id="sym-1868636"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 532 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::AffineMap::str() const
```

AST · строки 532–538

```
534 Объявляет — std::ostringstream buffer;
535 Операция — buffer << " - mat4:\n" << mMatrix.str() << std::endl
536 Операция — buffer << " - voxel dimensions: " << mVoxelSize << std::endl
537 Возвращает buffer.str()
```

<a id="sym-1868637"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::createDecomposedMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 541 · function

```
SharedPtr<FullyDecomposedMap> openvdb::OPENVDB_VERSION_NAME::math::AffineMap::createDecomposedMap()
```

Возвращает результат createFullyDecomposedMap с аргументами mMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает createFullyDecomposedMap(mMatrix)
```

<a id="sym-1868638"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 547 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getAffineMap() const
```

AST · строки 547–547

```
547 Возвращает AffineMap::Ptr(new AffineMap(*this))
```

<a id="sym-1868639"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::inverse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 550 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::inverse() const
```

AST · строки 550–550

```
550 Возвращает AffineMap::Ptr(new AffineMap(mMatrixInv))
```

<a id="sym-1868640"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 556 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preRotate(double radians,Axis axis=X_AXIS) const
```

AST · строки 556–561

```
558 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
559 Вызывает affineMap->accumPreRotation(axis, radians)
560 Возвращает simplify(affineMap)
```

<a id="sym-1868641"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 562 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preTranslate(const Vec3d & t) const
```

AST · строки 562–567

```
564 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
565 Вызывает affineMap->accumPreTranslation(t)
566 Возвращает StaticPtrCast<MapBase, AffineMap>(affineMap)
```

<a id="sym-1868642"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 568 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preScale(const Vec3d & s) const
```

AST · строки 568–573

```
570 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
571 Вызывает affineMap->accumPreScale(s)
572 Возвращает StaticPtrCast<MapBase, AffineMap>(affineMap)
```

<a id="sym-1868643"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 574 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::preShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 574–579

```
576 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
577 Вызывает affineMap->accumPreShear(axis0, axis1, shear)
578 Возвращает simplify(affineMap)
```

<a id="sym-1868644"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 586 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postRotate(double radians,Axis axis=X_AXIS) const
```

AST · строки 586–591

```
588 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
589 Вызывает affineMap->accumPostRotation(axis, radians)
590 Возвращает simplify(affineMap)
```

<a id="sym-1868645"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 592 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postTranslate(const Vec3d & t) const
```

AST · строки 592–597

```
594 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
595 Вызывает affineMap->accumPostTranslation(t)
596 Возвращает StaticPtrCast<MapBase, AffineMap>(affineMap)
```

<a id="sym-1868646"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 598 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postScale(const Vec3d & s) const
```

AST · строки 598–603

```
600 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
601 Вызывает affineMap->accumPostScale(s)
602 Возвращает StaticPtrCast<MapBase, AffineMap>(affineMap)
```

<a id="sym-1868647"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 604 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::AffineMap::postShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 604–609

```
606 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
607 Вызывает affineMap->accumPostShear(axis0, axis1, shear)
608 Возвращает simplify(affineMap)
```

<a id="sym-1868648"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getMat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 613 · function

```
Mat4d openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getMat4() const
```

AST · строки 613–613

```
613 Возвращает mMatrix
```

<a id="sym-1868649"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getConstMat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 614 · function

```
const Mat4d & openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getConstMat4() const
```

Границы Ctags · строки 614–614

```
614 Возвращает mMatrix
```

<a id="sym-1868650"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getConstJacobianInv

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 615 · function

```
const Mat3d & openvdb::OPENVDB_VERSION_NAME::math::AffineMap::getConstJacobianInv() const
```

Границы Ctags · строки 615–615

```
615 Возвращает mJacobianInv
```

<a id="sym-1868651"></a>

## openvdb::OPENVDB_VERSION_NAME::math::AffineMap::updateAcceleration

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 618 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::AffineMap::updateAcceleration()
```

AST · строки 618–634

```
619 Объявляет — Mat3d mat3 = mMatrix.getMat3();
620 Записывает в mDeterminant значение mat3.det()
622 Если (std::abs(mDeterminant) < (3.0 * math::Tolerance<double>::value()))
623   Вызывает OPENVDB_THROW(ArithmeticError, "Tried to initialize an affine transform from a nearly singular matrix")
626 Записывает в mMatrixInv значение mMatrix.inverse()
627 Записывает в mJacobianInv значение mat3.inverse().transpose()
628 Записывает в mIsDiagonal значение math::isDiagonal(mMatrix)
629 Записывает в mIsIdentity значение math::isIdentity(mMatrix)
630 Объявляет — Vec3d pos = applyMap(Vec3d(0,0,0));
631 Записывает в mVoxelSize(0) значение (applyMap(Vec3d(1,0,0)) - pos).length()
632 Записывает в mVoxelSize(1) значение (applyMap(Vec3d(0,1,0)) - pos).length()
633 Записывает в mVoxelSize(2) значение (applyMap(Vec3d(0,0,1)) - pos).length()
```

<a id="sym-1868652"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::ScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 661 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::ScaleMap()
```

AST · строки 661–663

```
661 Инициализирует — : MapBase(), mScaleValues(Vec3d(1,1,1)), mVoxelSize(Vec3d(1,1,1)), mScaleValuesInverse(Vec3d(1,1,1)), mInvScaleSqr(1,1,1), mInvTwiceScale(0.5,0.5,0.5)
663 Пустое тело функции.
```

<a id="sym-1868653"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::ScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 665 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::ScaleMap(const Vec3d & scale)
```

AST · строки 665–677

```
665 Инициализирует — : MapBase(), mScaleValues(scale), mVoxelSize(Vec3d(std::abs(scale(0)),std::abs(scale(1)), std::abs(scale(2))))
670 Объявляет — double determinant = scale[0]* scale[1] * scale[2];
671 Если (std::abs(determinant) < 3.0 * math::Tolerance<double>::value())
672   Вызывает OPENVDB_THROW(ArithmeticError, "Non-zero scale values required")
674 Записывает в mScaleValuesInverse значение 1.0 / mScaleValues
675 Записывает в mInvScaleSqr значение mScaleValuesInverse * mScaleValuesInverse
676 Записывает в mInvTwiceScale значение mScaleValuesInverse / 2
```

<a id="sym-1868654"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::ScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 679 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::ScaleMap(const ScaleMap & other)
```

AST · строки 679–687

```
679 Инициализирует — : MapBase(), mScaleValues(other.mScaleValues), mVoxelSize(other.mVoxelSize), mScaleValuesInverse(other.mScaleValuesInverse), mInvScaleSqr(other.mInvScaleSqr), mInvTwiceScale(other.mInvTwiceScale)
686 Пустое тело функции.
```

<a id="sym-1868655"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::~ScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 689 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::~ScaleMap()
```

Явное объявление · строки 689–689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868656"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 692 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::create()
```

AST · строки 692–692

```
692 Возвращает MapBase::Ptr(new ScaleMap())
```

<a id="sym-1868657"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 694 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::copy() const
```

AST · строки 694–694

```
694 Возвращает MapBase::Ptr(new ScaleMap(*this))
```

<a id="sym-1868658"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 696 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::inverseMap() const
```

AST · строки 696–698

```
697 Возвращает MapBase::Ptr(new ScaleMap(mScaleValuesInverse))
```

<a id="sym-1868659"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 700 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::isRegistered()
```

AST · строки 700–700

```
700 Возвращает MapRegistry::isRegistered(ScaleMap::mapType())
```

<a id="sym-1868660"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 702 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::registerMap()
```

AST · строки 702–707

```
704 Вызывает MapRegistry::registerMap( ScaleMap::mapType(), ScaleMap::create)
```

<a id="sym-1868661"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 709 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–709

```
709 Возвращает mapType()
```

<a id="sym-1868662"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 710 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::mapType()
```

Возвращает результат Name с аргументами "ScaleMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–710

```
710 Возвращает Name("ScaleMap")
```

<a id="sym-1868663"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 713 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::isLinear() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 713–713

```
713 Возвращает true
```

<a id="sym-1868664"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 716 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::hasUniformScale() const
```

AST · строки 716–723

```
718 Объявляет — bool value = isApproxEqual( std::abs(mScaleValues.x()), std::abs(mScaleValues.y()), double(5e-7));
720 Записывает в value значение value && isApproxEqual( std::abs(mScaleValues.x()), std::abs(mScaleValues.z()), double(5e-7))
722 Возвращает value
```

<a id="sym-1868665"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 726 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyMap(const Vec3d & in) const
```

AST · строки 726–732

```
728 Возвращает Vec3d( in.x() * mScaleValues.x(), in.y() * mScaleValues.y(), in.z() * mScaleValues.z())
```

<a id="sym-1868666"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 734 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyInverseMap(const Vec3d & in) const
```

AST · строки 734–740

```
736 Возвращает Vec3d( in.x() * mScaleValuesInverse.x(), in.y() * mScaleValuesInverse.y(), in.z() * mScaleValuesInverse.z())
```

<a id="sym-1868667"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 742 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–744

```
743 Возвращает applyJacobian(in)
```

<a id="sym-1868668"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 746 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJacobian(const Vec3d & in) const
```

Возвращает результат applyMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–746

```
746 Возвращает applyMap(in)
```

<a id="sym-1868669"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 750 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyInverseJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–752

```
751 Возвращает applyInverseJacobian(in)
```

<a id="sym-1868670"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 755 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyInverseJacobian(const Vec3d & in) const
```

Возвращает результат applyInverseMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–757

```
756 Возвращает applyInverseMap(in)
```

<a id="sym-1868671"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 761 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–761

```
761 Возвращает applyJT(in)
```

<a id="sym-1868672"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 763 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyJT(const Vec3d & in) const
```

Возвращает результат applyMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–763

```
763 Возвращает applyMap(in)
```

<a id="sym-1868673"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 767 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–769

```
768 Возвращает applyIJT(in)
```

<a id="sym-1868674"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 771 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJT(const Vec3d & in) const
```

Возвращает результат applyInverseMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–771

```
771 Возвращает applyInverseMap(in)
```

<a id="sym-1868675"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 773 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJC(const Mat3d & in) const
```

AST · строки 773–783

```
775 Объявляет — Mat3d tmp;
776 Цикл — for (int i = 0; i < 3; i++)
777   Вызывает tmp.setRow(i, in.row(i) * mScaleValuesInverse(i))
779 Цикл — for (int i = 0; i < 3; i++)
780   Вызывает tmp.setCol(i, tmp.col(i) * mScaleValuesInverse(i))
782 Возвращает tmp
```

<a id="sym-1868676"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 784 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::applyIJC(const Mat3d & in,const Vec3d &,const Vec3d &) const
```

Возвращает результат applyIJC с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–786

```
785 Возвращает applyIJC(in)
```

<a id="sym-1868677"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 788 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::determinant(const Vec3d &) const
```

Возвращает результат determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–788

```
788 Возвращает determinant()
```

<a id="sym-1868678"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 790 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::determinant() const
```

AST · строки 790–792

```
791 Возвращает mScaleValues.x() * mScaleValues.y() * mScaleValues.z()
```

<a id="sym-1868679"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 795 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getScale() const
```

Границы Ctags · строки 795–795

```
795 Возвращает mScaleValues
```

<a id="sym-1868680"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getInvScaleSqr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 798 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getInvScaleSqr() const
```

Границы Ctags · строки 798–798

```
798 Возвращает mInvScaleSqr
```

<a id="sym-1868681"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getInvTwiceScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 800 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getInvTwiceScale() const
```

Границы Ctags · строки 800–800

```
800 Возвращает mInvTwiceScale
```

<a id="sym-1868682"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getInvScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 802 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getInvScale() const
```

Границы Ctags · строки 802–802

```
802 Возвращает mScaleValuesInverse
```

<a id="sym-1868683"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 808 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::voxelSize() const
```

AST · строки 808–808

```
808 Возвращает mVoxelSize
```

<a id="sym-1868684"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 809 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::voxelSize(const Vec3d &) const
```

Возвращает результат voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–809

```
809 Возвращает voxelSize()
```

<a id="sym-1868685"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 813 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::read(std::istream & is)
```

AST · строки 813–820

```
815 Вызывает mScaleValues.read(is)
816 Вызывает mVoxelSize.read(is)
817 Вызывает mScaleValuesInverse.read(is)
818 Вызывает mInvScaleSqr.read(is)
819 Вызывает mInvTwiceScale.read(is)
```

<a id="sym-1868686"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 822 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::write(std::ostream & os) const
```

AST · строки 822–829

```
824 Вызывает mScaleValues.write(os)
825 Вызывает mVoxelSize.write(os)
826 Вызывает mScaleValuesInverse.write(os)
827 Вызывает mInvScaleSqr.write(os)
828 Вызывает mInvTwiceScale.write(os)
```

<a id="sym-1868687"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 831 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::str() const
```

AST · строки 831–837

```
833 Объявляет — std::ostringstream buffer;
834 Операция — buffer << " - scale: " << mScaleValues << std::endl
835 Операция — buffer << " - voxel dimensions: " << mVoxelSize << std::endl
836 Возвращает buffer.str()
```

<a id="sym-1868688"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 839 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–839

```
839 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868689"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 841 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::operator ==(const ScaleMap & other) const
```

AST · строки 841–846

```
844 Если (!mScaleValues.eq(other.mScaleValues))
844   Возвращает false
845 Возвращает true
```

<a id="sym-1868690"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 848 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::operator !=(const ScaleMap & other) const
```

AST · строки 848–848

```
848 Возвращает !(*this == other)
```

<a id="sym-1868691"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 851 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::getAffineMap() const
```

AST · строки 851–854

```
853 Возвращает AffineMap::Ptr(new AffineMap(math::scale<Mat4d>(mScaleValues)))
```

<a id="sym-1868692"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 861 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preRotate(double radians,Axis axis) const
```

AST · строки 861–866

```
863 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
864 Вызывает affineMap->accumPreRotation(axis, radians)
865 Возвращает simplify(affineMap)
```

<a id="sym-1868693"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 868 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preTranslate(const Vec3d &) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868814)

<a id="sym-1868694"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 869 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preScale(const Vec3d &) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868716)

<a id="sym-1868695"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 870 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 870–875

```
872 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
873 Вызывает affineMap->accumPreShear(axis0, axis1, shear)
874 Возвращает simplify(affineMap)
```

<a id="sym-1868696"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 882 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postRotate(double radians,Axis axis) const
```

AST · строки 882–887

```
884 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
885 Вызывает affineMap->accumPostRotation(axis, radians)
886 Возвращает simplify(affineMap)
```

<a id="sym-1868697"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 888 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postTranslate(const Vec3d &) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868813)

<a id="sym-1868698"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 889 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postScale(const Vec3d &) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868717)

<a id="sym-1868699"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 890 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 890–895

```
892 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
893 Вызывает affineMap->accumPostShear(axis0, axis1, shear)
894 Возвращает simplify(affineMap)
```

<a id="sym-1868700"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::UniformScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 911 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::UniformScaleMap()
```

AST · строки 911–911

```
911 Инициализирует — : ScaleMap(Vec3d(1,1,1))
911 Пустое тело функции.
```

<a id="sym-1868701"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::UniformScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 912 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::UniformScaleMap(double scale)
```

AST · строки 912–912

```
912 Инициализирует — : ScaleMap(Vec3d(scale, scale, scale))
912 Пустое тело функции.
```

<a id="sym-1868702"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::UniformScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 913 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::UniformScaleMap(const UniformScaleMap & other)
```

AST · строки 913–913

```
913 Инициализирует — : ScaleMap(other)
913 Пустое тело функции.
```

<a id="sym-1868703"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::~UniformScaleMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 914 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::~UniformScaleMap()
```

Явное объявление · строки 914–914

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868704"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 917 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::create()
```

AST · строки 917–917

```
917 Возвращает MapBase::Ptr(new UniformScaleMap())
```

<a id="sym-1868705"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 919 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::copy() const
```

AST · строки 919–919

```
919 Возвращает MapBase::Ptr(new UniformScaleMap(*this))
```

<a id="sym-1868706"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 921 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::inverseMap() const
```

AST · строки 921–925

```
923 Объявляет — const Vec3d& invScale = getInvScale();
924 Возвращает MapBase::Ptr(new UniformScaleMap( invScale[0]))
```

<a id="sym-1868707"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 927 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::isRegistered()
```

AST · строки 927–927

```
927 Возвращает MapRegistry::isRegistered(UniformScaleMap::mapType())
```

<a id="sym-1868708"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 928 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::registerMap()
```

AST · строки 928–933

```
930 Вызывает MapRegistry::registerMap( UniformScaleMap::mapType(), UniformScaleMap::create)
```

<a id="sym-1868709"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 935 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–935

```
935 Возвращает mapType()
```

<a id="sym-1868710"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 936 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::mapType()
```

Возвращает результат Name с аргументами "UniformScaleMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–936

```
936 Возвращает Name("UniformScaleMap")
```

<a id="sym-1868711"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 938 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–938

```
938 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868712"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 940 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::operator ==(const UniformScaleMap & other) const
```

AST · строки 940–940

```
940 Возвращает ScaleMap::operator==(other)
```

<a id="sym-1868713"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 941 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::operator !=(const UniformScaleMap & other) const
```

AST · строки 941–941

```
941 Возвращает !(*this == other)
```

<a id="sym-1868714"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 945 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::preTranslate(const Vec3d &) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868833)

Комментарий исходника

```
@brief Return a MapBase::Ptr to a UniformScaleTraslateMap that is the result of
pre-translation on this map
```

<a id="sym-1868715"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 949 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::postTranslate(const Vec3d &) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868832)

Комментарий исходника

```
@brief Return a MapBase::Ptr to a UniformScaleTraslateMap that is the result of
post-translation on this map
```

<a id="sym-1868716"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 958 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preScale(const Vec3d & v) const
```

AST · строки 958–966

```
960 Объявляет — const Vec3d new_scale(v * mScaleValues);
961 Если (isApproxEqual(new_scale[0],new_scale[1]) && isApproxEqual(new_scale[0],new_scale[2]))
962   Возвращает MapBase::Ptr(new UniformScaleMap(new_scale[0]))
963 Иначе
964   Возвращает MapBase::Ptr(new ScaleMap(new_scale))
```

<a id="sym-1868717"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 970 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postScale(const Vec3d & v) const
```

Возвращает результат preScale с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–973

```
972 Возвращает preScale(v)
```

<a id="sym-1868718"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::TranslationMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 984 · function

```
openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::TranslationMap()
```

AST · строки 984–984

```
984 Инициализирует — : MapBase(), mTranslation(Vec3d(0,0,0))
984 Пустое тело функции.
```

<a id="sym-1868719"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::TranslationMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 985 · function

```
openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::TranslationMap(const Vec3d & t)
```

AST · строки 985–985

```
985 Инициализирует — : MapBase(), mTranslation(t)
985 Пустое тело функции.
```

<a id="sym-1868720"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::TranslationMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 986 · function

```
openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::TranslationMap(const TranslationMap & other)
```

AST · строки 986–986

```
986 Инициализирует — : MapBase(), mTranslation(other.mTranslation)
986 Пустое тело функции.
```

<a id="sym-1868721"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::~TranslationMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 988 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::~TranslationMap()
```

Явное объявление · строки 988–988

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868722"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 991 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::create()
```

AST · строки 991–991

```
991 Возвращает MapBase::Ptr(new TranslationMap())
```

<a id="sym-1868723"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 993 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::copy() const
```

AST · строки 993–993

```
993 Возвращает MapBase::Ptr(new TranslationMap(*this))
```

<a id="sym-1868724"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 995 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::inverseMap() const
```

AST · строки 995–997

```
996 Возвращает MapBase::Ptr(new TranslationMap(-mTranslation))
```

<a id="sym-1868725"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 999 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::isRegistered()
```

AST · строки 999–999

```
999 Возвращает MapRegistry::isRegistered(TranslationMap::mapType())
```

<a id="sym-1868726"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1001 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::registerMap()
```

AST · строки 1001–1006

```
1003 Вызывает MapRegistry::registerMap( TranslationMap::mapType(), TranslationMap::create)
```

<a id="sym-1868727"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1008 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1008

```
1008 Возвращает mapType()
```

<a id="sym-1868728"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1009 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::mapType()
```

Возвращает результат Name с аргументами "TranslationMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1009–1009

```
1009 Возвращает Name("TranslationMap")
```

<a id="sym-1868729"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1012 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::isLinear() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1012–1012

```
1012 Возвращает true
```

<a id="sym-1868730"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1015 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::hasUniformScale() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1015–1015

```
1015 Возвращает true
```

<a id="sym-1868731"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1018 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyMap(const Vec3d & in) const
```

AST · строки 1018–1018

```
1018 Возвращает in + mTranslation
```

<a id="sym-1868732"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1020 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyInverseMap(const Vec3d & in) const
```

AST · строки 1020–1020

```
1020 Возвращает in - mTranslation
```

<a id="sym-1868733"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1022 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1022

```
1022 Возвращает applyJacobian(in)
```

<a id="sym-1868734"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1024 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJacobian(const Vec3d & in) const
```

AST · строки 1024–1024

```
1024 Возвращает in
```

<a id="sym-1868735"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1028 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyInverseJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1030

```
1029 Возвращает applyInverseJacobian(in)
```

<a id="sym-1868736"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1033 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyInverseJacobian(const Vec3d & in) const
```

AST · строки 1033–1033

```
1033 Возвращает in
```

<a id="sym-1868737"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1038 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1038

```
1038 Возвращает applyJT(in)
```

<a id="sym-1868738"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1040 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyJT(const Vec3d & in) const
```

AST · строки 1040–1040

```
1040 Возвращает in
```

<a id="sym-1868739"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1044 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1044

```
1044 Возвращает applyIJT(in)
```

<a id="sym-1868740"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1047 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJT(const Vec3d & in) const
```

AST · строки 1047–1047

```
1047 Возвращает in
```

<a id="sym-1868741"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1049 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJC(const Mat3d & mat) const
```

AST · строки 1049–1049

```
1049 Возвращает mat
```

<a id="sym-1868742"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1050 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::applyIJC(const Mat3d & mat,const Vec3d &,const Vec3d &) const
```

Возвращает результат applyIJC с аргументами mat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1050–1052

```
1051 Возвращает applyIJC(mat)
```

<a id="sym-1868743"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1055 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::determinant(const Vec3d &) const
```

Возвращает результат determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает determinant()
```

<a id="sym-1868744"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1057 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::determinant() const
```

AST · строки 1057–1057

```
1057 Возвращает 1.0
```

<a id="sym-1868745"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1060 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::voxelSize() const
```

Возвращает результат Vec3d с аргументами 1,1,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1060

```
1060 Возвращает Vec3d(1,1,1)
```

<a id="sym-1868746"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1062 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::voxelSize(const Vec3d &) const
```

Возвращает результат voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1062

```
1062 Возвращает voxelSize()
```

<a id="sym-1868747"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::getTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1065 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::getTranslation() const
```

Границы Ctags · строки 1065–1065

```
1065 Возвращает mTranslation
```

<a id="sym-1868748"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1068 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::read(std::istream & is)
```

Передаёт управление mTranslation.read с аргументами is. Сам вызов записан как отдельная инструкция.

AST · строки 1068–1068

```
1068 Вызывает mTranslation.read(is)
```

<a id="sym-1868749"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1070 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::write(std::ostream & os) const
```

Передаёт управление mTranslation.write с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1070

```
1070 Вызывает mTranslation.write(os)
```

<a id="sym-1868750"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1072 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::str() const
```

AST · строки 1072–1077

```
1074 Объявляет — std::ostringstream buffer;
1075 Операция — buffer << " - translation: " << mTranslation << std::endl
1076 Возвращает buffer.str()
```

<a id="sym-1868751"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1079 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1079

```
1079 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868752"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1081 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::operator ==(const TranslationMap & other) const
```

Возвращает результат mTranslation.eq с аргументами other.mTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1085

```
1084 Возвращает mTranslation.eq(other.mTranslation)
```

<a id="sym-1868753"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1087 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::operator !=(const TranslationMap & other) const
```

AST · строки 1087–1087

```
1087 Возвращает !(*this == other)
```

<a id="sym-1868754"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1090 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::getAffineMap() const
```

AST · строки 1090–1097

```
1092 Объявляет — Mat4d matrix(Mat4d::identity());
1093 Вызывает matrix.setTranslation(mTranslation)
1095 Объявляет — AffineMap::Ptr affineMap(new AffineMap(matrix));
1096 Возвращает affineMap
```

<a id="sym-1868755"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1102 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preRotate(double radians,Axis axis) const
```

AST · строки 1102–1108

```
1104 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1105 Вызывает affineMap->accumPreRotation(axis, radians)
1106 Возвращает simplify(affineMap)
```

<a id="sym-1868756"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1109 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preTranslate(const Vec3d & t) const
```

AST · строки 1109–1112

```
1111 Возвращает MapBase::Ptr(new TranslationMap(t + mTranslation))
```

<a id="sym-1868757"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1114 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preScale(const Vec3d & v) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868834)

<a id="sym-1868758"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1116 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 1116–1121

```
1118 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1119 Вызывает affineMap->accumPreShear(axis0, axis1, shear)
1120 Возвращает simplify(affineMap)
```

<a id="sym-1868759"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1127 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postRotate(double radians,Axis axis) const
```

AST · строки 1127–1133

```
1129 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1130 Вызывает affineMap->accumPostRotation(axis, radians)
1131 Возвращает simplify(affineMap)
```

<a id="sym-1868760"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1134 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postTranslate(const Vec3d & t) const
```

AST · строки 1134–1137

```
1136 Возвращает MapBase::Ptr(new TranslationMap(t + mTranslation))
```

<a id="sym-1868761"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1139 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postScale(const Vec3d & v) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868835)

<a id="sym-1868762"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1141 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 1141–1146

```
1143 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1144 Вызывает affineMap->accumPostShear(axis0, axis1, shear)
1145 Возвращает simplify(affineMap)
```

<a id="sym-1868763"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1168 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap()
```

AST · строки 1168–1177

```
1168 Инициализирует — : MapBase(), mTranslation(Vec3d(0,0,0)), mScaleValues(Vec3d(1,1,1)), mVoxelSize(Vec3d(1,1,1)), mScaleValuesInverse(Vec3d(1,1,1)), mInvScaleSqr(1,1,1), mInvTwiceScale(0.5,0.5,0.5)
1176 Пустое тело функции.
```

<a id="sym-1868764"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1179 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap(const Vec3d & scale,const Vec3d & translate)
```

AST · строки 1179–1192

```
1179 Инициализирует — : MapBase(), mTranslation(translate), mScaleValues(scale), mVoxelSize(std::abs(scale(0)), std::abs(scale(1)), std::abs(scale(2)))
1185 Объявляет — const double determinant = scale[0]* scale[1] * scale[2];
1186 Если (std::abs(determinant) < 3.0 * math::Tolerance<double>::value())
1187   Вызывает OPENVDB_THROW(ArithmeticError, "Non-zero scale values required")
1189 Записывает в mScaleValuesInverse значение 1.0 / mScaleValues
1190 Записывает в mInvScaleSqr значение mScaleValuesInverse * mScaleValuesInverse
1191 Записывает в mInvTwiceScale значение mScaleValuesInverse / 2
```

<a id="sym-1868765"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1194 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap(const ScaleMap & scale,const TranslationMap & translate)
```

AST · строки 1194–1205

```
1194 Инициализирует — : MapBase(), mTranslation(translate.getTranslation()), mScaleValues(scale.getScale()), mVoxelSize(std::abs(mScaleValues(0)), std::abs(mScaleValues(1)), std::abs(mScaleValues(2))), mScaleValuesInverse(1.0 / scale.getScale())
1203 Записывает в mInvScaleSqr значение mScaleValuesInverse * mScaleValuesInverse
1204 Записывает в mInvTwiceScale значение mScaleValuesInverse / 2
```

<a id="sym-1868766"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1207 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::ScaleTranslateMap(const ScaleTranslateMap & other)
```

AST · строки 1207–1215

```
1207 Инициализирует — : MapBase(), mTranslation(other.mTranslation), mScaleValues(other.mScaleValues), mVoxelSize(other.mVoxelSize), mScaleValuesInverse(other.mScaleValuesInverse), mInvScaleSqr(other.mInvScaleSqr), mInvTwiceScale(other.mInvTwiceScale)
1215 Пустое тело функции.
```

<a id="sym-1868767"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::~ScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1217 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::~ScaleTranslateMap()
```

Явное объявление · строки 1217–1217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868768"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1220 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::create()
```

AST · строки 1220–1220

```
1220 Возвращает MapBase::Ptr(new ScaleTranslateMap())
```

<a id="sym-1868769"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1222 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::copy() const
```

AST · строки 1222–1222

```
1222 Возвращает MapBase::Ptr(new ScaleTranslateMap(*this))
```

<a id="sym-1868770"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1224 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::inverseMap() const
```

AST · строки 1224–1228

```
1226 Возвращает MapBase::Ptr(new ScaleTranslateMap( mScaleValuesInverse, -mScaleValuesInverse * mTranslation))
```

<a id="sym-1868771"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1230 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::isRegistered()
```

AST · строки 1230–1230

```
1230 Возвращает MapRegistry::isRegistered(ScaleTranslateMap::mapType())
```

<a id="sym-1868772"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1232 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::registerMap()
```

AST · строки 1232–1237

```
1234 Вызывает MapRegistry::registerMap( ScaleTranslateMap::mapType(), ScaleTranslateMap::create)
```

<a id="sym-1868773"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1239 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1239

```
1239 Возвращает mapType()
```

<a id="sym-1868774"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1240 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::mapType()
```

Возвращает результат Name с аргументами "ScaleTranslateMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1240

```
1240 Возвращает Name("ScaleTranslateMap")
```

<a id="sym-1868775"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1243 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::isLinear() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1243–1243

```
1243 Возвращает true
```

<a id="sym-1868776"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1247 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::hasUniformScale() const
```

AST · строки 1247–1254

```
1249 Объявляет — bool value = isApproxEqual( std::abs(mScaleValues.x()), std::abs(mScaleValues.y()), double(5e-7));
1251 Записывает в value значение value && isApproxEqual( std::abs(mScaleValues.x()), std::abs(mScaleValues.z()), double(5e-7))
1253 Возвращает value
```

<a id="sym-1868777"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1257 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyMap(const Vec3d & in) const
```

AST · строки 1257–1263

```
1259 Возвращает Vec3d( in.x() * mScaleValues.x() + mTranslation.x(), in.y() * mScaleValues.y() + mTranslation.y(), in.z() * mScaleValues.z() + mTranslation.z())
```

<a id="sym-1868778"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1265 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyInverseMap(const Vec3d & in) const
```

AST · строки 1265–1271

```
1267 Возвращает Vec3d( (in.x() - mTranslation.x() ) * mScaleValuesInverse.x(), (in.y() - mTranslation.y() ) * mScaleValuesInverse.y(), (in.z() - mTranslation.z() ) * mScaleValuesInverse.z())
```

<a id="sym-1868779"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1274 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1274–1276

```
1275 Возвращает applyJacobian(in)
```

<a id="sym-1868780"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1278 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJacobian(const Vec3d & in) const
```

AST · строки 1278–1278

```
1278 Возвращает in * mScaleValues
```

<a id="sym-1868781"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1282 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyInverseJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1282–1284

```
1283 Возвращает applyInverseJacobian(in)
```

<a id="sym-1868782"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1287 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyInverseJacobian(const Vec3d & in) const
```

AST · строки 1287–1289

```
1288 Возвращает in * mScaleValuesInverse
```

<a id="sym-1868783"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1293 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1293–1293

```
1293 Возвращает applyJT(in)
```

<a id="sym-1868784"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1295 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyJT(const Vec3d & in) const
```

Возвращает результат applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1295–1295

```
1295 Возвращает applyJacobian(in)
```

<a id="sym-1868785"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1299 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1301

```
1300 Возвращает applyIJT(in)
```

<a id="sym-1868786"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1303 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJT(const Vec3d & in) const
```

AST · строки 1303–1309

```
1305 Возвращает Vec3d( in.x() * mScaleValuesInverse.x(), in.y() * mScaleValuesInverse.y(), in.z() * mScaleValuesInverse.z())
```

<a id="sym-1868787"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1311 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJC(const Mat3d & in) const
```

AST · строки 1311–1321

```
1313 Объявляет — Mat3d tmp;
1314 Цикл — for (int i=0; i<3; i++)
1315   Вызывает tmp.setRow(i, in.row(i)*mScaleValuesInverse(i))
1317 Цикл — for (int i=0; i<3; i++)
1318   Вызывает tmp.setCol(i, tmp.col(i)*mScaleValuesInverse(i))
1320 Возвращает tmp
```

<a id="sym-1868788"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1322 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::applyIJC(const Mat3d & in,const Vec3d &,const Vec3d &) const
```

Возвращает результат applyIJC с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1322–1324

```
1323 Возвращает applyIJC(in)
```

<a id="sym-1868789"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1327 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::determinant(const Vec3d &) const
```

Возвращает результат determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1327

```
1327 Возвращает determinant()
```

<a id="sym-1868790"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1329 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::determinant() const
```

AST · строки 1329–1331

```
1330 Возвращает mScaleValues.x() * mScaleValues.y() * mScaleValues.z()
```

<a id="sym-1868791"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1333 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::voxelSize() const
```

AST · строки 1333–1333

```
1333 Возвращает mVoxelSize
```

<a id="sym-1868792"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1335 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::voxelSize(const Vec3d &) const
```

Возвращает результат voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает voxelSize()
```

<a id="sym-1868793"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1338 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getScale() const
```

Границы Ctags · строки 1338–1338

```
1338 Возвращает mScaleValues
```

<a id="sym-1868794"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1340 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getTranslation() const
```

Границы Ctags · строки 1340–1340

```
1340 Возвращает mTranslation
```

<a id="sym-1868795"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getInvScaleSqr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1343 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getInvScaleSqr() const
```

Границы Ctags · строки 1343–1343

```
1343 Возвращает mInvScaleSqr
```

<a id="sym-1868796"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getInvTwiceScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1345 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getInvTwiceScale() const
```

Границы Ctags · строки 1345–1345

```
1345 Возвращает mInvTwiceScale
```

<a id="sym-1868797"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getInvScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1347 · function

```
const Vec3d & openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getInvScale() const
```

Границы Ctags · строки 1347–1347

```
1347 Возвращает mScaleValuesInverse
```

<a id="sym-1868798"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1350 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::read(std::istream & is)
```

AST · строки 1350–1358

```
1352 Вызывает mTranslation.read(is)
1353 Вызывает mScaleValues.read(is)
1354 Вызывает mVoxelSize.read(is)
1355 Вызывает mScaleValuesInverse.read(is)
1356 Вызывает mInvScaleSqr.read(is)
1357 Вызывает mInvTwiceScale.read(is)
```

<a id="sym-1868799"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1360 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::write(std::ostream & os) const
```

AST · строки 1360–1368

```
1362 Вызывает mTranslation.write(os)
1363 Вызывает mScaleValues.write(os)
1364 Вызывает mVoxelSize.write(os)
1365 Вызывает mScaleValuesInverse.write(os)
1366 Вызывает mInvScaleSqr.write(os)
1367 Вызывает mInvTwiceScale.write(os)
```

<a id="sym-1868800"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1370 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::str() const
```

AST · строки 1370–1377

```
1372 Объявляет — std::ostringstream buffer;
1373 Операция — buffer << " - translation: " << mTranslation << std::endl
1374 Операция — buffer << " - scale: " << mScaleValues << std::endl
1375 Операция — buffer << " - voxel dimensions: " << mVoxelSize << std::endl
1376 Возвращает buffer.str()
```

<a id="sym-1868801"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1379 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1379–1379

```
1379 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868802"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1381 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::operator ==(const ScaleTranslateMap & other) const
```

AST · строки 1381–1387

```
1384 Если (!mScaleValues.eq(other.mScaleValues))
1384   Возвращает false
1385 Если (!mTranslation.eq(other.mTranslation))
1385   Возвращает false
1386 Возвращает true
```

<a id="sym-1868803"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1389 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::operator !=(const ScaleTranslateMap & other) const
```

AST · строки 1389–1389

```
1389 Возвращает !(*this == other)
```

<a id="sym-1868804"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1392 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::getAffineMap() const
```

AST · строки 1392–1397

```
1394 Объявляет — AffineMap::Ptr affineMap(new AffineMap(math::scale<Mat4d>(mScaleValues)));
1395 Вызывает affineMap->accumPostTranslation(mTranslation)
1396 Возвращает affineMap
```

<a id="sym-1868805"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1402 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preRotate(double radians,Axis axis) const
```

AST · строки 1402–1407

```
1404 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1405 Вызывает affineMap->accumPreRotation(axis, radians)
1406 Возвращает simplify(affineMap)
```

<a id="sym-1868806"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1408 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preTranslate(const Vec3d & t) const
```

AST · строки 1408–1415

```
1410 Объявляет — const Vec3d& s = mScaleValues;
1411 Объявляет — const Vec3d scaled_trans( t.x() * s.x(), t.y() * s.y(), t.z() * s.z() );
1414 Возвращает MapBase::Ptr( new ScaleTranslateMap(mScaleValues, mTranslation + scaled_trans))
```

<a id="sym-1868807"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1417 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preScale(const Vec3d & v) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868836)

<a id="sym-1868808"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1419 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 1419–1424

```
1421 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1422 Вызывает affineMap->accumPreShear(axis0, axis1, shear)
1423 Возвращает simplify(affineMap)
```

<a id="sym-1868809"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1430 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postRotate(double radians,Axis axis) const
```

AST · строки 1430–1435

```
1432 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1433 Вызывает affineMap->accumPostRotation(axis, radians)
1434 Возвращает simplify(affineMap)
```

<a id="sym-1868810"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1436 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postTranslate(const Vec3d & t) const
```

AST · строки 1436–1439

```
1438 Возвращает MapBase::Ptr( new ScaleTranslateMap(mScaleValues, mTranslation + t))
```

<a id="sym-1868811"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1441 · prototype

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postScale(const Vec3d & v) const
```

[Разбор связанной реализации](symbols-1869.md#sym-1868837)

<a id="sym-1868812"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1443 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 1443–1448

```
1445 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1446 Вызывает affineMap->accumPostShear(axis0, axis1, shear)
1447 Возвращает simplify(affineMap)
```

<a id="sym-1868813"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1458 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::postTranslate(const Vec3d & t) const
```

AST · строки 1458–1461

```
1460 Возвращает MapBase::Ptr(new ScaleTranslateMap(mScaleValues, t))
```

<a id="sym-1868814"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1465 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleMap::preTranslate(const Vec3d & t) const
```

AST · строки 1465–1473

```
1468 Объявляет — const Vec3d& s = mScaleValues;
1469 Объявляет — const Vec3d scaled_trans( t.x() * s.x(), t.y() * s.y(), t.z() * s.z() );
1472 Возвращает MapBase::Ptr(new ScaleTranslateMap(mScaleValues, scaled_trans))
```

<a id="sym-1868815"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1484 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap()
```

AST · строки 1484–1484

```
1484 Инициализирует — :ScaleTranslateMap(Vec3d(1,1,1), Vec3d(0,0,0))
1484 Пустое тело функции.
```

<a id="sym-1868816"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1485 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap(double scale,const Vec3d & translate)
```

AST · строки 1485–1486

```
1485 Инициализирует — : ScaleTranslateMap(Vec3d(scale,scale,scale), translate)
1486 Пустое тело функции.
```

<a id="sym-1868817"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1487 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap(const UniformScaleMap & scale,const TranslationMap & translate)
```

AST · строки 1487–1488

```
1487 Инициализирует — : ScaleTranslateMap(scale.getScale(), translate.getTranslation())
1488 Пустое тело функции.
```

<a id="sym-1868818"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1490 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::UniformScaleTranslateMap(const UniformScaleTranslateMap & other)
```

AST · строки 1490–1490

```
1490 Инициализирует — :ScaleTranslateMap(other)
1490 Пустое тело функции.
```

<a id="sym-1868819"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::~UniformScaleTranslateMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1491 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::~UniformScaleTranslateMap()
```

Явное объявление · строки 1491–1491

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868820"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1494 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::create()
```

AST · строки 1494–1494

```
1494 Возвращает MapBase::Ptr(new UniformScaleTranslateMap())
```

<a id="sym-1868821"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1496 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::copy() const
```

AST · строки 1496–1496

```
1496 Возвращает MapBase::Ptr(new UniformScaleTranslateMap(*this))
```

<a id="sym-1868822"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1498 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::inverseMap() const
```

AST · строки 1498–1503

```
1500 Объявляет — const Vec3d& scaleInv = getInvScale();
1501 Объявляет — const Vec3d& trans = getTranslation();
1502 Возвращает MapBase::Ptr(new UniformScaleTranslateMap(scaleInv[0], -scaleInv[0] * trans))
```

<a id="sym-1868823"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1505 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::isRegistered()
```

AST · строки 1505–1508

```
1507 Возвращает MapRegistry::isRegistered(UniformScaleTranslateMap::mapType())
```

<a id="sym-1868824"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1510 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::registerMap()
```

AST · строки 1510–1514

```
1512 Вызывает MapRegistry::registerMap( UniformScaleTranslateMap::mapType(), UniformScaleTranslateMap::create)
```

<a id="sym-1868825"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1516 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1516–1516

```
1516 Возвращает mapType()
```

<a id="sym-1868826"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1517 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::mapType()
```

Возвращает результат Name с аргументами "UniformScaleTranslateMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1517

```
1517 Возвращает Name("UniformScaleTranslateMap")
```

<a id="sym-1868827"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1519 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1519–1519

```
1519 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868828"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1521 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::operator ==(const UniformScaleTranslateMap & other) const
```

AST · строки 1521–1524

```
1523 Возвращает ScaleTranslateMap::operator==(other)
```

<a id="sym-1868829"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1525 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::operator !=(const UniformScaleTranslateMap & other) const
```

AST · строки 1525–1525

```
1525 Возвращает !(*this == other)
```

<a id="sym-1868830"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1529 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::preTranslate(const Vec3d & t) const
```

AST · строки 1529–1534

```
1531 Объявляет — const double scale = this->getScale().x();
1532 Объявляет — const Vec3d new_trans = this->getTranslation() + scale * t;
1533 Возвращает MapBase::Ptr( new UniformScaleTranslateMap(scale, new_trans))
```

<a id="sym-1868831"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1538 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleTranslateMap::postTranslate(const Vec3d & t) const
```

AST · строки 1538–1542

```
1540 Объявляет — const double scale = this->getScale().x();
1541 Возвращает MapBase::Ptr( new UniformScaleTranslateMap(scale, this->getTranslation() + t))
```

<a id="sym-1868832"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1547 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::postTranslate(const Vec3d & t) const
```

AST · строки 1547–1551

```
1549 Объявляет — const double scale = this->getScale().x();
1550 Возвращает MapBase::Ptr(new UniformScaleTranslateMap(scale, t))
```

<a id="sym-1868833"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1555 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UniformScaleMap::preTranslate(const Vec3d & t) const
```

AST · строки 1555–1559

```
1557 Объявляет — const double scale = this->getScale().x();
1558 Возвращает MapBase::Ptr(new UniformScaleTranslateMap(scale, scale*t))
```

<a id="sym-1868834"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1563 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::preScale(const Vec3d & v) const
```

AST · строки 1563–1570

```
1565 Если (isApproxEqual(v[0],v[1]) && isApproxEqual(v[0],v[2]))
1566   Возвращает MapBase::Ptr(new UniformScaleTranslateMap(v[0], mTranslation))
1567 Иначе
1568   Возвращает MapBase::Ptr(new ScaleTranslateMap(v, mTranslation))
```

<a id="sym-1868835"></a>

## openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1574 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::TranslationMap::postScale(const Vec3d & v) const
```

AST · строки 1574–1584

```
1576 Если (isApproxEqual(v[0],v[1]) && isApproxEqual(v[0],v[2]))
1577   Возвращает MapBase::Ptr(new UniformScaleTranslateMap(v[0], v[0]*mTranslation))
1578 Иначе
1579   Объявляет — const Vec3d trans(mTranslation.x()*v.x(), mTranslation.y()*v.y(), mTranslation.z()*v.z());
1582   Возвращает MapBase::Ptr(new ScaleTranslateMap(v, trans))
```

<a id="sym-1868836"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1588 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::preScale(const Vec3d & v) const
```

AST · строки 1588–1596

```
1590 Объявляет — const Vec3d new_scale( v * mScaleValues );
1591 Если (isApproxEqual(new_scale[0],new_scale[1]) && isApproxEqual(new_scale[0],new_scale[2]))
1592   Возвращает MapBase::Ptr( new UniformScaleTranslateMap(new_scale[0], mTranslation))
1593 Иначе
1594   Возвращает MapBase::Ptr( new ScaleTranslateMap(new_scale, mTranslation))
```

<a id="sym-1868837"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1600 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::ScaleTranslateMap::postScale(const Vec3d & v) const
```

AST · строки 1600–1612

```
1602 Объявляет — const Vec3d new_scale( v * mScaleValues );
1603 Объявляет — const Vec3d new_trans( mTranslation.x()*v.x(), mTranslation.y()*v.y(), mTranslation.z()*v.z() );
1607 Если (isApproxEqual(new_scale[0],new_scale[1]) && isApproxEqual(new_scale[0],new_scale[2]))
1608   Возвращает MapBase::Ptr( new UniformScaleTranslateMap(new_scale[0], new_trans))
1609 Иначе
1610   Возвращает MapBase::Ptr( new ScaleTranslateMap(new_scale, new_trans))
```

<a id="sym-1868838"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1627 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap()
```

AST · строки 1627–1629

```
1627 Инициализирует — : mAffineMap(Mat4d::identity())
1628 Пустое тело функции.
```

<a id="sym-1868839"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1631 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap(const Vec3d & axis,double radians)
```

AST · строки 1631–1636

```
1633 Объявляет — Mat3d matrix;
1634 Вызывает matrix.setToRotation(axis, radians)
1635 Записывает в mAffineMap значение AffineMap(matrix)
```

<a id="sym-1868840"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1638 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap(Axis axis,double radians)
```

AST · строки 1638–1643

```
1640 Объявляет — Mat4d matrix;
1641 Вызывает matrix.setToRotation(axis, radians)
1642 Записывает в mAffineMap значение AffineMap(matrix)
```

<a id="sym-1868841"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1645 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap(const Mat3d & m)
```

AST · строки 1645–1655

```
1648 Если (!isUnitary(m))
1649   Вызывает OPENVDB_THROW(ArithmeticError, "Matrix initializing unitary map was not unitary")
1652 Объявляет — Mat4d matrix(Mat4d::identity());
1653 Вызывает matrix.setMat3(m)
1654 Записывает в mAffineMap значение AffineMap(matrix)
```

<a id="sym-1868842"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1657 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap(const Mat4d & m)
```

AST · строки 1657–1680

```
1659 Если (!isInvertible(m))
1660   Вызывает OPENVDB_THROW(ArithmeticError, "4x4 Matrix initializing unitary map was not unitary: not invertible")
1664 Если (!isAffine(m))
1665   Вызывает OPENVDB_THROW(ArithmeticError, "4x4 Matrix initializing unitary map was not unitary: not affine")
1669 Если (hasTranslation(m))
1670   Вызывает OPENVDB_THROW(ArithmeticError, "4x4 Matrix initializing unitary map was not unitary: had translation")
1674 Если (!isUnitary(m.getMat3()))
1675   Вызывает OPENVDB_THROW(ArithmeticError, "4x4 Matrix initializing unitary map was not unitary")
1679 Записывает в mAffineMap значение AffineMap(m)
```

<a id="sym-1868843"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1682 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap(const UnitaryMap & other)
```

AST · строки 1682–1686

```
1682 Инициализирует — : MapBase(other), mAffineMap(other.mAffineMap)
1685 Пустое тело функции.
```

<a id="sym-1868844"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1688 · function

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::UnitaryMap(const UnitaryMap & first,const UnitaryMap & second)
```

AST · строки 1688–1691

```
1688 Инициализирует — : mAffineMap(*(first.getAffineMap()), *(second.getAffineMap()))
1690 Пустое тело функции.
```

<a id="sym-1868845"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::~UnitaryMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1693 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::~UnitaryMap()
```

Явное объявление · строки 1693–1693

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868846"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1696 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::create()
```

AST · строки 1696–1696

```
1696 Возвращает MapBase::Ptr(new UnitaryMap())
```

<a id="sym-1868847"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1698 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::copy() const
```

AST · строки 1698–1698

```
1698 Возвращает MapBase::Ptr(new UnitaryMap(*this))
```

<a id="sym-1868848"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1700 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::inverseMap() const
```

AST · строки 1700–1703

```
1702 Возвращает MapBase::Ptr(new UnitaryMap(mAffineMap.getMat4().inverse()))
```

<a id="sym-1868849"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1705 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::isRegistered()
```

AST · строки 1705–1705

```
1705 Возвращает MapRegistry::isRegistered(UnitaryMap::mapType())
```

<a id="sym-1868850"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1707 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::registerMap()
```

AST · строки 1707–1712

```
1709 Вызывает MapRegistry::registerMap( UnitaryMap::mapType(), UnitaryMap::create)
```

<a id="sym-1868851"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1715 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1715–1715

```
1715 Возвращает mapType()
```

<a id="sym-1868852"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1717 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::mapType()
```

Возвращает результат Name с аргументами "UnitaryMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1717–1717

```
1717 Возвращает Name("UnitaryMap")
```

<a id="sym-1868853"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1720 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::isLinear() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1720–1720

```
1720 Возвращает true
```

<a id="sym-1868854"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1723 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::hasUniformScale() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1723–1723

```
1723 Возвращает true
```

<a id="sym-1868855"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1725 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1725–1725

```
1725 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868856"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1727 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::operator ==(const UnitaryMap & other) const
```

AST · строки 1727–1732

```
1730 Если (mAffineMap!=other.mAffineMap)
1730   Возвращает false
1731 Возвращает true
```

<a id="sym-1868857"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1734 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::operator !=(const UnitaryMap & other) const
```

AST · строки 1734–1734

```
1734 Возвращает !(*this == other)
```

<a id="sym-1868858"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1736 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyMap(const Vec3d & in) const
```

Возвращает результат mAffineMap.applyMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1736–1736

```
1736 Возвращает mAffineMap.applyMap(in)
```

<a id="sym-1868859"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1738 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyInverseMap(const Vec3d & in) const
```

Возвращает результат mAffineMap.applyInverseMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1738–1738

```
1738 Возвращает mAffineMap.applyInverseMap(in)
```

<a id="sym-1868860"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1740 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1740–1740

```
1740 Возвращает applyJacobian(in)
```

<a id="sym-1868861"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1742 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJacobian(const Vec3d & in) const
```

Возвращает результат mAffineMap.applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1742–1742

```
1742 Возвращает mAffineMap.applyJacobian(in)
```

<a id="sym-1868862"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1746 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyInverseJacobian(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1748

```
1747 Возвращает applyInverseJacobian(in)
```

<a id="sym-1868863"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1751 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyInverseJacobian(const Vec3d & in) const
```

Возвращает результат mAffineMap.applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1751–1753

```
1752 Возвращает mAffineMap.applyInverseJacobian(in)
```

<a id="sym-1868864"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1757 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1757–1757

```
1757 Возвращает applyJT(in)
```

<a id="sym-1868865"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1759 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyJT(const Vec3d & in) const
```

Возвращает результат applyInverseMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1759–1761

```
1760 Возвращает applyInverseMap(in)
```

<a id="sym-1868866"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1766 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJT(const Vec3d & in,const Vec3d &) const
```

Возвращает результат applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1766–1766

```
1766 Возвращает applyIJT(in)
```

<a id="sym-1868867"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1768 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJT(const Vec3d & in) const
```

Возвращает результат mAffineMap.applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1768

```
1768 Возвращает mAffineMap.applyIJT(in)
```

<a id="sym-1868868"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1770 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJC(const Mat3d & in) const
```

Возвращает результат mAffineMap.applyIJC с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1770–1770

```
1770 Возвращает mAffineMap.applyIJC(in)
```

<a id="sym-1868869"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1771 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::applyIJC(const Mat3d & in,const Vec3d &,const Vec3d &) const
```

Возвращает результат applyIJC с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1771–1773

```
1772 Возвращает applyIJC(in)
```

<a id="sym-1868870"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1776 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::determinant(const Vec3d &) const
```

Возвращает результат determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1776–1776

```
1776 Возвращает determinant()
```

<a id="sym-1868871"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1778 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::determinant() const
```

Возвращает результат mAffineMap.determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1778–1778

```
1778 Возвращает mAffineMap.determinant()
```

<a id="sym-1868872"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1784 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::voxelSize() const
```

Возвращает результат mAffineMap.voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1784–1784

```
1784 Возвращает mAffineMap.voxelSize()
```

<a id="sym-1868873"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1785 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::voxelSize(const Vec3d &) const
```

Возвращает результат voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1785–1785

```
1785 Возвращает voxelSize()
```

<a id="sym-1868874"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1789 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::read(std::istream & is)
```

Передаёт управление mAffineMap.read с аргументами is. Сам вызов записан как отдельная инструкция.

AST · строки 1789–1792

```
1791 Вызывает mAffineMap.read(is)
```

<a id="sym-1868875"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1795 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::write(std::ostream & os) const
```

Передаёт управление mAffineMap.write с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 1795–1798

```
1797 Вызывает mAffineMap.write(os)
```

<a id="sym-1868876"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1800 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::str() const
```

AST · строки 1800–1805

```
1802 Объявляет — std::ostringstream buffer;
1803 Операция — buffer << mAffineMap.str()
1804 Возвращает buffer.str()
```

<a id="sym-1868877"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1807 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::getAffineMap() const
```

AST · строки 1807–1809

```
1808 Возвращает AffineMap::Ptr(new AffineMap(mAffineMap))
```

<a id="sym-1868878"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1813 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preRotate(double radians,Axis axis) const
```

AST · строки 1813–1818

```
1815 Объявляет — UnitaryMap first(axis, radians);
1816 Объявляет — UnitaryMap::Ptr unitaryMap(new UnitaryMap(first, *this));
1817 Возвращает StaticPtrCast<MapBase, UnitaryMap>(unitaryMap)
```

<a id="sym-1868879"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1821 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preTranslate(const Vec3d & t) const
```

AST · строки 1821–1826

```
1823 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1824 Вызывает affineMap->accumPreTranslation(t)
1825 Возвращает simplify(affineMap)
```

<a id="sym-1868880"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1829 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preScale(const Vec3d & v) const
```

AST · строки 1829–1834

```
1831 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1832 Вызывает affineMap->accumPreScale(v)
1833 Возвращает simplify(affineMap)
```

<a id="sym-1868881"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1837 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::preShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 1837–1842

```
1839 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1840 Вызывает affineMap->accumPreShear(axis0, axis1, shear)
1841 Возвращает simplify(affineMap)
```

<a id="sym-1868882"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1846 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postRotate(double radians,Axis axis) const
```

AST · строки 1846–1851

```
1848 Объявляет — UnitaryMap second(axis, radians);
1849 Объявляет — UnitaryMap::Ptr unitaryMap(new UnitaryMap(*this, second));
1850 Возвращает StaticPtrCast<MapBase, UnitaryMap>(unitaryMap)
```

<a id="sym-1868883"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1854 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postTranslate(const Vec3d & t) const
```

AST · строки 1854–1859

```
1856 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1857 Вызывает affineMap->accumPostTranslation(t)
1858 Возвращает simplify(affineMap)
```

<a id="sym-1868884"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1862 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postScale(const Vec3d & v) const
```

AST · строки 1862–1867

```
1864 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1865 Вызывает affineMap->accumPostScale(v)
1866 Возвращает simplify(affineMap)
```

<a id="sym-1868885"></a>

## openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1870 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::UnitaryMap::postShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 1870–1875

```
1872 Объявляет — AffineMap::Ptr affineMap = getAffineMap();
1873 Вызывает affineMap->accumPostShear(axis0, axis1, shear)
1874 Возвращает simplify(affineMap)
```

<a id="sym-1868886"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1897 · function

```
openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap()
```

AST · строки 1897–1904

```
1897 Инициализирует — : MapBase(), mBBox(Vec3d(0), Vec3d(1)), mTaper(1), mDepth(1)
1903 Вызывает init()
```

<a id="sym-1868887"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1909 · function

```
openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap(const BBoxd & bb,double taper,double depth)
```

AST · строки 1909–1913

```
1909 Инициализирует — : MapBase(),mBBox(bb), mTaper(taper), mDepth(depth)
1912 Вызывает init()
```

<a id="sym-1868888"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1920 · function

```
openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap(const BBoxd & bb,double taper,double depth,const MapBase::Ptr & secondMap)
```

AST · строки 1920–1930

```
1921 Инициализирует — : mBBox(bb), mTaper(taper), mDepth(depth)
1924 Если (!secondMap->isLinear() )
1925   Вызывает OPENVDB_THROW(ArithmeticError, "The second map in the Frustum transfrom must be linear")
1928 Записывает в mSecondMap значение *( secondMap->getAffineMap() )
1929 Вызывает init()
```

<a id="sym-1868889"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1932 · function

```
openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap(const NonlinearFrustumMap & other)
```

AST · строки 1932–1941

```
1932 Инициализирует — : MapBase(), mBBox(other.mBBox), mTaper(other.mTaper), mDepth(other.mDepth), mSecondMap(other.mSecondMap), mHasSimpleAffine(other.mHasSimpleAffine)
1940 Вызывает init()
```

<a id="sym-1868890"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 1958 · function

```
openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::NonlinearFrustumMap(const Vec3d & position,const Vec3d & direction,const Vec3d & up,double aspect,double z_near,double depth,Coord::ValueType x_count,Coord::ValueType z_count)
```

AST · строки 1958–2014

```
1968 Если (!(depth > 0))
1969   Вызывает OPENVDB_THROW(ArithmeticError, "The frustum depth must be non-zero and positive")
1972 Если (!(up.length() > 0))
1973   Вызывает OPENVDB_THROW(ArithmeticError, "The frustum height must be non-zero and positive")
1976 Если (!(aspect > 0))
1977   Вызывает OPENVDB_THROW(ArithmeticError, "The frustum aspect ratio  must be non-zero and positive")
1980 Если (!(isApproxEqual(up.dot(direction), 0.)))
1981   Вызывает OPENVDB_THROW(ArithmeticError, "The frustum up orientation must be perpendicular to into-frustum direction")
1985 Объявляет — double near_plane_height = 2 * up.length();
1986 Объявляет — double near_plane_width = aspect * near_plane_height;
1988 Объявляет — Coord::ValueType y_count = static_cast<int>(Round(x_count / aspect));
1990 Записывает в mBBox значение BBoxd(Vec3d(0,0,0), Vec3d(x_count, y_count, z_count))
1991 Записывает в mDepth значение depth / near_plane_width
1992 Объявляет — double gamma = near_plane_width / z_near;
1993 Записывает в mTaper значение 1./(mDepth*gamma + 1.)
1995 Объявляет — Vec3d direction_unit = direction;
1996 Вызывает direction_unit.normalize()
1998 Объявляет — Mat4d r1(Mat4d::identity());
1999 Вызывает r1.setToRotation(/*from*/Vec3d(0,0,1), /*to */direction_unit)
2000 Объявляет — Mat4d r2(Mat4d::identity());
2001 Объявляет — Vec3d temp = r1.inverse().transform(up);
2002 Вызывает r2.setToRotation(/*from*/Vec3d(0,1,0), /*to*/temp )
2003 Объявляет — Mat4d scale = math::scale<Mat4d>( Vec3d(near_plane_width, near_plane_width, near_plane_width));
2008 Объявляет — Mat4d mat = scale * r2 * r1;
2009 Вызывает mat.setTranslation(position + z_near*direction_unit)
2011 Записывает в mSecondMap значение AffineMap(mat)
2013 Вызывает init()
```

<a id="sym-1868891"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::~NonlinearFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2016 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::~NonlinearFrustumMap()
```

Явное объявление · строки 2016–2016

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868892"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2019 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::create()
```

AST · строки 2019–2019

```
2019 Возвращает MapBase::Ptr(new NonlinearFrustumMap())
```

<a id="sym-1868893"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2021 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::copy() const
```

AST · строки 2021–2021

```
2021 Возвращает MapBase::Ptr(new NonlinearFrustumMap(*this))
```

<a id="sym-1868894"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::inverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2026 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::inverseMap() const
```

AST · строки 2026–2030

```
2028 Вызывает OPENVDB_THROW(NotImplementedError, "inverseMap() is not implemented for NonlinearFrustumMap")
```

<a id="sym-1868895"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2031 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isRegistered()
```

AST · строки 2031–2031

```
2031 Возвращает MapRegistry::isRegistered(NonlinearFrustumMap::mapType())
```

<a id="sym-1868896"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::registerMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2033 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::registerMap()
```

AST · строки 2033–2038

```
2035 Вызывает MapRegistry::registerMap( NonlinearFrustumMap::mapType(), NonlinearFrustumMap::create)
```

<a id="sym-1868897"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2040 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2040–2040

```
2040 Возвращает mapType()
```

<a id="sym-1868898"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2042 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::mapType()
```

Возвращает результат Name с аргументами "NonlinearFrustumMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2042–2042

```
2042 Возвращает Name("NonlinearFrustumMap")
```

<a id="sym-1868899"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2045 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isLinear() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2045–2045

```
2045 Возвращает false
```

<a id="sym-1868900"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2048 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::hasUniformScale() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2048–2048

```
2048 Возвращает false
```

<a id="sym-1868901"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2051 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isIdentity() const
```

AST · строки 2051–2068

```
2054 Если (!isApproxEqual(mTaper, double(1)) )
2054   Возвращает false
2058 Объявляет — const Vec3d e1(1,0,0);
2059 Если (!applyMap(e1).eq(e1))
2059   Возвращает false
2061 Объявляет — const Vec3d e2(0,1,0);
2062 Если (!applyMap(e2).eq(e2))
2062   Возвращает false
2064 Объявляет — const Vec3d e3(0,0,1);
2065 Если (!applyMap(e3).eq(e3))
2065   Возвращает false
2067 Возвращает true
```

<a id="sym-1868902"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2070 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isEqual(const MapBase & other) const
```

Возвращает результат isEqualBase с аргументами *this, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2070–2070

```
2070 Возвращает isEqualBase(*this, other)
```

<a id="sym-1868903"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2072 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::operator ==(const NonlinearFrustumMap & other) const
```

AST · строки 2072–2092

```
2074 Если (mBBox!=other.mBBox)
2074   Возвращает false
2075 Если (!isApproxEqual(mTaper, other.mTaper))
2075   Возвращает false
2076 Если (!isApproxEqual(mDepth, other.mDepth))
2076   Возвращает false
2080 Объявляет — Vec3d e(0,0,0);
2081 Если (!mSecondMap.applyMap(e).eq(other.mSecondMap.applyMap(e)))
2081   Возвращает false
2083 Записывает в e(0) значение 1
2084 Если (!mSecondMap.applyMap(e).eq(other.mSecondMap.applyMap(e)))
2084   Возвращает false
2085 Записывает в e(0) значение 0
2086 Записывает в e(1) значение 1
2087 Если (!mSecondMap.applyMap(e).eq(other.mSecondMap.applyMap(e)))
2087   Возвращает false
2088 Записывает в e(1) значение 0
2089 Записывает в e(2) значение 1
2090 Если (!mSecondMap.applyMap(e).eq(other.mSecondMap.applyMap(e)))
2090   Возвращает false
2091 Возвращает true
```

<a id="sym-1868904"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2094 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::operator !=(const NonlinearFrustumMap & other) const
```

AST · строки 2094–2094

```
2094 Возвращает !(*this == other)
```

<a id="sym-1868905"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2097 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyMap(const Vec3d & in) const
```

AST · строки 2097–2100

```
2099 Возвращает mSecondMap.applyMap(applyFrustumMap(in))
```

<a id="sym-1868906"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2103 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyInverseMap(const Vec3d & in) const
```

AST · строки 2103–2106

```
2105 Возвращает applyFrustumInverseMap(mSecondMap.applyInverseMap(in))
```

<a id="sym-1868907"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2108 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJacobian(const Vec3d & in) const
```

Возвращает результат mSecondMap.applyJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2108–2108

```
2108 Возвращает mSecondMap.applyJacobian(in)
```

<a id="sym-1868908"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2110 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJacobian(const Vec3d & in,const Vec3d & isloc) const
```

AST · строки 2110–2130

```
2114 Объявляет — Vec3d centered(isloc);
2115 Записывает в centered значение centered - mBBox.min()
2116 Обновляет centered.x() операцией -= с mXo
2117 Обновляет centered.y() операцией -= с mYo
2120 Объявляет — const double zprime = centered.z()*mDepthOnLz;
2122 Объявляет — const double scale = (mGamma * zprime + 1.) / mLx;
2123 Объявляет — const double scale2 = mGamma * mDepthOnLz / mLx;
2125 Объявляет — const Vec3d tmp(scale * in.x() + scale2 * centered.x()* in.z(), scale * in.y() + scale2 * centered.y()* in.z(), mDepthOnLz * in.z());
2129 Возвращает mSecondMap.applyJacobian(tmp)
```

<a id="sym-1868909"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2135 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyInverseJacobian(const Vec3d & in) const
```

Возвращает результат mSecondMap.applyInverseJacobian с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2135–2137

```
2136 Возвращает mSecondMap.applyInverseJacobian(in)
```

<a id="sym-1868910"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyInverseJacobian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2139 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyInverseJacobian(const Vec3d & in,const Vec3d & isloc) const
```

AST · строки 2139–2162

```
2143 Объявляет — Vec3d centered(isloc);
2144 Записывает в centered значение centered - mBBox.min()
2145 Обновляет centered.x() операцией -= с mXo
2146 Обновляет centered.y() операцией -= с mYo
2149 Объявляет — const double zprime = centered.z()*mDepthOnLz;
2151 Объявляет — const double scale = (mGamma * zprime + 1.) / mLx;
2152 Объявляет — const double scale2 = mGamma * mDepthOnLz / mLx;
2155 Объявляет — Vec3d out = mSecondMap.applyInverseJacobian(in);
2157 Записывает в out.x() значение (out.x() - scale2 * centered.x() * out.z() / mDepthOnLz) / scale
2158 Записывает в out.y() значение (out.y() - scale2 * centered.y() * out.z() / mDepthOnLz) / scale
2159 Записывает в out.z() значение out.z() / mDepthOnLz
2161 Возвращает out
```

<a id="sym-1868911"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2166 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJT(const Vec3d & in,const Vec3d & isloc) const
```

AST · строки 2166–2186

```
2167 Объявляет — const Vec3d tmp = mSecondMap.applyJT(in);
2170 Объявляет — Vec3d centered(isloc);
2171 Записывает в centered значение centered - mBBox.min()
2172 Обновляет centered.x() операцией -= с mXo
2173 Обновляет centered.y() операцией -= с mYo
2176 Объявляет — const double zprime = centered.z()*mDepthOnLz;
2178 Объявляет — const double scale = (mGamma * zprime + 1.) / mLx;
2179 Объявляет — const double scale2 = mGamma * mDepthOnLz / mLx;
2181 Возвращает Vec3d(scale * tmp.x(), scale * tmp.y(), scale2 * centered.x()* tmp.x() + scale2 * centered.y()* tmp.y() + mDepthOnLz * tmp.z())
```

<a id="sym-1868912"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2188 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyJT(const Vec3d & in) const
```

Возвращает результат mSecondMap.applyJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2188–2190

```
2189 Возвращает mSecondMap.applyJT(in)
```

<a id="sym-1868913"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2193 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJT(const Vec3d & in) const
```

Возвращает результат mSecondMap.applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2193–2193

```
2193 Возвращает mSecondMap.applyIJT(in)
```

<a id="sym-1868914"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2203 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJT(const Vec3d & d1_is,const Vec3d & ijk) const
```

AST · строки 2203–2236

```
2205 Объявляет — const Vec3d loc = applyFrustumMap(ijk);
2206 Объявляет — const double s = mGamma * loc.z() + 1.;
2209 Если (isApproxEqual(s, 0.))
2210   Вызывает OPENVDB_THROW(ArithmeticError, "Tried to evaluate the frustum transform" " at the singular focal point (e.g. camera)")
2214 Объявляет — const double sinv = 1.0/s;
2215 Объявляет — const double pt0 = mLx * sinv;
2216 Объявляет — const double pt1 = mGamma * pt0;
2217 Объявляет — const double pt2 = pt1 * sinv;
2219 Объявляет — const Mat3d& jacinv = mSecondMap.getConstJacobianInv();
2222 Объявляет — Mat3d gradE(Mat3d::zero());
2223 Цикл — for (int j = 0; j < 3; ++j )
2224   Записывает в gradE(0,j) значение pt0 * jacinv(0,j) - pt2 * loc.x()*jacinv(2,j)
2225   Записывает в gradE(1,j) значение pt0 * jacinv(1,j) - pt2 * loc.y()*jacinv(2,j)
2226   Записывает в gradE(2,j) значение (1./mDepthOnLz) * jacinv(2,j)
2229 Объявляет — Vec3d result;
2230 Цикл — for (int i = 0; i < 3; ++i)
2231   Записывает в result(i) значение d1_is(0) * gradE(0,i) + d1_is(1) * gradE(1,i) + d1_is(2) * gradE(2,i)
2234 Возвращает result
```

<a id="sym-1868915"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2239 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJC(const Mat3d & in) const
```

Возвращает результат mSecondMap.applyIJC с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2239–2239

```
2239 Возвращает mSecondMap.applyIJC(in)
```

<a id="sym-1868916"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2244 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyIJC(const Mat3d & d2_is,const Vec3d & d1_is,const Vec3d & ijk) const
```

AST · строки 2244–2311

```
2246 Объявляет — const Vec3d loc = applyFrustumMap(ijk);
2248 Объявляет — const double s = mGamma * loc.z() + 1.;
2251 Если (isApproxEqual(s, 0.))
2252   Вызывает OPENVDB_THROW(ArithmeticError, "Tried to evaluate the frustum transform" " at the singular focal point (e.g. camera)")
2257 Объявляет — const double sinv = 1.0/s;
2258 Объявляет — const double pt0 = mLx * sinv;
2259 Объявляет — const double pt1 = mGamma * pt0;
2260 Объявляет — const double pt2 = pt1 * sinv;
2261 Объявляет — const double pt3 = pt2 * sinv;
2263 Объявляет — const Mat3d& jacinv = mSecondMap.getConstJacobianInv();
2267 Объявляет — Mat3d matE0(Mat3d::zero());
2268 Объявляет — Mat3d matE1(Mat3d::zero());
2269 Цикл — for(int j = 0; j < 3; j++)
2270   Цикл — for (int k = 0; k < 3; k++)
2272     Объявляет — const double pt4 = 2. * jacinv(2,j) * jacinv(2,k) * pt3;
2274     Записывает в matE0(j,k) значение -(jacinv(0,j) * jacinv(2,k) + jacinv(2,j) * jacinv(0,k)) * pt2 + pt4 * loc.x()
2277     Записывает в matE1(j,k) значение -(jacinv(1,j) * jacinv(2,k) + jacinv(2,j) * jacinv(1,k)) * pt2 + pt4 * loc.y()
2283 Объявляет — Mat3d gradE(Mat3d::zero());
2284 Цикл — for (int j = 0; j < 3; ++j )
2285   Записывает в gradE(0,j) значение pt0 * jacinv(0,j) - pt2 * loc.x()*jacinv(2,j)
2286   Записывает в gradE(1,j) значение pt0 * jacinv(1,j) - pt2 * loc.y()*jacinv(2,j)
2287   Записывает в gradE(2,j) значение (1./mDepthOnLz) * jacinv(2,j)
2290 Объявляет — Mat3d result(Mat3d::zero());
2293 Цикл — for (int m = 0; m < 3; ++m )
2294   Цикл — for ( int n = 0; n < 3; ++n)
2295     Цикл — for (int i = 0; i < 3; ++i )
2296       Цикл — for (int j = 0; j < 3; ++j)
2297         Обновляет result(m, n) операцией += с gradE(j, m) * gradE(i, n) * d2_is(i, j)
2303 Цикл — for (int m = 0; m < 3; ++m )
2304   Цикл — for ( int n = 0; n < 3; ++n)
2305     Обновляет result(m, n) операцией += с matE0(m, n) * d1_is(0) + matE1(m, n) * d1_is(1)
2310 Возвращает result
```

<a id="sym-1868917"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2314 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::determinant() const
```

Возвращает результат mSecondMap.determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2314–2314

```
2314 Возвращает mSecondMap.determinant()
```

<a id="sym-1868918"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2318 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::determinant(const Vec3d & loc) const
```

AST · строки 2318–2323

```
2320 Объявляет — double s = mGamma * loc.z() + 1.0;
2321 Объявляет — double frustum_determinant = s * s * mDepthOnLzLxLx;
2322 Возвращает mSecondMap.determinant() * frustum_determinant
```

<a id="sym-1868919"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2326 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::voxelSize() const
```

AST · строки 2326–2334

```
2328 Объявляет — const Vec3d loc( 0.5*(mBBox.min().x() + mBBox.max().x()), 0.5*(mBBox.min().y() + mBBox.max().y()), mBBox.min().z());
2332 Возвращает voxelSize(loc)
```

<a id="sym-1868920"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2340 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::voxelSize(const Vec3d & loc) const
```

AST · строки 2340–2347

```
2342 Объявляет — Vec3d out, pos = applyMap(loc);
2343 Записывает в out(0) значение (applyMap(loc + Vec3d(1,0,0)) - pos).length()
2344 Записывает в out(1) значение (applyMap(loc + Vec3d(0,1,0)) - pos).length()
2345 Записывает в out(2) значение (applyMap(loc + Vec3d(0,0,1)) - pos).length()
2346 Возвращает out
```

<a id="sym-1868921"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2349 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getAffineMap() const
```

Возвращает результат mSecondMap.getAffineMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2349–2349

```
2349 Возвращает mSecondMap.getAffineMap()
```

<a id="sym-1868922"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::setTaper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2352 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::setTaper(double t)
```

AST · строки 2352–2352

```
2352 Записывает в mTaper значение t
2352 Вызывает init()
```

<a id="sym-1868923"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getTaper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2354 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getTaper() const
```

AST · строки 2354–2354

```
2354 Возвращает mTaper
```

<a id="sym-1868924"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::setDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2356 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::setDepth(double d)
```

AST · строки 2356–2356

```
2356 Записывает в mDepth значение d
2356 Вызывает init()
```

<a id="sym-1868925"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getDepth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2358 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getDepth() const
```

AST · строки 2358–2358

```
2358 Возвращает mDepth
```

<a id="sym-1868926"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getGamma

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2360 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getGamma() const
```

AST · строки 2360–2360

```
2360 Возвращает mGamma
```

<a id="sym-1868927"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2363 · function

```
const BBoxd & openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::getBBox() const
```

Границы Ctags · строки 2363–2363

```
2363 Возвращает mBBox
```

<a id="sym-1868928"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::secondMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2366 · function

```
const AffineMap & openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::secondMap() const
```

Границы Ctags · строки 2366–2366

```
2366 Возвращает mSecondMap
```

<a id="sym-1868929"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2369 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::isValid() const
```

AST · строки 2369–2369

```
2369 Возвращает !mBBox.empty()
```

<a id="sym-1868930"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::hasSimpleAffine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2372 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::hasSimpleAffine() const
```

AST · строки 2372–2372

```
2372 Возвращает mHasSimpleAffine
```

<a id="sym-1868931"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2375 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::read(std::istream & is)
```

AST · строки 2375–2397

```
2377 Вызывает io::checkFormatVersion(is)
2379 Вызывает mBBox.read(is)
2381 Вызывает is.read(reinterpret_cast<char*>(&mTaper), sizeof(double))
2382 Вызывает is.read(reinterpret_cast<char*>(&mDepth), sizeof(double))
2385 Объявляет — Name type = readString(is);
2388 Если (!MapRegistry::isRegistered(type))
2389   Вызывает OPENVDB_THROW(KeyError, "Map " << type << " is not registered")
2393 Объявляет — MapBase::Ptr proxy = math::MapRegistry::createMap(type);
2394 Вызывает proxy->read(is)
2395 Записывает в mSecondMap значение *(proxy->getAffineMap())
2396 Вызывает init()
```

<a id="sym-1868932"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2400 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::write(std::ostream & os) const
```

AST · строки 2400–2408

```
2402 Вызывает mBBox.write(os)
2403 Вызывает os.write(reinterpret_cast<const char*>(&mTaper), sizeof(double))
2404 Вызывает os.write(reinterpret_cast<const char*>(&mDepth), sizeof(double))
2406 Вызывает writeString(os, mSecondMap.type())
2407 Вызывает mSecondMap.write(os)
```

<a id="sym-1868933"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2411 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::str() const
```

AST · строки 2411–2419

```
2413 Объявляет — std::ostringstream buffer;
2414 Операция — buffer << " - taper: " << mTaper << std::endl
2415 Операция — buffer << " - depth: " << mDepth << std::endl
2416 Операция — buffer << " SecondMap: "<< mSecondMap.type() << std::endl
2417 Операция — buffer << mSecondMap.str() << std::endl
2418 Возвращает buffer.str()
```

<a id="sym-1868934"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2423 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preRotate(double radians,Axis axis=X_AXIS) const
```

AST · строки 2423–2427

```
2425 Возвращает MapBase::Ptr( new NonlinearFrustumMap(mBBox, mTaper, mDepth, mSecondMap.preRotate(radians, axis)))
```

<a id="sym-1868935"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2430 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preTranslate(const Vec3d & t) const
```

AST · строки 2430–2434

```
2432 Возвращает MapBase::Ptr( new NonlinearFrustumMap(mBBox, mTaper, mDepth, mSecondMap.preTranslate(t)))
```

<a id="sym-1868936"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2437 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preScale(const Vec3d & s) const
```

AST · строки 2437–2441

```
2439 Возвращает MapBase::Ptr( new NonlinearFrustumMap(mBBox, mTaper, mDepth, mSecondMap.preScale(s)))
```

<a id="sym-1868937"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2444 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::preShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 2444–2448

```
2446 Возвращает MapBase::Ptr(new NonlinearFrustumMap( mBBox, mTaper, mDepth, mSecondMap.preShear(shear, axis0, axis1)))
```

<a id="sym-1868938"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2452 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postRotate(double radians,Axis axis=X_AXIS) const
```

AST · строки 2452–2456

```
2454 Возвращает MapBase::Ptr( new NonlinearFrustumMap(mBBox, mTaper, mDepth, mSecondMap.postRotate(radians, axis)))
```

<a id="sym-1868939"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2459 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postTranslate(const Vec3d & t) const
```

AST · строки 2459–2463

```
2461 Возвращает MapBase::Ptr( new NonlinearFrustumMap(mBBox, mTaper, mDepth, mSecondMap.postTranslate(t)))
```

<a id="sym-1868940"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2466 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postScale(const Vec3d & s) const
```

AST · строки 2466–2470

```
2468 Возвращает MapBase::Ptr( new NonlinearFrustumMap(mBBox, mTaper, mDepth, mSecondMap.postScale(s)))
```

<a id="sym-1868941"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2473 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::postShear(double shear,Axis axis0,Axis axis1) const
```

AST · строки 2473–2477

```
2475 Возвращает MapBase::Ptr(new NonlinearFrustumMap( mBBox, mTaper, mDepth, mSecondMap.postShear(shear, axis0, axis1)))
```

<a id="sym-1868942"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2480 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::init()
```

AST · строки 2480–2519

```
2483 Записывает в mLx значение mBBox.extents().x()
2484 Записывает в mLy значение mBBox.extents().y()
2485 Записывает в mLz значение mBBox.extents().z()
2487 Если (isApproxEqual(mLx,0.) || isApproxEqual(mLy,0.) || isApproxEqual(mLz,0.) )
2488   Вызывает OPENVDB_THROW(ArithmeticError, "The index space bounding box" " must have at least two index points in each direction.")
2492 Записывает в mXo значение 0.5* mLx
2493 Записывает в mYo значение 0.5* mLy
2496 Записывает в mGamma значение (1./mTaper - 1) / mDepth
2498 Записывает в mDepthOnLz значение mDepth/mLz
2499 Записывает в mDepthOnLzLxLx значение mDepthOnLz/(mLx * mLx)
2502 Записывает в mHasSimpleAffine значение true
2503 Объявляет — Vec3d tmp = mSecondMap.voxelSize();
2506 Если (!isApproxEqual(tmp(0), tmp(1)))
2506   Записывает в mHasSimpleAffine значение false
2506   Завершает вызов без значения
2507 Если (!isApproxEqual(tmp(0), tmp(2)))
2507   Записывает в mHasSimpleAffine значение false
2507   Завершает вызов без значения
2509 Объявляет — Vec3d trans = mSecondMap.applyMap(Vec3d(0,0,0));
2511 Объявляет — Vec3d tmp1 = mSecondMap.applyMap(Vec3d(1,0,0)) - trans;
2512 Объявляет — Vec3d tmp2 = mSecondMap.applyMap(Vec3d(0,1,0)) - trans;
2513 Объявляет — Vec3d tmp3 = mSecondMap.applyMap(Vec3d(0,0,1)) - trans;
2516 Если (!isApproxEqual(tmp1.dot(tmp2), 0., 1.e-7))
2516   Записывает в mHasSimpleAffine значение false
2516   Завершает вызов без значения
2517 Если (!isApproxEqual(tmp2.dot(tmp3), 0., 1.e-7))
2517   Записывает в mHasSimpleAffine значение false
2517   Завершает вызов без значения
2518 Если (!isApproxEqual(tmp3.dot(tmp1), 0., 1.e-7))
2518   Записывает в mHasSimpleAffine значение false
2518   Завершает вызов без значения
```

<a id="sym-1868943"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyFrustumMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2521 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyFrustumMap(const Vec3d & in) const
```

AST · строки 2521–2541

```
2526 Объявляет — Vec3d out(in);
2527 Записывает в out значение out - mBBox.min()
2528 Обновляет out.x() операцией -= с mXo
2529 Обновляет out.y() операцией -= с mYo
2532 Обновляет out.z() операцией *= с mDepthOnLz
2534 Объявляет — double scale = (mGamma * out.z() + 1.)/ mLx;
2537 Обновляет out.x() операцией *= с scale
2538 Обновляет out.y() операцией *= с scale
2540 Возвращает out
```

<a id="sym-1868944"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyFrustumInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2543 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::NonlinearFrustumMap::applyFrustumInverseMap(const Vec3d & in) const
```

AST · строки 2543–2559

```
2546 Объявляет — Vec3d out(in);
2547 Объявляет — double invScale = mLx / (mGamma * out.z() + 1.);
2548 Обновляет out.x() операцией *= с invScale
2549 Обновляет out.y() операцией *= с invScale
2551 Обновляет out.x() операцией += с mXo
2552 Обновляет out.y() операцией += с mYo
2554 Обновляет out.z() операцией /= с mDepthOnLz
2557 Записывает в out значение out + mBBox.min()
2558 Возвращает out
```

<a id="sym-1868945"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::CompoundMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2596 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::CompoundMap()
```

Передаёт управление updateAffineMatrix без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2596–2596

```
2596 Вызывает updateAffineMatrix()
```

<a id="sym-1868946"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::CompoundMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2598 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::CompoundMap(const FirstMapType & f,const SecondMapType & s)
```

AST · строки 2598–2601

```
2598 Инициализирует — : mFirstMap(f), mSecondMap(s)
2600 Вызывает updateAffineMatrix()
```

<a id="sym-1868947"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::CompoundMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2603 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::CompoundMap(const MyType & other)
```

AST · строки 2603–2607

```
2603 Инициализирует — : mFirstMap(other.mFirstMap), mSecondMap(other.mSecondMap), mAffineMap(other.mAffineMap)
2607 Пустое тело функции.
```

<a id="sym-1868948"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2609 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::type() const
```

Возвращает результат mapType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2609–2609

```
2609 Возвращает mapType()
```

<a id="sym-1868949"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2610 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::mapType()
```

AST · строки 2610–2613

```
2612 Возвращает (FirstMapType::mapType() + Name(":") + SecondMapType::mapType())
```

<a id="sym-1868950"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2615 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::operator ==(const MyType & other) const
```

AST · строки 2615–2621

```
2617 Если (mFirstMap != other.mFirstMap)
2617   Возвращает false
2618 Если (mSecondMap != other.mSecondMap)
2618   Возвращает false
2619 Если (mAffineMap != other.mAffineMap)
2619   Возвращает false
2620 Возвращает true
```

<a id="sym-1868951"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2623 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::operator !=(const MyType & other) const
```

AST · строки 2623–2623

```
2623 Возвращает !(*this == other)
```

<a id="sym-1868952"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2625 · function

```
MyType & openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::operator =(const MyType & other)
```

Границы Ctags · строки 2625–2631

```
2627 Записывает в mFirstMap значение other.mFirstMap
2628 Записывает в mSecondMap значение other.mSecondMap
2629 Записывает в mAffineMap значение other.mAffineMap
2630 Возвращает *this
```

<a id="sym-1868953"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::isIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2633 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::isIdentity() const
```

AST · строки 2633–2640

```
2635 Если (is_linear<MyType>::value)
2636   Возвращает mAffineMap.isIdentity()
2637 Иначе
2638   Возвращает mFirstMap.isIdentity()&&mSecondMap.isIdentity()
```

<a id="sym-1868954"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::isDiagonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2642 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::isDiagonal() const
```

AST · строки 2642–2648

```
2643 Если (is_linear<MyType>::value)
2644   Возвращает mAffineMap.isDiagonal()
2645 Иначе
2646   Возвращает mFirstMap.isDiagonal()&&mSecondMap.isDiagonal()
```

<a id="sym-1868955"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::getAffineMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2650 · function

```
AffineMap::Ptr openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::getAffineMap() const
```

AST · строки 2650–2659

```
2652 Если (is_linear<MyType>::value)
2653   Объявляет — AffineMap::Ptr affine(new AffineMap(mAffineMap));
2654   Возвращает affine
2655 Иначе
2656   Вызывает OPENVDB_THROW(ArithmeticError, "Constant affine matrix representation not possible for this nonlinear map")
```

<a id="sym-1868956"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::firstMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2662 · function

```
const FirstMapType & openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::firstMap() const
```

Границы Ctags · строки 2662–2662

```
2662 Возвращает mFirstMap
```

<a id="sym-1868957"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::secondMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2663 · function

```
const SecondMapType & openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::secondMap() const
```

Границы Ctags · строки 2663–2663

```
2663 Возвращает mSecondMap
```

<a id="sym-1868958"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::setFirstMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2665 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::setFirstMap(const FirstMapType & first)
```

AST · строки 2665–2665

```
2665 Записывает в mFirstMap значение first
2665 Вызывает updateAffineMatrix()
```

<a id="sym-1868959"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::setSecondMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2666 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::setSecondMap(const SecondMapType & second)
```

AST · строки 2666–2666

```
2666 Записывает в mSecondMap значение second
2666 Вызывает updateAffineMatrix()
```

<a id="sym-1868960"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2668 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::read(std::istream & is)
```

AST · строки 2668–2673

```
2670 Вызывает mAffineMap.read(is)
2671 Вызывает mFirstMap.read(is)
2672 Вызывает mSecondMap.read(is)
```

<a id="sym-1868961"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2674 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::write(std::ostream & os) const
```

AST · строки 2674–2679

```
2676 Вызывает mAffineMap.write(os)
2677 Вызывает mFirstMap.write(os)
2678 Вызывает mSecondMap.write(os)
```

<a id="sym-1868962"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::updateAffineMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Maps.h, строка 2682 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CompoundMap::updateAffineMatrix()
```

AST · строки 2682–2690

```
2684 Если (is_linear<MyType>::value)
2686   Объявляет — AffineMap::Ptr first = mFirstMap.getAffineMap();
2687   Объявляет — AffineMap::Ptr second= mSecondMap.getAffineMap();
2688   Записывает в mAffineMap значение AffineMap(*first, *second)
```

<a id="sym-1868963"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::Mat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 36 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Mat::Mat()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1868964"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::numRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 39 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Mat::numRows()
```

AST · строки 39–39

```
39 Возвращает SIZE
```

<a id="sym-1868965"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::numColumns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 40 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Mat::numColumns()
```

AST · строки 40–40

```
40 Возвращает SIZE
```

<a id="sym-1868966"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::numElements

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 41 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Mat::numElements()
```

AST · строки 41–41

```
41 Возвращает SIZE*SIZE
```

<a id="sym-1868967"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 53 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::Mat::str(unsigned indentation=0) const
```

AST · строки 53–89

```
55 Объявляет — std::string ret;
56 Объявляет — std::string indent;
59 Вызывает indent.append(indentation+1, ' ')
61 Вызывает ret.append("[")
64 Цикл — for (unsigned i(0); i < SIZE; i++)
66   Вызывает ret.append("[")
69   Цикл — for (unsigned j(0); j < SIZE; j++)
72     Если (j)
72       Вызывает ret.append(", ")
73     Вызывает ret.append(std::to_string(mm[(i*SIZE)+j]))
76   Вызывает ret.append("]")
79   Если (i < SIZE - 1)
81     Вызывает ret.append(",\n")
82     Вызывает ret.append(indent)
86 Вызывает ret.append("]")
88 Возвращает ret
```

<a id="sym-1868968"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 92 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & ostr,const Mat<SIZE,T> & m)
```

Границы Ctags · строки 92–98

```
96 Операция — ostr << m.str()
97 Возвращает ostr
```

<a id="sym-1868969"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 101 · function

```
T * openvdb::OPENVDB_VERSION_NAME::math::Mat::asPointer()
```

AST · строки 101–101

```
101 Возвращает mm
```

<a id="sym-1868970"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 102 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::Mat::asPointer() const
```

AST · строки 102–102

```
102 Возвращает mm
```

<a id="sym-1868971"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 106 · function

```
T * openvdb::OPENVDB_VERSION_NAME::math::Mat::operator [](int i)
```

AST · строки 106–106

```
106 Возвращает &(mm[i*SIZE])
```

<a id="sym-1868972"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 107 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::Mat::operator [](int i) const
```

AST · строки 107–107

```
107 Возвращает &(mm[i*SIZE])
```

<a id="sym-1868973"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 110 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat::write(std::ostream & os) const
```

AST · строки 110–112

```
111 Вызывает os.write(reinterpret_cast<const char*>(&mm), sizeof(T)*SIZE*SIZE)
```

<a id="sym-1868974"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 114 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat::read(std::istream & is)
```

AST · строки 114–116

```
115 Вызывает is.read(reinterpret_cast<char*>(&mm), sizeof(T)*SIZE*SIZE)
```

<a id="sym-1868975"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::absMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 119 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat::absMax() const
```

AST · строки 119–125

```
120 Объявляет — T x = static_cast<T>(std::fabs(mm[0]));
121 Цикл — for (unsigned i = 1; i < numElements(); ++i)
122   Записывает в x значение std::max(x, static_cast<T>(std::fabs(mm[i])))
124 Возвращает x
```

<a id="sym-1868976"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 128 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat::isNan() const
```

AST · строки 128–133

```
129 Цикл — for (unsigned i = 0; i < numElements(); ++i)
130   Если (math::isNan(mm[i]))
130     Возвращает true
132 Возвращает false
```

<a id="sym-1868977"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::isInfinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 136 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat::isInfinite() const
```

AST · строки 136–141

```
137 Цикл — for (unsigned i = 0; i < numElements(); ++i)
138   Если (math::isInfinite(mm[i]))
138     Возвращает true
140 Возвращает false
```

<a id="sym-1868978"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 144 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat::isFinite() const
```

AST · строки 144–149

```
145 Цикл — for (unsigned i = 0; i < numElements(); ++i)
146   Если (!math::isFinite(mm[i]))
146     Возвращает false
148 Возвращает true
```

<a id="sym-1868979"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat::isZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 152 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat::isZero() const
```

AST · строки 152–157

```
153 Цикл — for (unsigned i = 0; i < numElements(); ++i)
154   Если (!math::isZero(mm[i]))
154     Возвращает false
156 Возвращает true
```

<a id="sym-1868980"></a>

## openvdb::OPENVDB_VERSION_NAME::math::rotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 172 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::rotation(const Quat<typename MatType::value_type> & q,typename MatType::value_type eps=static_cast<typename MatType::value_type> (1.0e-8))
```

AST · строки 172–204

```
175 Операция — using T = typename MatType::value_type;
177 Объявляет — T qdot(q.dot(q));
178 Объявляет — T s(0);
180 Если (!isApproxEqual(qdot, T(0.0),eps))
181   Записывает в s значение T(2.0 / qdot)
184 Объявляет — T x = s*q.x();
185 Объявляет — T y = s*q.y();
186 Объявляет — T z = s*q.z();
187 Объявляет — T wx = x*q.w();
188 Объявляет — T wy = y*q.w();
189 Объявляет — T wz = z*q.w();
190 Объявляет — T xx = x*q.x();
191 Объявляет — T xy = y*q.x();
192 Объявляет — T xz = z*q.x();
193 Объявляет — T yy = y*q.y();
194 Объявляет — T yz = z*q.y();
195 Объявляет — T zz = z*q.z();
197 Объявляет — MatType r;
198 Записывает в r[0][0] значение T(1) - (yy+zz)
198 Записывает в r[0][1] значение xy + wz
198 Записывает в r[0][2] значение xz - wy
199 Записывает в r[1][0] значение xy - wz
199 Записывает в r[1][1] значение T(1) - (xx+zz)
199 Записывает в r[1][2] значение yz + wx
200 Записывает в r[2][0] значение xz + wy
200 Записывает в r[2][1] значение yz - wx
200 Записывает в r[2][2] значение T(1) - (xx+yy)
202 Если (MatType::numColumns() == 4)
202   Вызывает padMat4(r)
203 Возвращает r
```

<a id="sym-1868981"></a>

## openvdb::OPENVDB_VERSION_NAME::math::rotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 213 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::rotation(Axis axis,typename MatType::value_type angle)
```

AST · строки 213–244

```
215 Операция — using T = typename MatType::value_type;
216 Объявляет — T c = static_cast<T>(std::cos(angle));
217 Объявляет — T s = static_cast<T>(std::sin(angle));
219 Объявляет — MatType result;
220 Вызывает result.setIdentity()
222 Выбор ветви — switch (axis)
223   Ветка X_AXIS
224     Записывает в result[1][1] значение c
225     Записывает в result[1][2] значение s
226     Записывает в result[2][1] значение -s
227     Записывает в result[2][2] значение c
228     Возвращает result
229   Ветка Y_AXIS
230     Записывает в result[0][0] значение c
231     Записывает в result[0][2] значение -s
232     Записывает в result[2][0] значение s
233     Записывает в result[2][2] значение c
234     Возвращает result
235   Ветка Z_AXIS
236     Записывает в result[0][0] значение c
237     Записывает в result[0][1] значение s
238     Записывает в result[1][0] значение -s
239     Записывает в result[1][1] значение c
240     Возвращает result
241   Ветка default
242     Выбрасывает исключение — throw ValueError("Unrecognized rotation axis");
```

<a id="sym-1868982"></a>

## openvdb::OPENVDB_VERSION_NAME::math::rotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 251 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::rotation(const Vec3<typename MatType::value_type> & _axis,typename MatType::value_type angle)
```

AST · строки 251–291

```
253 Операция — using T = typename MatType::value_type;
254 Объявляет — T txy, txz, tyz, sx, sy, sz;
256 Объявляет — Vec3<T> axis(_axis.unit());
259 Объявляет — const T c = static_cast<T>(std::cos(double(angle)));
260 Объявляет — const T s = static_cast<T>(std::sin(double(angle)));
261 Объявляет — const T t = T(1) - c;
263 Объявляет — MatType result;
265 Записывает в result[0][0] значение axis[0]*axis[0] * t + c
266 Записывает в result[1][1] значение axis[1]*axis[1] * t + c
267 Записывает в result[2][2] значение axis[2]*axis[2] * t + c
269 Записывает в txy значение axis[0]*axis[1] * t
270 Записывает в sz значение axis[2] * s
272 Записывает в txz значение axis[0]*axis[2] * t
273 Записывает в sy значение axis[1] * s
275 Записывает в tyz значение axis[1]*axis[2] * t
276 Записывает в sx значение axis[0] * s
280 Записывает в result[0][1] значение txy + sz
281 Записывает в result[1][0] значение txy - sz
283 Записывает в result[0][2] значение txz - sy
284 Записывает в result[2][0] значение txz + sy
286 Записывает в result[1][2] значение tyz + sx
287 Записывает в result[2][1] значение tyz - sx
289 Если (MatType::numColumns() == 4)
289   Вызывает padMat4(result)
290 Возвращает MatType(result)
```

<a id="sym-1868983"></a>

## openvdb::OPENVDB_VERSION_NAME::math::eulerAngles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 333 · function

```
Vec3<typename MatType::value_type> openvdb::OPENVDB_VERSION_NAME::math::eulerAngles(const MatType & mat,RotationOrder rotationOrder,typename MatType::value_type eps=static_cast<typename MatType::value_type> (1.0e-8))
```

AST · строки 333–494

```
338 Операция — using ValueType = typename MatType::value_type;
339 Операция — using V = Vec3<ValueType>;
340 Объявляет — ValueType phi, theta, psi;
342 Выбор ветви — switch(rotationOrder)
344   Ветка XYZ_ROTATION
345     Если (isApproxEqual(mat[2][0], ValueType(1.0), eps))
346       Записывает в theta значение ValueType(math::pi<double>() / 2.0)
347       Записывает в phi значение ValueType(0.5 * atan2(mat[1][2], mat[1][1]))
348       Записывает в psi значение phi
349     Иначе
349       Если (isApproxEqual(mat[2][0], ValueType(-1.0), eps))
350         Записывает в theta значение ValueType(-math::pi<double>() / 2.0)
351         Записывает в phi значение ValueType(0.5 * atan2(mat[1][2], mat[1][1]))
352         Записывает в psi значение -phi
353       Иначе
354         Записывает в psi значение ValueType(atan2(-mat[1][0],mat[0][0]))
355         Записывает в phi значение ValueType(atan2(-mat[2][1],mat[2][2]))
356         Записывает в theta значение ValueType(atan2(mat[2][0], sqrt( mat[2][1]*mat[2][1] + mat[2][2]*mat[2][2])))
360     Возвращает V(phi, theta, psi)
361   Ветка ZXY_ROTATION
362     Если (isApproxEqual(mat[1][2], ValueType(1.0), eps))
363       Записывает в theta значение ValueType(math::pi<double>() / 2.0)
364       Записывает в phi значение ValueType(0.5 * atan2(mat[0][1], mat[0][0]))
365       Записывает в psi значение phi
366     Иначе
366       Если (isApproxEqual(mat[1][2], ValueType(-1.0), eps))
367         Записывает в theta значение ValueType(-math::pi<double>() / 2.0)
368         Записывает в phi значение ValueType(0.5 * atan2(mat[0][1],mat[2][1]))
369         Записывает в psi значение -phi
370       Иначе
371         Записывает в psi значение ValueType(atan2(-mat[0][2], mat[2][2]))
372         Записывает в phi значение ValueType(atan2(-mat[1][0], mat[1][1]))
373         Записывает в theta значение ValueType(atan2(mat[1][2], sqrt(mat[0][2] * mat[0][2] + mat[2][2] * mat[2][2])))
377     Возвращает V(theta, psi, phi)
379   Ветка YZX_ROTATION
380     Если (isApproxEqual(mat[0][1], ValueType(1.0), eps))
381       Записывает в theta значение ValueType(math::pi<double>() / 2.0)
382       Записывает в phi значение ValueType(0.5 * atan2(mat[2][0], mat[2][2]))
383       Записывает в psi значение phi
384     Иначе
384       Если (isApproxEqual(mat[0][1], ValueType(-1.0), eps))
385         Записывает в theta значение ValueType(-math::pi<double>() / 2.0)
386         Записывает в phi значение ValueType(0.5 * atan2(mat[2][0], mat[1][0]))
387         Записывает в psi значение -phi
388       Иначе
389         Записывает в psi значение ValueType(atan2(-mat[2][1], mat[1][1]))
390         Записывает в phi значение ValueType(atan2(-mat[0][2], mat[0][0]))
391         Записывает в theta значение ValueType(atan2(mat[0][1], sqrt(mat[0][0] * mat[0][0] + mat[0][2] * mat[0][2])))
395     Возвращает V(psi, phi, theta)
397   Ветка XZX_ROTATION
399     Если (isApproxEqual(mat[0][0], ValueType(1.0), eps))
400       Записывает в theta значение ValueType(0.0)
401       Записывает в phi значение ValueType(0.5 * atan2(mat[1][2], mat[1][1]))
402       Записывает в psi значение phi
403     Иначе
403       Если (isApproxEqual(mat[0][0], ValueType(-1.0), eps))
404         Записывает в theta значение ValueType(math::pi<double>())
405         Записывает в psi значение ValueType(0.5 * atan2(mat[2][1], -mat[1][1]))
406         Записывает в phi значение - psi
407       Иначе
408         Записывает в psi значение ValueType(atan2(mat[2][0], -mat[1][0]))
409         Записывает в phi значение ValueType(atan2(mat[0][2], mat[0][1]))
410         Записывает в theta значение ValueType(atan2(sqrt(mat[0][1] * mat[0][1] + mat[0][2] * mat[0][2]), mat[0][0]))
414     Возвращает V(phi, psi, theta)
416   Ветка ZXZ_ROTATION
418     Если (isApproxEqual(mat[2][2], ValueType(1.0), eps))
419       Записывает в theta значение ValueType(0.0)
420       Записывает в phi значение ValueType(0.5 * atan2(mat[0][1], mat[0][0]))
421       Записывает в psi значение phi
422     Иначе
422       Если (isApproxEqual(mat[2][2], ValueType(-1.0), eps))
423         Записывает в theta значение ValueType(math::pi<double>())
424         Записывает в phi значение ValueType(0.5 * atan2(mat[0][1], mat[0][0]))
425         Записывает в psi значение -phi
426       Иначе
427         Записывает в psi значение ValueType(atan2(mat[0][2], mat[1][2]))
428         Записывает в phi значение ValueType(atan2(mat[2][0], -mat[2][1]))
429         Записывает в theta значение ValueType(atan2(sqrt(mat[0][2] * mat[0][2] + mat[1][2] * mat[1][2]), mat[2][2]))
433     Возвращает V(theta, psi, phi)
435   Ветка YXZ_ROTATION
437     Если (isApproxEqual(mat[2][1], ValueType(1.0), eps))
438       Записывает в theta значение ValueType(-math::pi<double>() / 2.0)
439       Записывает в phi значение ValueType(0.5 * atan2(-mat[1][0], mat[0][0]))
440       Записывает в psi значение phi
441     Иначе
441       Если (isApproxEqual(mat[2][1], ValueType(-1.0), eps))
442         Записывает в theta значение ValueType(math::pi<double>() / 2.0)
443         Записывает в phi значение ValueType(0.5 * atan2(mat[1][0], mat[0][0]))
444         Записывает в psi значение -phi
445       Иначе
446         Записывает в psi значение ValueType(atan2(mat[0][1], mat[1][1]))
447         Записывает в phi значение ValueType(atan2(mat[2][0], mat[2][2]))
448         Записывает в theta значение ValueType(atan2(-mat[2][1], sqrt(mat[0][1] * mat[0][1] + mat[1][1] * mat[1][1])))
452     Возвращает V(theta, phi, psi)
454   Ветка ZYX_ROTATION
456     Если (isApproxEqual(mat[0][2], ValueType(1.0), eps))
457       Записывает в theta значение ValueType(-math::pi<double>() / 2.0)
458       Записывает в phi значение ValueType(0.5 * atan2(-mat[1][0], mat[1][1]))
459       Записывает в psi значение phi
460     Иначе
460       Если (isApproxEqual(mat[0][2], ValueType(-1.0), eps))
461         Записывает в theta значение ValueType(math::pi<double>() / 2.0)
462         Записывает в phi значение ValueType(0.5 * atan2(mat[2][1], mat[2][0]))
463         Записывает в psi значение -phi
464       Иначе
465         Записывает в psi значение ValueType(atan2(mat[1][2], mat[2][2]))
466         Записывает в phi значение ValueType(atan2(mat[0][1], mat[0][0]))
467         Записывает в theta значение ValueType(atan2(-mat[0][2], sqrt(mat[0][1] * mat[0][1] + mat[0][0] * mat[0][0])))
471     Возвращает V(psi, theta, phi)
473   Ветка XZY_ROTATION
475     Если (isApproxEqual(mat[1][0], ValueType(-1.0), eps))
476       Записывает в theta значение ValueType(math::pi<double>() / 2.0)
477       Записывает в psi значение ValueType(0.5 * atan2(mat[2][1], mat[2][2]))
478       Записывает в phi значение -psi
479     Иначе
479       Если (isApproxEqual(mat[1][0], ValueType(1.0), eps))
480         Записывает в theta значение ValueType(-math::pi<double>() / 2.0)
481         Записывает в psi значение ValueType(0.5 * atan2(- mat[2][1], mat[2][2]))
482         Записывает в phi значение psi
483       Иначе
484         Записывает в psi значение ValueType(atan2(mat[2][0], mat[0][0]))
485         Записывает в phi значение ValueType(atan2(mat[1][2], mat[1][1]))
486         Записывает в theta значение ValueType(atan2(- mat[1][0], sqrt(mat[1][1] * mat[1][1] + mat[1][2] * mat[1][2])))
490     Возвращает V(phi, psi, theta)
493 Вызывает OPENVDB_THROW(NotImplementedError, "Euler extraction sequence not implemented")
```

<a id="sym-1868984"></a>

## openvdb::OPENVDB_VERSION_NAME::math::rotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 502 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::rotation(const Vec3<ValueType1> & _v1,const Vec3<ValueType2> & _v2,typename MatType::value_type eps=static_cast<typename MatType::value_type> (1.0e-8))
```

AST · строки 502–609

```
507 Операция — using T = typename MatType::value_type;
509 Объявляет — Vec3<T> v1(_v1);
510 Объявляет — Vec3<T> v2(_v2);
513 Если (!isApproxEqual(T(1), v1.dot(v1), eps))
514   Вызывает v1.normalize()
516 Если (!isApproxEqual(T(1), v2.dot(v2), eps))
517   Вызывает v2.normalize()
520 Объявляет — Vec3<T> cross;
521 Вызывает cross.cross(v1, v2)
523 Если (isApproxEqual(cross[0], zeroVal<T>(), eps) && isApproxEqual(cross[1], zeroVal<T>(), eps) && isApproxEqual(cross[2], zeroVal<T>(), eps))
537   Объявляет — Vec3<T> u, v, p(0.0, 0.0, 0.0);
539   Объявляет — double x = Abs(v1[0]);
540   Объявляет — double y = Abs(v1[1]);
541   Объявляет — double z = Abs(v1[2]);
543   Если (x < y)
544     Если (z < x)
545       Записывает в p[2] значение 1
546     Иначе
547       Записывает в p[0] значение 1
549   Иначе
550     Если (z < y)
551       Записывает в p[2] значение 1
552     Иначе
553       Записывает в p[1] значение 1
556   Записывает в u значение p - v1
557   Записывает в v значение p - v2
559   Объявляет — double udot = u.dot(u);
560   Объявляет — double vdot = v.dot(v);
562   Объявляет — double a = -2 / udot;
563   Объявляет — double b = -2 / vdot;
564   Объявляет — double c = 4 * u.dot(v) / (udot * vdot);
566   Объявляет — MatType result;
567   Вызывает result.setIdentity()
569   Цикл — for (int j = 0; j < 3; j++)
570     Цикл — for (int i = 0; i < 3; i++)
571       Записывает в result[i][j] значение static_cast<T>( a * u[i] * u[j] + b * v[i] * v[j] + c * v[j] * u[i])
574   Обновляет result[0][0] операцией += с 1.0
575   Обновляет result[1][1] операцией += с 1.0
576   Обновляет result[2][2] операцией += с 1.0
578   Если (MatType::numColumns() == 4)
578     Вызывает padMat4(result)
579   Возвращает result
581 Иначе
582   Объявляет — double c = v1.dot(v2);
583   Объявляет — double a = (1.0 - c) / cross.dot(cross);
585   Объявляет — double a0 = a * cross[0];
586   Объявляет — double a1 = a * cross[1];
587   Объявляет — double a2 = a * cross[2];
589   Объявляет — double a01 = a0 * cross[1];
590   Объявляет — double a02 = a0 * cross[2];
591   Объявляет — double a12 = a1 * cross[2];
593   Объявляет — MatType r;
595   Записывает в r[0][0] значение static_cast<T>(c + a0 * cross[0])
596   Записывает в r[0][1] значение static_cast<T>(a01 + cross[2])
597   Записывает в r[0][2] значение static_cast<T>(a02 - cross[1])
598   Записывает в r[1][0] значение static_cast<T>(a01 - cross[2])
599   Записывает в r[1][1] значение static_cast<T>(c + a1 * cross[1])
600   Записывает в r[1][2] значение static_cast<T>(a12 + cross[0])
601   Записывает в r[2][0] значение static_cast<T>(a02 + cross[1])
602   Записывает в r[2][1] значение static_cast<T>(a12 - cross[0])
603   Записывает в r[2][2] значение static_cast<T>(c + a2 * cross[2])
605   Если (MatType::numColumns() == 4)
605     Вызывает padMat4(r)
606   Возвращает r
```

<a id="sym-1868985"></a>

## openvdb::OPENVDB_VERSION_NAME::math::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 615 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::scale(const Vec3<typename MatType::value_type> & s)
```

AST · строки 615–627

```
620 Объявляет — MatType result;
621 Вызывает result.setIdentity()
622 Записывает в result[0][0] значение s[0]
623 Записывает в result[1][1] значение s[1]
624 Записывает в result[2][2] значение s[2]
626 Возвращает result
```

<a id="sym-1868986"></a>

## openvdb::OPENVDB_VERSION_NAME::math::getScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 633 · function

```
Vec3<typename MatType::value_type> openvdb::OPENVDB_VERSION_NAME::math::getScale(const MatType & mat)
```

AST · строки 633–640

```
635 Операция — using V = Vec3<typename MatType::value_type>;
636 Возвращает V( V(mat[0][0], mat[0][1], mat[0][2]).length(), V(mat[1][0], mat[1][1], mat[1][2]).length(), V(mat[2][0], mat[2][1], mat[2][2]).length())
```

<a id="sym-1868987"></a>

## openvdb::OPENVDB_VERSION_NAME::math::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 648 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::unit(const MatType & mat,typename MatType::value_type eps=1.0e-8)
```

AST · строки 648–652

```
650 Объявляет — Vec3<typename MatType::value_type> dud;
651 Возвращает unit(mat, eps, dud)
```

<a id="sym-1868988"></a>

## openvdb::OPENVDB_VERSION_NAME::math::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 661 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::unit(const MatType & in,typename MatType::value_type eps,Vec3<typename MatType::value_type> & scaling)
```

AST · строки 661–679

```
666 Операция — using T = typename MatType::value_type;
667 Объявляет — MatType result(in);
669 Цикл — for (int i(0); i < 3; i++)
670   Защищённый блок — try
671     Объявляет — const Vec3<T> u( Vec3<T>(in[i][0], in[i][1], in[i][2]).unit(eps, scaling[i]));
673     Цикл — for (int j=0; j<3; j++)
673       Записывает в result[i][j] значение u[j]
674     Обработчик исключения — catch (ArithmeticError&)
675       Цикл — for (int j=0; j<3; j++)
675         Записывает в result[i][j] значение 0
678 Возвращает result
```

<a id="sym-1868989"></a>

## openvdb::OPENVDB_VERSION_NAME::math::shear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 688 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::shear(Axis axis0,Axis axis1,typename MatType::value_type shear)
```

AST · строки 688–702

```
690 Объявляет — int index0 = static_cast<int>(axis0);
691 Объявляет — int index1 = static_cast<int>(axis1);
693 Объявляет — MatType result;
694 Вызывает result.setIdentity()
695 Если (axis0 == axis1)
696   Записывает в result[index1][index0] значение shear + 1
697 Иначе
698   Записывает в result[index1][index0] значение shear
701 Возвращает result
```

<a id="sym-1868990"></a>

## openvdb::OPENVDB_VERSION_NAME::math::skew

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 708 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::skew(const Vec3<typename MatType::value_type> & skew)
```

AST · строки 708–719

```
710 Операция — using T = typename MatType::value_type;
712 Объявляет — MatType r;
713 Записывает в r[0][0] значение T(0)
713 Записывает в r[0][1] значение skew.z()
713 Записывает в r[0][2] значение -skew.y()
714 Записывает в r[1][0] значение -skew.z()
714 Записывает в r[1][1] значение T(0)
714 Записывает в r[2][1] значение skew.x()
715 Записывает в r[2][0] значение skew.y()
715 Записывает в r[2][1] значение -skew.x()
715 Записывает в r[2][2] значение T(0)
717 Если (MatType::numColumns() == 4)
717   Вызывает padMat4(r)
718 Возвращает r
```

<a id="sym-1868991"></a>

## openvdb::OPENVDB_VERSION_NAME::math::aim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 726 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::aim(const Vec3<typename MatType::value_type> & direction,const Vec3<typename MatType::value_type> & vertical)
```

AST · строки 726–742

```
729 Операция — using T = typename MatType::value_type;
730 Объявляет — Vec3<T> forward(direction.unit());
731 Объявляет — Vec3<T> horizontal(vertical.unit().cross(forward).unit());
732 Объявляет — Vec3<T> up(forward.cross(horizontal).unit());
734 Объявляет — MatType r;
736 Записывает в r[0][0] значение horizontal.x()
736 Записывает в r[0][1] значение horizontal.y()
736 Записывает в r[0][2] значение horizontal.z()
737 Записывает в r[1][0] значение up.x()
737 Записывает в r[1][1] значение up.y()
737 Записывает в r[1][2] значение up.z()
738 Записывает в r[2][0] значение forward.x()
738 Записывает в r[2][1] значение forward.y()
738 Записывает в r[2][2] значение forward.z()
740 Если (MatType::numColumns() == 4)
740   Вызывает padMat4(r)
741 Возвращает r
```

<a id="sym-1868992"></a>

## openvdb::OPENVDB_VERSION_NAME::math::snapMatBasis

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 751 · function

```
MatType openvdb::OPENVDB_VERSION_NAME::math::snapMatBasis(const MatType & source,Axis axis,const Vec3<typename MatType::value_type> & direction)
```

AST · строки 751–777

```
753 Операция — using T = typename MatType::value_type;
755 Объявляет — Vec3<T> unitDir(direction.unit());
756 Объявляет — Vec3<T> ourUnitAxis(source.row(axis).unit());
759 Объявляет — T parallel = unitDir.dot(ourUnitAxis);
762 Если (isApproxEqual(parallel, T(1.0)))
762   Возвращает source
764 Если (isApproxEqual(parallel, T(-1.0)))
765   Вызывает OPENVDB_THROW(ValueError, "Cannot snap to inverse axis")
769 Объявляет — T angleBetween(angle(unitDir, ourUnitAxis));
771 Объявляет — Vec3<T> rotationAxis = unitDir.cross(ourUnitAxis);
773 Объявляет — MatType rotation;
774 Вызывает rotation.setToRotation(rotationAxis, angleBetween)
776 Возвращает source * rotation
```

<a id="sym-1868993"></a>

## openvdb::OPENVDB_VERSION_NAME::math::padMat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 783 · function

```
MatType & openvdb::OPENVDB_VERSION_NAME::math::padMat4(MatType & dest)
```

AST · строки 783–790

```
785 Записывает в dest[0][3] значение dest[1][3] = dest[2][3] = 0
786 Записывает в dest[3][2] значение dest[3][1] = dest[3][0] = 0
787 Записывает в dest[3][3] значение 1
789 Возвращает dest
```

<a id="sym-1868994"></a>

## openvdb::OPENVDB_VERSION_NAME::math::sqrtSolve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 797 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::sqrtSolve(const MatType & aA,MatType & aB,double aTol=0.01)
```

AST · строки 797–817

```
799 Объявляет — unsigned int iterations = static_cast<unsigned int>(log(aTol)/log(0.5));
801 Объявляет — MatType Y[2], Z[2];
802 Записывает в Y[0] значение aA
803 Записывает в Z[0] значение MatType::identity()
805 Объявляет — unsigned int current = 0;
806 Цикл — for (unsigned int iteration=0; iteration < iterations; iteration++)
807   Объявляет — unsigned int last = current;
808   Записывает в current значение !current
810   Объявляет — MatType invY = Y[last].inverse();
811   Объявляет — MatType invZ = Z[last].inverse();
813   Записывает в Y[current] значение 0.5 * (Y[last] + invZ)
814   Записывает в Z[current] значение 0.5 * (Z[last] + invY)
816 Записывает в aB значение Y[current]
```

<a id="sym-1868995"></a>

## openvdb::OPENVDB_VERSION_NAME::math::powSolve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 822 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::powSolve(const MatType & aA,MatType & aB,double aPower,double aTol=0.01)
```

AST · строки 822–854

```
824 Объявляет — unsigned int iterations = static_cast<unsigned int>(log(aTol)/log(0.5));
826 Объявляет — const bool inverted = (aPower < 0.0);
827 Если (inverted)
827   Записывает в aPower значение -aPower
829 Объявляет — unsigned int whole = static_cast<unsigned int>(aPower);
830 Объявляет — double fraction = aPower - whole;
832 Объявляет — MatType R = MatType::identity();
833 Объявляет — MatType partial = aA;
835 Объявляет — double contribution = 1.0;
836 Цикл — for (unsigned int iteration = 0; iteration < iterations; iteration++)
837   Вызывает sqrtSolve(partial, partial, aTol)
838   Обновляет contribution операцией *= с 0.5
839   Если (fraction >= contribution)
840     Обновляет R операцией *= с partial
841     Обновляет fraction операцией -= с contribution
845 Записывает в partial значение aA
846 Цикл с условием — while (whole)
847   Если (whole & 1)
847     Обновляет R операцией *= с partial
848   Обновляет whole операцией >>= с 1
849   Если (whole)
849     Обновляет partial операцией *= с partial
852 Если (inverted)
852   Записывает в aB значение R.inverse()
853 Иначе
853   Записывает в aB значение R
```

<a id="sym-1868996"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 860 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isIdentity(const MatType & m)
```

AST · строки 860–863

```
862 Возвращает m.eq(MatType::identity())
```

<a id="sym-1868997"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isInvertible

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 869 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isInvertible(const MatType & m)
```

AST · строки 869–873

```
871 Операция — using ValueType = typename MatType::ValueType;
872 Возвращает !isApproxEqual(m.det(), ValueType(0))
```

<a id="sym-1868998"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isSymmetric

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 880 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isSymmetric(const MatType & m)
```

AST · строки 880–883

```
882 Возвращает m.eq(m.transpose())
```

<a id="sym-1868999"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isUnitary

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 889 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isUnitary(const MatType & m)
```

AST · строки 889–896

```
891 Операция — using ValueType = typename MatType::ValueType;
892 Если (!isApproxEqual(std::abs(m.det()), ValueType(1.0)))
892   Возвращает false
894 Объявляет — MatType temp = m * m.transpose();
895 Возвращает temp.eq(MatType::identity())
```

<a id="sym-1869000"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isDiagonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 902 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isDiagonal(const MatType & mat)
```

AST с фрагментами · строки 902–914

```
904 Объявляет — int n = MatType::size;
905 Объявляет — typename MatType::ValueType temp(0);
906 Цикл — for (int i = 0; i < n; ++i)
907   Цикл — for (int j = 0; j < n; ++j)
908     Если (i != j)
909       Обновляет temp операцией += с std::abs(mat(i,j))
913 Возвращает isApproxEqual(temp, typename MatType::ValueType(0.0))
```

