# Записи 1797001–1798000

[По модулям](README.md) · [Предыдущий том](symbols-1797.md) · [Следующий том](symbols-1799.md)

<a id="sym-1797001"></a>

## Eigen::KLU::compute

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 147 · function

```
void Eigen::KLU::compute(const InputMatrixType & matrix)
```

AST · строки 147–154

```
149 Если (m_symbolic)
149   Вызывает klu_free_symbolic(&m_symbolic, &m_common)
150 Если (m_numeric)
150   Вызывает klu_free_numeric(&m_numeric, &m_common)
151 Вызывает grab(matrix.derived())
152 Вызывает analyzePattern_impl()
153 Вызывает factorize_impl()
```

<a id="sym-1797002"></a>

## Eigen::KLU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 163 · function

```
void Eigen::KLU::analyzePattern(const InputMatrixType & matrix)
```

AST · строки 163–171

```
165 Если (m_symbolic)
165   Вызывает klu_free_symbolic(&m_symbolic, &m_common)
166 Если (m_numeric)
166   Вызывает klu_free_numeric(&m_numeric, &m_common)
168 Вызывает grab(matrix.derived())
170 Вызывает analyzePattern_impl()
```

<a id="sym-1797003"></a>

## Eigen::KLU::kluCommon

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 178 · function

```
const klu_common & Eigen::KLU::kluCommon() const
```

Границы Ctags · строки 178–181

```
180 Возвращает m_common
```

<a id="sym-1797004"></a>

## Eigen::KLU::kluCommon

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 189 · function

```
klu_common & Eigen::KLU::kluCommon()
```

Границы Ctags · строки 189–192

```
191 Возвращает m_common
```

<a id="sym-1797005"></a>

## Eigen::KLU::factorize

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 201 · function

```
void Eigen::KLU::factorize(const InputMatrixType & matrix)
```

AST · строки 201–210

```
203 Вызывает eigen_assert(m_analysisIsOk && "KLU: you must first call analyzePattern()")
204 Если (m_numeric)
205   Вызывает klu_free_numeric(&m_numeric,&m_common)
207 Вызывает grab(matrix.derived())
209 Вызывает factorize_impl()
```

<a id="sym-1797006"></a>

## Eigen::KLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 214 · prototype

```
bool Eigen::KLU::_solve_impl(const MatrixBase<BDerived> & b,MatrixBase<XDerived> & x) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797013)

Комментарий исходника

```
\internal
```

<a id="sym-1797007"></a>

## Eigen::KLU::init

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 224 · function

```
void Eigen::KLU::init()
```

AST · строки 224–233

```
226 Записывает в m_info значение InvalidInput
227 Записывает в m_isInitialized значение false
228 Записывает в m_numeric значение 0
229 Записывает в m_symbolic значение 0
230 Записывает в m_extractedDataAreDirty значение true
232 Вызывает klu_defaults(&m_common)
```

<a id="sym-1797008"></a>

## Eigen::KLU::analyzePattern_impl

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 235 · function

```
void Eigen::KLU::analyzePattern_impl()
```

AST · строки 235–249

```
237 Записывает в m_info значение InvalidInput
238 Записывает в m_analysisIsOk значение false
239 Записывает в m_factorizationIsOk значение false
240 Записывает в m_symbolic значение klu_analyze(internal::convert_index<int>(mp_matrix.rows()), const_cast<StorageIndex*>(mp_matrix.outerIndexPtr()), const_cast<StorageIndex*>(mp_matrix.innerIndexPtr()), &m_common)
243 Если (m_symbolic)
244   Записывает в m_isInitialized значение true
245   Записывает в m_info значение Success
246   Записывает в m_analysisIsOk значение true
247   Записывает в m_extractedDataAreDirty значение true
```

<a id="sym-1797009"></a>

## Eigen::KLU::factorize_impl

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 251 · function

```
void Eigen::KLU::factorize_impl()
```

AST · строки 251–261

```
254 Записывает в m_numeric значение klu_factor(const_cast<StorageIndex*>(mp_matrix.outerIndexPtr()), const_cast<StorageIndex*>(mp_matrix.innerIndexPtr()), const_cast<Scalar*>(mp_matrix.valuePtr()), m_symbolic, &m_common, Scalar())
258 Записывает в m_info значение m_numeric ? Success : NumericalIssue
259 Записывает в m_factorizationIsOk значение m_numeric ? 1 : 0
260 Записывает в m_extractedDataAreDirty значение true
```

<a id="sym-1797010"></a>

## Eigen::KLU::grab

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 264 · function

```
void Eigen::KLU::grab(const EigenBase<MatrixDerived> & A)
```

AST · строки 264–268

```
266 Вызывает mp_matrix.~KLUMatrixRef()
267 Операция — ::new (&mp_matrix) KLUMatrixRef(A.derived())
```

<a id="sym-1797011"></a>

## Eigen::KLU::grab

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 270 · function

```
void Eigen::KLU::grab(const KLUMatrixRef & A)
```

AST · строки 270–277

```
272 Если (&(A.derived()) != &mp_matrix)
274   Вызывает mp_matrix.~KLUMatrixRef()
275   Операция — ::new (&mp_matrix) KLUMatrixRef(A)
```

<a id="sym-1797012"></a>

## Eigen::KLU::KLU

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 299 · function

```
Eigen::KLU::KLU(const KLU &)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1797013"></a>

## Eigen::KLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 343 · function

```
bool Eigen::KLU::_solve_impl(const MatrixBase<BDerived> & b,MatrixBase<XDerived> & x) const
```

AST · строки 343–354

```
345 Объявляет — Index rhsCols = b.cols();
346 Вызывает EIGEN_STATIC_ASSERT((XDerived::Flags&RowMajorBit)==0, THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
347 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or analyzePattern()/factorize()")
349 Записывает в x значение b
350 Объявляет — int info = klu_solve(m_symbolic, m_numeric, b.rows(), rhsCols, x.const_cast_derived().data(), const_cast<klu_common*>(&m_common), Scalar());
352 Записывает в m_info значение info!=0 ? Success : NumericalIssue
353 Возвращает true
```

<a id="sym-1797014"></a>

## Eigen::internal::bruteforce_det3_helper

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 19 · function

```
EIGEN_DEVICE_FUNC const typename Derived::Scalar Eigen::internal::bruteforce_det3_helper(const MatrixBase<Derived> & matrix,int a,int b,int c)
```

AST · строки 19–24

```
22 Возвращает matrix.coeff(0,a) * (matrix.coeff(1,b) * matrix.coeff(2,c) - matrix.coeff(1,c) * matrix.coeff(2,b))
```

<a id="sym-1797015"></a>

## Eigen::internal::determinant_impl::run

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 30 · function

```
traits<Derived>::Scalar Eigen::internal::determinant_impl::run(const Derived & m)
```

AST с фрагментами · строки 30–35

```
32 Если (Derived::ColsAtCompileTime==Dynamic && m.rows()==0)
33   Возвращает typename traits<Derived>::Scalar(1)
34 Возвращает m.partialPivLu().determinant()
```

<a id="sym-1797016"></a>

## Eigen::internal::determinant_impl::run

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 41 · function

```
EIGEN_DEVICE_FUNC typename traits<Derived>::Scalar Eigen::internal::determinant_impl::run(const Derived & m)
```

Возвращает результат m.coeff с аргументами 0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает m.coeff(0,0)
```

<a id="sym-1797017"></a>

## Eigen::internal::determinant_impl::run

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 50 · function

```
EIGEN_DEVICE_FUNC typename traits<Derived>::Scalar Eigen::internal::determinant_impl::run(const Derived & m)
```

AST · строки 50–53

```
52 Возвращает m.coeff(0,0) * m.coeff(1,1) - m.coeff(1,0) * m.coeff(0,1)
```

<a id="sym-1797018"></a>

## Eigen::internal::determinant_impl::run

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 59 · function

```
EIGEN_DEVICE_FUNC typename traits<Derived>::Scalar Eigen::internal::determinant_impl::run(const Derived & m)
```

AST · строки 59–64

```
61 Возвращает bruteforce_det3_helper(m,0,1,2) - bruteforce_det3_helper(m,1,0,2) + bruteforce_det3_helper(m,2,0,1)
```

<a id="sym-1797019"></a>

## Eigen::internal::determinant_impl::run

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 71 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::determinant_impl::run(const Derived & m)
```

AST · строки 71–85

```
73 Объявляет — Scalar d2_01 = det2(m, 0, 1);
74 Объявляет — Scalar d2_02 = det2(m, 0, 2);
75 Объявляет — Scalar d2_03 = det2(m, 0, 3);
76 Объявляет — Scalar d2_12 = det2(m, 1, 2);
77 Объявляет — Scalar d2_13 = det2(m, 1, 3);
78 Объявляет — Scalar d2_23 = det2(m, 2, 3);
79 Объявляет — Scalar d3_0 = det3(m, 1,d2_23, 2,d2_13, 3,d2_12);
80 Объявляет — Scalar d3_1 = det3(m, 0,d2_23, 2,d2_03, 3,d2_02);
81 Объявляет — Scalar d3_2 = det3(m, 0,d2_13, 1,d2_03, 3,d2_01);
82 Объявляет — Scalar d3_3 = det3(m, 0,d2_12, 1,d2_02, 2,d2_01);
83 Возвращает internal::pmadd(-m(0,3),d3_0, m(1,3)*d3_1) + internal::pmadd(-m(2,3),d3_2, m(3,3)*d3_3)
```

<a id="sym-1797020"></a>

## Eigen::internal::determinant_impl::det2

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 88 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::determinant_impl::det2(const Derived & m,Index i0,Index i1)
```

AST · строки 88–91

```
90 Возвращает m(i0,0) * m(i1,1) - m(i1,0) * m(i0,1)
```

<a id="sym-1797021"></a>

## Eigen::internal::determinant_impl::det3

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 94 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::determinant_impl::det3(const Derived & m,Index i0,const Scalar & d0,Index i1,const Scalar & d1,Index i2,const Scalar & d2)
```

AST · строки 94–97

```
96 Возвращает internal::pmadd(m(i0,2), d0, internal::pmadd(-m(i1,2), d1, m(i2,2)*d2))
```

<a id="sym-1797022"></a>

## Eigen::MatrixBase::determinant

Source/ThirdParty/Eigen/Eigen/src/LU/Determinant.h, строка 108 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::MatrixBase::determinant() const
```

AST · строки 108–113

```
110 Вызывает eigen_assert(rows() == cols())
111 Операция — typedef typename internal::nested_eval<Derived,Base::RowsAtCompileTime>::type Nested;
112 Возвращает internal::determinant_impl<typename internal::remove_all<Nested>::type>::run(derived())
```

<a id="sym-1797023"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 85 · prototype

```
Eigen::FullPivLU::FullPivLU()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797054)

Комментарий исходника

```
\brief Default Constructor.

The default constructor is useful in cases in which the user intends to
perform decompositions via LU::compute(const MatrixType&).
```

<a id="sym-1797024"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 93 · prototype

```
Eigen::FullPivLU::FullPivLU(Index rows,Index cols)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797055)

Комментарий исходника

```
\brief Default Constructor with memory preallocation

Like the default constructor but with preallocation of the internal data
according to the specified problem \a size.
\sa FullPivLU()
```

<a id="sym-1797025"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 101 · prototype

```
Eigen::FullPivLU::FullPivLU(const EigenBase<InputType> & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797056)

Комментарий исходника

```
Constructor.

\param matrix the matrix of which to compute the LU decomposition.
              It is required to be nonzero.
```

<a id="sym-1797026"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 110 · prototype

```
Eigen::FullPivLU::FullPivLU(EigenBase<InputType> & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797057)

Комментарий исходника

```
\brief Constructs a LU factorization from a given matrix

This overloaded constructor is provided for \link InplaceDecomposition inplace decomposition \endlink when \c MatrixType is a Eigen::Ref.

\sa FullPivLU(const EigenBase&)
```

<a id="sym-1797027"></a>

## Eigen::FullPivLU::compute

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 120 · function

```
FullPivLU & Eigen::FullPivLU::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 120–124

```
121 Записывает в m_lu значение matrix.derived()
122 Вызывает computeInPlace()
123 Возвращает *this
```

<a id="sym-1797028"></a>

## Eigen::FullPivLU::matrixLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 132 · function

```
const MatrixType & Eigen::FullPivLU::matrixLU() const
```

Границы Ctags · строки 132–136

```
134 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
135 Возвращает m_lu
```

<a id="sym-1797029"></a>

## Eigen::FullPivLU::nonzeroPivots

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 145 · function

```
Index Eigen::FullPivLU::nonzeroPivots() const
```

AST · строки 145–149

```
147 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
148 Возвращает m_nonzero_pivots
```

<a id="sym-1797030"></a>

## Eigen::FullPivLU::maxPivot

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 154 · function

```
RealScalar Eigen::FullPivLU::maxPivot() const
```

AST · строки 154–154

```
154 Возвращает m_maxpivot
```

<a id="sym-1797031"></a>

## Eigen::FullPivLU::permutationP

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 160 · function

```
EIGEN_DEVICE_FUNC const PermutationPType & Eigen::FullPivLU::permutationP() const
```

Границы Ctags · строки 160–164

```
162 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
163 Возвращает m_p
```

<a id="sym-1797032"></a>

## Eigen::FullPivLU::permutationQ

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 170 · function

```
const PermutationQType & Eigen::FullPivLU::permutationQ() const
```

Границы Ctags · строки 170–174

```
172 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
173 Возвращает m_q
```

<a id="sym-1797033"></a>

## Eigen::FullPivLU::kernel

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 190 · function

```
const internal::kernel_retval<FullPivLU> Eigen::FullPivLU::kernel() const
```

AST · строки 190–194

```
192 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
193 Возвращает internal::kernel_retval<FullPivLU>(*this)
```

<a id="sym-1797034"></a>

## Eigen::FullPivLU::image

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 216 · function

```
const internal::image_retval<FullPivLU> Eigen::FullPivLU::image(const MatrixType & originalMatrix) const
```

AST · строки 216–220

```
218 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
219 Возвращает internal::image_retval<FullPivLU>(*this, originalMatrix)
```

<a id="sym-1797035"></a>

## Eigen::FullPivLU::solve

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 244 · prototype

```
const Solve<FullPivLU,Rhs> Eigen::FullPivLU::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797036"></a>

## Eigen::FullPivLU::rcond

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 250 · function

```
RealScalar Eigen::FullPivLU::rcond() const
```

AST · строки 250–254

```
252 Вызывает eigen_assert(m_isInitialized && "PartialPivLU is not initialized.")
253 Возвращает internal::rcond_estimate_helper(m_l1_norm, *this)
```

<a id="sym-1797037"></a>

## Eigen::FullPivLU::determinant

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 271 · prototype

```
internal::traits<MatrixType>::Scalar Eigen::FullPivLU::determinant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797059)

Комментарий исходника

```
\returns the determinant of the matrix of which
*this is the LU decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the LU decomposition has already been computed.

\note This is only for square matrices.

\note For fixed-size matrices of size up to 4, MatrixBase::determinant() offers
      optimized paths.

\warning a determinant can be very big or small, so for matrices
of large enough dimension, there is a risk of overflow/underflow.

\sa MatrixBase::determinant()
```

<a id="sym-1797038"></a>

## Eigen::FullPivLU::setThreshold

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 290 · function

```
FullPivLU & Eigen::FullPivLU::setThreshold(const RealScalar & threshold)
```

Границы Ctags · строки 290–295

```
292 Записывает в m_usePrescribedThreshold значение true
293 Записывает в m_prescribedThreshold значение threshold
294 Возвращает *this
```

<a id="sym-1797039"></a>

## Eigen::FullPivLU::setThreshold

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 305 · function

```
FullPivLU & Eigen::FullPivLU::setThreshold(Default_t)
```

Границы Ctags · строки 305–309

```
307 Записывает в m_usePrescribedThreshold значение false
308 Возвращает *this
```

<a id="sym-1797040"></a>

## Eigen::FullPivLU::threshold

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 315 · function

```
RealScalar Eigen::FullPivLU::threshold() const
```

AST · строки 315–322

```
317 Вызывает eigen_assert(m_isInitialized || m_usePrescribedThreshold)
318 Возвращает m_usePrescribedThreshold ? m_prescribedThreshold // this formula comes from experimenting (see "LU precision tuning" thread on the list) // and turns out to be identical to Higham's formula used already in LDLt. : NumTraits<Scalar>::epsilon() * RealScalar(m_lu.diagonalSize())
```

<a id="sym-1797041"></a>

## Eigen::FullPivLU::rank

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 330 · function

```
Index Eigen::FullPivLU::rank() const
```

AST · строки 330–339

```
332 Объявляет — using std::abs;
333 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
334 Объявляет — RealScalar premultiplied_threshold = abs(m_maxpivot) * threshold();
335 Объявляет — Index result = 0;
336 Цикл — for(Index i = 0; i < m_nonzero_pivots; ++i)
337   Обновляет result операцией += с (abs(m_lu.coeff(i,i)) > premultiplied_threshold)
338 Возвращает result
```

<a id="sym-1797042"></a>

## Eigen::FullPivLU::dimensionOfKernel

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 347 · function

```
Index Eigen::FullPivLU::dimensionOfKernel() const
```

AST · строки 347–351

```
349 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
350 Возвращает cols() - rank()
```

<a id="sym-1797043"></a>

## Eigen::FullPivLU::isInjective

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 360 · function

```
bool Eigen::FullPivLU::isInjective() const
```

AST · строки 360–364

```
362 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
363 Возвращает rank() == cols()
```

<a id="sym-1797044"></a>

## Eigen::FullPivLU::isSurjective

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 373 · function

```
bool Eigen::FullPivLU::isSurjective() const
```

AST · строки 373–377

```
375 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
376 Возвращает rank() == rows()
```

<a id="sym-1797045"></a>

## Eigen::FullPivLU::isInvertible

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 385 · function

```
bool Eigen::FullPivLU::isInvertible() const
```

AST · строки 385–389

```
387 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
388 Возвращает isInjective() && (m_lu.rows() == m_lu.cols())
```

<a id="sym-1797046"></a>

## Eigen::FullPivLU::inverse

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 398 · function

```
const Inverse<FullPivLU> Eigen::FullPivLU::inverse() const
```

AST · строки 398–403

```
400 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
401 Вызывает eigen_assert(m_lu.rows() == m_lu.cols() && "You can't take the inverse of a non-square matrix!")
402 Возвращает Inverse<FullPivLU>(*this)
```

<a id="sym-1797047"></a>

## Eigen::FullPivLU::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 405 · prototype

```
MatrixType Eigen::FullPivLU::reconstructedMatrix() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797060)

<a id="sym-1797048"></a>

## Eigen::FullPivLU::rows

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 408 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::FullPivLU::rows() const
```

Возвращает результат m_lu.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 408–408

```
408 Возвращает m_lu.rows()
```

<a id="sym-1797049"></a>

## Eigen::FullPivLU::cols

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 410 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::FullPivLU::cols() const
```

Возвращает результат m_lu.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 410–410

```
410 Возвращает m_lu.cols()
```

<a id="sym-1797050"></a>

## Eigen::FullPivLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 414 · prototype

```
void Eigen::FullPivLU::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797063)

<a id="sym-1797051"></a>

## Eigen::FullPivLU::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 417 · prototype

```
void Eigen::FullPivLU::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797064)

<a id="sym-1797052"></a>

## Eigen::FullPivLU::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 422 · function

```
void Eigen::FullPivLU::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797053"></a>

## Eigen::FullPivLU::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 427 · prototype

```
void Eigen::FullPivLU::computeInPlace()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797058)

<a id="sym-1797054"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 442 · function

```
Eigen::FullPivLU::FullPivLU()
```

AST · строки 442–445

```
443 Инициализирует — : m_isInitialized(false), m_usePrescribedThreshold(false)
444 Пустое тело функции.
```

<a id="sym-1797055"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 448 · function

```
Eigen::FullPivLU::FullPivLU(Index rows,Index cols)
```

AST · строки 448–457

```
449 Инициализирует — : m_lu(rows, cols), m_p(rows), m_q(cols), m_rowsTranspositions(rows), m_colsTranspositions(cols), m_isInitialized(false), m_usePrescribedThreshold(false)
456 Пустое тело функции.
```

<a id="sym-1797056"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 461 · function

```
Eigen::FullPivLU::FullPivLU(const EigenBase<InputType> & matrix)
```

AST · строки 461–471

```
462 Инициализирует — : m_lu(matrix.rows(), matrix.cols()), m_p(matrix.rows()), m_q(matrix.cols()), m_rowsTranspositions(matrix.rows()), m_colsTranspositions(matrix.cols()), m_isInitialized(false), m_usePrescribedThreshold(false)
470 Вызывает compute(matrix.derived())
```

<a id="sym-1797057"></a>

## Eigen::FullPivLU::FullPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 475 · function

```
Eigen::FullPivLU::FullPivLU(EigenBase<InputType> & matrix)
```

AST · строки 475–485

```
476 Инициализирует — : m_lu(matrix.derived()), m_p(matrix.rows()), m_q(matrix.cols()), m_rowsTranspositions(matrix.rows()), m_colsTranspositions(matrix.cols()), m_isInitialized(false), m_usePrescribedThreshold(false)
484 Вызывает computeInPlace()
```

<a id="sym-1797058"></a>

## Eigen::FullPivLU::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 488 · function

```
void Eigen::FullPivLU::computeInPlace()
```

AST · строки 488–578

```
490 Вызывает check_template_parameters()
493 Вызывает eigen_assert(m_lu.rows()<=NumTraits<int>::highest() && m_lu.cols()<=NumTraits<int>::highest())
495 Записывает в m_l1_norm значение m_lu.cwiseAbs().colwise().sum().maxCoeff()
497 Объявляет — const Index size = m_lu.diagonalSize();
498 Объявляет — const Index rows = m_lu.rows();
499 Объявляет — const Index cols = m_lu.cols();
503 Вызывает m_rowsTranspositions.resize(m_lu.rows())
504 Вызывает m_colsTranspositions.resize(m_lu.cols())
505 Объявляет — Index number_of_transpositions = 0;
507 Записывает в m_nonzero_pivots значение size
508 Записывает в m_maxpivot значение RealScalar(0)
510 Цикл — for(Index k = 0; k < size; ++k)
515   Объявляет — Index row_of_biggest_in_corner, col_of_biggest_in_corner;
516   Операция — typedef internal::scalar_score_coeff_op<Scalar> Scoring;
517   Операция — typedef typename Scoring::result_type Score;
518   Объявляет — Score biggest_in_corner;
519   Записывает в biggest_in_corner значение m_lu.bottomRightCorner(rows-k, cols-k) .unaryExpr(Scoring()) .maxCoeff(&row_of_biggest_in_corner, &col_of_biggest_in_corner)
522   Обновляет row_of_biggest_in_corner операцией += с k
523   Обновляет col_of_biggest_in_corner операцией += с k
525   Если (biggest_in_corner==Score(0))
529     Записывает в m_nonzero_pivots значение k
530     Цикл — for(Index i = k; i < size; ++i)
532       Записывает в m_rowsTranspositions.coeffRef(i) значение internal::convert_index<StorageIndex>(i)
533       Записывает в m_colsTranspositions.coeffRef(i) значение internal::convert_index<StorageIndex>(i)
535     Выходит из ближайшего цикла или switch — break;
538   Объявляет — RealScalar abs_pivot = internal::abs_knowing_score<Scalar>()(m_lu(row_of_biggest_in_corner, col_of_biggest_in_corner), biggest_in_corner);
539   Если (abs_pivot > m_maxpivot)
539     Записывает в m_maxpivot значение abs_pivot
544   Записывает в m_rowsTranspositions.coeffRef(k) значение internal::convert_index<StorageIndex>(row_of_biggest_in_corner)
545   Записывает в m_colsTranspositions.coeffRef(k) значение internal::convert_index<StorageIndex>(col_of_biggest_in_corner)
546   Если (k != row_of_biggest_in_corner)
547     Вызывает m_lu.row(k).swap(m_lu.row(row_of_biggest_in_corner))
548     Операция — ++number_of_transpositions
550   Если (k != col_of_biggest_in_corner)
551     Вызывает m_lu.col(k).swap(m_lu.col(col_of_biggest_in_corner))
552     Операция — ++number_of_transpositions
558   Если (k<rows-1)
559     Обновляет m_lu.col(k).tail(rows-k-1) операцией /= с m_lu.coeff(k,k)
560   Если (k<size-1)
561     Обновляет m_lu.block(k+1,k+1,rows-k-1,cols-k-1).noalias() операцией -= с m_lu.col(k).tail(rows-k-1) * m_lu.row(k).tail(cols-k-1)
567 Вызывает m_p.setIdentity(rows)
568 Цикл — for(Index k = size-1; k >= 0; --k)
569   Вызывает m_p.applyTranspositionOnTheRight(k, m_rowsTranspositions.coeff(k))
571 Вызывает m_q.setIdentity(cols)
572 Цикл — for(Index k = 0; k < size; ++k)
573   Вызывает m_q.applyTranspositionOnTheRight(k, m_colsTranspositions.coeff(k))
575 Записывает в m_det_pq значение (number_of_transpositions%2) ? -1 : 1
577 Записывает в m_isInitialized значение true
```

<a id="sym-1797059"></a>

## Eigen::FullPivLU::determinant

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 581 · function

```
internal::traits<MatrixType>::Scalar Eigen::FullPivLU::determinant() const
```

AST · строки 581–586

```
583 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
584 Вызывает eigen_assert(m_lu.rows() == m_lu.cols() && "You can't take the determinant of a non-square matrix!")
585 Возвращает Scalar(m_det_pq) * Scalar(m_lu.diagonal().prod())
```

<a id="sym-1797060"></a>

## Eigen::FullPivLU::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 592 · function

```
MatrixType Eigen::FullPivLU::reconstructedMatrix() const
```

AST · строки 592–611

```
594 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
595 Объявляет — const Index smalldim = (std::min)(m_lu.rows(), m_lu.cols());
597 Объявляет — MatrixType res(m_lu.rows(),m_lu.cols());
599 Записывает в res значение m_lu.leftCols(smalldim) .template triangularView<UnitLower>().toDenseMatrix() * m_lu.topRows(smalldim) .template triangularView<Upper>().toDenseMatrix()
605 Записывает в res значение m_p.inverse() * res
608 Записывает в res значение res * m_q.inverse()
610 Возвращает res
```

<a id="sym-1797061"></a>

## Eigen::internal::kernel_retval::evalTo

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 627 · function

```
void Eigen::internal::kernel_retval::evalTo(Dest & dst) const
```

AST · строки 627–697

```
629 Объявляет — using std::abs;
630 Объявляет — const Index cols = dec().matrixLU().cols(), dimker = cols - rank();
631 Если (dimker == 0)
636   Вызывает dst.setZero()
637   Завершает вызов без значения
656 Объявляет — Matrix<Index, Dynamic, 1, 0, MaxSmallDimAtCompileTime, 1> pivots(rank());
657 Объявляет — RealScalar premultiplied_threshold = dec().maxPivot() * dec().threshold();
658 Объявляет — Index p = 0;
659 Цикл — for(Index i = 0; i < dec().nonzeroPivots(); ++i)
660   Если (abs(dec().matrixLU().coeff(i,i)) > premultiplied_threshold)
661     Записывает в pivots.coeffRef(p++) значение i
662 Вызывает eigen_internal_assert(p == rank())
668 Объявляет — Matrix<typename MatrixType::Scalar, Dynamic, Dynamic, MatrixType::Options, MaxSmallDimAtCompileTime, MatrixType::MaxColsAtCompileTime> m(dec().matrixLU().block(0, 0, rank(), cols));
671 Цикл — for(Index i = 0; i < rank(); ++i)
673   Если (i)
673     Вызывает m.row(i).head(i).setZero()
674   Записывает в m.row(i).tail(cols-i) значение dec().matrixLU().row(pivots.coeff(i)).tail(cols-i)
676 Вызывает m.block(0, 0, rank(), rank())
677 Вызывает m.block(0, 0, rank(), rank()).template triangularView<StrictlyLower>().setZero()
678 Цикл — for(Index i = 0; i < rank(); ++i)
679   Вызывает m.col(i).swap(m.col(pivots.coeff(i)))
684 Вызывает m.topLeftCorner(rank(), rank()) .template triangularView<Upper>().solveInPlace( m.topRightCorner(rank(), dimker) )
690 Цикл — for(Index i = rank()-1; i >= 0; --i)
691   Вызывает m.col(i).swap(m.col(pivots.coeff(i)))
694 Цикл — for(Index i = 0; i < rank(); ++i)
694   Записывает в dst.row(dec().permutationQ().indices().coeff(i)) значение -m.row(i).tail(dimker)
695 Цикл — for(Index i = rank(); i < cols; ++i)
695   Вызывает dst.row(dec().permutationQ().indices().coeff(i)).setZero()
696 Цикл — for(Index k = 0; k < dimker; ++k)
696   Записывает в dst.coeffRef(dec().permutationQ().indices().coeff(rank()+k), k) значение Scalar(1)
```

<a id="sym-1797062"></a>

## Eigen::internal::image_retval::evalTo

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 713 · function

```
void Eigen::internal::image_retval::evalTo(Dest & dst) const
```

AST · строки 713–735

```
715 Объявляет — using std::abs;
716 Если (rank() == 0)
721   Вызывает dst.setZero()
722   Завершает вызов без значения
725 Объявляет — Matrix<Index, Dynamic, 1, 0, MaxSmallDimAtCompileTime, 1> pivots(rank());
726 Объявляет — RealScalar premultiplied_threshold = dec().maxPivot() * dec().threshold();
727 Объявляет — Index p = 0;
728 Цикл — for(Index i = 0; i < dec().nonzeroPivots(); ++i)
729   Если (abs(dec().matrixLU().coeff(i,i)) > premultiplied_threshold)
730     Записывает в pivots.coeffRef(p++) значение i
731 Вызывает eigen_internal_assert(p == rank())
733 Цикл — for(Index i = 0; i < rank(); ++i)
734   Записывает в dst.col(i) значение originalMatrix().col(dec().permutationQ().indices().coeff(pivots.coeff(i)))
```

<a id="sym-1797063"></a>

## Eigen::FullPivLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 745 · function

```
void Eigen::FullPivLU::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 745–788

```
755 Объявляет — const Index rows = this->rows(), cols = this->cols(), nonzero_pivots = this->rank();
758 Объявляет — const Index smalldim = (std::min)(rows, cols);
760 Если (nonzero_pivots == 0)
762   Вызывает dst.setZero()
763   Завершает вызов без значения
766 Объявляет — typename RhsType::PlainObject c(rhs.rows(), rhs.cols());
769 Записывает в c значение permutationP() * rhs
772 Вызывает m_lu.topLeftCorner(smalldim,smalldim) .template triangularView<UnitLower>() .solveInPlace(c.topRows(smalldim))
775 Если (rows>cols)
776   Обновляет c.bottomRows(rows-cols) операцией -= с m_lu.bottomRows(rows-cols) * c.topRows(cols)
779 Вызывает m_lu.topLeftCorner(nonzero_pivots, nonzero_pivots) .template triangularView<Upper>() .solveInPlace(c.topRows(nonzero_pivots))
784 Цикл — for(Index i = 0; i < nonzero_pivots; ++i)
785   Записывает в dst.row(permutationQ().indices().coeff(i)) значение c.row(i)
786 Цикл — for(Index i = nonzero_pivots; i < m_lu.cols(); ++i)
787   Вызывает dst.row(permutationQ().indices().coeff(i)).setZero()
```

<a id="sym-1797064"></a>

## Eigen::FullPivLU::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 792 · function

```
void Eigen::FullPivLU::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 792–840

```
805 Объявляет — const Index rows = this->rows(), cols = this->cols(), nonzero_pivots = this->rank();
807 Объявляет — const Index smalldim = (std::min)(rows, cols);
809 Если (nonzero_pivots == 0)
811   Вызывает dst.setZero()
812   Завершает вызов без значения
815 Объявляет — typename RhsType::PlainObject c(rhs.rows(), rhs.cols());
818 Записывает в c значение permutationQ().inverse() * rhs
821 Вызывает m_lu.topLeftCorner(nonzero_pivots, nonzero_pivots) .template triangularView<Upper>() .transpose() .template conjugateIf<Conjugate>() .solveInPlace(c.topRows(nonzero_pivots))
828 Вызывает m_lu.topLeftCorner(smalldim, smalldim) .template triangularView<UnitLower>() .transpose() .template conjugateIf<Conjugate>() .solveInPlace(c.topRows(smalldim))
835 Объявляет — PermutationPType invp = permutationP().inverse().eval();
836 Цикл — for(Index i = 0; i < smalldim; ++i)
837   Записывает в dst.row(invp.indices().coeff(i)) значение c.row(i)
838 Цикл — for(Index i = smalldim; i < rows; ++i)
839   Вызывает dst.row(invp.indices().coeff(i)).setZero()
```

<a id="sym-1797065"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 853 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename MatrixType::Scalar> &)
```

AST · строки 853–856

```
855 Записывает в dst значение src.nestedExpression().solve(MatrixType::Identity(src.rows(), src.cols()))
```

<a id="sym-1797066"></a>

## Eigen::MatrixBase::fullPivLu

Source/ThirdParty/Eigen/Eigen/src/LU/FullPivLU.h, строка 870 · function

```
const FullPivLU<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::fullPivLu() const
```

AST · строки 870–873

```
872 Возвращает FullPivLU<PlainObject>(eval())
```

<a id="sym-1797067"></a>

## Eigen::internal::compute_inverse::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 26 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse::run(const MatrixType & matrix,ResultType & result)
```

AST · строки 26–29

```
28 Записывает в result значение matrix.partialPivLu().inverse()
```

<a id="sym-1797068"></a>

## Eigen::internal::compute_inverse::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 43 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse::run(const MatrixType & matrix,ResultType & result)
```

AST · строки 43–48

```
45 Операция — typedef typename MatrixType::Scalar Scalar;
46 Объявляет — internal::evaluator<MatrixType> matrixEval(matrix);
47 Записывает в result.coeffRef(0,0) значение Scalar(1) / matrixEval.coeff(0,0)
```

<a id="sym-1797069"></a>

## Eigen::internal::compute_inverse_and_det_with_check::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 55 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_and_det_with_check::run(const MatrixType & matrix,const typename MatrixType::RealScalar & absDeterminantThreshold,ResultType & result,typename ResultType::Scalar & determinant,bool & invertible)
```

AST с фрагментами · строки 55–67

```
63 Объявляет — using std::abs;
64 Записывает в determinant значение matrix.coeff(0,0)
65 Записывает в invertible значение abs(determinant) > absDeterminantThreshold
66 Если (invertible)
66   Обновляет result.coeffRef(0,0) операцией = typename с ResultType::Scalar(1) / determinant
```

<a id="sym-1797070"></a>

## Eigen::internal::compute_inverse_size2_helper

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 76 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_size2_helper(const MatrixType & matrix,const typename ResultType::Scalar & invdet,ResultType & result)
```

AST · строки 76–85

```
80 Объявляет — typename ResultType::Scalar temp = matrix.coeff(0,0);
81 Записывает в result.coeffRef(0,0) значение matrix.coeff(1,1) * invdet
82 Записывает в result.coeffRef(1,0) значение -matrix.coeff(1,0) * invdet
83 Записывает в result.coeffRef(0,1) значение -matrix.coeff(0,1) * invdet
84 Записывает в result.coeffRef(1,1) значение temp * invdet
```

<a id="sym-1797071"></a>

## Eigen::internal::compute_inverse::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 91 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse::run(const MatrixType & matrix,ResultType & result)
```

AST с фрагментами · строки 91–96

```
93 Операция — typedef typename ResultType::Scalar Scalar;
94 Объявляет — const Scalar invdet = typename MatrixType::Scalar(1) / matrix.determinant();
95 Вызывает compute_inverse_size2_helper(matrix, invdet, result)
```

<a id="sym-1797072"></a>

## Eigen::internal::compute_inverse_and_det_with_check::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 103 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_and_det_with_check::run(const MatrixType & matrix,const typename MatrixType::RealScalar & absDeterminantThreshold,ResultType & inverse,typename ResultType::Scalar & determinant,bool & invertible)
```

AST · строки 103–118

```
111 Объявляет — using std::abs;
112 Операция — typedef typename ResultType::Scalar Scalar;
113 Записывает в determinant значение matrix.determinant()
114 Записывает в invertible значение abs(determinant) > absDeterminantThreshold
115 Если (!invertible)
115   Завершает вызов без значения
116 Объявляет — const Scalar invdet = Scalar(1) / determinant;
117 Вызывает compute_inverse_size2_helper(matrix, invdet, inverse)
```

<a id="sym-1797073"></a>

## Eigen::internal::cofactor_3x3

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 127 · function

```
EIGEN_DEVICE_FUNC typename MatrixType::Scalar Eigen::internal::cofactor_3x3(const MatrixType & m)
```

AST · строки 127–137

```
129 Операция — enum { i1 = (i+1) % 3, i2 = (i+2) % 3, j1 = (j+1) % 3, j2 = (j+2) % 3 }
135 Возвращает m.coeff(i1, j1) * m.coeff(i2, j2) - m.coeff(i1, j2) * m.coeff(i2, j1)
```

<a id="sym-1797074"></a>

## Eigen::internal::compute_inverse_size3_helper

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 141 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_size3_helper(const MatrixType & matrix,const typename ResultType::Scalar & invdet,const Matrix<typename ResultType::Scalar,3,1> & cofactors_col0,ResultType & result)
```

AST · строки 141–159

```
148 Операция — typedef typename ResultType::Scalar Scalar;
149 Объявляет — const Scalar c01 = cofactor_3x3<MatrixType,0,1>(matrix) * invdet;
150 Объявляет — const Scalar c11 = cofactor_3x3<MatrixType,1,1>(matrix) * invdet;
151 Объявляет — const Scalar c02 = cofactor_3x3<MatrixType,0,2>(matrix) * invdet;
152 Записывает в result.coeffRef(1,2) значение cofactor_3x3<MatrixType,2,1>(matrix) * invdet
153 Записывает в result.coeffRef(2,1) значение cofactor_3x3<MatrixType,1,2>(matrix) * invdet
154 Записывает в result.coeffRef(2,2) значение cofactor_3x3<MatrixType,2,2>(matrix) * invdet
155 Записывает в result.coeffRef(1,0) значение c01
156 Записывает в result.coeffRef(1,1) значение c11
157 Записывает в result.coeffRef(2,0) значение c02
158 Записывает в result.row(0) значение cofactors_col0 * invdet
```

<a id="sym-1797075"></a>

## Eigen::internal::compute_inverse::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 165 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse::run(const MatrixType & matrix,ResultType & result)
```

AST · строки 165–175

```
167 Операция — typedef typename ResultType::Scalar Scalar;
168 Объявляет — Matrix<typename MatrixType::Scalar,3,1> cofactors_col0;
169 Записывает в cofactors_col0.coeffRef(0) значение cofactor_3x3<MatrixType,0,0>(matrix)
170 Записывает в cofactors_col0.coeffRef(1) значение cofactor_3x3<MatrixType,1,0>(matrix)
171 Записывает в cofactors_col0.coeffRef(2) значение cofactor_3x3<MatrixType,2,0>(matrix)
172 Объявляет — const Scalar det = (cofactors_col0.cwiseProduct(matrix.col(0))).sum();
173 Объявляет — const Scalar invdet = Scalar(1) / det;
174 Вызывает compute_inverse_size3_helper(matrix, invdet, cofactors_col0, result)
```

<a id="sym-1797076"></a>

## Eigen::internal::compute_inverse_and_det_with_check::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 182 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_and_det_with_check::run(const MatrixType & matrix,const typename MatrixType::RealScalar & absDeterminantThreshold,ResultType & inverse,typename ResultType::Scalar & determinant,bool & invertible)
```

AST · строки 182–200

```
190 Операция — typedef typename ResultType::Scalar Scalar;
191 Объявляет — Matrix<Scalar,3,1> cofactors_col0;
192 Записывает в cofactors_col0.coeffRef(0) значение cofactor_3x3<MatrixType,0,0>(matrix)
193 Записывает в cofactors_col0.coeffRef(1) значение cofactor_3x3<MatrixType,1,0>(matrix)
194 Записывает в cofactors_col0.coeffRef(2) значение cofactor_3x3<MatrixType,2,0>(matrix)
195 Записывает в determinant значение (cofactors_col0.cwiseProduct(matrix.col(0))).sum()
196 Записывает в invertible значение Eigen::numext::abs(determinant) > absDeterminantThreshold
197 Если (!invertible)
197   Завершает вызов без значения
198 Объявляет — const Scalar invdet = Scalar(1) / determinant;
199 Вызывает compute_inverse_size3_helper(matrix, invdet, cofactors_col0, inverse)
```

<a id="sym-1797077"></a>

## Eigen::internal::general_det3_helper

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 209 · function

```
EIGEN_DEVICE_FUNC const typename Derived::Scalar Eigen::internal::general_det3_helper(const MatrixBase<Derived> & matrix,int i1,int i2,int i3,int j1,int j2,int j3)
```

AST · строки 209–214

```
212 Возвращает matrix.coeff(i1,j1) * (matrix.coeff(i2,j2) * matrix.coeff(i3,j3) - matrix.coeff(i2,j3) * matrix.coeff(i3,j2))
```

<a id="sym-1797078"></a>

## Eigen::internal::cofactor_4x4

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 218 · function

```
EIGEN_DEVICE_FUNC typename MatrixType::Scalar Eigen::internal::cofactor_4x4(const MatrixType & matrix)
```

AST · строки 218–231

```
220 Операция — enum { i1 = (i+1) % 4, i2 = (i+2) % 4, i3 = (i+3) % 4, j1 = (j+1) % 4, j2 = (j+2) % 4, j3 = (j+3) % 4 }
228 Возвращает general_det3_helper(matrix, i1, i2, i3, j1, j2, j3) + general_det3_helper(matrix, i2, i3, i1, j1, j2, j3) + general_det3_helper(matrix, i3, i1, i2, j1, j2, j3)
```

<a id="sym-1797079"></a>

## Eigen::internal::compute_inverse_size4::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 237 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_size4::run(const MatrixType & matrix,ResultType & result)
```

AST · строки 237–256

```
239 Записывает в result.coeffRef(0,0) значение cofactor_4x4<MatrixType,0,0>(matrix)
240 Записывает в result.coeffRef(1,0) значение -cofactor_4x4<MatrixType,0,1>(matrix)
241 Записывает в result.coeffRef(2,0) значение cofactor_4x4<MatrixType,0,2>(matrix)
242 Записывает в result.coeffRef(3,0) значение -cofactor_4x4<MatrixType,0,3>(matrix)
243 Записывает в result.coeffRef(0,2) значение cofactor_4x4<MatrixType,2,0>(matrix)
244 Записывает в result.coeffRef(1,2) значение -cofactor_4x4<MatrixType,2,1>(matrix)
245 Записывает в result.coeffRef(2,2) значение cofactor_4x4<MatrixType,2,2>(matrix)
246 Записывает в result.coeffRef(3,2) значение -cofactor_4x4<MatrixType,2,3>(matrix)
247 Записывает в result.coeffRef(0,1) значение -cofactor_4x4<MatrixType,1,0>(matrix)
248 Записывает в result.coeffRef(1,1) значение cofactor_4x4<MatrixType,1,1>(matrix)
249 Записывает в result.coeffRef(2,1) значение -cofactor_4x4<MatrixType,1,2>(matrix)
250 Записывает в result.coeffRef(3,1) значение cofactor_4x4<MatrixType,1,3>(matrix)
251 Записывает в result.coeffRef(0,3) значение -cofactor_4x4<MatrixType,3,0>(matrix)
252 Записывает в result.coeffRef(1,3) значение cofactor_4x4<MatrixType,3,1>(matrix)
253 Записывает в result.coeffRef(2,3) значение -cofactor_4x4<MatrixType,3,2>(matrix)
254 Записывает в result.coeffRef(3,3) значение cofactor_4x4<MatrixType,3,3>(matrix)
255 Обновляет result операцией /= с (matrix.col(0).cwiseProduct(result.row(0).transpose())).sum()
```

<a id="sym-1797080"></a>

## Eigen::internal::compute_inverse_and_det_with_check::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 270 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::compute_inverse_and_det_with_check::run(const MatrixType & matrix,const typename MatrixType::RealScalar & absDeterminantThreshold,ResultType & inverse,typename ResultType::Scalar & determinant,bool & invertible)
```

AST · строки 270–288

```
278 Объявляет — using std::abs;
279 Записывает в determinant значение matrix.determinant()
280 Записывает в invertible значение abs(determinant) > absDeterminantThreshold
281 Если (invertible && extract_data(matrix) != extract_data(inverse))
282   Вызывает compute_inverse<MatrixType, ResultType>::run(matrix, inverse)
284 Иначе
284   Если (invertible)
285     Объявляет — MatrixType matrix_t = matrix;
286     Вызывает compute_inverse<MatrixType, ResultType>::run(matrix_t, inverse)
```

<a id="sym-1797081"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 305 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename XprType::Scalar> &)
```

AST · строки 305–323

```
307 Объявляет — Index dstRows = src.rows();
308 Объявляет — Index dstCols = src.cols();
309 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
310   Вызывает dst.resize(dstRows, dstCols)
312 Объявляет — const int Size = EIGEN_PLAIN_ENUM_MIN(XprType::ColsAtCompileTime,DstXprType::ColsAtCompileTime);
313 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(Size)
314 Вызывает eigen_assert(( (Size<=1) || (Size>4) || (extract_data(src.nestedExpression())!=extract_data(dst))) && "Aliasing problem detected in inverse(), you need to do inverse().eval() here.")
317 Операция — typedef typename internal::nested_eval<XprType,XprType::ColsAtCompileTime>::type ActualXprType;
318 Операция — typedef typename internal::remove_all<ActualXprType>::type ActualXprTypeCleanded;
320 Объявляет — ActualXprType actual_xpr(src.nestedExpression());
322 Вызывает compute_inverse<ActualXprTypeCleanded, DstXprType>::run(actual_xpr, dst)
```

<a id="sym-1797082"></a>

## Eigen::MatrixBase::inverse

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 348 · function

```
EIGEN_DEVICE_FUNC const Inverse<Derived> Eigen::MatrixBase::inverse() const
```

AST с фрагментами · строки 348–353

```
350 Вызывает EIGEN_STATIC_ASSERT(!NumTraits<Scalar>::IsInteger,THIS_FUNCTION_IS_NOT_FOR_INTEGER_NUMERIC_TYPES)
351 Вызывает eigen_assert(rows() == cols())
352 Возвращает Inverse<Derived>(derived())
```

<a id="sym-1797083"></a>

## Eigen::MatrixBase::computeInverseAndDetWithCheck

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 377 · function

```
void Eigen::MatrixBase::computeInverseAndDetWithCheck(ResultType & inverse,typename ResultType::Scalar & determinant,bool & invertible,const RealScalar & absDeterminantThreshold) const
```

AST · строки 377–395

```
385 Вызывает eigen_assert(rows() == cols())
388 Операция — typedef typename internal::conditional< RowsAtCompileTime == 2, typename internal::remove_all<typename internal::nested_eval<Derived, 2>::type>::type, PlainObject >::type MatrixType;
393 Вызывает internal::compute_inverse_and_det_with_check<MatrixType, ResultType>::run (derived(), absDeterminantThreshold, inverse, determinant, invertible)
```

<a id="sym-1797084"></a>

## Eigen::MatrixBase::computeInverseWithCheck

Source/ThirdParty/Eigen/Eigen/src/LU/InverseImpl.h, строка 418 · function

```
void Eigen::MatrixBase::computeInverseWithCheck(ResultType & inverse,bool & invertible,const RealScalar & absDeterminantThreshold) const
```

AST · строки 418–428

```
424 Объявляет — Scalar determinant;
426 Вызывает eigen_assert(rows() == cols())
427 Вызывает computeInverseAndDetWithCheck(inverse,determinant,invertible,absDeterminantThreshold)
```

<a id="sym-1797085"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 100 · prototype

```
Eigen::PartialPivLU::PartialPivLU()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797103)

Комментарий исходника

```
\brief Default Constructor.

The default constructor is useful in cases in which the user intends to
perform decompositions via PartialPivLU::compute(const MatrixType&).
```

<a id="sym-1797086"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 108 · prototype

```
Eigen::PartialPivLU::PartialPivLU(Index size)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797104)

Комментарий исходника

```
\brief Default Constructor with memory preallocation

Like the default constructor but with preallocation of the internal data
according to the specified problem \a size.
\sa PartialPivLU()
```

<a id="sym-1797087"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 118 · prototype

```
Eigen::PartialPivLU::PartialPivLU(const EigenBase<InputType> & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797105)

Комментарий исходника

```
Constructor.

\param matrix the matrix of which to compute the LU decomposition.

\warning The matrix should have full rank (e.g. if it's square, it should be invertible).
If you need to deal with non-full rank, use class FullPivLU instead.
```

<a id="sym-1797088"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 128 · prototype

```
Eigen::PartialPivLU::PartialPivLU(EigenBase<InputType> & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797106)

Комментарий исходника

```
Constructor for \link InplaceDecomposition inplace decomposition \endlink

\param matrix the matrix of which to compute the LU decomposition.

\warning The matrix should have full rank (e.g. if it's square, it should be invertible).
If you need to deal with non-full rank, use class FullPivLU instead.
```

<a id="sym-1797089"></a>

## Eigen::PartialPivLU::compute

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 131 · function

```
PartialPivLU & Eigen::PartialPivLU::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 131–135

```
132 Записывает в m_lu значение matrix.derived()
133 Вызывает compute()
134 Возвращает *this
```

<a id="sym-1797090"></a>

## Eigen::PartialPivLU::matrixLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 143 · function

```
const MatrixType & Eigen::PartialPivLU::matrixLU() const
```

Границы Ctags · строки 143–147

```
145 Вызывает eigen_assert(m_isInitialized && "PartialPivLU is not initialized.")
146 Возвращает m_lu
```

<a id="sym-1797091"></a>

## Eigen::PartialPivLU::permutationP

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 151 · function

```
const PermutationType & Eigen::PartialPivLU::permutationP() const
```

Границы Ctags · строки 151–155

```
153 Вызывает eigen_assert(m_isInitialized && "PartialPivLU is not initialized.")
154 Возвращает m_p
```

<a id="sym-1797092"></a>

## Eigen::PartialPivLU::solve

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 177 · prototype

```
const Solve<PartialPivLU,Rhs> Eigen::PartialPivLU::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797093"></a>

## Eigen::PartialPivLU::rcond

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 183 · function

```
RealScalar Eigen::PartialPivLU::rcond() const
```

AST · строки 183–187

```
185 Вызывает eigen_assert(m_isInitialized && "PartialPivLU is not initialized.")
186 Возвращает internal::rcond_estimate_helper(m_l1_norm, *this)
```

<a id="sym-1797094"></a>

## Eigen::PartialPivLU::inverse

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 196 · function

```
const Inverse<PartialPivLU> Eigen::PartialPivLU::inverse() const
```

AST · строки 196–200

```
198 Вызывает eigen_assert(m_isInitialized && "PartialPivLU is not initialized.")
199 Возвращает Inverse<PartialPivLU>(*this)
```

<a id="sym-1797095"></a>

## Eigen::PartialPivLU::determinant

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 215 · prototype

```
Scalar Eigen::PartialPivLU::determinant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797111)

Комментарий исходника

```
\returns the determinant of the matrix of which
*this is the LU decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the LU decomposition has already been computed.

\note For fixed-size matrices of size up to 4, MatrixBase::determinant() offers
      optimized paths.

\warning a determinant can be very big or small, so for matrices
of large enough dimension, there is a risk of overflow/underflow.

\sa MatrixBase::determinant()
```

<a id="sym-1797096"></a>

## Eigen::PartialPivLU::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 217 · prototype

```
MatrixType Eigen::PartialPivLU::reconstructedMatrix() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797112)

<a id="sym-1797097"></a>

## Eigen::PartialPivLU::rows

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 219 · function

```
EIGEN_CONSTEXPR Index Eigen::PartialPivLU::rows() const
```

Возвращает результат m_lu.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–219

```
219 Возвращает m_lu.rows()
```

<a id="sym-1797098"></a>

## Eigen::PartialPivLU::cols

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 220 · function

```
EIGEN_CONSTEXPR Index Eigen::PartialPivLU::cols() const
```

Возвращает результат m_lu.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 220–220

```
220 Возвращает m_lu.cols()
```

<a id="sym-1797099"></a>

## Eigen::PartialPivLU::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 225 · function

```
EIGEN_DEVICE_FUNC void Eigen::PartialPivLU::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 225–241

```
234 Записывает в dst значение permutationP() * rhs
237 Вызывает m_lu.template triangularView<UnitLower>().solveInPlace(dst)
240 Вызывает m_lu.template triangularView<Upper>().solveInPlace(dst)
```

<a id="sym-1797100"></a>

## Eigen::PartialPivLU::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 245 · function

```
EIGEN_DEVICE_FUNC void Eigen::PartialPivLU::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 245–263

```
253 Вызывает eigen_assert(rhs.rows() == m_lu.cols())
256 Записывает в dst значение m_lu.template triangularView<Upper>().transpose() .template conjugateIf<Conjugate>().solve(rhs)
259 Вызывает m_lu.template triangularView<UnitLower>().transpose() .template conjugateIf<Conjugate>().solveInPlace(dst)
262 Записывает в dst значение permutationP().transpose() * dst
```

<a id="sym-1797101"></a>

## Eigen::PartialPivLU::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 268 · function

```
void Eigen::PartialPivLU::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797102"></a>

## Eigen::PartialPivLU::compute

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 273 · prototype

```
void Eigen::PartialPivLU::compute()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797110)

<a id="sym-1797103"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 284 · function

```
Eigen::PartialPivLU::PartialPivLU()
```

AST · строки 284–292

```
285 Инициализирует — : m_lu(), m_p(), m_rowsTranspositions(), m_l1_norm(0), m_det_p(0), m_isInitialized(false)
291 Пустое тело функции.
```

<a id="sym-1797104"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 295 · function

```
Eigen::PartialPivLU::PartialPivLU(Index size)
```

AST · строки 295–303

```
296 Инициализирует — : m_lu(size, size), m_p(size), m_rowsTranspositions(size), m_l1_norm(0), m_det_p(0), m_isInitialized(false)
302 Пустое тело функции.
```

<a id="sym-1797105"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 307 · function

```
Eigen::PartialPivLU::PartialPivLU(const EigenBase<InputType> & matrix)
```

AST · строки 307–316

```
308 Инициализирует — : m_lu(matrix.rows(),matrix.cols()), m_p(matrix.rows()), m_rowsTranspositions(matrix.rows()), m_l1_norm(0), m_det_p(0), m_isInitialized(false)
315 Вызывает compute(matrix.derived())
```

<a id="sym-1797106"></a>

## Eigen::PartialPivLU::PartialPivLU

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 320 · function

```
Eigen::PartialPivLU::PartialPivLU(EigenBase<InputType> & matrix)
```

AST · строки 320–329

```
321 Инициализирует — : m_lu(matrix.derived()), m_p(matrix.rows()), m_rowsTranspositions(matrix.rows()), m_l1_norm(0), m_det_p(0), m_isInitialized(false)
328 Вызывает compute()
```

<a id="sym-1797107"></a>

## Eigen::internal::partial_lu_impl::unblocked_lu

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 358 · function

```
Index Eigen::internal::partial_lu_impl::unblocked_lu(MatrixTypeRef & lu,PivIndex * row_transpositions,PivIndex & nb_transpositions)
```

AST · строки 358–413

```
360 Операция — typedef scalar_score_coeff_op<Scalar> Scoring;
361 Операция — typedef typename Scoring::result_type Score;
362 Объявляет — const Index rows = lu.rows();
363 Объявляет — const Index cols = lu.cols();
364 Объявляет — const Index size = (std::min)(rows,cols);
367 Объявляет — const Index endk = UnBlockedAtCompileTime ? size-1 : size;
368 Записывает в nb_transpositions значение 0
369 Объявляет — Index first_zero_pivot = -1;
370 Цикл — for(Index k = 0; k < endk; ++k)
372   Объявляет — int rrows = internal::convert_index<int>(rows-k-1);
373   Объявляет — int rcols = internal::convert_index<int>(cols-k-1);
375   Объявляет — Index row_of_biggest_in_col;
376   Объявляет — Score biggest_in_corner = lu.col(k).tail(rows-k).unaryExpr(Scoring()).maxCoeff(&row_of_biggest_in_col);
378   Обновляет row_of_biggest_in_col операцией += с k
380   Записывает в row_transpositions[k] значение PivIndex(row_of_biggest_in_col)
382   Если (biggest_in_corner != Score(0))
384     Если (k != row_of_biggest_in_col)
386       Вызывает lu.row(k).swap(lu.row(row_of_biggest_in_col))
387       Операция — ++nb_transpositions
390     Обновляет lu.col(k).tail(fix<RRows>(rrows)) операцией /= с lu.coeff(k,k)
392   Иначе
392     Если (first_zero_pivot==-1)
396       Записывает в first_zero_pivot значение k
399   Если (k<rows-1)
400     Обновляет lu.bottomRightCorner(fix<RRows>(rrows),fix<RCols>(rcols)).noalias() операцией -= с lu.col(k).tail(fix<RRows>(rrows)) * lu.row(k).tail(fix<RCols>(rcols))
404 Если (UnBlockedAtCompileTime)
406   Объявляет — Index k = endk;
407   Записывает в row_transpositions[k] значение PivIndex(k)
408   Если (Scoring()(lu(k, k)) == Score(0) && first_zero_pivot == -1)
409     Записывает в first_zero_pivot значение k
412 Возвращает first_zero_pivot
```

<a id="sym-1797108"></a>

## Eigen::internal::partial_lu_impl::blocked_lu

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 430 · function

```
Index Eigen::internal::partial_lu_impl::blocked_lu(Index rows,Index cols,Scalar * lu_data,Index luStride,PivIndex * row_transpositions,PivIndex & nb_transpositions,Index maxBlockSize=256)
```

AST · строки 430–499

```
432 Объявляет — MatrixTypeRef lu = MatrixType::Map(lu_data,rows, cols, OuterStride<>(luStride));
434 Объявляет — const Index size = (std::min)(rows,cols);
437 Если (UnBlockedAtCompileTime || size<=UnBlockedBound)
439   Возвращает unblocked_lu(lu, row_transpositions, nb_transpositions)
444 Объявляет — Index blockSize;
446 Записывает в blockSize значение size/8
447 Записывает в blockSize значение (blockSize/16)*16
448 Записывает в blockSize значение (std::min)((std::max)(blockSize,Index(8)), maxBlockSize)
451 Записывает в nb_transpositions значение 0
452 Объявляет — Index first_zero_pivot = -1;
453 Цикл — for(Index k = 0; k < size; k+=blockSize)
455   Объявляет — Index bs = (std::min)(size-k,blockSize);
456   Объявляет — Index trows = rows - k - bs;
457   Объявляет — Index tsize = size - k - bs;
463   Объявляет — BlockType A_0 = lu.block(0,0,rows,k);
464   Объявляет — BlockType A_2 = lu.block(0,k+bs,rows,tsize);
465   Объявляет — BlockType A11 = lu.block(k,k,bs,bs);
466   Объявляет — BlockType A12 = lu.block(k,k+bs,bs,tsize);
467   Объявляет — BlockType A21 = lu.block(k+bs,k,trows,bs);
468   Объявляет — BlockType A22 = lu.block(k+bs,k+bs,trows,tsize);
470   Объявляет — PivIndex nb_transpositions_in_panel;
473   Объявляет — Index ret = blocked_lu(trows+bs, bs, &lu.coeffRef(k,k), luStride, row_transpositions+k, nb_transpositions_in_panel, 16);
475   Если (ret>=0 && first_zero_pivot==-1)
476     Записывает в first_zero_pivot значение k+ret
478   Обновляет nb_transpositions операцией += с nb_transpositions_in_panel
480   Цикл — for(Index i=k; i<k+bs; ++i)
482     Объявляет — Index piv = (row_transpositions[i] += internal::convert_index<PivIndex>(k));
483     Вызывает A_0.row(i).swap(A_0.row(piv))
486   Если (trows)
489     Цикл — for(Index i=k;i<k+bs; ++i)
490       Вызывает A_2.row(i).swap(A_2.row(row_transpositions[i]))
493     Вызывает A11.template triangularView<UnitLower>().solveInPlace(A12)
495     Обновляет A22.noalias() операцией -= с A21 * A12
498 Возвращает first_zero_pivot
```

<a id="sym-1797109"></a>

## Eigen::internal::partial_lu_inplace

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 505 · function

```
void Eigen::internal::partial_lu_inplace(MatrixType & lu,TranspositionType & row_transpositions,typename TranspositionType::StorageIndex & nb_transpositions)
```

AST · строки 505–520

```
508 Если (lu.rows() == 0 || lu.cols() == 0)
509   Записывает в nb_transpositions значение 0
510   Завершает вызов без значения
512 Вызывает eigen_assert(lu.cols() == row_transpositions.size())
513 Вызывает eigen_assert(row_transpositions.size() < 2 || (&row_transpositions.coeffRef(1)-&row_transpositions.coeffRef(0)) == 1)
515 Вызывает partial_lu_impl < typename MatrixType::Scalar, MatrixType::Flags&RowMajorBit?RowMajor:ColMajor, typename TranspositionType::StorageIndex, EIGEN_SIZE_MIN_PREFER_FIXED(MatrixType::RowsAtCompileTime,MatrixType::ColsAtCompileTime)> ::blocked_lu(lu.rows(), lu.cols(), &lu.coeffRef(0,0), lu.outerStride(), &row_transpositions.coeffRef(0), nb_transpositions)
```

<a id="sym-1797110"></a>

## Eigen::PartialPivLU::compute

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 525 · function

```
void Eigen::PartialPivLU::compute()
```

AST · строки 525–549

```
527 Вызывает check_template_parameters()
530 Вызывает eigen_assert(m_lu.rows()<NumTraits<int>::highest())
532 Если (m_lu.cols()>0)
533   Записывает в m_l1_norm значение m_lu.cwiseAbs().colwise().sum().maxCoeff()
534 Иначе
535   Записывает в m_l1_norm значение RealScalar(0)
537 Вызывает eigen_assert(m_lu.rows() == m_lu.cols() && "PartialPivLU is only for square (and moreover invertible) matrices")
538 Объявляет — const Index size = m_lu.rows();
540 Вызывает m_rowsTranspositions.resize(size)
542 Объявляет — typename TranspositionType::StorageIndex nb_transpositions;
543 Вызывает internal::partial_lu_inplace(m_lu, m_rowsTranspositions, nb_transpositions)
544 Записывает в m_det_p значение (nb_transpositions%2) ? -1 : 1
546 Записывает в m_p значение m_rowsTranspositions
548 Записывает в m_isInitialized значение true
```

<a id="sym-1797111"></a>

## Eigen::PartialPivLU::determinant

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 552 · function

```
PartialPivLU<MatrixType>::Scalar Eigen::PartialPivLU::determinant() const
```

AST · строки 552–556

```
554 Вызывает eigen_assert(m_isInitialized && "PartialPivLU is not initialized.")
555 Возвращает Scalar(m_det_p) * m_lu.diagonal().prod()
```

<a id="sym-1797112"></a>

## Eigen::PartialPivLU::reconstructedMatrix

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 562 · function

```
MatrixType Eigen::PartialPivLU::reconstructedMatrix() const
```

AST · строки 562–573

```
564 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
566 Объявляет — MatrixType res = m_lu.template triangularView<UnitLower>().toDenseMatrix() * m_lu.template triangularView<Upper>();
570 Записывает в res значение m_p.inverse() * res
572 Возвращает res
```

<a id="sym-1797113"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 585 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename LuType::Scalar> &)
```

AST · строки 585–588

```
587 Записывает в dst значение src.nestedExpression().solve(MatrixType::Identity(src.rows(), src.cols()))
```

<a id="sym-1797114"></a>

## Eigen::MatrixBase::partialPivLu

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 602 · function

```
const PartialPivLU<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::partialPivLu() const
```

AST · строки 602–605

```
604 Возвращает PartialPivLU<PlainObject>(eval())
```

<a id="sym-1797115"></a>

## Eigen::MatrixBase::lu

Source/ThirdParty/Eigen/Eigen/src/LU/PartialPivLU.h, строка 617 · function

```
const PartialPivLU<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::lu() const
```

AST · строки 617–620

```
619 Возвращает PartialPivLU<PlainObject>(eval())
```

<a id="sym-1797116"></a>

## Eigen::internal::compute_inverse_size4::run

Source/ThirdParty/Eigen/Eigen/src/LU/arch/InverseSize4.h, строка 53 · function

```
void Eigen::internal::compute_inverse_size4::run(const MatrixType & mat,ResultType & result)
```

AST · строки 53–161

```
55 Объявляет — ActualMatrixType matrix(mat);
57 Объявляет — const float* data = matrix.data();
58 Объявляет — const Index stride = matrix.innerStride();
59 Объявляет — Packet4f _L1 = ploadt<Packet4f,MatrixAlignment>(data);
60 Объявляет — Packet4f _L2 = ploadt<Packet4f,MatrixAlignment>(data + stride*4);
61 Объявляет — Packet4f _L3 = ploadt<Packet4f,MatrixAlignment>(data + stride*8);
62 Объявляет — Packet4f _L4 = ploadt<Packet4f,MatrixAlignment>(data + stride*12);
67 Объявляет — Packet4f A, B, C, D;
69 Если (!StorageOrdersMatch)
71   Записывает в A значение vec4f_unpacklo(_L1, _L2)
72   Записывает в B значение vec4f_unpacklo(_L3, _L4)
73   Записывает в C значение vec4f_unpackhi(_L1, _L2)
74   Записывает в D значение vec4f_unpackhi(_L3, _L4)
76 Иначе
78   Записывает в A значение vec4f_movelh(_L1, _L2)
79   Записывает в B значение vec4f_movehl(_L2, _L1)
80   Записывает в C значение vec4f_movelh(_L3, _L4)
81   Записывает в D значение vec4f_movehl(_L4, _L3)
84 Объявляет — Packet4f AB, DC;
87 Записывает в AB значение pmul(vec4f_swizzle2(A, A, 3, 3, 0, 0), B)
88 Записывает в AB значение psub(AB, pmul(vec4f_swizzle2(A, A, 1, 1, 2, 2), vec4f_swizzle2(B, B, 2, 3, 0, 1)))
91 Записывает в DC значение pmul(vec4f_swizzle2(D, D, 3, 3, 0, 0), C)
92 Записывает в DC значение psub(DC, pmul(vec4f_swizzle2(D, D, 1, 1, 2, 2), vec4f_swizzle2(C, C, 2, 3, 0, 1)))
95 Объявляет — Packet4f dA, dB, dC, dD;
97 Записывает в dA значение pmul(vec4f_swizzle2(A, A, 3, 3, 1, 1), A)
98 Записывает в dA значение psub(dA, vec4f_movehl(dA, dA))
100 Записывает в dB значение pmul(vec4f_swizzle2(B, B, 3, 3, 1, 1), B)
101 Записывает в dB значение psub(dB, vec4f_movehl(dB, dB))
103 Записывает в dC значение pmul(vec4f_swizzle2(C, C, 3, 3, 1, 1), C)
104 Записывает в dC значение psub(dC, vec4f_movehl(dC, dC))
106 Записывает в dD значение pmul(vec4f_swizzle2(D, D, 3, 3, 1, 1), D)
107 Записывает в dD значение psub(dD, vec4f_movehl(dD, dD))
109 Объявляет — Packet4f d, d1, d2;
111 Записывает в d значение pmul(vec4f_swizzle2(DC, DC, 0, 2, 1, 3), AB)
112 Записывает в d значение padd(d, vec4f_movehl(d, d))
113 Записывает в d значение padd(d, vec4f_swizzle2(d, d, 1, 0, 0, 0))
114 Записывает в d1 значение pmul(dA, dD)
115 Записывает в d2 значение pmul(dB, dC)
118 Объявляет — Packet4f det = vec4f_duplane(psub(padd(d1, d2), d), 0);
121 Объявляет — Packet4f rd = pdiv(pset1<Packet4f>(1.0f), det);
124 Объявляет — Packet4f iA, iB, iC, iD;
127 Записывает в iD значение pmul(vec4f_swizzle2(C, C, 0, 0, 2, 2), vec4f_movelh(AB, AB))
128 Записывает в iD значение padd(iD, pmul(vec4f_swizzle2(C, C, 1, 1, 3, 3), vec4f_movehl(AB, AB)))
129 Записывает в iD значение psub(pmul(D, vec4f_duplane(dA, 0)), iD)
132 Записывает в iA значение pmul(vec4f_swizzle2(B, B, 0, 0, 2, 2), vec4f_movelh(DC, DC))
133 Записывает в iA значение padd(iA, pmul(vec4f_swizzle2(B, B, 1, 1, 3, 3), vec4f_movehl(DC, DC)))
134 Записывает в iA значение psub(pmul(A, vec4f_duplane(dD, 0)), iA)
137 Записывает в iB значение pmul(D, vec4f_swizzle2(AB, AB, 3, 0, 3, 0))
138 Записывает в iB значение psub(iB, pmul(vec4f_swizzle2(D, D, 1, 0, 3, 2), vec4f_swizzle2(AB, AB, 2, 1, 2, 1)))
139 Записывает в iB значение psub(pmul(C, vec4f_duplane(dB, 0)), iB)
142 Записывает в iC значение pmul(A, vec4f_swizzle2(DC, DC, 3, 0, 3, 0))
143 Записывает в iC значение psub(iC, pmul(vec4f_swizzle2(A, A, 1, 0, 3, 2), vec4f_swizzle2(DC, DC, 2, 1, 2, 1)))
144 Записывает в iC значение psub(pmul(B, vec4f_duplane(dC, 0)), iC)
146 Объявляет — const float sign_mask[4] = {0.0f, numext::bit_cast<float>(0x80000000u), numext::bit_cast<float>(0x80000000u), 0.0f};
147 Объявляет — const Packet4f p4f_sign_PNNP = ploadu<Packet4f>(sign_mask);
148 Записывает в rd значение pxor(rd, p4f_sign_PNNP)
149 Записывает в iA значение pmul(iA, rd)
150 Записывает в iB значение pmul(iB, rd)
151 Записывает в iC значение pmul(iC, rd)
152 Записывает в iD значение pmul(iD, rd)
154 Объявляет — Index res_stride = result.outerStride();
155 Объявляет — float *res = result.data();
157 Вызывает pstoret<float, Packet4f, ResultAlignment>(res + 0, vec4f_swizzle2(iA, iB, 3, 1, 3, 1))
158 Вызывает pstoret<float, Packet4f, ResultAlignment>(res + res_stride, vec4f_swizzle2(iA, iB, 2, 0, 2, 0))
159 Вызывает pstoret<float, Packet4f, ResultAlignment>(res + 2 * res_stride, vec4f_swizzle2(iC, iD, 3, 1, 3, 1))
160 Вызывает pstoret<float, Packet4f, ResultAlignment>(res + 3 * res_stride, vec4f_swizzle2(iC, iD, 2, 0, 2, 0))
```

<a id="sym-1797117"></a>

## Eigen::internal::compute_inverse_size4::run

Source/ThirdParty/Eigen/Eigen/src/LU/arch/InverseSize4.h, строка 181 · function

```
void Eigen::internal::compute_inverse_size4::run(const MatrixType & mat,ResultType & result)
```

AST · строки 181–346

```
183 Объявляет — ActualMatrixType matrix(mat);
192 Объявляет — Packet2d A1, A2, B1, B2, C1, C2, D1, D2;
194 Объявляет — const double* data = matrix.data();
195 Объявляет — const Index stride = matrix.innerStride();
196 Если (StorageOrdersMatch)
198   Записывает в A1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*0)
199   Записывает в B1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*2)
200   Записывает в A2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*4)
201   Записывает в B2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*6)
202   Записывает в C1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*8)
203   Записывает в D1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*10)
204   Записывает в C2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*12)
205   Записывает в D2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*14)
207 Иначе
209   Объявляет — Packet2d temp;
210   Записывает в A1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*0)
211   Записывает в C1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*2)
212   Записывает в A2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*4)
213   Записывает в C2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*6)
214   Записывает в temp значение A1
215   Записывает в A1 значение vec2d_unpacklo(A1, A2)
216   Записывает в A2 значение vec2d_unpackhi(temp, A2)
218   Записывает в temp значение C1
219   Записывает в C1 значение vec2d_unpacklo(C1, C2)
220   Записывает в C2 значение vec2d_unpackhi(temp, C2)
222   Записывает в B1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*8)
223   Записывает в D1 значение ploadt<Packet2d,MatrixAlignment>(data + stride*10)
224   Записывает в B2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*12)
225   Записывает в D2 значение ploadt<Packet2d,MatrixAlignment>(data + stride*14)
227   Записывает в temp значение B1
228   Записывает в B1 значение vec2d_unpacklo(B1, B2)
229   Записывает в B2 значение vec2d_unpackhi(temp, B2)
231   Записывает в temp значение D1
232   Записывает в D1 значение vec2d_unpacklo(D1, D2)
233   Записывает в D2 значение vec2d_unpackhi(temp, D2)
237 Объявляет — Packet2d dA, dB, dC, dD;
239 Записывает в dA значение vec2d_swizzle2(A2, A2, 1)
240 Записывает в dA значение pmul(A1, dA)
241 Записывает в dA значение psub(dA, vec2d_duplane(dA, 1))
243 Записывает в dB значение vec2d_swizzle2(B2, B2, 1)
244 Записывает в dB значение pmul(B1, dB)
245 Записывает в dB значение psub(dB, vec2d_duplane(dB, 1))
247 Записывает в dC значение vec2d_swizzle2(C2, C2, 1)
248 Записывает в dC значение pmul(C1, dC)
249 Записывает в dC значение psub(dC, vec2d_duplane(dC, 1))
251 Записывает в dD значение vec2d_swizzle2(D2, D2, 1)
252 Записывает в dD значение pmul(D1, dD)
253 Записывает в dD значение psub(dD, vec2d_duplane(dD, 1))
255 Объявляет — Packet2d DC1, DC2, AB1, AB2;
258 Записывает в AB1 значение pmul(B1, vec2d_duplane(A2, 1))
259 Записывает в AB2 значение pmul(B2, vec2d_duplane(A1, 0))
260 Записывает в AB1 значение psub(AB1, pmul(B2, vec2d_duplane(A1, 1)))
261 Записывает в AB2 значение psub(AB2, pmul(B1, vec2d_duplane(A2, 0)))
264 Записывает в DC1 значение pmul(C1, vec2d_duplane(D2, 1))
265 Записывает в DC2 значение pmul(C2, vec2d_duplane(D1, 0))
266 Записывает в DC1 значение psub(DC1, pmul(C2, vec2d_duplane(D1, 1)))
267 Записывает в DC2 значение psub(DC2, pmul(C1, vec2d_duplane(D2, 0)))
269 Объявляет — Packet2d d1, d2;
272 Объявляет — Packet2d det;
275 Объявляет — Packet2d rd;
277 Записывает в d1 значение pmul(AB1, vec2d_swizzle2(DC1, DC2, 0))
278 Записывает в d2 значение pmul(AB2, vec2d_swizzle2(DC1, DC2, 3))
279 Записывает в rd значение padd(d1, d2)
280 Записывает в rd значение padd(rd, vec2d_duplane(rd, 1))
282 Записывает в d1 значение pmul(dA, dD)
283 Записывает в d2 значение pmul(dB, dC)
285 Записывает в det значение padd(d1, d2)
286 Записывает в det значение psub(det, rd)
287 Записывает в det значение vec2d_duplane(det, 0)
288 Записывает в rd значение pdiv(pset1<Packet2d>(1.0), det)
291 Объявляет — Packet2d iA1, iA2, iB1, iB2, iC1, iC2, iD1, iD2;
294 Записывает в iD1 значение pmul(AB1, vec2d_duplane(C1, 0))
295 Записывает в iD2 значение pmul(AB1, vec2d_duplane(C2, 0))
296 Записывает в iD1 значение padd(iD1, pmul(AB2, vec2d_duplane(C1, 1)))
297 Записывает в iD2 значение padd(iD2, pmul(AB2, vec2d_duplane(C2, 1)))
298 Записывает в dA значение vec2d_duplane(dA, 0)
299 Записывает в iD1 значение psub(pmul(D1, dA), iD1)
300 Записывает в iD2 значение psub(pmul(D2, dA), iD2)
303 Записывает в iA1 значение pmul(DC1, vec2d_duplane(B1, 0))
304 Записывает в iA2 значение pmul(DC1, vec2d_duplane(B2, 0))
305 Записывает в iA1 значение padd(iA1, pmul(DC2, vec2d_duplane(B1, 1)))
306 Записывает в iA2 значение padd(iA2, pmul(DC2, vec2d_duplane(B2, 1)))
307 Записывает в dD значение vec2d_duplane(dD, 0)
308 Записывает в iA1 значение psub(pmul(A1, dD), iA1)
309 Записывает в iA2 значение psub(pmul(A2, dD), iA2)
312 Записывает в iB1 значение pmul(D1, vec2d_swizzle2(AB2, AB1, 1))
313 Записывает в iB2 значение pmul(D2, vec2d_swizzle2(AB2, AB1, 1))
314 Записывает в iB1 значение psub(iB1, pmul(vec2d_swizzle2(D1, D1, 1), vec2d_swizzle2(AB2, AB1, 2)))
315 Записывает в iB2 значение psub(iB2, pmul(vec2d_swizzle2(D2, D2, 1), vec2d_swizzle2(AB2, AB1, 2)))
316 Записывает в dB значение vec2d_duplane(dB, 0)
317 Записывает в iB1 значение psub(pmul(C1, dB), iB1)
318 Записывает в iB2 значение psub(pmul(C2, dB), iB2)
321 Записывает в iC1 значение pmul(A1, vec2d_swizzle2(DC2, DC1, 1))
322 Записывает в iC2 значение pmul(A2, vec2d_swizzle2(DC2, DC1, 1))
323 Записывает в iC1 значение psub(iC1, pmul(vec2d_swizzle2(A1, A1, 1), vec2d_swizzle2(DC2, DC1, 2)))
324 Записывает в iC2 значение psub(iC2, pmul(vec2d_swizzle2(A2, A2, 1), vec2d_swizzle2(DC2, DC1, 2)))
325 Записывает в dC значение vec2d_duplane(dC, 0)
326 Записывает в iC1 значение psub(pmul(B1, dC), iC1)
327 Записывает в iC2 значение psub(pmul(B2, dC), iC2)
329 Объявляет — const double sign_mask1[2] = {0.0, numext::bit_cast<double>(0x8000000000000000ull)};
330 Объявляет — const double sign_mask2[2] = {numext::bit_cast<double>(0x8000000000000000ull), 0.0};
331 Объявляет — const Packet2d sign_PN = ploadu<Packet2d>(sign_mask1);
332 Объявляет — const Packet2d sign_NP = ploadu<Packet2d>(sign_mask2);
333 Записывает в d1 значение pxor(rd, sign_PN)
334 Записывает в d2 значение pxor(rd, sign_NP)
336 Объявляет — Index res_stride = result.outerStride();
337 Объявляет — double *res = result.data();
338 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + 0, pmul(vec2d_swizzle2(iA2, iA1, 3), d1))
339 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + res_stride, pmul(vec2d_swizzle2(iA2, iA1, 0), d2))
340 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + 2, pmul(vec2d_swizzle2(iB2, iB1, 3), d1))
341 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + res_stride + 2, pmul(vec2d_swizzle2(iB2, iB1, 0), d2))
342 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + 2 * res_stride, pmul(vec2d_swizzle2(iC2, iC1, 3), d1))
343 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + 3 * res_stride, pmul(vec2d_swizzle2(iC2, iC1, 0), d2))
344 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + 2 * res_stride + 2, pmul(vec2d_swizzle2(iD2, iD1, 3), d1))
345 Вызывает pstoret<double, Packet2d, ResultAlignment>(res + 3 * res_stride + 2, pmul(vec2d_swizzle2(iD2, iD1, 0), d2))
```

<a id="sym-1797118"></a>

## Eigen::MetisOrdering::get_symmetrized_graph

Source/ThirdParty/Eigen/Eigen/src/MetisSupport/MetisSupport.h, строка 29 · function

```
void Eigen::MetisOrdering::get_symmetrized_graph(const MatrixType & A)
```

AST · строки 29–100

```
31 Объявляет — Index m = A.cols();
32 Вызывает eigen_assert((A.rows() == A.cols()) && "ONLY FOR SQUARED MATRICES")
34 Объявляет — MatrixType At = A.transpose();
36 Объявляет — Index TotNz = 0;
37 Объявляет — IndexVector visited(m);
38 Вызывает visited.setConstant(-1)
39 Цикл — for (StorageIndex j = 0; j < m; j++)
42   Записывает в visited(j) значение j
44   Цикл — for (typename MatrixType::InnerIterator it(A, j); it; ++it)
46     Объявляет — Index idx = it.index();
47     Если (visited(idx) != j )
49       Записывает в visited(idx) значение j
50       Операция — ++TotNz
54   Цикл — for (typename MatrixType::InnerIterator it(At, j); it; ++it)
56     Объявляет — Index idx = it.index();
57     Если (visited(idx) != j)
59       Записывает в visited(idx) значение j
60       Операция — ++TotNz
65 Вызывает m_indexPtr.resize(m+1)
66 Вызывает m_innerIndices.resize(TotNz)
69 Вызывает visited.setConstant(-1)
70 Объявляет — StorageIndex CurNz = 0;
71 Цикл — for (StorageIndex j = 0; j < m; j++)
73   Записывает в m_indexPtr(j) значение CurNz
75   Записывает в visited(j) значение j
77   Цикл — for (typename MatrixType::InnerIterator it(A,j); it; ++it)
79     Объявляет — StorageIndex idx = it.index();
80     Если (visited(idx) != j )
82       Записывает в visited(idx) значение j
83       Записывает в m_innerIndices(CurNz) значение idx
84       Операция — CurNz++
88   Цикл — for (typename MatrixType::InnerIterator it(At, j); it; ++it)
90     Объявляет — StorageIndex idx = it.index();
91     Если (visited(idx) != j)
93       Записывает в visited(idx) значение j
94       Записывает в m_innerIndices(CurNz) значение idx
95       Операция — ++CurNz
99 Записывает в m_indexPtr(m) значение CurNz
```

<a id="sym-1797119"></a>

## Eigen::MetisOrdering::operator () 

Source/ThirdParty/Eigen/Eigen/src/MetisSupport/MetisSupport.h, строка 103 · function

```
void Eigen::MetisOrdering::operator () (const MatrixType & A,PermutationType & matperm)
```

AST · строки 103–129

```
105 Объявляет — StorageIndex m = internal::convert_index<StorageIndex>(A.cols());
106 Объявляет — IndexVector perm(m),iperm(m);
108 Вызывает get_symmetrized_graph(A)
109 Объявляет — int output_error;
112 Записывает в output_error значение METIS_NodeND(&m, m_indexPtr.data(), m_innerIndices.data(), NULL, NULL, perm.data(), iperm.data())
114 Если (output_error != METIS_OK)
117   Операция — std::cerr << "ERROR WHILE CALLING THE METIS PACKAGE \n"
118   Завершает вызов без значения
125 Вызывает matperm.resize(m)
126 Цикл — for (int j = 0; j < m; j++)
127   Записывает в matperm.indices()(iperm(j)) значение j
```

<a id="sym-1797120"></a>

## Eigen::internal::amd_flip

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 28 · function

```
T Eigen::internal::amd_flip(const T & i)
```

AST · строки 28–28

```
28 Возвращает -i-2
```

<a id="sym-1797121"></a>

## Eigen::internal::amd_unflip

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 29 · function

```
T Eigen::internal::amd_unflip(const T & i)
```

AST · строки 29–29

```
29 Возвращает i<0 ? amd_flip(i) : i
```

<a id="sym-1797122"></a>

## Eigen::internal::amd_marked

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 30 · function

```
bool Eigen::internal::amd_marked(const T0 * w,const T1 & j)
```

AST · строки 30–30

```
30 Возвращает w[j]<0
```

<a id="sym-1797123"></a>

## Eigen::internal::amd_mark

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 31 · function

```
void Eigen::internal::amd_mark(const T0 * w,const T1 & j)
```

AST · строки 31–31

```
31 Возвращает w[j] = amd_flip(w[j])
```

<a id="sym-1797124"></a>

## Eigen::internal::cs_wclear

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 35 · function

```
StorageIndex Eigen::internal::cs_wclear(StorageIndex mark,StorageIndex lemax,StorageIndex * w,StorageIndex n)
```

AST · строки 35–46

```
37 Объявляет — StorageIndex k;
38 Если (mark < 2 || (mark + lemax < 0))
40   Цикл — for(k = 0; k < n; k++)
41     Если (w[k] != 0)
42       Записывает в w[k] значение 1
43   Записывает в mark значение 2
45 Возвращает (mark)
```

<a id="sym-1797125"></a>

## Eigen::internal::cs_tdfs

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 50 · function

```
StorageIndex Eigen::internal::cs_tdfs(StorageIndex j,StorageIndex k,StorageIndex * head,const StorageIndex * next,StorageIndex * post,StorageIndex * stack)
```

AST · строки 50–71

```
52 Объявляет — StorageIndex i, p, top = 0;
53 Если (!head || !next || !post || !stack)
53   Возвращает (-1)
54 Записывает в stack[0] значение j
55 Цикл с условием — while (top >= 0) /* while (stack is not empty) */
57   Записывает в p значение stack[top]
58   Записывает в i значение head[p]
59   Если (i == -1)
61     Операция — top--
62     Записывает в post[k++] значение p
64   Иначе
66     Записывает в head[p] значение next[i]
67     Записывает в stack[++top] значение i
70 Возвращает k
```

<a id="sym-1797126"></a>

## Eigen::internal::minimum_degree_ordering

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Amd.h, строка 84 · function

```
void Eigen::internal::minimum_degree_ordering(SparseMatrix<Scalar,ColMajor,StorageIndex> & C,PermutationMatrix<Dynamic,Dynamic,StorageIndex> & perm)
```

AST · строки 84–429

```
86 Объявляет — using std::sqrt;
88 Объявляет — StorageIndex d, dk, dext, lemax = 0, e, elenk, eln, i, j, k, k1, k2, k3, jlast, ln, dense, nzmax, mindeg = 0, nvi, nvj, nvk, mark, wnvi, ok, nel = 0, p, p1, p2, p3, p4, pj, pk, pk1, pk2, pn, q, t, h;
92 Объявляет — StorageIndex n = StorageIndex(C.cols());
93 Записывает в dense значение std::max<StorageIndex> (16, StorageIndex(10 * sqrt(double(n))))
94 Записывает в dense значение (std::min)(n-2, dense)
96 Объявляет — StorageIndex cnz = StorageIndex(C.nonZeros());
97 Вызывает perm.resize(n+1)
98 Записывает в t значение cnz + cnz/5 + 2*n
99 Вызывает C.resizeNonZeros(t)
102 Вызывает ei_declare_aligned_stack_constructed_variable(StorageIndex,W,8*(n+1),0)
103 Объявляет — StorageIndex* len = W;
104 Объявляет — StorageIndex* nv = W + (n+1);
105 Объявляет — StorageIndex* next = W + 2*(n+1);
106 Объявляет — StorageIndex* head = W + 3*(n+1);
107 Объявляет — StorageIndex* elen = W + 4*(n+1);
108 Объявляет — StorageIndex* degree = W + 5*(n+1);
109 Объявляет — StorageIndex* w = W + 6*(n+1);
110 Объявляет — StorageIndex* hhead = W + 7*(n+1);
111 Объявляет — StorageIndex* last = perm.indices().data();
114 Объявляет — StorageIndex* Cp = C.outerIndexPtr();
115 Объявляет — StorageIndex* Ci = C.innerIndexPtr();
116 Цикл — for(k = 0; k < n; k++)
117   Записывает в len[k] значение Cp[k+1] - Cp[k]
118 Записывает в len[n] значение 0
119 Записывает в nzmax значение t
121 Цикл — for(i = 0; i <= n; i++)
123   Записывает в head[i] значение -1
124   Записывает в last[i] значение -1
125   Записывает в next[i] значение -1
126   Записывает в hhead[i] значение -1
127   Записывает в nv[i] значение 1
128   Записывает в w[i] значение 1
129   Записывает в elen[i] значение 0
130   Записывает в degree[i] значение len[i]
132 Записывает в mark значение internal::cs_wclear<StorageIndex>(0, 0, w, n)
135 Цикл — for(i = 0; i < n; i++)
137   Объявляет — bool has_diag = false;
138   Цикл — for(p = Cp[i]; p<Cp[i+1]; ++p)
139     Если (Ci[p]==i)
141       Записывает в has_diag значение true
142       Выходит из ближайшего цикла или switch — break;
145   Записывает в d значение degree[i]
146   Если (d == 1 && has_diag)
148     Записывает в elen[i] значение -2
149     Операция — nel++
150     Записывает в Cp[i] значение -1
151     Записывает в w[i] значение 0
153   Иначе
153     Если (d > dense || !has_diag)
155       Записывает в nv[i] значение 0
156       Записывает в elen[i] значение -1
157       Операция — nel++
158       Записывает в Cp[i] значение amd_flip (n)
159       Операция — nv[n]++
161     Иначе
163       Если (head[d] != -1)
163         Записывает в last[head[d]] значение i
164       Записывает в next[i] значение head[d]
165       Записывает в head[d] значение i
169 Записывает в elen[n] значение -2
170 Записывает в Cp[n] значение -1
171 Записывает в w[n] значение 0
173 Цикл с условием — while (nel < n) /* while (selecting pivots) do */
176   Цикл — for(k = -1; mindeg < n && (k = head[mindeg]) == -1; mindeg++)
177   Если (next[k] != -1)
177     Записывает в last[next[k]] значение -1
178   Записывает в head[mindeg] значение next[k]
179   Записывает в elenk значение elen[k]
180   Записывает в nvk значение nv[k]
181   Обновляет nel операцией += с nvk
184   Если (elenk > 0 && cnz + mindeg >= nzmax)
186     Цикл — for(j = 0; j < n; j++)
188       Если ((p = Cp[j]) >= 0)
190         Записывает в Cp[j] значение Ci[p]
191         Записывает в Ci[p] значение amd_flip (j)
194     Цикл — for(q = 0, p = 0; p < cnz; ) /* scan all of memory */
196       Если ((j = amd_flip (Ci[p++])) >= 0)
198         Записывает в Ci[q] значение Cp[j]
199         Записывает в Cp[j] значение q++
200         Цикл — for(k3 = 0; k3 < len[j]-1; k3++)
200           Записывает в Ci[q++] значение Ci[p++]
203     Записывает в cnz значение q
207   Записывает в dk значение 0
208   Записывает в nv[k] значение -nvk
209   Записывает в p значение Cp[k]
210   Записывает в pk1 значение (elenk == 0) ? p : cnz
211   Записывает в pk2 значение pk1
212   Цикл — for(k1 = 1; k1 <= elenk + 1; k1++)
214     Если (k1 > elenk)
216       Записывает в e значение k
217       Записывает в pj значение p
218       Записывает в ln значение len[k] - elenk
220     Иначе
222       Записывает в e значение Ci[p++]
223       Записывает в pj значение Cp[e]
224       Записывает в ln значение len[e]
226     Цикл — for(k2 = 1; k2 <= ln; k2++)
228       Записывает в i значение Ci[pj++]
229       Если ((nvi = nv[i]) <= 0)
229         Переходит к следующей итерации — continue;
230       Обновляет dk операцией += с nvi
231       Записывает в nv[i] значение -nvi
232       Записывает в Ci[pk2++] значение i
233       Если (next[i] != -1)
233         Записывает в last[next[i]] значение last[i]
234       Если (last[i] != -1)
236         Записывает в next[last[i]] значение next[i]
238       Иначе
240         Записывает в head[degree[i]] значение next[i]
243     Если (e != k)
245       Записывает в Cp[e] значение amd_flip (k)
246       Записывает в w[e] значение 0
249   Если (elenk != 0)
249     Записывает в cnz значение pk2
250   Записывает в degree[k] значение dk
251   Записывает в Cp[k] значение pk1
252   Записывает в len[k] значение pk2 - pk1
253   Записывает в elen[k] значение -2
256   Записывает в mark значение internal::cs_wclear<StorageIndex>(mark, lemax, w, n)
257   Цикл — for(pk = pk1; pk < pk2; pk++) /* scan 1: find |Le\Lk| */
259     Записывает в i значение Ci[pk]
260     Если ((eln = elen[i]) <= 0)
260       Переходит к следующей итерации — continue;
261     Записывает в nvi значение -nv[i]
262     Записывает в wnvi значение mark - nvi
263     Цикл — for(p = Cp[i]; p <= Cp[i] + eln - 1; p++) /* scan Ei */
265       Записывает в e значение Ci[p]
266       Если (w[e] >= mark)
268         Обновляет w[e] операцией -= с nvi
270       Иначе
270         Если (w[e] != 0)
272           Записывает в w[e] значение degree[e] + wnvi
278   Цикл — for(pk = pk1; pk < pk2; pk++) /* scan2: degree update */
280     Записывает в i значение Ci[pk]
281     Записывает в p1 значение Cp[i]
282     Записывает в p2 значение p1 + elen[i] - 1
283     Записывает в pn значение p1
284     Цикл — for(h = 0, d = 0, p = p1; p <= p2; p++) /* scan Ei */
286       Записывает в e значение Ci[p]
287       Если (w[e] != 0)
289         Записывает в dext значение w[e] - mark
290         Если (dext > 0)
292           Обновляет d операцией += с dext
293           Записывает в Ci[pn++] значение e
294           Обновляет h операцией += с e
296         Иначе
298           Записывает в Cp[e] значение amd_flip (k)
299           Записывает в w[e] значение 0
303     Записывает в elen[i] значение pn - p1 + 1
304     Записывает в p3 значение pn
305     Записывает в p4 значение p1 + len[i]
306     Цикл — for(p = p2 + 1; p < p4; p++) /* prune edges in Ai */
308       Записывает в j значение Ci[p]
309       Если ((nvj = nv[j]) <= 0)
309         Переходит к следующей итерации — continue;
310       Обновляет d операцией += с nvj
311       Записывает в Ci[pn++] значение j
312       Обновляет h операцией += с j
314     Если (d == 0)
316       Записывает в Cp[i] значение amd_flip (k)
317       Записывает в nvi значение -nv[i]
318       Обновляет dk операцией -= с nvi
319       Обновляет nvk операцией += с nvi
320       Обновляет nel операцией += с nvi
321       Записывает в nv[i] значение 0
322       Записывает в elen[i] значение -1
324     Иначе
326       Записывает в degree[i] значение std::min<StorageIndex> (degree[i], d)
327       Записывает в Ci[pn] значение Ci[p3]
328       Записывает в Ci[p3] значение Ci[p1]
329       Записывает в Ci[p1] значение k
330       Записывает в len[i] значение pn - p1 + 1
331       Обновляет h операцией %= с n
332       Записывает в next[i] значение hhead[h]
333       Записывает в hhead[h] значение i
334       Записывает в last[i] значение h
337   Записывает в degree[k] значение dk
338   Записывает в lemax значение std::max<StorageIndex>(lemax, dk)
339   Записывает в mark значение internal::cs_wclear<StorageIndex>(mark+lemax, lemax, w, n)
342   Цикл — for(pk = pk1; pk < pk2; pk++)
344     Записывает в i значение Ci[pk]
345     Если (nv[i] >= 0)
345       Переходит к следующей итерации — continue;
346     Записывает в h значение last[i]
347     Записывает в i значение hhead[h]
348     Записывает в hhead[h] значение -1
349     Цикл — for(; i != -1 && next[i] != -1; i = next[i], mark++)
351       Записывает в ln значение len[i]
352       Записывает в eln значение elen[i]
353       Цикл — for(p = Cp[i]+1; p <= Cp[i] + ln-1; p++)
353         Записывает в w[Ci[p]] значение mark
354       Записывает в jlast значение i
355       Цикл — for(j = next[i]; j != -1; ) /* compare i with all j */
357         Записывает в ok значение (len[j] == ln) && (elen[j] == eln)
358         Цикл — for(p = Cp[j] + 1; ok && p <= Cp[j] + ln - 1; p++)
360           Если (w[Ci[p]] != mark)
360             Записывает в ok значение 0
362         Если (ok)
364           Записывает в Cp[j] значение amd_flip (i)
365           Обновляет nv[i] операцией += с nv[j]
366           Записывает в nv[j] значение 0
367           Записывает в elen[j] значение -1
368           Записывает в j значение next[j]
369           Записывает в next[jlast] значение j
371         Иначе
373           Записывает в jlast значение j
374           Записывает в j значение next[j]
381   Цикл — for(p = pk1, pk = pk1; pk < pk2; pk++) /* finalize Lk */
383     Записывает в i значение Ci[pk]
384     Если ((nvi = -nv[i]) <= 0)
384       Переходит к следующей итерации — continue;
385     Записывает в nv[i] значение nvi
386     Записывает в d значение degree[i] + dk - nvi
387     Записывает в d значение std::min<StorageIndex> (d, n - nel - nvi)
388     Если (head[d] != -1)
388       Записывает в last[head[d]] значение i
389     Записывает в next[i] значение head[d]
390     Записывает в last[i] значение -1
391     Записывает в head[d] значение i
392     Записывает в mindeg значение std::min<StorageIndex> (mindeg, d)
393     Записывает в degree[i] значение d
394     Записывает в Ci[p++] значение i
396   Записывает в nv[k] значение nvk
397   Если ((len[k] = p-pk1) == 0)
399     Записывает в Cp[k] значение -1
400     Записывает в w[k] значение 0
402   Если (elenk != 0)
402     Записывает в cnz значение p
406 Цикл — for(i = 0; i < n; i++)
406   Записывает в Cp[i] значение amd_flip (Cp[i])
407 Цикл — for(j = 0; j <= n; j++)
407   Записывает в head[j] значение -1
408 Цикл — for(j = n; j >= 0; j--) /* place unordered nodes in lists */
410   Если (nv[j] > 0)
410     Переходит к следующей итерации — continue;
411   Записывает в next[j] значение head[Cp[j]]
412   Записывает в head[Cp[j]] значение j
414 Цикл — for(e = n; e >= 0; e--) /* place elements in lists */
416   Если (nv[e] <= 0)
416     Переходит к следующей итерации — continue;
417   Если (Cp[e] != -1)
419     Записывает в next[e] значение head[Cp[e]]
420     Записывает в head[Cp[e]] значение e
423 Цикл — for(k = 0, i = 0; i <= n; i++) /* postorder the assembly tree */
425   Если (Cp[i] == -1)
425     Записывает в k значение internal::cs_tdfs<StorageIndex>(i, k, head, next, perm.indices().data(), w)
428 Вызывает perm.indices().conservativeResize(n)
```

<a id="sym-1797127"></a>

## internal::Colamd::ones_complement

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 111 · function

```
IndexType internal::Colamd::ones_complement(const IndexType r)
```

AST · строки 111–113

```
112 Возвращает (-(r)-1)
```

<a id="sym-1797128"></a>

## internal::Colamd::ColStructure::is_dead

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 167 · function

```
bool internal::Colamd::ColStructure::is_dead() const
```

Результат определяет оператор < для левого операнда start и правого операнда Alive.

AST · строки 167–167

```
167 Возвращает start < Alive
```

<a id="sym-1797129"></a>

## internal::Colamd::ColStructure::is_alive

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 169 · function

```
bool internal::Colamd::ColStructure::is_alive() const
```

Результат определяет оператор >= для левого операнда start и правого операнда Alive.

AST · строки 169–169

```
169 Возвращает start >= Alive
```

<a id="sym-1797130"></a>

## internal::Colamd::ColStructure::is_dead_principal

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 171 · function

```
bool internal::Colamd::ColStructure::is_dead_principal() const
```

Результат определяет оператор == для левого операнда start и правого операнда DeadPrincipal.

AST · строки 171–171

```
171 Возвращает start == DeadPrincipal
```

<a id="sym-1797131"></a>

## internal::Colamd::ColStructure::kill_principal

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 173 · function

```
void internal::Colamd::ColStructure::kill_principal()
```

Выполняет присваивание start из DeadPrincipal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в start значение DeadPrincipal
```

<a id="sym-1797132"></a>

## internal::Colamd::ColStructure::kill_non_principal

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 175 · function

```
void internal::Colamd::ColStructure::kill_non_principal()
```

Выполняет присваивание start из DeadNonPrincipal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в start значение DeadNonPrincipal
```

<a id="sym-1797133"></a>

## internal::Colamd::RowStructure::is_dead

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 195 · function

```
bool internal::Colamd::RowStructure::is_dead() const
```

Результат определяет оператор < для левого операнда shared2.mark и правого операнда Alive.

AST · строки 195–195

```
195 Возвращает shared2.mark < Alive
```

<a id="sym-1797134"></a>

## internal::Colamd::RowStructure::is_alive

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 197 · function

```
bool internal::Colamd::RowStructure::is_alive() const
```

Результат определяет оператор >= для левого операнда shared2.mark и правого операнда Alive.

AST · строки 197–197

```
197 Возвращает shared2.mark >= Alive
```

<a id="sym-1797135"></a>

## internal::Colamd::RowStructure::kill

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 199 · function

```
void internal::Colamd::RowStructure::kill()
```

Выполняет присваивание shared2.mark из Dead. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–199

```
199 Записывает в shared2.mark значение Dead
```

<a id="sym-1797136"></a>

## internal::Colamd::colamd_c

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 222 · function

```
IndexType internal::Colamd::colamd_c(IndexType n_col)
```

AST · строки 222–223

```
223 Возвращает IndexType( ((n_col) + 1) * sizeof (ColStructure<IndexType>) / sizeof (IndexType) )
```

<a id="sym-1797137"></a>

## internal::Colamd::colamd_r

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 226 · function

```
IndexType internal::Colamd::colamd_r(IndexType n_row)
```

AST · строки 226–227

```
227 Возвращает IndexType(((n_row) + 1) * sizeof (RowStructure<IndexType>) / sizeof (IndexType))
```

<a id="sym-1797138"></a>

## internal::Colamd::init_rows_cols

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 231 · prototype

```
IndexType internal::Colamd::init_rows_cols(IndexType n_row,IndexType n_col,RowStructure<IndexType> Row[],ColStructure<IndexType> col[],IndexType A[],IndexType p[],IndexType stats[NStats])
```

Комментарий исходника

```
Prototypes of non-user callable routines
```

<a id="sym-1797139"></a>

## internal::Colamd::init_scoring

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 234 · prototype

```
void internal::Colamd::init_scoring(IndexType n_row,IndexType n_col,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType head[],double knobs[NKnobs],IndexType * p_n_row2,IndexType * p_n_col2,IndexType * p_max_deg)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797149)

<a id="sym-1797140"></a>

## internal::Colamd::find_ordering

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 237 · prototype

```
IndexType internal::Colamd::find_ordering(IndexType n_row,IndexType n_col,IndexType Alen,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType head[],IndexType n_col2,IndexType max_deg,IndexType pfree)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797150)

<a id="sym-1797141"></a>

## internal::Colamd::order_children

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 240 · prototype

```
void internal::Colamd::order_children(IndexType n_col,ColStructure<IndexType> Col[],IndexType p[])
```

[Разбор связанной реализации](symbols-1798.md#sym-1797151)

<a id="sym-1797142"></a>

## internal::Colamd::detect_super_cols

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 243 · prototype

```
void internal::Colamd::detect_super_cols(ColStructure<IndexType> Col[],IndexType A[],IndexType head[],IndexType row_start,IndexType row_length)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797152)

<a id="sym-1797143"></a>

## internal::Colamd::garbage_collection

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 246 · prototype

```
IndexType internal::Colamd::garbage_collection(IndexType n_row,IndexType n_col,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType * pfree)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797153)

<a id="sym-1797144"></a>

## internal::Colamd::clear_mark

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 249 · prototype

```
IndexType internal::Colamd::clear_mark(IndexType n_row,RowStructure<IndexType> Row[])
```

[Разбор связанной реализации](symbols-1798.md#sym-1797154)

<a id="sym-1797145"></a>

## internal::Colamd::recommended

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 277 · function

```
IndexType internal::Colamd::recommended(IndexType nnz,IndexType n_row,IndexType n_col)
```

AST · строки 277–283

```
279 Если ((nnz) < 0 || (n_row) < 0 || (n_col) < 0)
280   Возвращает (-1)
281 Иначе
282   Возвращает (2 * (nnz) + colamd_c (n_col) + colamd_r (n_row) + (n_col) + ((nnz) / 5))
```

<a id="sym-1797146"></a>

## internal::Colamd::set_defaults

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 306 · function

```
void internal::Colamd::set_defaults(double knobs[NKnobs])
```

AST · строки 306–322

```
310 Объявляет — int i ;
312 Если (!knobs)
314   Завершает вызов без значения
316 Цикл — for (i = 0 ; i < NKnobs ; i++)
318   Записывает в knobs [i] значение 0
320 Записывает в knobs [Colamd::DenseRow] значение 0.5
321 Записывает в knobs [Colamd::DenseCol] значение 0.5
```

<a id="sym-1797147"></a>

## internal::Colamd::compute_ordering

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 342 · function

```
bool internal::Colamd::compute_ordering(IndexType n_row,IndexType n_col,IndexType Alen,IndexType * A,IndexType * p,double knobs[NKnobs],IndexType stats[NStats])
```

AST · строки 342–480

```
346 Объявляет — IndexType i ;
347 Объявляет — IndexType nnz ;
348 Объявляет — IndexType Row_size ;
349 Объявляет — IndexType Col_size ;
350 Объявляет — IndexType need ;
351 Объявляет — Colamd::RowStructure<IndexType> *Row ;
352 Объявляет — Colamd::ColStructure<IndexType> *Col ;
353 Объявляет — IndexType n_col2 ;
354 Объявляет — IndexType n_row2 ;
355 Объявляет — IndexType ngarbage ;
356 Объявляет — IndexType max_deg ;
357 Объявляет — double default_knobs [NKnobs] ;
362 Если (!stats)
364   Вызывает COLAMD_DEBUG0 (("colamd: stats not present\n"))
365   Возвращает (false)
367 Цикл — for (i = 0 ; i < NStats ; i++)
369   Записывает в stats [i] значение 0
371 Записывает в stats [Colamd::Status] значение Colamd::Ok
372 Записывает в stats [Colamd::Info1] значение -1
373 Записывает в stats [Colamd::Info2] значение -1
375 Если (!A)
377   Записывает в stats [Colamd::Status] значение Colamd::ErrorANotPresent
378   Вызывает COLAMD_DEBUG0 (("colamd: A not present\n"))
379   Возвращает (false)
382 Если (!p)
384   Записывает в stats [Colamd::Status] значение Colamd::ErrorPNotPresent
385   Вызывает COLAMD_DEBUG0 (("colamd: p not present\n"))
386   Возвращает (false)
389 Если (n_row < 0)
391   Записывает в stats [Colamd::Status] значение Colamd::ErrorNrowNegative
392   Записывает в stats [Colamd::Info1] значение n_row
393   Вызывает COLAMD_DEBUG0 (("colamd: nrow negative %d\n", n_row))
394   Возвращает (false)
397 Если (n_col < 0)
399   Записывает в stats [Colamd::Status] значение Colamd::ErrorNcolNegative
400   Записывает в stats [Colamd::Info1] значение n_col
401   Вызывает COLAMD_DEBUG0 (("colamd: ncol negative %d\n", n_col))
402   Возвращает (false)
405 Записывает в nnz значение p [n_col]
406 Если (nnz < 0)
408   Записывает в stats [Colamd::Status] значение Colamd::ErrorNnzNegative
409   Записывает в stats [Colamd::Info1] значение nnz
410   Вызывает COLAMD_DEBUG0 (("colamd: number of entries negative %d\n", nnz))
411   Возвращает (false)
414 Если (p [0] != 0)
416   Записывает в stats [Colamd::Status] значение Colamd::ErrorP0Nonzero
417   Записывает в stats [Colamd::Info1] значение p [0]
418   Вызывает COLAMD_DEBUG0 (("colamd: p[0] not zero %d\n", p [0]))
419   Возвращает (false)
424 Если (!knobs)
426   Вызывает set_defaults (default_knobs)
427   Записывает в knobs значение default_knobs
432 Записывает в Col_size значение colamd_c (n_col)
433 Записывает в Row_size значение colamd_r (n_row)
434 Записывает в need значение 2*nnz + n_col + Col_size + Row_size
436 Если (need > Alen)
439   Записывает в stats [Colamd::Status] значение Colamd::ErrorATooSmall
440   Записывает в stats [Colamd::Info1] значение need
441   Записывает в stats [Colamd::Info2] значение Alen
442   Вызывает COLAMD_DEBUG0 (("colamd: Need Alen >= %d, given only Alen = %d\n", need,Alen))
443   Возвращает (false)
446 Обновляет Alen операцией -= с Col_size + Row_size
447 Записывает в Col значение (ColStructure<IndexType> *) &A [Alen]
448 Записывает в Row значение (RowStructure<IndexType> *) &A [Alen + Col_size]
452 Если (!Colamd::init_rows_cols (n_row, n_col, Row, Col, A, p, stats))
455   Вызывает COLAMD_DEBUG0 (("colamd: Matrix invalid\n"))
456   Возвращает (false)
461 Вызывает Colamd::init_scoring (n_row, n_col, Row, Col, A, p, knobs, &n_row2, &n_col2, &max_deg)
466 Записывает в ngarbage значение Colamd::find_ordering (n_row, n_col, Alen, Row, Col, A, p, n_col2, max_deg, 2*nnz)
471 Вызывает Colamd::order_children (n_col, Col, p)
475 Записывает в stats [Colamd::DenseRow] значение n_row - n_row2
476 Записывает в stats [Colamd::DenseCol] значение n_col - n_col2
477 Записывает в stats [Colamd::DefragCount] значение ngarbage
478 Вызывает COLAMD_DEBUG0 (("colamd: done.\n"))
479 Возвращает (true)
```

<a id="sym-1797148"></a>

## internal::Colamd::init_rows_cols

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 501 · function

```
IndexType internal::Colamd::init_rows_cols(IndexType n_row,IndexType n_col,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType p[],IndexType stats[NStats])
```

AST · строки 501–705

```
516 Объявляет — IndexType col ;
517 Объявляет — IndexType row ;
518 Объявляет — IndexType *cp ;
519 Объявляет — IndexType *cp_end ;
520 Объявляет — IndexType *rp ;
521 Объявляет — IndexType *rp_end ;
522 Объявляет — IndexType last_row ;
526 Цикл — for (col = 0 ; col < n_col ; col++)
528   Записывает в Col [col].start значение p [col]
529   Записывает в Col [col].length значение p [col+1] - p [col]
531   Если ((Col [col].length) < 0)
534     Записывает в stats [Colamd::Status] значение Colamd::ErrorColLengthNegative
535     Записывает в stats [Colamd::Info1] значение col
536     Записывает в stats [Colamd::Info2] значение Col [col].length
537     Вызывает COLAMD_DEBUG0 (("colamd: col %d length %d < 0\n", col, Col [col].length))
538     Возвращает (false)
541   Записывает в Col [col].shared1.thickness значение 1
542   Записывает в Col [col].shared2.score значение 0
543   Записывает в Col [col].shared3.prev значение Empty
544   Записывает в Col [col].shared4.degree_next значение Empty
551 Записывает в stats [Info3] значение 0
553 Цикл — for (row = 0 ; row < n_row ; row++)
555   Записывает в Row [row].length значение 0
556   Записывает в Row [row].shared2.mark значение -1
559 Цикл — for (col = 0 ; col < n_col ; col++)
561   Записывает в last_row значение -1
563   Записывает в cp значение &A [p [col]]
564   Записывает в cp_end значение &A [p [col+1]]
566   Цикл с условием — while (cp < cp_end)
568     Записывает в row значение *cp++
571     Если (row < 0 || row >= n_row)
573       Записывает в stats [Colamd::Status] значение Colamd::ErrorRowIndexOutOfBounds
574       Записывает в stats [Colamd::Info1] значение col
575       Записывает в stats [Colamd::Info2] значение row
576       Записывает в stats [Colamd::Info3] значение n_row
577       Вызывает COLAMD_DEBUG0 (("colamd: row %d col %d out of bounds\n", row, col))
578       Возвращает (false)
581     Если (row <= last_row || Row [row].shared2.mark == col)
585       Записывает в stats [Colamd::Status] значение Colamd::OkButJumbled
586       Записывает в stats [Colamd::Info1] значение col
587       Записывает в stats [Colamd::Info2] значение row
588       Операция — (stats [Colamd::Info3]) ++
589       Вызывает COLAMD_DEBUG1 (("colamd: row %d col %d unsorted/duplicate\n",row,col))
592     Если (Row [row].shared2.mark != col)
594       Операция — Row [row].length++
596     Иначе
600       Операция — Col [col].length--
604     Записывает в Row [row].shared2.mark значение col
606     Записывает в last_row значение row
614 Записывает в Row [0].start значение p [n_col]
615 Записывает в Row [0].shared1.p значение Row [0].start
616 Записывает в Row [0].shared2.mark значение -1
617 Цикл — for (row = 1 ; row < n_row ; row++)
619   Записывает в Row [row].start значение Row [row-1].start + Row [row-1].length
620   Записывает в Row [row].shared1.p значение Row [row].start
621   Записывает в Row [row].shared2.mark значение -1
626 Если (stats [Status] == OkButJumbled)
629   Цикл — for (col = 0 ; col < n_col ; col++)
631     Записывает в cp значение &A [p [col]]
632     Записывает в cp_end значение &A [p [col+1]]
633     Цикл с условием — while (cp < cp_end)
635       Записывает в row значение *cp++
636       Если (Row [row].shared2.mark != col)
638         Записывает в A [(Row [row].shared1.p)++] значение col
639         Записывает в Row [row].shared2.mark значение col
644 Иначе
647   Цикл — for (col = 0 ; col < n_col ; col++)
649     Записывает в cp значение &A [p [col]]
650     Записывает в cp_end значение &A [p [col+1]]
651     Цикл с условием — while (cp < cp_end)
653       Записывает в A [(Row [*cp++].shared1.p)++] значение col
660 Цикл — for (row = 0 ; row < n_row ; row++)
662   Записывает в Row [row].shared2.mark значение 0
663   Записывает в Row [row].shared1.degree значение Row [row].length
668 Если (stats [Status] == OkButJumbled)
670   Вызывает COLAMD_DEBUG0 (("colamd: reconstructing column form, matrix jumbled\n"))
679   Записывает в Col [0].start значение 0
680   Записывает в p [0] значение Col [0].start
681   Цикл — for (col = 1 ; col < n_col ; col++)
685     Записывает в Col [col].start значение Col [col-1].start + Col [col-1].length
686     Записывает в p [col] значение Col [col].start
691   Цикл — for (row = 0 ; row < n_row ; row++)
693     Записывает в rp значение &A [Row [row].start]
694     Записывает в rp_end значение rp + Row [row].length
695     Цикл с условием — while (rp < rp_end)
697       Записывает в A [(p [*rp++])++] значение row
704 Возвращает (true)
```

<a id="sym-1797149"></a>

## internal::Colamd::init_scoring

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 717 · function

```
void internal::Colamd::init_scoring(IndexType n_row,IndexType n_col,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType head[],double knobs[NKnobs],IndexType * p_n_row2,IndexType * p_n_col2,IndexType * p_max_deg)
```

AST · строки 717–941

```
735 Объявляет — IndexType c ;
736 Объявляет — IndexType r, row ;
737 Объявляет — IndexType *cp ;
738 Объявляет — IndexType deg ;
739 Объявляет — IndexType *cp_end ;
740 Объявляет — IndexType *new_cp ;
741 Объявляет — IndexType col_length ;
742 Объявляет — IndexType score ;
743 Объявляет — IndexType n_col2 ;
744 Объявляет — IndexType n_row2 ;
745 Объявляет — IndexType dense_row_count ;
746 Объявляет — IndexType dense_col_count ;
747 Объявляет — IndexType min_score ;
748 Объявляет — IndexType max_deg ;
749 Объявляет — IndexType next_col ;
754 Записывает в dense_row_count значение numext::maxi(IndexType(0), numext::mini(IndexType(knobs [Colamd::DenseRow] * n_col), n_col))
755 Записывает в dense_col_count значение numext::maxi(IndexType(0), numext::mini(IndexType(knobs [Colamd::DenseCol] * n_row), n_row))
756 Вызывает COLAMD_DEBUG1 (("colamd: densecount: %d %d\n", dense_row_count, dense_col_count))
757 Записывает в max_deg значение 0
758 Записывает в n_col2 значение n_col
759 Записывает в n_row2 значение n_row
765 Цикл — for (c = n_col-1 ; c >= 0 ; c--)
767   Записывает в deg значение Col [c].length
768   Если (deg == 0)
771     Записывает в Col [c].shared2.order значение --n_col2
772     Вызывает Col[c].kill_principal()
775 Вызывает COLAMD_DEBUG1 (("colamd: null columns killed: %d\n", n_col - n_col2))
780 Цикл — for (c = n_col-1 ; c >= 0 ; c--)
783   Если (Col[c].is_dead())
785     Переходит к следующей итерации — continue ;
787   Записывает в deg значение Col [c].length
788   Если (deg > dense_col_count)
791     Записывает в Col [c].shared2.order значение --n_col2
793     Записывает в cp значение &A [Col [c].start]
794     Записывает в cp_end значение cp + Col [c].length
795     Цикл с условием — while (cp < cp_end)
797       Операция — Row [*cp++].shared1.degree--
799     Вызывает Col[c].kill_principal()
802 Вызывает COLAMD_DEBUG1 (("colamd: Dense and null columns killed: %d\n", n_col - n_col2))
806 Цикл — for (r = 0 ; r < n_row ; r++)
808   Записывает в deg значение Row [r].shared1.degree
809   Вызывает COLAMD_ASSERT (deg >= 0 && deg <= n_col)
810   Если (deg > dense_row_count || deg == 0)
813     Вызывает Row[r].kill()
814     Операция — --n_row2
816   Иначе
819     Записывает в max_deg значение numext::maxi(max_deg, deg)
822 Вызывает COLAMD_DEBUG1 (("colamd: Dense and null rows killed: %d\n", n_row - n_row2))
832 Цикл — for (c = n_col-1 ; c >= 0 ; c--)
835   Если (Col[c].is_dead())
837     Переходит к следующей итерации — continue ;
839   Записывает в score значение 0
840   Записывает в cp значение &A [Col [c].start]
841   Записывает в new_cp значение cp
842   Записывает в cp_end значение cp + Col [c].length
843   Цикл с условием — while (cp < cp_end)
846     Записывает в row значение *cp++
848     Если (Row[row].is_dead())
850       Переходит к следующей итерации — continue ;
853     Записывает в *new_cp++ значение row
855     Обновляет score операцией += с Row [row].shared1.degree - 1
857     Записывает в score значение numext::mini(score, n_col)
860   Записывает в col_length значение (IndexType) (new_cp - &A [Col [c].start])
861   Если (col_length == 0)
865     Вызывает COLAMD_DEBUG2 (("Newly null killed: %d\n", c))
866     Записывает в Col [c].shared2.order значение --n_col2
867     Вызывает Col[c].kill_principal()
869   Иначе
872     Вызывает COLAMD_ASSERT (score >= 0)
873     Вызывает COLAMD_ASSERT (score <= n_col)
874     Записывает в Col [c].length значение col_length
875     Записывает в Col [c].shared2.score значение score
878 Вызывает COLAMD_DEBUG1 (("colamd: Dense, null, and newly-null columns killed: %d\n", n_col-n_col2))
890 Цикл — for (c = 0 ; c <= n_col ; c++)
892   Записывает в head [c] значение Empty
894 Записывает в min_score значение n_col
897 Цикл — for (c = n_col-1 ; c >= 0 ; c--)
900   Если (Col[c].is_alive())
902     Вызывает COLAMD_DEBUG4 (("place %d score %d minscore %d ncol %d\n", c, Col [c].shared2.score, min_score, n_col))
907     Записывает в score значение Col [c].shared2.score
909     Вызывает COLAMD_ASSERT (min_score >= 0)
910     Вызывает COLAMD_ASSERT (min_score <= n_col)
911     Вызывает COLAMD_ASSERT (score >= 0)
912     Вызывает COLAMD_ASSERT (score <= n_col)
913     Вызывает COLAMD_ASSERT (head [score] >= Empty)
916     Записывает в next_col значение head [score]
917     Записывает в Col [c].shared3.prev значение Empty
918     Записывает в Col [c].shared4.degree_next значение next_col
922     Если (next_col != Empty)
924       Записывает в Col [next_col].shared3.prev значение c
926     Записывает в head [score] значение c
929     Записывает в min_score значение numext::mini(min_score, score)
938 Записывает в *p_n_col2 значение n_col2
939 Записывает в *p_n_row2 значение n_row2
940 Записывает в *p_max_deg значение max_deg
```

<a id="sym-1797150"></a>

## internal::Colamd::find_ordering

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 954 · function

```
IndexType internal::Colamd::find_ordering(IndexType n_row,IndexType n_col,IndexType Alen,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType head[],IndexType n_col2,IndexType max_deg,IndexType pfree)
```

AST · строки 954–1445

```
972 Объявляет — IndexType k ;
973 Объявляет — IndexType pivot_col ;
974 Объявляет — IndexType *cp ;
975 Объявляет — IndexType *rp ;
976 Объявляет — IndexType pivot_row ;
977 Объявляет — IndexType *new_cp ;
978 Объявляет — IndexType *new_rp ;
979 Объявляет — IndexType pivot_row_start ;
980 Объявляет — IndexType pivot_row_degree ;
981 Объявляет — IndexType pivot_row_length ;
982 Объявляет — IndexType pivot_col_score ;
983 Объявляет — IndexType needed_memory ;
984 Объявляет — IndexType *cp_end ;
985 Объявляет — IndexType *rp_end ;
986 Объявляет — IndexType row ;
987 Объявляет — IndexType col ;
988 Объявляет — IndexType max_score ;
989 Объявляет — IndexType cur_score ;
990 Объявляет — unsigned int hash ;
991 Объявляет — IndexType head_column ;
992 Объявляет — IndexType first_col ;
993 Объявляет — IndexType tag_mark ;
994 Объявляет — IndexType row_mark ;
995 Объявляет — IndexType set_difference ;
996 Объявляет — IndexType min_score ;
997 Объявляет — IndexType col_thickness ;
998 Объявляет — IndexType max_mark ;
999 Объявляет — IndexType pivot_col_thickness ;
1000 Объявляет — IndexType prev_col ;
1001 Объявляет — IndexType next_col ;
1002 Объявляет — IndexType ngarbage ;
1007 Записывает в max_mark значение INT_MAX - n_col
1008 Записывает в tag_mark значение Colamd::clear_mark (n_row, Row)
1009 Записывает в min_score значение 0
1010 Записывает в ngarbage значение 0
1011 Вызывает COLAMD_DEBUG1 (("colamd: Ordering, n_col2=%d\n", n_col2))
1015 Цикл — for (k = 0 ; k < n_col2 ; /* 'k' is incremented below */)
1021   Вызывает COLAMD_ASSERT (min_score >= 0)
1022   Вызывает COLAMD_ASSERT (min_score <= n_col)
1023   Вызывает COLAMD_ASSERT (head [min_score] >= Empty)
1026   Цикл с условием — while (min_score < n_col && head [min_score] == Empty)
1028     Операция — min_score++
1030   Записывает в pivot_col значение head [min_score]
1031   Вызывает COLAMD_ASSERT (pivot_col >= 0 && pivot_col <= n_col)
1032   Записывает в next_col значение Col [pivot_col].shared4.degree_next
1033   Записывает в head [min_score] значение next_col
1034   Если (next_col != Empty)
1036     Записывает в Col [next_col].shared3.prev значение Empty
1039   Вызывает COLAMD_ASSERT (Col[pivot_col].is_alive())
1040   Вызывает COLAMD_DEBUG3 (("Pivot col: %d\n", pivot_col))
1043   Записывает в pivot_col_score значение Col [pivot_col].shared2.score
1046   Записывает в Col [pivot_col].shared2.order значение k
1049   Записывает в pivot_col_thickness значение Col [pivot_col].shared1.thickness
1050   Обновляет k операцией += с pivot_col_thickness
1051   Вызывает COLAMD_ASSERT (pivot_col_thickness > 0)
1055   Записывает в needed_memory значение numext::mini(pivot_col_score, n_col - k)
1056   Если (pfree + needed_memory >= Alen)
1058     Записывает в pfree значение Colamd::garbage_collection (n_row, n_col, Row, Col, A, &A [pfree])
1059     Операция — ngarbage++
1061     Вызывает COLAMD_ASSERT (pfree + needed_memory < Alen)
1063     Записывает в tag_mark значение Colamd::clear_mark (n_row, Row)
1070   Записывает в pivot_row_start значение pfree
1073   Записывает в pivot_row_degree значение 0
1077   Записывает в Col [pivot_col].shared1.thickness значение -pivot_col_thickness
1080   Записывает в cp значение &A [Col [pivot_col].start]
1081   Записывает в cp_end значение cp + Col [pivot_col].length
1082   Цикл с условием — while (cp < cp_end)
1085     Записывает в row значение *cp++
1086     Вызывает COLAMD_DEBUG4 (("Pivot col pattern %d %d\n", Row[row].is_alive(), row))
1088     Если (Row[row].is_dead())
1090       Переходит к следующей итерации — continue ;
1092     Записывает в rp значение &A [Row [row].start]
1093     Записывает в rp_end значение rp + Row [row].length
1094     Цикл с условием — while (rp < rp_end)
1097       Записывает в col значение *rp++
1099       Записывает в col_thickness значение Col [col].shared1.thickness
1100       Если (col_thickness > 0 && Col[col].is_alive())
1103         Записывает в Col [col].shared1.thickness значение -col_thickness
1104         Вызывает COLAMD_ASSERT (pfree < Alen)
1106         Записывает в A [pfree++] значение col
1107         Обновляет pivot_row_degree операцией += с col_thickness
1113   Записывает в Col [pivot_col].shared1.thickness значение pivot_col_thickness
1114   Записывает в max_deg значение numext::maxi(max_deg, pivot_row_degree)
1120   Записывает в cp значение &A [Col [pivot_col].start]
1121   Записывает в cp_end значение cp + Col [pivot_col].length
1122   Цикл с условием — while (cp < cp_end)
1125     Записывает в row значение *cp++
1126     Вызывает COLAMD_DEBUG3 (("Kill row in pivot col: %d\n", row))
1127     Вызывает Row[row].kill()
1132   Записывает в pivot_row_length значение pfree - pivot_row_start
1133   Если (pivot_row_length > 0)
1136     Записывает в pivot_row значение A [Col [pivot_col].start]
1137     Вызывает COLAMD_DEBUG3 (("Pivotal row is %d\n", pivot_row))
1139   Иначе
1142     Записывает в pivot_row значение Empty
1143     Вызывает COLAMD_ASSERT (pivot_row_length == 0)
1145   Вызывает COLAMD_ASSERT (Col [pivot_col].length > 0 || pivot_row_length == 0)
1168   Вызывает COLAMD_DEBUG3 (("** Computing set differences phase. **\n"))
1172   Вызывает COLAMD_DEBUG3 (("Pivot row: "))
1174   Записывает в rp значение &A [pivot_row_start]
1175   Записывает в rp_end значение rp + pivot_row_length
1176   Цикл с условием — while (rp < rp_end)
1178     Записывает в col значение *rp++
1179     Вызывает COLAMD_ASSERT (Col[col].is_alive() && col != pivot_col)
1180     Вызывает COLAMD_DEBUG3 (("Col: %d\n", col))
1183     Записывает в col_thickness значение -Col [col].shared1.thickness
1184     Вызывает COLAMD_ASSERT (col_thickness > 0)
1185     Записывает в Col [col].shared1.thickness значение col_thickness
1189     Записывает в cur_score значение Col [col].shared2.score
1190     Записывает в prev_col значение Col [col].shared3.prev
1191     Записывает в next_col значение Col [col].shared4.degree_next
1192     Вызывает COLAMD_ASSERT (cur_score >= 0)
1193     Вызывает COLAMD_ASSERT (cur_score <= n_col)
1194     Вызывает COLAMD_ASSERT (cur_score >= Empty)
1195     Если (prev_col == Empty)
1197       Записывает в head [cur_score] значение next_col
1199     Иначе
1201       Записывает в Col [prev_col].shared4.degree_next значение next_col
1203     Если (next_col != Empty)
1205       Записывает в Col [next_col].shared3.prev значение prev_col
1210     Записывает в cp значение &A [Col [col].start]
1211     Записывает в cp_end значение cp + Col [col].length
1212     Цикл с условием — while (cp < cp_end)
1215       Записывает в row значение *cp++
1217       Если (Row[row].is_dead())
1219         Переходит к следующей итерации — continue ;
1221       Записывает в row_mark значение Row [row].shared2.mark
1222       Вызывает COLAMD_ASSERT (row != pivot_row)
1223       Записывает в set_difference значение row_mark - tag_mark
1225       Если (set_difference < 0)
1227         Вызывает COLAMD_ASSERT (Row [row].shared1.degree <= max_deg)
1228         Записывает в set_difference значение Row [row].shared1.degree
1231       Обновляет set_difference операцией -= с col_thickness
1232       Вызывает COLAMD_ASSERT (set_difference >= 0)
1234       Если (set_difference == 0)
1236         Вызывает COLAMD_DEBUG3 (("aggressive absorption. Row: %d\n", row))
1237         Вызывает Row[row].kill()
1239       Иначе
1242         Записывает в Row [row].shared2.mark значение set_difference + tag_mark
1250   Вызывает COLAMD_DEBUG3 (("** Adding set differences phase. **\n"))
1253   Записывает в rp значение &A [pivot_row_start]
1254   Записывает в rp_end значение rp + pivot_row_length
1255   Цикл с условием — while (rp < rp_end)
1258     Записывает в col значение *rp++
1259     Вызывает COLAMD_ASSERT (Col[col].is_alive() && col != pivot_col)
1260     Записывает в hash значение 0
1261     Записывает в cur_score значение 0
1262     Записывает в cp значение &A [Col [col].start]
1264     Записывает в new_cp значение cp
1265     Записывает в cp_end значение cp + Col [col].length
1267     Вызывает COLAMD_DEBUG4 (("Adding set diffs for Col: %d.\n", col))
1269     Цикл с условием — while (cp < cp_end)
1272       Записывает в row значение *cp++
1273       Вызывает COLAMD_ASSERT(row >= 0 && row < n_row)
1275       Если (Row [row].is_dead())
1277         Переходит к следующей итерации — continue ;
1279       Записывает в row_mark значение Row [row].shared2.mark
1280       Вызывает COLAMD_ASSERT (row_mark > tag_mark)
1282       Записывает в *new_cp++ значение row
1284       Обновляет hash операцией += с row
1286       Обновляет cur_score операцией += с row_mark - tag_mark
1288       Записывает в cur_score значение numext::mini(cur_score, n_col)
1292     Записывает в Col [col].length значение (IndexType) (new_cp - &A [Col [col].start])
1296     Если (Col [col].length == 0)
1298       Вызывает COLAMD_DEBUG4 (("further mass elimination. Col: %d\n", col))
1300       Вызывает Col[col].kill_principal()
1301       Обновляет pivot_row_degree операцией -= с Col [col].shared1.thickness
1302       Вызывает COLAMD_ASSERT (pivot_row_degree >= 0)
1304       Записывает в Col [col].shared2.order значение k
1306       Обновляет k операцией += с Col [col].shared1.thickness
1308     Иначе
1312       Вызывает COLAMD_DEBUG4 (("Preparing supercol detection for Col: %d.\n", col))
1315       Записывает в Col [col].shared2.score значение cur_score
1318       Обновляет hash операцией %= с n_col + 1
1320       Вызывает COLAMD_DEBUG4 ((" Hash = %d, n_col = %d.\n", hash, n_col))
1321       Вызывает COLAMD_ASSERT (hash <= n_col)
1323       Записывает в head_column значение head [hash]
1324       Если (head_column > Empty)
1328         Записывает в first_col значение Col [head_column].shared3.headhash
1329         Записывает в Col [head_column].shared3.headhash значение col
1331       Иначе
1334         Записывает в first_col значение - (head_column + 2)
1335         Записывает в head [hash] значение - (col + 2)
1337       Записывает в Col [col].shared4.hash_next значение first_col
1340       Записывает в Col [col].shared3.hash значение (IndexType) hash
1341       Вызывает COLAMD_ASSERT (Col[col].is_alive())
1349   Вызывает COLAMD_DEBUG3 (("** Supercolumn detection phase. **\n"))
1351   Вызывает Colamd::detect_super_cols (Col, A, head, pivot_row_start, pivot_row_length)
1355   Вызывает Col[pivot_col].kill_principal()
1359   Обновляет tag_mark операцией += с (max_deg + 1)
1360   Если (tag_mark >= max_mark)
1362     Вызывает COLAMD_DEBUG2 (("clearing tag_mark\n"))
1363     Записывает в tag_mark значение Colamd::clear_mark (n_row, Row)
1368   Вызывает COLAMD_DEBUG3 (("** Finalize scores phase. **\n"))
1371   Записывает в rp значение &A [pivot_row_start]
1373   Записывает в new_rp значение rp
1374   Записывает в rp_end значение rp + pivot_row_length
1375   Цикл с условием — while (rp < rp_end)
1377     Записывает в col значение *rp++
1379     Если (Col[col].is_dead())
1381       Переходит к следующей итерации — continue ;
1383     Записывает в *new_rp++ значение col
1385     Записывает в A [Col [col].start + (Col [col].length++)] значение pivot_row
1390     Записывает в cur_score значение Col [col].shared2.score + pivot_row_degree
1395     Записывает в max_score значение n_col - k - Col [col].shared1.thickness
1398     Обновляет cur_score операцией -= с Col [col].shared1.thickness
1401     Записывает в cur_score значение numext::mini(cur_score, max_score)
1402     Вызывает COLAMD_ASSERT (cur_score >= 0)
1405     Записывает в Col [col].shared2.score значение cur_score
1409     Вызывает COLAMD_ASSERT (min_score >= 0)
1410     Вызывает COLAMD_ASSERT (min_score <= n_col)
1411     Вызывает COLAMD_ASSERT (cur_score >= 0)
1412     Вызывает COLAMD_ASSERT (cur_score <= n_col)
1413     Вызывает COLAMD_ASSERT (head [cur_score] >= Empty)
1414     Записывает в next_col значение head [cur_score]
1415     Записывает в Col [col].shared4.degree_next значение next_col
1416     Записывает в Col [col].shared3.prev значение Empty
1417     Если (next_col != Empty)
1419       Записывает в Col [next_col].shared3.prev значение col
1421     Записывает в head [cur_score] значение col
1424     Записывает в min_score значение numext::mini(min_score, cur_score)
1430   Если (pivot_row_degree > 0)
1434     Записывает в Row [pivot_row].start значение pivot_row_start
1435     Записывает в Row [pivot_row].length значение (IndexType) (new_rp - &A[pivot_row_start])
1436     Записывает в Row [pivot_row].shared1.degree значение pivot_row_degree
1437     Записывает в Row [pivot_row].shared2.mark значение 0
1444 Возвращает (ngarbage)
```

<a id="sym-1797151"></a>

## internal::Colamd::order_children

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 1465 · function

```
void internal::Colamd::order_children(IndexType n_col,ColStructure<IndexType> Col[],IndexType p[])
```

AST · строки 1465–1530

```
1476 Объявляет — IndexType i ;
1477 Объявляет — IndexType c ;
1478 Объявляет — IndexType parent ;
1479 Объявляет — IndexType order ;
1483 Цикл — for (i = 0 ; i < n_col ; i++)
1486   Вызывает COLAMD_ASSERT (col_is_dead(Col, i))
1487   Если (!Col[i].is_dead_principal() && Col [i].shared2.order == Empty)
1489     Записывает в parent значение i
1491     Тело цикла — do
1493       Записывает в parent значение Col [parent].shared1.parent
1491     Условие продолжения — (!Col[parent].is_dead_principal())
1498     Записывает в c значение i
1500     Записывает в order значение Col [parent].shared2.order
1502     Тело цикла — do
1504       Вызывает COLAMD_ASSERT (Col [c].shared2.order == Empty)
1507       Записывает в Col [c].shared2.order значение order++
1509       Записывает в Col [c].shared1.parent значение parent
1512       Записывает в c значение Col [c].shared1.parent
1502     Условие продолжения — (Col [c].shared2.order == Empty)
1520     Записывает в Col [parent].shared2.order значение order
1526 Цикл — for (c = 0 ; c < n_col ; c++)
1528   Записывает в p [Col [c].shared2.order] значение c
```

<a id="sym-1797152"></a>

## internal::Colamd::detect_super_cols

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 1566 · function

```
void internal::Colamd::detect_super_cols(ColStructure<IndexType> Col[],IndexType A[],IndexType head[],IndexType row_start,IndexType row_length)
```

AST · строки 1566–1701

```
1579 Объявляет — IndexType hash ;
1580 Объявляет — IndexType *rp ;
1581 Объявляет — IndexType c ;
1582 Объявляет — IndexType super_c ;
1583 Объявляет — IndexType *cp1 ;
1584 Объявляет — IndexType *cp2 ;
1585 Объявляет — IndexType length ;
1586 Объявляет — IndexType prev_c ;
1587 Объявляет — IndexType i ;
1588 Объявляет — IndexType *rp_end ;
1589 Объявляет — IndexType col ;
1590 Объявляет — IndexType head_column ;
1591 Объявляет — IndexType first_col ;
1595 Записывает в rp значение &A [row_start]
1596 Записывает в rp_end значение rp + row_length
1597 Цикл с условием — while (rp < rp_end)
1599   Записывает в col значение *rp++
1600   Если (Col[col].is_dead())
1602     Переходит к следующей итерации — continue ;
1606   Записывает в hash значение Col [col].shared3.hash
1607   Вызывает COLAMD_ASSERT (hash <= n_col)
1611   Записывает в head_column значение head [hash]
1612   Если (head_column > Empty)
1614     Записывает в first_col значение Col [head_column].shared3.headhash
1616   Иначе
1618     Записывает в first_col значение - (head_column + 2)
1623   Цикл — for (super_c = first_col ; super_c != Empty ; super_c = Col [super_c].shared4.hash_next)
1626     Вызывает COLAMD_ASSERT (Col [super_c].is_alive())
1627     Вызывает COLAMD_ASSERT (Col [super_c].shared3.hash == hash)
1628     Записывает в length значение Col [super_c].length
1631     Записывает в prev_c значение super_c
1635     Цикл — for (c = Col [super_c].shared4.hash_next ; c != Empty ; c = Col [c].shared4.hash_next)
1638       Вызывает COLAMD_ASSERT (c != super_c)
1639       Вызывает COLAMD_ASSERT (Col[c].is_alive())
1640       Вызывает COLAMD_ASSERT (Col [c].shared3.hash == hash)
1643       Если (Col [c].length != length || Col [c].shared2.score != Col [super_c].shared2.score)
1646         Записывает в prev_c значение c
1647         Переходит к следующей итерации — continue ;
1651       Записывает в cp1 значение &A [Col [super_c].start]
1652       Записывает в cp2 значение &A [Col [c].start]
1654       Цикл — for (i = 0 ; i < length ; i++)
1657         Вызывает COLAMD_ASSERT ( cp1->is_alive() )
1658         Вызывает COLAMD_ASSERT ( cp2->is_alive() )
1661         Если (*cp1++ != *cp2++)
1663           Выходит из ближайшего цикла или switch — break ;
1668       Если (i != length)
1670         Записывает в prev_c значение c
1671         Переходит к следующей итерации — continue ;
1676       Вызывает COLAMD_ASSERT (Col [c].shared2.score == Col [super_c].shared2.score)
1678       Обновляет Col [super_c].shared1.thickness операцией += с Col [c].shared1.thickness
1679       Записывает в Col [c].shared1.parent значение super_c
1680       Вызывает Col[c].kill_non_principal()
1682       Записывает в Col [c].shared2.order значение Empty
1684       Записывает в Col [prev_c].shared4.hash_next значение Col [c].shared4.hash_next
1690   Если (head_column > Empty)
1693     Записывает в Col [head_column].shared3.headhash значение Empty
1695   Иначе
1698     Записывает в head [hash] значение Empty
```

<a id="sym-1797153"></a>

## internal::Colamd::garbage_collection

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 1717 · function

```
IndexType internal::Colamd::garbage_collection(IndexType n_row,IndexType n_col,RowStructure<IndexType> Row[],ColStructure<IndexType> Col[],IndexType A[],IndexType * pfree)
```

AST · строки 1717–1826

```
1731 Объявляет — IndexType *psrc ;
1732 Объявляет — IndexType *pdest ;
1733 Объявляет — IndexType j ;
1734 Объявляет — IndexType r ;
1735 Объявляет — IndexType c ;
1736 Объявляет — IndexType length ;
1740 Записывает в pdest значение &A[0]
1741 Цикл — for (c = 0 ; c < n_col ; c++)
1743   Если (Col[c].is_alive())
1745     Записывает в psrc значение &A [Col [c].start]
1748     Вызывает COLAMD_ASSERT (pdest <= psrc)
1749     Записывает в Col [c].start значение (IndexType) (pdest - &A [0])
1750     Записывает в length значение Col [c].length
1751     Цикл — for (j = 0 ; j < length ; j++)
1753       Записывает в r значение *psrc++
1754       Если (Row[r].is_alive())
1756         Записывает в *pdest++ значение r
1759     Записывает в Col [c].length значение (IndexType) (pdest - &A [Col [c].start])
1765 Цикл — for (r = 0 ; r < n_row ; r++)
1767   Если (Row[r].is_alive())
1769     Если (Row [r].length == 0)
1772       Вызывает COLAMD_DEBUG3 (("Defrag row kill\n"))
1773       Вызывает Row[r].kill()
1775     Иначе
1778       Записывает в psrc значение &A [Row [r].start]
1779       Записывает в Row [r].shared2.first_column значение *psrc
1780       Вызывает COLAMD_ASSERT (Row[r].is_alive())
1782       Записывает в *psrc значение ones_complement(r)
1790 Записывает в psrc значение pdest
1791 Цикл с условием — while (psrc < pfree)
1794   Если (*psrc++ < 0)
1796     Операция — psrc--
1798     Записывает в r значение ones_complement(*psrc)
1799     Вызывает COLAMD_ASSERT (r >= 0 && r < n_row)
1801     Записывает в *psrc значение Row [r].shared2.first_column
1802     Вызывает COLAMD_ASSERT (Row[r].is_alive())
1805     Вызывает COLAMD_ASSERT (pdest <= psrc)
1806     Записывает в Row [r].start значение (IndexType) (pdest - &A [0])
1807     Записывает в length значение Row [r].length
1808     Цикл — for (j = 0 ; j < length ; j++)
1810       Записывает в c значение *psrc++
1811       Если (Col[c].is_alive())
1813         Записывает в *pdest++ значение c
1816     Записывает в Row [r].length значение (IndexType) (pdest - &A [Row [r].start])
1821 Вызывает COLAMD_ASSERT (debug_rows == 0)
1825 Возвращает ((IndexType) (pdest - &A [0]))
```

<a id="sym-1797154"></a>

## internal::Colamd::clear_mark

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Eigen_Colamd.h, строка 1838 · function

```
IndexType internal::Colamd::clear_mark(IndexType n_row,RowStructure<IndexType> Row[])
```

AST · строки 1838–1858

```
1848 Объявляет — IndexType r ;
1850 Цикл — for (r = 0 ; r < n_row ; r++)
1852   Если (Row[r].is_alive())
1854     Записывает в Row [r].shared2.mark значение 0
1857 Возвращает (1)
```

<a id="sym-1797155"></a>

## Eigen::internal::ordering_helper_at_plus_a

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Ordering.h, строка 27 · function

```
void Eigen::internal::ordering_helper_at_plus_a(const MatrixType & A,MatrixType & symmat)
```

AST с фрагментами · строки 27–37

```
29 Объявляет — MatrixType C;
30 Записывает в C значение A.transpose()
31 Цикл — for (int i = 0; i < C.rows(); i++)
33   Цикл — for (typename MatrixType::InnerIterator it(C, i); it; ++it)
34     Обновляет it.valueRef() операцией = typename с MatrixType::Scalar(0)
36 Записывает в symmat значение C + A
```

<a id="sym-1797156"></a>

## Eigen::AMDOrdering::operator ()

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Ordering.h, строка 59 · function

```
void Eigen::AMDOrdering::operator ()(const MatrixType & mat,PermutationType & perm)
```

AST · строки 59–68

```
62 Объявляет — SparseMatrix<typename MatrixType::Scalar, ColMajor, StorageIndex> symm;
63 Вызывает internal::ordering_helper_at_plus_a(mat,symm)
67 Вызывает internal::minimum_degree_ordering(symm, perm)
```

<a id="sym-1797157"></a>

## Eigen::AMDOrdering::operator ()

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Ordering.h, строка 72 · function

```
void Eigen::AMDOrdering::operator ()(const SparseSelfAdjointView<SrcType,SrcUpLo> & mat,PermutationType & perm)
```

AST · строки 72–79

```
74 Объявляет — SparseMatrix<typename SrcType::Scalar, ColMajor, StorageIndex> C;
74 Записывает в C значение mat
78 Вызывает internal::minimum_degree_ordering(C, perm)
```

<a id="sym-1797158"></a>

## Eigen::NaturalOrdering::operator ()

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Ordering.h, строка 98 · function

```
void Eigen::NaturalOrdering::operator ()(const MatrixType &,PermutationType & perm)
```

Передаёт управление perm.resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает perm.resize(0)
```

<a id="sym-1797159"></a>

## Eigen::COLAMDOrdering::operator () 

Source/ThirdParty/Eigen/Eigen/src/OrderingMethods/Ordering.h, строка 124 · function

```
void Eigen::COLAMDOrdering::operator () (const MatrixType & mat,PermutationType & perm)
```

AST · строки 124–148

```
126 Вызывает eigen_assert(mat.isCompressed() && "COLAMDOrdering requires a sparse matrix in compressed mode. Call .makeCompressed() before passing it to COLAMDOrdering")
128 Объявляет — StorageIndex m = StorageIndex(mat.rows());
129 Объявляет — StorageIndex n = StorageIndex(mat.cols());
130 Объявляет — StorageIndex nnz = StorageIndex(mat.nonZeros());
132 Объявляет — StorageIndex Alen = internal::Colamd::recommended(nnz, m, n);
134 Объявляет — double knobs [internal::Colamd::NKnobs];
135 Объявляет — StorageIndex stats [internal::Colamd::NStats];
136 Вызывает internal::Colamd::set_defaults(knobs)
138 Объявляет — IndexVector p(n+1), A(Alen);
139 Цикл — for(StorageIndex i=0; i <= n; i++)
139   Записывает в p(i) значение mat.outerIndexPtr()[i]
140 Цикл — for(StorageIndex i=0; i < nnz; i++)
140   Записывает в A(i) значение mat.innerIndexPtr()[i]
142 Объявляет — StorageIndex info = internal::Colamd::compute_ordering(m, n, Alen, A.data(), p.data(), knobs, stats);
143 Вызывает EIGEN_UNUSED_VARIABLE(info)
144 Вызывает eigen_assert( info && "COLAMD failed " )
146 Вызывает perm.resize(n)
147 Цикл — for (StorageIndex i = 0; i < n; i++)
147   Записывает в perm.indices()(p(i)) значение i
```

<a id="sym-1797160"></a>

## Eigen::internal::eigen_pastix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 67 · function

```
void Eigen::internal::eigen_pastix(pastix_data_t ** pastix_data,int pastix_comm,int n,int * ptr,int * idx,float * vals,int * perm,int * invp,float * x,int nbrhs,int * iparm,double * dparm)
```

AST · строки 67–72

```
69 Если (n == 0)
69   Записывает в ptr значение NULL
69   Записывает в idx значение NULL
69   Записывает в vals значение NULL
70 Если (nbrhs == 0)
70   Записывает в x значение NULL
70   Записывает в nbrhs значение 1
71 Вызывает s_pastix(pastix_data, pastix_comm, n, ptr, idx, vals, perm, invp, x, nbrhs, iparm, dparm)
```

<a id="sym-1797161"></a>

## Eigen::internal::eigen_pastix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 74 · function

```
void Eigen::internal::eigen_pastix(pastix_data_t ** pastix_data,int pastix_comm,int n,int * ptr,int * idx,double * vals,int * perm,int * invp,double * x,int nbrhs,int * iparm,double * dparm)
```

AST · строки 74–79

```
76 Если (n == 0)
76   Записывает в ptr значение NULL
76   Записывает в idx значение NULL
76   Записывает в vals значение NULL
77 Если (nbrhs == 0)
77   Записывает в x значение NULL
77   Записывает в nbrhs значение 1
78 Вызывает d_pastix(pastix_data, pastix_comm, n, ptr, idx, vals, perm, invp, x, nbrhs, iparm, dparm)
```

<a id="sym-1797162"></a>

## Eigen::internal::eigen_pastix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 81 · function

```
void Eigen::internal::eigen_pastix(pastix_data_t ** pastix_data,int pastix_comm,int n,int * ptr,int * idx,std::complex<float> * vals,int * perm,int * invp,std::complex<float> * x,int nbrhs,int * iparm,double * dparm)
```

AST · строки 81–86

```
83 Если (n == 0)
83   Записывает в ptr значение NULL
83   Записывает в idx значение NULL
83   Записывает в vals значение NULL
84 Если (nbrhs == 0)
84   Записывает в x значение NULL
84   Записывает в nbrhs значение 1
85 Вызывает c_pastix(pastix_data, pastix_comm, n, ptr, idx, reinterpret_cast<PASTIX_COMPLEX*>(vals), perm, invp, reinterpret_cast<PASTIX_COMPLEX*>(x), nbrhs, iparm, dparm)
```

<a id="sym-1797163"></a>

## Eigen::internal::eigen_pastix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 88 · function

```
void Eigen::internal::eigen_pastix(pastix_data_t ** pastix_data,int pastix_comm,int n,int * ptr,int * idx,std::complex<double> * vals,int * perm,int * invp,std::complex<double> * x,int nbrhs,int * iparm,double * dparm)
```

AST · строки 88–93

```
90 Если (n == 0)
90   Записывает в ptr значение NULL
90   Записывает в idx значение NULL
90   Записывает в vals значение NULL
91 Если (nbrhs == 0)
91   Записывает в x значение NULL
91   Записывает в nbrhs значение 1
92 Вызывает z_pastix(pastix_data, pastix_comm, n, ptr, idx, reinterpret_cast<PASTIX_DCOMPLEX*>(vals), perm, invp, reinterpret_cast<PASTIX_DCOMPLEX*>(x), nbrhs, iparm, dparm)
```

<a id="sym-1797164"></a>

## Eigen::internal::c_to_fortran_numbering

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 97 · function

```
void Eigen::internal::c_to_fortran_numbering(MatrixType & mat)
```

AST · строки 97–107

```
99 Если ( !(mat.outerIndexPtr()[0]) )
101   Объявляет — int i;
102   Цикл — for(i = 0; i <= mat.rows(); ++i)
103     Операция — ++mat.outerIndexPtr()[i]
104   Цикл — for(i = 0; i < mat.nonZeros(); ++i)
105     Операция — ++mat.innerIndexPtr()[i]
```

<a id="sym-1797165"></a>

## Eigen::internal::fortran_to_c_numbering

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 111 · function

```
void Eigen::internal::fortran_to_c_numbering(MatrixType & mat)
```

AST · строки 111–122

```
114 Если ( mat.outerIndexPtr()[0] == 1 )
116   Объявляет — int i;
117   Цикл — for(i = 0; i <= mat.rows(); ++i)
118     Операция — --mat.outerIndexPtr()[i]
119   Цикл — for(i = 0; i < mat.nonZeros(); ++i)
120     Операция — --mat.innerIndexPtr()[i]
```

<a id="sym-1797166"></a>

## Eigen::PastixBase::PastixBase

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 151 · function

```
Eigen::PastixBase::PastixBase()
```

AST · строки 151–154

```
151 Инициализирует — : m_initisOk(false), m_analysisIsOk(false), m_factorizationIsOk(false), m_pastixdata(0), m_size(0)
153 Вызывает init()
```

<a id="sym-1797167"></a>

## Eigen::PastixBase::~PastixBase

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 156 · function

```
Eigen::PastixBase::~PastixBase()
```

Передаёт управление clean без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает clean()
```

<a id="sym-1797168"></a>

## Eigen::PastixBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 162 · prototype

```
bool Eigen::PastixBase::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & x) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797185)

<a id="sym-1797169"></a>

## Eigen::PastixBase::iparm

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 169 · function

```
Array<StorageIndex,IPARM_SIZE,1> & Eigen::PastixBase::iparm()
```

Границы Ctags · строки 169–172

```
171 Возвращает m_iparm
```

<a id="sym-1797170"></a>

## Eigen::PastixBase::iparm

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 178 · function

```
int & Eigen::PastixBase::iparm(int idxparam)
```

Возвращает результат m_iparm с аргументами idxparam. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–181

```
180 Возвращает m_iparm(idxparam)
```

<a id="sym-1797171"></a>

## Eigen::PastixBase::dparm

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 187 · function

```
Array<double,DPARM_SIZE,1> & Eigen::PastixBase::dparm()
```

Границы Ctags · строки 187–190

```
189 Возвращает m_dparm
```

<a id="sym-1797172"></a>

## Eigen::PastixBase::dparm

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 196 · function

```
double & Eigen::PastixBase::dparm(int idxparam)
```

Возвращает результат m_dparm с аргументами idxparam. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–199

```
198 Возвращает m_dparm(idxparam)
```

<a id="sym-1797173"></a>

## Eigen::PastixBase::cols

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 201 · function

```
Index Eigen::PastixBase::cols() const
```

AST · строки 201–201

```
201 Возвращает m_size
```

<a id="sym-1797174"></a>

## Eigen::PastixBase::rows

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 202 · function

```
Index Eigen::PastixBase::rows() const
```

AST · строки 202–202

```
202 Возвращает m_size
```

<a id="sym-1797175"></a>

## Eigen::PastixBase::info

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 212 · function

```
ComputationInfo Eigen::PastixBase::info() const
```

AST · строки 212–216

```
214 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
215 Возвращает m_info
```

<a id="sym-1797176"></a>

## Eigen::PastixBase::init

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 221 · prototype

```
void Eigen::PastixBase::init()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797181)

Комментарий исходника

```
Initialize the Pastix data structure, check the matrix
```

<a id="sym-1797177"></a>

## Eigen::PastixBase::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 224 · prototype

```
void Eigen::PastixBase::analyzePattern(ColSpMatrix & mat)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797183)

Комментарий исходника

```
Compute the ordering and the symbolic factorization
```

<a id="sym-1797178"></a>

## Eigen::PastixBase::factorize

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 227 · prototype

```
void Eigen::PastixBase::factorize(ColSpMatrix & mat)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797184)

Комментарий исходника

```
Compute the numerical factorization
```

<a id="sym-1797179"></a>

## Eigen::PastixBase::clean

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 230 · function

```
void Eigen::PastixBase::clean()
```

AST · строки 230–237

```
232 Вызывает eigen_assert(m_initisOk && "The Pastix structure should be allocated first")
233 Записывает в m_iparm(IPARM_START_TASK) значение API_TASK_CLEAN
234 Записывает в m_iparm(IPARM_END_TASK) значение API_TASK_CLEAN
235 Вызывает internal::eigen_pastix(&m_pastixdata, MPI_COMM_WORLD, 0, 0, 0, (Scalar*)0, m_perm.data(), m_invp.data(), 0, 0, m_iparm.data(), m_dparm.data())
```

<a id="sym-1797180"></a>

## Eigen::PastixBase::compute

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 239 · prototype

```
void Eigen::PastixBase::compute(ColSpMatrix & mat)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797182)

<a id="sym-1797181"></a>

## Eigen::PastixBase::init

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 259 · function

```
void Eigen::PastixBase::init()
```

AST · строки 259–292

```
261 Записывает в m_size значение 0
262 Вызывает m_iparm.setZero(IPARM_SIZE)
263 Вызывает m_dparm.setZero(DPARM_SIZE)
265 Записывает в m_iparm(IPARM_MODIFY_PARAMETER) значение API_NO
266 Вызывает pastix(&m_pastixdata, MPI_COMM_WORLD, 0, 0, 0, 0, 0, 0, 0, 1, m_iparm.data(), m_dparm.data())
270 Записывает в m_iparm[IPARM_MATRIX_VERIFICATION] значение API_NO
271 Записывает в m_iparm[IPARM_VERBOSE] значение API_VERBOSE_NOT
272 Записывает в m_iparm[IPARM_ORDERING] значение API_ORDER_SCOTCH
273 Записывает в m_iparm[IPARM_INCOMPLETE] значение API_NO
274 Записывает в m_iparm[IPARM_OOC_LIMIT] значение 2000
275 Записывает в m_iparm[IPARM_RHS_MAKING] значение API_RHS_B
276 Записывает в m_iparm(IPARM_MATRIX_VERIFICATION) значение API_NO
278 Записывает в m_iparm(IPARM_START_TASK) значение API_TASK_INIT
279 Записывает в m_iparm(IPARM_END_TASK) значение API_TASK_INIT
280 Вызывает internal::eigen_pastix(&m_pastixdata, MPI_COMM_WORLD, 0, 0, 0, (Scalar*)0, 0, 0, 0, 0, m_iparm.data(), m_dparm.data())
284 Если (m_iparm(IPARM_ERROR_NUMBER))
285   Записывает в m_info значение InvalidInput
286   Записывает в m_initisOk значение false
288 Иначе
289   Записывает в m_info значение Success
290   Записывает в m_initisOk значение true
```

<a id="sym-1797182"></a>

## Eigen::PastixBase::compute

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 295 · function

```
void Eigen::PastixBase::compute(ColSpMatrix & mat)
```

AST · строки 295–303

```
297 Вызывает eigen_assert(mat.rows() == mat.cols() && "The input matrix should be squared")
299 Вызывает analyzePattern(mat)
300 Вызывает factorize(mat)
302 Записывает в m_iparm(IPARM_MATRIX_VERIFICATION) значение API_NO
```

<a id="sym-1797183"></a>

## Eigen::PastixBase::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 307 · function

```
void Eigen::PastixBase::analyzePattern(ColSpMatrix & mat)
```

AST · строки 307–335

```
309 Вызывает eigen_assert(m_initisOk && "The initialization of PaSTiX failed")
312 Если (m_size>0)
313   Вызывает clean()
315 Записывает в m_size значение internal::convert_index<int>(mat.rows())
316 Вызывает m_perm.resize(m_size)
317 Вызывает m_invp.resize(m_size)
319 Записывает в m_iparm(IPARM_START_TASK) значение API_TASK_ORDERING
320 Записывает в m_iparm(IPARM_END_TASK) значение API_TASK_ANALYSE
321 Вызывает internal::eigen_pastix(&m_pastixdata, MPI_COMM_WORLD, m_size, mat.outerIndexPtr(), mat.innerIndexPtr(), mat.valuePtr(), m_perm.data(), m_invp.data(), 0, 0, m_iparm.data(), m_dparm.data())
325 Если (m_iparm(IPARM_ERROR_NUMBER))
327   Записывает в m_info значение NumericalIssue
328   Записывает в m_analysisIsOk значение false
330 Иначе
332   Записывает в m_info значение Success
333   Записывает в m_analysisIsOk значение true
```

<a id="sym-1797184"></a>

## Eigen::PastixBase::factorize

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 338 · function

```
void Eigen::PastixBase::factorize(ColSpMatrix & mat)
```

AST · строки 338–362

```
341 Вызывает eigen_assert(m_analysisIsOk && "The analysis phase should be called before the factorization phase")
342 Записывает в m_iparm(IPARM_START_TASK) значение API_TASK_NUMFACT
343 Записывает в m_iparm(IPARM_END_TASK) значение API_TASK_NUMFACT
344 Записывает в m_size значение internal::convert_index<int>(mat.rows())
346 Вызывает internal::eigen_pastix(&m_pastixdata, MPI_COMM_WORLD, m_size, mat.outerIndexPtr(), mat.innerIndexPtr(), mat.valuePtr(), m_perm.data(), m_invp.data(), 0, 0, m_iparm.data(), m_dparm.data())
350 Если (m_iparm(IPARM_ERROR_NUMBER))
352   Записывает в m_info значение NumericalIssue
353   Записывает в m_factorizationIsOk значение false
354   Записывает в m_isInitialized значение false
356 Иначе
358   Записывает в m_info значение Success
359   Записывает в m_factorizationIsOk значение true
360   Записывает в m_isInitialized значение true
```

<a id="sym-1797185"></a>

## Eigen::PastixBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 367 · function

```
bool Eigen::PastixBase::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & x) const
```

AST · строки 367–388

```
369 Вызывает eigen_assert(m_isInitialized && "The matrix should be factorized first")
370 Вызывает EIGEN_STATIC_ASSERT((Dest::Flags&RowMajorBit)==0, THIS_METHOD_IS_ONLY_FOR_COLUMN_MAJOR_MATRICES)
372 Объявляет — int rhs = 1;
374 Записывает в x значение b
376 Цикл — for (int i = 0; i < b.cols(); i++)
377   Записывает в m_iparm[IPARM_START_TASK] значение API_TASK_SOLVE
378   Записывает в m_iparm[IPARM_END_TASK] значение API_TASK_REFINE
380   Вызывает internal::eigen_pastix(&m_pastixdata, MPI_COMM_WORLD, internal::convert_index<int>(x.rows()), 0, 0, 0, m_perm.data(), m_invp.data(), &x(0, i), rhs, m_iparm.data(), m_dparm.data())
385 Записывает в m_info значение m_iparm(IPARM_ERROR_NUMBER)==0 ? Success : NumericalIssue
387 Возвращает m_iparm(IPARM_ERROR_NUMBER)==0
```

<a id="sym-1797186"></a>

## Eigen::PastixLU::PastixLU

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 421 · function

```
Eigen::PastixLU::PastixLU()
```

AST · строки 421–424

```
421 Инициализирует — : Base()
423 Вызывает init()
```

<a id="sym-1797187"></a>

## Eigen::PastixLU::PastixLU

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 426 · function

```
Eigen::PastixLU::PastixLU(const MatrixType & matrix)
```

AST · строки 426–430

```
426 Инициализирует — :Base()
428 Вызывает init()
429 Вызывает compute(matrix)
```

<a id="sym-1797188"></a>

## Eigen::PastixLU::compute

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 436 · function

```
void Eigen::PastixLU::compute(const MatrixType & matrix)
```

AST · строки 436–442

```
438 Записывает в m_structureIsUptodate значение false
439 Объявляет — ColSpMatrix temp;
440 Вызывает grabMatrix(matrix, temp)
441 Вызывает Base::compute(temp)
```

<a id="sym-1797189"></a>

## Eigen::PastixLU::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 448 · function

```
void Eigen::PastixLU::analyzePattern(const MatrixType & matrix)
```

AST · строки 448–454

```
450 Записывает в m_structureIsUptodate значение false
451 Объявляет — ColSpMatrix temp;
452 Вызывает grabMatrix(matrix, temp)
453 Вызывает Base::analyzePattern(temp)
```

<a id="sym-1797190"></a>

## Eigen::PastixLU::factorize

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 461 · function

```
void Eigen::PastixLU::factorize(const MatrixType & matrix)
```

AST · строки 461–466

```
463 Объявляет — ColSpMatrix temp;
464 Вызывает grabMatrix(matrix, temp)
465 Вызывает Base::factorize(temp)
```

<a id="sym-1797191"></a>

## Eigen::PastixLU::init

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 469 · function

```
void Eigen::PastixLU::init()
```

AST · строки 469–474

```
471 Записывает в m_structureIsUptodate значение false
472 Записывает в m_iparm(IPARM_SYM) значение API_SYM_NO
473 Записывает в m_iparm(IPARM_FACTORIZATION) значение API_FACT_LU
```

<a id="sym-1797192"></a>

## Eigen::PastixLU::grabMatrix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 476 · function

```
void Eigen::PastixLU::grabMatrix(const MatrixType & matrix,ColSpMatrix & out)
```

AST · строки 476–498

```
478 Если (IsStrSym)
479   Записывает в out значение matrix
480 Иначе
482   Если (!m_structureIsUptodate)
485     Записывает в m_transposedStructure значение matrix.transpose()
488     Цикл — for (Index j=0; j<m_transposedStructure.outerSize(); ++j)
489       Цикл — for(typename ColSpMatrix::InnerIterator it(m_transposedStructure, j); it; ++it)
490         Записывает в it.valueRef() значение 0.0
492     Записывает в m_structureIsUptodate значение true
495   Записывает в out значение m_transposedStructure + matrix
497 Вызывает internal::c_to_fortran_numbering(out)
```

<a id="sym-1797193"></a>

## Eigen::PastixLLT::PastixLLT

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 533 · function

```
Eigen::PastixLLT::PastixLLT()
```

AST · строки 533–536

```
533 Инициализирует — : Base()
535 Вызывает init()
```

<a id="sym-1797194"></a>

## Eigen::PastixLLT::PastixLLT

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 538 · function

```
Eigen::PastixLLT::PastixLLT(const MatrixType & matrix)
```

AST · строки 538–542

```
538 Инициализирует — :Base()
540 Вызывает init()
541 Вызывает compute(matrix)
```

<a id="sym-1797195"></a>

## Eigen::PastixLLT::compute

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 547 · function

```
void Eigen::PastixLLT::compute(const MatrixType & matrix)
```

AST · строки 547–552

```
549 Объявляет — ColSpMatrix temp;
550 Вызывает grabMatrix(matrix, temp)
551 Вызывает Base::compute(temp)
```

<a id="sym-1797196"></a>

## Eigen::PastixLLT::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 558 · function

```
void Eigen::PastixLLT::analyzePattern(const MatrixType & matrix)
```

AST · строки 558–563

```
560 Объявляет — ColSpMatrix temp;
561 Вызывает grabMatrix(matrix, temp)
562 Вызывает Base::analyzePattern(temp)
```

<a id="sym-1797197"></a>

## Eigen::PastixLLT::factorize

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 567 · function

```
void Eigen::PastixLLT::factorize(const MatrixType & matrix)
```

AST · строки 567–572

```
569 Объявляет — ColSpMatrix temp;
570 Вызывает grabMatrix(matrix, temp)
571 Вызывает Base::factorize(temp)
```

<a id="sym-1797198"></a>

## Eigen::PastixLLT::init

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 576 · function

```
void Eigen::PastixLLT::init()
```

AST · строки 576–580

```
578 Записывает в m_iparm(IPARM_SYM) значение API_SYM_YES
579 Записывает в m_iparm(IPARM_FACTORIZATION) значение API_FACT_LLT
```

<a id="sym-1797199"></a>

## Eigen::PastixLLT::grabMatrix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 582 · function

```
void Eigen::PastixLLT::grabMatrix(const MatrixType & matrix,ColSpMatrix & out)
```

AST · строки 582–588

```
584 Вызывает out.resize(matrix.rows(), matrix.cols())
586 Записывает в out.template selfadjointView<Lower>() значение matrix.template selfadjointView<UpLo>()
587 Вызывает internal::c_to_fortran_numbering(out)
```

<a id="sym-1797200"></a>

## Eigen::PastixLDLT::PastixLDLT

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 617 · function

```
Eigen::PastixLDLT::PastixLDLT()
```

AST · строки 617–620

```
617 Инициализирует — :Base()
619 Вызывает init()
```

<a id="sym-1797201"></a>

## Eigen::PastixLDLT::PastixLDLT

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 622 · function

```
Eigen::PastixLDLT::PastixLDLT(const MatrixType & matrix)
```

AST · строки 622–626

```
622 Инициализирует — :Base()
624 Вызывает init()
625 Вызывает compute(matrix)
```

<a id="sym-1797202"></a>

## Eigen::PastixLDLT::compute

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 631 · function

```
void Eigen::PastixLDLT::compute(const MatrixType & matrix)
```

AST · строки 631–636

```
633 Объявляет — ColSpMatrix temp;
634 Вызывает grabMatrix(matrix, temp)
635 Вызывает Base::compute(temp)
```

<a id="sym-1797203"></a>

## Eigen::PastixLDLT::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 642 · function

```
void Eigen::PastixLDLT::analyzePattern(const MatrixType & matrix)
```

AST · строки 642–647

```
644 Объявляет — ColSpMatrix temp;
645 Вызывает grabMatrix(matrix, temp)
646 Вызывает Base::analyzePattern(temp)
```

<a id="sym-1797204"></a>

## Eigen::PastixLDLT::factorize

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 651 · function

```
void Eigen::PastixLDLT::factorize(const MatrixType & matrix)
```

AST · строки 651–656

```
653 Объявляет — ColSpMatrix temp;
654 Вызывает grabMatrix(matrix, temp)
655 Вызывает Base::factorize(temp)
```

<a id="sym-1797205"></a>

## Eigen::PastixLDLT::init

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 661 · function

```
void Eigen::PastixLDLT::init()
```

AST · строки 661–665

```
663 Записывает в m_iparm(IPARM_SYM) значение API_SYM_YES
664 Записывает в m_iparm(IPARM_FACTORIZATION) значение API_FACT_LDLT
```

<a id="sym-1797206"></a>

## Eigen::PastixLDLT::grabMatrix

Source/ThirdParty/Eigen/Eigen/src/PaStiXSupport/PaStiXSupport.h, строка 667 · function

```
void Eigen::PastixLDLT::grabMatrix(const MatrixType & matrix,ColSpMatrix & out)
```

AST · строки 667–673

```
670 Вызывает out.resize(matrix.rows(), matrix.cols())
671 Записывает в out.template selfadjointView<Lower>() значение matrix.template selfadjointView<UpLo>()
672 Вызывает internal::c_to_fortran_numbering(out)
```

<a id="sym-1797207"></a>

## Eigen::internal::pardiso_run_selector::run

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 46 · function

```
IndexType Eigen::internal::pardiso_run_selector::run(_MKL_DSS_HANDLE_t pt,IndexType maxfct,IndexType mnum,IndexType type,IndexType phase,IndexType n,void * a,IndexType * ia,IndexType * ja,IndexType * perm,IndexType nrhs,IndexType * iparm,IndexType msglvl,void * b,void * x)
```

AST · строки 46–52

```
49 Объявляет — IndexType error = 0;
50 Вызывает ::pardiso(pt, &maxfct, &mnum, &type, &phase, &n, a, ia, ja, perm, &nrhs, iparm, &msglvl, b, x, &error)
51 Возвращает error
```

<a id="sym-1797208"></a>

## Eigen::internal::pardiso_run_selector::run

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 58 · function

```
IndexType Eigen::internal::pardiso_run_selector::run(_MKL_DSS_HANDLE_t pt,IndexType maxfct,IndexType mnum,IndexType type,IndexType phase,IndexType n,void * a,IndexType * ia,IndexType * ja,IndexType * perm,IndexType nrhs,IndexType * iparm,IndexType msglvl,void * b,void * x)
```

AST · строки 58–64

```
61 Объявляет — IndexType error = 0;
62 Вызывает ::pardiso_64(pt, &maxfct, &mnum, &type, &phase, &n, a, ia, ja, perm, &nrhs, iparm, &msglvl, b, x, &error)
63 Возвращает error
```

<a id="sym-1797209"></a>

## Eigen::PardisoImpl::PardisoImpl

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 125 · function

```
Eigen::PardisoImpl::PardisoImpl()
```

AST · строки 125–132

```
126 Инициализирует — : m_analysisIsOk(false), m_factorizationIsOk(false)
128 Вызывает eigen_assert((sizeof(StorageIndex) >= sizeof(_INTEGER_t) && sizeof(StorageIndex) <= 8) && "Non-supported index type")
129 Вызывает m_iparm.setZero()
130 Записывает в m_msglvl значение 0
131 Записывает в m_isInitialized значение false
```

<a id="sym-1797210"></a>

## Eigen::PardisoImpl::~PardisoImpl

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 134 · function

```
Eigen::PardisoImpl::~PardisoImpl()
```

Передаёт управление pardisoRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает pardisoRelease()
```

<a id="sym-1797211"></a>

## Eigen::PardisoImpl::cols

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 139 · function

```
Index Eigen::PardisoImpl::cols() const
```

AST · строки 139–139

```
139 Возвращает m_size
```

<a id="sym-1797212"></a>

## Eigen::PardisoImpl::rows

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 140 · function

```
Index Eigen::PardisoImpl::rows() const
```

AST · строки 140–140

```
140 Возвращает m_size
```

<a id="sym-1797213"></a>

## Eigen::PardisoImpl::info

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 147 · function

```
ComputationInfo Eigen::PardisoImpl::info() const
```

AST · строки 147–151

```
149 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
150 Возвращает m_info
```

<a id="sym-1797214"></a>

## Eigen::PardisoImpl::pardisoParameterArray

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 156 · function

```
ParameterType & Eigen::PardisoImpl::pardisoParameterArray()
```

Границы Ctags · строки 156–159

```
158 Возвращает m_iparm
```

<a id="sym-1797215"></a>

## Eigen::PardisoImpl::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 167 · prototype

```
Derived & Eigen::PardisoImpl::analyzePattern(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797223)

Комментарий исходника

```
Performs a symbolic decomposition on the sparcity of \a matrix.

This function is particularly useful when solving for several problems having the same structure.

\sa factorize()
```

<a id="sym-1797216"></a>

## Eigen::PardisoImpl::factorize

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 175 · prototype

```
Derived & Eigen::PardisoImpl::factorize(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797224)

Комментарий исходника

```
Performs a numeric decomposition of \a matrix

The given matrix must has the same sparcity than the matrix on which the symbolic decomposition has been performed.

\sa analyzePattern()
```

<a id="sym-1797217"></a>

## Eigen::PardisoImpl::compute

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 177 · prototype

```
Derived & Eigen::PardisoImpl::compute(const MatrixType & matrix)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797222)

<a id="sym-1797218"></a>

## Eigen::PardisoImpl::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 180 · prototype

```
void Eigen::PardisoImpl::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797219"></a>

## Eigen::PardisoImpl::pardisoRelease

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 183 · function

```
void Eigen::PardisoImpl::pardisoRelease()
```

AST · строки 183–191

```
185 Если (m_isInitialized)
187   Вызывает internal::pardiso_run_selector<StorageIndex>::run(m_pt, 1, 1, m_type, -1, internal::convert_index<StorageIndex>(m_size),0, 0, 0, m_perm.data(), 0, m_iparm.data(), m_msglvl, NULL, NULL)
189   Записывает в m_isInitialized значение false
```

<a id="sym-1797220"></a>

## Eigen::PardisoImpl::pardisoInit

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 193 · function

```
void Eigen::PardisoImpl::pardisoInit(int type)
```

AST · строки 193–227

```
195 Записывает в m_type значение type
196 Объявляет — bool symmetric = std::abs(m_type) < 10;
197 Записывает в m_iparm[0] значение 1
198 Записывает в m_iparm[1] значение 2
199 Записывает в m_iparm[2] значение 0
200 Записывает в m_iparm[3] значение 0
201 Записывает в m_iparm[4] значение 0
202 Записывает в m_iparm[5] значение 0
203 Записывает в m_iparm[6] значение 0
204 Записывает в m_iparm[7] значение 2
205 Записывает в m_iparm[8] значение 0
206 Записывает в m_iparm[9] значение 13
207 Записывает в m_iparm[10] значение symmetric ? 0 : 1
208 Записывает в m_iparm[11] значение 0
209 Записывает в m_iparm[12] значение symmetric ? 0 : 1
211 Записывает в m_iparm[13] значение 0
212 Записывает в m_iparm[14] значение 0
213 Записывает в m_iparm[15] значение 0
214 Записывает в m_iparm[16] значение 0
215 Записывает в m_iparm[17] значение -1
216 Записывает в m_iparm[18] значение -1
217 Записывает в m_iparm[19] значение 0
219 Записывает в m_iparm[20] значение 0
220 Записывает в m_iparm[26] значение 0
221 Записывает в m_iparm[27] значение (sizeof(RealScalar) == 4) ? 1 : 0
222 Записывает в m_iparm[34] значение 1
223 Записывает в m_iparm[36] значение 0
224 Записывает в m_iparm[59] значение 0
226 Вызывает memset(m_pt, 0, sizeof(m_pt))
```

<a id="sym-1797221"></a>

## Eigen::PardisoImpl::manageErrorCode

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 232 · function

```
void Eigen::PardisoImpl::manageErrorCode(Index error) const
```

AST · строки 232–246

```
234 Выбор ветви — switch(error)
236   Ветка 0
237     Записывает в m_info значение Success
238     Выходит из ближайшего цикла или switch — break;
239   Ветка -4
240   Ветка -7
241     Записывает в m_info значение NumericalIssue
242     Выходит из ближайшего цикла или switch — break;
243   Ветка default
244     Записывает в m_info значение InvalidInput
```

<a id="sym-1797222"></a>

## Eigen::PardisoImpl::compute

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 260 · function

```
Derived & Eigen::PardisoImpl::compute(const MatrixType & a)
```

Границы Ctags · строки 260–278

```
262 Записывает в m_size значение a.rows()
263 Вызывает eigen_assert(a.rows() == a.cols())
265 Вызывает pardisoRelease()
266 Вызывает m_perm.setZero(m_size)
267 Вызывает derived().getMatrix(a)
269 Объявляет — Index error;
270 Записывает в error значение internal::pardiso_run_selector<StorageIndex>::run(m_pt, 1, 1, m_type, 12, internal::convert_index<StorageIndex>(m_size), m_matrix.valuePtr(), m_matrix.outerIndexPtr(), m_matrix.innerIndexPtr(), m_perm.data(), 0, m_iparm.data(), m_msglvl, NULL, NULL)
273 Вызывает manageErrorCode(error)
274 Записывает в m_analysisIsOk значение true
275 Записывает в m_factorizationIsOk значение true
276 Записывает в m_isInitialized значение true
277 Возвращает derived()
```

<a id="sym-1797223"></a>

## Eigen::PardisoImpl::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 281 · function

```
Derived & Eigen::PardisoImpl::analyzePattern(const MatrixType & a)
```

Границы Ctags · строки 281–300

```
283 Записывает в m_size значение a.rows()
284 Вызывает eigen_assert(m_size == a.cols())
286 Вызывает pardisoRelease()
287 Вызывает m_perm.setZero(m_size)
288 Вызывает derived().getMatrix(a)
290 Объявляет — Index error;
291 Записывает в error значение internal::pardiso_run_selector<StorageIndex>::run(m_pt, 1, 1, m_type, 11, internal::convert_index<StorageIndex>(m_size), m_matrix.valuePtr(), m_matrix.outerIndexPtr(), m_matrix.innerIndexPtr(), m_perm.data(), 0, m_iparm.data(), m_msglvl, NULL, NULL)
295 Вызывает manageErrorCode(error)
296 Записывает в m_analysisIsOk значение true
297 Записывает в m_factorizationIsOk значение false
298 Записывает в m_isInitialized значение true
299 Возвращает derived()
```

<a id="sym-1797224"></a>

## Eigen::PardisoImpl::factorize

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 303 · function

```
Derived & Eigen::PardisoImpl::factorize(const MatrixType & a)
```

Границы Ctags · строки 303–318

```
305 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
306 Вызывает eigen_assert(m_size == a.rows() && m_size == a.cols())
308 Вызывает derived().getMatrix(a)
310 Объявляет — Index error;
311 Записывает в error значение internal::pardiso_run_selector<StorageIndex>::run(m_pt, 1, 1, m_type, 22, internal::convert_index<StorageIndex>(m_size), m_matrix.valuePtr(), m_matrix.outerIndexPtr(), m_matrix.innerIndexPtr(), m_perm.data(), 0, m_iparm.data(), m_msglvl, NULL, NULL)
315 Вызывает manageErrorCode(error)
316 Записывает в m_factorizationIsOk значение true
317 Возвращает derived()
```

<a id="sym-1797225"></a>

## Eigen::PardisoImpl::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 322 · function

```
void Eigen::PardisoImpl::_solve_impl(const MatrixBase<BDerived> & b,MatrixBase<XDerived> & x) const
```

AST · строки 322–364

```
324 Если (m_iparm[0] == 0)
326   Записывает в m_info значение InvalidInput
327   Завершает вызов без значения
331 Объявляет — Index nrhs = Index(b.cols());
332 Вызывает eigen_assert(m_size==b.rows())
333 Вызывает eigen_assert(((MatrixBase<BDerived>::Flags & RowMajorBit) == 0 || nrhs == 1) && "Row-major right hand sides are not supported")
334 Вызывает eigen_assert(((MatrixBase<XDerived>::Flags & RowMajorBit) == 0 || nrhs == 1) && "Row-major matrices of unknowns are not supported")
335 Вызывает eigen_assert(((nrhs == 1) || b.outerStride() == b.rows()))
347 Объявляет — Scalar* rhs_ptr = const_cast<Scalar*>(b.derived().data());
348 Объявляет — Matrix<Scalar,Dynamic,Dynamic,ColMajor> tmp;
351 Если (rhs_ptr == x.derived().data())
353   Записывает в tmp значение b
354   Записывает в rhs_ptr значение tmp.data()
357 Объявляет — Index error;
358 Записывает в error значение internal::pardiso_run_selector<StorageIndex>::run(m_pt, 1, 1, m_type, 33, internal::convert_index<StorageIndex>(m_size), m_matrix.valuePtr(), m_matrix.outerIndexPtr(), m_matrix.innerIndexPtr(), m_perm.data(), internal::convert_index<StorageIndex>(nrhs), m_iparm.data(), m_msglvl, rhs_ptr, x.derived().data())
363 Вызывает manageErrorCode(error)
```

<a id="sym-1797226"></a>

## Eigen::PardisoLU::PardisoLU

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 401 · function

```
Eigen::PardisoLU::PardisoLU()
```

AST · строки 401–405

```
402 Инициализирует — : Base()
404 Вызывает pardisoInit(Base::ScalarIsComplex ? 13 : 11)
```

<a id="sym-1797227"></a>

## Eigen::PardisoLU::PardisoLU

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 407 · function

```
Eigen::PardisoLU::PardisoLU(const MatrixType & matrix)
```

AST · строки 407–412

```
408 Инициализирует — : Base()
410 Вызывает pardisoInit(Base::ScalarIsComplex ? 13 : 11)
411 Вызывает compute(matrix)
```

<a id="sym-1797228"></a>

## Eigen::PardisoLU::getMatrix

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 414 · function

```
void Eigen::PardisoLU::getMatrix(const MatrixType & matrix)
```

AST · строки 414–418

```
416 Записывает в m_matrix значение matrix
417 Вызывает m_matrix.makeCompressed()
```

<a id="sym-1797229"></a>

## Eigen::PardisoLLT::PardisoLLT

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 457 · function

```
Eigen::PardisoLLT::PardisoLLT()
```

AST · строки 457–461

```
458 Инициализирует — : Base()
460 Вызывает pardisoInit(Base::ScalarIsComplex ? 4 : 2)
```

<a id="sym-1797230"></a>

## Eigen::PardisoLLT::PardisoLLT

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 463 · function

```
Eigen::PardisoLLT::PardisoLLT(const MatrixType & matrix)
```

AST · строки 463–468

```
464 Инициализирует — : Base()
466 Вызывает pardisoInit(Base::ScalarIsComplex ? 4 : 2)
467 Вызывает compute(matrix)
```

<a id="sym-1797231"></a>

## Eigen::PardisoLLT::getMatrix

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 472 · function

```
void Eigen::PardisoLLT::getMatrix(const MatrixType & matrix)
```

AST · строки 472–479

```
475 Объявляет — PermutationMatrix<Dynamic,Dynamic,StorageIndex> p_null;
476 Вызывает m_matrix.resize(matrix.rows(), matrix.cols())
477 Записывает в m_matrix.template selfadjointView<Upper>() значение matrix.template selfadjointView<UpLo>().twistedBy(p_null)
478 Вызывает m_matrix.makeCompressed()
```

<a id="sym-1797232"></a>

## Eigen::PardisoLDLT::PardisoLDLT

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 520 · function

```
Eigen::PardisoLDLT::PardisoLDLT()
```

AST · строки 520–524

```
521 Инициализирует — : Base()
523 Вызывает pardisoInit(Base::ScalarIsComplex ? ( bool(Options&Symmetric) ? 6 : -4 ) : -2)
```

<a id="sym-1797233"></a>

## Eigen::PardisoLDLT::PardisoLDLT

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 526 · function

```
Eigen::PardisoLDLT::PardisoLDLT(const MatrixType & matrix)
```

AST · строки 526–531

```
527 Инициализирует — : Base()
529 Вызывает pardisoInit(Base::ScalarIsComplex ? ( bool(Options&Symmetric) ? 6 : -4 ) : -2)
530 Вызывает compute(matrix)
```

<a id="sym-1797234"></a>

## Eigen::PardisoLDLT::getMatrix

Source/ThirdParty/Eigen/Eigen/src/PardisoSupport/PardisoSupport.h, строка 533 · function

```
void Eigen::PardisoLDLT::getMatrix(const MatrixType & matrix)
```

AST · строки 533–540

```
536 Объявляет — PermutationMatrix<Dynamic,Dynamic,StorageIndex> p_null;
537 Вызывает m_matrix.resize(matrix.rows(), matrix.cols())
538 Записывает в m_matrix.template selfadjointView<Upper>() значение matrix.template selfadjointView<UpLo>().twistedBy(p_null)
539 Вызывает m_matrix.makeCompressed()
```

<a id="sym-1797235"></a>

## Eigen::ColPivHouseholderQR::ColPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 85 · function

```
Eigen::ColPivHouseholderQR::ColPivHouseholderQR()
```

AST · строки 85–94

```
86 Инициализирует — : m_qr(), m_hCoeffs(), m_colsPermutation(), m_colsTranspositions(), m_temp(), m_colNormsUpdated(), m_colNormsDirect(), m_isInitialized(false), m_usePrescribedThreshold(false)
94 Пустое тело функции.
```

<a id="sym-1797236"></a>

## Eigen::ColPivHouseholderQR::ColPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 102 · function

```
Eigen::ColPivHouseholderQR::ColPivHouseholderQR(Index rows,Index cols)
```

AST · строки 102–111

```
103 Инициализирует — : m_qr(rows, cols), m_hCoeffs((std::min)(rows,cols)), m_colsPermutation(PermIndexType(cols)), m_colsTranspositions(cols), m_temp(cols), m_colNormsUpdated(cols), m_colNormsDirect(cols), m_isInitialized(false), m_usePrescribedThreshold(false)
111 Пустое тело функции.
```

<a id="sym-1797237"></a>

## Eigen::ColPivHouseholderQR::ColPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 126 · function

```
Eigen::ColPivHouseholderQR::ColPivHouseholderQR(const EigenBase<InputType> & matrix)
```

AST · строки 126–138

```
127 Инициализирует — : m_qr(matrix.rows(), matrix.cols()), m_hCoeffs((std::min)(matrix.rows(),matrix.cols())), m_colsPermutation(PermIndexType(matrix.cols())), m_colsTranspositions(matrix.cols()), m_temp(matrix.cols()), m_colNormsUpdated(matrix.cols()), m_colNormsDirect(matrix.cols()), m_isInitialized(false), m_usePrescribedThreshold(false)
137 Вызывает compute(matrix.derived())
```

<a id="sym-1797238"></a>

## Eigen::ColPivHouseholderQR::ColPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 147 · function

```
Eigen::ColPivHouseholderQR::ColPivHouseholderQR(EigenBase<InputType> & matrix)
```

AST · строки 147–159

```
148 Инициализирует — : m_qr(matrix.derived()), m_hCoeffs((std::min)(matrix.rows(),matrix.cols())), m_colsPermutation(PermIndexType(matrix.cols())), m_colsTranspositions(matrix.cols()), m_temp(matrix.cols()), m_colNormsUpdated(matrix.cols()), m_colNormsDirect(matrix.cols()), m_isInitialized(false), m_usePrescribedThreshold(false)
158 Вызывает computeInPlace()
```

<a id="sym-1797239"></a>

## Eigen::ColPivHouseholderQR::solve

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 178 · prototype

```
const Solve<ColPivHouseholderQR,Rhs> Eigen::ColPivHouseholderQR::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797240"></a>

## Eigen::ColPivHouseholderQR::householderQ

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 181 · prototype

```
HouseholderSequenceType Eigen::ColPivHouseholderQR::householderQ() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797274)

<a id="sym-1797241"></a>

## Eigen::ColPivHouseholderQR::matrixQ

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 182 · function

```
HouseholderSequenceType Eigen::ColPivHouseholderQR::matrixQ() const
```

Возвращает результат householderQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает householderQ()
```

<a id="sym-1797242"></a>

## Eigen::ColPivHouseholderQR::matrixQR

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 189 · function

```
const MatrixType & Eigen::ColPivHouseholderQR::matrixQR() const
```

Границы Ctags · строки 189–193

```
191 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
192 Возвращает m_qr
```

<a id="sym-1797243"></a>

## Eigen::ColPivHouseholderQR::matrixR

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 204 · function

```
const MatrixType & Eigen::ColPivHouseholderQR::matrixR() const
```

Границы Ctags · строки 204–208

```
206 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
207 Возвращает m_qr
```

<a id="sym-1797244"></a>

## Eigen::ColPivHouseholderQR::compute

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 211 · prototype

```
ColPivHouseholderQR & Eigen::ColPivHouseholderQR::compute(const EigenBase<InputType> & matrix)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-1798.md#sym-1797237)

<a id="sym-1797245"></a>

## Eigen::ColPivHouseholderQR::colsPermutation

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 214 · function

```
const PermutationType & Eigen::ColPivHouseholderQR::colsPermutation() const
```

Границы Ctags · строки 214–218

```
216 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
217 Возвращает m_colsPermutation
```

<a id="sym-1797246"></a>

## Eigen::ColPivHouseholderQR::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 233 · prototype

```
MatrixType::RealScalar Eigen::ColPivHouseholderQR::absDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797267)

Комментарий исходника

```
\returns the absolute value of the determinant of the matrix of which
*this is the QR decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the QR decomposition has already been computed.

\note This is only for square matrices.

\warning a determinant can be very big or small, so for matrices
of large enough dimension, there is a risk of overflow/underflow.
One way to work around that is to use logAbsDeterminant() instead.

\sa logAbsDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797247"></a>

## Eigen::ColPivHouseholderQR::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 247 · prototype

```
MatrixType::RealScalar Eigen::ColPivHouseholderQR::logAbsDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797268)

Комментарий исходника

```
\returns the natural log of the absolute value of the determinant of the matrix of which
*this is the QR decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the QR decomposition has already been computed.

\note This is only for square matrices.

\note This method is useful to work around the risk of overflow/underflow that's inherent
to determinant computation.

\sa absDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797248"></a>

## Eigen::ColPivHouseholderQR::rank

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 255 · function

```
Index Eigen::ColPivHouseholderQR::rank() const
```

AST · строки 255–264

```
257 Объявляет — using std::abs;
258 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
259 Объявляет — RealScalar premultiplied_threshold = abs(m_maxpivot) * threshold();
260 Объявляет — Index result = 0;
261 Цикл — for(Index i = 0; i < m_nonzero_pivots; ++i)
262   Обновляет result операцией += с (abs(m_qr.coeff(i,i)) > premultiplied_threshold)
263 Возвращает result
```

<a id="sym-1797249"></a>

## Eigen::ColPivHouseholderQR::dimensionOfKernel

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 272 · function

```
Index Eigen::ColPivHouseholderQR::dimensionOfKernel() const
```

AST · строки 272–276

```
274 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
275 Возвращает cols() - rank()
```

<a id="sym-1797250"></a>

## Eigen::ColPivHouseholderQR::isInjective

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 285 · function

```
bool Eigen::ColPivHouseholderQR::isInjective() const
```

AST · строки 285–289

```
287 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
288 Возвращает rank() == cols()
```

<a id="sym-1797251"></a>

## Eigen::ColPivHouseholderQR::isSurjective

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 298 · function

```
bool Eigen::ColPivHouseholderQR::isSurjective() const
```

AST · строки 298–302

```
300 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
301 Возвращает rank() == rows()
```

<a id="sym-1797252"></a>

## Eigen::ColPivHouseholderQR::isInvertible

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 310 · function

```
bool Eigen::ColPivHouseholderQR::isInvertible() const
```

AST · строки 310–314

```
312 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
313 Возвращает isInjective() && isSurjective()
```

<a id="sym-1797253"></a>

## Eigen::ColPivHouseholderQR::inverse

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 321 · function

```
const Inverse<ColPivHouseholderQR> Eigen::ColPivHouseholderQR::inverse() const
```

AST · строки 321–325

```
323 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
324 Возвращает Inverse<ColPivHouseholderQR>(*this)
```

<a id="sym-1797254"></a>

## Eigen::ColPivHouseholderQR::rows

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 327 · function

```
Index Eigen::ColPivHouseholderQR::rows() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает m_qr.rows()
```

<a id="sym-1797255"></a>

## Eigen::ColPivHouseholderQR::cols

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 328 · function

```
Index Eigen::ColPivHouseholderQR::cols() const
```

Возвращает результат m_qr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает m_qr.cols()
```

<a id="sym-1797256"></a>

## Eigen::ColPivHouseholderQR::hCoeffs

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 334 · function

```
const HCoeffsType & Eigen::ColPivHouseholderQR::hCoeffs() const
```

Границы Ctags · строки 334–334

```
334 Возвращает m_hCoeffs
```

<a id="sym-1797257"></a>

## Eigen::ColPivHouseholderQR::setThreshold

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 353 · function

```
ColPivHouseholderQR & Eigen::ColPivHouseholderQR::setThreshold(const RealScalar & threshold)
```

Границы Ctags · строки 353–358

```
355 Записывает в m_usePrescribedThreshold значение true
356 Записывает в m_prescribedThreshold значение threshold
357 Возвращает *this
```

<a id="sym-1797258"></a>

## Eigen::ColPivHouseholderQR::setThreshold

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 368 · function

```
ColPivHouseholderQR & Eigen::ColPivHouseholderQR::setThreshold(Default_t)
```

Границы Ctags · строки 368–372

```
370 Записывает в m_usePrescribedThreshold значение false
371 Возвращает *this
```

<a id="sym-1797259"></a>

## Eigen::ColPivHouseholderQR::threshold

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 378 · function

```
RealScalar Eigen::ColPivHouseholderQR::threshold() const
```

AST · строки 378–385

```
380 Вызывает eigen_assert(m_isInitialized || m_usePrescribedThreshold)
381 Возвращает m_usePrescribedThreshold ? m_prescribedThreshold // this formula comes from experimenting (see "LU precision tuning" thread on the list) // and turns out to be identical to Higham's formula used already in LDLt. : NumTraits<Scalar>::epsilon() * RealScalar(m_qr.diagonalSize())
```

<a id="sym-1797260"></a>

## Eigen::ColPivHouseholderQR::nonzeroPivots

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 394 · function

```
Index Eigen::ColPivHouseholderQR::nonzeroPivots() const
```

AST · строки 394–398

```
396 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
397 Возвращает m_nonzero_pivots
```

<a id="sym-1797261"></a>

## Eigen::ColPivHouseholderQR::maxPivot

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 403 · function

```
RealScalar Eigen::ColPivHouseholderQR::maxPivot() const
```

AST · строки 403–403

```
403 Возвращает m_maxpivot
```

<a id="sym-1797262"></a>

## Eigen::ColPivHouseholderQR::info

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 411 · function

```
ComputationInfo Eigen::ColPivHouseholderQR::info() const
```

AST · строки 411–415

```
413 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
414 Возвращает Success
```

<a id="sym-1797263"></a>

## Eigen::ColPivHouseholderQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 419 · prototype

```
void Eigen::ColPivHouseholderQR::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797271)

<a id="sym-1797264"></a>

## Eigen::ColPivHouseholderQR::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 422 · prototype

```
void Eigen::ColPivHouseholderQR::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797272)

<a id="sym-1797265"></a>

## Eigen::ColPivHouseholderQR::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 429 · function

```
void Eigen::ColPivHouseholderQR::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797266"></a>

## Eigen::ColPivHouseholderQR::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 434 · prototype

```
void Eigen::ColPivHouseholderQR::computeInPlace()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797270)

<a id="sym-1797267"></a>

## Eigen::ColPivHouseholderQR::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 450 · function

```
MatrixType::RealScalar Eigen::ColPivHouseholderQR::absDeterminant() const
```

AST · строки 450–456

```
452 Объявляет — using std::abs;
453 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
454 Вызывает eigen_assert(m_qr.rows() == m_qr.cols() && "You can't take the determinant of a non-square matrix!")
455 Возвращает abs(m_qr.diagonal().prod())
```

<a id="sym-1797268"></a>

## Eigen::ColPivHouseholderQR::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 459 · function

```
MatrixType::RealScalar Eigen::ColPivHouseholderQR::logAbsDeterminant() const
```

AST · строки 459–464

```
461 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
462 Вызывает eigen_assert(m_qr.rows() == m_qr.cols() && "You can't take the determinant of a non-square matrix!")
463 Возвращает m_qr.diagonal().cwiseAbs().array().log().sum()
```

<a id="sym-1797269"></a>

## Eigen::ColPivHouseholderQR::compute

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 474 · function

```
ColPivHouseholderQR<MatrixType> & Eigen::ColPivHouseholderQR::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 474–479

```
476 Записывает в m_qr значение matrix.derived()
477 Вызывает computeInPlace()
478 Возвращает *this
```

<a id="sym-1797270"></a>

## Eigen::ColPivHouseholderQR::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 482 · function

```
void Eigen::ColPivHouseholderQR::computeInPlace()
```

AST · строки 482–582

```
484 Вызывает check_template_parameters()
487 Вызывает eigen_assert(m_qr.cols()<=NumTraits<int>::highest())
489 Объявляет — using std::abs;
491 Объявляет — Index rows = m_qr.rows();
492 Объявляет — Index cols = m_qr.cols();
493 Объявляет — Index size = m_qr.diagonalSize();
495 Вызывает m_hCoeffs.resize(size)
497 Вызывает m_temp.resize(cols)
499 Вызывает m_colsTranspositions.resize(m_qr.cols())
500 Объявляет — Index number_of_transpositions = 0;
502 Вызывает m_colNormsUpdated.resize(cols)
503 Вызывает m_colNormsDirect.resize(cols)
504 Цикл — for (Index k = 0; k < cols; ++k)
507   Записывает в m_colNormsDirect.coeffRef(k) значение m_qr.col(k).norm()
508   Записывает в m_colNormsUpdated.coeffRef(k) значение m_colNormsDirect.coeffRef(k)
511 Объявляет — RealScalar threshold_helper = numext::abs2<RealScalar>(m_colNormsUpdated.maxCoeff() * NumTraits<RealScalar>::epsilon()) / RealScalar(rows);
512 Объявляет — RealScalar norm_downdate_threshold = numext::sqrt(NumTraits<RealScalar>::epsilon());
514 Записывает в m_nonzero_pivots значение size
515 Записывает в m_maxpivot значение RealScalar(0)
517 Цикл — for(Index k = 0; k < size; ++k)
520   Объявляет — Index biggest_col_index;
521   Объявляет — RealScalar biggest_col_sq_norm = numext::abs2(m_colNormsUpdated.tail(cols-k).maxCoeff(&biggest_col_index));
522   Обновляет biggest_col_index операцией += с k
526   Если (m_nonzero_pivots==size && biggest_col_sq_norm < threshold_helper * RealScalar(rows-k))
527     Записывает в m_nonzero_pivots значение k
530   Записывает в m_colsTranspositions.coeffRef(k) значение biggest_col_index
531   Если (k != biggest_col_index)
532     Вызывает m_qr.col(k).swap(m_qr.col(biggest_col_index))
533     Вызывает std::swap(m_colNormsUpdated.coeffRef(k), m_colNormsUpdated.coeffRef(biggest_col_index))
534     Вызывает std::swap(m_colNormsDirect.coeffRef(k), m_colNormsDirect.coeffRef(biggest_col_index))
535     Операция — ++number_of_transpositions
539   Объявляет — RealScalar beta;
540   Вызывает m_qr.col(k).tail(rows-k).makeHouseholderInPlace(m_hCoeffs.coeffRef(k), beta)
543   Записывает в m_qr.coeffRef(k,k) значение beta
546   Если (abs(beta) > m_maxpivot)
546     Записывает в m_maxpivot значение abs(beta)
549   Вызывает m_qr.bottomRightCorner(rows-k, cols-k-1) .applyHouseholderOnTheLeft(m_qr.col(k).tail(rows-k-1), m_hCoeffs.coeffRef(k), &m_temp.coeffRef(k+1))
553   Цикл — for (Index j = k + 1; j < cols; ++j)
558     Если (m_colNormsUpdated.coeffRef(j) != RealScalar(0))
559       Объявляет — RealScalar temp = abs(m_qr.coeffRef(k, j)) / m_colNormsUpdated.coeffRef(j);
560       Записывает в temp значение (RealScalar(1) + temp) * (RealScalar(1) - temp)
561       Записывает в temp значение temp < RealScalar(0) ? RealScalar(0) : temp
562       Объявляет — RealScalar temp2 = temp * numext::abs2<RealScalar>(m_colNormsUpdated.coeffRef(j) / m_colNormsDirect.coeffRef(j));
564       Если (temp2 <= norm_downdate_threshold)
567         Записывает в m_colNormsDirect.coeffRef(j) значение m_qr.col(j).tail(rows - k - 1).norm()
568         Записывает в m_colNormsUpdated.coeffRef(j) значение m_colNormsDirect.coeffRef(j)
569       Иначе
570         Обновляет m_colNormsUpdated.coeffRef(j) операцией *= с numext::sqrt(temp)
576 Вызывает m_colsPermutation.setIdentity(PermIndexType(cols))
577 Цикл — for(PermIndexType k = 0; k < size/*m_nonzero_pivots*/; ++k)
578   Вызывает m_colsPermutation.applyTranspositionOnTheRight(k, PermIndexType(m_colsTranspositions.coeff(k)))
580 Записывает в m_det_pq значение (number_of_transpositions%2) ? -1 : 1
581 Записывает в m_isInitialized значение true
```

<a id="sym-1797271"></a>

## Eigen::ColPivHouseholderQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 587 · function

```
void Eigen::ColPivHouseholderQR::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 587–607

```
589 Объявляет — const Index nonzero_pivots = nonzeroPivots();
591 Если (nonzero_pivots == 0)
593   Вызывает dst.setZero()
594   Завершает вызов без значения
597 Объявляет — typename RhsType::PlainObject c(rhs);
599 Вызывает c.applyOnTheLeft(householderQ().setLength(nonzero_pivots).adjoint() )
601 Вызывает m_qr.topLeftCorner(nonzero_pivots, nonzero_pivots) .template triangularView<Upper>() .solveInPlace(c.topRows(nonzero_pivots))
605 Цикл — for(Index i = 0; i < nonzero_pivots; ++i)
605   Записывает в dst.row(m_colsPermutation.indices().coeff(i)) значение c.row(i)
606 Цикл — for(Index i = nonzero_pivots; i < cols(); ++i)
606   Вызывает dst.row(m_colsPermutation.indices().coeff(i)).setZero()
```

<a id="sym-1797272"></a>

## Eigen::ColPivHouseholderQR::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 611 · function

```
void Eigen::ColPivHouseholderQR::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 611–632

```
613 Объявляет — const Index nonzero_pivots = nonzeroPivots();
615 Если (nonzero_pivots == 0)
617   Вызывает dst.setZero()
618   Завершает вызов без значения
621 Объявляет — typename RhsType::PlainObject c(m_colsPermutation.transpose()*rhs);
623 Вызывает m_qr.topLeftCorner(nonzero_pivots, nonzero_pivots) .template triangularView<Upper>() .transpose().template conjugateIf<Conjugate>() .solveInPlace(c.topRows(nonzero_pivots))
628 Записывает в dst.topRows(nonzero_pivots) значение c.topRows(nonzero_pivots)
629 Вызывает dst.bottomRows(rows()-nonzero_pivots).setZero()
631 Вызывает dst.applyOnTheLeft(householderQ().setLength(nonzero_pivots).template conjugateIf<!Conjugate>() )
```

<a id="sym-1797273"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 642 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename QrType::Scalar> &)
```

AST · строки 642–645

```
644 Записывает в dst значение src.nestedExpression().solve(MatrixType::Identity(src.rows(), src.cols()))
```

<a id="sym-1797274"></a>

## Eigen::ColPivHouseholderQR::householderQ

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 655 · function

```
ColPivHouseholderQR<MatrixType>::HouseholderSequenceType Eigen::ColPivHouseholderQR::householderQ() const
```

AST · строки 655–659

```
657 Вызывает eigen_assert(m_isInitialized && "ColPivHouseholderQR is not initialized.")
658 Возвращает HouseholderSequenceType(m_qr, m_hCoeffs.conjugate())
```

<a id="sym-1797275"></a>

## Eigen::MatrixBase::colPivHouseholderQr

Source/ThirdParty/Eigen/Eigen/src/QR/ColPivHouseholderQR.h, строка 667 · function

```
const ColPivHouseholderQR<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::colPivHouseholderQr() const
```

AST · строки 667–670

```
669 Возвращает ColPivHouseholderQR<PlainObject>(eval())
```

<a id="sym-1797276"></a>

## Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 90 · function

```
Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition()
```

AST · строки 90–90

```
90 Инициализирует — : m_cpqr(), m_zCoeffs(), m_temp()
90 Пустое тело функции.
```

<a id="sym-1797277"></a>

## Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 98 · function

```
Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition(Index rows,Index cols)
```

AST · строки 98–99

```
99 Инициализирует — : m_cpqr(rows, cols), m_zCoeffs((std::min)(rows, cols)), m_temp(cols)
99 Пустое тело функции.
```

<a id="sym-1797278"></a>

## Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 118 · function

```
Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition(const EigenBase<InputType> & matrix)
```

AST · строки 118–124

```
119 Инициализирует — : m_cpqr(matrix.rows(), matrix.cols()), m_zCoeffs((std::min)(matrix.rows(), matrix.cols())), m_temp(matrix.cols())
123 Вызывает compute(matrix.derived())
```

<a id="sym-1797279"></a>

## Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 133 · function

```
Eigen::CompleteOrthogonalDecomposition::CompleteOrthogonalDecomposition(EigenBase<InputType> & matrix)
```

AST · строки 133–139

```
134 Инициализирует — : m_cpqr(matrix.derived()), m_zCoeffs((std::min)(matrix.rows(), matrix.cols())), m_temp(matrix.cols())
138 Вызывает computeInPlace()
```

<a id="sym-1797280"></a>

## Eigen::CompleteOrthogonalDecomposition::solve

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 152 · prototype

```
const Solve<CompleteOrthogonalDecomposition,Rhs> Eigen::CompleteOrthogonalDecomposition::solve(const MatrixBase<Rhs> & b) const
```

Комментарий исходника

```
This method computes the minimum-norm solution X to a least squares
problem \f[\mathrm{minimize} \|A X - B\|, \f] where \b A is the matrix of
which \c *this is the complete orthogonal decomposition.

\param b the right-hand sides of the problem to solve.

\returns a solution.
```

<a id="sym-1797281"></a>

## Eigen::CompleteOrthogonalDecomposition::householderQ

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 156 · prototype

```
HouseholderSequenceType Eigen::CompleteOrthogonalDecomposition::householderQ(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797282"></a>

## Eigen::CompleteOrthogonalDecomposition::matrixQ

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 157 · function

```
HouseholderSequenceType Eigen::CompleteOrthogonalDecomposition::matrixQ(void) const
```

Возвращает результат m_cpqr.householderQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает m_cpqr.householderQ()
```

<a id="sym-1797283"></a>

## Eigen::CompleteOrthogonalDecomposition::matrixZ

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 161 · function

```
MatrixType Eigen::CompleteOrthogonalDecomposition::matrixZ() const
```

AST · строки 161–165

```
162 Объявляет — MatrixType Z = MatrixType::Identity(m_cpqr.cols(), m_cpqr.cols());
163 Вызывает applyZOnTheLeftInPlace<false>(Z)
164 Возвращает Z
```

<a id="sym-1797284"></a>

## Eigen::CompleteOrthogonalDecomposition::matrixQTZ

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 170 · function

```
const MatrixType & Eigen::CompleteOrthogonalDecomposition::matrixQTZ() const
```

Возвращает результат m_cpqr.matrixQR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–170

```
170 Возвращает m_cpqr.matrixQR()
```

<a id="sym-1797285"></a>

## Eigen::CompleteOrthogonalDecomposition::matrixT

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 183 · function

```
const MatrixType & Eigen::CompleteOrthogonalDecomposition::matrixT() const
```

Возвращает результат m_cpqr.matrixQR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–183

```
183 Возвращает m_cpqr.matrixQR()
```

<a id="sym-1797286"></a>

## Eigen::CompleteOrthogonalDecomposition::compute

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 186 · function

```
CompleteOrthogonalDecomposition & Eigen::CompleteOrthogonalDecomposition::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 186–191

```
188 Вызывает m_cpqr.compute(matrix)
189 Вызывает computeInPlace()
190 Возвращает *this
```

<a id="sym-1797287"></a>

## Eigen::CompleteOrthogonalDecomposition::colsPermutation

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 194 · function

```
const PermutationType & Eigen::CompleteOrthogonalDecomposition::colsPermutation() const
```

Возвращает результат m_cpqr.colsPermutation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 194–196

```
195 Возвращает m_cpqr.colsPermutation()
```

<a id="sym-1797288"></a>

## Eigen::CompleteOrthogonalDecomposition::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 211 · prototype

```
MatrixType::RealScalar Eigen::CompleteOrthogonalDecomposition::absDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797313)

Комментарий исходника

```
\returns the absolute value of the determinant of the matrix of which
*this is the complete orthogonal decomposition. It has only linear
complexity (that is, O(n) where n is the dimension of the square matrix)
as the complete orthogonal decomposition has already been computed.

\note This is only for square matrices.

\warning a determinant can be very big or small, so for matrices
of large enough dimension, there is a risk of overflow/underflow.
One way to work around that is to use logAbsDeterminant() instead.

\sa logAbsDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797289"></a>

## Eigen::CompleteOrthogonalDecomposition::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 226 · prototype

```
MatrixType::RealScalar Eigen::CompleteOrthogonalDecomposition::logAbsDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797314)

Комментарий исходника

```
\returns the natural log of the absolute value of the determinant of the
matrix of which *this is the complete orthogonal decomposition. It has
only linear complexity (that is, O(n) where n is the dimension of the
square matrix) as the complete orthogonal decomposition has already been
computed.

\note This is only for square matrices.

\note This method is useful to work around the risk of overflow/underflow
that's inherent to determinant computation.

\sa absDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797290"></a>

## Eigen::CompleteOrthogonalDecomposition::rank

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 235 · function

```
Index Eigen::CompleteOrthogonalDecomposition::rank() const
```

Возвращает результат m_cpqr.rank без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает m_cpqr.rank()
```

<a id="sym-1797291"></a>

## Eigen::CompleteOrthogonalDecomposition::dimensionOfKernel

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 244 · function

```
Index Eigen::CompleteOrthogonalDecomposition::dimensionOfKernel() const
```

Возвращает результат m_cpqr.dimensionOfKernel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает m_cpqr.dimensionOfKernel()
```

<a id="sym-1797292"></a>

## Eigen::CompleteOrthogonalDecomposition::isInjective

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 253 · function

```
bool Eigen::CompleteOrthogonalDecomposition::isInjective() const
```

Возвращает результат m_cpqr.isInjective без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает m_cpqr.isInjective()
```

<a id="sym-1797293"></a>

## Eigen::CompleteOrthogonalDecomposition::isSurjective

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 262 · function

```
bool Eigen::CompleteOrthogonalDecomposition::isSurjective() const
```

Возвращает результат m_cpqr.isSurjective без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает m_cpqr.isSurjective()
```

<a id="sym-1797294"></a>

## Eigen::CompleteOrthogonalDecomposition::isInvertible

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 271 · function

```
bool Eigen::CompleteOrthogonalDecomposition::isInvertible() const
```

Возвращает результат m_cpqr.isInvertible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает m_cpqr.isInvertible()
```

<a id="sym-1797295"></a>

## Eigen::CompleteOrthogonalDecomposition::pseudoInverse

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 278 · function

```
const Inverse<CompleteOrthogonalDecomposition> Eigen::CompleteOrthogonalDecomposition::pseudoInverse() const
```

AST · строки 278–282

```
280 Вызывает eigen_assert(m_cpqr.m_isInitialized && "CompleteOrthogonalDecomposition is not initialized.")
281 Возвращает Inverse<CompleteOrthogonalDecomposition>(*this)
```

<a id="sym-1797296"></a>

## Eigen::CompleteOrthogonalDecomposition::rows

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 284 · function

```
Index Eigen::CompleteOrthogonalDecomposition::rows() const
```

Возвращает результат m_cpqr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает m_cpqr.rows()
```

<a id="sym-1797297"></a>

## Eigen::CompleteOrthogonalDecomposition::cols

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 285 · function

```
Index Eigen::CompleteOrthogonalDecomposition::cols() const
```

Возвращает результат m_cpqr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает m_cpqr.cols()
```

<a id="sym-1797298"></a>

## Eigen::CompleteOrthogonalDecomposition::hCoeffs

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 292 · function

```
const HCoeffsType & Eigen::CompleteOrthogonalDecomposition::hCoeffs() const
```

Возвращает результат m_cpqr.hCoeffs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 292–292

```
292 Возвращает m_cpqr.hCoeffs()
```

<a id="sym-1797299"></a>

## Eigen::CompleteOrthogonalDecomposition::zCoeffs

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 299 · function

```
const HCoeffsType & Eigen::CompleteOrthogonalDecomposition::zCoeffs() const
```

Границы Ctags · строки 299–299

```
299 Возвращает m_zCoeffs
```

<a id="sym-1797300"></a>

## Eigen::CompleteOrthogonalDecomposition::setThreshold

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 320 · function

```
CompleteOrthogonalDecomposition & Eigen::CompleteOrthogonalDecomposition::setThreshold(const RealScalar & threshold)
```

Границы Ctags · строки 320–323

```
321 Вызывает m_cpqr.setThreshold(threshold)
322 Возвращает *this
```

<a id="sym-1797301"></a>

## Eigen::CompleteOrthogonalDecomposition::setThreshold

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 333 · function

```
CompleteOrthogonalDecomposition & Eigen::CompleteOrthogonalDecomposition::setThreshold(Default_t)
```

Границы Ctags · строки 333–336

```
334 Вызывает m_cpqr.setThreshold(Default)
335 Возвращает *this
```

<a id="sym-1797302"></a>

## Eigen::CompleteOrthogonalDecomposition::threshold

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 342 · function

```
RealScalar Eigen::CompleteOrthogonalDecomposition::threshold() const
```

Возвращает результат m_cpqr.threshold без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает m_cpqr.threshold()
```

<a id="sym-1797303"></a>

## Eigen::CompleteOrthogonalDecomposition::nonzeroPivots

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 351 · function

```
Index Eigen::CompleteOrthogonalDecomposition::nonzeroPivots() const
```

Возвращает результат m_cpqr.nonzeroPivots без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает m_cpqr.nonzeroPivots()
```

<a id="sym-1797304"></a>

## Eigen::CompleteOrthogonalDecomposition::maxPivot

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 356 · function

```
RealScalar Eigen::CompleteOrthogonalDecomposition::maxPivot() const
```

Возвращает результат m_cpqr.maxPivot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает m_cpqr.maxPivot()
```

<a id="sym-1797305"></a>

## Eigen::CompleteOrthogonalDecomposition::info

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 366 · function

```
ComputationInfo Eigen::CompleteOrthogonalDecomposition::info() const
```

AST · строки 366–369

```
367 Вызывает eigen_assert(m_cpqr.m_isInitialized && "Decomposition is not initialized.")
368 Возвращает Success
```

<a id="sym-1797306"></a>

## Eigen::CompleteOrthogonalDecomposition::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 373 · prototype

```
void Eigen::CompleteOrthogonalDecomposition::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797318)

<a id="sym-1797307"></a>

## Eigen::CompleteOrthogonalDecomposition::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 376 · prototype

```
void Eigen::CompleteOrthogonalDecomposition::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797319)

<a id="sym-1797308"></a>

## Eigen::CompleteOrthogonalDecomposition::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 380 · function

```
void Eigen::CompleteOrthogonalDecomposition::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 380–382

```
381 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797309"></a>

## Eigen::CompleteOrthogonalDecomposition::_check_solve_assertion

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 385 · function

```
void Eigen::CompleteOrthogonalDecomposition::_check_solve_assertion(const Rhs & b) const
```

AST · строки 385–389

```
386 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(b)
387 Вызывает eigen_assert(m_cpqr.m_isInitialized && "CompleteOrthogonalDecomposition is not initialized.")
388 Вызывает eigen_assert((Transpose_?derived().cols():derived().rows())==b.rows() && "CompleteOrthogonalDecomposition::solve(): invalid number of rows of the right hand side matrix b")
```

<a id="sym-1797310"></a>

## Eigen::CompleteOrthogonalDecomposition::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 391 · prototype

```
void Eigen::CompleteOrthogonalDecomposition::computeInPlace()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797315)

<a id="sym-1797311"></a>

## Eigen::CompleteOrthogonalDecomposition::applyZOnTheLeftInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 398 · prototype

```
void Eigen::CompleteOrthogonalDecomposition::applyZOnTheLeftInPlace(Rhs & rhs) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797316)

Комментарий исходника

```
Overwrites \b rhs with \f$ \mathbf{Z} * \mathbf{rhs} \f$ or
 \f$ \mathbf{\overline Z} * \mathbf{rhs} \f$ if \c Conjugate 
 is set to \c true.
```

<a id="sym-1797312"></a>

## Eigen::CompleteOrthogonalDecomposition::applyZAdjointOnTheLeftInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 403 · prototype

```
void Eigen::CompleteOrthogonalDecomposition::applyZAdjointOnTheLeftInPlace(Rhs & rhs) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797317)

Комментарий исходника

```
Overwrites \b rhs with \f$ \mathbf{Z}^* * \mathbf{rhs} \f$.
```

<a id="sym-1797313"></a>

## Eigen::CompleteOrthogonalDecomposition::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 412 · function

```
MatrixType::RealScalar Eigen::CompleteOrthogonalDecomposition::absDeterminant() const
```

Возвращает результат m_cpqr.absDeterminant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–414

```
413 Возвращает m_cpqr.absDeterminant()
```

<a id="sym-1797314"></a>

## Eigen::CompleteOrthogonalDecomposition::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 418 · function

```
MatrixType::RealScalar Eigen::CompleteOrthogonalDecomposition::logAbsDeterminant() const
```

Возвращает результат m_cpqr.logAbsDeterminant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает m_cpqr.logAbsDeterminant()
```

<a id="sym-1797315"></a>

## Eigen::CompleteOrthogonalDecomposition::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 430 · function

```
void Eigen::CompleteOrthogonalDecomposition::computeInPlace()
```

AST · строки 430–485

```
432 Вызывает check_template_parameters()
435 Вызывает eigen_assert(m_cpqr.cols() <= NumTraits<int>::highest())
437 Объявляет — const Index rank = m_cpqr.rank();
438 Объявляет — const Index cols = m_cpqr.cols();
439 Объявляет — const Index rows = m_cpqr.rows();
440 Вызывает m_zCoeffs.resize((std::min)(rows, cols))
441 Вызывает m_temp.resize(cols)
443 Если (rank < cols)
455   Цикл — for (Index k = rank - 1; k >= 0; --k)
456     Если (k != rank - 1)
460       Вызывает m_cpqr.m_qr.col(k).head(k + 1).swap( m_cpqr.m_qr.col(rank - 1).head(k + 1))
466     Объявляет — RealScalar beta;
467     Вызывает m_cpqr.m_qr.row(k) .tail(cols - rank + 1) .makeHouseholderInPlace(m_zCoeffs(k), beta)
470     Записывает в m_cpqr.m_qr(k, rank - 1) значение beta
471     Если (k > 0)
473       Вызывает m_cpqr.m_qr.topRightCorner(k, cols - rank + 1) .applyHouseholderOnTheRight( m_cpqr.m_qr.row(k).tail(cols - rank).adjoint(), m_zCoeffs(k), &m_temp(0))
478     Если (k != rank - 1)
480       Вызывает m_cpqr.m_qr.col(k).head(k + 1).swap( m_cpqr.m_qr.col(rank - 1).head(k + 1))
```

<a id="sym-1797316"></a>

## Eigen::CompleteOrthogonalDecomposition::applyZOnTheLeftInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 489 · function

```
void Eigen::CompleteOrthogonalDecomposition::applyZOnTheLeftInPlace(Rhs & rhs) const
```

AST · строки 489–507

```
491 Объявляет — const Index cols = this->cols();
492 Объявляет — const Index nrhs = rhs.cols();
493 Объявляет — const Index rank = this->rank();
494 Объявляет — Matrix<typename Rhs::Scalar, Dynamic, 1> temp((std::max)(cols, nrhs));
495 Цикл — for (Index k = rank-1; k >= 0; --k)
496   Если (k != rank - 1)
497     Вызывает rhs.row(k).swap(rhs.row(rank - 1))
499   Вызывает rhs.middleRows(rank - 1, cols - rank + 1) .applyHouseholderOnTheLeft( matrixQTZ().row(k).tail(cols - rank).transpose().template conjugateIf<!Conjugate>(), zCoeffs().template conjugateIf<Conjugate>()(k), &temp(0))
503   Если (k != rank - 1)
504     Вызывает rhs.row(k).swap(rhs.row(rank - 1))
```

<a id="sym-1797317"></a>

## Eigen::CompleteOrthogonalDecomposition::applyZAdjointOnTheLeftInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 511 · function

```
void Eigen::CompleteOrthogonalDecomposition::applyZAdjointOnTheLeftInPlace(Rhs & rhs) const
```

AST · строки 511–529

```
513 Объявляет — const Index cols = this->cols();
514 Объявляет — const Index nrhs = rhs.cols();
515 Объявляет — const Index rank = this->rank();
516 Объявляет — Matrix<typename Rhs::Scalar, Dynamic, 1> temp((std::max)(cols, nrhs));
517 Цикл — for (Index k = 0; k < rank; ++k)
518   Если (k != rank - 1)
519     Вызывает rhs.row(k).swap(rhs.row(rank - 1))
521   Вызывает rhs.middleRows(rank - 1, cols - rank + 1) .applyHouseholderOnTheLeft( matrixQTZ().row(k).tail(cols - rank).adjoint(), zCoeffs()(k), &temp(0))
525   Если (k != rank - 1)
526     Вызывает rhs.row(k).swap(rhs.row(rank - 1))
```

<a id="sym-1797318"></a>

## Eigen::CompleteOrthogonalDecomposition::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 534 · function

```
void Eigen::CompleteOrthogonalDecomposition::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 534–562

```
536 Объявляет — const Index rank = this->rank();
537 Если (rank == 0)
538   Вызывает dst.setZero()
539   Завершает вызов без значения
543 Объявляет — typename RhsType::PlainObject c(rhs);
544 Вызывает c.applyOnTheLeft(matrixQ().setLength(rank).adjoint())
547 Записывает в dst.topRows(rank) значение matrixT() .topLeftCorner(rank, rank) .template triangularView<Upper>() .solve(c.topRows(rank))
552 Объявляет — const Index cols = this->cols();
553 Если (rank < cols)
556   Вызывает dst.bottomRows(cols - rank).setZero()
557   Вызывает applyZAdjointOnTheLeftInPlace(dst)
561 Записывает в dst значение colsPermutation() * dst
```

<a id="sym-1797319"></a>

## Eigen::CompleteOrthogonalDecomposition::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 566 · function

```
void Eigen::CompleteOrthogonalDecomposition::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 566–590

```
568 Объявляет — const Index rank = this->rank();
570 Если (rank == 0)
571   Вызывает dst.setZero()
572   Завершает вызов без значения
575 Объявляет — typename RhsType::PlainObject c(colsPermutation().transpose()*rhs);
577 Если (rank < cols())
578   Вызывает applyZOnTheLeftInPlace<!Conjugate>(c)
581 Вызывает matrixT().topLeftCorner(rank, rank) .template triangularView<Upper>() .transpose().template conjugateIf<Conjugate>() .solveInPlace(c.topRows(rank))
586 Записывает в dst.topRows(rank) значение c.topRows(rank)
587 Вызывает dst.bottomRows(rows()-rank).setZero()
589 Вызывает dst.applyOnTheLeft(householderQ().setLength(rank).template conjugateIf<!Conjugate>() )
```

<a id="sym-1797320"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 607 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename CodType::Scalar> &)
```

AST · строки 607–611

```
609 Операция — typedef Matrix<typename CodType::Scalar, CodType::RowsAtCompileTime, CodType::RowsAtCompileTime, 0, CodType::MaxRowsAtCompileTime, CodType::MaxRowsAtCompileTime> IdentityMatrixType;
610 Записывает в dst значение src.nestedExpression().solve(IdentityMatrixType::Identity(src.cols(), src.cols()))
```

<a id="sym-1797321"></a>

## Eigen::CompleteOrthogonalDecomposition::householderQ

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 619 · function

```
CompleteOrthogonalDecomposition<MatrixType>::HouseholderSequenceType Eigen::CompleteOrthogonalDecomposition::householderQ() const
```

Возвращает результат m_cpqr.householderQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–621

```
620 Возвращает m_cpqr.householderQ()
```

<a id="sym-1797322"></a>

## Eigen::MatrixBase::completeOrthogonalDecomposition

Source/ThirdParty/Eigen/Eigen/src/QR/CompleteOrthogonalDecomposition.h, строка 629 · function

```
const CompleteOrthogonalDecomposition<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::completeOrthogonalDecomposition() const
```

AST · строки 629–631

```
630 Возвращает CompleteOrthogonalDecomposition<PlainObject>(eval())
```

<a id="sym-1797323"></a>

## Eigen::FullPivHouseholderQR::FullPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 89 · function

```
Eigen::FullPivHouseholderQR::FullPivHouseholderQR()
```

AST · строки 89–97

```
90 Инициализирует — : m_qr(), m_hCoeffs(), m_rows_transpositions(), m_cols_transpositions(), m_cols_permutation(), m_temp(), m_isInitialized(false), m_usePrescribedThreshold(false)
97 Пустое тело функции.
```

<a id="sym-1797324"></a>

## Eigen::FullPivHouseholderQR::FullPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 105 · function

```
Eigen::FullPivHouseholderQR::FullPivHouseholderQR(Index rows,Index cols)
```

AST · строки 105–113

```
106 Инициализирует — : m_qr(rows, cols), m_hCoeffs((std::min)(rows,cols)), m_rows_transpositions((std::min)(rows,cols)), m_cols_transpositions((std::min)(rows,cols)), m_cols_permutation(cols), m_temp(cols), m_isInitialized(false), m_usePrescribedThreshold(false)
113 Пустое тело функции.
```

<a id="sym-1797325"></a>

## Eigen::FullPivHouseholderQR::FullPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 128 · function

```
Eigen::FullPivHouseholderQR::FullPivHouseholderQR(const EigenBase<InputType> & matrix)
```

AST · строки 128–139

```
129 Инициализирует — : m_qr(matrix.rows(), matrix.cols()), m_hCoeffs((std::min)(matrix.rows(), matrix.cols())), m_rows_transpositions((std::min)(matrix.rows(), matrix.cols())), m_cols_transpositions((std::min)(matrix.rows(), matrix.cols())), m_cols_permutation(matrix.cols()), m_temp(matrix.cols()), m_isInitialized(false), m_usePrescribedThreshold(false)
138 Вызывает compute(matrix.derived())
```

<a id="sym-1797326"></a>

## Eigen::FullPivHouseholderQR::FullPivHouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 148 · function

```
Eigen::FullPivHouseholderQR::FullPivHouseholderQR(EigenBase<InputType> & matrix)
```

AST · строки 148–159

```
149 Инициализирует — : m_qr(matrix.derived()), m_hCoeffs((std::min)(matrix.rows(), matrix.cols())), m_rows_transpositions((std::min)(matrix.rows(), matrix.cols())), m_cols_transpositions((std::min)(matrix.rows(), matrix.cols())), m_cols_permutation(matrix.cols()), m_temp(matrix.cols()), m_isInitialized(false), m_usePrescribedThreshold(false)
158 Вызывает computeInPlace()
```

<a id="sym-1797327"></a>

## Eigen::FullPivHouseholderQR::solve

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 179 · prototype

```
const Solve<FullPivHouseholderQR,Rhs> Eigen::FullPivHouseholderQR::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797328"></a>

## Eigen::FullPivHouseholderQR::matrixQ

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 184 · prototype

```
MatrixQReturnType Eigen::FullPivHouseholderQR::matrixQ(void) const
```

Комментарий исходника

```
\returns Expression object representing the matrix Q
```

<a id="sym-1797329"></a>

## Eigen::FullPivHouseholderQR::matrixQR

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 188 · function

```
const MatrixType & Eigen::FullPivHouseholderQR::matrixQR() const
```

Границы Ctags · строки 188–192

```
190 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
191 Возвращает m_qr
```

<a id="sym-1797330"></a>

## Eigen::FullPivHouseholderQR::compute

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 195 · prototype

```
FullPivHouseholderQR & Eigen::FullPivHouseholderQR::compute(const EigenBase<InputType> & matrix)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-1798.md#sym-1797325)

<a id="sym-1797331"></a>

## Eigen::FullPivHouseholderQR::colsPermutation

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 198 · function

```
const PermutationType & Eigen::FullPivHouseholderQR::colsPermutation() const
```

Границы Ctags · строки 198–202

```
200 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
201 Возвращает m_cols_permutation
```

<a id="sym-1797332"></a>

## Eigen::FullPivHouseholderQR::rowsTranspositions

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 205 · function

```
const IntDiagSizeVectorType & Eigen::FullPivHouseholderQR::rowsTranspositions() const
```

Границы Ctags · строки 205–209

```
207 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
208 Возвращает m_rows_transpositions
```

<a id="sym-1797333"></a>

## Eigen::FullPivHouseholderQR::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 224 · prototype

```
MatrixType::RealScalar Eigen::FullPivHouseholderQR::absDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797353)

Комментарий исходника

```
\returns the absolute value of the determinant of the matrix of which
*this is the QR decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the QR decomposition has already been computed.

\note This is only for square matrices.

\warning a determinant can be very big or small, so for matrices
of large enough dimension, there is a risk of overflow/underflow.
One way to work around that is to use logAbsDeterminant() instead.

\sa logAbsDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797334"></a>

## Eigen::FullPivHouseholderQR::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 238 · prototype

```
MatrixType::RealScalar Eigen::FullPivHouseholderQR::logAbsDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797354)

Комментарий исходника

```
\returns the natural log of the absolute value of the determinant of the matrix of which
*this is the QR decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the QR decomposition has already been computed.

\note This is only for square matrices.

\note This method is useful to work around the risk of overflow/underflow that's inherent
to determinant computation.

\sa absDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797335"></a>

## Eigen::FullPivHouseholderQR::rank

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 246 · function

```
Index Eigen::FullPivHouseholderQR::rank() const
```

AST · строки 246–255

```
248 Объявляет — using std::abs;
249 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
250 Объявляет — RealScalar premultiplied_threshold = abs(m_maxpivot) * threshold();
251 Объявляет — Index result = 0;
252 Цикл — for(Index i = 0; i < m_nonzero_pivots; ++i)
253   Обновляет result операцией += с (abs(m_qr.coeff(i,i)) > premultiplied_threshold)
254 Возвращает result
```

<a id="sym-1797336"></a>

## Eigen::FullPivHouseholderQR::dimensionOfKernel

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 263 · function

```
Index Eigen::FullPivHouseholderQR::dimensionOfKernel() const
```

AST · строки 263–267

```
265 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
266 Возвращает cols() - rank()
```

<a id="sym-1797337"></a>

## Eigen::FullPivHouseholderQR::isInjective

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 276 · function

```
bool Eigen::FullPivHouseholderQR::isInjective() const
```

AST · строки 276–280

```
278 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
279 Возвращает rank() == cols()
```

<a id="sym-1797338"></a>

## Eigen::FullPivHouseholderQR::isSurjective

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 289 · function

```
bool Eigen::FullPivHouseholderQR::isSurjective() const
```

AST · строки 289–293

```
291 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
292 Возвращает rank() == rows()
```

<a id="sym-1797339"></a>

## Eigen::FullPivHouseholderQR::isInvertible

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 301 · function

```
bool Eigen::FullPivHouseholderQR::isInvertible() const
```

AST · строки 301–305

```
303 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
304 Возвращает isInjective() && isSurjective()
```

<a id="sym-1797340"></a>

## Eigen::FullPivHouseholderQR::inverse

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 312 · function

```
const Inverse<FullPivHouseholderQR> Eigen::FullPivHouseholderQR::inverse() const
```

AST · строки 312–316

```
314 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
315 Возвращает Inverse<FullPivHouseholderQR>(*this)
```

<a id="sym-1797341"></a>

## Eigen::FullPivHouseholderQR::rows

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 318 · function

```
Index Eigen::FullPivHouseholderQR::rows() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает m_qr.rows()
```

<a id="sym-1797342"></a>

## Eigen::FullPivHouseholderQR::cols

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 319 · function

```
Index Eigen::FullPivHouseholderQR::cols() const
```

Возвращает результат m_qr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает m_qr.cols()
```

<a id="sym-1797343"></a>

## Eigen::FullPivHouseholderQR::hCoeffs

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 325 · function

```
const HCoeffsType & Eigen::FullPivHouseholderQR::hCoeffs() const
```

Границы Ctags · строки 325–325

```
325 Возвращает m_hCoeffs
```

<a id="sym-1797344"></a>

## Eigen::FullPivHouseholderQR::setThreshold

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 344 · function

```
FullPivHouseholderQR & Eigen::FullPivHouseholderQR::setThreshold(const RealScalar & threshold)
```

Границы Ctags · строки 344–349

```
346 Записывает в m_usePrescribedThreshold значение true
347 Записывает в m_prescribedThreshold значение threshold
348 Возвращает *this
```

<a id="sym-1797345"></a>

## Eigen::FullPivHouseholderQR::setThreshold

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 359 · function

```
FullPivHouseholderQR & Eigen::FullPivHouseholderQR::setThreshold(Default_t)
```

Границы Ctags · строки 359–363

```
361 Записывает в m_usePrescribedThreshold значение false
362 Возвращает *this
```

<a id="sym-1797346"></a>

## Eigen::FullPivHouseholderQR::threshold

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 369 · function

```
RealScalar Eigen::FullPivHouseholderQR::threshold() const
```

AST · строки 369–376

```
371 Вызывает eigen_assert(m_isInitialized || m_usePrescribedThreshold)
372 Возвращает m_usePrescribedThreshold ? m_prescribedThreshold // this formula comes from experimenting (see "LU precision tuning" thread on the list) // and turns out to be identical to Higham's formula used already in LDLt. : NumTraits<Scalar>::epsilon() * RealScalar(m_qr.diagonalSize())
```

<a id="sym-1797347"></a>

## Eigen::FullPivHouseholderQR::nonzeroPivots

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 385 · function

```
Index Eigen::FullPivHouseholderQR::nonzeroPivots() const
```

AST · строки 385–389

```
387 Вызывает eigen_assert(m_isInitialized && "LU is not initialized.")
388 Возвращает m_nonzero_pivots
```

<a id="sym-1797348"></a>

## Eigen::FullPivHouseholderQR::maxPivot

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 394 · function

```
RealScalar Eigen::FullPivHouseholderQR::maxPivot() const
```

AST · строки 394–394

```
394 Возвращает m_maxpivot
```

<a id="sym-1797349"></a>

## Eigen::FullPivHouseholderQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 398 · prototype

```
void Eigen::FullPivHouseholderQR::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797357)

<a id="sym-1797350"></a>

## Eigen::FullPivHouseholderQR::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 401 · prototype

```
void Eigen::FullPivHouseholderQR::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797358)

<a id="sym-1797351"></a>

## Eigen::FullPivHouseholderQR::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 406 · function

```
void Eigen::FullPivHouseholderQR::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797352"></a>

## Eigen::FullPivHouseholderQR::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 411 · prototype

```
void Eigen::FullPivHouseholderQR::computeInPlace()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797356)

<a id="sym-1797353"></a>

## Eigen::FullPivHouseholderQR::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 427 · function

```
MatrixType::RealScalar Eigen::FullPivHouseholderQR::absDeterminant() const
```

AST · строки 427–433

```
429 Объявляет — using std::abs;
430 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
431 Вызывает eigen_assert(m_qr.rows() == m_qr.cols() && "You can't take the determinant of a non-square matrix!")
432 Возвращает abs(m_qr.diagonal().prod())
```

<a id="sym-1797354"></a>

## Eigen::FullPivHouseholderQR::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 436 · function

```
MatrixType::RealScalar Eigen::FullPivHouseholderQR::logAbsDeterminant() const
```

AST · строки 436–441

```
438 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
439 Вызывает eigen_assert(m_qr.rows() == m_qr.cols() && "You can't take the determinant of a non-square matrix!")
440 Возвращает m_qr.diagonal().cwiseAbs().array().log().sum()
```

<a id="sym-1797355"></a>

## Eigen::FullPivHouseholderQR::compute

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 451 · function

```
FullPivHouseholderQR<MatrixType> & Eigen::FullPivHouseholderQR::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 451–456

```
453 Записывает в m_qr значение matrix.derived()
454 Вызывает computeInPlace()
455 Возвращает *this
```

<a id="sym-1797356"></a>

## Eigen::FullPivHouseholderQR::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 459 · function

```
void Eigen::FullPivHouseholderQR::computeInPlace()
```

AST · строки 459–539

```
461 Вызывает check_template_parameters()
463 Объявляет — using std::abs;
464 Объявляет — Index rows = m_qr.rows();
465 Объявляет — Index cols = m_qr.cols();
466 Объявляет — Index size = (std::min)(rows,cols);
469 Вызывает m_hCoeffs.resize(size)
471 Вызывает m_temp.resize(cols)
473 Записывает в m_precision значение NumTraits<Scalar>::epsilon() * RealScalar(size)
475 Вызывает m_rows_transpositions.resize(size)
476 Вызывает m_cols_transpositions.resize(size)
477 Объявляет — Index number_of_transpositions = 0;
479 Объявляет — RealScalar biggest(0);
481 Записывает в m_nonzero_pivots значение size
482 Записывает в m_maxpivot значение RealScalar(0)
484 Цикл — for (Index k = 0; k < size; ++k)
486   Объявляет — Index row_of_biggest_in_corner, col_of_biggest_in_corner;
487   Операция — typedef internal::scalar_score_coeff_op<Scalar> Scoring;
488   Операция — typedef typename Scoring::result_type Score;
490   Объявляет — Score score = m_qr.bottomRightCorner(rows-k, cols-k) .unaryExpr(Scoring()) .maxCoeff(&row_of_biggest_in_corner, &col_of_biggest_in_corner);
493   Обновляет row_of_biggest_in_corner операцией += с k
494   Обновляет col_of_biggest_in_corner операцией += с k
495   Объявляет — RealScalar biggest_in_corner = internal::abs_knowing_score<Scalar>()(m_qr(row_of_biggest_in_corner, col_of_biggest_in_corner), score);
496   Если (k==0)
496     Записывает в biggest значение biggest_in_corner
499   Если (internal::isMuchSmallerThan(biggest_in_corner, biggest, m_precision))
501     Записывает в m_nonzero_pivots значение k
502     Цикл — for(Index i = k; i < size; i++)
504       Записывает в m_rows_transpositions.coeffRef(i) значение internal::convert_index<StorageIndex>(i)
505       Записывает в m_cols_transpositions.coeffRef(i) значение internal::convert_index<StorageIndex>(i)
506       Записывает в m_hCoeffs.coeffRef(i) значение Scalar(0)
508     Выходит из ближайшего цикла или switch — break;
511   Записывает в m_rows_transpositions.coeffRef(k) значение internal::convert_index<StorageIndex>(row_of_biggest_in_corner)
512   Записывает в m_cols_transpositions.coeffRef(k) значение internal::convert_index<StorageIndex>(col_of_biggest_in_corner)
513   Если (k != row_of_biggest_in_corner)
514     Вызывает m_qr.row(k).tail(cols-k).swap(m_qr.row(row_of_biggest_in_corner).tail(cols-k))
515     Операция — ++number_of_transpositions
517   Если (k != col_of_biggest_in_corner)
518     Вызывает m_qr.col(k).swap(m_qr.col(col_of_biggest_in_corner))
519     Операция — ++number_of_transpositions
522   Объявляет — RealScalar beta;
523   Вызывает m_qr.col(k).tail(rows-k).makeHouseholderInPlace(m_hCoeffs.coeffRef(k), beta)
524   Записывает в m_qr.coeffRef(k,k) значение beta
527   Если (abs(beta) > m_maxpivot)
527     Записывает в m_maxpivot значение abs(beta)
529   Вызывает m_qr.bottomRightCorner(rows-k, cols-k-1) .applyHouseholderOnTheLeft(m_qr.col(k).tail(rows-k-1), m_hCoeffs.coeffRef(k), &m_temp.coeffRef(k+1))
533 Вызывает m_cols_permutation.setIdentity(cols)
534 Цикл — for(Index k = 0; k < size; ++k)
535   Вызывает m_cols_permutation.applyTranspositionOnTheRight(k, m_cols_transpositions.coeff(k))
537 Записывает в m_det_pq значение (number_of_transpositions%2) ? -1 : 1
538 Записывает в m_isInitialized значение true
```

<a id="sym-1797357"></a>

## Eigen::FullPivHouseholderQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 544 · function

```
void Eigen::FullPivHouseholderQR::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 544–574

```
546 Объявляет — const Index l_rank = rank();
550 Если (l_rank==0)
552   Вызывает dst.setZero()
553   Завершает вызов без значения
556 Объявляет — typename RhsType::PlainObject c(rhs);
558 Объявляет — Matrix<typename RhsType::Scalar,1,RhsType::ColsAtCompileTime> temp(rhs.cols());
559 Цикл — for (Index k = 0; k < l_rank; ++k)
561   Объявляет — Index remainingSize = rows()-k;
562   Вызывает c.row(k).swap(c.row(m_rows_transpositions.coeff(k)))
563   Вызывает c.bottomRightCorner(remainingSize, rhs.cols()) .applyHouseholderOnTheLeft(m_qr.col(k).tail(remainingSize-1), m_hCoeffs.coeff(k), &temp.coeffRef(0))
568 Вызывает m_qr.topLeftCorner(l_rank, l_rank) .template triangularView<Upper>() .solveInPlace(c.topRows(l_rank))
572 Цикл — for(Index i = 0; i < l_rank; ++i)
572   Записывает в dst.row(m_cols_permutation.indices().coeff(i)) значение c.row(i)
573 Цикл — for(Index i = l_rank; i < cols(); ++i)
573   Вызывает dst.row(m_cols_permutation.indices().coeff(i)).setZero()
```

<a id="sym-1797358"></a>

## Eigen::FullPivHouseholderQR::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 578 · function

```
void Eigen::FullPivHouseholderQR::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 578–610

```
580 Объявляет — const Index l_rank = rank();
582 Если (l_rank == 0)
584   Вызывает dst.setZero()
585   Завершает вызов без значения
588 Объявляет — typename RhsType::PlainObject c(m_cols_permutation.transpose()*rhs);
590 Вызывает m_qr.topLeftCorner(l_rank, l_rank) .template triangularView<Upper>() .transpose().template conjugateIf<Conjugate>() .solveInPlace(c.topRows(l_rank))
595 Записывает в dst.topRows(l_rank) значение c.topRows(l_rank)
596 Вызывает dst.bottomRows(rows()-l_rank).setZero()
598 Объявляет — Matrix<Scalar, 1, DstType::ColsAtCompileTime> temp(dst.cols());
599 Объявляет — const Index size = (std::min)(rows(), cols());
600 Цикл — for (Index k = size-1; k >= 0; --k)
602   Объявляет — Index remainingSize = rows()-k;
604   Вызывает dst.bottomRightCorner(remainingSize, dst.cols()) .applyHouseholderOnTheLeft(m_qr.col(k).tail(remainingSize-1).template conjugateIf<!Conjugate>(), m_hCoeffs.template conjugateIf<Conjugate>().coeff(k), &temp.coeffRef(0))
608   Вызывает dst.row(k).swap(dst.row(m_rows_transpositions.coeff(k)))
```

<a id="sym-1797359"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 620 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename QrType::Scalar> &)
```

AST · строки 620–623

```
622 Записывает в dst значение src.nestedExpression().solve(MatrixType::Identity(src.rows(), src.cols()))
```

<a id="sym-1797360"></a>

## Eigen::internal::FullPivHouseholderQRMatrixQReturnType::FullPivHouseholderQRMatrixQReturnType

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 641 · function

```
Eigen::internal::FullPivHouseholderQRMatrixQReturnType::FullPivHouseholderQRMatrixQReturnType(const MatrixType & qr,const HCoeffsType & hCoeffs,const IntDiagSizeVectorType & rowsTranspositions)
```

AST · строки 641–647

```
644 Инициализирует — : m_qr(qr), m_hCoeffs(hCoeffs), m_rowsTranspositions(rowsTranspositions)
647 Пустое тело функции.
```

<a id="sym-1797361"></a>

## Eigen::internal::FullPivHouseholderQRMatrixQReturnType::evalTo

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 650 · function

```
void Eigen::internal::FullPivHouseholderQRMatrixQReturnType::evalTo(ResultType & result) const
```

AST · строки 650–655

```
652 Объявляет — const Index rows = m_qr.rows();
653 Объявляет — WorkVectorType workspace(rows);
654 Вызывает evalTo(result, workspace)
```

<a id="sym-1797362"></a>

## Eigen::internal::FullPivHouseholderQRMatrixQReturnType::evalTo

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 658 · function

```
void Eigen::internal::FullPivHouseholderQRMatrixQReturnType::evalTo(ResultType & result,WorkVectorType & workspace) const
```

AST · строки 658–675

```
660 Объявляет — using numext::conj;
664 Объявляет — const Index rows = m_qr.rows();
665 Объявляет — const Index cols = m_qr.cols();
666 Объявляет — const Index size = (std::min)(rows, cols);
667 Вызывает workspace.resize(rows)
668 Вызывает result.setIdentity(rows, rows)
669 Цикл — for (Index k = size-1; k >= 0; k--)
671   Вызывает result.block(k, k, rows-k, rows-k) .applyHouseholderOnTheLeft(m_qr.col(k).tail(rows-k-1), conj(m_hCoeffs.coeff(k)), &workspace.coeffRef(k))
673   Вызывает result.row(k).swap(result.row(m_rowsTranspositions.coeff(k)))
```

<a id="sym-1797363"></a>

## Eigen::internal::FullPivHouseholderQRMatrixQReturnType::rows

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 677 · function

```
Index Eigen::internal::FullPivHouseholderQRMatrixQReturnType::rows() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–677

```
677 Возвращает m_qr.rows()
```

<a id="sym-1797364"></a>

## Eigen::internal::FullPivHouseholderQRMatrixQReturnType::cols

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 678 · function

```
Index Eigen::internal::FullPivHouseholderQRMatrixQReturnType::cols() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–678

```
678 Возвращает m_qr.rows()
```

<a id="sym-1797365"></a>

## Eigen::FullPivHouseholderQR::matrixQ

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 694 · function

```
FullPivHouseholderQR<MatrixType>::MatrixQReturnType Eigen::FullPivHouseholderQR::matrixQ() const
```

AST · строки 694–698

```
696 Вызывает eigen_assert(m_isInitialized && "FullPivHouseholderQR is not initialized.")
697 Возвращает MatrixQReturnType(m_qr, m_hCoeffs, m_rows_transpositions)
```

<a id="sym-1797366"></a>

## Eigen::MatrixBase::fullPivHouseholderQr

Source/ThirdParty/Eigen/Eigen/src/QR/FullPivHouseholderQR.h, строка 706 · function

```
const FullPivHouseholderQR<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::fullPivHouseholderQr() const
```

AST · строки 706–709

```
708 Возвращает FullPivHouseholderQR<PlainObject>(eval())
```

<a id="sym-1797367"></a>

## Eigen::HouseholderQR::HouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 81 · function

```
Eigen::HouseholderQR::HouseholderQR()
```

AST · строки 81–81

```
81 Инициализирует — : m_qr(), m_hCoeffs(), m_temp(), m_isInitialized(false)
81 Пустое тело функции.
```

<a id="sym-1797368"></a>

## Eigen::HouseholderQR::HouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 89 · function

```
Eigen::HouseholderQR::HouseholderQR(Index rows,Index cols)
```

AST · строки 89–93

```
90 Инициализирует — : m_qr(rows, cols), m_hCoeffs((std::min)(rows,cols)), m_temp(cols), m_isInitialized(false)
93 Пустое тело функции.
```

<a id="sym-1797369"></a>

## Eigen::HouseholderQR::HouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 108 · function

```
Eigen::HouseholderQR::HouseholderQR(const EigenBase<InputType> & matrix)
```

AST · строки 108–115

```
109 Инициализирует — : m_qr(matrix.rows(), matrix.cols()), m_hCoeffs((std::min)(matrix.rows(),matrix.cols())), m_temp(matrix.cols()), m_isInitialized(false)
114 Вызывает compute(matrix.derived())
```

<a id="sym-1797370"></a>

## Eigen::HouseholderQR::HouseholderQR

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 126 · function

```
Eigen::HouseholderQR::HouseholderQR(EigenBase<InputType> & matrix)
```

AST · строки 126–133

```
127 Инициализирует — : m_qr(matrix.derived()), m_hCoeffs((std::min)(matrix.rows(),matrix.cols())), m_temp(matrix.cols()), m_isInitialized(false)
132 Вызывает computeInPlace()
```

<a id="sym-1797371"></a>

## Eigen::HouseholderQR::solve

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 152 · prototype

```
const Solve<HouseholderQR,Rhs> Eigen::HouseholderQR::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797372"></a>

## Eigen::HouseholderQR::householderQ

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 163 · function

```
HouseholderSequenceType Eigen::HouseholderQR::householderQ() const
```

AST · строки 163–167

```
165 Вызывает eigen_assert(m_isInitialized && "HouseholderQR is not initialized.")
166 Возвращает HouseholderSequenceType(m_qr, m_hCoeffs.conjugate())
```

<a id="sym-1797373"></a>

## Eigen::HouseholderQR::matrixQR

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 172 · function

```
const MatrixType & Eigen::HouseholderQR::matrixQR() const
```

Границы Ctags · строки 172–176

```
174 Вызывает eigen_assert(m_isInitialized && "HouseholderQR is not initialized.")
175 Возвращает m_qr
```

<a id="sym-1797374"></a>

## Eigen::HouseholderQR::compute

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 179 · function

```
HouseholderQR & Eigen::HouseholderQR::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 179–183

```
180 Записывает в m_qr значение matrix.derived()
181 Вызывает computeInPlace()
182 Возвращает *this
```

<a id="sym-1797375"></a>

## Eigen::HouseholderQR::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 198 · prototype

```
MatrixType::RealScalar Eigen::HouseholderQR::absDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797384)

Комментарий исходника

```
\returns the absolute value of the determinant of the matrix of which
*this is the QR decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the QR decomposition has already been computed.

\note This is only for square matrices.

\warning a determinant can be very big or small, so for matrices
of large enough dimension, there is a risk of overflow/underflow.
One way to work around that is to use logAbsDeterminant() instead.

\sa logAbsDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797376"></a>

## Eigen::HouseholderQR::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 212 · prototype

```
MatrixType::RealScalar Eigen::HouseholderQR::logAbsDeterminant() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797385)

Комментарий исходника

```
\returns the natural log of the absolute value of the determinant of the matrix of which
*this is the QR decomposition. It has only linear complexity
(that is, O(n) where n is the dimension of the square matrix)
as the QR decomposition has already been computed.

\note This is only for square matrices.

\note This method is useful to work around the risk of overflow/underflow that's inherent
to determinant computation.

\sa absDeterminant(), MatrixBase::determinant()
```

<a id="sym-1797377"></a>

## Eigen::HouseholderQR::rows

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 214 · function

```
Index Eigen::HouseholderQR::rows() const
```

Возвращает результат m_qr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает m_qr.rows()
```

<a id="sym-1797378"></a>

## Eigen::HouseholderQR::cols

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 215 · function

```
Index Eigen::HouseholderQR::cols() const
```

Возвращает результат m_qr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает m_qr.cols()
```

<a id="sym-1797379"></a>

## Eigen::HouseholderQR::hCoeffs

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 221 · function

```
const HCoeffsType & Eigen::HouseholderQR::hCoeffs() const
```

Границы Ctags · строки 221–221

```
221 Возвращает m_hCoeffs
```

<a id="sym-1797380"></a>

## Eigen::HouseholderQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 225 · prototype

```
void Eigen::HouseholderQR::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797388)

<a id="sym-1797381"></a>

## Eigen::HouseholderQR::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 228 · prototype

```
void Eigen::HouseholderQR::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797389)

<a id="sym-1797382"></a>

## Eigen::HouseholderQR::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 233 · function

```
void Eigen::HouseholderQR::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797383"></a>

## Eigen::HouseholderQR::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 238 · prototype

```
void Eigen::HouseholderQR::computeInPlace()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797390)

<a id="sym-1797384"></a>

## Eigen::HouseholderQR::absDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 247 · function

```
MatrixType::RealScalar Eigen::HouseholderQR::absDeterminant() const
```

AST · строки 247–253

```
249 Объявляет — using std::abs;
250 Вызывает eigen_assert(m_isInitialized && "HouseholderQR is not initialized.")
251 Вызывает eigen_assert(m_qr.rows() == m_qr.cols() && "You can't take the determinant of a non-square matrix!")
252 Возвращает abs(m_qr.diagonal().prod())
```

<a id="sym-1797385"></a>

## Eigen::HouseholderQR::logAbsDeterminant

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 256 · function

```
MatrixType::RealScalar Eigen::HouseholderQR::logAbsDeterminant() const
```

AST · строки 256–261

```
258 Вызывает eigen_assert(m_isInitialized && "HouseholderQR is not initialized.")
259 Вызывает eigen_assert(m_qr.rows() == m_qr.cols() && "You can't take the determinant of a non-square matrix!")
260 Возвращает m_qr.diagonal().cwiseAbs().array().log().sum()
```

<a id="sym-1797386"></a>

## Eigen::internal::householder_qr_inplace_unblocked

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 267 · function

```
void Eigen::internal::householder_qr_inplace_unblocked(MatrixQR & mat,HCoeffs & hCoeffs,typename MatrixQR::Scalar * tempData=0)
```

AST · строки 267–298

```
269 Операция — typedef typename MatrixQR::Scalar Scalar;
270 Операция — typedef typename MatrixQR::RealScalar RealScalar;
271 Объявляет — Index rows = mat.rows();
272 Объявляет — Index cols = mat.cols();
273 Объявляет — Index size = (std::min)(rows,cols);
275 Вызывает eigen_assert(hCoeffs.size() == size)
277 Операция — typedef Matrix<Scalar,MatrixQR::ColsAtCompileTime,1> TempType;
278 Объявляет — TempType tempVector;
279 Если (tempData==0)
281   Вызывает tempVector.resize(cols)
282   Записывает в tempData значение tempVector.data()
285 Цикл — for(Index k = 0; k < size; ++k)
287   Объявляет — Index remainingRows = rows - k;
288   Объявляет — Index remainingCols = cols - k - 1;
290   Объявляет — RealScalar beta;
291   Вызывает mat.col(k).tail(remainingRows).makeHouseholderInPlace(hCoeffs.coeffRef(k), beta)
292   Записывает в mat.coeffRef(k,k) значение beta
295   Вызывает mat.bottomRightCorner(remainingRows, remainingCols) .applyHouseholderOnTheLeft(mat.col(k).tail(remainingRows-1), hCoeffs.coeffRef(k), tempData+k+1)
```

<a id="sym-1797387"></a>

## Eigen::internal::householder_qr_inplace_blocked::run

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 307 · function

```
void Eigen::internal::householder_qr_inplace_blocked::run(MatrixQR & mat,HCoeffs & hCoeffs,Index maxBlockSize=32,typename MatrixQR::Scalar * tempData=0)
```

AST · строки 307–353

```
310 Операция — typedef typename MatrixQR::Scalar Scalar;
311 Операция — typedef Block<MatrixQR,Dynamic,Dynamic> BlockType;
313 Объявляет — Index rows = mat.rows();
314 Объявляет — Index cols = mat.cols();
315 Объявляет — Index size = (std::min)(rows, cols);
317 Операция — typedef Matrix<Scalar,Dynamic,1,ColMajor,MatrixQR::MaxColsAtCompileTime,1> TempType;
318 Объявляет — TempType tempVector;
319 Если (tempData==0)
321   Вызывает tempVector.resize(cols)
322   Записывает в tempData значение tempVector.data()
325 Объявляет — Index blockSize = (std::min)(maxBlockSize,size);
327 Объявляет — Index k = 0;
328 Цикл — for (k = 0; k < size; k += blockSize)
330   Объявляет — Index bs = (std::min)(size-k,blockSize);
331   Объявляет — Index tcols = cols - k - bs;
332   Объявляет — Index brows = rows-k;
342   Объявляет — BlockType A11_21 = mat.block(k,k,brows,bs);
343   Объявляет — Block<HCoeffs,Dynamic,1> hCoeffsSegment = hCoeffs.segment(k,bs);
345   Вызывает householder_qr_inplace_unblocked(A11_21, hCoeffsSegment, tempData)
347   Если (tcols)
349     Объявляет — BlockType A21_22 = mat.block(k,k+bs,brows,tcols);
350     Вызывает apply_block_householder_on_the_left(A21_22,A11_21,hCoeffsSegment, false)
```

<a id="sym-1797388"></a>

## Eigen::HouseholderQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 361 · function

```
void Eigen::HouseholderQR::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 361–375

```
363 Объявляет — const Index rank = (std::min)(rows(), cols());
365 Объявляет — typename RhsType::PlainObject c(rhs);
367 Вызывает c.applyOnTheLeft(householderQ().setLength(rank).adjoint() )
369 Вызывает m_qr.topLeftCorner(rank, rank) .template triangularView<Upper>() .solveInPlace(c.topRows(rank))
373 Записывает в dst.topRows(rank) значение c.topRows(rank)
374 Вызывает dst.bottomRows(cols()-rank).setZero()
```

<a id="sym-1797389"></a>

## Eigen::HouseholderQR::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 379 · function

```
void Eigen::HouseholderQR::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 379–394

```
381 Объявляет — const Index rank = (std::min)(rows(), cols());
383 Объявляет — typename RhsType::PlainObject c(rhs);
385 Вызывает m_qr.topLeftCorner(rank, rank) .template triangularView<Upper>() .transpose().template conjugateIf<Conjugate>() .solveInPlace(c.topRows(rank))
390 Записывает в dst.topRows(rank) значение c.topRows(rank)
391 Вызывает dst.bottomRows(rows()-rank).setZero()
393 Вызывает dst.applyOnTheLeft(householderQ().setLength(rank).template conjugateIf<!Conjugate>() )
```

<a id="sym-1797390"></a>

## Eigen::HouseholderQR::computeInPlace

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 404 · function

```
void Eigen::HouseholderQR::computeInPlace()
```

AST · строки 404–419

```
406 Вызывает check_template_parameters()
408 Объявляет — Index rows = m_qr.rows();
409 Объявляет — Index cols = m_qr.cols();
410 Объявляет — Index size = (std::min)(rows,cols);
412 Вызывает m_hCoeffs.resize(size)
414 Вызывает m_temp.resize(cols)
416 Вызывает internal::householder_qr_inplace_blocked<MatrixType, HCoeffsType>::run(m_qr, m_hCoeffs, 48, m_temp.data())
418 Записывает в m_isInitialized значение true
```

<a id="sym-1797391"></a>

## Eigen::MatrixBase::householderQr

Source/ThirdParty/Eigen/Eigen/src/QR/HouseholderQR.h, строка 427 · function

```
const HouseholderQR<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::householderQr() const
```

AST · строки 427–430

```
429 Возвращает HouseholderQR<PlainObject>(eval())
```

<a id="sym-1797392"></a>

## Eigen::SPQR::SPQR

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 76 · function

```
Eigen::SPQR::SPQR()
```

AST · строки 76–91

```
77 Инициализирует — : m_analysisIsOk(false), m_factorizationIsOk(false), m_isRUpToDate(false), m_ordering(SPQR_ORDERING_DEFAULT), m_allow_tol(SPQR_DEFAULT_TOL), m_tolerance (NumTraits<Scalar>::epsilon()), m_cR(0), m_E(0), m_H(0), m_HPinv(0), m_HTau(0), m_useDefaultThreshold(true)
90 Вызывает cholmod_l_start(&m_cc)
```

<a id="sym-1797393"></a>

## Eigen::SPQR::SPQR

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 93 · function

```
Eigen::SPQR::SPQR(const _MatrixType & matrix)
```

AST · строки 93–109

```
94 Инициализирует — : m_analysisIsOk(false), m_factorizationIsOk(false), m_isRUpToDate(false), m_ordering(SPQR_ORDERING_DEFAULT), m_allow_tol(SPQR_DEFAULT_TOL), m_tolerance (NumTraits<Scalar>::epsilon()), m_cR(0), m_E(0), m_H(0), m_HPinv(0), m_HTau(0), m_useDefaultThreshold(true)
107 Вызывает cholmod_l_start(&m_cc)
108 Вызывает compute(matrix)
```

<a id="sym-1797394"></a>

## Eigen::SPQR::~SPQR

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 111 · function

```
Eigen::SPQR::~SPQR()
```

AST · строки 111–115

```
113 Вызывает SPQR_free()
114 Вызывает cholmod_l_finish(&m_cc)
```

<a id="sym-1797395"></a>

## Eigen::SPQR::SPQR_free

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 116 · function

```
void Eigen::SPQR::SPQR_free()
```

AST · строки 116–123

```
118 Вызывает cholmod_l_free_sparse(&m_H, &m_cc)
119 Вызывает cholmod_l_free_sparse(&m_cR, &m_cc)
120 Вызывает cholmod_l_free_dense(&m_HTau, &m_cc)
121 Вызывает std::free(m_E)
122 Вызывает std::free(m_HPinv)
```

<a id="sym-1797396"></a>

## Eigen::SPQR::compute

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 125 · function

```
void Eigen::SPQR::compute(const _MatrixType & matrix)
```

AST · строки 125–160

```
127 Если (m_isInitialized)
127   Вызывает SPQR_free()
129 Объявляет — MatrixType mat(matrix);
135 Объявляет — RealScalar pivotThreshold = m_tolerance;
136 Если (m_useDefaultThreshold)
138   Объявляет — RealScalar max2Norm = 0.0;
139   Цикл — for (int j = 0; j < mat.cols(); j++)
139     Записывает в max2Norm значение numext::maxi(max2Norm, mat.col(j).norm())
140   Если (max2Norm==RealScalar(0))
141     Записывает в max2Norm значение RealScalar(1)
142   Записывает в pivotThreshold значение 20 * (mat.rows() + mat.cols()) * max2Norm * NumTraits<RealScalar>::epsilon()
144 Объявляет — cholmod_sparse A;
145 Записывает в A значение viewAsCholmod(mat)
146 Записывает в m_rows значение matrix.rows()
147 Объявляет — Index col = matrix.cols();
148 Записывает в m_rank значение SuiteSparseQR<Scalar>(m_ordering, pivotThreshold, col, &A, &m_cR, &m_E, &m_H, &m_HPinv, &m_HTau, &m_cc)
151 Если (!m_cR)
153   Записывает в m_info значение NumericalIssue
154   Записывает в m_isInitialized значение false
155   Завершает вызов без значения
157 Записывает в m_info значение Success
158 Записывает в m_isInitialized значение true
159 Записывает в m_isRUpToDate значение false
```

<a id="sym-1797397"></a>

## Eigen::SPQR::rows

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 164 · function

```
Index Eigen::SPQR::rows() const
```

AST · строки 164–164

```
164 Возвращает m_rows
```

<a id="sym-1797398"></a>

## Eigen::SPQR::cols

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 169 · function

```
Index Eigen::SPQR::cols() const
```

AST · строки 169–169

```
169 Возвращает m_cR->ncol
```

<a id="sym-1797399"></a>

## Eigen::SPQR::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 172 · function

```
void Eigen::SPQR::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

AST · строки 172–197

```
174 Вызывает eigen_assert(m_isInitialized && " The QR factorization should be computed first, call compute()")
175 Вызывает eigen_assert(b.cols()==1 && "This method is for vectors only")
178 Объявляет — typename Dest::PlainObject y, y2;
179 Записывает в y значение matrixQ().transpose() * b
182 Объявляет — Index rk = this->rank();
183 Записывает в y2 значение y
184 Вызывает y.resize((std::max)(cols(),Index(y.rows())),y.cols())
185 Записывает в y.topRows(rk) значение this->matrixR().topLeftCorner(rk, rk).template triangularView<Upper>().solve(y2.topRows(rk))
190 Цикл — for(Index i = 0; i < rk; ++i)
190   Записывает в dest.row(m_E[i]) значение y.row(i)
191 Цикл — for(Index i = rk; i < cols(); ++i)
191   Вызывает dest.row(m_E[i]).setZero()
196 Записывает в m_info значение Success
```

<a id="sym-1797400"></a>

## Eigen::SPQR::matrixR

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 201 · function

```
const MatrixType Eigen::SPQR::matrixR() const
```

AST · строки 201–209

```
203 Вызывает eigen_assert(m_isInitialized && " The QR factorization should be computed first, call compute()")
204 Если (!m_isRUpToDate)
205   Записывает в m_R значение viewAsEigen<Scalar,ColMajor, typename MatrixType::StorageIndex>(*m_cR)
206   Записывает в m_isRUpToDate значение true
208 Возвращает m_R
```

<a id="sym-1797401"></a>

## Eigen::SPQR::matrixQ

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 211 · function

```
SPQRMatrixQReturnType<SPQR> Eigen::SPQR::matrixQ() const
```

AST · строки 211–214

```
213 Возвращает SPQRMatrixQReturnType<SPQR>(*this)
```

<a id="sym-1797402"></a>

## Eigen::SPQR::colsPermutation

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 216 · function

```
PermutationType Eigen::SPQR::colsPermutation() const
```

AST · строки 216–220

```
218 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
219 Возвращает PermutationType(m_E, m_cR->ncol)
```

<a id="sym-1797403"></a>

## Eigen::SPQR::rank

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 225 · function

```
Index Eigen::SPQR::rank() const
```

AST · строки 225–229

```
227 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
228 Возвращает m_cc.SPQR_istat[4]
```

<a id="sym-1797404"></a>

## Eigen::SPQR::setSPQROrdering

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 231 · function

```
void Eigen::SPQR::setSPQROrdering(int ord)
```

Выполняет присваивание m_ordering из ord. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в m_ordering значение ord
```

<a id="sym-1797405"></a>

## Eigen::SPQR::setPivotThreshold

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 233 · function

```
void Eigen::SPQR::setPivotThreshold(const RealScalar & tol)
```

AST · строки 233–237

```
235 Записывает в m_useDefaultThreshold значение false
236 Записывает в m_tolerance значение tol
```

<a id="sym-1797406"></a>

## Eigen::SPQR::cholmodCommon

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 240 · function

```
cholmod_common * Eigen::SPQR::cholmodCommon() const
```

Применяет унарный оператор & к m_cc и возвращает результат.

AST · строки 240–240

```
240 Возвращает &m_cc
```

<a id="sym-1797407"></a>

## Eigen::SPQR::info

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 248 · function

```
ComputationInfo Eigen::SPQR::info() const
```

AST · строки 248–252

```
250 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
251 Возвращает m_info
```

<a id="sym-1797408"></a>

## Eigen::SPQR_QProduct::SPQR_QProduct

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 280 · function

```
Eigen::SPQR_QProduct::SPQR_QProduct(const SPQRType & spqr,const Derived & other,bool transpose)
```

AST · строки 280–280

```
280 Инициализирует — : m_spqr(spqr),m_other(other),m_transpose(transpose)
280 Пустое тело функции.
```

<a id="sym-1797409"></a>

## Eigen::SPQR_QProduct::rows

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 282 · function

```
Index Eigen::SPQR_QProduct::rows() const
```

AST · строки 282–282

```
282 Возвращает m_transpose ? m_spqr.rows() : m_spqr.cols()
```

<a id="sym-1797410"></a>

## Eigen::SPQR_QProduct::cols

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 283 · function

```
Index Eigen::SPQR_QProduct::cols() const
```

Возвращает результат m_other.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает m_other.cols()
```

<a id="sym-1797411"></a>

## Eigen::SPQR_QProduct::evalTo

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 286 · function

```
void Eigen::SPQR_QProduct::evalTo(ResType & res) const
```

AST · строки 286–296

```
288 Объявляет — cholmod_dense y_cd;
289 Объявляет — cholmod_dense *x_cd;
290 Объявляет — int method = m_transpose ? SPQR_QTX : SPQR_QX;
291 Объявляет — cholmod_common *cc = m_spqr.cholmodCommon();
292 Записывает в y_cd значение viewAsCholmod(m_other.const_cast_derived())
293 Записывает в x_cd значение SuiteSparseQR_qmult<Scalar>(method, m_spqr.m_H, m_spqr.m_HTau, m_spqr.m_HPinv, &y_cd, cc)
294 Записывает в res значение Matrix<Scalar,ResType::RowsAtCompileTime,ResType::ColsAtCompileTime>::Map(reinterpret_cast<Scalar*>(x_cd->x), x_cd->nrow, x_cd->ncol)
295 Вызывает cholmod_l_free_dense(&x_cd, cc)
```

<a id="sym-1797412"></a>

## Eigen::SPQRMatrixQReturnType::SPQRMatrixQReturnType

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 305 · function

```
Eigen::SPQRMatrixQReturnType::SPQRMatrixQReturnType(const SPQRType & spqr)
```

AST · строки 305–305

```
305 Инициализирует — : m_spqr(spqr)
305 Пустое тело функции.
```

<a id="sym-1797413"></a>

## Eigen::SPQRMatrixQReturnType::operator *

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 307 · function

```
SPQR_QProduct<SPQRType,Derived> Eigen::SPQRMatrixQReturnType::operator *(const MatrixBase<Derived> & other)
```

AST · строки 307–310

```
309 Возвращает SPQR_QProduct<SPQRType,Derived>(m_spqr,other.derived(),false)
```

<a id="sym-1797414"></a>

## Eigen::SPQRMatrixQReturnType::adjoint

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 311 · function

```
SPQRMatrixQTransposeReturnType<SPQRType> Eigen::SPQRMatrixQReturnType::adjoint() const
```

AST · строки 311–314

```
313 Возвращает SPQRMatrixQTransposeReturnType<SPQRType>(m_spqr)
```

<a id="sym-1797415"></a>

## Eigen::SPQRMatrixQReturnType::transpose

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 316 · function

```
SPQRMatrixQTransposeReturnType<SPQRType> Eigen::SPQRMatrixQReturnType::transpose() const
```

AST · строки 316–319

```
318 Возвращает SPQRMatrixQTransposeReturnType<SPQRType>(m_spqr)
```

<a id="sym-1797416"></a>

## Eigen::SPQRMatrixQTransposeReturnType::SPQRMatrixQTransposeReturnType

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 325 · function

```
Eigen::SPQRMatrixQTransposeReturnType::SPQRMatrixQTransposeReturnType(const SPQRType & spqr)
```

AST · строки 325–325

```
325 Инициализирует — : m_spqr(spqr)
325 Пустое тело функции.
```

<a id="sym-1797417"></a>

## Eigen::SPQRMatrixQTransposeReturnType::operator *

Source/ThirdParty/Eigen/Eigen/src/SPQRSupport/SuiteSparseQRSupport.h, строка 327 · function

```
SPQR_QProduct<SPQRType,Derived> Eigen::SPQRMatrixQTransposeReturnType::operator *(const MatrixBase<Derived> & other)
```

AST · строки 327–330

```
329 Возвращает SPQR_QProduct<SPQRType,Derived>(m_spqr,other.derived(), true)
```

<a id="sym-1797418"></a>

## Eigen::BDCSVD::BDCSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 114 · function

```
Eigen::BDCSVD::BDCSVD()
```

AST · строки 114–115

```
114 Инициализирует — : m_algoswap(16), m_isTranspose(false), m_compU(false), m_compV(false), m_numIters(0)
115 Пустое тело функции.
```

<a id="sym-1797419"></a>

## Eigen::BDCSVD::BDCSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 124 · function

```
Eigen::BDCSVD::BDCSVD(Index rows,Index cols,unsigned int computationOptions=0)
```

AST · строки 124–128

```
125 Инициализирует — : m_algoswap(16), m_numIters(0)
127 Вызывает allocate(rows, cols, computationOptions)
```

<a id="sym-1797420"></a>

## Eigen::BDCSVD::BDCSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 140 · function

```
Eigen::BDCSVD::BDCSVD(const MatrixType & matrix,unsigned int computationOptions=0)
```

AST · строки 140–144

```
141 Инициализирует — : m_algoswap(16), m_numIters(0)
143 Вызывает compute(matrix, computationOptions)
```

<a id="sym-1797421"></a>

## Eigen::BDCSVD::~BDCSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 146 · function

```
Eigen::BDCSVD::~BDCSVD()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1797422"></a>

## Eigen::BDCSVD::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 160 · prototype

```
BDCSVD & Eigen::BDCSVD::compute(const MatrixType & matrix,unsigned int computationOptions)
```

Комментарий исходника

```
\brief Method performing the decomposition of given matrix using custom options.

\param matrix the matrix to decompose
\param computationOptions optional parameter allowing to specify if you want full or thin U or V unitaries to be computed.
                          By default, none is computed. This is a bit - field, the possible bits are #ComputeFullU, #ComputeThinU, 
                          #ComputeFullV, #ComputeThinV.

Thin unitaries are only available if your matrix type has a Dynamic number of columns (for example MatrixXf). They also are not
available with the (non - default) FullPivHouseholderQR preconditioner.
```

<a id="sym-1797423"></a>

## Eigen::BDCSVD::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 168 · function

```
BDCSVD & Eigen::BDCSVD::compute(const MatrixType & matrix)
```

Возвращает результат compute с аргументами matrix, this->m_computationOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168–171

```
170 Возвращает compute(matrix, this->m_computationOptions)
```

<a id="sym-1797424"></a>

## Eigen::BDCSVD::setSwitchSize

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 173 · function

```
void Eigen::BDCSVD::setSwitchSize(int s)
```

AST · строки 173–177

```
175 Вызывает eigen_assert(s>3 && "BDCSVD the size of the algo switch has to be greater than 3")
176 Записывает в m_algoswap значение s
```

<a id="sym-1797425"></a>

## Eigen::BDCSVD::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 180 · prototype

```
void Eigen::BDCSVD::allocate(Index rows,Index cols,unsigned int computationOptions)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 127](symbols-1798.md#sym-1797419) · [строка 250](symbols-1798.md#sym-1797438)

<a id="sym-1797426"></a>

## Eigen::BDCSVD::divide

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 181 · prototype

```
void Eigen::BDCSVD::divide(Index firstCol,Index lastCol,Index firstRowW,Index firstColW,Index shift)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 294](symbols-1798.md#sym-1797438)

<a id="sym-1797427"></a>

## Eigen::BDCSVD::computeSVDofM

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 182 · prototype

```
void Eigen::BDCSVD::computeSVDofM(Index firstCol,Index n,MatrixXr & U,VectorType & singVals,MatrixXr & V)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 558](symbols-1798.md#sym-1797441)

<a id="sym-1797428"></a>

## Eigen::BDCSVD::computeSingVals

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 183 · prototype

```
void Eigen::BDCSVD::computeSingVals(const ArrayRef & col0,const ArrayRef & diag,const IndicesRef & perm,VectorType & singVals,ArrayRef shifts,ArrayRef mus)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797444)

<a id="sym-1797429"></a>

## Eigen::BDCSVD::perturbCol0

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 184 · prototype

```
void Eigen::BDCSVD::perturbCol0(const ArrayRef & col0,const ArrayRef & diag,const IndicesRef & perm,const VectorType & singVals,const ArrayRef & shifts,const ArrayRef & mus,ArrayRef zhat)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797445)

<a id="sym-1797430"></a>

## Eigen::BDCSVD::computeSingVecs

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 185 · prototype

```
void Eigen::BDCSVD::computeSingVecs(const ArrayRef & zhat,const ArrayRef & diag,const IndicesRef & perm,const VectorType & singVals,const ArrayRef & shifts,const ArrayRef & mus,MatrixXr & U,MatrixXr & V)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797446)

<a id="sym-1797431"></a>

## Eigen::BDCSVD::deflation43

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 186 · prototype

```
void Eigen::BDCSVD::deflation43(Index firstCol,Index shift,Index i,Index size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1231](symbols-1798.md#sym-1797449)

<a id="sym-1797432"></a>

## Eigen::BDCSVD::deflation44

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 187 · prototype

```
void Eigen::BDCSVD::deflation44(Index firstColu,Index firstColm,Index firstRowW,Index firstColW,Index i,Index j,Index size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1335](symbols-1798.md#sym-1797449)

<a id="sym-1797433"></a>

## Eigen::BDCSVD::deflation

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 188 · prototype

```
void Eigen::BDCSVD::deflation(Index firstCol,Index lastCol,Index k,Index firstRowW,Index firstColW,Index shift)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 542](symbols-1798.md#sym-1797441)

<a id="sym-1797434"></a>

## Eigen::BDCSVD::copyUV

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 190 · prototype

```
void Eigen::BDCSVD::copyUV(const HouseholderU & householderU,const HouseholderV & householderV,const NaiveU & naiveU,const NaiveV & naivev)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797439)

<a id="sym-1797435"></a>

## Eigen::BDCSVD::structured_update

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 191 · prototype

```
void Eigen::BDCSVD::structured_update(Block<MatrixXr,Dynamic,Dynamic> A,const MatrixXr & B,Index n1)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797440)

<a id="sym-1797436"></a>

## Eigen::BDCSVD::secularEq

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 192 · prototype

```
RealScalar Eigen::BDCSVD::secularEq(RealScalar x,const ArrayRef & col0,const ArrayRef & diag,const IndicesRef & perm,const ArrayRef & diagShifted,RealScalar shift)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797443)

<a id="sym-1797437"></a>

## Eigen::BDCSVD::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 222 · function

```
void Eigen::BDCSVD::allocate(Eigen::Index rows,Eigen::Index cols,unsigned int computationOptions)
```

AST · строки 222–242

```
224 Записывает в m_isTranspose значение (cols > rows)
226 Если (Base::allocate(rows, cols, computationOptions))
227   Завершает вызов без значения
229 Записывает в m_computed значение MatrixXr::Zero(m_diagSize + 1, m_diagSize )
230 Записывает в m_compU значение computeV()
231 Записывает в m_compV значение computeU()
232 Если (m_isTranspose)
233   Вызывает std::swap(m_compU, m_compV)
235 Если (m_compU)
235   Записывает в m_naiveU значение MatrixXr::Zero(m_diagSize + 1, m_diagSize + 1 )
236 Иначе
236   Записывает в m_naiveU значение MatrixXr::Zero(2, m_diagSize + 1 )
238 Если (m_compV)
238   Записывает в m_naiveV значение MatrixXr::Zero(m_diagSize, m_diagSize)
240 Вызывает m_workspace.resize((m_diagSize+1)*(m_diagSize+1)*3)
241 Вызывает m_workspaceI.resize(3*m_diagSize)
```

<a id="sym-1797438"></a>

## Eigen::BDCSVD::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 245 · function

```
BDCSVD<MatrixType> & Eigen::BDCSVD::compute(const MatrixType & matrix,unsigned int computationOptions)
```

Границы Ctags · строки 245–327

```
247 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
248   Операция — std::cout << "\n\n\n======================================================================================================================\n\n\n"
250 Вызывает allocate(matrix.rows(), matrix.cols(), computationOptions)
251 Объявляет — using std::abs;
253 Объявляет — const RealScalar considerZero = (std::numeric_limits<RealScalar>::min)();
256 Если (matrix.cols() < m_algoswap)
259   Объявляет — JacobiSVD<MatrixType> jsvd(matrix,computationOptions);
260   Записывает в m_isInitialized значение true
261   Записывает в m_info значение jsvd.info()
262   Если (m_info == Success || m_info == NoConvergence)
263     Если (computeU())
263       Записывает в m_matrixU значение jsvd.matrixU()
264     Если (computeV())
264       Записывает в m_matrixV значение jsvd.matrixV()
265     Записывает в m_singularValues значение jsvd.singularValues()
266     Записывает в m_nonzeroSingularValues значение jsvd.nonzeroSingularValues()
268   Возвращает *this
272 Объявляет — RealScalar scale = matrix.cwiseAbs().template maxCoeff<PropagateNaN>();
273 Если (!(numext::isfinite)(scale))
274   Записывает в m_isInitialized значение true
275   Записывает в m_info значение InvalidInput
276   Возвращает *this
279 Если (scale==Literal(0))
279   Записывает в scale значение Literal(1)
280 Объявляет — MatrixX copy;
281 Если (m_isTranspose)
281   Записывает в copy значение matrix.adjoint()/scale
282 Иначе
282   Записывает в copy значение matrix/scale
286 Объявляет — internal::UpperBidiagonalization<MatrixX> bid(copy);
289 Вызывает m_naiveU.setZero()
290 Вызывает m_naiveV.setZero()
292 Записывает в m_computed.topRows(m_diagSize) значение bid.bidiagonal().toDenseMatrix().transpose()
293 Вызывает m_computed.template bottomRows<1>().setZero()
294 Вызывает divide(0, m_diagSize - 1, 0, 0, 0)
295 Если (m_info != Success && m_info != NoConvergence)
296   Записывает в m_isInitialized значение true
297   Возвращает *this
301 Цикл — for (int i=0; i<m_diagSize; i++)
303   Объявляет — RealScalar a = abs(m_computed.coeff(i, i));
304   Записывает в m_singularValues.coeffRef(i) значение a * scale
305   Если (a<considerZero)
307     Записывает в m_nonzeroSingularValues значение i
308     Вызывает m_singularValues.tail(m_diagSize - i - 1).setZero()
309     Выходит из ближайшего цикла или switch — break;
311   Иначе
311     Если (i == m_diagSize - 1)
313       Записывает в m_nonzeroSingularValues значение i + 1
314       Выходит из ближайшего цикла или switch — break;
318 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
322 Если (m_isTranspose)
322   Вызывает copyUV(bid.householderV(), bid.householderU(), m_naiveV, m_naiveU)
323 Иначе
323   Вызывает copyUV(bid.householderU(), bid.householderV(), m_naiveU, m_naiveV)
325 Записывает в m_isInitialized значение true
326 Возвращает *this
```

<a id="sym-1797439"></a>

## Eigen::BDCSVD::copyUV

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 332 · function

```
void Eigen::BDCSVD::copyUV(const HouseholderU & householderU,const HouseholderV & householderV,const NaiveU & naiveU,const NaiveV & naiveV)
```

AST · строки 332–349

```
335 Если (computeU())
337   Объявляет — Index Ucols = m_computeThinU ? m_diagSize : householderU.cols();
338   Записывает в m_matrixU значение MatrixX::Identity(householderU.cols(), Ucols)
339   Записывает в m_matrixU.topLeftCorner(m_diagSize, m_diagSize) значение naiveV.template cast<Scalar>().topLeftCorner(m_diagSize, m_diagSize)
340   Вызывает householderU.applyThisOnTheLeft(m_matrixU)
342 Если (computeV())
344   Объявляет — Index Vcols = m_computeThinV ? m_diagSize : householderV.cols();
345   Записывает в m_matrixV значение MatrixX::Identity(householderV.cols(), Vcols)
346   Записывает в m_matrixV.topLeftCorner(m_diagSize, m_diagSize) значение naiveU.template cast<Scalar>().topLeftCorner(m_diagSize, m_diagSize)
347   Вызывает householderV.applyThisOnTheLeft(m_matrixV)
```

<a id="sym-1797440"></a>

## Eigen::BDCSVD::structured_update

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 360 · function

```
void Eigen::BDCSVD::structured_update(Block<MatrixXr,Dynamic,Dynamic> A,const MatrixXr & B,Index n1)
```

AST · строки 360–398

```
362 Объявляет — Index n = A.rows();
363 Если (n>100)
367   Объявляет — Index n2 = n - n1;
368   Объявляет — Map<MatrixXr> A1(m_workspace.data() , n1, n);
369   Объявляет — Map<MatrixXr> A2(m_workspace.data()+ n1*n, n2, n);
370   Объявляет — Map<MatrixXr> B1(m_workspace.data()+ n*n, n, n);
371   Объявляет — Map<MatrixXr> B2(m_workspace.data()+2*n*n, n, n);
372   Объявляет — Index k1=0, k2=0;
373   Цикл — for(Index j=0; j<n; ++j)
375     Если ( (A.col(j).head(n1).array()!=Literal(0)).any() )
377       Записывает в A1.col(k1) значение A.col(j).head(n1)
378       Записывает в B1.row(k1) значение B.row(j)
379       Операция — ++k1
381     Если ( (A.col(j).tail(n2).array()!=Literal(0)).any() )
383       Записывает в A2.col(k2) значение A.col(j).tail(n2)
384       Записывает в B2.row(k2) значение B.row(j)
385       Операция — ++k2
389   Записывает в A.topRows(n1).noalias() значение A1.leftCols(k1) * B1.topRows(k1)
390   Записывает в A.bottomRows(n2).noalias() значение A2.leftCols(k2) * B2.topRows(k2)
392 Иначе
394   Объявляет — Map<MatrixXr,Aligned> tmp(m_workspace.data(),n,n);
395   Записывает в tmp.noalias() значение A*B
396   Записывает в A значение tmp
```

<a id="sym-1797441"></a>

## Eigen::BDCSVD::divide

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 411 · function

```
void Eigen::BDCSVD::divide(Eigen::Index firstCol,Eigen::Index lastCol,Eigen::Index firstRowW,Eigen::Index firstColW,Eigen::Index shift)
```

AST · строки 411–584

```
414 Объявляет — using std::pow;
415 Объявляет — using std::sqrt;
416 Объявляет — using std::abs;
417 Объявляет — const Index n = lastCol - firstCol + 1;
418 Объявляет — const Index k = n/2;
419 Объявляет — const RealScalar considerZero = (std::numeric_limits<RealScalar>::min)();
420 Объявляет — RealScalar alphaK;
421 Объявляет — RealScalar betaK;
422 Объявляет — RealScalar r0;
423 Объявляет — RealScalar lambda, phi, c0, s0;
424 Объявляет — VectorType l, f;
427 Если (n < m_algoswap)
430   Объявляет — JacobiSVD<MatrixXr> b(m_computed.block(firstCol, firstCol, n + 1, n), ComputeFullU | (m_compV ? ComputeFullV : 0));
431   Записывает в m_info значение b.info()
432   Если (m_info != Success && m_info != NoConvergence)
432     Завершает вызов без значения
433   Если (m_compU)
434     Записывает в m_naiveU.block(firstCol, firstCol, n + 1, n + 1).real() значение b.matrixU()
435   Иначе
437     Записывает в m_naiveU.row(0).segment(firstCol, n + 1).real() значение b.matrixU().row(0)
438     Записывает в m_naiveU.row(1).segment(firstCol, n + 1).real() значение b.matrixU().row(n)
440   Если (m_compV)
440     Записывает в m_naiveV.block(firstRowW, firstColW, n, n).real() значение b.matrixV()
441   Вызывает m_computed.block(firstCol + shift, firstCol + shift, n + 1, n).setZero()
442   Записывает в m_computed.diagonal().segment(firstCol + shift, n) значение b.singularValues().head(n)
443   Завершает вызов без значения
446 Записывает в alphaK значение m_computed(firstCol + k, firstCol + k)
447 Записывает в betaK значение m_computed(firstCol + k + 1, firstCol + k)
451 Вызывает divide(k + 1 + firstCol, lastCol, k + 1 + firstRowW, k + 1 + firstColW, shift)
452 Если (m_info != Success && m_info != NoConvergence)
452   Завершает вызов без значения
453 Вызывает divide(firstCol, k - 1 + firstCol, firstRowW, firstColW + 1, shift + 1)
454 Если (m_info != Success && m_info != NoConvergence)
454   Завершает вызов без значения
456 Если (m_compU)
458   Записывает в lambda значение m_naiveU(firstCol + k, firstCol + k)
459   Записывает в phi значение m_naiveU(firstCol + k + 1, lastCol + 1)
461 Иначе
463   Записывает в lambda значение m_naiveU(1, firstCol + k)
464   Записывает в phi значение m_naiveU(0, lastCol + 1)
466 Записывает в r0 значение sqrt((abs(alphaK * lambda) * abs(alphaK * lambda)) + abs(betaK * phi) * abs(betaK * phi))
467 Если (m_compU)
469   Записывает в l значение m_naiveU.row(firstCol + k).segment(firstCol, k)
470   Записывает в f значение m_naiveU.row(firstCol + k + 1).segment(firstCol + k + 1, n - k - 1)
472 Иначе
474   Записывает в l значение m_naiveU.row(1).segment(firstCol, k)
475   Записывает в f значение m_naiveU.row(0).segment(firstCol + k + 1, n - k - 1)
477 Если (m_compV)
477   Записывает в m_naiveV(firstRowW+k, firstColW) значение Literal(1)
478 Если (r0<considerZero)
480   Записывает в c0 значение Literal(1)
481   Записывает в s0 значение Literal(0)
483 Иначе
485   Записывает в c0 значение alphaK * lambda / r0
486   Записывает в s0 значение betaK * phi / r0
489 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
490   Вызывает assert(m_naiveU.allFinite())
491   Вызывает assert(m_naiveV.allFinite())
492   Вызывает assert(m_computed.allFinite())
495 Если (m_compU)
497   Объявляет — MatrixXr q1 (m_naiveU.col(firstCol + k).segment(firstCol, k + 1));
499   Цикл — for (Index i = firstCol + k - 1; i >= firstCol; i--)
500     Записывает в m_naiveU.col(i + 1).segment(firstCol, k + 1) значение m_naiveU.col(i).segment(firstCol, k + 1)
502   Записывает в m_naiveU.col(firstCol).segment( firstCol, k + 1) значение (q1 * c0)
504   Записывает в m_naiveU.col(lastCol + 1).segment(firstCol, k + 1) значение (q1 * ( - s0))
506   Записывает в m_naiveU.col(firstCol).segment(firstCol + k + 1, n - k) значение m_naiveU.col(lastCol + 1).segment(firstCol + k + 1, n - k) * s0
508   Обновляет m_naiveU.col(lastCol + 1).segment(firstCol + k + 1, n - k) операцией *= с c0
510 Иначе
512   Объявляет — RealScalar q1 = m_naiveU(0, firstCol + k);
514   Цикл — for (Index i = firstCol + k - 1; i >= firstCol; i--)
515     Записывает в m_naiveU(0, i + 1) значение m_naiveU(0, i)
517   Записывает в m_naiveU(0, firstCol) значение (q1 * c0)
519   Записывает в m_naiveU(0, lastCol + 1) значение (q1 * ( - s0))
521   Записывает в m_naiveU(1, firstCol) значение m_naiveU(1, lastCol + 1) *s0
523   Обновляет m_naiveU(1, lastCol + 1) операцией *= с c0
524   Вызывает m_naiveU.row(1).segment(firstCol + 1, k).setZero()
525   Вызывает m_naiveU.row(0).segment(firstCol + k + 1, n - k - 1).setZero()
528 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
529   Вызывает assert(m_naiveU.allFinite())
530   Вызывает assert(m_naiveV.allFinite())
531   Вызывает assert(m_computed.allFinite())
534 Записывает в m_computed(firstCol + shift, firstCol + shift) значение r0
535 Записывает в m_computed.col(firstCol + shift).segment(firstCol + shift + 1, k) значение alphaK * l.transpose().real()
536 Записывает в m_computed.col(firstCol + shift).segment(firstCol + shift + k + 1, n - k - 1) значение betaK * f.transpose().real()
538 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
539   Объявляет — ArrayXr tmp1 = (m_computed.block(firstCol+shift, firstCol+shift, n, n)).jacobiSvd().singularValues();
542 Вызывает deflation(firstCol, lastCol, k, firstRowW, firstColW, shift)
543 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
544   Объявляет — ArrayXr tmp2 = (m_computed.block(firstCol+shift, firstCol+shift, n, n)).jacobiSvd().singularValues();
545   Операция — std::cout << "\n\nj1 = " << tmp1.transpose().format(bdcsvdfmt) << "\n"
546   Операция — std::cout << "j2 = " << tmp2.transpose().format(bdcsvdfmt) << "\n\n"
547   Операция — std::cout << "err:      " << ((tmp1-tmp2).abs()>1e-12*tmp2.abs()).transpose() << "\n"
548   Объявляет — static int count = 0;
549   Операция — std::cout << "# " << ++count << "\n\n"
550   Вызывает assert((tmp1-tmp2).matrix().norm() < 1e-14*tmp2.matrix().norm())
556 Объявляет — MatrixXr UofSVD, VofSVD;
557 Объявляет — VectorType singVals;
558 Вызывает computeSVDofM(firstCol + shift, n, UofSVD, singVals, VofSVD)
560 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
561   Вызывает assert(UofSVD.allFinite())
562   Вызывает assert(VofSVD.allFinite())
565 Если (m_compU)
566   Вызывает structured_update(m_naiveU.block(firstCol, firstCol, n + 1, n + 1), UofSVD, (n+2)/2)
567 Иначе
569   Объявляет — Map<Matrix<RealScalar,2,Dynamic>,Aligned> tmp(m_workspace.data(),2,n+1);
570   Записывает в tmp.noalias() значение m_naiveU.middleCols(firstCol, n+1) * UofSVD
571   Записывает в m_naiveU.middleCols(firstCol, n + 1) значение tmp
574 Если (m_compV)
574   Вызывает structured_update(m_naiveV.block(firstRowW, firstColW, n, n), VofSVD, (n+1)/2)
576 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
577   Вызывает assert(m_naiveU.allFinite())
578   Вызывает assert(m_naiveV.allFinite())
579   Вызывает assert(m_computed.allFinite())
582 Вызывает m_computed.block(firstCol + shift, firstCol + shift, n, n).setZero()
583 Записывает в m_computed.block(firstCol + shift, firstCol + shift, n, n).diagonal() значение singVals
```

<a id="sym-1797442"></a>

## Eigen::BDCSVD::computeSVDofM

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 595 · function

```
void Eigen::BDCSVD::computeSVDofM(Eigen::Index firstCol,Eigen::Index n,MatrixXr & U,VectorType & singVals,MatrixXr & V)
```

AST · строки 595–720

```
597 Объявляет — const RealScalar considerZero = (std::numeric_limits<RealScalar>::min)();
598 Объявляет — using std::abs;
599 Объявляет — ArrayRef col0 = m_computed.col(firstCol).segment(firstCol, n);
600 Записывает в m_workspace.head(n) значение m_computed.block(firstCol, firstCol, n, n).diagonal()
601 Объявляет — ArrayRef diag = m_workspace.head(n);
602 Записывает в diag(0) значение Literal(0)
605 Вызывает singVals.resize(n)
606 Вызывает U.resize(n+1, n+1)
607 Если (m_compV)
607   Вызывает V.resize(n, n)
609 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
610   Если (col0.hasNaN() || diag.hasNaN())
611     Операция — std::cout << "\n\nHAS NAN\n\n"
617 Объявляет — Index actual_n = n;
618 Цикл с условием — while(actual_n>1 && diag(actual_n-1)==Literal(0))
618   Операция — --actual_n
618   Вызывает eigen_internal_assert(col0(actual_n)==Literal(0))
619 Объявляет — Index m = 0;
620 Цикл — for(Index k=0;k<actual_n;++k)
621   Если (abs(col0(k))>considerZero)
622     Записывает в m_workspaceI(m++) значение k
623 Объявляет — Map<ArrayXi> perm(m_workspaceI.data(),m);
625 Объявляет — Map<ArrayXr> shifts(m_workspace.data()+1*n, n);
626 Объявляет — Map<ArrayXr> mus(m_workspace.data()+2*n, n);
627 Объявляет — Map<ArrayXr> zhat(m_workspace.data()+3*n, n);
629 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
630   Операция — std::cout << "computeSVDofM using:\n"
631   Операция — std::cout << "  z: " << col0.transpose() << "\n"
632   Операция — std::cout << "  d: " << diag.transpose() << "\n"
636 Вызывает computeSingVals(col0, diag, perm, singVals, shifts, mus)
638 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
639   Операция — std::cout << "  j:        " << (m_computed.block(firstCol, firstCol, n, n)).jacobiSvd().singularValues().transpose().reverse() << "\n\n"
640   Операция — std::cout << "  sing-val: " << singVals.transpose() << "\n"
641   Операция — std::cout << "  mu:       " << mus.transpose() << "\n"
642   Операция — std::cout << "  shift:    " << shifts.transpose() << "\n"
645   Операция — std::cout << "\n\n    mus:    " << mus.head(actual_n).transpose() << "\n\n"
646   Операция — std::cout << "    check1 (expect0) : " << ((singVals.array()-(shifts+mus)) / singVals.array()).head(actual_n).transpose() << "\n\n"
647   Вызывает assert((((singVals.array()-(shifts+mus)) / singVals.array()).head(actual_n) >= 0).all())
648   Операция — std::cout << "    check2 (>0)      : " << ((singVals.array()-diag) / singVals.array()).head(actual_n).transpose() << "\n\n"
649   Вызывает assert((((singVals.array()-diag) / singVals.array()).head(actual_n) >= 0).all())
653 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
654   Вызывает assert(singVals.allFinite())
655   Вызывает assert(mus.allFinite())
656   Вызывает assert(shifts.allFinite())
660 Вызывает perturbCol0(col0, diag, perm, singVals, shifts, mus, zhat)
661 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
662   Операция — std::cout << "  zhat: " << zhat.transpose() << "\n"
665 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
666   Вызывает assert(zhat.allFinite())
669 Вызывает computeSingVecs(zhat, diag, perm, singVals, shifts, mus, U, V)
671 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
672   Операция — std::cout << "U^T U: " << (U.transpose() * U - MatrixXr(MatrixXr::Identity(U.cols(),U.cols()))).norm() << "\n"
673   Операция — std::cout << "V^T V: " << (V.transpose() * V - MatrixXr(MatrixXr::Identity(V.cols(),V.cols()))).norm() << "\n"
676 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
677   Вызывает assert(m_naiveU.allFinite())
678   Вызывает assert(m_naiveV.allFinite())
679   Вызывает assert(m_computed.allFinite())
680   Вызывает assert(U.allFinite())
681   Вызывает assert(V.allFinite())
688 Цикл — for(Index i=0; i<actual_n-1; ++i)
690   Если (singVals(i)>singVals(i+1))
692     Объявляет — using std::swap;
693     Вызывает swap(singVals(i),singVals(i+1))
694     Вызывает U.col(i).swap(U.col(i+1))
695     Если (m_compV)
695       Вызывает V.col(i).swap(V.col(i+1))
699 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
701   Объявляет — bool singular_values_sorted = (((singVals.segment(1,actual_n-1)-singVals.head(actual_n-1))).array() >= 0).all();
702   Если (!singular_values_sorted)
703     Операция — std::cout << "Singular values are not sorted: " << singVals.segment(1,actual_n).transpose() << "\n"
704   Вызывает assert(singular_values_sorted)
710 Вызывает singVals.head(actual_n).reverseInPlace()
711 Вызывает U.leftCols(actual_n).rowwise().reverseInPlace()
712 Если (m_compV)
712   Вызывает V.leftCols(actual_n).rowwise().reverseInPlace()
714 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
715   Объявляет — JacobiSVD<MatrixXr> jsvd(m_computed.block(firstCol, firstCol, n, n) );
716   Операция — std::cout << "  * j:        " << jsvd.singularValues().transpose() << "\n\n"
717   Операция — std::cout << "  * sing-val: " << singVals.transpose() << "\n"
```

<a id="sym-1797443"></a>

## Eigen::BDCSVD::secularEq

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 723 · function

```
BDCSVD<MatrixType>::RealScalar Eigen::BDCSVD::secularEq(RealScalar mu,const ArrayRef & col0,const ArrayRef & diag,const IndicesRef & perm,const ArrayRef & diagShifted,RealScalar shift)
```

AST · строки 723–736

```
725 Объявляет — Index m = perm.size();
726 Объявляет — RealScalar res = Literal(1);
727 Цикл — for(Index i=0; i<m; ++i)
729   Объявляет — Index j = perm(i);
732   Обновляет res операцией += с (col0(j) / (diagShifted(j) - mu)) * (col0(j) / (diag(j) + shift + mu))
734 Возвращает res
```

<a id="sym-1797444"></a>

## Eigen::BDCSVD::computeSingVals

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 739 · function

```
void Eigen::BDCSVD::computeSingVals(const ArrayRef & col0,const ArrayRef & diag,const IndicesRef & perm,VectorType & singVals,ArrayRef shifts,ArrayRef mus)
```

AST · строки 739–980

```
742 Объявляет — using std::abs;
743 Объявляет — using std::swap;
744 Объявляет — using std::sqrt;
746 Объявляет — Index n = col0.size();
747 Объявляет — Index actual_n = n;
750 Цикл с условием — while(actual_n>1 && col0(actual_n-1)==Literal(0))
750   Операция — --actual_n
752 Цикл — for (Index k = 0; k < n; ++k)
754   Если (col0(k) == Literal(0) || actual_n==1)
758     Записывает в singVals(k) значение k==0 ? col0(0) : diag(k)
759     Записывает в mus(k) значение Literal(0)
760     Записывает в shifts(k) значение k==0 ? col0(0) : diag(k)
761     Переходит к следующей итерации — continue;
765   Объявляет — RealScalar left = diag(k);
766   Объявляет — RealScalar right;
767   Если (k==actual_n-1)
768     Записывает в right значение (diag(actual_n-1) + col0.matrix().norm())
769   Иначе
774     Объявляет — Index l = k+1;
775     Цикл с условием — while(col0(l)==Literal(0))
775       Операция — ++l
775       Вызывает eigen_internal_assert(l<actual_n)
776     Записывает в right значение diag(l)
780   Объявляет — RealScalar mid = left + (right-left) / Literal(2);
781   Объявляет — RealScalar fMid = secularEq(mid, col0, diag, perm, diag, Literal(0));
782   Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
783     Операция — std::cout << "right-left = " << right-left << "\n"
786     Операция — std::cout << "     = " << secularEq(left+RealScalar(0.000001)*(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.1) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.2) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.3) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.4) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.49) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.5) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.51) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.6) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.7) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.8) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.9) *(right-left), col0, diag, perm, diag, 0) << " " << secularEq(left+RealScalar(0.999999)*(right-left), col0, diag, perm, diag, 0) << "\n"
800   Объявляет — RealScalar shift = (k == actual_n-1 || fMid > Literal(0)) ? left : right;
803   Объявляет — Map<ArrayXr> diagShifted(m_workspace.data()+4*n, n);
804   Записывает в diagShifted значение diag - shift
806   Если (k!=actual_n-1)
809     Объявляет — RealScalar midShifted = (right - left) / RealScalar(2);
810     Если (shift==right)
811       Записывает в midShifted значение -midShifted
812     Объявляет — RealScalar fMidShifted = secularEq(midShifted, col0, diag, perm, diagShifted, shift);
813     Если (fMidShifted>0)
816       Записывает в shift значение fMidShifted > Literal(0) ? left : right
817       Записывает в diagShifted значение diag - shift
822   Объявляет — RealScalar muPrev, muCur;
823   Если (shift == left)
825     Записывает в muPrev значение (right - left) * RealScalar(0.1)
826     Если (k == actual_n-1)
826       Записывает в muCur значение right - left
827     Иначе
827       Записывает в muCur значение (right - left) * RealScalar(0.5)
829   Иначе
831     Записывает в muPrev значение -(right - left) * RealScalar(0.1)
832     Записывает в muCur значение -(right - left) * RealScalar(0.5)
835   Объявляет — RealScalar fPrev = secularEq(muPrev, col0, diag, perm, diagShifted, shift);
836   Объявляет — RealScalar fCur = secularEq(muCur, col0, diag, perm, diagShifted, shift);
837   Если (abs(fPrev) < abs(fCur))
839     Вызывает swap(fPrev, fCur)
840     Вызывает swap(muPrev, muCur)
845   Объявляет — bool useBisection = fPrev*fCur>Literal(0);
846   Цикл с условием — while (fCur!=Literal(0) && abs(muCur - muPrev) > Literal(8) * NumTraits<RealScalar>::epsilon() * numext::maxi<RealScalar>(abs(muCur), abs(muPrev)) && abs(fCur - fPrev)>NumTraits<RealScalar>::epsilon() && !useBisection)
848     Операция — ++m_numIters
851     Объявляет — RealScalar a = (fCur - fPrev) / (Literal(1)/muCur - Literal(1)/muPrev);
852     Объявляет — RealScalar b = fCur - a / muCur;
854     Объявляет — RealScalar muZero = -a/b;
855     Объявляет — RealScalar fZero = secularEq(muZero, col0, diag, perm, diagShifted, shift);
857     Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
858       Вызывает assert((numext::isfinite)(fZero))
861     Записывает в muPrev значение muCur
862     Записывает в fPrev значение fCur
863     Записывает в muCur значение muZero
864     Записывает в fCur значение fZero
866     Если (shift == left && (muCur < Literal(0) || muCur > right - left))
866       Записывает в useBisection значение true
867     Если (shift == right && (muCur < -(right - left) || muCur > Literal(0)))
867       Записывает в useBisection значение true
868     Если (abs(fCur)>abs(fPrev))
868       Записывает в useBisection значение true
872   Если (useBisection)
874     Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
875       Операция — std::cout << "useBisection for k = " << k << ", actual_n = " << actual_n << "\n"
877     Объявляет — RealScalar leftShifted, rightShifted;
878     Если (shift == left)
882       Записывает в leftShifted значение numext::maxi<RealScalar>( (std::numeric_limits<RealScalar>::min)(), Literal(2) * abs(col0(k)) / sqrt((std::numeric_limits<RealScalar>::max)()) )
885       Вызывает eigen_internal_assert( (numext::isfinite)( (col0(k)/leftShifted)*(col0(k)/(diag(k)+shift+leftShifted)) ) )
888       Записывает в rightShifted значение (k==actual_n-1) ? right : ((right - left) * RealScalar(0.51))
890     Иначе
892       Записывает в leftShifted значение -(right - left) * RealScalar(0.51)
893       Если (k+1<n)
894         Записывает в rightShifted значение -numext::maxi<RealScalar>( (std::numeric_limits<RealScalar>::min)(), abs(col0(k+1)) / sqrt((std::numeric_limits<RealScalar>::max)()) )
895       Иначе
896         Записывает в rightShifted значение -(std::numeric_limits<RealScalar>::min)()
899     Объявляет — RealScalar fLeft = secularEq(leftShifted, col0, diag, perm, diagShifted, shift);
900     Вызывает eigen_internal_assert(fLeft<Literal(0))
902     Ветка препроцессора — #if defined EIGEN_INTERNAL_DEBUGGING || defined EIGEN_BDCSVD_SANITY_CHECKS
903       Объявляет — RealScalar fRight = secularEq(rightShifted, col0, diag, perm, diagShifted, shift);
906     Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
907       Если (!(numext::isfinite)(fLeft))
908         Операция — std::cout << "f(" << leftShifted << ") =" << fLeft << " ; " << left << " " << shift << " " << right << "\n"
909       Вызывает assert((numext::isfinite)(fLeft))
911       Если (!(numext::isfinite)(fRight))
912         Операция — std::cout << "f(" << rightShifted << ") =" << fRight << " ; " << left << " " << shift << " " << right << "\n"
916     Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
917       Если (!(fLeft * fRight<0))
919         Операция — std::cout << "f(leftShifted) using  leftShifted=" << leftShifted << " ;  diagShifted(1:10):" << diagShifted.head(10).transpose() << "\n ; " << "left==shift=" << bool(left==shift) << " ; left-shift = " << (left-shift) << "\n"
921         Операция — std::cout << "k=" << k << ", " << fLeft << " * " << fRight << " == " << fLeft * fRight << "  ;  " << "[" << left << " .. " << right << "] -> [" << leftShifted << " " << rightShifted << "], shift=" << shift << " ,  f(right)=" << secularEq(0, col0, diag, perm, diagShifted, shift) << " == " << secularEq(right, col0, diag, perm, diag, 0) << " == " << fRight << "\n"
927     Вызывает eigen_internal_assert(fLeft * fRight < Literal(0))
929     Если (fLeft<Literal(0))
931       Цикл с условием — while (rightShifted - leftShifted > Literal(2) * NumTraits<RealScalar>::epsilon() * numext::maxi<RealScalar>(abs(leftShifted), abs(rightShifted)))
933         Объявляет — RealScalar midShifted = (leftShifted + rightShifted) / Literal(2);
934         Записывает в fMid значение secularEq(midShifted, col0, diag, perm, diagShifted, shift)
935         Вызывает eigen_internal_assert((numext::isfinite)(fMid))
937         Если (fLeft * fMid < Literal(0))
939           Записывает в rightShifted значение midShifted
941         Иначе
943           Записывает в leftShifted значение midShifted
944           Записывает в fLeft значение fMid
947       Записывает в muCur значение (leftShifted + rightShifted) / Literal(2)
949     Иначе
955       Записывает в muCur значение (right - left) * RealScalar(0.5)
956       Если (shift == right)
957         Записывает в muCur значение -muCur
961   Записывает в singVals[k] значение shift + muCur
962   Записывает в shifts[k] значение shift
963   Записывает в mus[k] значение muCur
965   Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
966     Если (k+1<n)
967       Операция — std::cout << "found " << singVals[k] << " == " << shift << " + " << muCur << " from " << diag(k) << " .. " << diag(k+1) << "\n"
969   Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
970     Вызывает assert(k==0 || singVals[k]>=singVals[k-1])
971     Вызывает assert(singVals[k]>=diag(k))
```

<a id="sym-1797445"></a>

## Eigen::BDCSVD::perturbCol0

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 985 · function

```
void Eigen::BDCSVD::perturbCol0(const ArrayRef & col0,const ArrayRef & diag,const IndicesRef & perm,const VectorType & singVals,const ArrayRef & shifts,const ArrayRef & mus,ArrayRef zhat)
```

AST · строки 985–1061

```
989 Объявляет — using std::sqrt;
990 Объявляет — Index n = col0.size();
991 Объявляет — Index m = perm.size();
992 Если (m==0)
994   Вызывает zhat.setZero()
995   Завершает вызов без значения
997 Объявляет — Index lastIdx = perm(m-1);
999 Цикл — for (Index k = 0; k < n; ++k)
1001   Если (col0(k) == Literal(0))
1002     Записывает в zhat(k) значение Literal(0)
1003   Иначе
1006     Объявляет — RealScalar dk = diag(k);
1007     Объявляет — RealScalar prod = (singVals(lastIdx) + dk) * (mus(lastIdx) + (shifts(lastIdx) - dk));
1008     Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1009       Если (prod<0)
1010         Операция — std::cout << "k = " << k << " ;  z(k)=" << col0(k) << ", diag(k)=" << dk << "\n"
1011         Операция — std::cout << "prod = " << "(" << singVals(lastIdx) << " + " << dk << ") * (" << mus(lastIdx) << " + (" << shifts(lastIdx) << " - " << dk << "))" << "\n"
1012         Операция — std::cout << "     = " << singVals(lastIdx) + dk << " * " << mus(lastIdx) + (shifts(lastIdx) - dk) << "\n"
1014       Вызывает assert(prod>=0)
1017     Цикл — for(Index l = 0; l<m; ++l)
1019       Объявляет — Index i = perm(l);
1020       Если (i!=k)
1022         Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1023           Если (i>=k && (l==0 || l-1>=m))
1025             Операция — std::cout << "Error in perturbCol0\n"
1026             Операция — std::cout << "  " << k << "/" << n << " " << l << "/" << m << " " << i << "/" << n << " ; " << col0(k) << " " << diag(k) << " " << "\n"
1027             Операция — std::cout << "  " <<diag(i) << "\n"
1028             Объявляет — Index j = (i<k /*|| l==0*/) ? i : perm(l-1);
1029             Операция — std::cout << "  " << "j=" << j << "\n"
1032         Объявляет — Index j = i<k ? i : perm(l-1);
1033         Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1034           Если (!(dk!=Literal(0) || diag(i)!=Literal(0)))
1036             Операция — std::cout << "k=" << k << ", i=" << i << ", l=" << l << ", perm.size()=" << perm.size() << "\n"
1038           Вызывает assert(dk!=Literal(0) || diag(i)!=Literal(0))
1040         Обновляет prod операцией *= с ((singVals(j)+dk) / ((diag(i)+dk))) * ((mus(j)+(shifts(j)-dk)) / ((diag(i)-dk)))
1041         Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1042           Вызывает assert(prod>=0)
1044         Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1045           Если (i!=k && numext::abs(((singVals(j)+dk)*(mus(j)+(shifts(j)-dk)))/((diag(i)+dk)*(diag(i)-dk)) - 1) > 0.9 )
1046             Операция — std::cout << "     " << ((singVals(j)+dk)*(mus(j)+(shifts(j)-dk)))/((diag(i)+dk)*(diag(i)-dk)) << " == (" << (singVals(j)+dk) << " * " << (mus(j)+(shifts(j)-dk)) << ") / (" << (diag(i)+dk) << " * " << (diag(i)-dk) << ")\n"
1051     Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1052       Операция — std::cout << "zhat(" << k << ") =  sqrt( " << prod << ")  ;  " << (singVals(lastIdx) + dk) << " * " << mus(lastIdx) + shifts(lastIdx) << " - " << dk << "\n"
1054     Объявляет — RealScalar tmp = sqrt(prod);
1055     Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1056       Вызывает assert((numext::isfinite)(tmp))
1058     Записывает в zhat(k) значение col0(k) > Literal(0) ? RealScalar(tmp) : RealScalar(-tmp)
```

<a id="sym-1797446"></a>

## Eigen::BDCSVD::computeSingVecs

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 1065 · function

```
void Eigen::BDCSVD::computeSingVecs(const ArrayRef & zhat,const ArrayRef & diag,const IndicesRef & perm,const VectorType & singVals,const ArrayRef & shifts,const ArrayRef & mus,MatrixXr & U,MatrixXr & V)
```

AST · строки 1065–1104

```
1069 Объявляет — Index n = zhat.size();
1070 Объявляет — Index m = perm.size();
1072 Цикл — for (Index k = 0; k < n; ++k)
1074   Если (zhat(k) == Literal(0))
1076     Записывает в U.col(k) значение VectorType::Unit(n+1, k)
1077     Если (m_compV)
1077       Записывает в V.col(k) значение VectorType::Unit(n, k)
1079   Иначе
1081     Вызывает U.col(k).setZero()
1082     Цикл — for(Index l=0;l<m;++l)
1084       Объявляет — Index i = perm(l);
1085       Записывает в U(i,k) значение zhat(i)/(((diag(i) - shifts(k)) - mus(k)) )/( (diag(i) + singVals[k]))
1087     Записывает в U(n,k) значение Literal(0)
1088     Вызывает U.col(k).normalize()
1090     Если (m_compV)
1092       Вызывает V.col(k).setZero()
1093       Цикл — for(Index l=1;l<m;++l)
1095         Объявляет — Index i = perm(l);
1096         Записывает в V(i,k) значение diag(i) * zhat(i) / (((diag(i) - shifts(k)) - mus(k)) )/( (diag(i) + singVals[k]))
1098       Записывает в V(0,k) значение Literal(-1)
1099       Вызывает V.col(k).normalize()
1103 Записывает в U.col(n) значение VectorType::Unit(n+1, n)
```

<a id="sym-1797447"></a>

## Eigen::BDCSVD::deflation43

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 1111 · function

```
void Eigen::BDCSVD::deflation43(Eigen::Index firstCol,Eigen::Index shift,Eigen::Index i,Eigen::Index size)
```

AST · строки 1111–1132

```
1113 Объявляет — using std::abs;
1114 Объявляет — using std::sqrt;
1115 Объявляет — using std::pow;
1116 Объявляет — Index start = firstCol + shift;
1117 Объявляет — RealScalar c = m_computed(start, start);
1118 Объявляет — RealScalar s = m_computed(start+i, start);
1119 Объявляет — RealScalar r = numext::hypot(c,s);
1120 Если (r == Literal(0))
1122   Записывает в m_computed(start+i, start+i) значение Literal(0)
1123   Завершает вызов без значения
1125 Записывает в m_computed(start,start) значение r
1126 Записывает в m_computed(start+i, start) значение Literal(0)
1127 Записывает в m_computed(start+i, start+i) значение Literal(0)
1129 Объявляет — JacobiRotation<RealScalar> J(c/r,-s/r);
1130 Если (m_compU)
1130   Вызывает m_naiveU.middleRows(firstCol, size+1).applyOnTheRight(firstCol, firstCol+i, J)
1131 Иначе
1131   Вызывает m_naiveU.applyOnTheRight(firstCol, firstCol+i, J)
```

<a id="sym-1797448"></a>

## Eigen::BDCSVD::deflation44

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 1140 · function

```
void Eigen::BDCSVD::deflation44(Eigen::Index firstColu,Eigen::Index firstColm,Eigen::Index firstRowW,Eigen::Index firstColW,Eigen::Index i,Eigen::Index j,Eigen::Index size)
```

AST · строки 1140–1175

```
1142 Объявляет — using std::abs;
1143 Объявляет — using std::sqrt;
1144 Объявляет — using std::conj;
1145 Объявляет — using std::pow;
1146 Объявляет — RealScalar c = m_computed(firstColm+i, firstColm);
1147 Объявляет — RealScalar s = m_computed(firstColm+j, firstColm);
1148 Объявляет — RealScalar r = sqrt(numext::abs2(c) + numext::abs2(s));
1149 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1150   Операция — std::cout << "deflation 4.4: " << i << "," << j << " -> " << c << " " << s << " " << r << " ; " << m_computed(firstColm + i-1, firstColm) << " " << m_computed(firstColm + i, firstColm) << " " << m_computed(firstColm + i+1, firstColm) << " " << m_computed(firstColm + i+2, firstColm) << "\n"
1155   Операция — std::cout << m_computed(firstColm + i-1, firstColm + i-1) << " " << m_computed(firstColm + i, firstColm+i) << " " << m_computed(firstColm + i+1, firstColm+i+1) << " " << m_computed(firstColm + i+2, firstColm+i+2) << "\n"
1160 Если (r==Literal(0))
1162   Записывает в m_computed(firstColm + i, firstColm + i) значение m_computed(firstColm + j, firstColm + j)
1163   Завершает вызов без значения
1165 Обновляет c операцией /= с r
1166 Обновляет s операцией /= с r
1167 Записывает в m_computed(firstColm + i, firstColm) значение r
1168 Записывает в m_computed(firstColm + j, firstColm + j) значение m_computed(firstColm + i, firstColm + i)
1169 Записывает в m_computed(firstColm + j, firstColm) значение Literal(0)
1171 Объявляет — JacobiRotation<RealScalar> J(c,-s);
1172 Если (m_compU)
1172   Вызывает m_naiveU.middleRows(firstColu, size+1).applyOnTheRight(firstColu + i, firstColu + j, J)
1173 Иначе
1173   Вызывает m_naiveU.applyOnTheRight(firstColu+i, firstColu+j, J)
1174 Если (m_compV)
1174   Вызывает m_naiveV.middleRows(firstRowW, size).applyOnTheRight(firstColW + i, firstColW + j, J)
```

<a id="sym-1797449"></a>

## Eigen::BDCSVD::deflation

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 1180 · function

```
void Eigen::BDCSVD::deflation(Eigen::Index firstCol,Eigen::Index lastCol,Eigen::Index k,Eigen::Index firstRowW,Eigen::Index firstColW,Eigen::Index shift)
```

AST · строки 1180–1349

```
1182 Объявляет — using std::sqrt;
1183 Объявляет — using std::abs;
1184 Объявляет — const Index length = lastCol + 1 - firstCol;
1186 Объявляет — Block<MatrixXr,Dynamic,1> col0(m_computed, firstCol+shift, firstCol+shift, length, 1);
1187 Объявляет — Diagonal<MatrixXr> fulldiag(m_computed);
1188 Объявляет — VectorBlock<Diagonal<MatrixXr>,Dynamic> diag(fulldiag, firstCol+shift, length);
1190 Объявляет — const RealScalar considerZero = (std::numeric_limits<RealScalar>::min)();
1191 Объявляет — RealScalar maxDiag = diag.tail((std::max)(Index(1),length-1)).cwiseAbs().maxCoeff();
1192 Объявляет — RealScalar epsilon_strict = numext::maxi<RealScalar>(considerZero,NumTraits<RealScalar>::epsilon() * maxDiag);
1193 Объявляет — RealScalar epsilon_coarse = Literal(8) * NumTraits<RealScalar>::epsilon() * numext::maxi<RealScalar>(col0.cwiseAbs().maxCoeff(), maxDiag);
1195 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1196   Вызывает assert(m_naiveU.allFinite())
1197   Вызывает assert(m_naiveV.allFinite())
1198   Вызывает assert(m_computed.allFinite())
1201 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1202   Операция — std::cout << "\ndeflate:" << diag.head(k+1).transpose() << "  |  " << diag.segment(k+1,length-k-1).transpose() << "\n"
1206 Если (diag(0) < epsilon_coarse)
1208   Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1209     Операция — std::cout << "deflation 4.1, because " << diag(0) << " < " << epsilon_coarse << "\n"
1211   Записывает в diag(0) значение epsilon_coarse
1215 Цикл — for (Index i=1;i<length;++i)
1216   Если (abs(col0(i)) < epsilon_strict)
1218     Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1219       Операция — std::cout << "deflation 4.2, set z(" << i << ") to zero because " << abs(col0(i)) << " < " << epsilon_strict << "  (diag(" << i << ")=" << diag(i) << ")\n"
1221     Записывает в col0(i) значение Literal(0)
1225 Цикл — for (Index i=1;i<length; i++)
1226   Если (diag(i) < epsilon_coarse)
1228     Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1229       Операция — std::cout << "deflation 4.3, cancel z(" << i << ")=" << col0(i) << " because diag(" << i << ")=" << diag(i) << " < " << epsilon_coarse << "\n"
1231     Вызывает deflation43(firstCol, shift, i, length)
1234 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1235   Вызывает assert(m_naiveU.allFinite())
1236   Вызывает assert(m_naiveV.allFinite())
1237   Вызывает assert(m_computed.allFinite())
1239 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1240   Операция — std::cout << "to be sorted: " << diag.transpose() << "\n\n"
1241   Операция — std::cout << "            : " << col0.transpose() << "\n\n"
1246 Объявляет — bool total_deflation = (col0.tail(length-1).array()<considerZero).all();
1250 Объявляет — Index *permutation = m_workspaceI.data();
1252 Записывает в permutation[0] значение 0
1253 Объявляет — Index p = 1;
1256 Цикл — for(Index i=1; i<length; ++i)
1257   Если (abs(diag(i))<considerZero)
1258     Записывает в permutation[p++] значение i
1260 Объявляет — Index i=1, j=k+1;
1261 Цикл — for( ; p < length; ++p)
1263   Если (i > k)
1263     Записывает в permutation[p] значение j++
1264   Иначе
1264     Если (j >= length)
1264       Записывает в permutation[p] значение i++
1265     Иначе
1265       Если (diag(i) < diag(j))
1265         Записывает в permutation[p] значение j++
1266       Иначе
1266         Записывает в permutation[p] значение i++
1271 Если (total_deflation)
1273   Цикл — for(Index i=1; i<length; ++i)
1275     Объявляет — Index pi = permutation[i];
1276     Если (abs(diag(pi))<considerZero || diag(0)<diag(pi))
1277       Записывает в permutation[i-1] значение permutation[i]
1278     Иначе
1280       Записывает в permutation[i-1] значение 0
1281       Выходит из ближайшего цикла или switch — break;
1287 Объявляет — Index *realInd = m_workspaceI.data()+length;
1288 Объявляет — Index *realCol = m_workspaceI.data()+2*length;
1290 Цикл — for(int pos = 0; pos< length; pos++)
1292   Записывает в realCol[pos] значение pos
1293   Записывает в realInd[pos] значение pos
1296 Цикл — for(Index i = total_deflation?0:1; i < length; i++)
1298   Объявляет — const Index pi = permutation[length - (total_deflation ? i+1 : i)];
1299   Объявляет — const Index J = realCol[pi];
1301   Объявляет — using std::swap;
1303   Вызывает swap(diag(i), diag(J))
1304   Если (i!=0 && J!=0)
1304     Вызывает swap(col0(i), col0(J))
1307   Если (m_compU)
1307     Вызывает m_naiveU.col(firstCol+i).segment(firstCol, length + 1).swap(m_naiveU.col(firstCol+J).segment(firstCol, length + 1))
1308   Иначе
1308     Вызывает m_naiveU.col(firstCol+i).segment(0, 2) .swap(m_naiveU.col(firstCol+J).segment(0, 2))
1309   Если (m_compV)
1309     Вызывает m_naiveV.col(firstColW + i).segment(firstRowW, length).swap(m_naiveV.col(firstColW + J).segment(firstRowW, length))
1312   Объявляет — const Index realI = realInd[i];
1313   Записывает в realCol[realI] значение J
1314   Записывает в realCol[pi] значение i
1315   Записывает в realInd[J] значение realI
1316   Записывает в realInd[i] значение pi
1319 Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1320   Операция — std::cout << "sorted: " << diag.transpose().format(bdcsvdfmt) << "\n"
1321   Операция — std::cout << "      : " << col0.transpose() << "\n\n"
1326 Объявляет — Index i = length-1;
1327 Цикл с условием — while(i>0 && (abs(diag(i))<considerZero || abs(col0(i))<considerZero))
1327   Операция — --i
1328 Цикл — for(; i>1;--i)
1329   Если ( (diag(i) - diag(i-1)) < NumTraits<RealScalar>::epsilon()*maxDiag )
1331     Ветка препроцессора — #ifdef EIGEN_BDCSVD_DEBUG_VERBOSE
1332       Операция — std::cout << "deflation 4.4 with i = " << i << " because " << diag(i) << " - " << diag(i-1) << " == " << (diag(i) - diag(i-1)) << " < " << NumTraits<RealScalar>::epsilon()*/*diag(i)*/maxDiag << "\n"
1334     Вызывает eigen_internal_assert(abs(diag(i) - diag(i-1))<epsilon_coarse && " diagonal entries are not properly sorted")
1335     Вызывает deflation44(firstCol, firstCol + shift, firstRowW, firstColW, i-1, i, length)
1339 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1340   Цикл — for(Index j=2;j<length;++j)
1341     Вызывает assert(diag(j-1)<=diag(j) || abs(diag(j))<considerZero)
1344 Ветка препроцессора — #ifdef EIGEN_BDCSVD_SANITY_CHECKS
1345   Вызывает assert(m_naiveU.allFinite())
1346   Вызывает assert(m_naiveV.allFinite())
1347   Вызывает assert(m_computed.allFinite())
```

<a id="sym-1797450"></a>

## Eigen::MatrixBase::bdcSvd

Source/ThirdParty/Eigen/Eigen/src/SVD/BDCSVD.h, строка 1359 · function

```
BDCSVD<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::bdcSvd(unsigned int computationOptions) const
```

AST · строки 1359–1362

```
1361 Возвращает BDCSVD<PlainObject>(*this, computationOptions)
```

<a id="sym-1797451"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 55 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,QRPreconditioner> &)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1797452"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 56 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,QRPreconditioner> &,const MatrixType &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-1797453"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 76 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,FullPivHouseholderQRPreconditioner> & svd)
```

AST · строки 76–84

```
78 Если (svd.rows() != m_qr.rows() || svd.cols() != m_qr.cols())
80   Вызывает m_qr.~QRType()
81   Операция — ::new (&m_qr) QRType(svd.rows(), svd.cols())
83 Если (svd.m_computeFullU)
83   Вызывает m_workspace.resize(svd.rows())
```

<a id="sym-1797454"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 86 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,FullPivHouseholderQRPreconditioner> & svd,const MatrixType & matrix)
```

AST · строки 86–97

```
88 Если (matrix.rows() > matrix.cols())
90   Вызывает m_qr.compute(matrix)
91   Записывает в svd.m_workMatrix значение m_qr.matrixQR().block(0,0,matrix.cols(),matrix.cols()).template triangularView<Upper>()
92   Если (svd.m_computeFullU)
92     Вызывает m_qr.matrixQ().evalTo(svd.m_matrixU, m_workspace)
93   Если (svd.computeV())
93     Записывает в svd.m_matrixV значение m_qr.colsPermutation()
94   Возвращает true
96 Возвращает false
```

<a id="sym-1797455"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 122 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,FullPivHouseholderQRPreconditioner> & svd)
```

AST · строки 122–131

```
124 Если (svd.cols() != m_qr.rows() || svd.rows() != m_qr.cols())
126   Вызывает m_qr.~QRType()
127   Операция — ::new (&m_qr) QRType(svd.cols(), svd.rows())
129 Вызывает m_adjoint.resize(svd.cols(), svd.rows())
130 Если (svd.m_computeFullV)
130   Вызывает m_workspace.resize(svd.cols())
```

<a id="sym-1797456"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 133 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,FullPivHouseholderQRPreconditioner> & svd,const MatrixType & matrix)
```

AST · строки 133–145

```
135 Если (matrix.cols() > matrix.rows())
137   Записывает в m_adjoint значение matrix.adjoint()
138   Вызывает m_qr.compute(m_adjoint)
139   Записывает в svd.m_workMatrix значение m_qr.matrixQR().block(0,0,matrix.rows(),matrix.rows()).template triangularView<Upper>().adjoint()
140   Если (svd.m_computeFullV)
140     Вызывает m_qr.matrixQ().evalTo(svd.m_matrixV, m_workspace)
141   Если (svd.computeU())
141     Записывает в svd.m_matrixU значение m_qr.colsPermutation()
142   Возвращает true
144 Иначе
144   Возвращает false
```

<a id="sym-1797457"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 159 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,ColPivHouseholderQRPreconditioner> & svd)
```

AST · строки 159–168

```
161 Если (svd.rows() != m_qr.rows() || svd.cols() != m_qr.cols())
163   Вызывает m_qr.~QRType()
164   Операция — ::new (&m_qr) QRType(svd.rows(), svd.cols())
166 Если (svd.m_computeFullU)
166   Вызывает m_workspace.resize(svd.rows())
167 Иначе
167   Если (svd.m_computeThinU)
167     Вызывает m_workspace.resize(svd.cols())
```

<a id="sym-1797458"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 170 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,ColPivHouseholderQRPreconditioner> & svd,const MatrixType & matrix)
```

AST · строки 170–186

```
172 Если (matrix.rows() > matrix.cols())
174   Вызывает m_qr.compute(matrix)
175   Записывает в svd.m_workMatrix значение m_qr.matrixQR().block(0,0,matrix.cols(),matrix.cols()).template triangularView<Upper>()
176   Если (svd.m_computeFullU)
176     Вызывает m_qr.householderQ().evalTo(svd.m_matrixU, m_workspace)
177   Иначе
177     Если (svd.m_computeThinU)
179       Вызывает svd.m_matrixU.setIdentity(matrix.rows(), matrix.cols())
180       Вызывает m_qr.householderQ().applyThisOnTheLeft(svd.m_matrixU, m_workspace)
182   Если (svd.computeV())
182     Записывает в svd.m_matrixV значение m_qr.colsPermutation()
183   Возвращает true
185 Возвращает false
```

<a id="sym-1797459"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 212 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,ColPivHouseholderQRPreconditioner> & svd)
```

AST · строки 212–222

```
214 Если (svd.cols() != m_qr.rows() || svd.rows() != m_qr.cols())
216   Вызывает m_qr.~QRType()
217   Операция — ::new (&m_qr) QRType(svd.cols(), svd.rows())
219 Если (svd.m_computeFullV)
219   Вызывает m_workspace.resize(svd.cols())
220 Иначе
220   Если (svd.m_computeThinV)
220     Вызывает m_workspace.resize(svd.rows())
221 Вызывает m_adjoint.resize(svd.cols(), svd.rows())
```

<a id="sym-1797460"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 224 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,ColPivHouseholderQRPreconditioner> & svd,const MatrixType & matrix)
```

AST · строки 224–242

```
226 Если (matrix.cols() > matrix.rows())
228   Записывает в m_adjoint значение matrix.adjoint()
229   Вызывает m_qr.compute(m_adjoint)
231   Записывает в svd.m_workMatrix значение m_qr.matrixQR().block(0,0,matrix.rows(),matrix.rows()).template triangularView<Upper>().adjoint()
232   Если (svd.m_computeFullV)
232     Вызывает m_qr.householderQ().evalTo(svd.m_matrixV, m_workspace)
233   Иначе
233     Если (svd.m_computeThinV)
235       Вызывает svd.m_matrixV.setIdentity(matrix.cols(), matrix.rows())
236       Вызывает m_qr.householderQ().applyThisOnTheLeft(svd.m_matrixV, m_workspace)
238   Если (svd.computeU())
238     Записывает в svd.m_matrixU значение m_qr.colsPermutation()
239   Возвращает true
241 Иначе
241   Возвращает false
```

<a id="sym-1797461"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 257 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,HouseholderQRPreconditioner> & svd)
```

AST · строки 257–266

```
259 Если (svd.rows() != m_qr.rows() || svd.cols() != m_qr.cols())
261   Вызывает m_qr.~QRType()
262   Операция — ::new (&m_qr) QRType(svd.rows(), svd.cols())
264 Если (svd.m_computeFullU)
264   Вызывает m_workspace.resize(svd.rows())
265 Иначе
265   Если (svd.m_computeThinU)
265     Вызывает m_workspace.resize(svd.cols())
```

<a id="sym-1797462"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 268 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,HouseholderQRPreconditioner> & svd,const MatrixType & matrix)
```

AST · строки 268–284

```
270 Если (matrix.rows() > matrix.cols())
272   Вызывает m_qr.compute(matrix)
273   Записывает в svd.m_workMatrix значение m_qr.matrixQR().block(0,0,matrix.cols(),matrix.cols()).template triangularView<Upper>()
274   Если (svd.m_computeFullU)
274     Вызывает m_qr.householderQ().evalTo(svd.m_matrixU, m_workspace)
275   Иначе
275     Если (svd.m_computeThinU)
277       Вызывает svd.m_matrixU.setIdentity(matrix.rows(), matrix.cols())
278       Вызывает m_qr.householderQ().applyThisOnTheLeft(svd.m_matrixU, m_workspace)
280   Если (svd.computeV())
280     Вызывает svd.m_matrixV.setIdentity(matrix.cols(), matrix.cols())
281   Возвращает true
283 Возвращает false
```

<a id="sym-1797463"></a>

## Eigen::internal::qr_preconditioner_impl::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 309 · function

```
void Eigen::internal::qr_preconditioner_impl::allocate(const JacobiSVD<MatrixType,HouseholderQRPreconditioner> & svd)
```

AST · строки 309–319

```
311 Если (svd.cols() != m_qr.rows() || svd.rows() != m_qr.cols())
313   Вызывает m_qr.~QRType()
314   Операция — ::new (&m_qr) QRType(svd.cols(), svd.rows())
316 Если (svd.m_computeFullV)
316   Вызывает m_workspace.resize(svd.cols())
317 Иначе
317   Если (svd.m_computeThinV)
317     Вызывает m_workspace.resize(svd.rows())
318 Вызывает m_adjoint.resize(svd.cols(), svd.rows())
```

<a id="sym-1797464"></a>

## Eigen::internal::qr_preconditioner_impl::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 321 · function

```
bool Eigen::internal::qr_preconditioner_impl::run(JacobiSVD<MatrixType,HouseholderQRPreconditioner> & svd,const MatrixType & matrix)
```

AST · строки 321–339

```
323 Если (matrix.cols() > matrix.rows())
325   Записывает в m_adjoint значение matrix.adjoint()
326   Вызывает m_qr.compute(m_adjoint)
328   Записывает в svd.m_workMatrix значение m_qr.matrixQR().block(0,0,matrix.rows(),matrix.rows()).template triangularView<Upper>().adjoint()
329   Если (svd.m_computeFullV)
329     Вызывает m_qr.householderQ().evalTo(svd.m_matrixV, m_workspace)
330   Иначе
330     Если (svd.m_computeThinV)
332       Вызывает svd.m_matrixV.setIdentity(matrix.cols(), matrix.rows())
333       Вызывает m_qr.householderQ().applyThisOnTheLeft(svd.m_matrixV, m_workspace)
335   Если (svd.computeU())
335     Вызывает svd.m_matrixU.setIdentity(matrix.rows(), matrix.rows())
336   Возвращает true
338 Иначе
338   Возвращает false
```

<a id="sym-1797465"></a>

## Eigen::internal::svd_precondition_2x2_block_to_be_real::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 358 · function

```
bool Eigen::internal::svd_precondition_2x2_block_to_be_real::run(typename SVD::WorkMatrixType &,SVD &,Index,Index,RealScalar &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 358–358

```
358 Возвращает true
```

<a id="sym-1797466"></a>

## Eigen::internal::svd_precondition_2x2_block_to_be_real::run

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 367 · function

```
bool Eigen::internal::svd_precondition_2x2_block_to_be_real::run(typename SVD::WorkMatrixType & work_matrix,SVD & svd,Index p,Index q,RealScalar & maxDiagEntry)
```

AST · строки 367–423

```
369 Объявляет — using std::sqrt;
370 Объявляет — using std::abs;
371 Объявляет — Scalar z;
372 Объявляет — JacobiRotation<Scalar> rot;
373 Объявляет — RealScalar n = sqrt(numext::abs2(work_matrix.coeff(p,p)) + numext::abs2(work_matrix.coeff(q,p)));
375 Объявляет — const RealScalar considerAsZero = (std::numeric_limits<RealScalar>::min)();
376 Объявляет — const RealScalar precision = NumTraits<Scalar>::epsilon();
378 Если (n==0)
381   Записывает в work_matrix.coeffRef(p,p) значение work_matrix.coeffRef(q,p) = Scalar(0)
383   Если (abs(numext::imag(work_matrix.coeff(p,q)))>considerAsZero)
386     Записывает в z значение abs(work_matrix.coeff(p,q)) / work_matrix.coeff(p,q)
387     Обновляет work_matrix.row(p) операцией *= с z
388     Если (svd.computeU())
388       Обновляет svd.m_matrixU.col(p) операцией *= с conj(z)
390   Если (abs(numext::imag(work_matrix.coeff(q,q)))>considerAsZero)
392     Записывает в z значение abs(work_matrix.coeff(q,q)) / work_matrix.coeff(q,q)
393     Обновляет work_matrix.row(q) операцией *= с z
394     Если (svd.computeU())
394       Обновляет svd.m_matrixU.col(q) операцией *= с conj(z)
398 Иначе
400   Записывает в rot.c() значение conj(work_matrix.coeff(p,p)) / n
401   Записывает в rot.s() значение work_matrix.coeff(q,p) / n
402   Вызывает work_matrix.applyOnTheLeft(p,q,rot)
403   Если (svd.computeU())
403     Вызывает svd.m_matrixU.applyOnTheRight(p,q,rot.adjoint())
404   Если (abs(numext::imag(work_matrix.coeff(p,q)))>considerAsZero)
406     Записывает в z значение abs(work_matrix.coeff(p,q)) / work_matrix.coeff(p,q)
407     Обновляет work_matrix.col(q) операцией *= с z
408     Если (svd.computeV())
408       Обновляет svd.m_matrixV.col(q) операцией *= с z
410   Если (abs(numext::imag(work_matrix.coeff(q,q)))>considerAsZero)
412     Записывает в z значение abs(work_matrix.coeff(q,q)) / work_matrix.coeff(q,q)
413     Обновляет work_matrix.row(q) операцией *= с z
414     Если (svd.computeU())
414       Обновляет svd.m_matrixU.col(q) операцией *= с conj(z)
419 Записывает в maxDiagEntry значение numext::maxi<RealScalar>(maxDiagEntry,numext::maxi<RealScalar>(abs(work_matrix.coeff(p,p)), abs(work_matrix.coeff(q,q))))
421 Объявляет — RealScalar threshold = numext::maxi<RealScalar>(considerAsZero, precision * maxDiagEntry);
422 Возвращает abs(work_matrix.coeff(p,q))>threshold || abs(work_matrix.coeff(q,p)) > threshold
```

<a id="sym-1797467"></a>

## Eigen::JacobiSVD::JacobiSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 522 · function

```
Eigen::JacobiSVD::JacobiSVD()
```

AST · строки 522–523

```
523 Пустое тело функции.
```

<a id="sym-1797468"></a>

## Eigen::JacobiSVD::JacobiSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 532 · function

```
Eigen::JacobiSVD::JacobiSVD(Index rows,Index cols,unsigned int computationOptions=0)
```

Передаёт управление allocate с аргументами rows, cols, computationOptions. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает allocate(rows, cols, computationOptions)
```

<a id="sym-1797469"></a>

## Eigen::JacobiSVD::JacobiSVD

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 547 · function

```
Eigen::JacobiSVD::JacobiSVD(const MatrixType & matrix,unsigned int computationOptions=0)
```

Передаёт управление compute с аргументами matrix, computationOptions. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает compute(matrix, computationOptions)
```

<a id="sym-1797470"></a>

## Eigen::JacobiSVD::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 562 · prototype

```
JacobiSVD & Eigen::JacobiSVD::compute(const MatrixType & matrix,unsigned int computationOptions)
```

Комментарий исходника

```
\brief Method performing the decomposition of given matrix using custom options.

\param matrix the matrix to decompose
\param computationOptions optional parameter allowing to specify if you want full or thin U or V unitaries to be computed.
                          By default, none is computed. This is a bit-field, the possible bits are #ComputeFullU, #ComputeThinU,
                          #ComputeFullV, #ComputeThinV.

Thin unitaries are only available if your matrix type has a Dynamic number of columns (for example MatrixXf). They also are not
available with the (non-default) FullPivHouseholderQR preconditioner.
```

<a id="sym-1797471"></a>

## Eigen::JacobiSVD::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 570 · function

```
JacobiSVD & Eigen::JacobiSVD::compute(const MatrixType & matrix)
```

Возвращает результат compute с аргументами matrix, m_computationOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 570–573

```
572 Возвращает compute(matrix, m_computationOptions)
```

<a id="sym-1797472"></a>

## Eigen::JacobiSVD::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 582 · prototype

```
void Eigen::JacobiSVD::allocate(Index rows,Index cols,unsigned int computationOptions)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 534](symbols-1798.md#sym-1797468) · [строка 669](symbols-1798.md#sym-1797474)

<a id="sym-1797473"></a>

## Eigen::JacobiSVD::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 615 · function

```
void Eigen::JacobiSVD::allocate(Eigen::Index rows,Eigen::Index cols,unsigned int computationOptions)
```

AST · строки 615–662

```
617 Вызывает eigen_assert(rows >= 0 && cols >= 0)
619 Если (m_isAllocated && rows == m_rows && cols == m_cols && computationOptions == m_computationOptions)
624   Завершает вызов без значения
627 Записывает в m_rows значение rows
628 Записывает в m_cols значение cols
629 Записывает в m_info значение Success
630 Записывает в m_isInitialized значение false
631 Записывает в m_isAllocated значение true
632 Записывает в m_computationOptions значение computationOptions
633 Записывает в m_computeFullU значение (computationOptions & ComputeFullU) != 0
634 Записывает в m_computeThinU значение (computationOptions & ComputeThinU) != 0
635 Записывает в m_computeFullV значение (computationOptions & ComputeFullV) != 0
636 Записывает в m_computeThinV значение (computationOptions & ComputeThinV) != 0
637 Вызывает eigen_assert(!(m_computeFullU && m_computeThinU) && "JacobiSVD: you can't ask for both full and thin U")
638 Вызывает eigen_assert(!(m_computeFullV && m_computeThinV) && "JacobiSVD: you can't ask for both full and thin V")
639 Вызывает eigen_assert(EIGEN_IMPLIES(m_computeThinU || m_computeThinV, MatrixType::ColsAtCompileTime==Dynamic) && "JacobiSVD: thin U and V are only available when your matrix has a dynamic number of columns.")
641 Если (QRPreconditioner == FullPivHouseholderQRPreconditioner)
643   Вызывает eigen_assert(!(m_computeThinU || m_computeThinV) && "JacobiSVD: can't compute thin U or thin V with the FullPivHouseholderQR preconditioner. " "Use the ColPivHouseholderQR preconditioner instead.")
647 Записывает в m_diagSize значение (std::min)(m_rows, m_cols)
648 Вызывает m_singularValues.resize(m_diagSize)
649 Если (RowsAtCompileTime==Dynamic)
650   Вызывает m_matrixU.resize(m_rows, m_computeFullU ? m_rows : m_computeThinU ? m_diagSize : 0)
653 Если (ColsAtCompileTime==Dynamic)
654   Вызывает m_matrixV.resize(m_cols, m_computeFullV ? m_cols : m_computeThinV ? m_diagSize : 0)
657 Вызывает m_workMatrix.resize(m_diagSize, m_diagSize)
659 Если (m_cols>m_rows)
659   Вызывает m_qr_precond_morecols.allocate(*this)
660 Если (m_rows>m_cols)
660   Вызывает m_qr_precond_morerows.allocate(*this)
661 Если (m_rows!=m_cols)
661   Вызывает m_scaledMatrix.resize(rows,cols)
```

<a id="sym-1797474"></a>

## Eigen::JacobiSVD::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 666 · function

```
JacobiSVD<MatrixType,QRPreconditioner> & Eigen::JacobiSVD::compute(const MatrixType & matrix,unsigned int computationOptions)
```

AST · строки 666–794

```
668 Объявляет — using std::abs;
669 Вызывает allocate(matrix.rows(), matrix.cols(), computationOptions)
673 Объявляет — const RealScalar precision = RealScalar(2) * NumTraits<Scalar>::epsilon();
676 Объявляет — const RealScalar considerAsZero = (std::numeric_limits<RealScalar>::min)();
679 Объявляет — RealScalar scale = matrix.cwiseAbs().template maxCoeff<PropagateNaN>();
680 Если (!(numext::isfinite)(scale))
681   Записывает в m_isInitialized значение true
682   Записывает в m_info значение InvalidInput
683   Возвращает *this
685 Если (scale==RealScalar(0))
685   Записывает в scale значение RealScalar(1)
689 Если (m_rows!=m_cols)
691   Записывает в m_scaledMatrix значение matrix / scale
692   Вызывает m_qr_precond_morecols.run(*this, m_scaledMatrix)
693   Вызывает m_qr_precond_morerows.run(*this, m_scaledMatrix)
695 Иначе
697   Записывает в m_workMatrix значение matrix.block(0,0,m_diagSize,m_diagSize) / scale
698   Если (m_computeFullU)
698     Вызывает m_matrixU.setIdentity(m_rows,m_rows)
699   Если (m_computeThinU)
699     Вызывает m_matrixU.setIdentity(m_rows,m_diagSize)
700   Если (m_computeFullV)
700     Вызывает m_matrixV.setIdentity(m_cols,m_cols)
701   Если (m_computeThinV)
701     Вызывает m_matrixV.setIdentity(m_cols, m_diagSize)
705 Объявляет — RealScalar maxDiagEntry = m_workMatrix.cwiseAbs().diagonal().maxCoeff();
707 Объявляет — bool finished = false;
708 Цикл с условием — while(!finished)
710   Записывает в finished значение true
714   Цикл — for(Index p = 1; p < m_diagSize; ++p)
716     Цикл — for(Index q = 0; q < p; ++q)
721       Объявляет — RealScalar threshold = numext::maxi<RealScalar>(considerAsZero, precision * maxDiagEntry);
722       Если (abs(m_workMatrix.coeff(p,q))>threshold || abs(m_workMatrix.coeff(q,p)) > threshold)
724         Записывает в finished значение false
727         Если (internal::svd_precondition_2x2_block_to_be_real<MatrixType, QRPreconditioner>::run(m_workMatrix, *this, p, q, maxDiagEntry))
729           Объявляет — JacobiRotation<RealScalar> j_left, j_right;
730           Вызывает internal::real_2x2_jacobi_svd(m_workMatrix, p, q, &j_left, &j_right)
733           Вызывает m_workMatrix.applyOnTheLeft(p,q,j_left)
734           Если (computeU())
734             Вызывает m_matrixU.applyOnTheRight(p,q,j_left.transpose())
736           Вызывает m_workMatrix.applyOnTheRight(p,q,j_right)
737           Если (computeV())
737             Вызывает m_matrixV.applyOnTheRight(p,q,j_right)
740           Записывает в maxDiagEntry значение numext::maxi<RealScalar>(maxDiagEntry,numext::maxi<RealScalar>(abs(m_workMatrix.coeff(p,p)), abs(m_workMatrix.coeff(q,q))))
749 Цикл — for(Index i = 0; i < m_diagSize; ++i)
754   Если (NumTraits<Scalar>::IsComplex && abs(numext::imag(m_workMatrix.coeff(i,i)))>considerAsZero)
756     Объявляет — RealScalar a = abs(m_workMatrix.coeff(i,i));
757     Записывает в m_singularValues.coeffRef(i) значение abs(a)
758     Если (computeU())
758       Обновляет m_matrixU.col(i) операцией *= с m_workMatrix.coeff(i,i)/a
760   Иначе
763     Объявляет — RealScalar a = numext::real(m_workMatrix.coeff(i,i));
764     Записывает в m_singularValues.coeffRef(i) значение abs(a)
765     Если (computeU() && (a<RealScalar(0)))
765       Записывает в m_matrixU.col(i) значение -m_matrixU.col(i)
769 Обновляет m_singularValues операцией *= с scale
773 Записывает в m_nonzeroSingularValues значение m_diagSize
774 Цикл — for(Index i = 0; i < m_diagSize; i++)
776   Объявляет — Index pos;
777   Объявляет — RealScalar maxRemainingSingularValue = m_singularValues.tail(m_diagSize-i).maxCoeff(&pos);
778   Если (maxRemainingSingularValue == RealScalar(0))
780     Записывает в m_nonzeroSingularValues значение i
781     Выходит из ближайшего цикла или switch — break;
783   Если (pos)
785     Обновляет pos операцией += с i
786     Вызывает std::swap(m_singularValues.coeffRef(i), m_singularValues.coeffRef(pos))
787     Если (computeU())
787       Вызывает m_matrixU.col(pos).swap(m_matrixU.col(i))
788     Если (computeV())
788       Вызывает m_matrixV.col(pos).swap(m_matrixV.col(i))
792 Записывает в m_isInitialized значение true
793 Возвращает *this
```

<a id="sym-1797475"></a>

## Eigen::MatrixBase::jacobiSvd

Source/ThirdParty/Eigen/Eigen/src/SVD/JacobiSVD.h, строка 805 · function

```
JacobiSVD<typename MatrixBase<Derived>::PlainObject> Eigen::MatrixBase::jacobiSvd(unsigned int computationOptions) const
```

AST · строки 805–808

```
807 Возвращает JacobiSVD<PlainObject>(*this, computationOptions)
```

<a id="sym-1797476"></a>

## Eigen::SVDBase::derived

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 89 · function

```
Derived & Eigen::SVDBase::derived()
```

Границы Ctags · строки 89–89

```
89 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1797477"></a>

## Eigen::SVDBase::derived

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 90 · function

```
const Derived & Eigen::SVDBase::derived() const
```

Границы Ctags · строки 90–90

```
90 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1797478"></a>

## Eigen::SVDBase::matrixU

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 101 · function

```
const MatrixUType & Eigen::SVDBase::matrixU() const
```

Границы Ctags · строки 101–106

```
103 Вызывает _check_compute_assertions()
104 Вызывает eigen_assert(computeU() && "This SVD decomposition didn't compute U. Did you ask for it?")
105 Возвращает m_matrixU
```

<a id="sym-1797479"></a>

## Eigen::SVDBase::matrixV

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 117 · function

```
const MatrixVType & Eigen::SVDBase::matrixV() const
```

Границы Ctags · строки 117–122

```
119 Вызывает _check_compute_assertions()
120 Вызывает eigen_assert(computeV() && "This SVD decomposition didn't compute V. Did you ask for it?")
121 Возвращает m_matrixV
```

<a id="sym-1797480"></a>

## Eigen::SVDBase::singularValues

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 129 · function

```
const SingularValuesType & Eigen::SVDBase::singularValues() const
```

Границы Ctags · строки 129–133

```
131 Вызывает _check_compute_assertions()
132 Возвращает m_singularValues
```

<a id="sym-1797481"></a>

## Eigen::SVDBase::nonzeroSingularValues

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 136 · function

```
Index Eigen::SVDBase::nonzeroSingularValues() const
```

AST · строки 136–140

```
138 Вызывает _check_compute_assertions()
139 Возвращает m_nonzeroSingularValues
```

<a id="sym-1797482"></a>

## Eigen::SVDBase::rank

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 148 · function

```
Index Eigen::SVDBase::rank() const
```

AST · строки 148–157

```
150 Объявляет — using std::abs;
151 Вызывает _check_compute_assertions()
152 Если (m_singularValues.size()==0)
152   Возвращает 0
153 Объявляет — RealScalar premultiplied_threshold = numext::maxi<RealScalar>(m_singularValues.coeff(0) * threshold(), (std::numeric_limits<RealScalar>::min)());
154 Объявляет — Index i = m_nonzeroSingularValues-1;
155 Цикл с условием — while(i>=0 && m_singularValues.coeff(i) < premultiplied_threshold)
155   Операция — --i
156 Возвращает i+1
```

<a id="sym-1797483"></a>

## Eigen::SVDBase::setThreshold

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 173 · function

```
Derived & Eigen::SVDBase::setThreshold(const RealScalar & threshold)
```

Границы Ctags · строки 173–178

```
175 Записывает в m_usePrescribedThreshold значение true
176 Записывает в m_prescribedThreshold значение threshold
177 Возвращает derived()
```

<a id="sym-1797484"></a>

## Eigen::SVDBase::setThreshold

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 188 · function

```
Derived & Eigen::SVDBase::setThreshold(Default_t)
```

Границы Ctags · строки 188–192

```
190 Записывает в m_usePrescribedThreshold значение false
191 Возвращает derived()
```

<a id="sym-1797485"></a>

## Eigen::SVDBase::threshold

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 198 · function

```
RealScalar Eigen::SVDBase::threshold() const
```

AST · строки 198–205

```
200 Вызывает eigen_assert(m_isInitialized || m_usePrescribedThreshold)
202 Объявляет — Index diagSize = (std::max<Index>)(1,m_diagSize);
203 Возвращает m_usePrescribedThreshold ? m_prescribedThreshold : RealScalar(diagSize)*NumTraits<Scalar>::epsilon()
```

<a id="sym-1797486"></a>

## Eigen::SVDBase::computeU

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 208 · function

```
bool Eigen::SVDBase::computeU() const
```

AST · строки 208–208

```
208 Возвращает m_computeFullU || m_computeThinU
```

<a id="sym-1797487"></a>

## Eigen::SVDBase::computeV

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 210 · function

```
bool Eigen::SVDBase::computeV() const
```

AST · строки 210–210

```
210 Возвращает m_computeFullV || m_computeThinV
```

<a id="sym-1797488"></a>

## Eigen::SVDBase::rows

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 212 · function

```
Index Eigen::SVDBase::rows() const
```

AST · строки 212–212

```
212 Возвращает m_rows
```

<a id="sym-1797489"></a>

## Eigen::SVDBase::cols

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 213 · function

```
Index Eigen::SVDBase::cols() const
```

AST · строки 213–213

```
213 Возвращает m_cols
```

<a id="sym-1797490"></a>

## Eigen::SVDBase::solve

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 227 · prototype

```
const Solve<Derived,Rhs> Eigen::SVDBase::solve(const MatrixBase<Rhs> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1797491"></a>

## Eigen::SVDBase::info

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 236 · function

```
EIGEN_DEVICE_FUNC ComputationInfo Eigen::SVDBase::info() const
```

AST · строки 236–240

```
238 Вызывает eigen_assert(m_isInitialized && "SVD is not initialized.")
239 Возвращает m_info
```

<a id="sym-1797492"></a>

## Eigen::SVDBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 244 · prototype

```
void Eigen::SVDBase::_solve_impl(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797499)

<a id="sym-1797493"></a>

## Eigen::SVDBase::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 247 · prototype

```
void Eigen::SVDBase::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797500)

<a id="sym-1797494"></a>

## Eigen::SVDBase::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 252 · function

```
void Eigen::SVDBase::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1797495"></a>

## Eigen::SVDBase::_check_compute_assertions

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 257 · function

```
void Eigen::SVDBase::_check_compute_assertions() const
```

Передаёт управление eigen_assert с аргументами m_isInitialized && "SVD is not initialized.". Сам вызов записан как отдельная инструкция.

AST · строки 257–259

```
258 Вызывает eigen_assert(m_isInitialized && "SVD is not initialized.")
```

<a id="sym-1797496"></a>

## Eigen::SVDBase::_check_solve_assertion

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 262 · function

```
void Eigen::SVDBase::_check_solve_assertion(const Rhs & b) const
```

AST · строки 262–267

```
263 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(b)
264 Вызывает _check_compute_assertions()
265 Вызывает eigen_assert(computeU() && computeV() && "SVDBase::solve(): Both unitaries U and V are required to be computed (thin unitaries suffice).")
266 Вызывает eigen_assert((Transpose_?cols():rows())==b.rows() && "SVDBase::solve(): invalid number of rows of the right hand side matrix b")
```

<a id="sym-1797497"></a>

## Eigen::SVDBase::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 270 · prototype

```
bool Eigen::SVDBase::allocate(Index rows,Index cols,unsigned int computationOptions)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797501)

Комментарий исходника

```
return true if already allocated
```

<a id="sym-1797498"></a>

## Eigen::SVDBase::SVDBase

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 287 · function

```
Eigen::SVDBase::SVDBase()
```

AST · строки 287–300

```
288 Инициализирует — : m_info(Success), m_isInitialized(false), m_isAllocated(false), m_usePrescribedThreshold(false), m_computeFullU(false), m_computeThinU(false), m_computeFullV(false), m_computeThinV(false), m_computationOptions(0), m_rows(-1), m_cols(-1), m_diagSize(0)
299 Вызывает check_template_parameters()
```

<a id="sym-1797499"></a>

## Eigen::SVDBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 308 · function

```
void Eigen::SVDBase::_solve_impl(const RhsType & rhs,DstType & dst) const
```

AST · строки 308–318

```
313 Объявляет — Matrix<typename RhsType::Scalar, Dynamic, RhsType::ColsAtCompileTime, 0, MatrixType::MaxRowsAtCompileTime, RhsType::MaxColsAtCompileTime> tmp;
314 Объявляет — Index l_rank = rank();
315 Записывает в tmp.noalias() значение m_matrixU.leftCols(l_rank).adjoint() * rhs
316 Записывает в tmp значение m_singularValues.head(l_rank).asDiagonal().inverse() * tmp
317 Записывает в dst значение m_matrixV.leftCols(l_rank) * tmp
```

<a id="sym-1797500"></a>

## Eigen::SVDBase::_solve_impl_transposed

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 322 · function

```
void Eigen::SVDBase::_solve_impl_transposed(const RhsType & rhs,DstType & dst) const
```

AST · строки 322–333

```
327 Объявляет — Matrix<typename RhsType::Scalar, Dynamic, RhsType::ColsAtCompileTime, 0, MatrixType::MaxRowsAtCompileTime, RhsType::MaxColsAtCompileTime> tmp;
328 Объявляет — Index l_rank = rank();
330 Записывает в tmp.noalias() значение m_matrixV.leftCols(l_rank).transpose().template conjugateIf<Conjugate>() * rhs
331 Записывает в tmp значение m_singularValues.head(l_rank).asDiagonal().inverse() * tmp
332 Записывает в dst значение m_matrixU.template conjugateIf<!Conjugate>().leftCols(l_rank) * tmp
```

<a id="sym-1797501"></a>

## Eigen::SVDBase::allocate

Source/ThirdParty/Eigen/Eigen/src/SVD/SVDBase.h, строка 337 · function

```
bool Eigen::SVDBase::allocate(Index rows,Index cols,unsigned int computationOptions)
```

AST · строки 337–372

```
339 Вызывает eigen_assert(rows >= 0 && cols >= 0)
341 Если (m_isAllocated && rows == m_rows && cols == m_cols && computationOptions == m_computationOptions)
346   Возвращает true
349 Записывает в m_rows значение rows
350 Записывает в m_cols значение cols
351 Записывает в m_info значение Success
352 Записывает в m_isInitialized значение false
353 Записывает в m_isAllocated значение true
354 Записывает в m_computationOptions значение computationOptions
355 Записывает в m_computeFullU значение (computationOptions & ComputeFullU) != 0
356 Записывает в m_computeThinU значение (computationOptions & ComputeThinU) != 0
357 Записывает в m_computeFullV значение (computationOptions & ComputeFullV) != 0
358 Записывает в m_computeThinV значение (computationOptions & ComputeThinV) != 0
359 Вызывает eigen_assert(!(m_computeFullU && m_computeThinU) && "SVDBase: you can't ask for both full and thin U")
360 Вызывает eigen_assert(!(m_computeFullV && m_computeThinV) && "SVDBase: you can't ask for both full and thin V")
361 Вызывает eigen_assert(EIGEN_IMPLIES(m_computeThinU || m_computeThinV, MatrixType::ColsAtCompileTime==Dynamic) && "SVDBase: thin U and V are only available when your matrix has a dynamic number of columns.")
364 Записывает в m_diagSize значение (std::min)(m_rows, m_cols)
365 Вызывает m_singularValues.resize(m_diagSize)
366 Если (RowsAtCompileTime==Dynamic)
367   Вызывает m_matrixU.resize(m_rows, m_computeFullU ? m_rows : m_computeThinU ? m_diagSize : 0)
368 Если (ColsAtCompileTime==Dynamic)
369   Вызывает m_matrixV.resize(m_cols, m_computeFullV ? m_cols : m_computeThinV ? m_diagSize : 0)
371 Возвращает false
```

<a id="sym-1797502"></a>

## Eigen::internal::UpperBidiagonalization::UpperBidiagonalization

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 54 · function

```
Eigen::internal::UpperBidiagonalization::UpperBidiagonalization()
```

AST · строки 54–54

```
54 Инициализирует — : m_householder(), m_bidiagonal(), m_isInitialized(false)
54 Пустое тело функции.
```

<a id="sym-1797503"></a>

## Eigen::internal::UpperBidiagonalization::UpperBidiagonalization

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 56 · function

```
Eigen::internal::UpperBidiagonalization::UpperBidiagonalization(const MatrixType & matrix)
```

AST · строки 56–62

```
57 Инициализирует — : m_householder(matrix.rows(), matrix.cols()), m_bidiagonal(matrix.cols(), matrix.cols()), m_isInitialized(false)
61 Вызывает compute(matrix)
```

<a id="sym-1797504"></a>

## Eigen::internal::UpperBidiagonalization::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 64 · prototype

```
UpperBidiagonalization & Eigen::internal::UpperBidiagonalization::compute(const MatrixType & matrix)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-1798.md#sym-1797503)

<a id="sym-1797505"></a>

## Eigen::internal::UpperBidiagonalization::computeUnblocked

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 65 · prototype

```
UpperBidiagonalization & Eigen::internal::UpperBidiagonalization::computeUnblocked(const MatrixType & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1797506"></a>

## Eigen::internal::UpperBidiagonalization::householder

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 67 · function

```
const MatrixType & Eigen::internal::UpperBidiagonalization::householder() const
```

Границы Ctags · строки 67–67

```
67 Возвращает m_householder
```

<a id="sym-1797507"></a>

## Eigen::internal::UpperBidiagonalization::bidiagonal

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 68 · function

```
const BidiagonalType & Eigen::internal::UpperBidiagonalization::bidiagonal() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_bidiagonal
```

<a id="sym-1797508"></a>

## Eigen::internal::UpperBidiagonalization::householderU

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 70 · function

```
const HouseholderUSequenceType Eigen::internal::UpperBidiagonalization::householderU() const
```

AST · строки 70–74

```
72 Вызывает eigen_assert(m_isInitialized && "UpperBidiagonalization is not initialized.")
73 Возвращает HouseholderUSequenceType(m_householder, m_householder.diagonal().conjugate())
```

<a id="sym-1797509"></a>

## Eigen::internal::UpperBidiagonalization::householderV

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 76 · function

```
const HouseholderVSequenceType Eigen::internal::UpperBidiagonalization::householderV()
```

AST · строки 76–82

```
78 Вызывает eigen_assert(m_isInitialized && "UpperBidiagonalization is not initialized.")
79 Возвращает HouseholderVSequenceType(m_householder.conjugate(), m_householder.const_derived().template diagonal<1>()) .setLength(m_householder.cols()-1) .setShift(1)
```

<a id="sym-1797510"></a>

## Eigen::internal::upperbidiagonalization_inplace_unblocked

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 93 · function

```
void Eigen::internal::upperbidiagonalization_inplace_unblocked(MatrixType & mat,typename MatrixType::RealScalar * diagonal,typename MatrixType::RealScalar * upper_diagonal,typename MatrixType::Scalar * tempData=0)
```

AST · строки 93–132

```
98 Операция — typedef typename MatrixType::Scalar Scalar;
100 Объявляет — Index rows = mat.rows();
101 Объявляет — Index cols = mat.cols();
103 Операция — typedef Matrix<Scalar,Dynamic,1,ColMajor,MatrixType::MaxRowsAtCompileTime,1> TempType;
104 Объявляет — TempType tempVector;
105 Если (tempData==0)
107   Вызывает tempVector.resize(rows)
108   Записывает в tempData значение tempVector.data()
111 Цикл — for (Index k = 0; /* breaks at k==cols-1 below */ ; ++k)
113   Объявляет — Index remainingRows = rows - k;
114   Объявляет — Index remainingCols = cols - k - 1;
117   Вызывает mat.col(k).tail(remainingRows) .makeHouseholderInPlace(mat.coeffRef(k,k), diagonal[k])
120   Вызывает mat.bottomRightCorner(remainingRows, remainingCols) .applyHouseholderOnTheLeft(mat.col(k).tail(remainingRows-1), mat.coeff(k,k), tempData)
123   Если (k == cols-1)
123     Выходит из ближайшего цикла или switch — break;
126   Вызывает mat.row(k).tail(remainingCols) .makeHouseholderInPlace(mat.coeffRef(k,k+1), upper_diagonal[k])
129   Вызывает mat.bottomRightCorner(remainingRows-1, remainingCols) .applyHouseholderOnTheRight(mat.row(k).tail(remainingCols-1).adjoint(), mat.coeff(k,k+1), tempData)
```

<a id="sym-1797511"></a>

## Eigen::internal::upperbidiagonalization_blocked_helper

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 152 · function

```
void Eigen::internal::upperbidiagonalization_blocked_helper(MatrixType & A,typename MatrixType::RealScalar * diagonal,typename MatrixType::RealScalar * upper_diagonal,Index bs,Ref<Matrix<typename MatrixType::Scalar,Dynamic,Dynamic,traits<MatrixType>::Flags & RowMajorBit>> X,Ref<Matrix<typename MatrixType::Scalar,Dynamic,Dynamic,traits<MatrixType>::Flags & RowMajorBit>> Y)
```

AST · строки 152–273

```
161 Операция — typedef typename MatrixType::Scalar Scalar;
162 Операция — typedef typename MatrixType::RealScalar RealScalar;
163 Операция — typedef typename NumTraits<RealScalar>::Literal Literal;
164 Операция — enum { StorageOrder = traits<MatrixType>::Flags & RowMajorBit }
165 Операция — typedef InnerStride<int(StorageOrder) == int(ColMajor) ? 1 : Dynamic> ColInnerStride;
166 Операция — typedef InnerStride<int(StorageOrder) == int(ColMajor) ? Dynamic : 1> RowInnerStride;
167 Операция — typedef Ref<Matrix<Scalar, Dynamic, 1>, 0, ColInnerStride> SubColumnType;
168 Операция — typedef Ref<Matrix<Scalar, 1, Dynamic>, 0, RowInnerStride> SubRowType;
169 Операция — typedef Ref<Matrix<Scalar, Dynamic, Dynamic, StorageOrder > > SubMatType;
171 Объявляет — Index brows = A.rows();
172 Объявляет — Index bcols = A.cols();
174 Объявляет — Scalar tau_u, tau_u_prev(0), tau_v;
176 Цикл — for(Index k = 0; k < bs; ++k)
178   Объявляет — Index remainingRows = brows - k;
179   Объявляет — Index remainingCols = bcols - k - 1;
181   Объявляет — SubMatType X_k1( X.block(k,0, remainingRows,k) );
182   Объявляет — SubMatType V_k1( A.block(k,0, remainingRows,k) );
185   Объявляет — SubColumnType v_k = A.col(k).tail(remainingRows);
186   Обновляет v_k операцией -= с V_k1 * Y.row(k).head(k).adjoint()
187   Если (k)
187     Обновляет v_k операцией -= с X_k1 * A.col(k).head(k)
190   Вызывает v_k.makeHouseholderInPlace(tau_v, diagonal[k])
192   Если (k+1<bcols)
194     Объявляет — SubMatType Y_k ( Y.block(k+1,0, remainingCols, k+1) );
195     Объявляет — SubMatType U_k1 ( A.block(0,k+1, k,remainingCols) );
199     Записывает в A(k,k) значение Scalar(1)
203     Объявляет — SubColumnType y_k( Y.col(k).tail(remainingCols) );
206     Объявляет — SubColumnType tmp( Y.col(k).head(k) );
207     Записывает в y_k.noalias() значение A.block(k,k+1, remainingRows,remainingCols).adjoint() * v_k
208     Записывает в tmp.noalias() значение V_k1.adjoint() * v_k
209     Обновляет y_k.noalias() операцией -= с Y_k.leftCols(k) * tmp
210     Записывает в tmp.noalias() значение X_k1.adjoint() * v_k
211     Обновляет y_k.noalias() операцией -= с U_k1.adjoint() * tmp
212     Обновляет y_k операцией *= с numext::conj(tau_v)
216     Объявляет — SubRowType u_k( A.row(k).tail(remainingCols) );
217     Записывает в u_k значение u_k.conjugate()
219     Обновляет u_k операцией -= с Y_k * A.row(k).head(k+1).adjoint()
220     Если (k)
220       Обновляет u_k операцией -= с U_k1.adjoint() * X.row(k).head(k).adjoint()
224     Вызывает u_k.makeHouseholderInPlace(tau_u, upper_diagonal[k])
228     Записывает в A(k,k+1) значение Scalar(1)
232     Объявляет — SubColumnType x_k ( X.col(k).tail(remainingRows-1) );
236     Объявляет — SubColumnType tmp0 ( X.col(k).head(k) ), tmp1 ( X.col(k).head(k+1) );
239     Записывает в x_k.noalias() значение A.block(k+1,k+1, remainingRows-1,remainingCols) * u_k.transpose()
240     Записывает в tmp0.noalias() значение U_k1 * u_k.transpose()
241     Обновляет x_k.noalias() операцией -= с X_k1.bottomRows(remainingRows-1) * tmp0
242     Записывает в tmp1.noalias() значение Y_k.adjoint() * u_k.transpose()
243     Обновляет x_k.noalias() операцией -= с A.block(k+1,0, remainingRows-1,k+1) * tmp1
244     Обновляет x_k операцией *= с numext::conj(tau_u)
245     Записывает в tau_u значение numext::conj(tau_u)
246     Записывает в u_k значение u_k.conjugate()
249     Если (k>0)
249       Записывает в A.coeffRef(k-1,k) значение tau_u_prev
250     Записывает в tau_u_prev значение tau_u
252   Иначе
253     Записывает в A.coeffRef(k-1,k) значение tau_u_prev
255   Записывает в A.coeffRef(k,k) значение tau_v
258 Если (bs<bcols)
259   Записывает в A.coeffRef(bs-1,bs) значение tau_u_prev
262 Если (bcols>bs && brows>bs)
264   Объявляет — SubMatType A11( A.bottomRightCorner(brows-bs,bcols-bs) );
265   Объявляет — SubMatType A10( A.block(bs,0, brows-bs,bs) );
266   Объявляет — SubMatType A01( A.block(0,bs, bs,bcols-bs) );
267   Объявляет — Scalar tmp = A01(bs-1,0);
268   Записывает в A01(bs-1,0) значение Literal(1)
269   Обновляет A11.noalias() операцией -= с A10 * Y.topLeftCorner(bcols,bs).bottomRows(bcols-bs).adjoint()
270   Обновляет A11.noalias() операцией -= с X.topLeftCorner(brows,bs).bottomRows(brows-bs) * A01
271   Записывает в A01(bs-1,0) значение tmp
```

<a id="sym-1797512"></a>

## Eigen::internal::upperbidiagonalization_inplace_blocked

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 284 · function

```
void Eigen::internal::upperbidiagonalization_inplace_blocked(MatrixType & A,BidiagType & bidiagonal,Index maxBlockSize=32,typename MatrixType::Scalar * =0)
```

AST · строки 284–356

```
288 Операция — typedef typename MatrixType::Scalar Scalar;
289 Операция — typedef Block<MatrixType,Dynamic,Dynamic> BlockType;
291 Объявляет — Index rows = A.rows();
292 Объявляет — Index cols = A.cols();
293 Объявляет — Index size = (std::min)(rows, cols);
296 Операция — enum { StorageOrder = traits<MatrixType>::Flags & RowMajorBit }
297 Объявляет — Matrix<Scalar, MatrixType::RowsAtCompileTime, Dynamic, StorageOrder, MatrixType::MaxRowsAtCompileTime> X(rows,maxBlockSize);
302 Объявляет — Matrix<Scalar, MatrixType::ColsAtCompileTime, Dynamic, StorageOrder, MatrixType::MaxColsAtCompileTime> Y(cols,maxBlockSize);
307 Объявляет — Index blockSize = (std::min)(maxBlockSize,size);
309 Объявляет — Index k = 0;
310 Цикл — for(k = 0; k < size; k += blockSize)
312   Объявляет — Index bs = (std::min)(size-k,blockSize);
313   Объявляет — Index brows = rows - k;
314   Объявляет — Index bcols = cols - k;
330   Объявляет — BlockType B = A.block(k,k,brows,bcols);
336   Если (k+bs==cols || bcols<48)
338     Вызывает upperbidiagonalization_inplace_unblocked(B, &(bidiagonal.template diagonal<0>().coeffRef(k)), &(bidiagonal.template diagonal<1>().coeffRef(k)), X.data() )
343     Выходит из ближайшего цикла или switch — break;
345   Иначе
347     Вызывает upperbidiagonalization_blocked_helper<BlockType>( B, &(bidiagonal.template diagonal<0>().coeffRef(k)), &(bidiagonal.template diagonal<1>().coeffRef(k)), bs, X.topLeftCorner(brows,bs), Y.topLeftCorner(bcols,bs) )
```

<a id="sym-1797513"></a>

## Eigen::internal::UpperBidiagonalization::computeUnblocked

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 359 · function

```
UpperBidiagonalization<_MatrixType> & Eigen::internal::UpperBidiagonalization::computeUnblocked(const _MatrixType & matrix)
```

Границы Ctags · строки 359–378

```
361 Объявляет — Index rows = matrix.rows();
362 Объявляет — Index cols = matrix.cols();
363 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(cols)
365 Вызывает eigen_assert(rows >= cols && "UpperBidiagonalization is only for Arices satisfying rows>=cols.")
367 Записывает в m_householder значение matrix
369 Объявляет — ColVectorType temp(rows);
371 Вызывает upperbidiagonalization_inplace_unblocked(m_householder, &(m_bidiagonal.template diagonal<0>().coeffRef(0)), &(m_bidiagonal.template diagonal<1>().coeffRef(0)), temp.data())
376 Записывает в m_isInitialized значение true
377 Возвращает *this
```

<a id="sym-1797514"></a>

## Eigen::internal::UpperBidiagonalization::compute

Source/ThirdParty/Eigen/Eigen/src/SVD/UpperBidiagonalization.h, строка 381 · function

```
UpperBidiagonalization<_MatrixType> & Eigen::internal::UpperBidiagonalization::compute(const _MatrixType & matrix)
```

Границы Ctags · строки 381–395

```
383 Объявляет — Index rows = matrix.rows();
384 Объявляет — Index cols = matrix.cols();
385 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(rows)
386 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(cols)
388 Вызывает eigen_assert(rows >= cols && "UpperBidiagonalization is only for Arices satisfying rows>=cols.")
390 Записывает в m_householder значение matrix
391 Вызывает upperbidiagonalization_inplace_blocked(m_householder, m_bidiagonal)
393 Записывает в m_isInitialized значение true
394 Возвращает *this
```

<a id="sym-1797515"></a>

## Eigen::internal::simplicial_cholesky_grab_input::run

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 24 · function

```
void Eigen::internal::simplicial_cholesky_grab_input::run(const InputMatrixType & input,ConstCholMatrixPtr & pmat,CholMatrixType & tmp)
```

AST · строки 24–28

```
26 Записывает в tmp значение input
27 Записывает в pmat значение &tmp
```

<a id="sym-1797516"></a>

## Eigen::internal::simplicial_cholesky_grab_input::run

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 34 · function

```
void Eigen::internal::simplicial_cholesky_grab_input::run(const MatrixType & input,ConstMatrixPtr & pmat,MatrixType &)
```

AST · строки 34–37

```
36 Записывает в pmat значение &input
```

<a id="sym-1797517"></a>

## Eigen::SimplicialCholeskyBase::SimplicialCholeskyBase

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 82 · function

```
Eigen::SimplicialCholeskyBase::SimplicialCholeskyBase()
```

AST · строки 82–88

```
83 Инициализирует — : m_info(Success), m_factorizationIsOk(false), m_analysisIsOk(false), m_shiftOffset(0), m_shiftScale(1)
88 Пустое тело функции.
```

<a id="sym-1797518"></a>

## Eigen::SimplicialCholeskyBase::SimplicialCholeskyBase

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 90 · function

```
Eigen::SimplicialCholeskyBase::SimplicialCholeskyBase(const MatrixType & matrix)
```

AST · строки 90–98

```
91 Инициализирует — : m_info(Success), m_factorizationIsOk(false), m_analysisIsOk(false), m_shiftOffset(0), m_shiftScale(1)
97 Вызывает derived().compute(matrix)
```

<a id="sym-1797519"></a>

## Eigen::SimplicialCholeskyBase::~SimplicialCholeskyBase

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 100 · function

```
Eigen::SimplicialCholeskyBase::~SimplicialCholeskyBase()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1797520"></a>

## Eigen::SimplicialCholeskyBase::derived

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 104 · function

```
Derived & Eigen::SimplicialCholeskyBase::derived()
```

Границы Ctags · строки 104–104

```
104 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1797521"></a>

## Eigen::SimplicialCholeskyBase::derived

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 105 · function

```
const Derived & Eigen::SimplicialCholeskyBase::derived() const
```

Границы Ctags · строки 105–105

```
105 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1797522"></a>

## Eigen::SimplicialCholeskyBase::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 107 · function

```
Index Eigen::SimplicialCholeskyBase::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает m_matrix.cols()
```

<a id="sym-1797523"></a>

## Eigen::SimplicialCholeskyBase::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 108 · function

```
Index Eigen::SimplicialCholeskyBase::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает m_matrix.rows()
```

<a id="sym-1797524"></a>

## Eigen::SimplicialCholeskyBase::info

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 115 · function

```
ComputationInfo Eigen::SimplicialCholeskyBase::info() const
```

AST · строки 115–119

```
117 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
118 Возвращает m_info
```

<a id="sym-1797525"></a>

## Eigen::SimplicialCholeskyBase::permutationP

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 123 · function

```
const PermutationMatrix<Dynamic,Dynamic,StorageIndex> & Eigen::SimplicialCholeskyBase::permutationP() const
```

Границы Ctags · строки 123–124

```
124 Возвращает m_P
```

<a id="sym-1797526"></a>

## Eigen::SimplicialCholeskyBase::permutationPinv

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 128 · function

```
const PermutationMatrix<Dynamic,Dynamic,StorageIndex> & Eigen::SimplicialCholeskyBase::permutationPinv() const
```

Границы Ctags · строки 128–129

```
129 Возвращает m_Pinv
```

<a id="sym-1797527"></a>

## Eigen::SimplicialCholeskyBase::setShift

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 140 · function

```
Derived & Eigen::SimplicialCholeskyBase::setShift(const RealScalar & offset,const RealScalar & scale=1)
```

Границы Ctags · строки 140–145

```
142 Записывает в m_shiftOffset значение offset
143 Записывает в m_shiftScale значение scale
144 Возвращает derived()
```

<a id="sym-1797528"></a>

## Eigen::SimplicialCholeskyBase::dumpMemory

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 150 · function

```
void Eigen::SimplicialCholeskyBase::dumpMemory(Stream & s)
```

AST · строки 150–160

```
152 Объявляет — int total = 0;
153 Операция — s << "  L:        " << ((total+=(m_matrix.cols()+1) * sizeof(int) + m_matrix.nonZeros()*(sizeof(int)+sizeof(Scalar))) >> 20) << "Mb" << "\n"
154 Операция — s << "  diag:     " << ((total+=m_diag.size() * sizeof(Scalar)) >> 20) << "Mb" << "\n"
155 Операция — s << "  tree:     " << ((total+=m_parent.size() * sizeof(int)) >> 20) << "Mb" << "\n"
156 Операция — s << "  nonzeros: " << ((total+=m_nonZerosPerCol.size() * sizeof(int)) >> 20) << "Mb" << "\n"
157 Операция — s << "  perm:     " << ((total+=m_P.size() * sizeof(int)) >> 20) << "Mb" << "\n"
158 Операция — s << "  perm^-1:  " << ((total+=m_Pinv.size() * sizeof(int)) >> 20) << "Mb" << "\n"
159 Операция — s << "  TOTAL:    " << (total>> 20) << "Mb" << "\n"
```

<a id="sym-1797529"></a>

## Eigen::SimplicialCholeskyBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 164 · function

```
void Eigen::SimplicialCholeskyBase::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

AST · строки 164–188

```
166 Вызывает eigen_assert(m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or symbolic()/numeric()")
167 Вызывает eigen_assert(m_matrix.rows()==b.rows())
169 Если (m_info!=Success)
170   Завершает вызов без значения
172 Если (m_P.size()>0)
173   Записывает в dest значение m_P * b
174 Иначе
175   Записывает в dest значение b
177 Если (m_matrix.nonZeros()>0)
178   Вызывает derived().matrixL().solveInPlace(dest)
180 Если (m_diag.size()>0)
181   Записывает в dest значение m_diag.asDiagonal().inverse() * dest
183 Если (m_matrix.nonZeros()>0)
184   Вызывает derived().matrixU().solveInPlace(dest)
186 Если (m_P.size()>0)
187   Записывает в dest значение m_Pinv * dest
```

<a id="sym-1797530"></a>

## Eigen::SimplicialCholeskyBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 191 · function

```
void Eigen::SimplicialCholeskyBase::_solve_impl(const SparseMatrixBase<Rhs> & b,SparseMatrixBase<Dest> & dest) const
```

AST · строки 191–194

```
193 Вызывает internal::solve_sparse_through_dense_panels(derived(), b, dest)
```

<a id="sym-1797531"></a>

## Eigen::SimplicialCholeskyBase::compute

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 202 · function

```
void Eigen::SimplicialCholeskyBase::compute(const MatrixType & matrix)
```

AST · строки 202–211

```
204 Вызывает eigen_assert(matrix.rows()==matrix.cols())
205 Объявляет — Index size = matrix.cols();
206 Объявляет — CholMatrixType tmp(size,size);
207 Объявляет — ConstCholMatrixPtr pmat;
208 Вызывает ordering(matrix, pmat, tmp)
209 Вызывает analyzePattern_preordered(*pmat, DoLDLT)
210 Вызывает factorize_preordered<DoLDLT>(*pmat)
```

<a id="sym-1797532"></a>

## Eigen::SimplicialCholeskyBase::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 214 · function

```
void Eigen::SimplicialCholeskyBase::factorize(const MatrixType & a)
```

AST · строки 214–233

```
216 Вызывает eigen_assert(a.rows()==a.cols())
217 Объявляет — Index size = a.cols();
218 Объявляет — CholMatrixType tmp(size,size);
219 Объявляет — ConstCholMatrixPtr pmat;
221 Если (m_P.size() == 0 && (int(UpLo) & int(Upper)) == Upper)
224   Вызывает internal::simplicial_cholesky_grab_input<CholMatrixType,MatrixType>::run(a, pmat, tmp)
226 Иначе
228   Записывает в tmp.template selfadjointView<Upper>() значение a.template selfadjointView<UpLo>().twistedBy(m_P)
229   Записывает в pmat значение &tmp
232 Вызывает factorize_preordered<DoLDLT>(*pmat)
```

<a id="sym-1797533"></a>

## Eigen::SimplicialCholeskyBase::factorize_preordered

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 236 · prototype

```
void Eigen::SimplicialCholeskyBase::factorize_preordered(const CholMatrixType & a)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797572)

<a id="sym-1797534"></a>

## Eigen::SimplicialCholeskyBase::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 238 · function

```
void Eigen::SimplicialCholeskyBase::analyzePattern(const MatrixType & a,bool doLDLT)
```

AST · строки 238–246

```
240 Вызывает eigen_assert(a.rows()==a.cols())
241 Объявляет — Index size = a.cols();
242 Объявляет — CholMatrixType tmp(size,size);
243 Объявляет — ConstCholMatrixPtr pmat;
244 Вызывает ordering(a, pmat, tmp)
245 Вызывает analyzePattern_preordered(*pmat,doLDLT)
```

<a id="sym-1797535"></a>

## Eigen::SimplicialCholeskyBase::analyzePattern_preordered

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 247 · prototype

```
void Eigen::SimplicialCholeskyBase::analyzePattern_preordered(const CholMatrixType & a,bool doLDLT)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797571)

<a id="sym-1797536"></a>

## Eigen::SimplicialCholeskyBase::ordering

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 249 · prototype

```
void Eigen::SimplicialCholeskyBase::ordering(const MatrixType & a,ConstCholMatrixPtr & pmat,CholMatrixType & ap)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797570)

<a id="sym-1797537"></a>

## Eigen::SimplicialCholeskyBase::keep_diag::operator () 

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 253 · function

```
bool Eigen::SimplicialCholeskyBase::keep_diag::operator () (const Index & row,const Index & col,const Scalar &) const
```

Результат определяет оператор != для левого операнда row и правого операнда col.

AST · строки 253–256

```
255 Возвращает row!=col
```

<a id="sym-1797538"></a>

## Eigen::internal::traits::getL

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 290 · function

```
MatrixL Eigen::internal::traits::getL(const CholMatrixType & m)
```

Возвращает результат MatrixL с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает MatrixL(m)
```

<a id="sym-1797539"></a>

## Eigen::internal::traits::getU

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 291 · function

```
MatrixU Eigen::internal::traits::getU(const CholMatrixType & m)
```

AST · строки 291–291

```
291 Возвращает MatrixU(m.adjoint())
```

<a id="sym-1797540"></a>

## Eigen::internal::traits::getL

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 304 · function

```
MatrixL Eigen::internal::traits::getL(const CholMatrixType & m)
```

Возвращает результат MatrixL с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает MatrixL(m)
```

<a id="sym-1797541"></a>

## Eigen::internal::traits::getU

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 305 · function

```
MatrixU Eigen::internal::traits::getU(const CholMatrixType & m)
```

AST · строки 305–305

```
305 Возвращает MatrixU(m.adjoint())
```

<a id="sym-1797542"></a>

## Eigen::SimplicialLLT::SimplicialLLT

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 354 · function

```
Eigen::SimplicialLLT::SimplicialLLT()
```

AST · строки 354–354

```
354 Инициализирует — : Base()
354 Пустое тело функции.
```

<a id="sym-1797543"></a>

## Eigen::SimplicialLLT::SimplicialLLT

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 356 · function

```
Eigen::SimplicialLLT::SimplicialLLT(const MatrixType & matrix)
```

AST · строки 356–357

```
357 Инициализирует — : Base(matrix)
357 Пустое тело функции.
```

<a id="sym-1797544"></a>

## Eigen::SimplicialLLT::matrixL

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 360 · function

```
const MatrixL Eigen::SimplicialLLT::matrixL() const
```

AST · строки 360–363

```
361 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial LLT not factorized")
362 Возвращает Traits::getL(Base::m_matrix)
```

<a id="sym-1797545"></a>

## Eigen::SimplicialLLT::matrixU

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 366 · function

```
const MatrixU Eigen::SimplicialLLT::matrixU() const
```

AST · строки 366–369

```
367 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial LLT not factorized")
368 Возвращает Traits::getU(Base::m_matrix)
```

<a id="sym-1797546"></a>

## Eigen::SimplicialLLT::compute

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 372 · function

```
SimplicialLLT & Eigen::SimplicialLLT::compute(const MatrixType & matrix)
```

Границы Ctags · строки 372–376

```
374 Вызывает Base::template compute<false>(matrix)
375 Возвращает *this
```

<a id="sym-1797547"></a>

## Eigen::SimplicialLLT::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 384 · function

```
void Eigen::SimplicialLLT::analyzePattern(const MatrixType & a)
```

Передаёт управление Base::analyzePattern с аргументами a, false. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает Base::analyzePattern(a, false)
```

<a id="sym-1797548"></a>

## Eigen::SimplicialLLT::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 395 · function

```
void Eigen::SimplicialLLT::factorize(const MatrixType & a)
```

AST · строки 395–398

```
397 Вызывает Base::template factorize<false>(a)
```

<a id="sym-1797549"></a>

## Eigen::SimplicialLLT::determinant

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 401 · function

```
Scalar Eigen::SimplicialLLT::determinant() const
```

AST · строки 401–405

```
403 Объявляет — Scalar detL = Base::m_matrix.diagonal().prod();
404 Возвращает numext::abs2(detL)
```

<a id="sym-1797550"></a>

## Eigen::SimplicialLDLT::SimplicialLDLT

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 445 · function

```
Eigen::SimplicialLDLT::SimplicialLDLT()
```

AST · строки 445–445

```
445 Инициализирует — : Base()
445 Пустое тело функции.
```

<a id="sym-1797551"></a>

## Eigen::SimplicialLDLT::SimplicialLDLT

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 448 · function

```
Eigen::SimplicialLDLT::SimplicialLDLT(const MatrixType & matrix)
```

AST · строки 448–449

```
449 Инициализирует — : Base(matrix)
449 Пустое тело функции.
```

<a id="sym-1797552"></a>

## Eigen::SimplicialLDLT::vectorD

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 452 · function

```
const VectorType Eigen::SimplicialLDLT::vectorD() const
```

AST · строки 452–455

```
453 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial LDLT not factorized")
454 Возвращает Base::m_diag
```

<a id="sym-1797553"></a>

## Eigen::SimplicialLDLT::matrixL

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 457 · function

```
const MatrixL Eigen::SimplicialLDLT::matrixL() const
```

AST · строки 457–460

```
458 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial LDLT not factorized")
459 Возвращает Traits::getL(Base::m_matrix)
```

<a id="sym-1797554"></a>

## Eigen::SimplicialLDLT::matrixU

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 463 · function

```
const MatrixU Eigen::SimplicialLDLT::matrixU() const
```

AST · строки 463–466

```
464 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial LDLT not factorized")
465 Возвращает Traits::getU(Base::m_matrix)
```

<a id="sym-1797555"></a>

## Eigen::SimplicialLDLT::compute

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 469 · function

```
SimplicialLDLT & Eigen::SimplicialLDLT::compute(const MatrixType & matrix)
```

Границы Ctags · строки 469–473

```
471 Вызывает Base::template compute<true>(matrix)
472 Возвращает *this
```

<a id="sym-1797556"></a>

## Eigen::SimplicialLDLT::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 481 · function

```
void Eigen::SimplicialLDLT::analyzePattern(const MatrixType & a)
```

Передаёт управление Base::analyzePattern с аргументами a, true. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает Base::analyzePattern(a, true)
```

<a id="sym-1797557"></a>

## Eigen::SimplicialLDLT::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 492 · function

```
void Eigen::SimplicialLDLT::factorize(const MatrixType & a)
```

AST · строки 492–495

```
494 Вызывает Base::template factorize<true>(a)
```

<a id="sym-1797558"></a>

## Eigen::SimplicialLDLT::determinant

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 498 · function

```
Scalar Eigen::SimplicialLDLT::determinant() const
```

Возвращает результат Base::m_diag.prod без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает Base::m_diag.prod()
```

<a id="sym-1797559"></a>

## Eigen::SimplicialCholesky::SimplicialCholesky

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 526 · function

```
Eigen::SimplicialCholesky::SimplicialCholesky()
```

AST · строки 526–526

```
526 Инициализирует — : Base(), m_LDLT(true)
526 Пустое тело функции.
```

<a id="sym-1797560"></a>

## Eigen::SimplicialCholesky::SimplicialCholesky

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 528 · function

```
Eigen::SimplicialCholesky::SimplicialCholesky(const MatrixType & matrix)
```

AST · строки 528–532

```
529 Инициализирует — : Base(), m_LDLT(true)
531 Вызывает compute(matrix)
```

<a id="sym-1797561"></a>

## Eigen::SimplicialCholesky::setMode

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 534 · function

```
SimplicialCholesky & Eigen::SimplicialCholesky::setMode(SimplicialCholeskyMode mode)
```

Границы Ctags · строки 534–549

```
536 Выбор ветви — switch(mode)
538   Ветка SimplicialCholeskyLLT
539     Записывает в m_LDLT значение false
540     Выходит из ближайшего цикла или switch — break;
541   Ветка SimplicialCholeskyLDLT
542     Записывает в m_LDLT значение true
543     Выходит из ближайшего цикла или switch — break;
544   Ветка default
545     Выходит из ближайшего цикла или switch — break;
548 Возвращает *this
```

<a id="sym-1797562"></a>

## Eigen::SimplicialCholesky::vectorD

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 551 · function

```
const VectorType Eigen::SimplicialCholesky::vectorD() const
```

AST · строки 551–554

```
552 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial Cholesky not factorized")
553 Возвращает Base::m_diag
```

<a id="sym-1797563"></a>

## Eigen::SimplicialCholesky::rawMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 555 · function

```
const CholMatrixType Eigen::SimplicialCholesky::rawMatrix() const
```

AST · строки 555–558

```
556 Вызывает eigen_assert(Base::m_factorizationIsOk && "Simplicial Cholesky not factorized")
557 Возвращает Base::m_matrix
```

<a id="sym-1797564"></a>

## Eigen::SimplicialCholesky::compute

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 561 · function

```
SimplicialCholesky & Eigen::SimplicialCholesky::compute(const MatrixType & matrix)
```

Границы Ctags · строки 561–568

```
563 Если (m_LDLT)
564   Вызывает Base::template compute<true>(matrix)
565 Иначе
566   Вызывает Base::template compute<false>(matrix)
567 Возвращает *this
```

<a id="sym-1797565"></a>

## Eigen::SimplicialCholesky::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 576 · function

```
void Eigen::SimplicialCholesky::analyzePattern(const MatrixType & a)
```

Передаёт управление Base::analyzePattern с аргументами a, m_LDLT. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает Base::analyzePattern(a, m_LDLT)
```

<a id="sym-1797566"></a>

## Eigen::SimplicialCholesky::factorize

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 587 · function

```
void Eigen::SimplicialCholesky::factorize(const MatrixType & a)
```

AST · строки 587–593

```
589 Если (m_LDLT)
590   Вызывает Base::template factorize<true>(a)
591 Иначе
592   Вызывает Base::template factorize<false>(a)
```

<a id="sym-1797567"></a>

## Eigen::SimplicialCholesky::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 597 · function

```
void Eigen::SimplicialCholesky::_solve_impl(const MatrixBase<Rhs> & b,MatrixBase<Dest> & dest) const
```

AST · строки 597–631

```
599 Вызывает eigen_assert(Base::m_factorizationIsOk && "The decomposition is not in a valid state for solving, you must first call either compute() or symbolic()/numeric()")
600 Вызывает eigen_assert(Base::m_matrix.rows()==b.rows())
602 Если (Base::m_info!=Success)
603   Завершает вызов без значения
605 Если (Base::m_P.size()>0)
606   Записывает в dest значение Base::m_P * b
607 Иначе
608   Записывает в dest значение b
610 Если (Base::m_matrix.nonZeros()>0)
612   Если (m_LDLT)
613     Вызывает LDLTTraits::getL(Base::m_matrix).solveInPlace(dest)
614   Иначе
615     Вызывает LLTTraits::getL(Base::m_matrix).solveInPlace(dest)
618 Если (Base::m_diag.size()>0)
619   Записывает в dest значение Base::m_diag.real().asDiagonal().inverse() * dest
621 Если (Base::m_matrix.nonZeros()>0)
623   Если (m_LDLT)
624     Вызывает LDLTTraits::getU(Base::m_matrix).solveInPlace(dest)
625   Иначе
626     Вызывает LLTTraits::getU(Base::m_matrix).solveInPlace(dest)
629 Если (Base::m_P.size()>0)
630   Записывает в dest значение Base::m_Pinv * dest
```

<a id="sym-1797568"></a>

## Eigen::SimplicialCholesky::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 635 · function

```
void Eigen::SimplicialCholesky::_solve_impl(const SparseMatrixBase<Rhs> & b,SparseMatrixBase<Dest> & dest) const
```

Передаёт управление internal::solve_sparse_through_dense_panels с аргументами *this, b, dest. Сам вызов записан как отдельная инструкция.

AST · строки 635–638

```
637 Вызывает internal::solve_sparse_through_dense_panels(*this, b, dest)
```

<a id="sym-1797569"></a>

## Eigen::SimplicialCholesky::determinant

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 640 · function

```
Scalar Eigen::SimplicialCholesky::determinant() const
```

AST · строки 640–651

```
642 Если (m_LDLT)
644   Возвращает Base::m_diag.prod()
646 Иначе
648   Объявляет — Scalar detL = Diagonal<const CholMatrixType>(Base::m_matrix).prod();
649   Возвращает numext::abs2(detL)
```

<a id="sym-1797570"></a>

## Eigen::SimplicialCholeskyBase::ordering

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky.h, строка 658 · function

```
void Eigen::SimplicialCholeskyBase::ordering(const MatrixType & a,ConstCholMatrixPtr & pmat,CholMatrixType & ap)
```

AST · строки 658–693

```
660 Вызывает eigen_assert(a.rows()==a.cols())
661 Объявляет — const Index size = a.rows();
662 Записывает в pmat значение &ap
664 Если (!internal::is_same<OrderingType,NaturalOrdering<Index> >::value)
667   Объявляет — CholMatrixType C;
668   Записывает в C значение a.template selfadjointView<UpLo>()
670   Объявляет — OrderingType ordering;
671   Вызывает ordering(C,m_Pinv)
674   Если (m_Pinv.size()>0)
674     Записывает в m_P значение m_Pinv.inverse()
675   Иначе
675     Вызывает m_P.resize(0)
677   Вызывает ap.resize(size,size)
678   Записывает в ap.template selfadjointView<Upper>() значение a.template selfadjointView<UpLo>().twistedBy(m_P)
680 Иначе
682   Вызывает m_Pinv.resize(0)
683   Вызывает m_P.resize(0)
684   Если (int(UpLo)==int(Lower) || MatrixType::IsRowMajor)
687     Вызывает ap.resize(size,size)
688     Записывает в ap.template selfadjointView<Upper>() значение a.template selfadjointView<UpLo>()
690   Иначе
691     Вызывает internal::simplicial_cholesky_grab_input<CholMatrixType,MatrixType>::run(a, pmat, ap)
```

<a id="sym-1797571"></a>

## Eigen::SimplicialCholeskyBase::analyzePattern_preordered

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky_impl.h, строка 26 · function

```
void Eigen::SimplicialCholeskyBase::analyzePattern_preordered(const CholMatrixType & ap,bool doLDLT)
```

AST · строки 26–71

```
28 Объявляет — const StorageIndex size = StorageIndex(ap.rows());
29 Вызывает m_matrix.resize(size, size)
30 Вызывает m_parent.resize(size)
31 Вызывает m_nonZerosPerCol.resize(size)
33 Вызывает ei_declare_aligned_stack_constructed_variable(StorageIndex, tags, size, 0)
35 Цикл — for(StorageIndex k = 0; k < size; ++k)
38   Записывает в m_parent[k] значение -1
39   Записывает в tags[k] значение k
40   Записывает в m_nonZerosPerCol[k] значение 0
41   Цикл — for(typename CholMatrixType::InnerIterator it(ap,k); it; ++it)
43     Объявляет — StorageIndex i = it.index();
44     Если (i < k)
47       Цикл — for(; tags[i] != k; i = m_parent[i])
50         Если (m_parent[i] == -1)
51           Записывает в m_parent[i] значение k
52         Операция — m_nonZerosPerCol[i]++
53         Записывает в tags[i] значение k
60 Объявляет — StorageIndex* Lp = m_matrix.outerIndexPtr();
61 Записывает в Lp[0] значение 0
62 Цикл — for(StorageIndex k = 0; k < size; ++k)
63   Записывает в Lp[k+1] значение Lp[k] + m_nonZerosPerCol[k] + (doLDLT ? 0 : 1)
65 Вызывает m_matrix.resizeNonZeros(Lp[size])
67 Записывает в m_isInitialized значение true
68 Записывает в m_info значение Success
69 Записывает в m_analysisIsOk значение true
70 Записывает в m_factorizationIsOk значение false
```

<a id="sym-1797572"></a>

## Eigen::SimplicialCholeskyBase::factorize_preordered

Source/ThirdParty/Eigen/Eigen/src/SparseCholesky/SimplicialCholesky_impl.h, строка 76 · function

```
void Eigen::SimplicialCholeskyBase::factorize_preordered(const CholMatrixType & ap)
```

AST · строки 76–170

```
78 Объявляет — using std::sqrt;
80 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
81 Вызывает eigen_assert(ap.rows()==ap.cols())
82 Вызывает eigen_assert(m_parent.size()==ap.rows())
83 Вызывает eigen_assert(m_nonZerosPerCol.size()==ap.rows())
85 Объявляет — const StorageIndex size = StorageIndex(ap.rows());
86 Объявляет — const StorageIndex* Lp = m_matrix.outerIndexPtr();
87 Объявляет — StorageIndex* Li = m_matrix.innerIndexPtr();
88 Объявляет — Scalar* Lx = m_matrix.valuePtr();
90 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, y, size, 0)
91 Вызывает ei_declare_aligned_stack_constructed_variable(StorageIndex, pattern, size, 0)
92 Вызывает ei_declare_aligned_stack_constructed_variable(StorageIndex, tags, size, 0)
94 Объявляет — bool ok = true;
95 Вызывает m_diag.resize(DoLDLT ? size : 0)
97 Цикл — for(StorageIndex k = 0; k < size; ++k)
100   Записывает в y[k] значение Scalar(0)
101   Объявляет — StorageIndex top = size;
102   Записывает в tags[k] значение k
103   Записывает в m_nonZerosPerCol[k] значение 0
104   Цикл — for(typename CholMatrixType::InnerIterator it(ap,k); it; ++it)
106     Объявляет — StorageIndex i = it.index();
107     Если (i <= k)
109       Обновляет y[i] операцией += с numext::conj(it.value())
110       Объявляет — Index len;
111       Цикл — for(len = 0; tags[i] != k; i = m_parent[i])
113         Записывает в pattern[len++] значение i
114         Записывает в tags[i] значение k
116       Цикл с условием — while(len > 0)
117         Записывает в pattern[--top] значение pattern[--len]
123   Объявляет — RealScalar d = numext::real(y[k]) * m_shiftScale + m_shiftOffset;
124   Записывает в y[k] значение Scalar(0)
125   Цикл — for(; top < size; ++top)
127     Объявляет — Index i = pattern[top];
128     Объявляет — Scalar yi = y[i];
129     Записывает в y[i] значение Scalar(0)
132     Объявляет — Scalar l_ki;
133     Если (DoLDLT)
134       Записывает в l_ki значение yi / numext::real(m_diag[i])
135     Иначе
136       Записывает в yi значение l_ki = yi / Lx[Lp[i]]
138     Объявляет — Index p2 = Lp[i] + m_nonZerosPerCol[i];
139     Объявляет — Index p;
140     Цикл — for(p = Lp[i] + (DoLDLT ? 0 : 1); p < p2; ++p)
141       Обновляет y[Li[p]] операцией -= с numext::conj(Lx[p]) * yi
142     Обновляет d операцией -= с numext::real(l_ki * numext::conj(yi))
143     Записывает в Li[p] значение k
144     Записывает в Lx[p] значение l_ki
145     Операция — ++m_nonZerosPerCol[i]
147   Если (DoLDLT)
149     Записывает в m_diag[k] значение d
150     Если (d == RealScalar(0))
152       Записывает в ok значение false
153       Выходит из ближайшего цикла или switch — break;
156   Иначе
158     Объявляет — Index p = Lp[k] + m_nonZerosPerCol[k]++;
159     Записывает в Li[p] значение k
160     Если (d <= RealScalar(0))
161       Записывает в ok значение false
162       Выходит из ближайшего цикла или switch — break;
164     Записывает в Lx[p] значение sqrt(d)
168 Записывает в m_info значение ok ? Success : NumericalIssue
169 Записывает в m_factorizationIsOk значение true
```

<a id="sym-1797573"></a>

## Eigen::internal::AmbiVector::AmbiVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 30 · function

```
Eigen::internal::AmbiVector::AmbiVector(Index size)
```

AST · строки 30–34

```
31 Инициализирует — : m_buffer(0), m_zero(0), m_size(0), m_end(0), m_allocatedSize(0), m_allocatedElements(0), m_mode(-1)
33 Вызывает resize(size)
```

<a id="sym-1797574"></a>

## Eigen::internal::AmbiVector::init

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 36 · prototype

```
void Eigen::internal::AmbiVector::init(double estimatedDensity)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797589)

<a id="sym-1797575"></a>

## Eigen::internal::AmbiVector::init

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 37 · prototype

```
void Eigen::internal::AmbiVector::init(int mode)
```

[Разбор связанной реализации](symbols-1798.md#sym-1797590)

<a id="sym-1797576"></a>

## Eigen::internal::AmbiVector::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 39 · prototype

```
Index Eigen::internal::AmbiVector::nonZeros() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797588)

<a id="sym-1797577"></a>

## Eigen::internal::AmbiVector::setBounds

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 42 · function

```
void Eigen::internal::AmbiVector::setBounds(Index start,Index end)
```

AST · строки 42–42

```
42 Записывает в m_start значение convert_index(start)
42 Записывает в m_end значение convert_index(end)
```

<a id="sym-1797578"></a>

## Eigen::internal::AmbiVector::setZero

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 44 · prototype

```
void Eigen::internal::AmbiVector::setZero()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797592)

<a id="sym-1797579"></a>

## Eigen::internal::AmbiVector::restart

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 46 · prototype

```
void Eigen::internal::AmbiVector::restart()
```

[Разбор связанной реализации](symbols-1798.md#sym-1797591)

<a id="sym-1797580"></a>

## Eigen::internal::AmbiVector::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 47 · prototype

```
Scalar & Eigen::internal::AmbiVector::coeffRef(Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1797581"></a>

## Eigen::internal::AmbiVector::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 48 · prototype

```
Scalar & Eigen::internal::AmbiVector::coeff(Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1797582"></a>

## Eigen::internal::AmbiVector::~AmbiVector

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 52 · function

```
Eigen::internal::AmbiVector::~AmbiVector()
```

AST · строки 52–52

```
52 Операция — delete[] m_buffer
```

<a id="sym-1797583"></a>

## Eigen::internal::AmbiVector::resize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 54 · function

```
void Eigen::internal::AmbiVector::resize(Index size)
```

AST · строки 54–59

```
56 Если (m_allocatedSize < size)
57   Вызывает reallocate(size)
58 Записывает в m_size значение convert_index(size)
```

<a id="sym-1797584"></a>

## Eigen::internal::AmbiVector::size

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 61 · function

```
StorageIndex Eigen::internal::AmbiVector::size() const
```

AST · строки 61–61

```
61 Возвращает m_size
```

<a id="sym-1797585"></a>

## Eigen::internal::AmbiVector::convert_index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 64 · function

```
StorageIndex Eigen::internal::AmbiVector::convert_index(Index idx)
```

AST · строки 64–67

```
66 Возвращает internal::convert_index<StorageIndex>(idx)
```

<a id="sym-1797586"></a>

## Eigen::internal::AmbiVector::reallocate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 69 · function

```
void Eigen::internal::AmbiVector::reallocate(Index size)
```

AST · строки 69–88

```
73 Операция — delete[] m_buffer
74 Если (size<1000)
76   Объявляет — Index allocSize = (size * sizeof(ListEl) + sizeof(Scalar) - 1)/sizeof(Scalar);
77   Записывает в m_allocatedElements значение convert_index((allocSize*sizeof(Scalar))/sizeof(ListEl))
78   Записывает в m_buffer значение new Scalar[allocSize]
80 Иначе
82   Записывает в m_allocatedElements значение convert_index((size*sizeof(Scalar))/sizeof(ListEl))
83   Записывает в m_buffer значение new Scalar[size]
85 Записывает в m_size значение convert_index(size)
86 Записывает в m_start значение 0
87 Записывает в m_end значение m_size
```

<a id="sym-1797587"></a>

## Eigen::internal::AmbiVector::reallocateSparse

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 90 · function

```
void Eigen::internal::AmbiVector::reallocateSparse()
```

AST · строки 90–100

```
92 Объявляет — Index copyElements = m_allocatedElements;
93 Записывает в m_allocatedElements значение (std::min)(StorageIndex(m_allocatedElements*1.5),m_size)
94 Объявляет — Index allocSize = m_allocatedElements * sizeof(ListEl);
95 Записывает в allocSize значение (allocSize + sizeof(Scalar) - 1)/sizeof(Scalar)
96 Объявляет — Scalar* newBuffer = new Scalar[allocSize];
97 Вызывает std::memcpy(newBuffer, m_buffer, copyElements * sizeof(ListEl))
98 Операция — delete[] m_buffer
99 Записывает в m_buffer значение newBuffer
```

<a id="sym-1797588"></a>

## Eigen::internal::AmbiVector::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 129 · function

```
Index Eigen::internal::AmbiVector::nonZeros() const
```

AST · строки 129–135

```
131 Если (m_mode==IsSparse)
132   Возвращает m_llSize
133 Иначе
134   Возвращает m_end - m_start
```

<a id="sym-1797589"></a>

## Eigen::internal::AmbiVector::init

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 138 · function

```
void Eigen::internal::AmbiVector::init(double estimatedDensity)
```

AST · строки 138–144

```
140 Если (estimatedDensity>0.1)
141   Вызывает init(IsDense)
142 Иначе
143   Вызывает init(IsSparse)
```

<a id="sym-1797590"></a>

## Eigen::internal::AmbiVector::init

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 147 · function

```
void Eigen::internal::AmbiVector::init(int mode)
```

AST · строки 147–156

```
149 Записывает в m_mode значение mode
153 Записывает в m_llSize значение 0
154 Записывает в m_llStart значение -1
```

<a id="sym-1797591"></a>

## Eigen::internal::AmbiVector::restart

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 164 · function

```
void Eigen::internal::AmbiVector::restart()
```

Выполняет присваивание m_llCurrent из m_llStart. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в m_llCurrent значение m_llStart
```

<a id="sym-1797592"></a>

## Eigen::internal::AmbiVector::setZero

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 171 · function

```
void Eigen::internal::AmbiVector::setZero()
```

AST · строки 171–184

```
173 Если (m_mode==IsDense)
175   Цикл — for (Index i=m_start; i<m_end; ++i)
176     Записывает в m_buffer[i] значение Scalar(0)
178 Иначе
180   Вызывает eigen_assert(m_mode==IsSparse)
181   Записывает в m_llSize значение 0
182   Записывает в m_llStart значение -1
```

<a id="sym-1797593"></a>

## Eigen::internal::AmbiVector::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 187 · function

```
_Scalar & Eigen::internal::AmbiVector::coeffRef(Index i)
```

Границы Ctags с фрагментами · строки 187–253

```
189 Если (m_mode==IsDense)
190   Возвращает m_buffer[i]
191 Иначе
193   Операция — ListEl* EIGEN_RESTRICT llElements = reinterpret_cast<ListEl*>(m_buffer)
195   Вызывает eigen_assert(m_mode==IsSparse)
196   Если (m_llSize==0)
199     Записывает в m_llStart значение 0
200     Записывает в m_llCurrent значение 0
201     Операция — ++m_llSize
202     Записывает в llElements[0].value значение Scalar(0)
203     Записывает в llElements[0].index значение convert_index(i)
204     Записывает в llElements[0].next значение -1
205     Возвращает llElements[0].value
207   Иначе
207     Если (i<llElements[m_llStart].index)
210       Объявляет — ListEl& el = llElements[m_llSize];
211       Записывает в el.value значение Scalar(0)
212       Записывает в el.index значение convert_index(i)
213       Записывает в el.next значение m_llStart
214       Записывает в m_llStart значение m_llSize
215       Операция — ++m_llSize
216       Записывает в m_llCurrent значение m_llStart
217       Возвращает el.value
219     Иначе
221       Объявляет — StorageIndex nextel = llElements[m_llCurrent].next;
222       Вызывает eigen_assert(i>=llElements[m_llCurrent].index && "you must call restart() before inserting an element with lower or equal index")
223       Цикл с условием — while (nextel >= 0 && llElements[nextel].index<=i)
225         Записывает в m_llCurrent значение nextel
226         Записывает в nextel значение llElements[nextel].next
229       Если (llElements[m_llCurrent].index==i)
232         Возвращает llElements[m_llCurrent].value
234       Иначе
236         Если (m_llSize>=m_allocatedElements)
238           Вызывает reallocateSparse()
239           Записывает в llElements значение reinterpret_cast<ListEl*>(m_buffer)
241         Вызывает eigen_internal_assert(m_llSize<m_allocatedElements && "internal error: overflow in sparse mode")
243         Объявляет — ListEl& el = llElements[m_llSize];
244         Записывает в el.value значение Scalar(0)
245         Записывает в el.index значение convert_index(i)
246         Записывает в el.next значение llElements[m_llCurrent].next
247         Записывает в llElements[m_llCurrent].next значение m_llSize
248         Операция — ++m_llSize
249         Возвращает el.value
```

<a id="sym-1797594"></a>

## Eigen::internal::AmbiVector::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 256 · function

```
_Scalar & Eigen::internal::AmbiVector::coeff(Index i)
```

Границы Ctags с фрагментами · строки 256–280

```
258 Если (m_mode==IsDense)
259   Возвращает m_buffer[i]
260 Иначе
262   Операция — ListEl* EIGEN_RESTRICT llElements = reinterpret_cast<ListEl*>(m_buffer)
263   Вызывает eigen_assert(m_mode==IsSparse)
264   Если ((m_llSize==0) || (i<llElements[m_llStart].index))
266     Возвращает m_zero
268   Иначе
270     Объявляет — Index elid = m_llStart;
271     Цикл с условием — while (elid >= 0 && llElements[elid].index<i)
272       Записывает в elid значение llElements[elid].next
274     Если (llElements[elid].index==i)
275       Возвращает llElements[m_llCurrent].value
276     Иначе
277       Возвращает m_zero
```

<a id="sym-1797595"></a>

## Eigen::internal::AmbiVector::Iterator::Iterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 296 · function

```
Eigen::internal::AmbiVector::Iterator::Iterator(const AmbiVector & vec,const RealScalar & epsilon=0)
```

AST с фрагментами · строки 296–326

```
297 Инициализирует — : m_vector(vec)
299 Объявляет — using std::abs;
300 Записывает в m_epsilon значение epsilon
301 Записывает в m_isDense значение m_vector.m_mode==IsDense
302 Если (m_isDense)
304   Записывает в m_currentEl значение 0
305   Записывает в m_cachedValue значение 0
306   Записывает в m_cachedIndex значение m_vector.m_start-1
307   Операция — ++(*this)
309 Иначе
311   Операция — ListEl* EIGEN_RESTRICT llElements = reinterpret_cast<ListEl*>(m_vector.m_buffer)
312   Записывает в m_currentEl значение m_vector.m_llStart
313   Цикл с условием — while (m_currentEl>=0 && abs(llElements[m_currentEl].value)<=m_epsilon)
314     Записывает в m_currentEl значение llElements[m_currentEl].next
315   Если (m_currentEl<0)
317     Записывает в m_cachedValue значение 0
318     Записывает в m_cachedIndex значение -1
320   Иначе
322     Записывает в m_cachedIndex значение llElements[m_currentEl].index
323     Записывает в m_cachedValue значение llElements[m_currentEl].value
```

<a id="sym-1797596"></a>

## Eigen::internal::AmbiVector::Iterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 328 · function

```
StorageIndex Eigen::internal::AmbiVector::Iterator::index() const
```

AST · строки 328–328

```
328 Возвращает m_cachedIndex
```

<a id="sym-1797597"></a>

## Eigen::internal::AmbiVector::Iterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 329 · function

```
Scalar Eigen::internal::AmbiVector::Iterator::value() const
```

AST · строки 329–329

```
329 Возвращает m_cachedValue
```

<a id="sym-1797598"></a>

## Eigen::internal::AmbiVector::Iterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 331 · function

```
Eigen::internal::AmbiVector::Iterator::operator bool() const
```

Результат определяет оператор >= для левого операнда m_cachedIndex и правого операнда 0.

Границы Ctags · строки 331–331

```
331 Возвращает m_cachedIndex>=0
```

<a id="sym-1797599"></a>

## Eigen::internal::AmbiVector::Iterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/AmbiVector.h, строка 333 · function

```
Iterator & Eigen::internal::AmbiVector::Iterator::operator ++()
```

Границы Ctags с фрагментами · строки 333–363

```
335 Объявляет — using std::abs;
336 Если (m_isDense)
338   Тело цикла — do
339     Операция — ++m_cachedIndex
338   Условие продолжения — (m_cachedIndex<m_vector.m_end && abs(m_vector.m_buffer[m_cachedIndex])<=m_epsilon)
341   Если (m_cachedIndex<m_vector.m_end)
342     Записывает в m_cachedValue значение m_vector.m_buffer[m_cachedIndex]
343   Иначе
344     Записывает в m_cachedIndex значение -1
346 Иначе
348   Операция — ListEl* EIGEN_RESTRICT llElements = reinterpret_cast<ListEl*>(m_vector.m_buffer)
349   Тело цикла — do
350     Записывает в m_currentEl значение llElements[m_currentEl].next
349   Условие продолжения — (m_currentEl>=0 && abs(llElements[m_currentEl].value)<=m_epsilon)
352   Если (m_currentEl<0)
354     Записывает в m_cachedIndex значение -1
356   Иначе
358     Записывает в m_cachedIndex значение llElements[m_currentEl].index
359     Записывает в m_cachedValue значение llElements[m_currentEl].value
362 Возвращает *this
```

<a id="sym-1797600"></a>

## Eigen::internal::CompressedStorage::CompressedStorage

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 35 · function

```
Eigen::internal::CompressedStorage::CompressedStorage()
```

AST · строки 35–37

```
36 Инициализирует — : m_values(0), m_indices(0), m_size(0), m_allocatedSize(0)
37 Пустое тело функции.
```

<a id="sym-1797601"></a>

## Eigen::internal::CompressedStorage::CompressedStorage

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 39 · function

```
Eigen::internal::CompressedStorage::CompressedStorage(Index size)
```

AST · строки 39–43

```
40 Инициализирует — : m_values(0), m_indices(0), m_size(0), m_allocatedSize(0)
42 Вызывает resize(size)
```

<a id="sym-1797602"></a>

## Eigen::internal::CompressedStorage::CompressedStorage

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 45 · function

```
Eigen::internal::CompressedStorage::CompressedStorage(const CompressedStorage & other)
```

AST · строки 45–49

```
46 Инициализирует — : m_values(0), m_indices(0), m_size(0), m_allocatedSize(0)
48 Записывает в *this значение other
```

<a id="sym-1797603"></a>

## Eigen::internal::CompressedStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 51 · function

```
CompressedStorage & Eigen::internal::CompressedStorage::operator =(const CompressedStorage & other)
```

Границы Ctags · строки 51–60

```
53 Вызывает resize(other.size())
54 Если (other.size()>0)
56   Вызывает internal::smart_copy(other.m_values, other.m_values + m_size, m_values)
57   Вызывает internal::smart_copy(other.m_indices, other.m_indices + m_size, m_indices)
59 Возвращает *this
```

<a id="sym-1797604"></a>

## Eigen::internal::CompressedStorage::swap

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 62 · function

```
void Eigen::internal::CompressedStorage::swap(CompressedStorage & other)
```

AST · строки 62–68

```
64 Вызывает std::swap(m_values, other.m_values)
65 Вызывает std::swap(m_indices, other.m_indices)
66 Вызывает std::swap(m_size, other.m_size)
67 Вызывает std::swap(m_allocatedSize, other.m_allocatedSize)
```

<a id="sym-1797605"></a>

## Eigen::internal::CompressedStorage::~CompressedStorage

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 70 · function

```
Eigen::internal::CompressedStorage::~CompressedStorage()
```

AST · строки 70–74

```
72 Операция — delete[] m_values
73 Операция — delete[] m_indices
```

<a id="sym-1797606"></a>

## Eigen::internal::CompressedStorage::reserve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 76 · function

```
void Eigen::internal::CompressedStorage::reserve(Index size)
```

AST · строки 76–81

```
78 Объявляет — Index newAllocatedSize = m_size + size;
79 Если (newAllocatedSize > m_allocatedSize)
80   Вызывает reallocate(newAllocatedSize)
```

<a id="sym-1797607"></a>

## Eigen::internal::CompressedStorage::squeeze

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 83 · function

```
void Eigen::internal::CompressedStorage::squeeze()
```

AST · строки 83–87

```
85 Если (m_allocatedSize>m_size)
86   Вызывает reallocate(m_size)
```

<a id="sym-1797608"></a>

## Eigen::internal::CompressedStorage::resize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 89 · function

```
void Eigen::internal::CompressedStorage::resize(Index size,double reserveSizeFactor=0)
```

AST · строки 89–99

```
91 Если (m_allocatedSize<size)
93   Объявляет — Index realloc_size = (std::min<Index>)(NumTraits<StorageIndex>::highest(), size + Index(reserveSizeFactor*double(size)));
94   Если (realloc_size<size)
95     Вызывает internal::throw_std_bad_alloc()
96   Вызывает reallocate(realloc_size)
98 Записывает в m_size значение size
```

<a id="sym-1797609"></a>

## Eigen::internal::CompressedStorage::append

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 101 · function

```
void Eigen::internal::CompressedStorage::append(const Scalar & v,Index i)
```

AST · строки 101–107

```
103 Объявляет — Index id = m_size;
104 Вызывает resize(m_size+1, 1)
105 Записывает в m_values[id] значение v
106 Записывает в m_indices[id] значение internal::convert_index<StorageIndex>(i)
```

<a id="sym-1797610"></a>

## Eigen::internal::CompressedStorage::size

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 109 · function

```
Index Eigen::internal::CompressedStorage::size() const
```

AST · строки 109–109

```
109 Возвращает m_size
```

<a id="sym-1797611"></a>

## Eigen::internal::CompressedStorage::allocatedSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 110 · function

```
Index Eigen::internal::CompressedStorage::allocatedSize() const
```

AST · строки 110–110

```
110 Возвращает m_allocatedSize
```

<a id="sym-1797612"></a>

## Eigen::internal::CompressedStorage::clear

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 111 · function

```
void Eigen::internal::CompressedStorage::clear()
```

Выполняет присваивание m_size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в m_size значение 0
```

<a id="sym-1797613"></a>

## Eigen::internal::CompressedStorage::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 113 · function

```
const Scalar * Eigen::internal::CompressedStorage::valuePtr() const
```

AST · строки 113–113

```
113 Возвращает m_values
```

<a id="sym-1797614"></a>

## Eigen::internal::CompressedStorage::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 114 · function

```
Scalar * Eigen::internal::CompressedStorage::valuePtr()
```

AST · строки 114–114

```
114 Возвращает m_values
```

<a id="sym-1797615"></a>

## Eigen::internal::CompressedStorage::indexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 115 · function

```
const StorageIndex * Eigen::internal::CompressedStorage::indexPtr() const
```

AST · строки 115–115

```
115 Возвращает m_indices
```

<a id="sym-1797616"></a>

## Eigen::internal::CompressedStorage::indexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 116 · function

```
StorageIndex * Eigen::internal::CompressedStorage::indexPtr()
```

AST · строки 116–116

```
116 Возвращает m_indices
```

<a id="sym-1797617"></a>

## Eigen::internal::CompressedStorage::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 118 · function

```
Scalar & Eigen::internal::CompressedStorage::value(Index i)
```

Границы Ctags · строки 118–118

```
118 Вызывает eigen_internal_assert(m_values!=0)
118 Возвращает m_values[i]
```

<a id="sym-1797618"></a>

## Eigen::internal::CompressedStorage::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 119 · function

```
const Scalar & Eigen::internal::CompressedStorage::value(Index i) const
```

Границы Ctags · строки 119–119

```
119 Вызывает eigen_internal_assert(m_values!=0)
119 Возвращает m_values[i]
```

<a id="sym-1797619"></a>

## Eigen::internal::CompressedStorage::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 121 · function

```
StorageIndex & Eigen::internal::CompressedStorage::index(Index i)
```

Границы Ctags · строки 121–121

```
121 Вызывает eigen_internal_assert(m_indices!=0)
121 Возвращает m_indices[i]
```

<a id="sym-1797620"></a>

## Eigen::internal::CompressedStorage::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 122 · function

```
const StorageIndex & Eigen::internal::CompressedStorage::index(Index i) const
```

Границы Ctags · строки 122–122

```
122 Вызывает eigen_internal_assert(m_indices!=0)
122 Возвращает m_indices[i]
```

<a id="sym-1797621"></a>

## Eigen::internal::CompressedStorage::searchLowerIndex

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 125 · function

```
Index Eigen::internal::CompressedStorage::searchLowerIndex(Index key) const
```

Возвращает результат searchLowerIndex с аргументами 0, m_size, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает searchLowerIndex(0, m_size, key)
```

<a id="sym-1797622"></a>

## Eigen::internal::CompressedStorage::searchLowerIndex

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 131 · function

```
Index Eigen::internal::CompressedStorage::searchLowerIndex(Index start,Index end,Index key) const
```

AST · строки 131–142

```
133 Цикл с условием — while(end>start)
135   Объявляет — Index mid = (end+start)>>1;
136   Если (m_indices[mid]<key)
137     Записывает в start значение mid+1
138   Иначе
139     Записывает в end значение mid
141 Возвращает start
```

<a id="sym-1797623"></a>

## Eigen::internal::CompressedStorage::at

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 146 · function

```
Scalar Eigen::internal::CompressedStorage::at(Index key,const Scalar & defaultValue=Scalar (0)) const
```

AST · строки 146–156

```
148 Если (m_size==0)
149   Возвращает defaultValue
150 Иначе
150   Если (key==m_indices[m_size-1])
151     Возвращает m_values[m_size-1]
154 Объявляет — const Index id = searchLowerIndex(0,m_size-1,key);
155 Возвращает ((id<m_size) && (m_indices[id]==key)) ? m_values[id] : defaultValue
```

<a id="sym-1797624"></a>

## Eigen::internal::CompressedStorage::atInRange

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 159 · function

```
Scalar Eigen::internal::CompressedStorage::atInRange(Index start,Index end,Index key,const Scalar & defaultValue=Scalar (0)) const
```

AST · строки 159–169

```
161 Если (start>=end)
162   Возвращает defaultValue
163 Иначе
163   Если (end>start && key==m_indices[end-1])
164     Возвращает m_values[end-1]
167 Объявляет — const Index id = searchLowerIndex(start,end-1,key);
168 Возвращает ((id<end) && (m_indices[id]==key)) ? m_values[id] : defaultValue
```

<a id="sym-1797625"></a>

## Eigen::internal::CompressedStorage::atWithInsertion

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 174 · function

```
Scalar & Eigen::internal::CompressedStorage::atWithInsertion(Index key,const Scalar & defaultValue=Scalar (0))
```

Границы Ctags · строки 174–208

```
176 Объявляет — Index id = searchLowerIndex(0,m_size,key);
177 Если (id>=m_size || m_indices[id]!=key)
179   Если (m_allocatedSize<m_size+1)
181     Записывает в m_allocatedSize значение 2*(m_size+1)
182     Объявляет — internal::scoped_array<Scalar> newValues(m_allocatedSize);
183     Объявляет — internal::scoped_array<StorageIndex> newIndices(m_allocatedSize);
186     Вызывает internal::smart_copy(m_values, m_values +id, newValues.ptr())
187     Вызывает internal::smart_copy(m_indices, m_indices+id, newIndices.ptr())
190     Если (m_size>id)
192       Вызывает internal::smart_copy(m_values +id, m_values +m_size, newValues.ptr() +id+1)
193       Вызывает internal::smart_copy(m_indices+id, m_indices+m_size, newIndices.ptr()+id+1)
195     Вызывает std::swap(m_values,newValues.ptr())
196     Вызывает std::swap(m_indices,newIndices.ptr())
198   Иначе
198     Если (m_size>id)
200       Вызывает internal::smart_memmove(m_values +id, m_values +m_size, m_values +id+1)
201       Вызывает internal::smart_memmove(m_indices+id, m_indices+m_size, m_indices+id+1)
203   Операция — m_size++
204   Записывает в m_indices[id] значение internal::convert_index<StorageIndex>(key)
205   Записывает в m_values[id] значение defaultValue
207 Возвращает m_values[id]
```

<a id="sym-1797626"></a>

## Eigen::internal::CompressedStorage::moveChunk

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 210 · function

```
void Eigen::internal::CompressedStorage::moveChunk(Index from,Index to,Index chunkSize)
```

AST · строки 210–224

```
212 Вызывает eigen_internal_assert(to+chunkSize <= m_size)
213 Если (to>from && from+chunkSize>to)
216   Вызывает internal::smart_memmove(m_values+from, m_values+from+chunkSize, m_values+to)
217   Вызывает internal::smart_memmove(m_indices+from, m_indices+from+chunkSize, m_indices+to)
219 Иначе
221   Вызывает internal::smart_copy(m_values+from, m_values+from+chunkSize, m_values+to)
222   Вызывает internal::smart_copy(m_indices+from, m_indices+from+chunkSize, m_indices+to)
```

<a id="sym-1797627"></a>

## Eigen::internal::CompressedStorage::prune

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 226 · function

```
void Eigen::internal::CompressedStorage::prune(const Scalar & reference,const RealScalar & epsilon=NumTraits<RealScalar>::dummy_precision ())
```

AST · строки 226–240

```
228 Объявляет — Index k = 0;
229 Объявляет — Index n = size();
230 Цикл — for (Index i=0; i<n; ++i)
232   Если (!internal::isMuchSmallerThan(value(i), reference, epsilon))
234     Записывает в value(k) значение value(i)
235     Записывает в index(k) значение index(i)
236     Операция — ++k
239 Вызывает resize(k,0)
```

<a id="sym-1797628"></a>

## Eigen::internal::CompressedStorage::reallocate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/CompressedStorage.h, строка 244 · function

```
void Eigen::internal::CompressedStorage::reallocate(Index size)
```

AST с фрагментами · строки 244–260

```
246 Ветка препроцессора — #ifdef EIGEN_SPARSE_COMPRESSED_STORAGE_REALLOCATE_PLUGIN
247   Операция — EIGEN_SPARSE_COMPRESSED_STORAGE_REALLOCATE_PLUGIN
249 Вызывает eigen_internal_assert(size!=m_allocatedSize)
250 Объявляет — internal::scoped_array<Scalar> newValues(size);
251 Объявляет — internal::scoped_array<StorageIndex> newIndices(size);
252 Объявляет — Index copySize = (std::min)(size, m_size);
253 Если (copySize>0)
254   Вызывает internal::smart_copy(m_values, m_values+copySize, newValues.ptr())
255   Вызывает internal::smart_copy(m_indices, m_indices+copySize, newIndices.ptr())
257 Вызывает std::swap(m_values,newValues.ptr())
258 Вызывает std::swap(m_indices,newIndices.ptr())
259 Записывает в m_allocatedSize значение size
```

<a id="sym-1797629"></a>

## Eigen::internal::conservative_sparse_sparse_product_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 18 · function

```
void Eigen::internal::conservative_sparse_sparse_product_impl(const Lhs & lhs,const Rhs & rhs,ResultType & res,bool sortedInsertion=false)
```

AST с фрагментами · строки 18–120

```
20 Операция — typedef typename remove_all<Lhs>::type::Scalar LhsScalar;
21 Операция — typedef typename remove_all<Rhs>::type::Scalar RhsScalar;
22 Операция — typedef typename remove_all<ResultType>::type::Scalar ResScalar;
25 Объявляет — Index rows = lhs.innerSize();
26 Объявляет — Index cols = rhs.outerSize();
27 Вызывает eigen_assert(lhs.outerSize() == rhs.innerSize())
29 Вложенное определение — ei_declare_aligned_stack_constructed_variable(bool, mask, rows, 0);
73 Если (!sortedInsertion)
76   Цикл — for(Index k=0; k<nnz; ++k)
78     Объявляет — Index i = indices[k];
79     Записывает в res.insertBackByOuterInnerUnordered(j,i) значение values[i]
80     Записывает в mask[i] значение false
83 Иначе
86   Объявляет — const Index t200 = rows/11;
87   Объявляет — const Index t = (rows*100)/139;
95   Если ((nnz<200 && nnz<t200) || nnz * numext::log2(int(nnz)) < t)
97     Если (nnz>1)
97       Вызывает std::sort(indices,indices+nnz)
98     Цикл — for(Index k=0; k<nnz; ++k)
100       Объявляет — Index i = indices[k];
101       Записывает в res.insertBackByOuterInner(j,i) значение values[i]
102       Записывает в mask[i] значение false
105   Иначе
108     Цикл — for(Index i=0; i<rows; ++i)
110       Если (mask[i])
112         Записывает в mask[i] значение false
113         Записывает в res.insertBackByOuterInner(j,i) значение values[i]
```

<a id="sym-1797630"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 139 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 139–163

```
141 Операция — typedef SparseMatrix<typename ResultType::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorMatrix;
142 Операция — typedef SparseMatrix<typename ResultType::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorMatrixAux;
143 Операция — typedef typename sparse_eval<ColMajorMatrixAux,ResultType::RowsAtCompileTime,ResultType::ColsAtCompileTime,ColMajorMatrixAux::Flags>::type ColMajorMatrix;
148 Если (lhs.rows()>rhs.cols())
150   Объявляет — ColMajorMatrix resCol(lhs.rows(),rhs.cols());
152   Вызывает internal::conservative_sparse_sparse_product_impl<Lhs,Rhs,ColMajorMatrix>(lhs, rhs, resCol, true)
153   Записывает в res значение resCol.markAsRValue()
155 Иначе
157   Объявляет — ColMajorMatrixAux resCol(lhs.rows(),rhs.cols());
159   Вызывает internal::conservative_sparse_sparse_product_impl<Lhs,Rhs,ColMajorMatrixAux>(lhs, rhs, resCol, false)
160   Объявляет — RowMajorMatrix resRow(resCol);
161   Записывает в res значение resRow.markAsRValue()
```

<a id="sym-1797631"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 169 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 169–177

```
171 Операция — typedef SparseMatrix<typename Rhs::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorRhs;
172 Операция — typedef SparseMatrix<typename ResultType::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorRes;
173 Объявляет — RowMajorRhs rhsRow = rhs;
174 Объявляет — RowMajorRes resRow(lhs.rows(), rhs.cols());
175 Вызывает internal::conservative_sparse_sparse_product_impl<RowMajorRhs,Lhs,RowMajorRes>(rhsRow, lhs, resRow)
176 Записывает в res значение resRow
```

<a id="sym-1797632"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 183 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 183–191

```
185 Операция — typedef SparseMatrix<typename Lhs::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorLhs;
186 Операция — typedef SparseMatrix<typename ResultType::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorRes;
187 Объявляет — RowMajorLhs lhsRow = lhs;
188 Объявляет — RowMajorRes resRow(lhs.rows(), rhs.cols());
189 Вызывает internal::conservative_sparse_sparse_product_impl<Rhs,RowMajorLhs,RowMajorRes>(rhs, lhsRow, resRow)
190 Записывает в res значение resRow
```

<a id="sym-1797633"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 197 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 197–203

```
199 Операция — typedef SparseMatrix<typename ResultType::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorMatrix;
200 Объявляет — RowMajorMatrix resRow(lhs.rows(), rhs.cols());
201 Вызывает internal::conservative_sparse_sparse_product_impl<Rhs,Lhs,RowMajorMatrix>(rhs, lhs, resRow)
202 Записывает в res значение resRow
```

<a id="sym-1797634"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 212 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 212–218

```
214 Операция — typedef SparseMatrix<typename ResultType::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorMatrix;
215 Объявляет — ColMajorMatrix resCol(lhs.rows(), rhs.cols());
216 Вызывает internal::conservative_sparse_sparse_product_impl<Lhs,Rhs,ColMajorMatrix>(lhs, rhs, resCol)
217 Записывает в res значение resCol
```

<a id="sym-1797635"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 224 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 224–232

```
226 Операция — typedef SparseMatrix<typename Lhs::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorLhs;
227 Операция — typedef SparseMatrix<typename ResultType::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorRes;
228 Объявляет — ColMajorLhs lhsCol = lhs;
229 Объявляет — ColMajorRes resCol(lhs.rows(), rhs.cols());
230 Вызывает internal::conservative_sparse_sparse_product_impl<ColMajorLhs,Rhs,ColMajorRes>(lhsCol, rhs, resCol)
231 Записывает в res значение resCol
```

<a id="sym-1797636"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 238 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 238–246

```
240 Операция — typedef SparseMatrix<typename Rhs::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorRhs;
241 Операция — typedef SparseMatrix<typename ResultType::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorRes;
242 Объявляет — ColMajorRhs rhsCol = rhs;
243 Объявляет — ColMajorRes resCol(lhs.rows(), rhs.cols());
244 Вызывает internal::conservative_sparse_sparse_product_impl<Lhs,ColMajorRhs,ColMajorRes>(lhs, rhsCol, resCol)
245 Записывает в res значение resCol
```

<a id="sym-1797637"></a>

## Eigen::internal::conservative_sparse_sparse_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 252 · function

```
void Eigen::internal::conservative_sparse_sparse_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 252–261

```
254 Операция — typedef SparseMatrix<typename ResultType::Scalar,RowMajor,typename ResultType::StorageIndex> RowMajorMatrix;
255 Операция — typedef SparseMatrix<typename ResultType::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorMatrix;
256 Объявляет — RowMajorMatrix resRow(lhs.rows(),rhs.cols());
257 Вызывает internal::conservative_sparse_sparse_product_impl<Rhs,Lhs,RowMajorMatrix>(rhs, lhs, resRow)
259 Объявляет — ColMajorMatrix resCol(resRow);
260 Записывает в res значение resCol
```

<a id="sym-1797638"></a>

## Eigen::internal::sparse_sparse_to_dense_product_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 270 · function

```
void Eigen::internal::sparse_sparse_to_dense_product_impl(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 270–294

```
272 Операция — typedef typename remove_all<Lhs>::type::Scalar LhsScalar;
273 Операция — typedef typename remove_all<Rhs>::type::Scalar RhsScalar;
274 Объявляет — Index cols = rhs.outerSize();
275 Вызывает eigen_assert(lhs.outerSize() == rhs.innerSize())
277 Объявляет — evaluator<Lhs> lhsEval(lhs);
278 Объявляет — evaluator<Rhs> rhsEval(rhs);
280 Цикл — for (Index j=0; j<cols; ++j)
282   Цикл — for (typename evaluator<Rhs>::InnerIterator rhsIt(rhsEval, j); rhsIt; ++rhsIt)
284     Объявляет — RhsScalar y = rhsIt.value();
285     Объявляет — Index k = rhsIt.index();
286     Цикл — for (typename evaluator<Lhs>::InnerIterator lhsIt(lhsEval, k); lhsIt; ++lhsIt)
288       Объявляет — Index i = lhsIt.index();
289       Объявляет — LhsScalar x = lhsIt.value();
290       Обновляет res.coeffRef(i,j) операцией += с x * y
```

<a id="sym-1797639"></a>

## Eigen::internal::sparse_sparse_to_dense_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 309 · function

```
void Eigen::internal::sparse_sparse_to_dense_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 309–312

```
311 Вызывает internal::sparse_sparse_to_dense_product_impl<Lhs,Rhs,ResultType>(lhs, rhs, res)
```

<a id="sym-1797640"></a>

## Eigen::internal::sparse_sparse_to_dense_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 318 · function

```
void Eigen::internal::sparse_sparse_to_dense_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 318–323

```
320 Операция — typedef SparseMatrix<typename Lhs::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorLhs;
321 Объявляет — ColMajorLhs lhsCol(lhs);
322 Вызывает internal::sparse_sparse_to_dense_product_impl<ColMajorLhs,Rhs,ResultType>(lhsCol, rhs, res)
```

<a id="sym-1797641"></a>

## Eigen::internal::sparse_sparse_to_dense_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 329 · function

```
void Eigen::internal::sparse_sparse_to_dense_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 329–334

```
331 Операция — typedef SparseMatrix<typename Rhs::Scalar,ColMajor,typename ResultType::StorageIndex> ColMajorRhs;
332 Объявляет — ColMajorRhs rhsCol(rhs);
333 Вызывает internal::sparse_sparse_to_dense_product_impl<Lhs,ColMajorRhs,ResultType>(lhs, rhsCol, res)
```

<a id="sym-1797642"></a>

## Eigen::internal::sparse_sparse_to_dense_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/ConservativeSparseSparseProduct.h, строка 340 · function

```
void Eigen::internal::sparse_sparse_to_dense_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 340–344

```
342 Объявляет — Transpose<ResultType> trRes(res);
343 Вызывает internal::sparse_sparse_to_dense_product_impl<Rhs,Lhs,Transpose<ResultType> >(rhs, lhs, trRes)
```

<a id="sym-1797643"></a>

## Eigen::MappedSparseMatrix::MappedSparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/MappedSparseMatrix.h, строка 42 · function

```
Eigen::MappedSparseMatrix::MappedSparseMatrix(Index rows,Index cols,Index nnz,StorageIndex * outerIndexPtr,StorageIndex * innerIndexPtr,Scalar * valuePtr,StorageIndex * innerNonZeroPtr=0)
```

AST · строки 42–44

```
43 Инициализирует — : Base(rows, cols, nnz, outerIndexPtr, innerIndexPtr, valuePtr, innerNonZeroPtr)
44 Пустое тело функции.
```

<a id="sym-1797644"></a>

## Eigen::MappedSparseMatrix::~MappedSparseMatrix

Source/ThirdParty/Eigen/Eigen/src/SparseCore/MappedSparseMatrix.h, строка 47 · function

```
Eigen::MappedSparseMatrix::~MappedSparseMatrix()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1797645"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/MappedSparseMatrix.h, строка 59 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 59–59

```
59 Инициализирует — : Base()
59 Пустое тело функции.
```

<a id="sym-1797646"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/MappedSparseMatrix.h, строка 60 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 60–60

```
60 Инициализирует — : Base(mat)
60 Пустое тело функции.
```

<a id="sym-1797647"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 17 · function

```
Derived & Eigen::SparseMatrixBase::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 17–21

```
19 Вызывает internal::call_assignment_no_alias(derived(), other.derived())
20 Возвращает derived()
```

<a id="sym-1797648"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 25 · function

```
Derived & Eigen::SparseMatrixBase::operator =(const ReturnByValue<OtherDerived> & other)
```

Границы Ctags · строки 25–30

```
28 Вызывает other.evalTo(derived())
29 Возвращает derived()
```

<a id="sym-1797649"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 34 · function

```
Derived & Eigen::SparseMatrixBase::operator =(const SparseMatrixBase<OtherDerived> & other)
```

Границы Ctags · строки 34–40

```
37 Вызывает internal::Assignment<Derived,OtherDerived,internal::assign_op<Scalar,typename OtherDerived::Scalar> > ::run(derived(), other.derived(), internal::assign_op<Scalar,typename OtherDerived::Scalar>())
39 Возвращает derived()
```

<a id="sym-1797650"></a>

## Eigen::SparseMatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 43 · function

```
Derived & Eigen::SparseMatrixBase::operator =(const Derived & other)
```

Границы Ctags · строки 43–47

```
45 Вызывает internal::call_assignment_no_alias(derived(), other.derived())
46 Возвращает derived()
```

<a id="sym-1797651"></a>

## Eigen::internal::assign_sparse_to_sparse

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 71 · function

```
void Eigen::internal::assign_sparse_to_sparse(DstXprType & dst,const SrcXprType & src)
```

AST · строки 71–124

```
73 Операция — typedef typename DstXprType::Scalar Scalar;
74 Операция — typedef internal::evaluator<DstXprType> DstEvaluatorType;
75 Операция — typedef internal::evaluator<SrcXprType> SrcEvaluatorType;
77 Объявляет — SrcEvaluatorType srcEvaluator(src);
79 Объявляет — const bool transpose = (DstEvaluatorType::Flags & RowMajorBit) != (SrcEvaluatorType::Flags & RowMajorBit);
80 Объявляет — const Index outerEvaluationSize = (SrcEvaluatorType::Flags&RowMajorBit) ? src.rows() : src.cols();
81 Если ((!transpose) && src.isRValue())
84   Вызывает dst.resize(src.rows(), src.cols())
85   Вызывает dst.setZero()
86   Вызывает dst.reserve((std::min)(src.rows()*src.cols(), (std::max)(src.rows(),src.cols())*2))
87   Цикл — for (Index j=0; j<outerEvaluationSize; ++j)
89     Вызывает dst.startVec(j)
90     Цикл — for (typename SrcEvaluatorType::InnerIterator it(srcEvaluator, j); it; ++it)
92       Объявляет — Scalar v = it.value();
93       Записывает в dst.insertBackByOuterInner(j,it.index()) значение v
96   Вызывает dst.finalize()
98 Иначе
101   Вызывает eigen_assert(( ((internal::traits<DstXprType>::SupportedAccessPatterns & OuterRandomAccessPattern)==OuterRandomAccessPattern) || (!((DstEvaluatorType::Flags & RowMajorBit) != (SrcEvaluatorType::Flags & RowMajorBit)))) && "the transpose operation is supposed to be handled in SparseMatrix::operator=")
105   Операция — enum { Flip = (DstEvaluatorType::Flags & RowMajorBit) != (SrcEvaluatorType::Flags & RowMajorBit) }
108   Объявляет — DstXprType temp(src.rows(), src.cols());
110   Вызывает temp.reserve((std::min)(src.rows()*src.cols(), (std::max)(src.rows(),src.cols())*2))
111   Цикл — for (Index j=0; j<outerEvaluationSize; ++j)
113     Вызывает temp.startVec(j)
114     Цикл — for (typename SrcEvaluatorType::InnerIterator it(srcEvaluator, j); it; ++it)
116       Объявляет — Scalar v = it.value();
117       Записывает в temp.insertBackByOuterInner(Flip?it.index():j,Flip?j:it.index()) значение v
120   Вызывает temp.finalize()
122   Записывает в dst значение temp.markAsRValue()
```

<a id="sym-1797652"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 130 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 130–133

```
132 Вызывает assign_sparse_to_sparse(dst.derived(), src.derived())
```

<a id="sym-1797653"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 140 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const Functor & func)
```

AST · строки 140–153

```
142 Если (internal::is_same<Functor,internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> >::value)
143   Вызывает dst.setZero()
145 Объявляет — internal::evaluator<SrcXprType> srcEval(src);
146 Вызывает resize_if_allowed(dst, src, func)
147 Объявляет — internal::evaluator<DstXprType> dstEval(dst);
149 Объявляет — const Index outerEvaluationSize = (internal::evaluator<SrcXprType>::Flags&RowMajorBit) ? src.rows() : src.cols();
150 Цикл — for (Index j=0; j<outerEvaluationSize; ++j)
151   Цикл — for (typename internal::evaluator<SrcXprType>::InnerIterator i(srcEval,j); i; ++i)
152     Вызывает func.assignCoeff(dstEval.coeffRef(i.row(),i.col()), i.value())
```

<a id="sym-1797654"></a>

## Eigen::internal::assignment_from_dense_op_sparse::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 162 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::assignment_from_dense_op_sparse::run(DstXprType & dst,const SrcXprType & src,const InitialFunc &)
```

AST с фрагментами · строки 162–170

```
164 Ветка препроцессора — #ifdef EIGEN_SPARSE_ASSIGNMENT_FROM_DENSE_OP_SPARSE_PLUGIN
165   Операция — EIGEN_SPARSE_ASSIGNMENT_FROM_DENSE_OP_SPARSE_PLUGIN
168 Вызывает call_assignment_no_alias(dst, src.lhs(), Func1())
169 Вызывает call_assignment_no_alias(dst, src.rhs(), Func2())
```

<a id="sym-1797655"></a>

## Eigen::internal::assignment_from_dense_op_sparse::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 176 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::enable_if<internal::is_same<typename internal::evaluator_traits<Rhs>::Shape,DenseShape>::value>::type Eigen::internal::assignment_from_dense_op_sparse::run(DstXprType & dst,const CwiseBinaryOp<internal::scalar_sum_op<Scalar,Scalar>,const Lhs,const Rhs> & src,const internal::assign_op<typename DstXprType::Scalar,Scalar> &)
```

AST с фрагментами · строки 176–186

```
179 Ветка препроцессора — #ifdef EIGEN_SPARSE_ASSIGNMENT_FROM_SPARSE_ADD_DENSE_PLUGIN
180   Операция — EIGEN_SPARSE_ASSIGNMENT_FROM_SPARSE_ADD_DENSE_PLUGIN
184 Вызывает call_assignment_no_alias(dst, src.rhs(), Func1())
185 Вызывает call_assignment_no_alias(dst, src.lhs(), Func2())
```

<a id="sym-1797656"></a>

## Eigen::internal::assignment_from_dense_op_sparse::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::enable_if<internal::is_same<typename internal::evaluator_traits<Rhs>::Shape,DenseShape>::value>::type Eigen::internal::assignment_from_dense_op_sparse::run(DstXprType & dst,const CwiseBinaryOp<internal::scalar_difference_op<Scalar,Scalar>,const Lhs,const Rhs> & src,const internal::assign_op<typename DstXprType::Scalar,Scalar> &)
```

AST с фрагментами · строки 192–202

```
195 Ветка препроцессора — #ifdef EIGEN_SPARSE_ASSIGNMENT_FROM_SPARSE_SUB_DENSE_PLUGIN
196   Операция — EIGEN_SPARSE_ASSIGNMENT_FROM_SPARSE_SUB_DENSE_PLUGIN
200 Вызывает call_assignment_no_alias(dst, -src.rhs(), Func1())
201 Вызывает call_assignment_no_alias(dst, src.lhs(), add_assign_op<typename DstXprType::Scalar,typename Lhs::Scalar>())
```

<a id="sym-1797657"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 214 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE(assign_op,scalar_sum_op,add_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-495)

<a id="sym-1797658"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 215 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE(add_assign_op,scalar_sum_op,add_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-495)

<a id="sym-1797659"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 216 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE(sub_assign_op,scalar_sum_op,sub_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-495)

<a id="sym-1797660"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 218 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE(assign_op,scalar_difference_op,sub_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-495)

<a id="sym-1797661"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 219 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE(add_assign_op,scalar_difference_op,sub_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-495)

<a id="sym-1797662"></a>

## Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 220 · prototype

```
Eigen::internal::EIGEN_CATCH_ASSIGN_DENSE_OP_SPARSE(sub_assign_op,scalar_difference_op,add_assign_op)
```

[Одноимённые определения макроса](macros.md#macro-495)

<a id="sym-1797663"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 229 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 229–237

```
231 Объявляет — Index dstRows = src.rows();
232 Объявляет — Index dstCols = src.cols();
233 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
234   Вызывает dst.resize(dstRows, dstCols)
236 Вызывает src.dec()._solve_impl(src.rhs(), dst)
```

<a id="sym-1797664"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 251 · function

```
void Eigen::internal::Assignment::run(SparseMatrix<Scalar,Options,StorageIndex> & dst,const SrcXprType & src,const AssignFunc & func)
```

AST · строки 251–252

```
252 Вызывает dst.assignDiagonal(src.diagonal(), func)
```

<a id="sym-1797665"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 255 · function

```
void Eigen::internal::Assignment::run(SparseMatrixBase<DstDerived> & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 255–256

```
256 Записывает в dst.derived().diagonal() значение src.diagonal()
```

<a id="sym-1797666"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 259 · function

```
void Eigen::internal::Assignment::run(SparseMatrixBase<DstDerived> & dst,const SrcXprType & src,const internal::add_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 259–260

```
260 Обновляет dst.derived().diagonal() операцией += с src.diagonal()
```

<a id="sym-1797667"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseAssign.h, строка 263 · function

```
void Eigen::internal::Assignment::run(SparseMatrixBase<DstDerived> & dst,const SrcXprType & src,const internal::sub_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 263–264

```
264 Обновляет dst.derived().diagonal() операцией -= с src.diagonal()
```

<a id="sym-1797668"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 31 · function

```
BlockType Eigen::BlockImpl::BlockImpl(XprType & xpr,Index i)
```

AST · строки 31–33

```
32 Инициализирует — : m_matrix(xpr), m_outerStart(convert_index(i)), m_outerSize(OuterSize)
33 Пустое тело функции.
```

<a id="sym-1797669"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 35 · function

```
Eigen::BlockImpl::BlockImpl(XprType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 35–37

```
36 Инициализирует — : m_matrix(xpr), m_outerStart(convert_index(IsRowMajor ? startRow : startCol)), m_outerSize(convert_index(IsRowMajor ? blockRows : blockCols))
37 Пустое тело функции.
```

<a id="sym-1797670"></a>

## Eigen::BlockImpl::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 39 · function

```
EIGEN_STRONG_INLINE Index Eigen::BlockImpl::rows() const
```

AST · строки 39–39

```
39 Возвращает IsRowMajor ? m_outerSize.value() : m_matrix.rows()
```

<a id="sym-1797671"></a>

## Eigen::BlockImpl::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 40 · function

```
EIGEN_STRONG_INLINE Index Eigen::BlockImpl::cols() const
```

AST · строки 40–40

```
40 Возвращает IsRowMajor ? m_matrix.cols() : m_outerSize.value()
```

<a id="sym-1797672"></a>

## Eigen::BlockImpl::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 42 · function

```
Index Eigen::BlockImpl::nonZeros() const
```

AST · строки 42–52

```
44 Операция — typedef internal::evaluator<XprType> EvaluatorType;
45 Объявляет — EvaluatorType matEval(m_matrix);
46 Объявляет — Index nnz = 0;
47 Объявляет — Index end = m_outerStart + m_outerSize.value();
48 Цикл — for(Index j=m_outerStart; j<end; ++j)
49   Цикл — for(typename EvaluatorType::InnerIterator it(matEval, j); it; ++it)
50     Операция — ++nnz
51 Возвращает nnz
```

<a id="sym-1797673"></a>

## Eigen::BlockImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 54 · function

```
const Scalar Eigen::BlockImpl::coeff(Index row,Index col) const
```

AST · строки 54–57

```
56 Возвращает m_matrix.coeff(row + (IsRowMajor ? m_outerStart : 0), col + (IsRowMajor ? 0 : m_outerStart))
```

<a id="sym-1797674"></a>

## Eigen::BlockImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 59 · function

```
const Scalar Eigen::BlockImpl::coeff(Index index) const
```

Возвращает результат m_matrix.coeff с аргументами IsRowMajor ? m_outerStart : index, IsRowMajor ? index : m_outerStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает m_matrix.coeff(IsRowMajor ? m_outerStart : index, IsRowMajor ? index : m_outerStart)
```

<a id="sym-1797675"></a>

## Eigen::BlockImpl::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 64 · function

```
const XprType & Eigen::BlockImpl::nestedExpression() const
```

Границы Ctags · строки 64–64

```
64 Возвращает m_matrix
```

<a id="sym-1797676"></a>

## Eigen::BlockImpl::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 65 · function

```
XprType & Eigen::BlockImpl::nestedExpression()
```

Границы Ctags · строки 65–65

```
65 Возвращает m_matrix
```

<a id="sym-1797677"></a>

## Eigen::BlockImpl::startRow

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 66 · function

```
Index Eigen::BlockImpl::startRow() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_outerStart, при ложном — 0.

AST · строки 66–66

```
66 Возвращает IsRowMajor ? m_outerStart : 0
```

<a id="sym-1797678"></a>

## Eigen::BlockImpl::startCol

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 67 · function

```
Index Eigen::BlockImpl::startCol() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется 0, при ложном — m_outerStart.

AST · строки 67–67

```
67 Возвращает IsRowMajor ? 0 : m_outerStart
```

<a id="sym-1797679"></a>

## Eigen::BlockImpl::blockRows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 68 · function

```
Index Eigen::BlockImpl::blockRows() const
```

AST · строки 68–68

```
68 Возвращает IsRowMajor ? m_outerSize.value() : m_matrix.rows()
```

<a id="sym-1797680"></a>

## Eigen::BlockImpl::blockCols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 69 · function

```
Index Eigen::BlockImpl::blockCols() const
```

AST · строки 69–69

```
69 Возвращает IsRowMajor ? m_matrix.cols() : m_outerSize.value()
```

<a id="sym-1797681"></a>

## Eigen::BlockImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 81 · function

```
BlockImpl & Eigen::BlockImpl::operator =(const T &)
```

Границы Ctags · строки 81–85

```
83 Вызывает EIGEN_STATIC_ASSERT(sizeof(T)==0, THIS_SPARSE_BLOCK_SUBEXPRESSION_IS_READ_ONLY)
84 Возвращает *this
```

<a id="sym-1797682"></a>

## Eigen::internal::sparse_matrix_block_impl::sparse_matrix_block_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 111 · function

```
Eigen::internal::sparse_matrix_block_impl::sparse_matrix_block_impl(SparseMatrixType & xpr,Index i)
```

AST · строки 111–113

```
112 Инициализирует — : m_matrix(xpr), m_outerStart(convert_index(i)), m_outerSize(OuterSize)
113 Пустое тело функции.
```

<a id="sym-1797683"></a>

## Eigen::internal::sparse_matrix_block_impl::sparse_matrix_block_impl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 115 · function

```
Eigen::internal::sparse_matrix_block_impl::sparse_matrix_block_impl(SparseMatrixType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 115–117

```
116 Инициализирует — : m_matrix(xpr), m_outerStart(convert_index(IsRowMajor ? startRow : startCol)), m_outerSize(convert_index(IsRowMajor ? blockRows : blockCols))
117 Пустое тело функции.
```

<a id="sym-1797684"></a>

## Eigen::internal::sparse_matrix_block_impl::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 120 · function

```
BlockType & Eigen::internal::sparse_matrix_block_impl::operator =(const SparseMatrixBase<OtherDerived> & other)
```

Границы Ctags · строки 120–212

```
122 Операция — typedef typename internal::remove_all<typename SparseMatrixType::Nested>::type _NestedMatrixType;
123 Объявляет — _NestedMatrixType& matrix = m_matrix;
128 Объявляет — Ref<const SparseMatrix<Scalar, IsRowMajor ? RowMajor : ColMajor, StorageIndex> > tmp(other.derived());
129 Вызывает eigen_internal_assert(tmp.outerSize()==m_outerSize.value())
132 Объявляет — Index nnz = tmp.nonZeros();
133 Объявляет — Index start = m_outerStart==0 ? 0 : m_matrix.outerIndexPtr()[m_outerStart];
134 Объявляет — Index end = m_matrix.outerIndexPtr()[m_outerStart+m_outerSize.value()];
135 Объявляет — Index block_size = end - start;
136 Объявляет — Index tail_size = m_matrix.outerIndexPtr()[m_matrix.outerSize()] - end;
138 Объявляет — Index free_size = m_matrix.isCompressed() ? Index(matrix.data().allocatedSize()) + block_size : block_size;
142 Объявляет — Index tmp_start = tmp.outerIndexPtr()[0];
144 Объявляет — bool update_trailing_pointers = false;
145 Если (nnz>free_size)
148   Объявляет — typename SparseMatrixType::Storage newdata(m_matrix.data().allocatedSize() - block_size + nnz);
150   Вызывает internal::smart_copy(m_matrix.valuePtr(), m_matrix.valuePtr() + start, newdata.valuePtr())
151   Вызывает internal::smart_copy(m_matrix.innerIndexPtr(), m_matrix.innerIndexPtr() + start, newdata.indexPtr())
153   Вызывает internal::smart_copy(tmp.valuePtr() + tmp_start, tmp.valuePtr() + tmp_start + nnz, newdata.valuePtr() + start)
154   Вызывает internal::smart_copy(tmp.innerIndexPtr() + tmp_start, tmp.innerIndexPtr() + tmp_start + nnz, newdata.indexPtr() + start)
156   Вызывает internal::smart_copy(matrix.valuePtr()+end, matrix.valuePtr()+end + tail_size, newdata.valuePtr()+start+nnz)
157   Вызывает internal::smart_copy(matrix.innerIndexPtr()+end, matrix.innerIndexPtr()+end + tail_size, newdata.indexPtr()+start+nnz)
159   Вызывает newdata.resize(m_matrix.outerIndexPtr()[m_matrix.outerSize()] - block_size + nnz)
161   Вызывает matrix.data().swap(newdata)
163   Записывает в update_trailing_pointers значение true
165 Иначе
167   Если (m_matrix.isCompressed() && nnz!=block_size)
170     Вызывает matrix.data().resize(start + nnz + tail_size)
172     Вызывает internal::smart_memmove(matrix.valuePtr()+end, matrix.valuePtr() + end+tail_size, matrix.valuePtr() + start+nnz)
173     Вызывает internal::smart_memmove(matrix.innerIndexPtr()+end, matrix.innerIndexPtr() + end+tail_size, matrix.innerIndexPtr() + start+nnz)
175     Записывает в update_trailing_pointers значение true
178   Вызывает internal::smart_copy(tmp.valuePtr() + tmp_start, tmp.valuePtr() + tmp_start + nnz, matrix.valuePtr() + start)
179   Вызывает internal::smart_copy(tmp.innerIndexPtr() + tmp_start, tmp.innerIndexPtr() + tmp_start + nnz, matrix.innerIndexPtr() + start)
183 Если (IsVectorAtCompileTime)
185   Если (!m_matrix.isCompressed())
186     Записывает в matrix.innerNonZeroPtr()[m_outerStart] значение StorageIndex(nnz)
187   Записывает в matrix.outerIndexPtr()[m_outerStart] значение StorageIndex(start)
189 Иначе
191   Объявляет — StorageIndex p = StorageIndex(start);
192   Цикл — for(Index k=0; k<m_outerSize.value(); ++k)
194     Объявляет — StorageIndex nnz_k = internal::convert_index<StorageIndex>(tmp.innerVector(k).nonZeros());
195     Если (!m_matrix.isCompressed())
196       Записывает в matrix.innerNonZeroPtr()[m_outerStart+k] значение nnz_k
197     Записывает в matrix.outerIndexPtr()[m_outerStart+k] значение p
198     Обновляет p операцией += с nnz_k
202 Если (update_trailing_pointers)
204   Объявляет — StorageIndex offset = internal::convert_index<StorageIndex>(nnz - block_size);
205   Цикл — for(Index k = m_outerStart + m_outerSize.value(); k<=matrix.outerSize(); ++k)
207     Обновляет matrix.outerIndexPtr()[k] операцией += с offset
211 Возвращает derived()
```

<a id="sym-1797685"></a>

## Eigen::internal::sparse_matrix_block_impl::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 214 · function

```
BlockType & Eigen::internal::sparse_matrix_block_impl::operator =(const BlockType & other)
```

Границы Ctags с фрагментами · строки 214–217

```
216 Возвращает operator=<BlockType>(other)
```

<a id="sym-1797686"></a>

## Eigen::internal::sparse_matrix_block_impl::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 219 · function

```
const Scalar * Eigen::internal::sparse_matrix_block_impl::valuePtr() const
```

Возвращает результат m_matrix.valuePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–220

```
220 Возвращает m_matrix.valuePtr()
```

<a id="sym-1797687"></a>

## Eigen::internal::sparse_matrix_block_impl::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 221 · function

```
Scalar * Eigen::internal::sparse_matrix_block_impl::valuePtr()
```

Возвращает результат m_matrix.valuePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–222

```
222 Возвращает m_matrix.valuePtr()
```

<a id="sym-1797688"></a>

## Eigen::internal::sparse_matrix_block_impl::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 224 · function

```
const StorageIndex * Eigen::internal::sparse_matrix_block_impl::innerIndexPtr() const
```

Возвращает результат m_matrix.innerIndexPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–225

```
225 Возвращает m_matrix.innerIndexPtr()
```

<a id="sym-1797689"></a>

## Eigen::internal::sparse_matrix_block_impl::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 226 · function

```
StorageIndex * Eigen::internal::sparse_matrix_block_impl::innerIndexPtr()
```

Возвращает результат m_matrix.innerIndexPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–227

```
227 Возвращает m_matrix.innerIndexPtr()
```

<a id="sym-1797690"></a>

## Eigen::internal::sparse_matrix_block_impl::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 229 · function

```
const StorageIndex * Eigen::internal::sparse_matrix_block_impl::outerIndexPtr() const
```

AST · строки 229–230

```
230 Возвращает m_matrix.outerIndexPtr() + m_outerStart
```

<a id="sym-1797691"></a>

## Eigen::internal::sparse_matrix_block_impl::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 231 · function

```
StorageIndex * Eigen::internal::sparse_matrix_block_impl::outerIndexPtr()
```

AST · строки 231–232

```
232 Возвращает m_matrix.outerIndexPtr() + m_outerStart
```

<a id="sym-1797692"></a>

## Eigen::internal::sparse_matrix_block_impl::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 234 · function

```
const StorageIndex * Eigen::internal::sparse_matrix_block_impl::innerNonZeroPtr() const
```

AST · строки 234–235

```
235 Возвращает isCompressed() ? 0 : (m_matrix.innerNonZeroPtr()+m_outerStart)
```

<a id="sym-1797693"></a>

## Eigen::internal::sparse_matrix_block_impl::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 236 · function

```
StorageIndex * Eigen::internal::sparse_matrix_block_impl::innerNonZeroPtr()
```

AST · строки 236–237

```
237 Возвращает isCompressed() ? 0 : (m_matrix.innerNonZeroPtr()+m_outerStart)
```

<a id="sym-1797694"></a>

## Eigen::internal::sparse_matrix_block_impl::isCompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 239 · function

```
bool Eigen::internal::sparse_matrix_block_impl::isCompressed() const
```

AST · строки 239–239

```
239 Возвращает m_matrix.innerNonZeroPtr()==0
```

<a id="sym-1797695"></a>

## Eigen::internal::sparse_matrix_block_impl::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 241 · function

```
Scalar & Eigen::internal::sparse_matrix_block_impl::coeffRef(Index row,Index col)
```

Границы Ctags · строки 241–244

```
243 Возвращает m_matrix.coeffRef(row + (IsRowMajor ? m_outerStart : 0), col + (IsRowMajor ? 0 : m_outerStart))
```

<a id="sym-1797696"></a>

## Eigen::internal::sparse_matrix_block_impl::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 246 · function

```
const Scalar Eigen::internal::sparse_matrix_block_impl::coeff(Index row,Index col) const
```

AST · строки 246–249

```
248 Возвращает m_matrix.coeff(row + (IsRowMajor ? m_outerStart : 0), col + (IsRowMajor ? 0 : m_outerStart))
```

<a id="sym-1797697"></a>

## Eigen::internal::sparse_matrix_block_impl::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 251 · function

```
const Scalar Eigen::internal::sparse_matrix_block_impl::coeff(Index index) const
```

Возвращает результат m_matrix.coeff с аргументами IsRowMajor ? m_outerStart : index, IsRowMajor ? index : m_outerStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает m_matrix.coeff(IsRowMajor ? m_outerStart : index, IsRowMajor ? index : m_outerStart)
```

<a id="sym-1797698"></a>

## Eigen::internal::sparse_matrix_block_impl::lastCoeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 256 · function

```
const Scalar & Eigen::internal::sparse_matrix_block_impl::lastCoeff() const
```

Границы Ctags · строки 256–264

```
258 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(sparse_matrix_block_impl)
259 Вызывает eigen_assert(Base::nonZeros()>0)
260 Если (m_matrix.isCompressed())
261   Возвращает m_matrix.valuePtr()[m_matrix.outerIndexPtr()[m_outerStart+1]-1]
262 Иначе
263   Возвращает m_matrix.valuePtr()[m_matrix.outerIndexPtr()[m_outerStart]+m_matrix.innerNonZeroPtr()[m_outerStart]-1]
```

<a id="sym-1797699"></a>

## Eigen::internal::sparse_matrix_block_impl::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 266 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_matrix_block_impl::rows() const
```

AST · строки 266–266

```
266 Возвращает IsRowMajor ? m_outerSize.value() : m_matrix.rows()
```

<a id="sym-1797700"></a>

## Eigen::internal::sparse_matrix_block_impl::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 267 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_matrix_block_impl::cols() const
```

AST · строки 267–267

```
267 Возвращает IsRowMajor ? m_matrix.cols() : m_outerSize.value()
```

<a id="sym-1797701"></a>

## Eigen::internal::sparse_matrix_block_impl::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 269 · function

```
const SparseMatrixType & Eigen::internal::sparse_matrix_block_impl::nestedExpression() const
```

Границы Ctags · строки 269–269

```
269 Возвращает m_matrix
```

<a id="sym-1797702"></a>

## Eigen::internal::sparse_matrix_block_impl::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 270 · function

```
SparseMatrixType & Eigen::internal::sparse_matrix_block_impl::nestedExpression()
```

Границы Ctags · строки 270–270

```
270 Возвращает m_matrix
```

<a id="sym-1797703"></a>

## Eigen::internal::sparse_matrix_block_impl::startRow

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 271 · function

```
Index Eigen::internal::sparse_matrix_block_impl::startRow() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_outerStart, при ложном — 0.

AST · строки 271–271

```
271 Возвращает IsRowMajor ? m_outerStart : 0
```

<a id="sym-1797704"></a>

## Eigen::internal::sparse_matrix_block_impl::startCol

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 272 · function

```
Index Eigen::internal::sparse_matrix_block_impl::startCol() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется 0, при ложном — m_outerStart.

AST · строки 272–272

```
272 Возвращает IsRowMajor ? 0 : m_outerStart
```

<a id="sym-1797705"></a>

## Eigen::internal::sparse_matrix_block_impl::blockRows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 273 · function

```
Index Eigen::internal::sparse_matrix_block_impl::blockRows() const
```

AST · строки 273–273

```
273 Возвращает IsRowMajor ? m_outerSize.value() : m_matrix.rows()
```

<a id="sym-1797706"></a>

## Eigen::internal::sparse_matrix_block_impl::blockCols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 274 · function

```
Index Eigen::internal::sparse_matrix_block_impl::blockCols() const
```

AST · строки 274–274

```
274 Возвращает IsRowMajor ? m_matrix.cols() : m_outerSize.value()
```

<a id="sym-1797707"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 294 · function

```
Eigen::BlockImpl::BlockImpl(SparseMatrixType & xpr,Index i)
```

AST · строки 294–296

```
295 Инициализирует — : Base(xpr, i)
296 Пустое тело функции.
```

<a id="sym-1797708"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 298 · function

```
Eigen::BlockImpl::BlockImpl(SparseMatrixType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 298–300

```
299 Инициализирует — : Base(xpr, startRow, startCol, blockRows, blockCols)
300 Пустое тело функции.
```

<a id="sym-1797709"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 313 · function

```
Eigen::BlockImpl::BlockImpl(SparseMatrixType & xpr,Index i)
```

AST · строки 313–315

```
314 Инициализирует — : Base(xpr, i)
315 Пустое тело функции.
```

<a id="sym-1797710"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 317 · function

```
Eigen::BlockImpl::BlockImpl(SparseMatrixType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 317–319

```
318 Инициализирует — : Base(xpr, startRow, startCol, blockRows, blockCols)
319 Пустое тело функции.
```

<a id="sym-1797711"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 323 · prototype

```
Eigen::BlockImpl::BlockImpl(const SparseMatrixBase<Derived> & xpr,Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1797712"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 324 · prototype

```
Eigen::BlockImpl::BlockImpl(const SparseMatrixBase<Derived> & xpr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1797713"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 347 · function

```
Eigen::BlockImpl::BlockImpl(XprType & xpr,Index i)
```

AST · строки 347–353

```
348 Инициализирует — : m_matrix(xpr), m_startRow( (BlockRows==1) && (BlockCols==XprType::ColsAtCompileTime) ? convert_index(i) : 0), m_startCol( (BlockRows==XprType::RowsAtCompileTime) && (BlockCols==1) ? convert_index(i) : 0), m_blockRows(BlockRows==1 ? 1 : xpr.rows()), m_blockCols(BlockCols==1 ? 1 : xpr.cols())
353 Пустое тело функции.
```

<a id="sym-1797714"></a>

## Eigen::BlockImpl::BlockImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 357 · function

```
Eigen::BlockImpl::BlockImpl(XprType & xpr,Index startRow,Index startCol,Index blockRows,Index blockCols)
```

AST · строки 357–359

```
358 Инициализирует — : m_matrix(xpr), m_startRow(convert_index(startRow)), m_startCol(convert_index(startCol)), m_blockRows(convert_index(blockRows)), m_blockCols(convert_index(blockCols))
359 Пустое тело функции.
```

<a id="sym-1797715"></a>

## Eigen::BlockImpl::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 361 · function

```
Index Eigen::BlockImpl::rows() const
```

Возвращает результат m_blockRows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает m_blockRows.value()
```

<a id="sym-1797716"></a>

## Eigen::BlockImpl::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 362 · function

```
Index Eigen::BlockImpl::cols() const
```

Возвращает результат m_blockCols.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает m_blockCols.value()
```

<a id="sym-1797717"></a>

## Eigen::BlockImpl::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 364 · function

```
Scalar & Eigen::BlockImpl::coeffRef(Index row,Index col)
```

Границы Ctags · строки 364–367

```
366 Возвращает m_matrix.coeffRef(row + m_startRow.value(), col + m_startCol.value())
```

<a id="sym-1797718"></a>

## Eigen::BlockImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 369 · function

```
const Scalar Eigen::BlockImpl::coeff(Index row,Index col) const
```

AST · строки 369–372

```
371 Возвращает m_matrix.coeff(row + m_startRow.value(), col + m_startCol.value())
```

<a id="sym-1797719"></a>

## Eigen::BlockImpl::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 374 · function

```
Scalar & Eigen::BlockImpl::coeffRef(Index index)
```

Границы Ctags · строки 374–378

```
376 Возвращает m_matrix.coeffRef(m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0))
```

<a id="sym-1797720"></a>

## Eigen::BlockImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 380 · function

```
const Scalar Eigen::BlockImpl::coeff(Index index) const
```

AST · строки 380–384

```
382 Возвращает m_matrix.coeff(m_startRow.value() + (RowsAtCompileTime == 1 ? 0 : index), m_startCol.value() + (RowsAtCompileTime == 1 ? index : 0))
```

<a id="sym-1797721"></a>

## Eigen::BlockImpl::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 386 · function

```
const XprType & Eigen::BlockImpl::nestedExpression() const
```

Границы Ctags · строки 386–386

```
386 Возвращает m_matrix
```

<a id="sym-1797722"></a>

## Eigen::BlockImpl::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 387 · function

```
XprType & Eigen::BlockImpl::nestedExpression()
```

Границы Ctags · строки 387–387

```
387 Возвращает m_matrix
```

<a id="sym-1797723"></a>

## Eigen::BlockImpl::startRow

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 388 · function

```
Index Eigen::BlockImpl::startRow() const
```

Возвращает результат m_startRow.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает m_startRow.value()
```

<a id="sym-1797724"></a>

## Eigen::BlockImpl::startCol

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 389 · function

```
Index Eigen::BlockImpl::startCol() const
```

Возвращает результат m_startCol.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает m_startCol.value()
```

<a id="sym-1797725"></a>

## Eigen::BlockImpl::blockRows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 390 · function

```
Index Eigen::BlockImpl::blockRows() const
```

Возвращает результат m_blockRows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает m_blockRows.value()
```

<a id="sym-1797726"></a>

## Eigen::BlockImpl::blockCols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 391 · function

```
Index Eigen::BlockImpl::blockCols() const
```

Возвращает результат m_blockCols.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает m_blockCols.value()
```

<a id="sym-1797727"></a>

## Eigen::BlockImpl::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 397 · function

```
Index Eigen::BlockImpl::nonZeros() const
```

AST · строки 397–397

```
397 Возвращает Dynamic
```

<a id="sym-1797728"></a>

## Eigen::BlockImpl::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 409 · function

```
BlockImpl & Eigen::BlockImpl::operator =(const T &)
```

Границы Ctags · строки 409–413

```
411 Вызывает EIGEN_STATIC_ASSERT(sizeof(T)==0, THIS_SPARSE_BLOCK_SUBEXPRESSION_IS_READ_ONLY)
412 Возвращает *this
```

<a id="sym-1797729"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 444 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

AST · строки 444–446

```
445 Инициализирует — : m_argImpl(op.nestedExpression()), m_block(op)
446 Пустое тело функции.
```

<a id="sym-1797730"></a>

## Eigen::internal::unary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 448 · function

```
Index Eigen::internal::unary_evaluator::nonZerosEstimate() const
```

AST · строки 448–457

```
449 Объявляет — const Index nnz = m_block.nonZeros();
450 Если (nnz < 0)
453   Объявляет — const Index nested_sz = m_block.nestedExpression().size();
454   Возвращает nested_sz == 0 ? 0 : m_argImpl.nonZerosEstimate() * m_block.size() / nested_sz
456 Возвращает nnz
```

<a id="sym-1797731"></a>

## Eigen::internal::unary_evaluator::InnerVectorInnerIterator::InnerVectorInnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 478 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerVectorInnerIterator::InnerVectorInnerIterator(const unary_evaluator & aEval,Index outer)
```

Границы Ctags с фрагментами · строки 478–485

```
483 Цикл с условием — while( (EvalIterator::operator bool()) && (EvalIterator::index() < (XprIsRowMajor ? m_block.startCol() : m_block.startRow())) )
484   Вызывает EvalIterator::operator++()
```

<a id="sym-1797732"></a>

## Eigen::internal::unary_evaluator::InnerVectorInnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 487 · function

```
StorageIndex Eigen::internal::unary_evaluator::InnerVectorInnerIterator::index() const
```

AST · строки 487–487

```
487 Возвращает EvalIterator::index() - convert_index<StorageIndex>(XprIsRowMajor ? m_block.startCol() : m_block.startRow())
```

<a id="sym-1797733"></a>

## Eigen::internal::unary_evaluator::InnerVectorInnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 488 · function

```
Index Eigen::internal::unary_evaluator::InnerVectorInnerIterator::outer() const
```

AST · строки 488–488

```
488 Возвращает EvalIterator::outer() - (XprIsRowMajor ? m_block.startRow() : m_block.startCol())
```

<a id="sym-1797734"></a>

## Eigen::internal::unary_evaluator::InnerVectorInnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 489 · function

```
Index Eigen::internal::unary_evaluator::InnerVectorInnerIterator::row() const
```

AST · строки 489–489

```
489 Возвращает EvalIterator::row() - m_block.startRow()
```

<a id="sym-1797735"></a>

## Eigen::internal::unary_evaluator::InnerVectorInnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 490 · function

```
Index Eigen::internal::unary_evaluator::InnerVectorInnerIterator::col() const
```

AST · строки 490–490

```
490 Возвращает EvalIterator::col() - m_block.startCol()
```

<a id="sym-1797736"></a>

## Eigen::internal::unary_evaluator::InnerVectorInnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 492 · function

```
Eigen::internal::unary_evaluator::InnerVectorInnerIterator::operator bool() const
```

Границы Ctags с фрагментами · строки 492–492

```
492 Возвращает EvalIterator::operator bool() && EvalIterator::index() < m_end
```

<a id="sym-1797737"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::OuterVectorInnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 507 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::OuterVectorInnerIterator::OuterVectorInnerIterator(const unary_evaluator & aEval,Index outer)
```

Границы Ctags · строки 507–520

```
514 Вызывает EIGEN_UNUSED_VARIABLE(outer)
515 Вызывает eigen_assert(outer==0)
517 Цикл с условием — while(m_it && m_it.index() < m_innerIndex)
517   Операция — ++m_it
518 Если ((!m_it) || (m_it.index()!=m_innerIndex))
519   Операция — ++(*this)
```

<a id="sym-1797738"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 522 · function

```
StorageIndex Eigen::internal::unary_evaluator::OuterVectorInnerIterator::index() const
```

AST · строки 522–522

```
522 Возвращает convert_index<StorageIndex>(m_outerPos - (XprIsRowMajor ? m_eval.m_block.startCol() : m_eval.m_block.startRow()))
```

<a id="sym-1797739"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 523 · function

```
Index Eigen::internal::unary_evaluator::OuterVectorInnerIterator::outer() const
```

AST · строки 523–523

```
523 Возвращает 0
```

<a id="sym-1797740"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 524 · function

```
Index Eigen::internal::unary_evaluator::OuterVectorInnerIterator::row() const
```

AST · строки 524–524

```
524 Возвращает XprIsRowMajor ? 0 : index()
```

<a id="sym-1797741"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 525 · function

```
Index Eigen::internal::unary_evaluator::OuterVectorInnerIterator::col() const
```

AST · строки 525–525

```
525 Возвращает XprIsRowMajor ? index() : 0
```

<a id="sym-1797742"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 527 · function

```
Scalar Eigen::internal::unary_evaluator::OuterVectorInnerIterator::value() const
```

Возвращает результат m_it.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает m_it.value()
```

<a id="sym-1797743"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 528 · function

```
Scalar & Eigen::internal::unary_evaluator::OuterVectorInnerIterator::valueRef()
```

Возвращает результат m_it.valueRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 528–528

```
528 Возвращает m_it.valueRef()
```

<a id="sym-1797744"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 530 · function

```
OuterVectorInnerIterator & Eigen::internal::unary_evaluator::OuterVectorInnerIterator::operator ++()
```

Границы Ctags · строки 530–543

```
533 Цикл с условием — while(++m_outerPos<m_end)
536   Вызывает m_it.~EvalIterator()
537   Операция — ::new (&m_it) EvalIterator(m_eval.m_argImpl, m_outerPos)
539   Цикл с условием — while(m_it && m_it.index() < m_innerIndex)
539     Операция — ++m_it
540   Если (m_it && m_it.index()==m_innerIndex)
540     Выходит из ближайшего цикла или switch — break;
542 Возвращает *this
```

<a id="sym-1797745"></a>

## Eigen::internal::unary_evaluator::OuterVectorInnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 545 · function

```
Eigen::internal::unary_evaluator::OuterVectorInnerIterator::operator bool() const
```

Результат определяет оператор < для левого операнда m_outerPos и правого операнда m_end.

Границы Ctags · строки 545–545

```
545 Возвращает m_outerPos < m_end
```

<a id="sym-1797746"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 554 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 554–554

```
554 Инициализирует — : Base(xpr)
554 Пустое тело функции.
```

<a id="sym-1797747"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseBlock.h, строка 563 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

AST · строки 563–563

```
563 Инициализирует — : Base(xpr)
563 Пустое тело функции.
```

<a id="sym-1797748"></a>

## Eigen::internal::etree_find

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseColEtree.h, строка 40 · function

```
Index Eigen::internal::etree_find(Index i,IndexVector & pp)
```

AST · строки 40–52

```
42 Объявляет — Index p = pp(i);
43 Объявляет — Index gp = pp(p);
44 Цикл с условием — while (gp != p)
46   Записывает в pp(i) значение gp
47   Записывает в i значение gp
48   Записывает в p значение pp(i)
49   Записывает в gp значение pp(p)
51 Возвращает p
```

<a id="sym-1797749"></a>

## Eigen::internal::coletree

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseColEtree.h, строка 61 · function

```
int Eigen::internal::coletree(const MatrixType & mat,IndexVector & parent,IndexVector & firstRowElt,typename MatrixType::StorageIndex * perm=0)
```

AST · строки 61–123

```
63 Операция — typedef typename MatrixType::StorageIndex StorageIndex;
64 Объявляет — StorageIndex nc = convert_index<StorageIndex>(mat.cols());
65 Объявляет — StorageIndex m = convert_index<StorageIndex>(mat.rows());
66 Объявляет — StorageIndex diagSize = (std::min)(nc,m);
67 Объявляет — IndexVector root(nc);
68 Вызывает root.setZero()
69 Объявляет — IndexVector pp(nc);
70 Вызывает pp.setZero()
71 Вызывает parent.resize(mat.cols())
73 Вызывает firstRowElt.resize(m)
74 Вызывает firstRowElt.setConstant(nc)
75 Вызывает firstRowElt.segment(0, diagSize).setLinSpaced(diagSize, 0, diagSize-1)
76 Объявляет — bool found_diag;
77 Цикл — for (StorageIndex col = 0; col < nc; col++)
79   Объявляет — StorageIndex pcol = col;
80   Если (perm)
80     Записывает в pcol значение perm[col]
81   Цикл — for (typename MatrixType::InnerIterator it(mat, pcol); it; ++it)
83     Объявляет — Index row = it.row();
84     Записывает в firstRowElt(row) значение (std::min)(firstRowElt(row), col)
91 Объявляет — StorageIndex rset, cset, rroot;
92 Цикл — for (StorageIndex col = 0; col < nc; col++)
94   Записывает в found_diag значение col>=m
95   Записывает в pp(col) значение col
96   Записывает в cset значение col
97   Записывает в root(cset) значение col
98   Записывает в parent(col) значение nc
101   Объявляет — StorageIndex pcol = col;
102   Если (perm)
102     Записывает в pcol значение perm[col]
103   Цикл — for (typename MatrixType::InnerIterator it(mat, pcol); it||!found_diag; ++it)
105     Объявляет — Index i = col;
106     Если (it)
106       Записывает в i значение it.index()
107     Если (i == col)
107       Записывает в found_diag значение true
109     Объявляет — StorageIndex row = firstRowElt(i);
110     Если (row >= col)
110       Переходит к следующей итерации — continue;
111     Записывает в rset значение internal::etree_find(row, pp)
112     Записывает в rroot значение root(rset)
113     Если (rroot != col)
115       Записывает в parent(rroot) значение col
116       Записывает в pp(cset) значение rset
117       Записывает в cset значение rset
118       Записывает в root(cset) значение col
122 Возвращает 0
```

<a id="sym-1797750"></a>

## Eigen::internal::nr_etdfs

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseColEtree.h, строка 130 · function

```
void Eigen::internal::nr_etdfs(typename IndexVector::Scalar n,IndexVector & parent,IndexVector & first_kid,IndexVector & next_kid,IndexVector & post,typename IndexVector::Scalar postnum)
```

AST · строки 130–168

```
132 Операция — typedef typename IndexVector::Scalar StorageIndex;
133 Объявляет — StorageIndex current = n, first, next;
134 Цикл с условием — while (postnum != n)
137   Записывает в first значение first_kid(current)
140   Если (first == -1)
143     Записывает в post(current) значение postnum++
146     Записывает в next значение next_kid(current)
147     Цикл с условием — while (next == -1)
150       Записывает в current значение parent(current)
152       Записывает в post(current) значение postnum++
155       Записывает в next значение next_kid(current)
158     Если (postnum == n+1)
158       Завершает вызов без значения
161     Записывает в current значение next
163   Иначе
165     Записывает в current значение first
```

<a id="sym-1797751"></a>

## Eigen::internal::treePostorder

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseColEtree.h, строка 178 · function

```
void Eigen::internal::treePostorder(typename IndexVector::Scalar n,IndexVector & parent,IndexVector & post)
```

AST · строки 178–200

```
180 Операция — typedef typename IndexVector::Scalar StorageIndex;
181 Объявляет — IndexVector first_kid, next_kid;
182 Объявляет — StorageIndex postnum;
184 Вызывает first_kid.resize(n+1)
185 Вызывает next_kid.setZero(n+1)
186 Вызывает post.setZero(n+1)
189 Вызывает first_kid.setConstant(-1)
190 Цикл — for (StorageIndex v = n-1; v >= 0; v--)
192   Объявляет — StorageIndex dad = parent(v);
193   Записывает в next_kid(v) значение first_kid(dad)
194   Записывает в first_kid(dad) значение v
198 Записывает в postnum значение 0
199 Вызывает internal::nr_etdfs(n, parent, first_kid, next_kid, post, postnum)
```

<a id="sym-1797752"></a>

## Eigen::SparseCompressedBase::innerNonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 50 · function

```
Eigen::Map<IndexVector> Eigen::SparseCompressedBase::innerNonZeros()
```

AST · строки 50–50

```
50 Возвращает Eigen::Map<IndexVector>(innerNonZeroPtr(), isCompressed()?0:derived().outerSize())
```

<a id="sym-1797753"></a>

## Eigen::SparseCompressedBase::innerNonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 51 · function

```
const Eigen::Map<const IndexVector> Eigen::SparseCompressedBase::innerNonZeros() const
```

AST · строки 51–51

```
51 Возвращает Eigen::Map<const IndexVector>(innerNonZeroPtr(), isCompressed()?0:derived().outerSize())
```

<a id="sym-1797754"></a>

## Eigen::SparseCompressedBase::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 56 · function

```
Index Eigen::SparseCompressedBase::nonZeros() const
```

AST · строки 56–66

```
58 Если (Derived::IsVectorAtCompileTime && outerIndexPtr()==0)
59   Возвращает derived().nonZeros()
60 Иначе
60   Если (isCompressed())
61     Возвращает outerIndexPtr()[derived().outerSize()]-outerIndexPtr()[0]
62   Иначе
62     Если (derived().outerSize()==0)
63       Возвращает 0
64     Иначе
65       Возвращает innerNonZeros().sum()
```

<a id="sym-1797755"></a>

## Eigen::SparseCompressedBase::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 71 · function

```
const Scalar * Eigen::SparseCompressedBase::valuePtr() const
```

AST · строки 71–71

```
71 Возвращает derived().valuePtr()
```

<a id="sym-1797756"></a>

## Eigen::SparseCompressedBase::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 75 · function

```
Scalar * Eigen::SparseCompressedBase::valuePtr()
```

AST · строки 75–75

```
75 Возвращает derived().valuePtr()
```

<a id="sym-1797757"></a>

## Eigen::SparseCompressedBase::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 80 · function

```
const StorageIndex * Eigen::SparseCompressedBase::innerIndexPtr() const
```

AST · строки 80–80

```
80 Возвращает derived().innerIndexPtr()
```

<a id="sym-1797758"></a>

## Eigen::SparseCompressedBase::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 84 · function

```
StorageIndex * Eigen::SparseCompressedBase::innerIndexPtr()
```

AST · строки 84–84

```
84 Возвращает derived().innerIndexPtr()
```

<a id="sym-1797759"></a>

## Eigen::SparseCompressedBase::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 90 · function

```
const StorageIndex * Eigen::SparseCompressedBase::outerIndexPtr() const
```

AST · строки 90–90

```
90 Возвращает derived().outerIndexPtr()
```

<a id="sym-1797760"></a>

## Eigen::SparseCompressedBase::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 95 · function

```
StorageIndex * Eigen::SparseCompressedBase::outerIndexPtr()
```

AST · строки 95–95

```
95 Возвращает derived().outerIndexPtr()
```

<a id="sym-1797761"></a>

## Eigen::SparseCompressedBase::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 100 · function

```
const StorageIndex * Eigen::SparseCompressedBase::innerNonZeroPtr() const
```

AST · строки 100–100

```
100 Возвращает derived().innerNonZeroPtr()
```

<a id="sym-1797762"></a>

## Eigen::SparseCompressedBase::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 104 · function

```
StorageIndex * Eigen::SparseCompressedBase::innerNonZeroPtr()
```

AST · строки 104–104

```
104 Возвращает derived().innerNonZeroPtr()
```

<a id="sym-1797763"></a>

## Eigen::SparseCompressedBase::isCompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 107 · function

```
bool Eigen::SparseCompressedBase::isCompressed() const
```

AST · строки 107–107

```
107 Возвращает innerNonZeroPtr()==0
```

<a id="sym-1797764"></a>

## Eigen::SparseCompressedBase::coeffs

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 114 · function

```
const Map<const Array<Scalar,Dynamic,1>> Eigen::SparseCompressedBase::coeffs() const
```

AST · строки 114–114

```
114 Вызывает eigen_assert(isCompressed())
114 Возвращает Array<Scalar,Dynamic,1>::Map(valuePtr(),nonZeros())
```

<a id="sym-1797765"></a>

## Eigen::SparseCompressedBase::coeffs

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 126 · function

```
Map<Array<Scalar,Dynamic,1>> Eigen::SparseCompressedBase::coeffs()
```

AST · строки 126–126

```
126 Вызывает eigen_assert(isCompressed())
126 Возвращает Array<Scalar,Dynamic,1>::Map(valuePtr(),nonZeros())
```

<a id="sym-1797766"></a>

## Eigen::SparseCompressedBase::SparseCompressedBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 130 · function

```
Eigen::SparseCompressedBase::SparseCompressedBase()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1797767"></a>

## Eigen::SparseCompressedBase::lower_bound

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 135 · function

```
internal::LowerBoundIndex Eigen::SparseCompressedBase::lower_bound(Index row,Index col) const
```

AST · строки 135–149

```
137 Вызывает eigen_internal_assert(row>=0 && row<this->rows() && col>=0 && col<this->cols())
139 Объявляет — const Index outer = Derived::IsRowMajor ? row : col;
140 Объявляет — const Index inner = Derived::IsRowMajor ? col : row;
142 Объявляет — Index start = this->outerIndexPtr()[outer];
143 Объявляет — Index end = this->isCompressed() ? this->outerIndexPtr()[outer+1] : this->outerIndexPtr()[outer] + this->innerNonZeroPtr()[outer];
144 Вызывает eigen_assert(end>=start && "you are using a non finalized sparse matrix or written coefficient does not exist")
145 Объявляет — internal::LowerBoundIndex p;
146 Записывает в p.value значение std::lower_bound(this->innerIndexPtr()+start, this->innerIndexPtr()+end,inner) - this->innerIndexPtr()
147 Записывает в p.found значение (p.value<end) && (this->innerIndexPtr()[p.value]==inner)
148 Возвращает p
```

<a id="sym-1797768"></a>

## Eigen::SparseCompressedBase::SparseCompressedBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 154 · prototype

```
Eigen::SparseCompressedBase::SparseCompressedBase(const SparseCompressedBase<OtherDerived> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1797769"></a>

## Eigen::SparseCompressedBase::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 161 · function

```
Eigen::SparseCompressedBase::InnerIterator::InnerIterator()
```

AST · строки 161–163

```
162 Инициализирует — : m_values(0), m_indices(0), m_outer(0), m_id(0), m_end(0)
163 Пустое тело функции.
```

<a id="sym-1797770"></a>

## Eigen::SparseCompressedBase::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 165 · function

```
Eigen::SparseCompressedBase::InnerIterator::InnerIterator(const InnerIterator & other)
```

AST · строки 165–167

```
166 Инициализирует — : m_values(other.m_values), m_indices(other.m_indices), m_outer(other.m_outer), m_id(other.m_id), m_end(other.m_end)
167 Пустое тело функции.
```

<a id="sym-1797771"></a>

## Eigen::SparseCompressedBase::InnerIterator::operator =

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 169 · function

```
InnerIterator & Eigen::SparseCompressedBase::InnerIterator::operator =(const InnerIterator & other)
```

Границы Ctags · строки 169–177

```
171 Записывает в m_values значение other.m_values
172 Записывает в m_indices значение other.m_indices
173 Вызывает const_cast<OuterType&>(m_outer).setValue(other.m_outer.value())
174 Записывает в m_id значение other.m_id
175 Записывает в m_end значение other.m_end
176 Возвращает *this
```

<a id="sym-1797772"></a>

## Eigen::SparseCompressedBase::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 179 · function

```
Eigen::SparseCompressedBase::InnerIterator::InnerIterator(const SparseCompressedBase & mat,Index outer)
```

AST · строки 179–195

```
180 Инициализирует — : m_values(mat.valuePtr()), m_indices(mat.innerIndexPtr()), m_outer(outer)
182 Если (Derived::IsVectorAtCompileTime && mat.outerIndexPtr()==0)
184   Записывает в m_id значение 0
185   Записывает в m_end значение mat.nonZeros()
187 Иначе
189   Записывает в m_id значение mat.outerIndexPtr()[outer]
190   Если (mat.isCompressed())
191     Записывает в m_end значение mat.outerIndexPtr()[outer+1]
192   Иначе
193     Записывает в m_end значение m_id + mat.innerNonZeroPtr()[outer]
```

<a id="sym-1797773"></a>

## Eigen::SparseCompressedBase::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 197 · function

```
Eigen::SparseCompressedBase::InnerIterator::InnerIterator(const SparseCompressedBase & mat)
```

AST · строки 197–201

```
198 Инициализирует — : m_values(mat.valuePtr()), m_indices(mat.innerIndexPtr()), m_outer(0), m_id(0), m_end(mat.nonZeros())
200 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
```

<a id="sym-1797774"></a>

## Eigen::SparseCompressedBase::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 203 · function

```
Eigen::SparseCompressedBase::InnerIterator::InnerIterator(const internal::CompressedStorage<Scalar,StorageIndex> & data)
```

AST · строки 203–207

```
204 Инициализирует — : m_values(data.valuePtr()), m_indices(data.indexPtr()), m_outer(0), m_id(0), m_end(data.size())
206 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
```

<a id="sym-1797775"></a>

## Eigen::SparseCompressedBase::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 209 · function

```
InnerIterator & Eigen::SparseCompressedBase::InnerIterator::operator ++()
```

Границы Ctags · строки 209–209

```
209 Операция — m_id++
209 Возвращает *this
```

<a id="sym-1797776"></a>

## Eigen::SparseCompressedBase::InnerIterator::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 210 · function

```
InnerIterator & Eigen::SparseCompressedBase::InnerIterator::operator +=(Index i)
```

Границы Ctags · строки 210–210

```
210 Обновляет m_id операцией += с i
210 Возвращает *this
```

<a id="sym-1797777"></a>

## Eigen::SparseCompressedBase::InnerIterator::operator +

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 212 · function

```
InnerIterator Eigen::SparseCompressedBase::InnerIterator::operator +(Index i)
```

AST · строки 212–217

```
214 Объявляет — InnerIterator result = *this;
215 Обновляет result операцией += с i
216 Возвращает result
```

<a id="sym-1797778"></a>

## Eigen::SparseCompressedBase::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 219 · function

```
const Scalar & Eigen::SparseCompressedBase::InnerIterator::value() const
```

Возвращает результат индексирования m_values значением m_id. Проверка допустимости индекса внутри оператора [] зависит от типа m_values.

Границы Ctags · строки 219–219

```
219 Возвращает m_values[m_id]
```

<a id="sym-1797779"></a>

## Eigen::SparseCompressedBase::InnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 220 · function

```
Scalar & Eigen::SparseCompressedBase::InnerIterator::valueRef()
```

Границы Ctags · строки 220–220

```
220 Возвращает const_cast<Scalar&>(m_values[m_id])
```

<a id="sym-1797780"></a>

## Eigen::SparseCompressedBase::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 222 · function

```
StorageIndex Eigen::SparseCompressedBase::InnerIterator::index() const
```

Возвращает результат индексирования m_indices значением m_id. Проверка допустимости индекса внутри оператора [] зависит от типа m_indices.

AST · строки 222–222

```
222 Возвращает m_indices[m_id]
```

<a id="sym-1797781"></a>

## Eigen::SparseCompressedBase::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 223 · function

```
Index Eigen::SparseCompressedBase::InnerIterator::outer() const
```

Возвращает результат m_outer.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает m_outer.value()
```

<a id="sym-1797782"></a>

## Eigen::SparseCompressedBase::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 224 · function

```
Index Eigen::SparseCompressedBase::InnerIterator::row() const
```

AST · строки 224–224

```
224 Возвращает IsRowMajor ? m_outer.value() : index()
```

<a id="sym-1797783"></a>

## Eigen::SparseCompressedBase::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 225 · function

```
Index Eigen::SparseCompressedBase::InnerIterator::col() const
```

AST · строки 225–225

```
225 Возвращает IsRowMajor ? index() : m_outer.value()
```

<a id="sym-1797784"></a>

## Eigen::SparseCompressedBase::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 227 · function

```
Eigen::SparseCompressedBase::InnerIterator::operator bool() const
```

Границы Ctags · строки 227–227

```
227 Возвращает (m_id < m_end)
```

<a id="sym-1797785"></a>

## Eigen::SparseCompressedBase::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 240 · prototype

```
Eigen::SparseCompressedBase::InnerIterator::InnerIterator(const SparseMatrixBase<T> &,Index outer)
```

Комментарий исходника

```
If you get here, then you're not using the right InnerIterator type, e.g.:
SparseMatrix<double,RowMajor> A;
SparseMatrix<double>::InnerIterator it(A,0);
```

<a id="sym-1797786"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::ReverseInnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 247 · function

```
Eigen::SparseCompressedBase::ReverseInnerIterator::ReverseInnerIterator(const SparseCompressedBase & mat,Index outer)
```

AST · строки 247–263

```
248 Инициализирует — : m_values(mat.valuePtr()), m_indices(mat.innerIndexPtr()), m_outer(outer)
250 Если (Derived::IsVectorAtCompileTime && mat.outerIndexPtr()==0)
252   Записывает в m_start значение 0
253   Записывает в m_id значение mat.nonZeros()
255 Иначе
257   Записывает в m_start значение mat.outerIndexPtr()[outer]
258   Если (mat.isCompressed())
259     Записывает в m_id значение mat.outerIndexPtr()[outer+1]
260   Иначе
261     Записывает в m_id значение m_start + mat.innerNonZeroPtr()[outer]
```

<a id="sym-1797787"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::ReverseInnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 265 · function

```
Eigen::SparseCompressedBase::ReverseInnerIterator::ReverseInnerIterator(const SparseCompressedBase & mat)
```

AST · строки 265–269

```
266 Инициализирует — : m_values(mat.valuePtr()), m_indices(mat.innerIndexPtr()), m_outer(0), m_start(0), m_id(mat.nonZeros())
268 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
```

<a id="sym-1797788"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::ReverseInnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 271 · function

```
Eigen::SparseCompressedBase::ReverseInnerIterator::ReverseInnerIterator(const internal::CompressedStorage<Scalar,StorageIndex> & data)
```

AST · строки 271–275

```
272 Инициализирует — : m_values(data.valuePtr()), m_indices(data.indexPtr()), m_outer(0), m_start(0), m_id(data.size())
274 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
```

<a id="sym-1797789"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::operator --

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 277 · function

```
ReverseInnerIterator & Eigen::SparseCompressedBase::ReverseInnerIterator::operator --()
```

Границы Ctags · строки 277–277

```
277 Операция — --m_id
277 Возвращает *this
```

<a id="sym-1797790"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 278 · function

```
ReverseInnerIterator & Eigen::SparseCompressedBase::ReverseInnerIterator::operator -=(Index i)
```

Границы Ctags · строки 278–278

```
278 Обновляет m_id операцией -= с i
278 Возвращает *this
```

<a id="sym-1797791"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::operator -

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 280 · function

```
ReverseInnerIterator Eigen::SparseCompressedBase::ReverseInnerIterator::operator -(Index i)
```

AST · строки 280–285

```
282 Объявляет — ReverseInnerIterator result = *this;
283 Обновляет result операцией -= с i
284 Возвращает result
```

<a id="sym-1797792"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 287 · function

```
const Scalar & Eigen::SparseCompressedBase::ReverseInnerIterator::value() const
```

Границы Ctags · строки 287–287

```
287 Возвращает m_values[m_id-1]
```

<a id="sym-1797793"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 288 · function

```
Scalar & Eigen::SparseCompressedBase::ReverseInnerIterator::valueRef()
```

Границы Ctags · строки 288–288

```
288 Возвращает const_cast<Scalar&>(m_values[m_id-1])
```

<a id="sym-1797794"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 290 · function

```
StorageIndex Eigen::SparseCompressedBase::ReverseInnerIterator::index() const
```

AST · строки 290–290

```
290 Возвращает m_indices[m_id-1]
```

<a id="sym-1797795"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 291 · function

```
Index Eigen::SparseCompressedBase::ReverseInnerIterator::outer() const
```

Возвращает результат m_outer.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает m_outer.value()
```

<a id="sym-1797796"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 292 · function

```
Index Eigen::SparseCompressedBase::ReverseInnerIterator::row() const
```

AST · строки 292–292

```
292 Возвращает IsRowMajor ? m_outer.value() : index()
```

<a id="sym-1797797"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 293 · function

```
Index Eigen::SparseCompressedBase::ReverseInnerIterator::col() const
```

AST · строки 293–293

```
293 Возвращает IsRowMajor ? index() : m_outer.value()
```

<a id="sym-1797798"></a>

## Eigen::SparseCompressedBase::ReverseInnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 295 · function

```
Eigen::SparseCompressedBase::ReverseInnerIterator::operator bool() const
```

Границы Ctags · строки 295–295

```
295 Возвращает (m_id > m_start)
```

<a id="sym-1797799"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 320 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 320–323

```
320 Инициализирует — : m_matrix(0), m_zero(0)
322 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797800"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 324 · function

```
Eigen::internal::evaluator::evaluator(const Derived & mat)
```

AST · строки 324–327

```
324 Инициализирует — : m_matrix(&mat), m_zero(0)
326 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797801"></a>

## Eigen::internal::evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 329 · function

```
Index Eigen::internal::evaluator::nonZerosEstimate() const
```

Возвращает результат m_matrix->nonZeros без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–331

```
330 Возвращает m_matrix->nonZeros()
```

<a id="sym-1797802"></a>

## Eigen::internal::evaluator::operator Derived&

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 333 · function

```
Eigen::internal::evaluator::operator Derived&()
```

Возвращает результат m_matrix->const_cast_derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 333–333

```
333 Возвращает m_matrix->const_cast_derived()
```

<a id="sym-1797803"></a>

## Eigen::internal::evaluator::operator const Derived&

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 334 · function

```
Eigen::internal::evaluator::operator const Derived&() const
```

Границы Ctags · строки 334–334

```
334 Возвращает *m_matrix
```

<a id="sym-1797804"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 337 · function

```
const Scalar & Eigen::internal::evaluator::coeff(Index row,Index col) const
```

Границы Ctags · строки 337–345

```
339 Объявляет — Index p = find(row,col);
341 Если (p==Dynamic)
342   Возвращает m_zero
343 Иначе
344   Возвращает m_matrix->const_cast_derived().valuePtr()[p]
```

<a id="sym-1797805"></a>

## Eigen::internal::evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 347 · function

```
Scalar & Eigen::internal::evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 347–352

```
349 Объявляет — Index p = find(row,col);
350 Вызывает eigen_assert(p!=Dynamic && "written coefficient does not exist")
351 Возвращает m_matrix->const_cast_derived().valuePtr()[p]
```

<a id="sym-1797806"></a>

## Eigen::internal::evaluator::find

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCompressedBase.h, строка 356 · function

```
Index Eigen::internal::evaluator::find(Index row,Index col) const
```

AST · строки 356–360

```
358 Объявляет — internal::LowerBoundIndex p = m_matrix->lower_bound(row,col);
359 Возвращает p.found ? p.value : Dynamic
```

<a id="sym-1797807"></a>

## Eigen::CwiseBinaryOpImpl::CwiseBinaryOpImpl

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 43 · function

```
Derived Eigen::CwiseBinaryOpImpl::CwiseBinaryOpImpl()
```

AST · строки 43–50

```
45 Вызывает EIGEN_STATIC_ASSERT(( (!internal::is_same<typename internal::traits<Lhs>::StorageKind, typename internal::traits<Rhs>::StorageKind>::value) || ((internal::evaluator<Lhs>::Flags&RowMajorBit) == (internal::evaluator<Rhs>::Flags&RowMajorBit))), THE_STORAGE_ORDER_OF_BOTH_SIDES_MUST_MATCH)
```

<a id="sym-1797808"></a>

## Eigen::internal::binary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 75 · function

```
EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::InnerIterator::InnerIterator(const binary_evaluator & aEval,Index outer)
```

Границы Ctags с фрагментами · строки 75–79

```
78 Вызывает this->operator++()
```

<a id="sym-1797809"></a>

## Eigen::internal::binary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 81 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::binary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 81–108

```
83 Если (m_lhsIter && m_rhsIter && (m_lhsIter.index() == m_rhsIter.index()))
85   Записывает в m_id значение m_lhsIter.index()
86   Записывает в m_value значение m_functor(m_lhsIter.value(), m_rhsIter.value())
87   Операция — ++m_lhsIter
88   Операция — ++m_rhsIter
90 Иначе
90   Если (m_lhsIter && (!m_rhsIter || (m_lhsIter.index() < m_rhsIter.index())))
92     Записывает в m_id значение m_lhsIter.index()
93     Записывает в m_value значение m_functor(m_lhsIter.value(), Scalar(0))
94     Операция — ++m_lhsIter
96   Иначе
96     Если (m_rhsIter && (!m_lhsIter || (m_lhsIter.index() > m_rhsIter.index())))
98       Записывает в m_id значение m_rhsIter.index()
99       Записывает в m_value значение m_functor(Scalar(0), m_rhsIter.value())
100       Операция — ++m_rhsIter
102     Иначе
104       Записывает в m_value значение Scalar(0)
105       Записывает в m_id значение -1
107 Возвращает *this
```

<a id="sym-1797810"></a>

## Eigen::internal::binary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 110 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::binary_evaluator::InnerIterator::value() const
```

AST · строки 110–110

```
110 Возвращает m_value
```

<a id="sym-1797811"></a>

## Eigen::internal::binary_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 112 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::binary_evaluator::InnerIterator::index() const
```

AST · строки 112–112

```
112 Возвращает m_id
```

<a id="sym-1797812"></a>

## Eigen::internal::binary_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 113 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::outer() const
```

Возвращает результат m_lhsIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает m_lhsIter.outer()
```

<a id="sym-1797813"></a>

## Eigen::internal::binary_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 114 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::row() const
```

AST · строки 114–114

```
114 Возвращает Lhs::IsRowMajor ? m_lhsIter.row() : index()
```

<a id="sym-1797814"></a>

## Eigen::internal::binary_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 115 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::col() const
```

AST · строки 115–115

```
115 Возвращает Lhs::IsRowMajor ? index() : m_lhsIter.col()
```

<a id="sym-1797815"></a>

## Eigen::internal::binary_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 117 · function

```
EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::InnerIterator::operator bool() const
```

Результат определяет оператор >= для левого операнда m_id и правого операнда 0.

Границы Ctags · строки 117–117

```
117 Возвращает m_id>=0
```

<a id="sym-1797816"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 133 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 133–140

```
134 Инициализирует — : m_functor(xpr.functor()), m_lhsImpl(xpr.lhs()), m_rhsImpl(xpr.rhs())
138 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
139 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797817"></a>

## Eigen::internal::binary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 142 · function

```
Index Eigen::internal::binary_evaluator::nonZerosEstimate() const
```

AST · строки 142–144

```
143 Возвращает m_lhsImpl.nonZerosEstimate() + m_rhsImpl.nonZerosEstimate()
```

<a id="sym-1797818"></a>

## Eigen::internal::binary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 169 · function

```
EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::InnerIterator::InnerIterator(const binary_evaluator & aEval,Index outer)
```

Границы Ctags с фрагментами · строки 169–173

```
172 Вызывает this->operator++()
```

<a id="sym-1797819"></a>

## Eigen::internal::binary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 175 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::binary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 175–192

```
177 Операция — ++m_id
178 Если (m_id<m_innerSize)
180   Объявляет — Scalar lhsVal = m_lhsEval.coeff(IsRowMajor?m_rhsIter.outer():m_id, IsRowMajor?m_id:m_rhsIter.outer());
182   Если (m_rhsIter && m_rhsIter.index()==m_id)
184     Записывает в m_value значение m_functor(lhsVal, m_rhsIter.value())
185     Операция — ++m_rhsIter
187   Иначе
188     Записывает в m_value значение m_functor(lhsVal, Scalar(0))
191 Возвращает *this
```

<a id="sym-1797820"></a>

## Eigen::internal::binary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 194 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::binary_evaluator::InnerIterator::value() const
```

AST · строки 194–194

```
194 Вызывает eigen_internal_assert(m_id<m_innerSize)
194 Возвращает m_value
```

<a id="sym-1797821"></a>

## Eigen::internal::binary_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 196 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::binary_evaluator::InnerIterator::index() const
```

AST · строки 196–196

```
196 Возвращает m_id
```

<a id="sym-1797822"></a>

## Eigen::internal::binary_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 197 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::outer() const
```

Возвращает результат m_rhsIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает m_rhsIter.outer()
```

<a id="sym-1797823"></a>

## Eigen::internal::binary_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 198 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::row() const
```

AST · строки 198–198

```
198 Возвращает IsRowMajor ? m_rhsIter.outer() : m_id
```

<a id="sym-1797824"></a>

## Eigen::internal::binary_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 199 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::col() const
```

AST · строки 199–199

```
199 Возвращает IsRowMajor ? m_id : m_rhsIter.outer()
```

<a id="sym-1797825"></a>

## Eigen::internal::binary_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 201 · function

```
EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::InnerIterator::operator bool() const
```

Результат определяет оператор < для левого операнда m_id и правого операнда m_innerSize.

Границы Ctags · строки 201–201

```
201 Возвращает m_id<m_innerSize
```

<a id="sym-1797826"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 218 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 218–226

```
219 Инициализирует — : m_functor(xpr.functor()), m_lhsImpl(xpr.lhs()), m_rhsImpl(xpr.rhs()), m_expr(xpr)
224 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
225 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797827"></a>

## Eigen::internal::binary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 228 · function

```
Index Eigen::internal::binary_evaluator::nonZerosEstimate() const
```

Возвращает результат m_expr.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает m_expr.size()
```

<a id="sym-1797828"></a>

## Eigen::internal::binary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 256 · function

```
EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::InnerIterator::InnerIterator(const binary_evaluator & aEval,Index outer)
```

Границы Ctags с фрагментами · строки 256–260

```
259 Вызывает this->operator++()
```

<a id="sym-1797829"></a>

## Eigen::internal::binary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 262 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::binary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 262–279

```
264 Операция — ++m_id
265 Если (m_id<m_innerSize)
267   Объявляет — Scalar rhsVal = m_rhsEval.coeff(IsRowMajor?m_lhsIter.outer():m_id, IsRowMajor?m_id:m_lhsIter.outer());
269   Если (m_lhsIter && m_lhsIter.index()==m_id)
271     Записывает в m_value значение m_functor(m_lhsIter.value(), rhsVal)
272     Операция — ++m_lhsIter
274   Иначе
275     Записывает в m_value значение m_functor(Scalar(0),rhsVal)
278 Возвращает *this
```

<a id="sym-1797830"></a>

## Eigen::internal::binary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 281 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::binary_evaluator::InnerIterator::value() const
```

AST · строки 281–281

```
281 Вызывает eigen_internal_assert(m_id<m_innerSize)
281 Возвращает m_value
```

<a id="sym-1797831"></a>

## Eigen::internal::binary_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 283 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::binary_evaluator::InnerIterator::index() const
```

AST · строки 283–283

```
283 Возвращает m_id
```

<a id="sym-1797832"></a>

## Eigen::internal::binary_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 284 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::outer() const
```

Возвращает результат m_lhsIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает m_lhsIter.outer()
```

<a id="sym-1797833"></a>

## Eigen::internal::binary_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 285 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::row() const
```

AST · строки 285–285

```
285 Возвращает IsRowMajor ? m_lhsIter.outer() : m_id
```

<a id="sym-1797834"></a>

## Eigen::internal::binary_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 286 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::binary_evaluator::InnerIterator::col() const
```

AST · строки 286–286

```
286 Возвращает IsRowMajor ? m_id : m_lhsIter.outer()
```

<a id="sym-1797835"></a>

## Eigen::internal::binary_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 288 · function

```
EIGEN_STRONG_INLINE Eigen::internal::binary_evaluator::InnerIterator::operator bool() const
```

Результат определяет оператор < для левого операнда m_id и правого операнда m_innerSize.

Границы Ctags · строки 288–288

```
288 Возвращает m_id<m_innerSize
```

<a id="sym-1797836"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 305 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 305–313

```
306 Инициализирует — : m_functor(xpr.functor()), m_lhsImpl(xpr.lhs()), m_rhsImpl(xpr.rhs()), m_expr(xpr)
311 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
312 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797837"></a>

## Eigen::internal::binary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 315 · function

```
Index Eigen::internal::binary_evaluator::nonZerosEstimate() const
```

Возвращает результат m_expr.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–317

```
316 Возвращает m_expr.size()
```

<a id="sym-1797838"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 339 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 339–339

```
339 Инициализирует — : Base(xpr)
339 Пустое тело функции.
```

<a id="sym-1797839"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 348 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 348–348

```
348 Инициализирует — : Base(xpr)
348 Пустое тело функции.
```

<a id="sym-1797840"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 357 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 357–357

```
357 Инициализирует — : Base(xpr)
357 Пустое тело функции.
```

<a id="sym-1797841"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 367 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 367–367

```
367 Инициализирует — : Base(xpr)
367 Пустое тело функции.
```

<a id="sym-1797842"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 377 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 377–377

```
377 Инициализирует — : Base(xpr)
377 Пустое тело функции.
```

<a id="sym-1797843"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 386 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 386–386

```
386 Инициализирует — : Base(xpr)
386 Пустое тело функции.
```

<a id="sym-1797844"></a>

## Eigen::internal::binary_evaluator::binary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 395 · function

```
Eigen::internal::binary_evaluator::binary_evaluator(const XprType & xpr)
```

AST · строки 395–395

```
395 Инициализирует — : Base(xpr)
395 Пустое тело функции.
```

<a id="sym-1797845"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 417 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_conjunction_evaluator::InnerIterator::InnerIterator(const sparse_conjunction_evaluator & aEval,Index outer)
```

Границы Ctags · строки 417–427

```
420 Цикл с условием — while (m_lhsIter && m_rhsIter && (m_lhsIter.index() != m_rhsIter.index()))
422   Если (m_lhsIter.index() < m_rhsIter.index())
423     Операция — ++m_lhsIter
424   Иначе
425     Операция — ++m_rhsIter
```

<a id="sym-1797846"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 429 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 429–441

```
431 Операция — ++m_lhsIter
432 Операция — ++m_rhsIter
433 Цикл с условием — while (m_lhsIter && m_rhsIter && (m_lhsIter.index() != m_rhsIter.index()))
435   Если (m_lhsIter.index() < m_rhsIter.index())
436     Операция — ++m_lhsIter
437   Иначе
438     Операция — ++m_rhsIter
440 Возвращает *this
```

<a id="sym-1797847"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 443 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::sparse_conjunction_evaluator::InnerIterator::value() const
```

AST · строки 443–443

```
443 Возвращает m_functor(m_lhsIter.value(), m_rhsIter.value())
```

<a id="sym-1797848"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 445 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::sparse_conjunction_evaluator::InnerIterator::index() const
```

Возвращает результат m_lhsIter.index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает m_lhsIter.index()
```

<a id="sym-1797849"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 446 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::outer() const
```

Возвращает результат m_lhsIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает m_lhsIter.outer()
```

<a id="sym-1797850"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 447 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::row() const
```

Возвращает результат m_lhsIter.row без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает m_lhsIter.row()
```

<a id="sym-1797851"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 448 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::col() const
```

Возвращает результат m_lhsIter.col без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает m_lhsIter.col()
```

<a id="sym-1797852"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 450 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator bool() const
```

Границы Ctags · строки 450–450

```
450 Возвращает (m_lhsIter && m_rhsIter)
```

<a id="sym-1797853"></a>

## Eigen::internal::sparse_conjunction_evaluator::sparse_conjunction_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 464 · function

```
Eigen::internal::sparse_conjunction_evaluator::sparse_conjunction_evaluator(const XprType & xpr)
```

AST · строки 464–471

```
465 Инициализирует — : m_functor(xpr.functor()), m_lhsImpl(xpr.lhs()), m_rhsImpl(xpr.rhs())
469 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
470 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797854"></a>

## Eigen::internal::sparse_conjunction_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 473 · function

```
Index Eigen::internal::sparse_conjunction_evaluator::nonZerosEstimate() const
```

AST · строки 473–475

```
474 Возвращает (std::min)(m_lhsImpl.nonZerosEstimate(), m_rhsImpl.nonZerosEstimate())
```

<a id="sym-1797855"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 504 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_conjunction_evaluator::InnerIterator::InnerIterator(const sparse_conjunction_evaluator & aEval,Index outer)
```

Границы Ctags · строки 504–506

```
506 Пустое тело функции.
```

<a id="sym-1797856"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 508 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 508–512

```
510 Операция — ++m_rhsIter
511 Возвращает *this
```

<a id="sym-1797857"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 514 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::sparse_conjunction_evaluator::InnerIterator::value() const
```

AST · строки 514–515

```
515 Возвращает m_functor(m_lhsEval.coeff(IsRowMajor?m_outer:m_rhsIter.index(),IsRowMajor?m_rhsIter.index():m_outer), m_rhsIter.value())
```

<a id="sym-1797858"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 517 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::sparse_conjunction_evaluator::InnerIterator::index() const
```

Возвращает результат m_rhsIter.index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–517

```
517 Возвращает m_rhsIter.index()
```

<a id="sym-1797859"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 518 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::outer() const
```

Возвращает результат m_rhsIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает m_rhsIter.outer()
```

<a id="sym-1797860"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 519 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::row() const
```

Возвращает результат m_rhsIter.row без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–519

```
519 Возвращает m_rhsIter.row()
```

<a id="sym-1797861"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 520 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::col() const
```

Возвращает результат m_rhsIter.col без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–520

```
520 Возвращает m_rhsIter.col()
```

<a id="sym-1797862"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 522 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator bool() const
```

Границы Ctags · строки 522–522

```
522 Возвращает m_rhsIter
```

<a id="sym-1797863"></a>

## Eigen::internal::sparse_conjunction_evaluator::sparse_conjunction_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 537 · function

```
Eigen::internal::sparse_conjunction_evaluator::sparse_conjunction_evaluator(const XprType & xpr)
```

AST · строки 537–544

```
538 Инициализирует — : m_functor(xpr.functor()), m_lhsImpl(xpr.lhs()), m_rhsImpl(xpr.rhs())
542 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
543 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797864"></a>

## Eigen::internal::sparse_conjunction_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 546 · function

```
Index Eigen::internal::sparse_conjunction_evaluator::nonZerosEstimate() const
```

Возвращает результат m_rhsImpl.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–548

```
547 Возвращает m_rhsImpl.nonZerosEstimate()
```

<a id="sym-1797865"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 577 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_conjunction_evaluator::InnerIterator::InnerIterator(const sparse_conjunction_evaluator & aEval,Index outer)
```

Границы Ctags · строки 577–579

```
579 Пустое тело функции.
```

<a id="sym-1797866"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 581 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 581–585

```
583 Операция — ++m_lhsIter
584 Возвращает *this
```

<a id="sym-1797867"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 587 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::sparse_conjunction_evaluator::InnerIterator::value() const
```

AST · строки 587–589

```
588 Возвращает m_functor(m_lhsIter.value(), m_rhsEval.coeff(IsRowMajor?m_outer:m_lhsIter.index(),IsRowMajor?m_lhsIter.index():m_outer))
```

<a id="sym-1797868"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 591 · function

```
EIGEN_STRONG_INLINE StorageIndex Eigen::internal::sparse_conjunction_evaluator::InnerIterator::index() const
```

Возвращает результат m_lhsIter.index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–591

```
591 Возвращает m_lhsIter.index()
```

<a id="sym-1797869"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 592 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::outer() const
```

Возвращает результат m_lhsIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает m_lhsIter.outer()
```

<a id="sym-1797870"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 593 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::row() const
```

Возвращает результат m_lhsIter.row без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает m_lhsIter.row()
```

<a id="sym-1797871"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 594 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_conjunction_evaluator::InnerIterator::col() const
```

Возвращает результат m_lhsIter.col без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–594

```
594 Возвращает m_lhsIter.col()
```

<a id="sym-1797872"></a>

## Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 596 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_conjunction_evaluator::InnerIterator::operator bool() const
```

Границы Ctags · строки 596–596

```
596 Возвращает m_lhsIter
```

<a id="sym-1797873"></a>

## Eigen::internal::sparse_conjunction_evaluator::sparse_conjunction_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 611 · function

```
Eigen::internal::sparse_conjunction_evaluator::sparse_conjunction_evaluator(const XprType & xpr)
```

AST · строки 611–618

```
612 Инициализирует — : m_functor(xpr.functor()), m_lhsImpl(xpr.lhs()), m_rhsImpl(xpr.rhs())
616 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<BinaryOp>::Cost)
617 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797874"></a>

## Eigen::internal::sparse_conjunction_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 620 · function

```
Index Eigen::internal::sparse_conjunction_evaluator::nonZerosEstimate() const
```

Возвращает результат m_lhsImpl.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–622

```
621 Возвращает m_lhsImpl.nonZerosEstimate()
```

<a id="sym-1797875"></a>

## Eigen::SparseMatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 638 · function

```
Derived & Eigen::SparseMatrixBase::operator +=(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 638–642

```
640 Вызывает call_assignment(derived(), other.derived(), internal::add_assign_op<Scalar,typename OtherDerived::Scalar>())
641 Возвращает derived()
```

<a id="sym-1797876"></a>

## Eigen::SparseMatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 646 · function

```
Derived & Eigen::SparseMatrixBase::operator -=(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 646–650

```
648 Вызывает call_assignment(derived(), other.derived(), internal::assign_op<Scalar,typename OtherDerived::Scalar>())
649 Возвращает derived()
```

<a id="sym-1797877"></a>

## Eigen::SparseMatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 655 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::SparseMatrixBase::operator -=(const SparseMatrixBase<OtherDerived> & other)
```

AST · строки 655–658

```
657 Возвращает derived() = derived() - other.derived()
```

<a id="sym-1797878"></a>

## Eigen::SparseMatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 663 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::SparseMatrixBase::operator +=(const SparseMatrixBase<OtherDerived> & other)
```

AST · строки 663–666

```
665 Возвращает derived() = derived() + other.derived()
```

<a id="sym-1797879"></a>

## Eigen::SparseMatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 670 · function

```
Derived & Eigen::SparseMatrixBase::operator +=(const DiagonalBase<OtherDerived> & other)
```

Границы Ctags · строки 670–674

```
672 Вызывает call_assignment_no_alias(derived(), other.derived(), internal::add_assign_op<Scalar,typename OtherDerived::Scalar>())
673 Возвращает derived()
```

<a id="sym-1797880"></a>

## Eigen::SparseMatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 678 · function

```
Derived & Eigen::SparseMatrixBase::operator -=(const DiagonalBase<OtherDerived> & other)
```

Границы Ctags · строки 678–682

```
680 Вызывает call_assignment_no_alias(derived(), other.derived(), internal::sub_assign_op<Scalar,typename OtherDerived::Scalar>())
681 Возвращает derived()
```

<a id="sym-1797881"></a>

## Eigen::SparseMatrixBase::cwiseProduct

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 687 · function

```
EIGEN_STRONG_INLINE const typename SparseMatrixBase<Derived>::CwiseProductDenseReturnType::Type Eigen::SparseMatrixBase::cwiseProduct(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 687–690

```
689 Возвращает typename CwiseProductDenseReturnType<OtherDerived>::Type(derived(), other.derived())
```

<a id="sym-1797882"></a>

## Eigen::operator +

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 694 · function

```
EIGEN_STRONG_INLINE const CwiseBinaryOp<internal::scalar_sum_op<typename DenseDerived::Scalar,typename SparseDerived::Scalar>,const DenseDerived,const SparseDerived> Eigen::operator +(const MatrixBase<DenseDerived> & a,const SparseMatrixBase<SparseDerived> & b)
```

AST · строки 694–697

```
696 Возвращает CwiseBinaryOp<internal::scalar_sum_op<typename DenseDerived::Scalar,typename SparseDerived::Scalar>, const DenseDerived, const SparseDerived>(a.derived(), b.derived())
```

<a id="sym-1797883"></a>

## Eigen::operator +

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 701 · function

```
EIGEN_STRONG_INLINE const CwiseBinaryOp<internal::scalar_sum_op<typename SparseDerived::Scalar,typename DenseDerived::Scalar>,const SparseDerived,const DenseDerived> Eigen::operator +(const SparseMatrixBase<SparseDerived> & a,const MatrixBase<DenseDerived> & b)
```

AST · строки 701–704

```
703 Возвращает CwiseBinaryOp<internal::scalar_sum_op<typename SparseDerived::Scalar,typename DenseDerived::Scalar>, const SparseDerived, const DenseDerived>(a.derived(), b.derived())
```

<a id="sym-1797884"></a>

## Eigen::operator -

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 708 · function

```
EIGEN_STRONG_INLINE const CwiseBinaryOp<internal::scalar_difference_op<typename DenseDerived::Scalar,typename SparseDerived::Scalar>,const DenseDerived,const SparseDerived> Eigen::operator -(const MatrixBase<DenseDerived> & a,const SparseMatrixBase<SparseDerived> & b)
```

AST · строки 708–711

```
710 Возвращает CwiseBinaryOp<internal::scalar_difference_op<typename DenseDerived::Scalar,typename SparseDerived::Scalar>, const DenseDerived, const SparseDerived>(a.derived(), b.derived())
```

<a id="sym-1797885"></a>

## Eigen::operator -

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseBinaryOp.h, строка 715 · function

```
EIGEN_STRONG_INLINE const CwiseBinaryOp<internal::scalar_difference_op<typename SparseDerived::Scalar,typename DenseDerived::Scalar>,const SparseDerived,const DenseDerived> Eigen::operator -(const SparseMatrixBase<SparseDerived> & a,const MatrixBase<DenseDerived> & b)
```

AST · строки 715–718

```
717 Возвращает CwiseBinaryOp<internal::scalar_difference_op<typename SparseDerived::Scalar,typename DenseDerived::Scalar>, const SparseDerived, const DenseDerived>(a.derived(), b.derived())
```

<a id="sym-1797886"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 31 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

AST · строки 31–35

```
31 Инициализирует — : m_functor(op.functor()), m_argImpl(op.nestedExpression())
33 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<UnaryOp>::Cost)
34 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797887"></a>

## Eigen::internal::unary_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 37 · function

```
Index Eigen::internal::unary_evaluator::nonZerosEstimate() const
```

Возвращает результат m_argImpl.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает m_argImpl.nonZerosEstimate()
```

<a id="sym-1797888"></a>

## Eigen::internal::unary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 57 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::InnerIterator(const unary_evaluator & unaryOp,Index outer)
```

Границы Ctags · строки 57–59

```
59 Пустое тело функции.
```

<a id="sym-1797889"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 61 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::unary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 61–62

```
62 Вызывает Base::operator++()
62 Возвращает *this
```

<a id="sym-1797890"></a>

## Eigen::internal::unary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 64 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::unary_evaluator::InnerIterator::value() const
```

AST · строки 64–64

```
64 Возвращает m_functor(Base::value())
```

<a id="sym-1797891"></a>

## Eigen::internal::unary_evaluator::InnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 69 · prototype

```
Scalar & Eigen::internal::unary_evaluator::InnerIterator::valueRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1797892"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 86 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

AST · строки 86–90

```
86 Инициализирует — : m_functor(op.functor()), m_argImpl(op.nestedExpression())
88 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(functor_traits<ViewOp>::Cost)
89 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797893"></a>

## Eigen::internal::unary_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 108 · function

```
EIGEN_STRONG_INLINE Eigen::internal::unary_evaluator::InnerIterator::InnerIterator(const unary_evaluator & unaryOp,Index outer)
```

Границы Ctags · строки 108–110

```
110 Пустое тело функции.
```

<a id="sym-1797894"></a>

## Eigen::internal::unary_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 112 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::unary_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 112–113

```
113 Вызывает Base::operator++()
113 Возвращает *this
```

<a id="sym-1797895"></a>

## Eigen::internal::unary_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 115 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::unary_evaluator::InnerIterator::value() const
```

AST · строки 115–115

```
115 Возвращает m_functor(Base::value())
```

<a id="sym-1797896"></a>

## Eigen::internal::unary_evaluator::InnerIterator::valueRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 116 · function

```
EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::InnerIterator::valueRef()
```

Границы Ctags · строки 116–116

```
116 Возвращает m_functor(Base::valueRef())
```

<a id="sym-1797897"></a>

## Eigen::SparseMatrixBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 126 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::SparseMatrixBase::operator *=(const Scalar & other)
```

AST · строки 126–134

```
128 Операция — typedef typename internal::evaluator<Derived>::InnerIterator EvalIterator;
129 Объявляет — internal::evaluator<Derived> thisEval(derived());
130 Цикл — for (Index j=0; j<outerSize(); ++j)
131   Цикл — for (EvalIterator i(thisEval,j); i; ++i)
132     Обновляет i.valueRef() операцией *= с other
133 Возвращает derived()
```

<a id="sym-1797898"></a>

## Eigen::SparseMatrixBase::operator /=

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseCwiseUnaryOp.h, строка 138 · function

```
EIGEN_STRONG_INLINE Derived & Eigen::SparseMatrixBase::operator /=(const Scalar & other)
```

AST · строки 138–146

```
140 Операция — typedef typename internal::evaluator<Derived>::InnerIterator EvalIterator;
141 Объявляет — internal::evaluator<Derived> thisEval(derived());
142 Цикл — for (Index j=0; j<outerSize(); ++j)
143   Цикл — for (EvalIterator i(thisEval,j); i; ++i)
144     Обновляет i.valueRef() операцией /= с other
145 Возвращает derived()
```

<a id="sym-1797899"></a>

## Eigen::internal::sparse_time_dense_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 34 · function

```
void Eigen::internal::sparse_time_dense_product_impl::run(const SparseLhsType & lhs,const DenseRhsType & rhs,DenseResType & res,const typename Res::Scalar & alpha)
```

AST с фрагментами · строки 34–62

```
36 Объявляет — LhsEval lhsEval(lhs);
38 Объявляет — Index n = lhs.outerSize();
39 Ветка препроцессора — #ifdef EIGEN_HAS_OPENMP
40   Вызывает Eigen::initParallel()
41   Объявляет — Index threads = Eigen::nbThreads();
44 Цикл — for(Index c=0; c<rhs.cols(); ++c)
46   Ветка препроцессора — #ifdef EIGEN_HAS_OPENMP
49     Если (threads>1 && lhsEval.nonZerosEstimate() > 20000)
51       Операция — #pragma omp parallel for schedule(dynamic,(n+threads*4-1)/(threads*4)) num_threads(threads)
52       Цикл — for(Index i=0; i<n; ++i)
53         Вызывает processRow(lhsEval,rhs,res,alpha,i,c)
55     Фрагмент с неоднозначным синтаксисом — else
58   Цикл — for(Index i=0; i<n; ++i)
59     Вызывает processRow(lhsEval,rhs,res,alpha,i,c)
```

<a id="sym-1797900"></a>

## Eigen::internal::sparse_time_dense_product_impl::processRow

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 64 · function

```
void Eigen::internal::sparse_time_dense_product_impl::processRow(const LhsEval & lhsEval,const DenseRhsType & rhs,DenseResType & res,const typename Res::Scalar & alpha,Index i,Index col)
```

AST · строки 64–70

```
66 Объявляет — typename Res::Scalar tmp(0);
67 Цикл — for(LhsInnerIterator it(lhsEval,i); it ;++it)
68   Обновляет tmp операцией += с it.value() * rhs.coeff(it.index(),col)
69 Обновляет res.coeffRef(i,col) операцией += с alpha * tmp
```

<a id="sym-1797901"></a>

## Eigen::internal::sparse_time_dense_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 93 · function

```
void Eigen::internal::sparse_time_dense_product_impl::run(const SparseLhsType & lhs,const DenseRhsType & rhs,DenseResType & res,const AlphaType & alpha)
```

AST · строки 93–106

```
95 Объявляет — LhsEval lhsEval(lhs);
96 Цикл — for(Index c=0; c<rhs.cols(); ++c)
98   Цикл — for(Index j=0; j<lhs.outerSize(); ++j)
101     Объявляет — typename ScalarBinaryOpTraits<AlphaType, typename Rhs::Scalar>::ReturnType rhs_j(alpha * rhs.coeff(j,c));
102     Цикл — for(LhsInnerIterator it(lhsEval,j); it ;++it)
103       Обновляет res.coeffRef(it.index(),c) операцией += с it.value() * rhs_j
```

<a id="sym-1797902"></a>

## Eigen::internal::sparse_time_dense_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 117 · function

```
void Eigen::internal::sparse_time_dense_product_impl::run(const SparseLhsType & lhs,const DenseRhsType & rhs,DenseResType & res,const typename Res::Scalar & alpha)
```

AST с фрагментами · строки 117–139

```
119 Объявляет — Index n = lhs.rows();
120 Объявляет — LhsEval lhsEval(lhs);
122 Ветка препроцессора — #ifdef EIGEN_HAS_OPENMP
123   Вызывает Eigen::initParallel()
124   Объявляет — Index threads = Eigen::nbThreads();
127   Если (threads>1 && lhsEval.nonZerosEstimate()*rhs.cols() > 20000)
129     Операция — #pragma omp parallel for schedule(dynamic,(n+threads*4-1)/(threads*4)) num_threads(threads)
130     Цикл — for(Index i=0; i<n; ++i)
131       Вызывает processRow(lhsEval,rhs,res,alpha,i)
133   Фрагмент с неоднозначным синтаксисом — else
136 Цикл — for(Index i=0; i<n; ++i)
137   Вызывает processRow(lhsEval, rhs, res, alpha, i)
```

<a id="sym-1797903"></a>

## Eigen::internal::sparse_time_dense_product_impl::processRow

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 141 · function

```
void Eigen::internal::sparse_time_dense_product_impl::processRow(const LhsEval & lhsEval,const DenseRhsType & rhs,Res & res,const typename Res::Scalar & alpha,Index i)
```

AST · строки 141–146

```
143 Объявляет — typename Res::RowXpr res_i(res.row(i));
144 Цикл — for(LhsInnerIterator it(lhsEval,i); it ;++it)
145   Обновляет res_i операцией += с (alpha*it.value()) * rhs.row(it.index())
```

<a id="sym-1797904"></a>

## Eigen::internal::sparse_time_dense_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 156 · function

```
void Eigen::internal::sparse_time_dense_product_impl::run(const SparseLhsType & lhs,const DenseRhsType & rhs,DenseResType & res,const typename Res::Scalar & alpha)
```

AST · строки 156–165

```
158 Объявляет — evaluator<Lhs> lhsEval(lhs);
159 Цикл — for(Index j=0; j<lhs.outerSize(); ++j)
161   Объявляет — typename Rhs::ConstRowXpr rhs_j(rhs.row(j));
162   Цикл — for(LhsInnerIterator it(lhsEval,j); it ;++it)
163     Обновляет res.row(it.index()) операцией += с (alpha*it.value()) * rhs_j
```

<a id="sym-1797905"></a>

## Eigen::internal::sparse_time_dense_product

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 169 · function

```
void Eigen::internal::sparse_time_dense_product(const SparseLhsType & lhs,const DenseRhsType & rhs,DenseResType & res,const AlphaType & alpha)
```

AST · строки 169–172

```
171 Вызывает sparse_time_dense_product_impl<SparseLhsType,DenseRhsType,DenseResType, AlphaType>::run(lhs, rhs, res, alpha)
```

<a id="sym-1797906"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 185 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 185–192

```
187 Операция — typedef typename nested_eval<Lhs,((Rhs::Flags&RowMajorBit)==0) ? 1 : Rhs::ColsAtCompileTime>::type LhsNested;
188 Операция — typedef typename nested_eval<Rhs,((Lhs::Flags&RowMajorBit)==0) ? 1 : Dynamic>::type RhsNested;
189 Объявляет — LhsNested lhsNested(lhs);
190 Объявляет — RhsNested rhsNested(rhs);
191 Вызывает internal::sparse_time_dense_product(lhsNested, rhsNested, dst, alpha)
```

<a id="sym-1797907"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 207 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dst & dst,const Lhs & lhs,const Rhs & rhs,const Scalar & alpha)
```

AST · строки 207–217

```
209 Операция — typedef typename nested_eval<Lhs,((Rhs::Flags&RowMajorBit)==0) ? Dynamic : 1>::type LhsNested;
210 Операция — typedef typename nested_eval<Rhs,((Lhs::Flags&RowMajorBit)==RowMajorBit) ? 1 : Lhs::RowsAtCompileTime>::type RhsNested;
211 Объявляет — LhsNested lhsNested(lhs);
212 Объявляет — RhsNested rhsNested(rhs);
215 Объявляет — Transpose<Dst> dstT(dst);
216 Вызывает internal::sparse_time_dense_product(rhsNested.transpose(), lhsNested.transpose(), dstT, alpha)
```

<a id="sym-1797908"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 254 · function

```
Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::InnerIterator(const sparse_dense_outer_product_evaluator & xprEval,Index outer)
```

AST · строки 254–259

```
255 Инициализирует — : LhsIterator(xprEval.m_lhsXprImpl, 0), m_outer(outer), m_empty(false), m_factor(get(xprEval.m_rhsXprImpl, outer, typename internal::traits<ActualRhs>::StorageKind() ))
259 Пустое тело функции.
```

<a id="sym-1797909"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 261 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::outer() const
```

AST · строки 261–261

```
261 Возвращает m_outer
```

<a id="sym-1797910"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 262 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::row() const
```

AST · строки 262–262

```
262 Возвращает NeedToTranspose ? m_outer : LhsIterator::index()
```

<a id="sym-1797911"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 263 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::col() const
```

AST · строки 263–263

```
263 Возвращает NeedToTranspose ? LhsIterator::index() : m_outer
```

<a id="sym-1797912"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 265 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::value() const
```

AST · строки 265–265

```
265 Возвращает LhsIterator::value() * m_factor
```

<a id="sym-1797913"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 266 · function

```
EIGEN_STRONG_INLINE Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::operator bool() const
```

Границы Ctags с фрагментами · строки 266–266

```
266 Возвращает LhsIterator::operator bool() && (!m_empty)
```

<a id="sym-1797914"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::get

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 269 · function

```
Scalar Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::get(const RhsEval & rhs,Index outer,Dense=Dense ()) const
```

Возвращает результат rhs.coeff с аргументами outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает rhs.coeff(outer)
```

<a id="sym-1797915"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::get

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 274 · function

```
Scalar Eigen::internal::sparse_dense_outer_product_evaluator::InnerIterator::get(const RhsEval & rhs,Index outer,Sparse=Sparse ())
```

AST · строки 274–281

```
276 Объявляет — typename RhsEval::InnerIterator it(rhs, outer);
277 Если (it && it.index()==0 && it.value()!=Scalar(0))
278   Возвращает it.value()
279 Записывает в m_empty значение true
280 Возвращает Scalar(0)
```

<a id="sym-1797916"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::sparse_dense_outer_product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 288 · function

```
Eigen::internal::sparse_dense_outer_product_evaluator::sparse_dense_outer_product_evaluator(const Lhs1 & lhs,const ActualRhs & rhs)
```

AST · строки 288–292

```
289 Инициализирует — : m_lhs(lhs), m_lhsXprImpl(m_lhs), m_rhsXprImpl(rhs)
291 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797917"></a>

## Eigen::internal::sparse_dense_outer_product_evaluator::sparse_dense_outer_product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 295 · function

```
Eigen::internal::sparse_dense_outer_product_evaluator::sparse_dense_outer_product_evaluator(const ActualRhs & rhs,const Lhs1 & lhs)
```

AST · строки 295–299

```
296 Инициализирует — : m_lhs(lhs), m_lhsXprImpl(m_lhs), m_rhsXprImpl(rhs)
298 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1797918"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 317 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 317–319

```
318 Инициализирует — : Base(xpr.lhs(), xpr.rhs())
319 Пустое тело функции.
```

<a id="sym-1797919"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDenseProduct.h, строка 332 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 332–334

```
333 Инициализирует — : Base(xpr.lhs(), xpr.rhs())
334 Пустое тело функции.
```

<a id="sym-1797920"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 45 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 45–45

```
45 Инициализирует — : Base(xpr.rhs(), xpr.lhs().diagonal())
45 Пустое тело функции.
```

<a id="sym-1797921"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 56 · function

```
Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

AST · строки 56–56

```
56 Инициализирует — : Base(xpr.lhs(), xpr.rhs().diagonal().transpose())
56 Пустое тело функции.
```

<a id="sym-1797922"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 70 · function

```
Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::InnerIterator(const sparse_diagonal_product_evaluator & xprEval,Index outer)
```

AST · строки 70–73

```
71 Инициализирует — : SparseXprInnerIterator(xprEval.m_sparseXprImpl, outer), m_coeff(xprEval.m_diagCoeffImpl.coeff(outer))
73 Пустое тело функции.
```

<a id="sym-1797923"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 75 · function

```
EIGEN_STRONG_INLINE Scalar Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::value() const
```

AST · строки 75–75

```
75 Возвращает m_coeff * SparseXprInnerIterator::value()
```

<a id="sym-1797924"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::sparse_diagonal_product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 80 · function

```
Eigen::internal::sparse_diagonal_product_evaluator::sparse_diagonal_product_evaluator(const SparseXprType & sparseXpr,const DiagonalCoeffType & diagCoeff)
```

AST · строки 80–82

```
81 Инициализирует — : m_sparseXprImpl(sparseXpr), m_diagCoeffImpl(diagCoeff)
82 Пустое тело функции.
```

<a id="sym-1797925"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 84 · function

```
Index Eigen::internal::sparse_diagonal_product_evaluator::nonZerosEstimate() const
```

Возвращает результат m_sparseXprImpl.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает m_sparseXprImpl.nonZerosEstimate()
```

<a id="sym-1797926"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 105 · function

```
Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::InnerIterator(const sparse_diagonal_product_evaluator & xprEval,Index outer)
```

AST · строки 105–107

```
106 Инициализирует — : m_sparseIter(xprEval.m_sparseXprEval, outer), m_diagCoeffNested(xprEval.m_diagCoeffNested)
107 Пустое тело функции.
```

<a id="sym-1797927"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::value

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 109 · function

```
Scalar Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::value() const
```

AST · строки 109–109

```
109 Возвращает m_sparseIter.value() * m_diagCoeffNested.coeff(index())
```

<a id="sym-1797928"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::index

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 110 · function

```
StorageIndex Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::index() const
```

Возвращает результат m_sparseIter.index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает m_sparseIter.index()
```

<a id="sym-1797929"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::outer

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 111 · function

```
Index Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::outer() const
```

Возвращает результат m_sparseIter.outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает m_sparseIter.outer()
```

<a id="sym-1797930"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::col

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 112 · function

```
Index Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::col() const
```

AST · строки 112–112

```
112 Возвращает SparseXprType::IsRowMajor ? m_sparseIter.index() : m_sparseIter.outer()
```

<a id="sym-1797931"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::row

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 113 · function

```
Index Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::row() const
```

AST · строки 113–113

```
113 Возвращает SparseXprType::IsRowMajor ? m_sparseIter.outer() : m_sparseIter.index()
```

<a id="sym-1797932"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::operator ++

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 115 · function

```
EIGEN_STRONG_INLINE InnerIterator & Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::operator ++()
```

Границы Ctags · строки 115–115

```
115 Операция — ++m_sparseIter
115 Возвращает *this
```

<a id="sym-1797933"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::operator bool

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 116 · function

```
Eigen::internal::sparse_diagonal_product_evaluator::InnerIterator::operator bool() const
```

Границы Ctags · строки 116–116

```
116 Возвращает m_sparseIter
```

<a id="sym-1797934"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::sparse_diagonal_product_evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 123 · function

```
Eigen::internal::sparse_diagonal_product_evaluator::sparse_diagonal_product_evaluator(const SparseXprType & sparseXpr,const DiagCoeffType & diagCoeff)
```

AST · строки 123–125

```
124 Инициализирует — : m_sparseXprEval(sparseXpr), m_diagCoeffNested(diagCoeff)
125 Пустое тело функции.
```

<a id="sym-1797935"></a>

## Eigen::internal::sparse_diagonal_product_evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDiagonalProduct.h, строка 127 · function

```
Index Eigen::internal::sparse_diagonal_product_evaluator::nonZerosEstimate() const
```

Возвращает результат m_sparseXprEval.nonZerosEstimate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает m_sparseXprEval.nonZerosEstimate()
```

<a id="sym-1797936"></a>

## Eigen::SparseMatrixBase::dot

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDot.h, строка 18 · function

```
internal::traits<Derived>::Scalar Eigen::SparseMatrixBase::dot(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 18–38

```
20 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
21 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
22 Вызывает EIGEN_STATIC_ASSERT_SAME_VECTOR_SIZE(Derived,OtherDerived)
23 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
26 Вызывает eigen_assert(size() == other.size())
27 Вызывает eigen_assert(other.size()>0 && "you are using a non initialized vector")
29 Объявляет — internal::evaluator<Derived> thisEval(derived());
30 Объявляет — typename internal::evaluator<Derived>::InnerIterator i(thisEval, 0);
31 Объявляет — Scalar res(0);
32 Цикл с условием — while (i)
34   Обновляет res операцией += с numext::conj(i.value()) * other.coeff(i.index())
35   Операция — ++i
37 Возвращает res
```

<a id="sym-1797937"></a>

## Eigen::SparseMatrixBase::dot

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDot.h, строка 43 · function

```
internal::traits<Derived>::Scalar Eigen::SparseMatrixBase::dot(const SparseMatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 43–73

```
45 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
46 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
47 Вызывает EIGEN_STATIC_ASSERT_SAME_VECTOR_SIZE(Derived,OtherDerived)
48 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
51 Вызывает eigen_assert(size() == other.size())
53 Объявляет — internal::evaluator<Derived> thisEval(derived());
54 Объявляет — typename internal::evaluator<Derived>::InnerIterator i(thisEval, 0);
56 Объявляет — internal::evaluator<OtherDerived> otherEval(other.derived());
57 Объявляет — typename internal::evaluator<OtherDerived>::InnerIterator j(otherEval, 0);
59 Объявляет — Scalar res(0);
60 Цикл с условием — while (i && j)
62   Если (i.index()==j.index())
64     Обновляет res операцией += с numext::conj(i.value()) * j.value()
65     Операция — ++i
65     Операция — ++j
67   Иначе
67     Если (i.index()<j.index())
68       Операция — ++i
69     Иначе
70       Операция — ++j
72 Возвращает res
```

<a id="sym-1797938"></a>

## Eigen::SparseMatrixBase::squaredNorm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDot.h, строка 77 · function

```
NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::SparseMatrixBase::squaredNorm() const
```

AST · строки 77–80

```
79 Возвращает numext::real((*this).cwiseAbs2().sum())
```

<a id="sym-1797939"></a>

## Eigen::SparseMatrixBase::norm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDot.h, строка 84 · function

```
NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::SparseMatrixBase::norm() const
```

AST · строки 84–88

```
86 Объявляет — using std::sqrt;
87 Возвращает sqrt(squaredNorm())
```

<a id="sym-1797940"></a>

## Eigen::SparseMatrixBase::blueNorm

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseDot.h, строка 92 · function

```
NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::SparseMatrixBase::blueNorm() const
```

Возвращает результат internal::blueNorm_impl с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает internal::blueNorm_impl(*this)
```

<a id="sym-1797941"></a>

## Eigen::SparseMatrixBase::isApprox

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseFuzzy.h, строка 17 · function

```
bool Eigen::SparseMatrixBase::isApprox(const SparseMatrixBase<OtherDerived> & other,const RealScalar & prec) const
```

AST · строки 17–25

```
19 Объявляет — const typename internal::nested_eval<Derived,2,PlainObject>::type actualA(derived());
20 Объявляет — typename internal::conditional<bool(IsRowMajor)==bool(OtherDerived::IsRowMajor), const typename internal::nested_eval<OtherDerived,2,PlainObject>::type, const PlainObject>::type actualB(other.derived());
24 Возвращает (actualA - actualB).squaredNorm() <= prec * prec * numext::mini(actualA.squaredNorm(), actualB.squaredNorm())
```

<a id="sym-1797942"></a>

## Eigen::SparseMapBase::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 79 · function

```
Index Eigen::SparseMapBase::rows() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_outerSize, при ложном — m_innerSize.

AST · строки 79–79

```
79 Возвращает IsRowMajor ? m_outerSize : m_innerSize
```

<a id="sym-1797943"></a>

## Eigen::SparseMapBase::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 81 · function

```
Index Eigen::SparseMapBase::cols() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_innerSize, при ложном — m_outerSize.

AST · строки 81–81

```
81 Возвращает IsRowMajor ? m_innerSize : m_outerSize
```

<a id="sym-1797944"></a>

## Eigen::SparseMapBase::innerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 83 · function

```
Index Eigen::SparseMapBase::innerSize() const
```

AST · строки 83–83

```
83 Возвращает m_innerSize
```

<a id="sym-1797945"></a>

## Eigen::SparseMapBase::outerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 85 · function

```
Index Eigen::SparseMapBase::outerSize() const
```

AST · строки 85–85

```
85 Возвращает m_outerSize
```

<a id="sym-1797946"></a>

## Eigen::SparseMapBase::nonZeros

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 87 · function

```
Index Eigen::SparseMapBase::nonZeros() const
```

Возвращает результат индексирования m_zero_nnz значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа m_zero_nnz.

AST · строки 87–87

```
87 Возвращает m_zero_nnz[1]
```

<a id="sym-1797947"></a>

## Eigen::SparseMapBase::isCompressed

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 90 · function

```
bool Eigen::SparseMapBase::isCompressed() const
```

Результат определяет оператор == для левого операнда m_innerNonZeros и правого операнда 0.

AST · строки 90–90

```
90 Возвращает m_innerNonZeros==0
```

<a id="sym-1797948"></a>

## Eigen::SparseMapBase::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 95 · function

```
const Scalar * Eigen::SparseMapBase::valuePtr() const
```

AST · строки 95–95

```
95 Возвращает m_values
```

<a id="sym-1797949"></a>

## Eigen::SparseMapBase::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 97 · function

```
const StorageIndex * Eigen::SparseMapBase::innerIndexPtr() const
```

AST · строки 97–97

```
97 Возвращает m_innerIndices
```

<a id="sym-1797950"></a>

## Eigen::SparseMapBase::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 99 · function

```
const StorageIndex * Eigen::SparseMapBase::outerIndexPtr() const
```

AST · строки 99–99

```
99 Возвращает m_outerIndex
```

<a id="sym-1797951"></a>

## Eigen::SparseMapBase::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 101 · function

```
const StorageIndex * Eigen::SparseMapBase::innerNonZeroPtr() const
```

AST · строки 101–101

```
101 Возвращает m_innerNonZeros
```

<a id="sym-1797952"></a>

## Eigen::SparseMapBase::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 105 · function

```
Scalar Eigen::SparseMapBase::coeff(Index row,Index col) const
```

AST · строки 105–122

```
107 Объявляет — const Index outer = IsRowMajor ? row : col;
108 Объявляет — const Index inner = IsRowMajor ? col : row;
110 Объявляет — Index start = m_outerIndex[outer];
111 Объявляет — Index end = isCompressed() ? m_outerIndex[outer+1] : start + m_innerNonZeros[outer];
112 Если (start==end)
113   Возвращает Scalar(0)
114 Иначе
114   Если (end>0 && inner==m_innerIndices[end-1])
115     Возвращает m_values[end-1]
119 Объявляет — const StorageIndex* r = std::lower_bound(&m_innerIndices[start],&m_innerIndices[end-1],inner);
120 Объявляет — const Index id = r-&m_innerIndices[0];
121 Возвращает ((*r==inner) && (id<end)) ? m_values[id] : Scalar(0)
```

<a id="sym-1797953"></a>

## Eigen::SparseMapBase::SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 124 · function

```
Eigen::SparseMapBase::SparseMapBase(Index rows,Index cols,Index nnz,IndexPointer outerIndexPtr,IndexPointer innerIndexPtr,ScalarPointer valuePtr,IndexPointer innerNonZerosPtr=0)
```

AST · строки 124–128

```
126 Инициализирует — : m_outerSize(IsRowMajor?rows:cols), m_innerSize(IsRowMajor?cols:rows), m_zero_nnz(0,internal::convert_index<StorageIndex>(nnz)), m_outerIndex(outerIndexPtr), m_innerIndices(innerIndexPtr), m_values(valuePtr), m_innerNonZeros(innerNonZerosPtr)
128 Пустое тело функции.
```

<a id="sym-1797954"></a>

## Eigen::SparseMapBase::SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 131 · function

```
Eigen::SparseMapBase::SparseMapBase(Index size,Index nnz,IndexPointer innerIndexPtr,ScalarPointer valuePtr)
```

AST · строки 131–134

```
132 Инициализирует — : m_outerSize(1), m_innerSize(size), m_zero_nnz(0,internal::convert_index<StorageIndex>(nnz)), m_outerIndex(m_zero_nnz.data()), m_innerIndices(innerIndexPtr), m_values(valuePtr), m_innerNonZeros(0)
134 Пустое тело функции.
```

<a id="sym-1797955"></a>

## Eigen::SparseMapBase::~SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 137 · function

```
Eigen::SparseMapBase::~SparseMapBase()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1797956"></a>

## Eigen::SparseMapBase::SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 140 · function

```
Eigen::SparseMapBase::SparseMapBase()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1797957"></a>

## Eigen::SparseMapBase::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 170 · function

```
Scalar * Eigen::SparseMapBase::valuePtr()
```

AST · строки 170–170

```
170 Возвращает Base::m_values
```

<a id="sym-1797958"></a>

## Eigen::SparseMapBase::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 172 · function

```
StorageIndex * Eigen::SparseMapBase::innerIndexPtr()
```

AST · строки 172–172

```
172 Возвращает Base::m_innerIndices
```

<a id="sym-1797959"></a>

## Eigen::SparseMapBase::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 174 · function

```
StorageIndex * Eigen::SparseMapBase::outerIndexPtr()
```

AST · строки 174–174

```
174 Возвращает Base::m_outerIndex
```

<a id="sym-1797960"></a>

## Eigen::SparseMapBase::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 176 · function

```
StorageIndex * Eigen::SparseMapBase::innerNonZeroPtr()
```

AST · строки 176–176

```
176 Возвращает Base::m_innerNonZeros
```

<a id="sym-1797961"></a>

## Eigen::SparseMapBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 180 · function

```
Scalar & Eigen::SparseMapBase::coeffRef(Index row,Index col)
```

Границы Ctags · строки 180–193

```
182 Объявляет — const Index outer = IsRowMajor ? row : col;
183 Объявляет — const Index inner = IsRowMajor ? col : row;
185 Объявляет — Index start = Base::m_outerIndex[outer];
186 Объявляет — Index end = Base::isCompressed() ? Base::m_outerIndex[outer+1] : start + Base::m_innerNonZeros[outer];
187 Вызывает eigen_assert(end>=start && "you probably called coeffRef on a non finalized matrix")
188 Вызывает eigen_assert(end>start && "coeffRef cannot be called on a zero coefficient")
189 Объявляет — StorageIndex* r = std::lower_bound(&Base::m_innerIndices[start],&Base::m_innerIndices[end],inner);
190 Объявляет — const Index id = r - &Base::m_innerIndices[0];
191 Вызывает eigen_assert((*r==inner) && (id<end) && "coeffRef cannot be called on a zero coefficient")
192 Возвращает const_cast<Scalar*>(Base::m_values)[id]
```

<a id="sym-1797962"></a>

## Eigen::SparseMapBase::SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 195 · function

```
Eigen::SparseMapBase::SparseMapBase(Index rows,Index cols,Index nnz,StorageIndex * outerIndexPtr,StorageIndex * innerIndexPtr,Scalar * valuePtr,StorageIndex * innerNonZerosPtr=0)
```

AST · строки 195–198

```
197 Инициализирует — : Base(rows, cols, nnz, outerIndexPtr, innerIndexPtr, valuePtr, innerNonZerosPtr)
198 Пустое тело функции.
```

<a id="sym-1797963"></a>

## Eigen::SparseMapBase::SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 201 · function

```
Eigen::SparseMapBase::SparseMapBase(Index size,Index nnz,StorageIndex * innerIndexPtr,Scalar * valuePtr)
```

AST · строки 201–203

```
202 Инициализирует — : Base(size, nnz, innerIndexPtr, valuePtr)
203 Пустое тело функции.
```

<a id="sym-1797964"></a>

## Eigen::SparseMapBase::~SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 206 · function

```
Eigen::SparseMapBase::~SparseMapBase()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-1797965"></a>

## Eigen::SparseMapBase::SparseMapBase

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 209 · function

```
Eigen::SparseMapBase::SparseMapBase()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1797966"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 245 · function

```
Eigen::Map::Map(Index rows,Index cols,Index nnz,StorageIndex * outerIndexPtr,StorageIndex * innerIndexPtr,Scalar * valuePtr,StorageIndex * innerNonZerosPtr=0)
```

AST · строки 245–248

```
247 Инициализирует — : Base(rows, cols, nnz, outerIndexPtr, innerIndexPtr, valuePtr, innerNonZerosPtr)
248 Пустое тело функции.
```

<a id="sym-1797967"></a>

## Eigen::Map::~Map

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 251 · function

```
Eigen::Map::~Map()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-1797968"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 270 · function

```
Eigen::Map::Map(Index rows,Index cols,Index nnz,const StorageIndex * outerIndexPtr,const StorageIndex * innerIndexPtr,const Scalar * valuePtr,const StorageIndex * innerNonZerosPtr=0)
```

AST · строки 270–273

```
272 Инициализирует — : Base(rows, cols, nnz, outerIndexPtr, innerIndexPtr, valuePtr, innerNonZerosPtr)
273 Пустое тело функции.
```

<a id="sym-1797969"></a>

## Eigen::Map::~Map

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 276 · function

```
Eigen::Map::~Map()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1797970"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 287 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 287–287

```
287 Инициализирует — : Base()
287 Пустое тело функции.
```

<a id="sym-1797971"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 288 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 288–288

```
288 Инициализирует — : Base(mat)
288 Пустое тело функции.
```

<a id="sym-1797972"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 297 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 297–297

```
297 Инициализирует — : Base()
297 Пустое тело функции.
```

<a id="sym-1797973"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMap.h, строка 298 · function

```
Eigen::internal::evaluator::evaluator(const XprType & mat)
```

AST · строки 298–298

```
298 Инициализирует — : Base(mat)
298 Пустое тело функции.
```

<a id="sym-1797974"></a>

## Eigen::SparseMatrix::rows

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 138 · function

```
Index Eigen::SparseMatrix::rows() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_outerSize, при ложном — m_innerSize.

AST · строки 138–138

```
138 Возвращает IsRowMajor ? m_outerSize : m_innerSize
```

<a id="sym-1797975"></a>

## Eigen::SparseMatrix::cols

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 140 · function

```
Index Eigen::SparseMatrix::cols() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_innerSize, при ложном — m_outerSize.

AST · строки 140–140

```
140 Возвращает IsRowMajor ? m_innerSize : m_outerSize
```

<a id="sym-1797976"></a>

## Eigen::SparseMatrix::innerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 143 · function

```
Index Eigen::SparseMatrix::innerSize() const
```

AST · строки 143–143

```
143 Возвращает m_innerSize
```

<a id="sym-1797977"></a>

## Eigen::SparseMatrix::outerSize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 145 · function

```
Index Eigen::SparseMatrix::outerSize() const
```

AST · строки 145–145

```
145 Возвращает m_outerSize
```

<a id="sym-1797978"></a>

## Eigen::SparseMatrix::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 150 · function

```
const Scalar * Eigen::SparseMatrix::valuePtr() const
```

Возвращает результат m_data.valuePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает m_data.valuePtr()
```

<a id="sym-1797979"></a>

## Eigen::SparseMatrix::valuePtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 154 · function

```
Scalar * Eigen::SparseMatrix::valuePtr()
```

Возвращает результат m_data.valuePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает m_data.valuePtr()
```

<a id="sym-1797980"></a>

## Eigen::SparseMatrix::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 159 · function

```
const StorageIndex * Eigen::SparseMatrix::innerIndexPtr() const
```

Возвращает результат m_data.indexPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает m_data.indexPtr()
```

<a id="sym-1797981"></a>

## Eigen::SparseMatrix::innerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 163 · function

```
StorageIndex * Eigen::SparseMatrix::innerIndexPtr()
```

Возвращает результат m_data.indexPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает m_data.indexPtr()
```

<a id="sym-1797982"></a>

## Eigen::SparseMatrix::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 168 · function

```
const StorageIndex * Eigen::SparseMatrix::outerIndexPtr() const
```

AST · строки 168–168

```
168 Возвращает m_outerIndex
```

<a id="sym-1797983"></a>

## Eigen::SparseMatrix::outerIndexPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 172 · function

```
StorageIndex * Eigen::SparseMatrix::outerIndexPtr()
```

AST · строки 172–172

```
172 Возвращает m_outerIndex
```

<a id="sym-1797984"></a>

## Eigen::SparseMatrix::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 177 · function

```
const StorageIndex * Eigen::SparseMatrix::innerNonZeroPtr() const
```

AST · строки 177–177

```
177 Возвращает m_innerNonZeros
```

<a id="sym-1797985"></a>

## Eigen::SparseMatrix::innerNonZeroPtr

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 181 · function

```
StorageIndex * Eigen::SparseMatrix::innerNonZeroPtr()
```

AST · строки 181–181

```
181 Возвращает m_innerNonZeros
```

<a id="sym-1797986"></a>

## Eigen::SparseMatrix::data

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 184 · function

```
Storage & Eigen::SparseMatrix::data()
```

Границы Ctags · строки 184–184

```
184 Возвращает m_data
```

<a id="sym-1797987"></a>

## Eigen::SparseMatrix::data

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 186 · function

```
const Storage & Eigen::SparseMatrix::data() const
```

Границы Ctags · строки 186–186

```
186 Возвращает m_data
```

<a id="sym-1797988"></a>

## Eigen::SparseMatrix::coeff

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 190 · function

```
Scalar Eigen::SparseMatrix::coeff(Index row,Index col) const
```

AST · строки 190–198

```
192 Вызывает eigen_assert(row>=0 && row<rows() && col>=0 && col<cols())
194 Объявляет — const Index outer = IsRowMajor ? row : col;
195 Объявляет — const Index inner = IsRowMajor ? col : row;
196 Объявляет — Index end = m_innerNonZeros ? m_outerIndex[outer] + m_innerNonZeros[outer] : m_outerIndex[outer+1];
197 Возвращает m_data.atInRange(m_outerIndex[outer], end, StorageIndex(inner))
```

<a id="sym-1797989"></a>

## Eigen::SparseMatrix::coeffRef

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 208 · function

```
Scalar & Eigen::SparseMatrix::coeffRef(Index row,Index col)
```

Границы Ctags · строки 208–225

```
210 Вызывает eigen_assert(row>=0 && row<rows() && col>=0 && col<cols())
212 Объявляет — const Index outer = IsRowMajor ? row : col;
213 Объявляет — const Index inner = IsRowMajor ? col : row;
215 Объявляет — Index start = m_outerIndex[outer];
216 Объявляет — Index end = m_innerNonZeros ? m_outerIndex[outer] + m_innerNonZeros[outer] : m_outerIndex[outer+1];
217 Вызывает eigen_assert(end>=start && "you probably called coeffRef on a non finalized matrix")
218 Если (end<=start)
219   Возвращает insert(row,col)
220 Объявляет — const Index p = m_data.searchLowerIndex(start,end-1,StorageIndex(inner));
221 Если ((p<end) && (m_data.index(p)==inner))
222   Возвращает m_data.value(p)
223 Иначе
224   Возвращает insert(row,col)
```

<a id="sym-1797990"></a>

## Eigen::SparseMatrix::insert

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 242 · prototype

```
Scalar & Eigen::SparseMatrix::insert(Index row,Index col)
```

[Разбор связанной реализации](symbols-1799.md#sym-1798047)

Комментарий исходника

```
\returns a reference to a novel non zero coefficient with coordinates \a row x \a col.
The non zero coefficient must \b not already exist.

If the matrix \c *this is in compressed mode, then \c *this is turned into uncompressed
mode while reserving room for 2 x this->innerSize() non zeros if reserve(Index) has not been called earlier.
In this case, the insertion procedure is optimized for a \e sequential insertion mode where elements are assumed to be
inserted by increasing outer-indices.

If that's not the case, then it is strongly recommended to either use a triplet-list to assemble the matrix, or to first
call reserve(const SizesType &) to reserve the appropriate number of non-zero elements per inner vector.

Assuming memory has been appropriately reserved, this function performs a sorted insertion in O(1)
if the elements of each inner vector are inserted in increasing inner index order, and in O(nnz_j) for a random insertion.
```

<a id="sym-1797991"></a>

## Eigen::SparseMatrix::setZero

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 253 · function

```
void Eigen::SparseMatrix::setZero()
```

AST · строки 253–259

```
255 Вызывает m_data.clear()
256 Вызывает memset(m_outerIndex, 0, (m_outerSize+1)*sizeof(StorageIndex))
257 Если (m_innerNonZeros)
258   Вызывает memset(m_innerNonZeros, 0, (m_outerSize)*sizeof(StorageIndex))
```

<a id="sym-1797992"></a>

## Eigen::SparseMatrix::reserve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 264 · function

```
void Eigen::SparseMatrix::reserve(Index reserveSize)
```

AST · строки 264–268

```
266 Вызывает eigen_assert(isCompressed() && "This function does not make sense in non compressed mode.")
267 Вызывает m_data.reserve(reserveSize)
```

<a id="sym-1797993"></a>

## Eigen::SparseMatrix::reserve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 284 · prototype

```
void Eigen::SparseMatrix::reserve(const SizesType & reserveSizes)
```

Комментарий исходника

```
Preallocates \a reserveSize[\c j] non zeros for each column (resp. row) \c j.

This function turns the matrix in non-compressed mode.

The type \c SizesType must expose the following interface:
\code
typedef value_type;
const value_type& operator[](i) const;
\endcode
for \c i in the [0,this->outerSize()[ range.
Typical choices include std::vector<int>, Eigen::VectorXi, Eigen::VectorXi::Constant, etc.
```

<a id="sym-1797994"></a>

## Eigen::SparseMatrix::reserve

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 287 · function

```
void Eigen::SparseMatrix::reserve(const SizesType & reserveSizes,const typename SizesType::value_type & enableif=typename SizesType::value_type ())
```

AST · строки 287–295

```
293 Вызывает EIGEN_UNUSED_VARIABLE(enableif)
294 Вызывает reserveInnerVectors(reserveSizes)
```

<a id="sym-1797995"></a>

## Eigen::SparseMatrix::reserveInnerVectors

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 299 · function

```
void Eigen::SparseMatrix::reserveInnerVectors(const SizesType & reserveSizes)
```

AST · строки 299–377

```
301 Если (isCompressed())
303   Объявляет — Index totalReserveSize = 0;
306   Записывает в m_innerNonZeros значение static_cast<StorageIndex*>(EIGEN_STD_MALLOC(m_outerSize * sizeof(StorageIndex)))
308   Если (!m_innerNonZeros)
308     Вызывает internal::throw_std_bad_alloc()
311   Объявляет — StorageIndex* newOuterIndex = m_innerNonZeros;
313   Объявляет — StorageIndex count = 0;
314   Цикл — for(Index j=0; j<m_outerSize; ++j)
316     Записывает в newOuterIndex[j] значение count
317     Обновляет count операцией += с reserveSizes[j] + (m_outerIndex[j+1]-m_outerIndex[j])
318     Обновляет totalReserveSize операцией += с reserveSizes[j]
320   Вызывает m_data.reserve(totalReserveSize)
321   Объявляет — StorageIndex previousOuterIndex = m_outerIndex[m_outerSize];
322   Цикл — for(Index j=m_outerSize-1; j>=0; --j)
324     Объявляет — StorageIndex innerNNZ = previousOuterIndex - m_outerIndex[j];
325     Цикл — for(Index i=innerNNZ-1; i>=0; --i)
327       Записывает в m_data.index(newOuterIndex[j]+i) значение m_data.index(m_outerIndex[j]+i)
328       Записывает в m_data.value(newOuterIndex[j]+i) значение m_data.value(m_outerIndex[j]+i)
330     Записывает в previousOuterIndex значение m_outerIndex[j]
331     Записывает в m_outerIndex[j] значение newOuterIndex[j]
332     Записывает в m_innerNonZeros[j] значение innerNNZ
334   Если (m_outerSize>0)
335     Записывает в m_outerIndex[m_outerSize] значение m_outerIndex[m_outerSize-1] + m_innerNonZeros[m_outerSize-1] + reserveSizes[m_outerSize-1]
337   Вызывает m_data.resize(m_outerIndex[m_outerSize])
339 Иначе
342   Объявляет — StorageIndex* newOuterIndex = static_cast<StorageIndex*>(EIGEN_STD_MALLOC((m_outerSize+1)*sizeof(StorageIndex)));
344   Если (!newOuterIndex)
344     Вызывает internal::throw_std_bad_alloc()
346   Объявляет — StorageIndex count = 0;
347   Цикл — for(Index j=0; j<m_outerSize; ++j)
349     Записывает в newOuterIndex[j] значение count
350     Объявляет — StorageIndex alreadyReserved = (m_outerIndex[j+1]-m_outerIndex[j]) - m_innerNonZeros[j];
351     Объявляет — StorageIndex toReserve = std::max<StorageIndex>(reserveSizes[j], alreadyReserved);
352     Обновляет count операцией += с toReserve + m_innerNonZeros[j]
354   Записывает в newOuterIndex[m_outerSize] значение count
356   Вызывает m_data.resize(count)
357   Цикл — for(Index j=m_outerSize-1; j>=0; --j)
359     Объявляет — Index offset = newOuterIndex[j] - m_outerIndex[j];
360     Если (offset>0)
362       Объявляет — StorageIndex innerNNZ = m_innerNonZeros[j];
363       Цикл — for(Index i=innerNNZ-1; i>=0; --i)
365         Записывает в m_data.index(newOuterIndex[j]+i) значение m_data.index(m_outerIndex[j]+i)
366         Записывает в m_data.value(newOuterIndex[j]+i) значение m_data.value(m_outerIndex[j]+i)
371   Вызывает std::swap(m_outerIndex, newOuterIndex)
373   Вызывает EIGEN_STD_FREE(newOuterIndex)
```

<a id="sym-1797996"></a>

## Eigen::SparseMatrix::insertBack

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 392 · function

```
Scalar & Eigen::SparseMatrix::insertBack(Index row,Index col)
```

Возвращает результат insertBackByOuterInner с аргументами IsRowMajor?row:col, IsRowMajor?col:row. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 392–395

```
394 Возвращает insertBackByOuterInner(IsRowMajor?row:col, IsRowMajor?col:row)
```

<a id="sym-1797997"></a>

## Eigen::SparseMatrix::insertBackByOuterInner

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 399 · function

```
Scalar & Eigen::SparseMatrix::insertBackByOuterInner(Index outer,Index inner)
```

Границы Ctags · строки 399–407

```
401 Вызывает eigen_assert(Index(m_outerIndex[outer+1]) == m_data.size() && "Invalid ordered insertion (invalid outer index)")
402 Вызывает eigen_assert( (m_outerIndex[outer+1]-m_outerIndex[outer]==0 || m_data.index(m_data.size()-1)<inner) && "Invalid ordered insertion (invalid inner index)")
403 Объявляет — Index p = m_outerIndex[outer+1];
404 Операция — ++m_outerIndex[outer+1]
405 Вызывает m_data.append(Scalar(0), inner)
406 Возвращает m_data.value(p)
```

<a id="sym-1797998"></a>

## Eigen::SparseMatrix::insertBackByOuterInnerUnordered

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 411 · function

```
Scalar & Eigen::SparseMatrix::insertBackByOuterInnerUnordered(Index outer,Index inner)
```

Границы Ctags · строки 411–417

```
413 Объявляет — Index p = m_outerIndex[outer+1];
414 Операция — ++m_outerIndex[outer+1]
415 Вызывает m_data.append(Scalar(0), inner)
416 Возвращает m_data.value(p)
```

<a id="sym-1797999"></a>

## Eigen::SparseMatrix::startVec

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 421 · function

```
void Eigen::SparseMatrix::startVec(Index outer)
```

AST · строки 421–426

```
423 Вызывает eigen_assert(m_outerIndex[outer]==Index(m_data.size()) && "You must call startVec for each inner vector sequentially")
424 Вызывает eigen_assert(m_outerIndex[outer+1]==0 && "You must call startVec for each inner vector sequentially")
425 Записывает в m_outerIndex[outer+1] значение m_outerIndex[outer]
```

<a id="sym-1798000"></a>

## Eigen::SparseMatrix::finalize

Source/ThirdParty/Eigen/Eigen/src/SparseCore/SparseMatrix.h, строка 431 · function

```
void Eigen::SparseMatrix::finalize()
```

AST · строки 431–447

```
433 Если (isCompressed())
435   Объявляет — StorageIndex size = internal::convert_index<StorageIndex>(m_data.size());
436   Объявляет — Index i = m_outerSize;
438   Цикл с условием — while (i>=0 && m_outerIndex[i]==0)
439     Операция — --i
440   Операция — ++i
441   Цикл с условием — while (i<=m_outerSize)
443     Записывает в m_outerIndex[i] значение size
444     Операция — ++i
```

