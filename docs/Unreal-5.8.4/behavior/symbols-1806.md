# Записи 1805001–1806000

[По модулям](README.md) · [Предыдущий том](symbols-1805.md) · [Следующий том](symbols-1807.md)

<a id="sym-1805001"></a>

## Eigen::internal::OP::project

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 735 · prototype

```
void Eigen::internal::OP::project(MatrixSolver & OP,int n,int k,Scalar * vecs)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805003) · [вариант 2](symbols-1806.md#sym-1805005)

<a id="sym-1805002"></a>

## Eigen::internal::OP::applyOP

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 741 · function

```
void Eigen::internal::OP::applyOP(MatrixSolver & OP,const MatrixType & A,int n,Scalar * in,Scalar * out)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_ARPACKGENERALIZEDSELFADJOINTEIGENSOLVER_H
```

AST · строки 741–758

```
747 Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.matrixU().solve(Matrix<Scalar, Dynamic, 1>::Map(in, n))
748 Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.permutationPinv() * Matrix<Scalar, Dynamic, 1>::Map(out, n)
752 Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение A * Matrix<Scalar, Dynamic, 1>::Map(out, n)
756 Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.permutationP() * Matrix<Scalar, Dynamic, 1>::Map(out, n)
757 Записывает в Matrix<Scalar, Dynamic, 1>::Map(out, n) значение OP.matrixL().solve(Matrix<Scalar, Dynamic, 1>::Map(out, n))
```

<a id="sym-1805003"></a>

## Eigen::internal::OP::project

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 760 · function

```
void Eigen::internal::OP::project(MatrixSolver & OP,int n,int k,Scalar * vecs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_ARPACKGENERALIZEDSELFADJOINTEIGENSOLVER_H
```

AST · строки 760–766

```
764 Записывает в Matrix<Scalar, Dynamic, Dynamic>::Map(vecs, n, k) значение OP.matrixU().solve(Matrix<Scalar, Dynamic, Dynamic>::Map(vecs, n, k))
765 Записывает в Matrix<Scalar, Dynamic, Dynamic>::Map(vecs, n, k) значение OP.permutationPinv() * Matrix<Scalar, Dynamic, Dynamic>::Map(vecs, n, k)
```

<a id="sym-1805004"></a>

## Eigen::internal::OP::applyOP

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 773 · function

```
void Eigen::internal::OP::applyOP(MatrixSolver & OP,const MatrixType & A,int n,Scalar * in,Scalar * out)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_ARPACKGENERALIZEDSELFADJOINTEIGENSOLVER_H
```

Передаёт управление eigen_assert с аргументами false && "Should never be in here...". Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает eigen_assert(false && "Should never be in here...")
```

<a id="sym-1805005"></a>

## Eigen::internal::OP::project

Source/ThirdParty/Eigen/unsupported/Eigen/src/Eigenvalues/ArpackSelfAdjointEigenSolver.h, строка 778 · function

```
void Eigen::internal::OP::project(MatrixSolver & OP,int n,int k,Scalar * vecs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_ARPACKGENERALIZEDSELFADJOINTEIGENSOLVER_H
```

Передаёт управление eigen_assert с аргументами false && "Should never be in here...". Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает eigen_assert(false && "Should never be in here...")
```

<a id="sym-1805006"></a>

## Eigen::EulerAngles::AlphaAxisVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 118 · function

```
Vector3 Eigen::EulerAngles::AlphaAxisVector()
```

AST · строки 118–121

```
119 Объявляет — const Vector3& u = Vector3::Unit(System::AlphaAxisAbs - 1);
120 Возвращает System::IsAlphaOpposite ? -u : u
```

<a id="sym-1805007"></a>

## Eigen::EulerAngles::BetaAxisVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 124 · function

```
Vector3 Eigen::EulerAngles::BetaAxisVector()
```

AST · строки 124–127

```
125 Объявляет — const Vector3& u = Vector3::Unit(System::BetaAxisAbs - 1);
126 Возвращает System::IsBetaOpposite ? -u : u
```

<a id="sym-1805008"></a>

## Eigen::EulerAngles::GammaAxisVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 130 · function

```
Vector3 Eigen::EulerAngles::GammaAxisVector()
```

AST · строки 130–133

```
131 Объявляет — const Vector3& u = Vector3::Unit(System::GammaAxisAbs - 1);
132 Возвращает System::IsGammaOpposite ? -u : u
```

<a id="sym-1805009"></a>

## Eigen::EulerAngles::EulerAngles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 140 · function

```
Eigen::EulerAngles::EulerAngles()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1805010"></a>

## Eigen::EulerAngles::EulerAngles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 142 · function

```
Eigen::EulerAngles::EulerAngles(const Scalar & alpha,const Scalar & beta,const Scalar & gamma)
```

AST · строки 142–143

```
142 Инициализирует — : m_angles(alpha, beta, gamma)
143 Пустое тело функции.
```

<a id="sym-1805011"></a>

## Eigen::EulerAngles::EulerAngles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 147 · function

```
Eigen::EulerAngles::EulerAngles(const Scalar * data)
```

AST · строки 147–147

```
147 Инициализирует — : m_angles(data)
147 Пустое тело функции.
```

<a id="sym-1805012"></a>

## Eigen::EulerAngles::EulerAngles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 162 · function

```
Eigen::EulerAngles::EulerAngles(const MatrixBase<Derived> & other)
```

AST · строки 162–162

```
162 Записывает в *this значение other
```

<a id="sym-1805013"></a>

## Eigen::EulerAngles::EulerAngles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 176 · function

```
Eigen::EulerAngles::EulerAngles(const RotationBase<Derived,3> & rot)
```

AST · строки 176–176

```
176 Вызывает System::CalcEulerAngles(*this, rot.toRotationMatrix())
```

<a id="sym-1805014"></a>

## Eigen::EulerAngles::angles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 193 · function

```
const Vector3 & Eigen::EulerAngles::angles() const
```

Границы Ctags · строки 193–193

```
193 Возвращает m_angles
```

<a id="sym-1805015"></a>

## Eigen::EulerAngles::angles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 195 · function

```
Vector3 & Eigen::EulerAngles::angles()
```

Границы Ctags · строки 195–195

```
195 Возвращает m_angles
```

<a id="sym-1805016"></a>

## Eigen::EulerAngles::alpha

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 198 · function

```
Scalar Eigen::EulerAngles::alpha() const
```

Возвращает результат индексирования m_angles значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_angles.

AST · строки 198–198

```
198 Возвращает m_angles[0]
```

<a id="sym-1805017"></a>

## Eigen::EulerAngles::alpha

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 200 · function

```
Scalar & Eigen::EulerAngles::alpha()
```

Возвращает результат индексирования m_angles значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_angles.

Границы Ctags · строки 200–200

```
200 Возвращает m_angles[0]
```

<a id="sym-1805018"></a>

## Eigen::EulerAngles::beta

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 203 · function

```
Scalar Eigen::EulerAngles::beta() const
```

Возвращает результат индексирования m_angles значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа m_angles.

AST · строки 203–203

```
203 Возвращает m_angles[1]
```

<a id="sym-1805019"></a>

## Eigen::EulerAngles::beta

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 205 · function

```
Scalar & Eigen::EulerAngles::beta()
```

Возвращает результат индексирования m_angles значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа m_angles.

Границы Ctags · строки 205–205

```
205 Возвращает m_angles[1]
```

<a id="sym-1805020"></a>

## Eigen::EulerAngles::gamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 208 · function

```
Scalar Eigen::EulerAngles::gamma() const
```

Возвращает результат индексирования m_angles значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа m_angles.

AST · строки 208–208

```
208 Возвращает m_angles[2]
```

<a id="sym-1805021"></a>

## Eigen::EulerAngles::gamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 210 · function

```
Scalar & Eigen::EulerAngles::gamma()
```

Возвращает результат индексирования m_angles значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа m_angles.

Границы Ctags · строки 210–210

```
210 Возвращает m_angles[2]
```

<a id="sym-1805022"></a>

## Eigen::EulerAngles::inverse

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 215 · function

```
EulerAngles Eigen::EulerAngles::inverse() const
```

AST · строки 215–220

```
217 Объявляет — EulerAngles res;
218 Записывает в res.m_angles значение -m_angles
219 Возвращает res
```

<a id="sym-1805023"></a>

## Eigen::EulerAngles::operator -

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 225 · function

```
EulerAngles Eigen::EulerAngles::operator -() const
```

Возвращает результат inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает inverse()
```

<a id="sym-1805024"></a>

## Eigen::EulerAngles::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 238 · function

```
EulerAngles & Eigen::EulerAngles::operator =(const MatrixBase<Derived> & other)
```

Границы Ctags с фрагментами · строки 238–245

```
240 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename Derived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
243 Вызывает internal::eulerangles_assign_impl<System, Derived>::run(*this, other.derived())
244 Возвращает *this
```

<a id="sym-1805025"></a>

## Eigen::EulerAngles::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 255 · function

```
EulerAngles & Eigen::EulerAngles::operator =(const RotationBase<Derived,3> & rot)
```

Границы Ctags · строки 255–258

```
256 Вызывает System::CalcEulerAngles(*this, rot.toRotationMatrix())
257 Возвращает *this
```

<a id="sym-1805026"></a>

## Eigen::EulerAngles::isApprox

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 264 · function

```
bool Eigen::EulerAngles::isApprox(const EulerAngles & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 264–266

```
266 Возвращает angles().isApprox(other.angles(), prec)
```

<a id="sym-1805027"></a>

## Eigen::EulerAngles::toRotationMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 269 · function

```
Matrix3 Eigen::EulerAngles::toRotationMatrix() const
```

AST · строки 269–273

```
272 Возвращает static_cast<QuaternionType>(*this).toRotationMatrix()
```

<a id="sym-1805028"></a>

## Eigen::EulerAngles::operator QuaternionType

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 276 · function

```
Eigen::EulerAngles::operator QuaternionType() const
```

Границы Ctags · строки 276–282

```
278 Возвращает AngleAxisType(alpha(), AlphaAxisVector()) * AngleAxisType(beta(), BetaAxisVector()) * AngleAxisType(gamma(), GammaAxisVector())
```

<a id="sym-1805029"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 284 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const EulerAngles<Scalar,System> & eulerAngles)
```

Границы Ctags · строки 284–288

```
286 Операция — s << eulerAngles.angles().transpose()
287 Возвращает s
```

<a id="sym-1805030"></a>

## Eigen::EulerAngles::cast

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 292 · function

```
EulerAngles<NewScalarType,System> Eigen::EulerAngles::cast() const
```

AST · строки 292–297

```
294 Объявляет — EulerAngles<NewScalarType, System> e;
295 Записывает в e.angles() значение angles().template cast<NewScalarType>()
296 Возвращает e
```

<a id="sym-1805031"></a>

## Eigen::internal::eulerangles_assign_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 336 · function

```
void Eigen::internal::eulerangles_assign_impl::run(EulerAngles<Scalar,System> & e,const Other & m)
```

Передаёт управление System::CalcEulerAngles с аргументами e, m. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает System::CalcEulerAngles(e, m)
```

<a id="sym-1805032"></a>

## Eigen::internal::eulerangles_assign_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerAngles.h, строка 347 · function

```
void Eigen::internal::eulerangles_assign_impl::run(EulerAngles<Scalar,System> & e,const Other & vec)
```

AST · строки 347–350

```
349 Записывает в e.angles() значение vec
```

<a id="sym-1805033"></a>

## Eigen::EulerSystem::EIGEN_EULER_ANGLES_CLASS_STATIC_ASSERT

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerSystem.h, строка 161 · prototype

```
Eigen::EulerSystem::EIGEN_EULER_ANGLES_CLASS_STATIC_ASSERT(internal::IsValidAxis<AlphaAxis>::value,ALPHA_AXIS_IS_INVALID)
```

[Одноимённые определения макроса](macros.md#macro-497)

<a id="sym-1805034"></a>

## Eigen::EulerSystem::EIGEN_EULER_ANGLES_CLASS_STATIC_ASSERT

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerSystem.h, строка 164 · prototype

```
Eigen::EulerSystem::EIGEN_EULER_ANGLES_CLASS_STATIC_ASSERT(internal::IsValidAxis<BetaAxis>::value,BETA_AXIS_IS_INVALID)
```

[Одноимённые определения макроса](macros.md#macro-497)

<a id="sym-1805035"></a>

## Eigen::EulerSystem::EIGEN_EULER_ANGLES_CLASS_STATIC_ASSERT

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerSystem.h, строка 167 · prototype

```
Eigen::EulerSystem::EIGEN_EULER_ANGLES_CLASS_STATIC_ASSERT(internal::IsValidAxis<GammaAxis>::value,GAMMA_AXIS_IS_INVALID)
```

[Одноимённые определения макроса](macros.md#macro-497)

<a id="sym-1805036"></a>

## Eigen::EulerSystem::CalcEulerAngles_imp

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerSystem.h, строка 187 · function

```
void Eigen::EulerSystem::CalcEulerAngles_imp(Matrix<typename MatrixBase<Derived>::Scalar,3,1> & res,const MatrixBase<Derived> & mat,internal::true_type)
```

AST · строки 187–219

```
189 Объявляет — using std::atan2;
190 Объявляет — using std::sqrt;
192 Операция — typedef typename Derived::Scalar Scalar;
194 Объявляет — const Scalar plusMinus = IsEven? 1 : -1;
195 Объявляет — const Scalar minusPlus = IsOdd? 1 : -1;
197 Объявляет — const Scalar Rsum = sqrt((mat(I_,I_) * mat(I_,I_) + mat(I_,J_) * mat(I_,J_) + mat(J_,K_) * mat(J_,K_) + mat(K_,K_) * mat(K_,K_))/2);
198 Записывает в res[1] значение atan2(plusMinus * mat(I_,K_), Rsum)
201 Если (Rsum > 4 * NumTraits<Scalar>::epsilon())
202   Записывает в res[0] значение atan2(minusPlus * mat(J_, K_), mat(K_, K_))
203   Записывает в res[2] значение atan2(minusPlus * mat(I_, J_), mat(I_, I_))
205 Иначе
205   Если (plusMinus * mat(I_, K_) > 0)
206     Объявляет — Scalar spos = mat(J_, I_) + plusMinus * mat(K_, J_);
207     Объявляет — Scalar cpos = mat(J_, J_) + minusPlus * mat(K_, I_);
208     Объявляет — Scalar alphaPlusMinusGamma = atan2(spos, cpos);
209     Записывает в res[0] значение alphaPlusMinusGamma
210     Записывает в res[2] значение 0
212   Иначе
213     Объявляет — Scalar sneg = plusMinus * (mat(K_, J_) + minusPlus * mat(J_, I_));
214     Объявляет — Scalar cneg = mat(J_, J_) + plusMinus * mat(K_, I_);
215     Объявляет — Scalar alphaMinusPlusBeta = atan2(sneg, cneg);
216     Записывает в res[0] значение alphaMinusPlusBeta
217     Записывает в res[2] значение 0
```

<a id="sym-1805037"></a>

## Eigen::EulerSystem::CalcEulerAngles_imp

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerSystem.h, строка 222 · function

```
void Eigen::EulerSystem::CalcEulerAngles_imp(Matrix<typename MatrixBase<Derived>::Scalar,3,1> & res,const MatrixBase<Derived> & mat,internal::false_type)
```

AST · строки 222–254

```
225 Объявляет — using std::atan2;
226 Объявляет — using std::sqrt;
228 Операция — typedef typename Derived::Scalar Scalar;
230 Объявляет — const Scalar plusMinus = IsEven? 1 : -1;
231 Объявляет — const Scalar minusPlus = IsOdd? 1 : -1;
233 Объявляет — const Scalar Rsum = sqrt((mat(I_, J_) * mat(I_, J_) + mat(I_, K_) * mat(I_, K_) + mat(J_, I_) * mat(J_, I_) + mat(K_, I_) * mat(K_, I_)) / 2);
235 Записывает в res[1] значение atan2(Rsum, mat(I_, I_))
238 Если (Rsum > 4 * NumTraits<Scalar>::epsilon())
239   Записывает в res[0] значение atan2(mat(J_, I_), minusPlus * mat(K_, I_))
240   Записывает в res[2] значение atan2(mat(I_, J_), plusMinus * mat(I_, K_))
242 Иначе
242   Если (mat(I_, I_) > 0)
243     Объявляет — Scalar spos = plusMinus * mat(K_, J_) + minusPlus * mat(J_, K_);
244     Объявляет — Scalar cpos = mat(J_, J_) + mat(K_, K_);
245     Записывает в res[0] значение atan2(spos, cpos)
246     Записывает в res[2] значение 0
248   Иначе
249     Объявляет — Scalar sneg = plusMinus * mat(K_, J_) + plusMinus * mat(J_, K_);
250     Объявляет — Scalar cneg = mat(J_, J_) - mat(K_, K_);
251     Записывает в res[0] значение atan2(sneg, cneg)
252     Записывает в res[2] значение 0
```

<a id="sym-1805038"></a>

## Eigen::EulerSystem::CalcEulerAngles

Source/ThirdParty/Eigen/unsupported/Eigen/src/EulerAngles/EulerSystem.h, строка 257 · function

```
void Eigen::EulerSystem::CalcEulerAngles(EulerAngles<Scalar,EulerSystem> & res,const typename EulerAngles<Scalar,EulerSystem>::Matrix3 & mat)
```

AST с фрагментами · строки 257–273

```
261 Вызывает CalcEulerAngles_imp( res.angles(), mat, typename internal::conditional<IsTaitBryan, internal::true_type, internal::false_type>::type())
265 Если (IsAlphaOpposite)
266   Записывает в res.alpha() значение -res.alpha()
268 Если (IsBetaOpposite)
269   Записывает в res.beta() значение -res.beta()
271 Если (IsGammaOpposite)
272   Записывает в res.gamma() значение -res.gamma()
```

<a id="sym-1805039"></a>

## Eigen::internal::fftw_cast

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 24 · function

```
T * Eigen::internal::fftw_cast(const T * p)
```

AST · строки 24–27

```
26 Возвращает const_cast<T*>( p)
```

<a id="sym-1805040"></a>

## Eigen::internal::fftw_cast

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 30 · function

```
fftw_complex * Eigen::internal::fftw_cast(const std::complex<double> * p)
```

AST · строки 30–33

```
32 Возвращает const_cast<fftw_complex*>( reinterpret_cast<const fftw_complex*>(p) )
```

<a id="sym-1805041"></a>

## Eigen::internal::fftw_cast

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 36 · function

```
fftwf_complex * Eigen::internal::fftw_cast(const std::complex<float> * p)
```

AST · строки 36–39

```
38 Возвращает const_cast<fftwf_complex*>( reinterpret_cast<const fftwf_complex*>(p) )
```

<a id="sym-1805042"></a>

## Eigen::internal::fftw_cast

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 42 · function

```
fftwl_complex * Eigen::internal::fftw_cast(const std::complex<long double> * p)
```

AST · строки 42–45

```
44 Возвращает const_cast<fftwl_complex*>( reinterpret_cast<const fftwl_complex*>(p) )
```

<a id="sym-1805043"></a>

## Eigen::internal::fftw_plan::fftw_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 56 · function

```
Eigen::internal::fftw_plan::fftw_plan()
```

AST · строки 56–56

```
56 Инициализирует — :m_plan(NULL)
56 Пустое тело функции.
```

<a id="sym-1805044"></a>

## Eigen::internal::fftw_plan::~fftw_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 57 · function

```
Eigen::internal::fftw_plan::~fftw_plan()
```

AST · строки 57–57

```
57 Если (m_plan)
57   Вызывает fftwf_destroy_plan(m_plan)
```

<a id="sym-1805045"></a>

## Eigen::internal::fftw_plan::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 60 · function

```
void Eigen::internal::fftw_plan::fwd(complex_type * dst,complex_type * src,int nfft)
```

AST · строки 60–63

```
61 Если (m_plan==NULL)
61   Записывает в m_plan значение fftwf_plan_dft_1d(nfft,src,dst, FFTW_FORWARD, FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
62 Вызывает fftwf_execute_dft( m_plan, src,dst)
```

<a id="sym-1805046"></a>

## Eigen::internal::fftw_plan::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 65 · function

```
void Eigen::internal::fftw_plan::inv(complex_type * dst,complex_type * src,int nfft)
```

AST · строки 65–68

```
66 Если (m_plan==NULL)
66   Записывает в m_plan значение fftwf_plan_dft_1d(nfft,src,dst, FFTW_BACKWARD , FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
67 Вызывает fftwf_execute_dft( m_plan, src,dst)
```

<a id="sym-1805047"></a>

## Eigen::internal::fftw_plan::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 70 · function

```
void Eigen::internal::fftw_plan::fwd(complex_type * dst,scalar_type * src,int nfft)
```

AST · строки 70–73

```
71 Если (m_plan==NULL)
71   Записывает в m_plan значение fftwf_plan_dft_r2c_1d(nfft,src,dst,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
72 Вызывает fftwf_execute_dft_r2c( m_plan,src,dst)
```

<a id="sym-1805048"></a>

## Eigen::internal::fftw_plan::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 75 · function

```
void Eigen::internal::fftw_plan::inv(scalar_type * dst,complex_type * src,int nfft)
```

AST · строки 75–79

```
76 Если (m_plan==NULL)
77   Записывает в m_plan значение fftwf_plan_dft_c2r_1d(nfft,src,dst,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
78 Вызывает fftwf_execute_dft_c2r( m_plan, src,dst)
```

<a id="sym-1805049"></a>

## Eigen::internal::fftw_plan::fwd2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 82 · function

```
void Eigen::internal::fftw_plan::fwd2(complex_type * dst,complex_type * src,int n0,int n1)
```

AST · строки 82–85

```
83 Если (m_plan==NULL)
83   Записывает в m_plan значение fftwf_plan_dft_2d(n0,n1,src,dst,FFTW_FORWARD,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
84 Вызывает fftwf_execute_dft( m_plan, src,dst)
```

<a id="sym-1805050"></a>

## Eigen::internal::fftw_plan::inv2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 87 · function

```
void Eigen::internal::fftw_plan::inv2(complex_type * dst,complex_type * src,int n0,int n1)
```

AST · строки 87–90

```
88 Если (m_plan==NULL)
88   Записывает в m_plan значение fftwf_plan_dft_2d(n0,n1,src,dst,FFTW_BACKWARD,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
89 Вызывает fftwf_execute_dft( m_plan, src,dst)
```

<a id="sym-1805051"></a>

## Eigen::internal::fftw_plan::fftw_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 99 · function

```
Eigen::internal::fftw_plan::fftw_plan()
```

AST · строки 99–99

```
99 Инициализирует — :m_plan(NULL)
99 Пустое тело функции.
```

<a id="sym-1805052"></a>

## Eigen::internal::fftw_plan::~fftw_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 100 · function

```
Eigen::internal::fftw_plan::~fftw_plan()
```

AST · строки 100–100

```
100 Если (m_plan)
100   Вызывает fftw_destroy_plan(m_plan)
```

<a id="sym-1805053"></a>

## Eigen::internal::fftw_plan::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 103 · function

```
void Eigen::internal::fftw_plan::fwd(complex_type * dst,complex_type * src,int nfft)
```

AST · строки 103–106

```
104 Если (m_plan==NULL)
104   Записывает в m_plan значение fftw_plan_dft_1d(nfft,src,dst, FFTW_FORWARD, FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
105 Вызывает fftw_execute_dft( m_plan, src,dst)
```

<a id="sym-1805054"></a>

## Eigen::internal::fftw_plan::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 108 · function

```
void Eigen::internal::fftw_plan::inv(complex_type * dst,complex_type * src,int nfft)
```

AST · строки 108–111

```
109 Если (m_plan==NULL)
109   Записывает в m_plan значение fftw_plan_dft_1d(nfft,src,dst, FFTW_BACKWARD , FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
110 Вызывает fftw_execute_dft( m_plan, src,dst)
```

<a id="sym-1805055"></a>

## Eigen::internal::fftw_plan::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 113 · function

```
void Eigen::internal::fftw_plan::fwd(complex_type * dst,scalar_type * src,int nfft)
```

AST · строки 113–116

```
114 Если (m_plan==NULL)
114   Записывает в m_plan значение fftw_plan_dft_r2c_1d(nfft,src,dst,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
115 Вызывает fftw_execute_dft_r2c( m_plan,src,dst)
```

<a id="sym-1805056"></a>

## Eigen::internal::fftw_plan::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 118 · function

```
void Eigen::internal::fftw_plan::inv(scalar_type * dst,complex_type * src,int nfft)
```

AST · строки 118–122

```
119 Если (m_plan==NULL)
120   Записывает в m_plan значение fftw_plan_dft_c2r_1d(nfft,src,dst,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
121 Вызывает fftw_execute_dft_c2r( m_plan, src,dst)
```

<a id="sym-1805057"></a>

## Eigen::internal::fftw_plan::fwd2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 124 · function

```
void Eigen::internal::fftw_plan::fwd2(complex_type * dst,complex_type * src,int n0,int n1)
```

AST · строки 124–127

```
125 Если (m_plan==NULL)
125   Записывает в m_plan значение fftw_plan_dft_2d(n0,n1,src,dst,FFTW_FORWARD,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
126 Вызывает fftw_execute_dft( m_plan, src,dst)
```

<a id="sym-1805058"></a>

## Eigen::internal::fftw_plan::inv2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 129 · function

```
void Eigen::internal::fftw_plan::inv2(complex_type * dst,complex_type * src,int n0,int n1)
```

AST · строки 129–132

```
130 Если (m_plan==NULL)
130   Записывает в m_plan значение fftw_plan_dft_2d(n0,n1,src,dst,FFTW_BACKWARD,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
131 Вызывает fftw_execute_dft( m_plan, src,dst)
```

<a id="sym-1805059"></a>

## Eigen::internal::fftw_plan::fftw_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 140 · function

```
Eigen::internal::fftw_plan::fftw_plan()
```

AST · строки 140–140

```
140 Инициализирует — :m_plan(NULL)
140 Пустое тело функции.
```

<a id="sym-1805060"></a>

## Eigen::internal::fftw_plan::~fftw_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 141 · function

```
Eigen::internal::fftw_plan::~fftw_plan()
```

AST · строки 141–141

```
141 Если (m_plan)
141   Вызывает fftwl_destroy_plan(m_plan)
```

<a id="sym-1805061"></a>

## Eigen::internal::fftw_plan::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 144 · function

```
void Eigen::internal::fftw_plan::fwd(complex_type * dst,complex_type * src,int nfft)
```

AST · строки 144–147

```
145 Если (m_plan==NULL)
145   Записывает в m_plan значение fftwl_plan_dft_1d(nfft,src,dst, FFTW_FORWARD, FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
146 Вызывает fftwl_execute_dft( m_plan, src,dst)
```

<a id="sym-1805062"></a>

## Eigen::internal::fftw_plan::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 149 · function

```
void Eigen::internal::fftw_plan::inv(complex_type * dst,complex_type * src,int nfft)
```

AST · строки 149–152

```
150 Если (m_plan==NULL)
150   Записывает в m_plan значение fftwl_plan_dft_1d(nfft,src,dst, FFTW_BACKWARD , FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
151 Вызывает fftwl_execute_dft( m_plan, src,dst)
```

<a id="sym-1805063"></a>

## Eigen::internal::fftw_plan::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 154 · function

```
void Eigen::internal::fftw_plan::fwd(complex_type * dst,scalar_type * src,int nfft)
```

AST · строки 154–157

```
155 Если (m_plan==NULL)
155   Записывает в m_plan значение fftwl_plan_dft_r2c_1d(nfft,src,dst,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
156 Вызывает fftwl_execute_dft_r2c( m_plan,src,dst)
```

<a id="sym-1805064"></a>

## Eigen::internal::fftw_plan::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 159 · function

```
void Eigen::internal::fftw_plan::inv(scalar_type * dst,complex_type * src,int nfft)
```

AST · строки 159–163

```
160 Если (m_plan==NULL)
161   Записывает в m_plan значение fftwl_plan_dft_c2r_1d(nfft,src,dst,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
162 Вызывает fftwl_execute_dft_c2r( m_plan, src,dst)
```

<a id="sym-1805065"></a>

## Eigen::internal::fftw_plan::fwd2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 165 · function

```
void Eigen::internal::fftw_plan::fwd2(complex_type * dst,complex_type * src,int n0,int n1)
```

AST · строки 165–168

```
166 Если (m_plan==NULL)
166   Записывает в m_plan значение fftwl_plan_dft_2d(n0,n1,src,dst,FFTW_FORWARD,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
167 Вызывает fftwl_execute_dft( m_plan, src,dst)
```

<a id="sym-1805066"></a>

## Eigen::internal::fftw_plan::inv2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 170 · function

```
void Eigen::internal::fftw_plan::inv2(complex_type * dst,complex_type * src,int n0,int n1)
```

AST · строки 170–173

```
171 Если (m_plan==NULL)
171   Записывает в m_plan значение fftwl_plan_dft_2d(n0,n1,src,dst,FFTW_BACKWARD,FFTW_ESTIMATE|FFTW_PRESERVE_INPUT)
172 Вызывает fftwl_execute_dft( m_plan, src,dst)
```

<a id="sym-1805067"></a>

## Eigen::internal::fftw_impl::clear

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 183 · function

```
void Eigen::internal::fftw_impl::clear()
```

Передаёт управление m_plans.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает m_plans.clear()
```

<a id="sym-1805068"></a>

## Eigen::internal::fftw_impl::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 190 · function

```
void Eigen::internal::fftw_impl::fwd(Complex * dst,const Complex * src,int nfft)
```

AST · строки 190–193

```
192 Вызывает get_plan(nfft,false,dst,src).fwd(fftw_cast(dst), fftw_cast(src),nfft )
```

<a id="sym-1805069"></a>

## Eigen::internal::fftw_impl::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 197 · function

```
void Eigen::internal::fftw_impl::fwd(Complex * dst,const Scalar * src,int nfft)
```

AST · строки 197–200

```
199 Вызывает get_plan(nfft,false,dst,src).fwd(fftw_cast(dst), fftw_cast(src) ,nfft)
```

<a id="sym-1805070"></a>

## Eigen::internal::fftw_impl::fwd2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 204 · function

```
void Eigen::internal::fftw_impl::fwd2(Complex * dst,const Complex * src,int n0,int n1)
```

AST · строки 204–207

```
206 Вызывает get_plan(n0,n1,false,dst,src).fwd2(fftw_cast(dst), fftw_cast(src) ,n0,n1)
```

<a id="sym-1805071"></a>

## Eigen::internal::fftw_impl::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 211 · function

```
void Eigen::internal::fftw_impl::inv(Complex * dst,const Complex * src,int nfft)
```

AST · строки 211–214

```
213 Вызывает get_plan(nfft,true,dst,src).inv(fftw_cast(dst), fftw_cast(src),nfft )
```

<a id="sym-1805072"></a>

## Eigen::internal::fftw_impl::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 218 · function

```
void Eigen::internal::fftw_impl::inv(Scalar * dst,const Complex * src,int nfft)
```

AST · строки 218–221

```
220 Вызывает get_plan(nfft,true,dst,src).inv(fftw_cast(dst), fftw_cast(src),nfft )
```

<a id="sym-1805073"></a>

## Eigen::internal::fftw_impl::inv2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 225 · function

```
void Eigen::internal::fftw_impl::inv2(Complex * dst,const Complex * src,int n0,int n1)
```

AST · строки 225–228

```
227 Вызывает get_plan(n0,n1,true,dst,src).inv2(fftw_cast(dst), fftw_cast(src) ,n0,n1)
```

<a id="sym-1805074"></a>

## Eigen::internal::fftw_impl::get_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 241 · function

```
PlanData & Eigen::internal::fftw_impl::get_plan(int nfft,bool inverse,void * dst,const void * src)
```

Границы Ctags · строки 241–247

```
243 Объявляет — bool inplace = (dst==src);
244 Объявляет — bool aligned = ( (reinterpret_cast<size_t>(src)&15) | (reinterpret_cast<size_t>(dst)&15) ) == 0;
245 Объявляет — int64_t key = ( (nfft<<3 ) | (inverse<<2) | (inplace<<1) | aligned ) << 1;
246 Возвращает m_plans[key]
```

<a id="sym-1805075"></a>

## Eigen::internal::fftw_impl::get_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_fftw_impl.h, строка 250 · function

```
PlanData & Eigen::internal::fftw_impl::get_plan(int n0,int n1,bool inverse,void * dst,const void * src)
```

Границы Ctags · строки 250–256

```
252 Объявляет — bool inplace = (dst==src);
253 Объявляет — bool aligned = ( (reinterpret_cast<size_t>(src)&15) | (reinterpret_cast<size_t>(dst)&15) ) == 0;
254 Объявляет — int64_t key = ( ( (((int64_t)n0) << 30)|(n1<<3 ) | (inverse<<2) | (inplace<<1) | aligned ) << 1 ) + 1;
255 Возвращает m_plans[key]
```

<a id="sym-1805076"></a>

## Eigen::internal::kiss_cpx_fft::make_twiddles

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 28 · function

```
void Eigen::internal::kiss_cpx_fft::make_twiddles(int nfft,bool inverse)
```

AST · строки 28–68

```
30 Объявляет — using numext::sin;
31 Объявляет — using numext::cos;
32 Записывает в m_inverse значение inverse
33 Вызывает m_twiddles.resize(nfft)
34 Объявляет — double phinc = 0.25 * double(EIGEN_PI) / nfft;
35 Объявляет — Scalar flip = inverse ? Scalar(1) : Scalar(-1);
36 Записывает в m_twiddles[0] значение Complex(Scalar(1), Scalar(0))
37 Если ((nfft&1)==0)
38   Записывает в m_twiddles[nfft/2] значение Complex(Scalar(-1), Scalar(0))
39 Объявляет — int i=1;
40 Цикл — for (;i*8<nfft;++i)
42   Объявляет — Scalar c = Scalar(cos(i*8*phinc));
43   Объявляет — Scalar s = Scalar(sin(i*8*phinc));
44   Записывает в m_twiddles[i] значение Complex(c, s*flip)
45   Записывает в m_twiddles[nfft-i] значение Complex(c, -s*flip)
47 Цикл — for (;i*4<nfft;++i)
49   Объявляет — Scalar c = Scalar(cos((2*nfft-8*i)*phinc));
50   Объявляет — Scalar s = Scalar(sin((2*nfft-8*i)*phinc));
51   Записывает в m_twiddles[i] значение Complex(s, c*flip)
52   Записывает в m_twiddles[nfft-i] значение Complex(s, -c*flip)
54 Цикл — for (;i*8<3*nfft;++i)
56   Объявляет — Scalar c = Scalar(cos((8*i-2*nfft)*phinc));
57   Объявляет — Scalar s = Scalar(sin((8*i-2*nfft)*phinc));
58   Записывает в m_twiddles[i] значение Complex(-s, c*flip)
59   Записывает в m_twiddles[nfft-i] значение Complex(-s, -c*flip)
61 Цикл — for (;i*2<nfft;++i)
63   Объявляет — Scalar c = Scalar(cos((4*nfft-8*i)*phinc));
64   Объявляет — Scalar s = Scalar(sin((4*nfft-8*i)*phinc));
65   Записывает в m_twiddles[i] значение Complex(-c, s*flip)
66   Записывает в m_twiddles[nfft-i] значение Complex(-c, -s*flip)
```

<a id="sym-1805077"></a>

## Eigen::internal::kiss_cpx_fft::factorize

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 70 · function

```
void Eigen::internal::kiss_cpx_fft::factorize(int nfft)
```

AST · строки 70–91

```
73 Объявляет — int n= nfft;
74 Объявляет — int p=4;
75 Тело цикла — do
76   Цикл с условием — while (n % p)
77     Выбор ветви — switch (p)
78       Ветка 4
78         Записывает в p значение 2
78         Выходит из ближайшего цикла или switch — break;
79       Ветка 2
79         Записывает в p значение 3
79         Выходит из ближайшего цикла или switch — break;
80       Ветка default
80         Обновляет p операцией += с 2
80         Выходит из ближайшего цикла или switch — break;
82     Если (p*p>n)
83       Записывает в p значение n
85   Обновляет n операцией /= с p
86   Вызывает m_stageRadix.push_back(p)
87   Вызывает m_stageRemainder.push_back(n)
88   Если ( p > 5 )
89     Вызывает m_scratchBuf.resize(p)
75 Условие продолжения — (n>1)
```

<a id="sym-1805078"></a>

## Eigen::internal::kiss_cpx_fft::work

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 95 · function

```
void Eigen::internal::kiss_cpx_fft::work(int stage,Complex * xout,const _Src * xin,size_t fstride,size_t in_stride)
```

AST · строки 95–127

```
97 Объявляет — int p = m_stageRadix[stage];
98 Объявляет — int m = m_stageRemainder[stage];
99 Объявляет — Complex * Fout_beg = xout;
100 Объявляет — Complex * Fout_end = xout + p*m;
102 Если (m>1)
103   Тело цикла — do
108     Вызывает work(stage+1, xout , xin, fstride*p,in_stride)
109     Обновляет xin операцией += с fstride*in_stride
103   Условие продолжения — ( (xout += m) != Fout_end )
111 Иначе
112   Тело цикла — do
113     Записывает в *xout значение *xin
114     Обновляет xin операцией += с fstride*in_stride
112   Условие продолжения — (++xout != Fout_end )
117 Записывает в xout значение Fout_beg
120 Выбор ветви — switch (p)
121   Ветка 2
121     Вызывает bfly2(xout,fstride,m)
121     Выходит из ближайшего цикла или switch — break;
122   Ветка 3
122     Вызывает bfly3(xout,fstride,m)
122     Выходит из ближайшего цикла или switch — break;
123   Ветка 4
123     Вызывает bfly4(xout,fstride,m)
123     Выходит из ближайшего цикла или switch — break;
124   Ветка 5
124     Вызывает bfly5(xout,fstride,m)
124     Выходит из ближайшего цикла или switch — break;
125   Ветка default
125     Вызывает bfly_generic(xout,fstride,m,p)
125     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1805079"></a>

## Eigen::internal::kiss_cpx_fft::bfly2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 130 · function

```
void Eigen::internal::kiss_cpx_fft::bfly2(Complex * Fout,const size_t fstride,int m)
```

AST · строки 130–137

```
132 Цикл — for (int k=0;k<m;++k)
133   Объявляет — Complex t = Fout[m+k] * m_twiddles[k*fstride];
134   Записывает в Fout[m+k] значение Fout[k] - t
135   Обновляет Fout[k] операцией += с t
```

<a id="sym-1805080"></a>

## Eigen::internal::kiss_cpx_fft::bfly4

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 140 · function

```
void Eigen::internal::kiss_cpx_fft::bfly4(Complex * Fout,const size_t fstride,const size_t m)
```

AST · строки 140–160

```
142 Объявляет — Complex scratch[6];
143 Объявляет — int negative_if_inverse = m_inverse * -2 +1;
144 Цикл — for (size_t k=0;k<m;++k)
145   Записывает в scratch[0] значение Fout[k+m] * m_twiddles[k*fstride]
146   Записывает в scratch[1] значение Fout[k+2*m] * m_twiddles[k*fstride*2]
147   Записывает в scratch[2] значение Fout[k+3*m] * m_twiddles[k*fstride*3]
148   Записывает в scratch[5] значение Fout[k] - scratch[1]
150   Обновляет Fout[k] операцией += с scratch[1]
151   Записывает в scratch[3] значение scratch[0] + scratch[2]
152   Записывает в scratch[4] значение scratch[0] - scratch[2]
153   Записывает в scratch[4] значение Complex( scratch[4].imag()*negative_if_inverse , -scratch[4].real()* negative_if_inverse )
155   Записывает в Fout[k+2*m] значение Fout[k] - scratch[3]
156   Обновляет Fout[k] операцией += с scratch[3]
157   Записывает в Fout[k+m] значение scratch[5] + scratch[4]
158   Записывает в Fout[k+3*m] значение scratch[5] - scratch[4]
```

<a id="sym-1805081"></a>

## Eigen::internal::kiss_cpx_fft::bfly3

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 163 · function

```
void Eigen::internal::kiss_cpx_fft::bfly3(Complex * Fout,const size_t fstride,const size_t m)
```

AST · строки 163–189

```
165 Объявляет — size_t k=m;
166 Объявляет — const size_t m2 = 2*m;
167 Объявляет — Complex *tw1,*tw2;
168 Объявляет — Complex scratch[5];
169 Объявляет — Complex epi3;
170 Записывает в epi3 значение m_twiddles[fstride*m]
172 Записывает в tw1 значение tw2=&m_twiddles[0]
174 Тело цикла — do
175   Записывает в scratch[1] значение Fout[m] * *tw1
176   Записывает в scratch[2] значение Fout[m2] * *tw2
178   Записывает в scratch[3] значение scratch[1]+scratch[2]
179   Записывает в scratch[0] значение scratch[1]-scratch[2]
180   Обновляет tw1 операцией += с fstride
181   Обновляет tw2 операцией += с fstride*2
182   Записывает в Fout[m] значение Complex( Fout->real() - Scalar(.5)*scratch[3].real() , Fout->imag() - Scalar(.5)*scratch[3].imag() )
183   Обновляет scratch[0] операцией *= с epi3.imag()
184   Обновляет *Fout операцией += с scratch[3]
185   Записывает в Fout[m2] значение Complex( Fout[m].real() + scratch[0].imag() , Fout[m].imag() - scratch[0].real() )
186   Обновляет Fout[m] операцией += с Complex( -scratch[0].imag(),scratch[0].real() )
187   Операция — ++Fout
174 Условие продолжения — (--k)
```

<a id="sym-1805082"></a>

## Eigen::internal::kiss_cpx_fft::bfly5

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 192 · function

```
void Eigen::internal::kiss_cpx_fft::bfly5(Complex * Fout,const size_t fstride,const size_t m)
```

AST · строки 192–255

```
194 Объявляет — Complex *Fout0,*Fout1,*Fout2,*Fout3,*Fout4;
195 Объявляет — size_t u;
196 Объявляет — Complex scratch[13];
197 Объявляет — Complex * twiddles = &m_twiddles[0];
198 Объявляет — Complex *tw;
199 Объявляет — Complex ya,yb;
200 Записывает в ya значение twiddles[fstride*m]
201 Записывает в yb значение twiddles[fstride*2*m]
203 Записывает в Fout0 значение Fout
204 Записывает в Fout1 значение Fout0+m
205 Записывает в Fout2 значение Fout0+2*m
206 Записывает в Fout3 значение Fout0+3*m
207 Записывает в Fout4 значение Fout0+4*m
209 Записывает в tw значение twiddles
210 Цикл — for ( u=0; u<m; ++u )
211   Записывает в scratch[0] значение *Fout0
213   Записывает в scratch[1] значение *Fout1 * tw[u*fstride]
214   Записывает в scratch[2] значение *Fout2 * tw[2*u*fstride]
215   Записывает в scratch[3] значение *Fout3 * tw[3*u*fstride]
216   Записывает в scratch[4] значение *Fout4 * tw[4*u*fstride]
218   Записывает в scratch[7] значение scratch[1] + scratch[4]
219   Записывает в scratch[10] значение scratch[1] - scratch[4]
220   Записывает в scratch[8] значение scratch[2] + scratch[3]
221   Записывает в scratch[9] значение scratch[2] - scratch[3]
223   Обновляет *Fout0 операцией += с scratch[7]
224   Обновляет *Fout0 операцией += с scratch[8]
226   Записывает в scratch[5] значение scratch[0] + Complex( (scratch[7].real()*ya.real() ) + (scratch[8].real() *yb.real() ), (scratch[7].imag()*ya.real()) + (scratch[8].imag()*yb.real()) )
231   Записывает в scratch[6] значение Complex( (scratch[10].imag()*ya.imag()) + (scratch[9].imag()*yb.imag()), -(scratch[10].real()*ya.imag()) - (scratch[9].real()*yb.imag()) )
236   Записывает в *Fout1 значение scratch[5] - scratch[6]
237   Записывает в *Fout4 значение scratch[5] + scratch[6]
239   Записывает в scratch[11] значение scratch[0] + Complex( (scratch[7].real()*yb.real()) + (scratch[8].real()*ya.real()), (scratch[7].imag()*yb.real()) + (scratch[8].imag()*ya.real()) )
245   Записывает в scratch[12] значение Complex( -(scratch[10].imag()*yb.imag()) + (scratch[9].imag()*ya.imag()), (scratch[10].real()*yb.imag()) - (scratch[9].real()*ya.imag()) )
250   Записывает в *Fout2 значение scratch[11]+scratch[12]
251   Записывает в *Fout3 значение scratch[11]-scratch[12]
253   Операция — ++Fout0
253   Операция — ++Fout1
253   Операция — ++Fout2
253   Операция — ++Fout3
253   Операция — ++Fout4
```

<a id="sym-1805083"></a>

## Eigen::internal::kiss_cpx_fft::bfly_generic

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 259 · function

```
void Eigen::internal::kiss_cpx_fft::bfly_generic(Complex * Fout,const size_t fstride,int m,int p)
```

AST · строки 259–292

```
266 Объявляет — int u,k,q1,q;
267 Объявляет — Complex * twiddles = &m_twiddles[0];
268 Объявляет — Complex t;
269 Объявляет — int Norig = static_cast<int>(m_twiddles.size());
270 Объявляет — Complex * scratchbuf = &m_scratchBuf[0];
272 Цикл — for ( u=0; u<m; ++u )
273   Записывает в k значение u
274   Цикл — for ( q1=0 ; q1<p ; ++q1 )
275     Записывает в scratchbuf[q1] значение Fout[ k ]
276     Обновляет k операцией += с m
279   Записывает в k значение u
280   Цикл — for ( q1=0 ; q1<p ; ++q1 )
281     Объявляет — int twidx=0;
282     Записывает в Fout[ k ] значение scratchbuf[0]
283     Цикл — for (q=1;q<p;++q )
284       Обновляет twidx операцией += с static_cast<int>(fstride) * k
285       Если (twidx>=Norig)
285         Обновляет twidx операцией -= с Norig
286       Записывает в t значение scratchbuf[q] * twiddles[twidx]
287       Обновляет Fout[ k ] операцией += с t
289     Обновляет k операцией += с m
```

<a id="sym-1805084"></a>

## Eigen::internal::kissfft_impl::clear

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 301 · function

```
void Eigen::internal::kissfft_impl::clear()
```

AST · строки 301–305

```
303 Вызывает m_plans.clear()
304 Вызывает m_realTwiddles.clear()
```

<a id="sym-1805085"></a>

## Eigen::internal::kissfft_impl::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 308 · function

```
void Eigen::internal::kissfft_impl::fwd(Complex * dst,const Complex * src,int nfft)
```

AST · строки 308–311

```
310 Вызывает get_plan(nfft,false).work(0, dst, src, 1,1)
```

<a id="sym-1805086"></a>

## Eigen::internal::kissfft_impl::fwd2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 314 · function

```
void Eigen::internal::kissfft_impl::fwd2(Complex * dst,const Complex * src,int n0,int n1)
```

AST · строки 314–320

```
316 Вызывает EIGEN_UNUSED_VARIABLE(dst)
317 Вызывает EIGEN_UNUSED_VARIABLE(src)
318 Вызывает EIGEN_UNUSED_VARIABLE(n0)
319 Вызывает EIGEN_UNUSED_VARIABLE(n1)
```

<a id="sym-1805087"></a>

## Eigen::internal::kissfft_impl::inv2

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 323 · function

```
void Eigen::internal::kissfft_impl::inv2(Complex * dst,const Complex * src,int n0,int n1)
```

AST · строки 323–329

```
325 Вызывает EIGEN_UNUSED_VARIABLE(dst)
326 Вызывает EIGEN_UNUSED_VARIABLE(src)
327 Вызывает EIGEN_UNUSED_VARIABLE(n0)
328 Вызывает EIGEN_UNUSED_VARIABLE(n1)
```

<a id="sym-1805088"></a>

## Eigen::internal::kissfft_impl::fwd

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 336 · function

```
void Eigen::internal::kissfft_impl::fwd(Complex * dst,const Scalar * src,int nfft)
```

AST · строки 336–365

```
338 Если ( nfft&3 )
340   Вызывает m_tmpBuf1.resize(nfft)
341   Вызывает get_plan(nfft,false).work(0, &m_tmpBuf1[0], src, 1,1)
342   Вызывает std::copy(m_tmpBuf1.begin(),m_tmpBuf1.begin()+(nfft>>1)+1,dst )
343 Иначе
344   Объявляет — int ncfft = nfft>>1;
345   Объявляет — int ncfft2 = nfft>>2;
346   Объявляет — Complex * rtw = real_twiddles(ncfft2);
349   Вызывает fwd( dst, reinterpret_cast<const Complex*> (src), ncfft)
350   Объявляет — Complex dc(dst[0].real() + dst[0].imag());
351   Объявляет — Complex nyquist(dst[0].real() - dst[0].imag());
352   Объявляет — int k;
353   Цикл — for ( k=1;k <= ncfft2 ; ++k )
354     Объявляет — Complex fpk = dst[k];
355     Объявляет — Complex fpnk = conj(dst[ncfft-k]);
356     Объявляет — Complex f1k = fpk + fpnk;
357     Объявляет — Complex f2k = fpk - fpnk;
358     Объявляет — Complex tw= f2k * rtw[k-1];
359     Записывает в dst[k] значение (f1k + tw) * Scalar(.5)
360     Записывает в dst[ncfft-k] значение conj(f1k -tw)*Scalar(.5)
362   Записывает в dst[0] значение dc
363   Записывает в dst[ncfft] значение nyquist
```

<a id="sym-1805089"></a>

## Eigen::internal::kissfft_impl::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 369 · function

```
void Eigen::internal::kissfft_impl::inv(Complex * dst,const Complex * src,int nfft)
```

AST · строки 369–372

```
371 Вызывает get_plan(nfft,true).work(0, dst, src, 1,1)
```

<a id="sym-1805090"></a>

## Eigen::internal::kissfft_impl::inv

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 376 · function

```
void Eigen::internal::kissfft_impl::inv(Scalar * dst,const Complex * src,int nfft)
```

AST · строки 376–405

```
378 Если (nfft&3)
379   Вызывает m_tmpBuf1.resize(nfft)
380   Вызывает m_tmpBuf2.resize(nfft)
381   Вызывает std::copy(src,src+(nfft>>1)+1,m_tmpBuf1.begin() )
382   Цикл — for (int k=1;k<(nfft>>1)+1;++k)
383     Записывает в m_tmpBuf1[nfft-k] значение conj(m_tmpBuf1[k])
384   Вызывает inv(&m_tmpBuf2[0],&m_tmpBuf1[0],nfft)
385   Цикл — for (int k=0;k<nfft;++k)
386     Записывает в dst[k] значение m_tmpBuf2[k].real()
387 Иначе
389   Объявляет — int ncfft = nfft>>1;
390   Объявляет — int ncfft2 = nfft>>2;
391   Объявляет — Complex * rtw = real_twiddles(ncfft2);
392   Вызывает m_tmpBuf1.resize(ncfft)
393   Записывает в m_tmpBuf1[0] значение Complex( src[0].real() + src[ncfft].real(), src[0].real() - src[ncfft].real() )
394   Цикл — for (int k = 1; k <= ncfft / 2; ++k)
395     Объявляет — Complex fk = src[k];
396     Объявляет — Complex fnkc = conj(src[ncfft-k]);
397     Объявляет — Complex fek = fk + fnkc;
398     Объявляет — Complex tmp = fk - fnkc;
399     Объявляет — Complex fok = tmp * conj(rtw[k-1]);
400     Записывает в m_tmpBuf1[k] значение fek + fok
401     Записывает в m_tmpBuf1[ncfft-k] значение conj(fek - fok)
403   Вызывает get_plan(ncfft,true).work(0, reinterpret_cast<Complex*>(dst), &m_tmpBuf1[0], 1,1)
```

<a id="sym-1805091"></a>

## Eigen::internal::kissfft_impl::PlanKey

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 417 · function

```
int Eigen::internal::kissfft_impl::PlanKey(int nfft,bool isinverse) const
```

AST · строки 417–417

```
417 Возвращает (nfft<<1) | int(isinverse)
```

<a id="sym-1805092"></a>

## Eigen::internal::kissfft_impl::get_plan

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 420 · function

```
PlanData & Eigen::internal::kissfft_impl::get_plan(int nfft,bool inverse)
```

Границы Ctags · строки 420–429

```
423 Объявляет — PlanData & pd = m_plans[ PlanKey(nfft,inverse) ];
424 Если ( pd.m_twiddles.size() == 0 )
425   Вызывает pd.make_twiddles(nfft,inverse)
426   Вызывает pd.factorize(nfft)
428 Возвращает pd
```

<a id="sym-1805093"></a>

## Eigen::internal::kissfft_impl::real_twiddles

Source/ThirdParty/Eigen/unsupported/Eigen/src/FFT/ei_kissfft_impl.h, строка 432 · function

```
Complex * Eigen::internal::kissfft_impl::real_twiddles(int ncfft2)
```

AST · строки 432–444

```
434 Объявляет — using std::acos;
435 Объявляет — std::vector<Complex> & twidref = m_realTwiddles[ncfft2];
436 Если ( (int)twidref.size() != ncfft2 )
437   Вызывает twidref.resize(ncfft2)
438   Объявляет — int ncfft= ncfft2<<1;
439   Объявляет — Scalar pi = acos( Scalar(-1) );
440   Цикл — for (int k=1;k<=ncfft2;++k)
441     Записывает в twidref[k-1] значение exp( Complex(0,-pi * (Scalar(k) / ncfft + Scalar(.5)) ) )
443 Возвращает &twidref[0]
```

<a id="sym-1805094"></a>

## Eigen::internal::pseudo_inverse

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/ConstrainedConjGrad.h, строка 47 · function

```
void Eigen::internal::pseudo_inverse(const CMatrix & C,CINVMatrix & CINV)
```

AST · строки 47–95

```
50 Операция — typedef typename CMatrix::Scalar Scalar;
51 Операция — typedef typename CMatrix::Index Index;
53 Операция — typedef Matrix<Scalar,Dynamic,1> TmpVec;
55 Объявляет — Index rows = C.rows(), cols = C.cols();
57 Объявляет — TmpVec d(rows), e(rows), l(cols), p(rows), q(rows), r(rows);
58 Объявляет — Scalar rho, rho_1, alpha;
59 Вызывает d.setZero()
61 Операция — typedef Triplet<double> T;
62 Объявляет — std::vector<T> tripletList;
64 Цикл — for (Index i = 0; i < rows; ++i)
66   Записывает в d[i] значение 1.0
67   Записывает в rho значение 1.0
68   Вызывает e.setZero()
69   Записывает в r значение d
70   Записывает в p значение d
72   Цикл с условием — while (rho >= 1e-38)
75     Записывает в l значение C.transpose() * p
76     Записывает в q значение C * l
77     Записывает в alpha значение rho / p.dot(q)
78     Обновляет e операцией += с alpha * p
79     Обновляет r операцией += с -alpha * q
80     Записывает в rho_1 значение rho
81     Записывает в rho значение r.dot(r)
82     Записывает в p значение (rho/rho_1) * p + r
85   Записывает в l значение C.transpose() * e
87   Цикл — for (Index j=0; j<l.size(); ++j)
88     Если (l[j]<1e-15)
89       Вызывает tripletList.push_back(T(i,j,l(j)))
92   Записывает в d[i] значение 0.0
94 Вызывает CINV.setFromTriplets(tripletList.begin(), tripletList.end())
```

<a id="sym-1805095"></a>

## Eigen::internal::constrained_cg

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/ConstrainedConjGrad.h, строка 106 · function

```
void Eigen::internal::constrained_cg(const TMatrix & A,const CMatrix & C,VectorX & x,const VectorB & b,const VectorF & f,IterationController & iter)
```

AST · строки 106–181

```
109 Объявляет — using std::sqrt;
110 Операция — typedef typename TMatrix::Scalar Scalar;
111 Операция — typedef typename TMatrix::Index Index;
112 Операция — typedef Matrix<Scalar,Dynamic,1> TmpVec;
114 Объявляет — Scalar rho = 1.0, rho_1, lambda, gamma;
115 Объявляет — Index xSize = x.size();
116 Объявляет — TmpVec p(xSize), q(xSize), q2(xSize), r(xSize), old_z(xSize), z(xSize), memox(xSize);
119 Объявляет — std::vector<bool> satured(C.rows());
120 Вызывает p.setZero()
121 Вызывает iter.setRhsNorm(sqrt(b.dot(b)))
122 Если (iter.rhsNorm() == 0.0)
122   Вызывает iter.setRhsNorm(1.0)
124 Объявляет — SparseMatrix<Scalar,RowMajor> CINV(C.rows(), C.cols());
125 Вызывает pseudo_inverse(C, CINV)
127 Цикл с условием — while(true)
130   Записывает в old_z значение z
131   Записывает в memox значение x
132   Записывает в r значение b
133   Обновляет r операцией += с A * -x
134   Записывает в z значение r
135   Объявляет — bool transition = false;
136   Цикл — for (Index i = 0; i < C.rows(); ++i)
138     Объявляет — Scalar al = C.row(i).dot(x) - f.coeff(i);
139     Если (al >= -1.0E-15)
141       Если (!satured[i])
143         Записывает в satured[i] значение true
144         Записывает в transition значение true
146       Объявляет — Scalar bb = CINV.row(i).dot(z);
147       Если (bb > 0.0)
149         Цикл — for (typename CMatrix::InnerIterator it(C,i); it; ++it)
150           Обновляет z.coeffRef(it.index()) операцией -= с bb*it.value()
152     Иначе
153       Записывает в satured[i] значение false
157   Записывает в rho_1 значение rho
158   Записывает в rho значение r.dot(z)
160   Если (iter.finished(rho))
160     Выходит из ближайшего цикла или switch — break;
161   Если (transition || iter.first())
161     Записывает в gamma значение 0.0
162   Иначе
162     Записывает в gamma значение (std::max)(0.0, (rho - old_z.dot(z)) / rho_1)
163   Записывает в p значение z + gamma*p
165   Операция — ++iter
167   Записывает в q значение A * p
168   Записывает в lambda значение rho / q.dot(p)
169   Цикл — for (Index i = 0; i < C.rows(); ++i)
171     Если (!satured[i])
173       Объявляет — Scalar bb = C.row(i).dot(p) - f[i];
174       Если (bb > 0.0)
175         Записывает в lambda значение (std::min)(lambda, (f.coeff(i)-C.row(i).dot(x)) / bb)
178   Обновляет x операцией += с lambda * p
179   Обновляет memox операцией -= с x
```

<a id="sym-1805096"></a>

## Eigen::internal::sortWithPermutation

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 39 · function

```
void Eigen::internal::sortWithPermutation(VectorType & vec,IndexType & perm,typename IndexType::Scalar & ncut)
```

AST · строки 39–56

```
41 Вызывает eigen_assert(vec.size() == perm.size())
42 Объявляет — bool flag;
43 Цикл — for (Index k = 0; k < ncut; k++)
45   Записывает в flag значение false
46   Цикл — for (Index j = 0; j < vec.size()-1; j++)
48     Если ( vec(perm(j)) < vec(perm(j+1)) )
50       Вызывает std::swap(perm(j),perm(j+1))
51       Записывает в flag значение true
53     Если (!flag)
53       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1805097"></a>

## Eigen::DGMRES::DGMRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 126 · function

```
Eigen::DGMRES::DGMRES()
```

AST · строки 126–126

```
126 Инициализирует — : Base(),m_restart(30),m_neig(0),m_r(0),m_maxNeig(5),m_isDeflAllocated(false),m_isDeflInitialized(false)
126 Пустое тело функции.
```

<a id="sym-1805098"></a>

## Eigen::DGMRES::DGMRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 139 · function

```
Eigen::DGMRES::DGMRES(const EigenBase<MatrixDerived> & A)
```

AST · строки 139–139

```
139 Инициализирует — : Base(A.derived()), m_restart(30),m_neig(0),m_r(0),m_maxNeig(5),m_isDeflAllocated(false),m_isDeflInitialized(false)
139 Пустое тело функции.
```

<a id="sym-1805099"></a>

## Eigen::DGMRES::~DGMRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 141 · function

```
Eigen::DGMRES::~DGMRES()
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1805100"></a>

## Eigen::DGMRES::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 145 · function

```
void Eigen::DGMRES::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 145–153

```
147 Вызывает EIGEN_STATIC_ASSERT(Rhs::ColsAtCompileTime==1 || Dest::ColsAtCompileTime==1, YOU_TRIED_CALLING_A_VECTOR_METHOD_ON_A_MATRIX)
149 Записывает в m_iterations значение Base::maxIterations()
150 Записывает в m_error значение Base::m_tolerance
152 Вызывает dgmres(matrix(), b, x, Base::m_preconditioner)
```

<a id="sym-1805101"></a>

## Eigen::DGMRES::restart

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 158 · function

```
Index Eigen::DGMRES::restart()
```

AST · строки 158–158

```
158 Возвращает m_restart
```

<a id="sym-1805102"></a>

## Eigen::DGMRES::set_restart

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 163 · function

```
void Eigen::DGMRES::set_restart(const Index restart)
```

Выполняет присваивание m_restart из restart. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в m_restart значение restart
```

<a id="sym-1805103"></a>

## Eigen::DGMRES::setEigenv

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 168 · function

```
void Eigen::DGMRES::setEigenv(const Index neig)
```

AST · строки 168–172

```
170 Записывает в m_neig значение neig
171 Если (neig+1 > m_maxNeig)
171   Записывает в m_maxNeig значение neig+1
```

<a id="sym-1805104"></a>

## Eigen::DGMRES::deflSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 177 · function

```
Index Eigen::DGMRES::deflSize()
```

AST · строки 177–177

```
177 Возвращает m_r
```

<a id="sym-1805105"></a>

## Eigen::DGMRES::setMaxEigenv

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 182 · function

```
void Eigen::DGMRES::setMaxEigenv(const Index maxNeig)
```

Выполняет присваивание m_maxNeig из maxNeig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в m_maxNeig значение maxNeig
```

<a id="sym-1805106"></a>

## Eigen::DGMRES::dgmres

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 187 · prototype

```
void Eigen::DGMRES::dgmres(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805113)

Комментарий исходника

```
DGMRES algorithm
```

<a id="sym-1805107"></a>

## Eigen::DGMRES::dgmresCycle

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 190 · prototype

```
Index Eigen::DGMRES::dgmresCycle(const MatrixType & mat,const Preconditioner & precond,Dest & x,DenseVector & r0,RealScalar & beta,const RealScalar & normRhs,Index & nbIts) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805114)

Комментарий исходника

```
Perform one cycle of GMRES
```

<a id="sym-1805108"></a>

## Eigen::DGMRES::dgmresComputeDeflationData

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 192 · prototype

```
Index Eigen::DGMRES::dgmresComputeDeflationData(const MatrixType & mat,const Preconditioner & precond,const Index & it,StorageIndex & neig) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805118)

Комментарий исходника

```
Compute data to use for deflation
```

<a id="sym-1805109"></a>

## Eigen::DGMRES::dgmresApplyDeflation

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 195 · prototype

```
Index Eigen::DGMRES::dgmresApplyDeflation(const RhsType & In,DestType & Out) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805119)

Комментарий исходника

```
Apply deflation to a vector
```

<a id="sym-1805110"></a>

## Eigen::DGMRES::schurValues

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 196 · prototype

```
ComplexVector Eigen::DGMRES::schurValues(const ComplexSchur<DenseMatrix> & schurofH) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805116)

<a id="sym-1805111"></a>

## Eigen::DGMRES::schurValues

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 197 · prototype

```
ComplexVector Eigen::DGMRES::schurValues(const RealSchur<DenseMatrix> & schurofH) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805117)

<a id="sym-1805112"></a>

## Eigen::DGMRES::dgmresInitDeflation

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 199 · prototype

```
void Eigen::DGMRES::dgmresInitDeflation(Index & rows) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805115)

Комментарий исходника

```
Init data for deflation
```

<a id="sym-1805113"></a>

## Eigen::DGMRES::dgmres

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 228 · function

```
void Eigen::DGMRES::dgmres(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond) const
```

AST · строки 228–272

```
231 Объявляет — const RealScalar considerAsZero = (std::numeric_limits<RealScalar>::min)();
233 Объявляет — RealScalar normRhs = rhs.norm();
234 Если (normRhs <= considerAsZero)
236   Вызывает x.setZero()
237   Записывает в m_error значение 0
238   Завершает вызов без значения
242 Записывает в m_isDeflInitialized значение false
243 Объявляет — Index n = mat.rows();
244 Объявляет — DenseVector r0(n);
245 Объявляет — Index nbIts = 0;
246 Вызывает m_H.resize(m_restart+1, m_restart)
247 Вызывает m_Hes.resize(m_restart, m_restart)
248 Вызывает m_V.resize(n,m_restart+1)
250 Если (x.squaredNorm()==0)
251   Записывает в x значение precond.solve(rhs)
252 Записывает в r0 значение rhs - mat * x
253 Объявляет — RealScalar beta = r0.norm();
255 Записывает в m_error значение beta/normRhs
256 Если (m_error < m_tolerance)
257   Записывает в m_info значение Success
258 Иначе
259   Записывает в m_info значение NoConvergence
262 Цикл с условием — while (nbIts < m_iterations && m_info == NoConvergence)
264   Вызывает dgmresCycle(mat, precond, x, r0, beta, normRhs, nbIts)
267   Если (nbIts < m_iterations && m_info == NoConvergence)
268     Записывает в r0 значение rhs - mat * x
269     Записывает в beta значение r0.norm()
```

<a id="sym-1805114"></a>

## Eigen::DGMRES::dgmresCycle

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 286 · function

```
Index Eigen::DGMRES::dgmresCycle(const MatrixType & mat,const Preconditioner & precond,Dest & x,DenseVector & r0,RealScalar & beta,const RealScalar & normRhs,Index & nbIts) const
```

AST · строки 286–374

```
289 Объявляет — DenseVector g(m_restart+1);
290 Вызывает g.setZero()
291 Записывает в g(0) значение Scalar(beta)
292 Записывает в m_V.col(0) значение r0/beta
293 Записывает в m_info значение NoConvergence
294 Объявляет — std::vector<JacobiRotation<Scalar> >gr(m_restart);
295 Объявляет — Index it = 0;
296 Объявляет — Index n = mat.rows();
297 Объявляет — DenseVector tv1(n), tv2(n);
298 Цикл с условием — while (m_info == NoConvergence && it < m_restart && nbIts < m_iterations)
301   Если (m_isDeflInitialized )
303     Вызывает dgmresApplyDeflation(m_V.col(it), tv1)
304     Записывает в tv2 значение precond.solve(tv1)
306   Иначе
308     Записывает в tv2 значение precond.solve(m_V.col(it))
310   Записывает в tv1 значение mat * tv2
313   Объявляет — Scalar coef;
314   Цикл — for (Index i = 0; i <= it; ++i)
316     Записывает в coef значение tv1.dot(m_V.col(i))
317     Записывает в tv1 значение tv1 - coef * m_V.col(i)
318     Записывает в m_H(i,it) значение coef
319     Записывает в m_Hes(i,it) значение coef
322   Записывает в coef значение tv1.norm()
323   Записывает в m_V.col(it+1) значение tv1/coef
324   Записывает в m_H(it+1, it) значение coef
330   Цикл — for (Index i = 1; i <= it; ++i)
332     Вызывает m_H.col(it).applyOnTheLeft(i-1,i,gr[i-1].adjoint())
335   Вызывает gr[it].makeGivens(m_H(it, it), m_H(it+1,it))
337   Вызывает m_H.col(it).applyOnTheLeft(it,it+1,gr[it].adjoint())
338   Вызывает g.applyOnTheLeft(it,it+1, gr[it].adjoint())
340   Записывает в beta значение std::abs(g(it+1))
341   Записывает в m_error значение beta/normRhs
343   Операция — it++
343   Операция — nbIts++
345   Если (m_error < m_tolerance)
348     Записывает в m_info значение Success
349     Выходит из ближайшего цикла или switch — break;
356 Объявляет — DenseVector nrs(m_restart);
357 Записывает в nrs значение m_H.topLeftCorner(it,it).template triangularView<Upper>().solve(g.head(it))
360 Если (m_isDeflInitialized)
362   Записывает в tv1 значение m_V.leftCols(it) * nrs
363   Вызывает dgmresApplyDeflation(tv1, tv2)
364   Записывает в x значение x + precond.solve(tv2)
366 Иначе
367   Записывает в x значение x + precond.solve(m_V.leftCols(it) * nrs)
370 Если (nbIts < m_iterations && m_info == NoConvergence && m_neig > 0 && (m_r+m_neig) < m_maxNeig)
371   Вызывает dgmresComputeDeflationData(mat, precond, it, m_neig)
372 Возвращает 0
```

<a id="sym-1805115"></a>

## Eigen::DGMRES::dgmresInitDeflation

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 378 · function

```
void Eigen::DGMRES::dgmresInitDeflation(Index & rows) const
```

AST · строки 378–385

```
380 Вызывает m_U.resize(rows, m_maxNeig)
381 Вызывает m_MU.resize(rows, m_maxNeig)
382 Вызывает m_T.resize(m_maxNeig, m_maxNeig)
383 Записывает в m_lambdaN значение 0.0
384 Записывает в m_isDeflAllocated значение true
```

<a id="sym-1805116"></a>

## Eigen::DGMRES::schurValues

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 388 · function

```
DGMRES<_MatrixType,_Preconditioner>::ComplexVector Eigen::DGMRES::schurValues(const ComplexSchur<DenseMatrix> & schurofH) const
```

AST · строки 388–391

```
390 Возвращает schurofH.matrixT().diagonal()
```

<a id="sym-1805117"></a>

## Eigen::DGMRES::schurValues

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 394 · function

```
DGMRES<_MatrixType,_Preconditioner>::ComplexVector Eigen::DGMRES::schurValues(const RealSchur<DenseMatrix> & schurofH) const
```

AST · строки 394–416

```
396 Объявляет — const DenseMatrix& T = schurofH.matrixT();
397 Объявляет — Index it = T.rows();
398 Объявляет — ComplexVector eig(it);
399 Объявляет — Index j = 0;
400 Цикл с условием — while (j < it-1)
402   Если (T(j+1,j) ==Scalar(0))
404     Записывает в eig(j) значение std::complex<RealScalar>(T(j,j),RealScalar(0))
405     Операция — j++
407   Иначе
409     Записывает в eig(j) значение std::complex<RealScalar>(T(j,j),T(j+1,j))
410     Записывает в eig(j+1) значение std::complex<RealScalar>(T(j,j+1),T(j+1,j+1))
411     Операция — j++
414 Если (j < it-1)
414   Записывает в eig(j) значение std::complex<RealScalar>(T(j,j),RealScalar(0))
415 Возвращает eig
```

<a id="sym-1805118"></a>

## Eigen::DGMRES::dgmresComputeDeflationData

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 419 · function

```
Index Eigen::DGMRES::dgmresComputeDeflationData(const MatrixType & mat,const Preconditioner & precond,const Index & it,StorageIndex & neig) const
```

AST · строки 419–500

```
422 Объявляет — typename internal::conditional<NumTraits<Scalar>::IsComplex, ComplexSchur<DenseMatrix>, RealSchur<DenseMatrix> >::type schurofH;
423 Объявляет — bool computeU = true;
424 Объявляет — DenseMatrix matrixQ(it,it);
425 Вызывает matrixQ.setIdentity()
426 Вызывает schurofH.computeFromHessenberg(m_Hes.topLeftCorner(it,it), matrixQ, computeU)
428 Объявляет — ComplexVector eig(it);
429 Объявляет — Matrix<StorageIndex,Dynamic,1>perm(it);
430 Записывает в eig значение this->schurValues(schurofH)
433 Объявляет — DenseRealVector modulEig(it);
434 Цикл — for (Index j=0; j<it; ++j)
434   Записывает в modulEig(j) значение std::abs(eig(j))
435 Вызывает perm.setLinSpaced(it,0,internal::convert_index<StorageIndex>(it-1))
436 Вызывает internal::sortWithPermutation(modulEig, perm, neig)
438 Если (!m_lambdaN)
440   Записывает в m_lambdaN значение (std::max)(modulEig.maxCoeff(), m_lambdaN)
443 Объявляет — Index nbrEig = 0;
444 Цикл с условием — while (nbrEig < neig)
446   Если (eig(perm(it-nbrEig-1)).imag() == RealScalar(0))
446     Операция — nbrEig++
447   Иначе
447     Обновляет nbrEig операцией += с 2
450 Объявляет — DenseMatrix Sr(it, nbrEig);
451 Вызывает Sr.setZero()
452 Цикл — for (Index j = 0; j < nbrEig; j++)
454   Записывает в Sr.col(j) значение schurofH.matrixU().col(perm(it-j-1))
458 Объявляет — DenseMatrix X;
459 Записывает в X значение m_V.leftCols(it) * Sr
460 Если (m_r)
463   Цикл — for (Index j = 0; j < nbrEig; j++)
464     Цикл — for (Index k =0; k < m_r; k++)
465       Записывает в X.col(j) значение X.col(j) - (m_U.col(k).dot(X.col(j)))*m_U.col(k)
469 Объявляет — Index m = m_V.rows();
470 Если (!m_isDeflAllocated)
471   Вызывает dgmresInitDeflation(m)
472 Объявляет — DenseMatrix MX(m, nbrEig);
473 Объявляет — DenseVector tv1(m);
474 Цикл — for (Index j = 0; j < nbrEig; j++)
476   Записывает в tv1 значение mat * X.col(j)
477   Записывает в MX.col(j) значение precond.solve(tv1)
481 Записывает в m_T.block(m_r, m_r, nbrEig, nbrEig) значение X.transpose() * MX
482 Если (m_r)
484   Записывает в m_T.block(0, m_r, m_r, nbrEig) значение m_U.leftCols(m_r).transpose() * MX
485   Записывает в m_T.block(m_r, 0, nbrEig, m_r) значение X.transpose() * m_MU.leftCols(m_r)
489 Цикл — for (Index j = 0; j < nbrEig; j++)
489   Записывает в m_U.col(m_r+j) значение X.col(j)
490 Цикл — for (Index j = 0; j < nbrEig; j++)
490   Записывает в m_MU.col(m_r+j) значение MX.col(j)
492 Обновляет m_r операцией += с nbrEig
495 Вызывает m_luT.compute(m_T.topLeftCorner(m_r, m_r))
498 Записывает в m_isDeflInitialized значение true
499 Возвращает 0
```

<a id="sym-1805119"></a>

## Eigen::DGMRES::dgmresApplyDeflation

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/DGMRES.h, строка 503 · function

```
Index Eigen::DGMRES::dgmresApplyDeflation(const RhsType & x,DestType & y) const
```

AST · строки 503–508

```
505 Объявляет — DenseVector x1 = m_U.leftCols(m_r).transpose() * x;
506 Записывает в y значение x + m_U.leftCols(m_r) * ( m_lambdaN * m_luT.solve(x1) - x1)
507 Возвращает 0
```

<a id="sym-1805120"></a>

## Eigen::internal::gmres

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 56 · function

```
bool Eigen::internal::gmres(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond,Index & iters,const Index & restart,typename Dest::RealScalar & tol_error)
```

AST · строки 56–215

```
59 Объявляет — using std::sqrt;
60 Объявляет — using std::abs;
62 Операция — typedef typename Dest::RealScalar RealScalar;
63 Операция — typedef typename Dest::Scalar Scalar;
64 Операция — typedef Matrix < Scalar, Dynamic, 1 > VectorType;
65 Операция — typedef Matrix < Scalar, Dynamic, Dynamic, ColMajor> FMatrixType;
67 Объявляет — const RealScalar considerAsZero = (std::numeric_limits<RealScalar>::min)();
69 Если (rhs.norm() <= considerAsZero)
71   Вызывает x.setZero()
72   Записывает в tol_error значение 0
73   Возвращает true
76 Объявляет — RealScalar tol = tol_error;
77 Объявляет — const Index maxIters = iters;
78 Записывает в iters значение 0
80 Объявляет — const Index m = mat.rows();
83 Объявляет — VectorType p0 = rhs - mat*x;
84 Объявляет — VectorType r0 = precond.solve(p0);
86 Объявляет — const RealScalar r0Norm = r0.norm();
89 Если (r0Norm == 0)
91   Записывает в tol_error значение 0
92   Возвращает true
96 Объявляет — FMatrixType H = FMatrixType::Zero(m, restart + 1);
97 Объявляет — VectorType w = VectorType::Zero(restart + 1);
98 Объявляет — VectorType tau = VectorType::Zero(restart + 1);
101 Объявляет — std::vector < JacobiRotation < Scalar > > G(restart);
104 Объявляет — VectorType t(m), v(m), workspace(m), x_new(m);
107 Объявляет — Ref<VectorType> H0_tail = H.col(0).tail(m - 1);
108 Объявляет — RealScalar beta;
109 Вызывает r0.makeHouseholder(H0_tail, tau.coeffRef(0), beta)
110 Записывает в w(0) значение Scalar(beta)
112 Цикл — for (Index k = 1; k <= restart; ++k)
114   Операция — ++iters
116   Записывает в v значение VectorType::Unit(m, k - 1)
120   Цикл — for (Index i = k - 1; i >= 0; --i)
121     Вызывает v.tail(m - i).applyHouseholderOnTheLeft(H.col(i).tail(m - i - 1), tau.coeffRef(i), workspace.data())
125   Записывает в t.noalias() значение mat * v
126   Записывает в v значение precond.solve(t)
130   Цикл — for (Index i = 0; i < k; ++i)
131     Вызывает v.tail(m - i).applyHouseholderOnTheLeft(H.col(i).tail(m - i - 1), tau.coeffRef(i), workspace.data())
134   Если (v.tail(m - k).norm() != 0.0)
136     Если (k <= restart)
139       Объявляет — Ref<VectorType> Hk_tail = H.col(k).tail(m - k - 1);
140       Вызывает v.tail(m - k).makeHouseholder(Hk_tail, tau.coeffRef(k), beta)
143       Вызывает v.tail(m - k).applyHouseholderOnTheLeft(Hk_tail, tau.coeffRef(k), workspace.data())
147   Если (k > 1)
149     Цикл — for (Index i = 0; i < k - 1; ++i)
152       Вызывает v.applyOnTheLeft(i, i + 1, G[i].adjoint())
156   Если (k<m && v(k) != (Scalar) 0)
159     Вызывает G[k - 1].makeGivens(v(k - 1), v(k))
162     Вызывает v.applyOnTheLeft(k - 1, k, G[k - 1].adjoint())
163     Вызывает w.applyOnTheLeft(k - 1, k, G[k - 1].adjoint())
167   Записывает в H.col(k-1).head(k) значение v.head(k)
169   Записывает в tol_error значение abs(w(k)) / r0Norm
170   Объявляет — bool stop = (k==m || tol_error < tol || iters == maxIters);
172   Если (stop || k == restart)
175     Объявляет — Ref<VectorType> y = w.head(k);
176     Вызывает H.topLeftCorner(k, k).template triangularView <Upper>().solveInPlace(y)
179     Вызывает x_new.setZero()
180     Цикл — for (Index i = k - 1; i >= 0; --i)
182       Обновляет x_new(i) операцией += с y(i)
184       Вызывает x_new.tail(m - i).applyHouseholderOnTheLeft(H.col(i).tail(m - i - 1), tau.coeffRef(i), workspace.data())
187     Обновляет x операцией += с x_new
189     Если (stop)
191       Возвращает true
193     Иначе
195       Записывает в k значение 0
198       Записывает в p0.noalias() значение rhs - mat*x
199       Записывает в r0 значение precond.solve(p0)
202       Вызывает H.setZero()
203       Вызывает w.setZero()
204       Вызывает tau.setZero()
207       Вызывает r0.makeHouseholder(H0_tail, tau.coeffRef(0), beta)
208       Записывает в w(0) значение Scalar(beta)
213 Возвращает false
```

<a id="sym-1805121"></a>

## Eigen::GMRES::GMRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 291 · function

```
Eigen::GMRES::GMRES()
```

AST · строки 291–291

```
291 Инициализирует — : Base(), m_restart(30)
291 Пустое тело функции.
```

<a id="sym-1805122"></a>

## Eigen::GMRES::GMRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 304 · function

```
Eigen::GMRES::GMRES(const EigenBase<MatrixDerived> & A)
```

AST · строки 304–304

```
304 Инициализирует — : Base(A.derived()), m_restart(30)
304 Пустое тело функции.
```

<a id="sym-1805123"></a>

## Eigen::GMRES::~GMRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 306 · function

```
Eigen::GMRES::~GMRES()
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1805124"></a>

## Eigen::GMRES::get_restart

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 310 · function

```
Index Eigen::GMRES::get_restart()
```

AST · строки 310–310

```
310 Возвращает m_restart
```

<a id="sym-1805125"></a>

## Eigen::GMRES::set_restart

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 315 · function

```
void Eigen::GMRES::set_restart(const Index restart)
```

Выполняет присваивание m_restart из restart. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–315

```
315 Записывает в m_restart значение restart
```

<a id="sym-1805126"></a>

## Eigen::GMRES::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/GMRES.h, строка 319 · function

```
void Eigen::GMRES::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 319–327

```
321 Записывает в m_iterations значение Base::maxIterations()
322 Записывает в m_error значение Base::m_tolerance
323 Объявляет — bool ret = internal::gmres(matrix(), b, x, Base::m_preconditioner, m_iterations, m_restart, m_error);
324 Записывает в m_info значение (!ret) ? NumericalIssue : m_error <= Base::m_tolerance ? Success : NoConvergence
```

<a id="sym-1805127"></a>

## Eigen::internal::omega

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 36 · function

```
Vector::Scalar Eigen::internal::omega(const Vector & t,const Vector & s,RealScalar angle)
```

AST · строки 36–56

```
38 Объявляет — using numext::abs;
39 Операция — typedef typename Vector::Scalar Scalar;
40 Объявляет — const RealScalar ns = s.norm();
41 Объявляет — const RealScalar nt = t.norm();
42 Объявляет — const Scalar ts = t.dot(s);
43 Объявляет — const RealScalar rho = abs(ts / (nt * ns));
45 Если (rho < angle)
46   Если (ts == Scalar(0))
47     Возвращает Scalar(0)
53   Возвращает angle * (ns / nt) * (ts / abs(ts))
55 Возвращает ts / (nt * nt)
```

<a id="sym-1805128"></a>

## Eigen::internal::idrs

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 59 · function

```
bool Eigen::internal::idrs(const MatrixType & A,const Rhs & b,Dest & x,const Preconditioner & precond,Index & iter,typename Dest::RealScalar & relres,Index S,bool smoothing,typename Dest::RealScalar angle,bool replacement)
```

AST · строки 59–270

```
63 Операция — typedef typename Dest::RealScalar RealScalar;
64 Операция — typedef typename Dest::Scalar Scalar;
65 Операция — typedef Matrix<Scalar, Dynamic, 1> VectorType;
66 Операция — typedef Matrix<Scalar, Dynamic, Dynamic, ColMajor> DenseMatrixType;
67 Объявляет — const Index N = b.size();
68 Записывает в S значение S < x.rows() ? S : x.rows()
69 Объявляет — const RealScalar tol = relres;
70 Объявляет — const Index maxit = iter;
72 Объявляет — Index replacements = 0;
73 Объявляет — bool trueres = false;
75 Объявляет — FullPivLU<DenseMatrixType> lu_solver;
77 Объявляет — DenseMatrixType P;
79 Объявляет — HouseholderQR<DenseMatrixType> qr(DenseMatrixType::Random(N, S));
80 Записывает в P значение (qr.householderQ() * DenseMatrixType::Identity(N, S))
83 Объявляет — const RealScalar normb = b.norm();
85 Если (internal::isApprox(normb, RealScalar(0)))
88   Вызывает x.setZero()
89   Записывает в iter значение 0
90   Записывает в relres значение 0
91   Возвращает true
104 Объявляет — const RealScalar mp = RealScalar(1e3) * NumTraits<Scalar>::epsilon();
109 Объявляет — const RealScalar tolb = tol * normb;
110 Объявляет — VectorType r = b - A * x;
112 Объявляет — VectorType x_s, r_s;
114 Если (smoothing)
116   Записывает в x_s значение x
117   Записывает в r_s значение r
120 Объявляет — RealScalar normr = r.norm();
122 Если (normr <= tolb)
125   Записывает в iter значение 0
126   Записывает в relres значение normr / normb
127   Возвращает true
130 Объявляет — DenseMatrixType G = DenseMatrixType::Zero(N, S);
131 Объявляет — DenseMatrixType U = DenseMatrixType::Zero(N, S);
132 Объявляет — DenseMatrixType M = DenseMatrixType::Identity(S, S);
133 Объявляет — VectorType t(N), v(N);
134 Объявляет — Scalar om = 1.;
137 Записывает в iter значение 0
139 Цикл с условием — while (normr > tolb && iter < maxit)
142   Объявляет — VectorType f = (r.adjoint() * P).adjoint();
144   Цикл — for (Index k = 0; k < S; ++k)
148     Вызывает lu_solver.compute(M.block(k , k , S -k, S - k ))
149     Объявляет — VectorType c = lu_solver.solve(f.segment(k , S - k ));
151     Записывает в v значение r - G.rightCols(S - k ) * c
153     Записывает в v значение precond.solve(v)
156     Записывает в U.col(k) значение U.rightCols(S - k ) * c + om * v
157     Записывает в G.col(k) значение A * U.col(k )
160     Цикл — for (Index i = 0; i < k-1 ; ++i)
163       Объявляет — Scalar alpha = P.col(i ).dot(G.col(k )) / M(i, i );
164       Записывает в G.col(k ) значение G.col(k ) - alpha * G.col(i )
165       Записывает в U.col(k ) значение U.col(k ) - alpha * U.col(i )
170     Записывает в M.block(k , k , S - k , 1) значение (G.col(k ).adjoint() * P.rightCols(S - k )).adjoint()
172     Если (internal::isApprox(M(k,k), Scalar(0)))
174       Возвращает false
178     Объявляет — Scalar beta = f(k ) / M(k , k );
179     Записывает в r значение r - beta * G.col(k )
180     Записывает в x значение x + beta * U.col(k )
181     Записывает в normr значение r.norm()
183     Если (replacement && normr > tolb / mp)
185       Записывает в trueres значение true
189     Если (smoothing)
191       Записывает в t значение r_s - r
193       Объявляет — Scalar gamma = t.dot(r_s) / t.norm();
194       Записывает в r_s значение r_s - gamma * t
195       Записывает в x_s значение x_s - gamma * (x_s - x)
196       Записывает в normr значение r_s.norm()
199     Если (normr < tolb || iter == maxit)
201       Выходит из ближайшего цикла или switch — break;
205     Если (k < S-1)
207       Записывает в f.segment(k + 1, S - (k + 1) ) значение f.segment(k + 1 , S - (k + 1)) - beta * M.block(k + 1 , k , S - (k + 1), 1)
211   Если (normr < tolb || iter == maxit)
213     Выходит из ближайшего цикла или switch — break;
219   Записывает в v значение r
220   Записывает в v значение precond.solve(v)
223   Записывает в t значение A * v
226   Записывает в om значение internal::omega(t, r, angle)
228   Если (om == RealScalar(0.0))
230     Возвращает false
233   Записывает в r значение r - om * t
234   Записывает в x значение x + om * v
235   Записывает в normr значение r.norm()
237   Если (replacement && normr > tolb / mp)
239     Записывает в trueres значение true
243   Если (trueres && normr < normb)
245     Записывает в r значение b - A * x
246     Записывает в trueres значение false
247     Операция — replacements++
251   Если (smoothing)
253     Записывает в t значение r_s - r
254     Объявляет — Scalar gamma = t.dot(r_s) /t.norm();
255     Записывает в r_s значение r_s - gamma * t
256     Записывает в x_s значение x_s - gamma * (x_s - x)
257     Записывает в normr значение r_s.norm()
260   Операция — iter++
264 Если (smoothing)
266   Записывает в x значение x_s
268 Записывает в relres значение normr/normb
269 Возвращает true
```

<a id="sym-1805129"></a>

## Eigen::IDRS::IDRS

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 354 · function

```
Eigen::IDRS::IDRS()
```

AST · строки 354–354

```
354 Инициализирует — : m_S(4), m_smoothing(false), m_angle(RealScalar(0.7)), m_residual(false)
354 Пустое тело функции.
```

<a id="sym-1805130"></a>

## Eigen::IDRS::IDRS

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 367 · function

```
Eigen::IDRS::IDRS(const EigenBase<MatrixDerived> & A)
```

AST · строки 367–368

```
367 Инициализирует — : Base(A.derived()), m_S(4), m_smoothing(false), m_angle(RealScalar(0.7)), m_residual(false)
368 Пустое тело функции.
```

<a id="sym-1805131"></a>

## Eigen::IDRS::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 377 · function

```
void Eigen::IDRS::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 377–385

```
379 Записывает в m_iterations значение Base::maxIterations()
380 Записывает в m_error значение Base::m_tolerance
382 Объявляет — bool ret = internal::idrs(matrix(), b, x, Base::m_preconditioner, m_iterations, m_error, m_S,m_smoothing,m_angle,m_residual);
384 Записывает в m_info значение (!ret) ? NumericalIssue : m_error <= Base::m_tolerance ? Success : NoConvergence
```

<a id="sym-1805132"></a>

## Eigen::IDRS::setS

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 388 · function

```
void Eigen::IDRS::setS(Index S)
```

AST · строки 388–396

```
390 Если (S < 1)
392   Записывает в S значение 4
395 Записывает в m_S значение S
```

<a id="sym-1805133"></a>

## Eigen::IDRS::setSmoothing

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 404 · function

```
void Eigen::IDRS::setSmoothing(bool smoothing)
```

Выполняет присваивание m_smoothing из smoothing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–407

```
406 Записывает в m_smoothing значение smoothing
```

<a id="sym-1805134"></a>

## Eigen::IDRS::setAngle

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 419 · function

```
void Eigen::IDRS::setAngle(RealScalar angle)
```

Выполняет присваивание m_angle из angle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 419–422

```
421 Записывает в m_angle значение angle
```

<a id="sym-1805135"></a>

## Eigen::IDRS::setResidualUpdate

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IDRS.h, строка 427 · function

```
void Eigen::IDRS::setResidualUpdate(bool update)
```

Выполняет присваивание m_residual из update. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 427–430

```
429 Записывает в m_residual значение update
```

<a id="sym-1805136"></a>

## Eigen::IncompleteLU::IncompleteLU

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IncompleteLU.h, строка 30 · function

```
Eigen::IncompleteLU::IncompleteLU()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1805137"></a>

## Eigen::IncompleteLU::IncompleteLU

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IncompleteLU.h, строка 33 · function

```
Eigen::IncompleteLU::IncompleteLU(const MatrixType & mat)
```

Передаёт управление compute с аргументами mat. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает compute(mat)
```

<a id="sym-1805138"></a>

## Eigen::IncompleteLU::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IncompleteLU.h, строка 38 · function

```
Index Eigen::IncompleteLU::rows() const
```

Возвращает результат m_lu.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает m_lu.rows()
```

<a id="sym-1805139"></a>

## Eigen::IncompleteLU::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IncompleteLU.h, строка 39 · function

```
Index Eigen::IncompleteLU::cols() const
```

Возвращает результат m_lu.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает m_lu.cols()
```

<a id="sym-1805140"></a>

## Eigen::IncompleteLU::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IncompleteLU.h, строка 42 · function

```
IncompleteLU & Eigen::IncompleteLU::compute(const MatrixType & mat)
```

Границы Ctags · строки 42–75

```
44 Записывает в m_lu значение mat
45 Объявляет — int size = mat.cols();
46 Объявляет — Vector diag(size);
47 Цикл — for(int i=0; i<size; ++i)
49   Объявляет — typename FactorType::InnerIterator k_it(m_lu,i);
50   Цикл — for(; k_it && k_it.index()<i; ++k_it)
52     Объявляет — int k = k_it.index();
53     Обновляет k_it.valueRef() операцией /= с diag(k)
55     Объявляет — typename FactorType::InnerIterator j_it(k_it);
56     Объявляет — typename FactorType::InnerIterator kj_it(m_lu, k);
57     Цикл с условием — while(kj_it && kj_it.index()<=k)
57       Операция — ++kj_it
58     Цикл — for(++j_it; j_it; )
60       Если (kj_it.index()==j_it.index())
62         Обновляет j_it.valueRef() операцией -= с k_it.value() * kj_it.value()
63         Операция — ++j_it
64         Операция — ++kj_it
66       Иначе
66         Если (kj_it.index()<j_it.index())
66           Операция — ++kj_it
67         Иначе
67           Операция — ++j_it
70   Если (k_it && k_it.index()==i)
70     Записывает в diag(i) значение k_it.value()
71   Иначе
71     Записывает в diag(i) значение 1
73 Записывает в m_isInitialized значение true
74 Возвращает *this
```

<a id="sym-1805141"></a>

## Eigen::IncompleteLU::_solve_impl

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IncompleteLU.h, строка 78 · function

```
void Eigen::IncompleteLU::_solve_impl(const Rhs & b,Dest & x) const
```

AST · строки 78–82

```
80 Записывает в x значение m_lu.template triangularView<UnitLower>().solve(b)
81 Записывает в x значение m_lu.template triangularView<Upper>().solve(x)
```

<a id="sym-1805142"></a>

## Eigen::IterationController::init

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 85 · function

```
void Eigen::IterationController::init()
```

AST · строки 85–90

```
87 Записывает в m_nit значение 0
87 Записывает в m_res значение 0.0
87 Записывает в m_written значение false
88 Записывает в m_resminreach значение 1E50
88 Записывает в m_resadd значение 0.0
89 Записывает в m_callback значение 0
```

<a id="sym-1805143"></a>

## Eigen::IterationController::IterationController

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 92 · function

```
Eigen::IterationController::IterationController(double r=1.0E-8,int noi=0,size_t mit=size_t (-1))
```

AST · строки 92–93

```
93 Инициализирует — : m_rhsn(1.0), m_maxiter(mit), m_noise(noi), m_resmax(r)
93 Вызывает init()
```

<a id="sym-1805144"></a>

## Eigen::IterationController::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 95 · function

```
void Eigen::IterationController::operator ++(int)
```

AST · строки 95–95

```
95 Операция — m_nit++
95 Записывает в m_written значение false
95 Обновляет m_resadd операцией += с m_res
```

<a id="sym-1805145"></a>

## Eigen::IterationController::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 96 · function

```
void Eigen::IterationController::operator ++()
```

AST · строки 96–96

```
96 Операция — (*this)++
```

<a id="sym-1805146"></a>

## Eigen::IterationController::first

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 98 · function

```
bool Eigen::IterationController::first()
```

Результат определяет оператор == для левого операнда m_nit и правого операнда 0.

AST · строки 98–98

```
98 Возвращает m_nit == 0
```

<a id="sym-1805147"></a>

## Eigen::IterationController::noiseLevel

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 101 · function

```
int Eigen::IterationController::noiseLevel() const
```

AST · строки 101–101

```
101 Возвращает m_noise
```

<a id="sym-1805148"></a>

## Eigen::IterationController::setNoiseLevel

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 102 · function

```
void Eigen::IterationController::setNoiseLevel(int n)
```

Выполняет присваивание m_noise из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в m_noise значение n
```

<a id="sym-1805149"></a>

## Eigen::IterationController::reduceNoiseLevel

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 103 · function

```
void Eigen::IterationController::reduceNoiseLevel()
```

AST · строки 103–103

```
103 Если (m_noise > 0)
103   Операция — m_noise--
```

<a id="sym-1805150"></a>

## Eigen::IterationController::maxResidual

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 105 · function

```
double Eigen::IterationController::maxResidual() const
```

AST · строки 105–105

```
105 Возвращает m_resmax
```

<a id="sym-1805151"></a>

## Eigen::IterationController::setMaxResidual

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 106 · function

```
void Eigen::IterationController::setMaxResidual(double r)
```

Выполняет присваивание m_resmax из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в m_resmax значение r
```

<a id="sym-1805152"></a>

## Eigen::IterationController::residual

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 108 · function

```
double Eigen::IterationController::residual() const
```

AST · строки 108–108

```
108 Возвращает m_res
```

<a id="sym-1805153"></a>

## Eigen::IterationController::setCallback

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 111 · function

```
void Eigen::IterationController::setCallback(void (* t)(const IterationController &))
```

Выполняет присваивание m_callback из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в m_callback значение t
```

<a id="sym-1805154"></a>

## Eigen::IterationController::iteration

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 116 · function

```
size_t Eigen::IterationController::iteration() const
```

AST · строки 116–116

```
116 Возвращает m_nit
```

<a id="sym-1805155"></a>

## Eigen::IterationController::setIteration

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 117 · function

```
void Eigen::IterationController::setIteration(size_t i)
```

Выполняет присваивание m_nit из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в m_nit значение i
```

<a id="sym-1805156"></a>

## Eigen::IterationController::maxIterarions

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 119 · function

```
size_t Eigen::IterationController::maxIterarions() const
```

AST · строки 119–119

```
119 Возвращает m_maxiter
```

<a id="sym-1805157"></a>

## Eigen::IterationController::setMaxIterations

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 120 · function

```
void Eigen::IterationController::setMaxIterations(size_t i)
```

Выполняет присваивание m_maxiter из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в m_maxiter значение i
```

<a id="sym-1805158"></a>

## Eigen::IterationController::rhsNorm

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 122 · function

```
double Eigen::IterationController::rhsNorm() const
```

AST · строки 122–122

```
122 Возвращает m_rhsn
```

<a id="sym-1805159"></a>

## Eigen::IterationController::setRhsNorm

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 123 · function

```
void Eigen::IterationController::setRhsNorm(double r)
```

Выполняет присваивание m_rhsn из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в m_rhsn значение r
```

<a id="sym-1805160"></a>

## Eigen::IterationController::converged

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 125 · function

```
bool Eigen::IterationController::converged() const
```

AST · строки 125–125

```
125 Возвращает m_res <= m_rhsn * m_resmax
```

<a id="sym-1805161"></a>

## Eigen::IterationController::converged

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 126 · function

```
bool Eigen::IterationController::converged(double nr)
```

AST · строки 126–132

```
128 Объявляет — using std::abs;
129 Записывает в m_res значение abs(nr)
130 Записывает в m_resminreach значение (std::min)(m_resminreach, m_res)
131 Возвращает converged()
```

<a id="sym-1805162"></a>

## Eigen::IterationController::converged

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 133 · function

```
bool Eigen::IterationController::converged(const VectorType & v)
```

AST · строки 133–134

```
134 Возвращает converged(v.squaredNorm())
```

<a id="sym-1805163"></a>

## Eigen::IterationController::finished

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 136 · function

```
bool Eigen::IterationController::finished(double nr)
```

AST · строки 136–145

```
138 Если (m_callback)
138   Вызывает m_callback(*this)
139 Если (m_noise > 0 && !m_written)
141   Вызывает converged(nr)
142   Записывает в m_written значение true
144 Возвращает (m_nit >= m_maxiter || converged(nr))
```

<a id="sym-1805164"></a>

## Eigen::IterationController::finished

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/IterationController.h, строка 147 · function

```
bool Eigen::IterationController::finished(const MatrixBase<VectorType> & v)
```

AST · строки 147–148

```
148 Возвращает finished(double(v.squaredNorm()))
```

<a id="sym-1805165"></a>

## Eigen::internal::minres

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/MINRES.h, строка 32 · function

```
EIGEN_DONT_INLINE void Eigen::internal::minres(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond,Index & iters,typename Dest::RealScalar & tol_error)
```

AST · строки 32–137

```
36 Объявляет — using std::sqrt;
37 Операция — typedef typename Dest::RealScalar RealScalar;
38 Операция — typedef typename Dest::Scalar Scalar;
39 Операция — typedef Matrix<Scalar,Dynamic,1> VectorType;
42 Объявляет — const RealScalar rhsNorm2(rhs.squaredNorm());
43 Если (rhsNorm2 == 0)
45   Вызывает x.setZero()
46   Записывает в iters значение 0
47   Записывает в tol_error значение 0
48   Завершает вызов без значения
52 Объявляет — const Index maxIters(iters);
53 Объявляет — const Index N(mat.cols());
54 Объявляет — const RealScalar threshold2(tol_error*tol_error*rhsNorm2);
57 Объявляет — VectorType v_old(N);
58 Объявляет — VectorType v( VectorType::Zero(N) );
59 Объявляет — VectorType v_new(rhs-mat*x);
60 Объявляет — RealScalar residualNorm2(v_new.squaredNorm());
61 Объявляет — VectorType w(N);
62 Объявляет — VectorType w_new(precond.solve(v_new));
64 Объявляет — RealScalar beta_new2(v_new.dot(w_new));
65 Вызывает eigen_assert(beta_new2 >= 0.0 && "PRECONDITIONER IS NOT POSITIVE DEFINITE")
66 Объявляет — RealScalar beta_new(sqrt(beta_new2));
67 Объявляет — const RealScalar beta_one(beta_new);
69 Объявляет — RealScalar c(1.0);
70 Объявляет — RealScalar c_old(1.0);
71 Объявляет — RealScalar s(0.0);
72 Объявляет — RealScalar s_old(0.0);
73 Объявляет — VectorType p_oold(N);
74 Объявляет — VectorType p_old(VectorType::Zero(N));
75 Объявляет — VectorType p(p_old);
76 Объявляет — RealScalar eta(1.0);
78 Записывает в iters значение 0
79 Цикл с условием — while ( iters < maxIters )
91   Объявляет — const RealScalar beta(beta_new);
92   Записывает в v_old значение v
93   Обновляет v_new операцией /= с beta_new
94   Обновляет w_new операцией /= с beta_new
95   Записывает в v значение v_new
96   Записывает в w значение w_new
97   Записывает в v_new.noalias() значение mat*w - beta*v_old
98   Объявляет — const RealScalar alpha = v_new.dot(w);
99   Обновляет v_new операцией -= с alpha*v
100   Записывает в w_new значение precond.solve(v_new)
101   Записывает в beta_new2 значение v_new.dot(w_new)
102   Вызывает eigen_assert(beta_new2 >= 0.0 && "PRECONDITIONER IS NOT POSITIVE DEFINITE")
103   Записывает в beta_new значение sqrt(beta_new2)
106   Объявляет — const RealScalar r2 =s*alpha+c*c_old*beta;
107   Объявляет — const RealScalar r3 =s_old*beta;
108   Объявляет — const RealScalar r1_hat=c*alpha-c_old*s*beta;
109   Объявляет — const RealScalar r1 =sqrt( std::pow(r1_hat,2) + std::pow(beta_new,2) );
110   Записывает в c_old значение c
111   Записывает в s_old значение s
112   Записывает в c значение r1_hat/r1
113   Записывает в s значение beta_new/r1
116   Записывает в p_oold значение p_old
117   Записывает в p_old значение p
118   Записывает в p.noalias() значение (w-r2*p_old-r3*p_oold) /r1
119   Обновляет x операцией += с beta_one*c*eta*p
123   Обновляет residualNorm2 операцией *= с s*s
125   Если ( residualNorm2 < threshold2)
127     Выходит из ближайшего цикла или switch — break;
130   Записывает в eta значение -s*eta
131   Операция — iters++
136 Записывает в tol_error значение std::sqrt(residualNorm2 / rhsNorm2)
```

<a id="sym-1805166"></a>

## Eigen::MINRES::MINRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/MINRES.h, строка 216 · function

```
Eigen::MINRES::MINRES()
```

AST · строки 216–216

```
216 Инициализирует — : Base()
216 Пустое тело функции.
```

<a id="sym-1805167"></a>

## Eigen::MINRES::MINRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/MINRES.h, строка 229 · function

```
Eigen::MINRES::MINRES(const EigenBase<MatrixDerived> & A)
```

AST · строки 229–229

```
229 Инициализирует — : Base(A.derived())
229 Пустое тело функции.
```

<a id="sym-1805168"></a>

## Eigen::MINRES::~MINRES

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/MINRES.h, строка 232 · function

```
Eigen::MINRES::~MINRES()
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1805169"></a>

## Eigen::MINRES::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/MINRES.h, строка 236 · function

```
void Eigen::MINRES::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 236–259

```
238 Операция — typedef typename Base::MatrixWrapper MatrixWrapper;
239 Операция — typedef typename Base::ActualMatrixType ActualMatrixType;
240 Операция — enum { TransposeInput = (!MatrixWrapper::MatrixFree) && (UpLo==(Lower|Upper)) && (!MatrixType::IsRowMajor) && (!NumTraits<Scalar>::IsComplex) }
246 Операция — typedef typename internal::conditional<TransposeInput,Transpose<const ActualMatrixType>, ActualMatrixType const&>::type RowMajorWrapper;
247 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(MatrixWrapper::MatrixFree,UpLo==(Lower|Upper)),MATRIX_FREE_CONJUGATE_GRADIENT_IS_COMPATIBLE_WITH_UPPER_UNION_LOWER_MODE_ONLY)
248 Операция — typedef typename internal::conditional<UpLo==(Lower|Upper), RowMajorWrapper, typename MatrixWrapper::template ConstSelfAdjointViewReturnType<UpLo>::Type >::type SelfAdjointWrapper;
253 Записывает в m_iterations значение Base::maxIterations()
254 Записывает в m_error значение Base::m_tolerance
255 Объявляет — RowMajorWrapper row_mat(matrix());
256 Вызывает internal::minres(SelfAdjointWrapper(row_mat), b, x, Base::m_preconditioner, m_iterations, m_error)
258 Записывает в m_info значение m_error <= Base::m_tolerance ? Success : NoConvergence
```

<a id="sym-1805170"></a>

## Eigen::IterScaling::IterScaling

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 56 · function

```
Eigen::IterScaling::IterScaling()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает init()
```

<a id="sym-1805171"></a>

## Eigen::IterScaling::IterScaling

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 58 · function

```
Eigen::IterScaling::IterScaling(const MatrixType & matrix)
```

AST · строки 58–62

```
60 Вызывает init()
61 Вызывает compute(matrix)
```

<a id="sym-1805172"></a>

## Eigen::IterScaling::~IterScaling

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 64 · function

```
Eigen::IterScaling::~IterScaling()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1805173"></a>

## Eigen::IterScaling::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 73 · function

```
void Eigen::IterScaling::compute(const MatrixType & mat)
```

AST · строки 73–143

```
75 Объявляет — using std::abs;
76 Объявляет — int m = mat.rows();
77 Объявляет — int n = mat.cols();
78 Вызывает eigen_assert((m>0 && m == n) && "Please give a non - empty matrix")
79 Вызывает m_left.resize(m)
80 Вызывает m_right.resize(n)
81 Вызывает m_left.setOnes()
82 Вызывает m_right.setOnes()
83 Записывает в m_matrix значение mat
84 Объявляет — VectorXd Dr, Dc, DrRes, DcRes;
85 Вызывает Dr.resize(m)
85 Вызывает Dc.resize(n)
86 Вызывает DrRes.resize(m)
86 Вызывает DcRes.resize(n)
87 Объявляет — double EpsRow = 1.0, EpsCol = 1.0;
88 Объявляет — int its = 0;
89 Тело цикла — do
92   Вызывает Dr.setZero()
92   Вызывает Dc.setZero()
93   Цикл — for (int k=0; k<m_matrix.outerSize(); ++k)
95     Цикл — for (typename MatrixType::InnerIterator it(m_matrix, k); it; ++it)
97       Если ( Dr(it.row()) < abs(it.value()) )
98         Записывает в Dr(it.row()) значение abs(it.value())
100       Если ( Dc(it.col()) < abs(it.value()) )
101         Записывает в Dc(it.col()) значение abs(it.value())
104   Цикл — for (int i = 0; i < m; ++i)
106     Записывает в Dr(i) значение std::sqrt(Dr(i))
108   Цикл — for (int i = 0; i < n; ++i)
110     Записывает в Dc(i) значение std::sqrt(Dc(i))
113   Цикл — for (int i = 0; i < m; ++i)
115     Обновляет m_left(i) операцией /= с Dr(i)
117   Цикл — for (int i = 0; i < n; ++i)
119     Обновляет m_right(i) операцией /= с Dc(i)
122   Вызывает DrRes.setZero()
122   Вызывает DcRes.setZero()
123   Цикл — for (int k=0; k<m_matrix.outerSize(); ++k)
125     Цикл — for (typename MatrixType::InnerIterator it(m_matrix, k); it; ++it)
127       Записывает в it.valueRef() значение it.value()/( Dr(it.row()) * Dc(it.col()) )
129       Если ( DrRes(it.row()) < abs(it.value()) )
130         Записывает в DrRes(it.row()) значение abs(it.value())
132       Если ( DcRes(it.col()) < abs(it.value()) )
133         Записывает в DcRes(it.col()) значение abs(it.value())
136   Записывает в DrRes.array() значение (1-DrRes.array()).abs()
137   Записывает в EpsRow значение DrRes.maxCoeff()
138   Записывает в DcRes.array() значение (1-DcRes.array()).abs()
139   Записывает в EpsCol значение DcRes.maxCoeff()
140   Операция — its++
89 Условие продолжения — ( (EpsRow >m_tol || EpsCol > m_tol) && (its < m_maxits) )
142 Записывает в m_isInitialized значение true
```

<a id="sym-1805174"></a>

## Eigen::IterScaling::computeRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 149 · function

```
void Eigen::IterScaling::computeRef(MatrixType & mat)
```

AST · строки 149–153

```
151 Вызывает compute (mat)
152 Записывает в mat значение m_matrix
```

<a id="sym-1805175"></a>

## Eigen::IterScaling::LeftScaling

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 156 · function

```
VectorXd & Eigen::IterScaling::LeftScaling()
```

Границы Ctags · строки 156–159

```
158 Возвращает m_left
```

<a id="sym-1805176"></a>

## Eigen::IterScaling::RightScaling

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 163 · function

```
VectorXd & Eigen::IterScaling::RightScaling()
```

Границы Ctags · строки 163–166

```
165 Возвращает m_right
```

<a id="sym-1805177"></a>

## Eigen::IterScaling::setTolerance

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 170 · function

```
void Eigen::IterScaling::setTolerance(double tol)
```

Выполняет присваивание m_tol из tol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в m_tol значение tol
```

<a id="sym-1805178"></a>

## Eigen::IterScaling::init

Source/ThirdParty/Eigen/unsupported/Eigen/src/IterativeSolvers/Scaling.h, строка 177 · function

```
void Eigen::IterScaling::init()
```

AST · строки 177–182

```
179 Записывает в m_tol значение 1e-10
180 Записывает в m_maxits значение 5
181 Записывает в m_isInitialized значение false
```

<a id="sym-1805179"></a>

## Eigen::KroneckerProductBase::KroneckerProductBase

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 37 · function

```
Eigen::KroneckerProductBase::KroneckerProductBase(const Lhs & A,const Rhs & B)
```

AST · строки 37–39

```
38 Инициализирует — : m_A(A), m_B(B)
39 Пустое тело функции.
```

<a id="sym-1805180"></a>

## Eigen::KroneckerProductBase::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 41 · function

```
Index Eigen::KroneckerProductBase::rows() const
```

AST · строки 41–41

```
41 Возвращает m_A.rows() * m_B.rows()
```

<a id="sym-1805181"></a>

## Eigen::KroneckerProductBase::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 42 · function

```
Index Eigen::KroneckerProductBase::cols() const
```

AST · строки 42–42

```
42 Возвращает m_A.cols() * m_B.cols()
```

<a id="sym-1805182"></a>

## Eigen::KroneckerProductBase::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 48 · function

```
Scalar Eigen::KroneckerProductBase::coeff(Index row,Index col) const
```

AST · строки 48–52

```
50 Возвращает m_A.coeff(row / m_B.rows(), col / m_B.cols()) * m_B.coeff(row % m_B.rows(), col % m_B.cols())
```

<a id="sym-1805183"></a>

## Eigen::KroneckerProductBase::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 58 · function

```
Scalar Eigen::KroneckerProductBase::coeff(Index i) const
```

AST · строки 58–62

```
60 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
61 Возвращает m_A.coeff(i / m_A.size()) * m_B.coeff(i % m_A.size())
```

<a id="sym-1805184"></a>

## Eigen::KroneckerProduct::KroneckerProduct

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 91 · function

```
Eigen::KroneckerProduct::KroneckerProduct(const Lhs & A,const Rhs & B)
```

AST · строки 91–93

```
92 Инициализирует — : Base(A, B)
93 Пустое тело функции.
```

<a id="sym-1805185"></a>

## Eigen::KroneckerProduct::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 96 · prototype

```
void Eigen::KroneckerProduct::evalTo(Dest & dst) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805188)

Комментарий исходника

```
! \brief Evaluate the Kronecker tensor product.
```

<a id="sym-1805186"></a>

## Eigen::KroneckerProductSparse::KroneckerProductSparse

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 124 · function

```
Eigen::KroneckerProductSparse::KroneckerProductSparse(const Lhs & A,const Rhs & B)
```

AST · строки 124–126

```
125 Инициализирует — : Base(A, B)
126 Пустое тело функции.
```

<a id="sym-1805187"></a>

## Eigen::KroneckerProductSparse::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 129 · prototype

```
void Eigen::KroneckerProductSparse::evalTo(Dest & dst) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805189)

Комментарий исходника

```
! \brief Evaluate the Kronecker tensor product.
```

<a id="sym-1805188"></a>

## Eigen::KroneckerProduct::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 134 · function

```
void Eigen::KroneckerProduct::evalTo(Dest & dst) const
```

AST · строки 134–143

```
136 Объявляет — const int BlockRows = Rhs::RowsAtCompileTime, BlockCols = Rhs::ColsAtCompileTime;
138 Объявляет — const Index Br = m_B.rows(), Bc = m_B.cols();
140 Цикл — for (Index i=0; i < m_A.rows(); ++i)
141   Цикл — for (Index j=0; j < m_A.cols(); ++j)
142     Записывает в Block<Dest,BlockRows,BlockCols>(dst,i*Br,j*Bc,Br,Bc) значение m_A.coeff(i,j) * m_B
```

<a id="sym-1805189"></a>

## Eigen::KroneckerProductSparse::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 147 · function

```
void Eigen::KroneckerProductSparse::evalTo(Dest & dst) const
```

AST · строки 147–197

```
149 Объявляет — Index Br = m_B.rows(), Bc = m_B.cols();
150 Вызывает dst.resize(this->rows(), this->cols())
151 Вызывает dst.resizeNonZeros(0)
154 Операция — typedef typename internal::nested_eval<Lhs,Dynamic>::type Lhs1;
155 Операция — typedef typename internal::remove_all<Lhs1>::type Lhs1Cleaned;
156 Объявляет — const Lhs1 lhs1(m_A);
157 Операция — typedef typename internal::nested_eval<Rhs,Dynamic>::type Rhs1;
158 Операция — typedef typename internal::remove_all<Rhs1>::type Rhs1Cleaned;
159 Объявляет — const Rhs1 rhs1(m_B);
162 Операция — typedef Eigen::InnerIterator<Lhs1Cleaned> LhsInnerIterator;
163 Операция — typedef Eigen::InnerIterator<Rhs1Cleaned> RhsInnerIterator;
168 Объявляет — VectorXi nnzA = VectorXi::Zero(Dest::IsRowMajor ? m_A.rows() : m_A.cols());
169 Цикл — for (Index kA=0; kA < m_A.outerSize(); ++kA)
170   Цикл — for (LhsInnerIterator itA(lhs1,kA); itA; ++itA)
171     Операция — nnzA(Dest::IsRowMajor ? itA.row() : itA.col())++
173 Объявляет — VectorXi nnzB = VectorXi::Zero(Dest::IsRowMajor ? m_B.rows() : m_B.cols());
174 Цикл — for (Index kB=0; kB < m_B.outerSize(); ++kB)
175   Цикл — for (RhsInnerIterator itB(rhs1,kB); itB; ++itB)
176     Операция — nnzB(Dest::IsRowMajor ? itB.row() : itB.col())++
178 Объявляет — Matrix<int,Dynamic,Dynamic,ColMajor> nnzAB = nnzB * nnzA.transpose();
179 Вызывает dst.reserve(VectorXi::Map(nnzAB.data(), nnzAB.size()))
182 Цикл — for (Index kA=0; kA < m_A.outerSize(); ++kA)
184   Цикл — for (Index kB=0; kB < m_B.outerSize(); ++kB)
186     Цикл — for (LhsInnerIterator itA(lhs1,kA); itA; ++itA)
188       Цикл — for (RhsInnerIterator itB(rhs1,kB); itB; ++itB)
190         Объявляет — Index i = itA.row() * Br + itB.row(), j = itA.col() * Bc + itB.col();
192         Записывает в dst.insert(i,j) значение itA.value() * itB.value()
```

<a id="sym-1805190"></a>

## Eigen::kroneckerProduct

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 271 · function

```
KroneckerProduct<A,B> Eigen::kroneckerProduct(const MatrixBase<A> & a,const MatrixBase<B> & b)
```

AST · строки 271–274

```
273 Возвращает KroneckerProduct<A, B>(a.derived(), b.derived())
```

<a id="sym-1805191"></a>

## Eigen::kroneckerProduct

Source/ThirdParty/Eigen/unsupported/Eigen/src/KroneckerProduct/KroneckerTensorProduct.h, строка 298 · function

```
KroneckerProductSparse<A,B> Eigen::kroneckerProduct(const EigenBase<A> & a,const EigenBase<B> & b)
```

AST · строки 298–301

```
300 Возвращает KroneckerProductSparse<A,B>(a.derived(), b.derived())
```

<a id="sym-1805192"></a>

## Eigen::internal::covar

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LMcovar.h, строка 20 · function

```
void Eigen::internal::covar(Matrix<Scalar,Dynamic,Dynamic> & r,const VectorXi & ipvt,Scalar tol=std::sqrt (NumTraits<Scalar>::epsilon ()))
```

AST · строки 20–78

```
25 Объявляет — using std::abs;
27 Объявляет — Index i, j, k, l, ii, jj;
28 Объявляет — bool sing;
29 Объявляет — Scalar temp;
32 Объявляет — const Index n = r.cols();
33 Объявляет — const Scalar tolr = tol * abs(r(0,0));
34 Объявляет — Matrix< Scalar, Dynamic, 1 > wa(n);
35 Вызывает eigen_assert(ipvt.size()==n)
38 Записывает в l значение -1
39 Цикл — for (k = 0; k < n; ++k)
40   Если (abs(r(k,k)) > tolr)
41     Записывает в r(k,k) значение 1. / r(k,k)
42     Цикл — for (j = 0; j <= k-1; ++j)
43       Записывает в temp значение r(k,k) * r(j,k)
44       Записывает в r(j,k) значение 0.
45       Обновляет r.col(k).head(j+1) операцией -= с r.col(j).head(j+1) * temp
47     Записывает в l значение k
52 Цикл — for (k = 0; k <= l; ++k)
53   Цикл — for (j = 0; j <= k-1; ++j)
54     Обновляет r.col(j).head(j+1) операцией += с r.col(k).head(j+1) * r(j,k)
55   Обновляет r.col(k).head(k+1) операцией *= с r(k,k)
60 Цикл — for (j = 0; j < n; ++j)
61   Записывает в jj значение ipvt[j]
62   Записывает в sing значение j > l
63   Цикл — for (i = 0; i <= j; ++i)
64     Если (sing)
65       Записывает в r(i,j) значение 0.
66     Записывает в ii значение ipvt[i]
67     Если (ii > jj)
68       Записывает в r(ii,jj) значение r(i,j)
69     Если (ii < jj)
70       Записывает в r(jj,ii) значение r(i,j)
72   Записывает в wa[jj] значение r(j,j)
76 Записывает в r.topLeftCorner(n,n).template triangularView<StrictlyUpper>() значение r.topLeftCorner(n,n).transpose()
77 Записывает в r.diagonal() значение wa
```

<a id="sym-1805193"></a>

## Eigen::LevenbergMarquardt::minimizeOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LMonestep.h, строка 21 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOneStep(FVectorType & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LMONESTEP_H
```

AST · строки 21–197

```
23 Объявляет — using std::abs;
24 Объявляет — using std::sqrt;
25 Объявляет — RealScalar temp, temp1,temp2;
26 Объявляет — RealScalar ratio;
27 Объявляет — RealScalar pnorm, xnorm, fnorm1, actred, dirder, prered;
28 Вызывает eigen_assert(x.size()==n)
30 Записывает в temp значение 0.0
30 Записывает в xnorm значение 0.0
32 Объявляет — Index df_ret = m_functor.df(x, m_fjac);
33 Если (df_ret<0)
34   Возвращает LevenbergMarquardtSpace::UserAsked
35 Если (df_ret>0)
37   Обновляет m_nfev операцией += с df_ret
38 Иначе
38   Операция — m_njev++
41 Цикл — for (int j = 0; j < x.size(); ++j)
42   Записывает в m_wa2(j) значение m_fjac.col(j).blueNorm()
43 Объявляет — QRSolver qrfac(m_fjac);
44 Если (qrfac.info() != Success)
45   Записывает в m_info значение NumericalIssue
46   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
49 Записывает в m_rfactor значение qrfac.matrixR()
50 Записывает в m_permutation значение (qrfac.colsPermutation())
54 Если (m_iter == 1)
55   Если (!m_useExternalScaling)
56     Цикл — for (Index j = 0; j < n; ++j)
57       Записывает в m_diag[j] значение (m_wa2[j]==0.)? 1. : m_wa2[j]
61   Записывает в xnorm значение m_diag.cwiseProduct(x).stableNorm()
62   Записывает в m_delta значение m_factor * xnorm
63   Если (m_delta == 0.)
64     Записывает в m_delta значение m_factor
69 Записывает в m_wa4 значение m_fvec
70 Записывает в m_wa4 значение qrfac.matrixQ().adjoint() * m_fvec
71 Записывает в m_qtf значение m_wa4.head(n)
74 Записывает в m_gnorm значение 0.
75 Если (m_fnorm != 0.)
76   Цикл — for (Index j = 0; j < n; ++j)
77     Если (m_wa2[m_permutation.indices()[j]] != 0.)
78       Записывает в m_gnorm значение (std::max)(m_gnorm, abs( m_rfactor.col(j).head(j+1).dot(m_qtf.head(j+1)/m_fnorm) / m_wa2[m_permutation.indices()[j]]))
81 Если (m_gnorm <= m_gtol)
82   Записывает в m_info значение Success
83   Возвращает LevenbergMarquardtSpace::CosinusTooSmall
87 Если (!m_useExternalScaling)
88   Записывает в m_diag значение m_diag.cwiseMax(m_wa2)
90 Тело цикла — do
92   Вызывает internal::lmpar2(qrfac, m_diag, m_qtf, m_delta, m_par, m_wa1)
95   Записывает в m_wa1 значение -m_wa1
96   Записывает в m_wa2 значение x + m_wa1
97   Записывает в pnorm значение m_diag.cwiseProduct(m_wa1).stableNorm()
100   Если (m_iter == 1)
101     Записывает в m_delta значение (std::min)(m_delta,pnorm)
104   Если ( m_functor(m_wa2, m_wa4) < 0)
105     Возвращает LevenbergMarquardtSpace::UserAsked
106   Операция — ++m_nfev
107   Записывает в fnorm1 значение m_wa4.stableNorm()
110   Записывает в actred значение -1.
111   Если (Scalar(.1) * fnorm1 < m_fnorm)
112     Записывает в actred значение 1. - numext::abs2(fnorm1 / m_fnorm)
116   Записывает в m_wa3 значение m_rfactor.template triangularView<Upper>() * (m_permutation.inverse() *m_wa1)
117   Записывает в temp1 значение numext::abs2(m_wa3.stableNorm() / m_fnorm)
118   Записывает в temp2 значение numext::abs2(sqrt(m_par) * pnorm / m_fnorm)
119   Записывает в prered значение temp1 + temp2 / Scalar(.5)
120   Записывает в dirder значение -(temp1 + temp2)
124   Записывает в ratio значение 0.
125   Если (prered != 0.)
126     Записывает в ratio значение actred / prered
129   Если (ratio <= Scalar(.25))
130     Если (actred >= 0.)
131       Записывает в temp значение RealScalar(.5)
132     Если (actred < 0.)
133       Записывает в temp значение RealScalar(.5) * dirder / (dirder + RealScalar(.5) * actred)
134     Если (RealScalar(.1) * fnorm1 >= m_fnorm || temp < RealScalar(.1))
135       Записывает в temp значение Scalar(.1)
137     Записывает в m_delta значение temp * (std::min)(m_delta, pnorm / RealScalar(.1))
138     Обновляет m_par операцией /= с temp
139   Иначе
139     Если (!(m_par != 0. && ratio < RealScalar(.75)))
140       Записывает в m_delta значение pnorm / RealScalar(.5)
141       Записывает в m_par значение RealScalar(.5) * m_par
145   Если (ratio >= RealScalar(1e-4))
147     Записывает в x значение m_wa2
148     Записывает в m_wa2 значение m_diag.cwiseProduct(x)
149     Записывает в m_fvec значение m_wa4
150     Записывает в xnorm значение m_wa2.stableNorm()
151     Записывает в m_fnorm значение fnorm1
152     Операция — ++m_iter
156   Если (abs(actred) <= m_ftol && prered <= m_ftol && Scalar(.5) * ratio <= 1. && m_delta <= m_xtol * xnorm)
158     Записывает в m_info значение Success
159     Возвращает LevenbergMarquardtSpace::RelativeErrorAndReductionTooSmall
161   Если (abs(actred) <= m_ftol && prered <= m_ftol && Scalar(.5) * ratio <= 1.)
163     Записывает в m_info значение Success
164     Возвращает LevenbergMarquardtSpace::RelativeReductionTooSmall
166   Если (m_delta <= m_xtol * xnorm)
168     Записывает в m_info значение Success
169     Возвращает LevenbergMarquardtSpace::RelativeErrorTooSmall
173   Если (m_nfev >= m_maxfev)
175     Записывает в m_info значение NoConvergence
176     Возвращает LevenbergMarquardtSpace::TooManyFunctionEvaluation
178   Если (abs(actred) <= NumTraits<Scalar>::epsilon() && prered <= NumTraits<Scalar>::epsilon() && Scalar(.5) * ratio <= 1.)
180     Записывает в m_info значение Success
181     Возвращает LevenbergMarquardtSpace::FtolTooSmall
183   Если (m_delta <= NumTraits<Scalar>::epsilon() * xnorm)
185     Записывает в m_info значение Success
186     Возвращает LevenbergMarquardtSpace::XtolTooSmall
188   Если (m_gnorm <= NumTraits<Scalar>::epsilon())
190     Записывает в m_info значение Success
191     Возвращает LevenbergMarquardtSpace::GtolTooSmall
90 Условие продолжения — (ratio < Scalar(1e-4))
196 Возвращает LevenbergMarquardtSpace::Running
```

<a id="sym-1805194"></a>

## Eigen::internal::lmpar2

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LMpar.h, строка 20 · function

```
void Eigen::internal::lmpar2(const QRSolver & qr,const VectorType & diag,const VectorType & qtb,typename VectorType::Scalar m_delta,typename VectorType::Scalar & par,VectorType & x)
```

AST · строки 20–155

```
29 Объявляет — using std::sqrt;
30 Объявляет — using std::abs;
31 Операция — typedef typename QRSolver::MatrixType MatrixType;
32 Операция — typedef typename QRSolver::Scalar Scalar;
36 Объявляет — Index j;
37 Объявляет — Scalar fp;
38 Объявляет — Scalar parc, parl;
39 Объявляет — Index iter;
40 Объявляет — Scalar temp, paru;
41 Объявляет — Scalar gnorm;
42 Объявляет — Scalar dxnorm;
46 Объявляет — MatrixType s;
47 Записывает в s значение qr.matrixR()
50 Объявляет — const Scalar dwarf = (std::numeric_limits<Scalar>::min)();
51 Объявляет — const Index n = qr.matrixR().cols();
52 Вызывает eigen_assert(n==diag.size())
53 Вызывает eigen_assert(n==qtb.size())
55 Объявляет — VectorType wa1, wa2;
61 Объявляет — const Index rank = qr.rank();
62 Записывает в wa1 значение qtb
63 Вызывает wa1.tail(n-rank).setZero()
65 Записывает в wa1.head(rank) значение s.topLeftCorner(rank,rank).template triangularView<Upper>().solve(qtb.head(rank))
67 Записывает в x значение qr.colsPermutation()*wa1
72 Записывает в iter значение 0
73 Записывает в wa2 значение diag.cwiseProduct(x)
74 Записывает в dxnorm значение wa2.blueNorm()
75 Записывает в fp значение dxnorm - m_delta
76 Если (fp <= Scalar(0.1) * m_delta)
77   Записывает в par значение 0
78   Завершает вызов без значения
84 Записывает в parl значение 0.
85 Если (rank==n)
86   Записывает в wa1 значение qr.colsPermutation().inverse() * diag.cwiseProduct(wa2)/dxnorm
87   Вызывает s.topLeftCorner(n,n).transpose().template triangularView<Lower>().solveInPlace(wa1)
88   Записывает в temp значение wa1.blueNorm()
89   Записывает в parl значение fp / m_delta / temp / temp
93 Цикл — for (j = 0; j < n; ++j)
94   Записывает в wa1[j] значение s.col(j).head(j+1).dot(qtb.head(j+1)) / diag[qr.colsPermutation().indices()(j)]
96 Записывает в gnorm значение wa1.stableNorm()
97 Записывает в paru значение gnorm / m_delta
98 Если (paru == 0.)
99   Записывает в paru значение dwarf / (std::min)(m_delta,Scalar(0.1))
103 Записывает в par значение (std::max)(par,parl)
104 Записывает в par значение (std::min)(par,paru)
105 Если (par == 0.)
106   Записывает в par значение gnorm / dxnorm
109 Цикл с условием — while (true)
110   Операция — ++iter
113   Если (par == 0.)
114     Записывает в par значение (std::max)(dwarf,Scalar(.001) * paru)
115   Записывает в wa1 значение sqrt(par)* diag
117   Объявляет — VectorType sdiag(n);
118   Вызывает lmqrsolv(s, qr.colsPermutation(), wa1, qtb, x, sdiag)
120   Записывает в wa2 значение diag.cwiseProduct(x)
121   Записывает в dxnorm значение wa2.blueNorm()
122   Записывает в temp значение fp
123   Записывает в fp значение dxnorm - m_delta
128   Если (abs(fp) <= Scalar(0.1) * m_delta || (parl == 0. && fp <= temp && temp < 0.) || iter == 10)
129     Выходит из ближайшего цикла или switch — break;
132   Записывает в wa1 значение qr.colsPermutation().inverse() * diag.cwiseProduct(wa2/dxnorm)
134   Цикл — for (j = 0; j < n; ++j)
135     Обновляет wa1[j] операцией /= с sdiag[j]
136     Записывает в temp значение wa1[j]
137     Цикл — for (Index i = j+1; i < n; ++i)
138       Обновляет wa1[i] операцией -= с s.coeff(i,j) * temp
140   Записывает в temp значение wa1.blueNorm()
141   Записывает в parc значение fp / m_delta / temp / temp
144   Если (fp > 0.)
145     Записывает в parl значение (std::max)(parl,par)
146   Если (fp < 0.)
147     Записывает в paru значение (std::min)(paru,par)
150   Записывает в par значение (std::max)(parl,par+parc)
152 Если (iter == 0)
153   Записывает в par значение 0.
154 Завершает вызов без значения
```

<a id="sym-1805195"></a>

## Eigen::internal::lmqrsolv

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LMqrsolv.h, строка 23 · function

```
void Eigen::internal::lmqrsolv(Matrix<Scalar,Rows,Cols> & s,const PermutationMatrix<Dynamic,Dynamic,PermIndex> & iPerm,const Matrix<Scalar,Dynamic,1> & diag,const Matrix<Scalar,Dynamic,1> & qtb,Matrix<Scalar,Dynamic,1> & x,Matrix<Scalar,Dynamic,1> & sdiag)
```

AST · строки 23–99

```
32 Объявляет — Index i, j, k;
33 Объявляет — Scalar temp;
34 Объявляет — Index n = s.cols();
35 Объявляет — Matrix<Scalar,Dynamic,1> wa(n);
36 Объявляет — JacobiRotation<Scalar> givens;
44 Записывает в x значение s.diagonal()
45 Записывает в wa значение qtb
48 Записывает в s.topLeftCorner(n,n).template triangularView<StrictlyLower>() значение s.topLeftCorner(n,n).transpose()
50 Цикл — for (j = 0; j < n; ++j)
54   Объявляет — const PermIndex l = iPerm.indices()(j);
55   Если (diag[l] == 0.)
56     Выходит из ближайшего цикла или switch — break;
57   Вызывает sdiag.tail(n-j).setZero()
58   Записывает в sdiag[j] значение diag[l]
63   Объявляет — Scalar qtbpj = 0.;
64   Цикл — for (k = j; k < n; ++k)
67     Вызывает givens.makeGivens(-s(k,k), sdiag[k])
71     Записывает в s(k,k) значение givens.c() * s(k,k) + givens.s() * sdiag[k]
72     Записывает в temp значение givens.c() * wa[k] + givens.s() * qtbpj
73     Записывает в qtbpj значение -givens.s() * wa[k] + givens.c() * qtbpj
74     Записывает в wa[k] значение temp
77     Цикл — for (i = k+1; i<n; ++i)
78       Записывает в temp значение givens.c() * s(i,k) + givens.s() * sdiag[i]
79       Записывает в sdiag[i] значение -givens.s() * s(i,k) + givens.c() * sdiag[i]
80       Записывает в s(i,k) значение temp
87 Объявляет — Index nsing;
88 Цикл — for(nsing=0; nsing<n && sdiag[nsing]!=0; nsing++)
90 Вызывает wa.tail(n-nsing).setZero()
91 Вызывает s.topLeftCorner(nsing, nsing).transpose().template triangularView<Upper>().solveInPlace(wa.head(nsing))
94 Записывает в sdiag значение s.diagonal()
95 Записывает в s.diagonal() значение x
98 Записывает в x значение iPerm * wa
```

<a id="sym-1805196"></a>

## Eigen::internal::lmqrsolv

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LMqrsolv.h, строка 102 · function

```
void Eigen::internal::lmqrsolv(SparseMatrix<Scalar,_Options,Index> & s,const PermutationMatrix<Dynamic,Dynamic> & iPerm,const Matrix<Scalar,Dynamic,1> & diag,const Matrix<Scalar,Dynamic,1> & qtb,Matrix<Scalar,Dynamic,1> & x,Matrix<Scalar,Dynamic,1> & sdiag)
```

AST · строки 102–183

```
111 Операция — typedef SparseMatrix<Scalar,RowMajor,Index> FactorType;
112 Объявляет — Index i, j, k, l;
113 Объявляет — Scalar temp;
114 Объявляет — Index n = s.cols();
115 Объявляет — Matrix<Scalar,Dynamic,1> wa(n);
116 Объявляет — JacobiRotation<Scalar> givens;
123 Записывает в wa значение qtb
124 Объявляет — FactorType R(s);
126 Цикл — for (j = 0; j < n; ++j)
130   Записывает в l значение iPerm.indices()(j)
131   Если (diag(l) == Scalar(0))
132     Выходит из ближайшего цикла или switch — break;
133   Вызывает sdiag.tail(n-j).setZero()
134   Записывает в sdiag[j] значение diag[l]
139   Объявляет — Scalar qtbpj = 0;
141   Цикл — for (k = j; k < n; ++k)
143     Объявляет — typename FactorType::InnerIterator itk(R,k);
144     Цикл — for (; itk; ++itk)
145       Если (itk.index() < k)
145         Переходит к следующей итерации — continue;
146       Иначе
146         Выходит из ближайшего цикла или switch — break;
151     Вызывает givens.makeGivens(-itk.value(), sdiag(k))
155     Записывает в itk.valueRef() значение givens.c() * itk.value() + givens.s() * sdiag(k)
156     Записывает в temp значение givens.c() * wa(k) + givens.s() * qtbpj
157     Записывает в qtbpj значение -givens.s() * wa(k) + givens.c() * qtbpj
158     Записывает в wa(k) значение temp
161     Цикл — for (++itk; itk; ++itk)
163       Записывает в i значение itk.index()
164       Записывает в temp значение givens.c() * itk.value() + givens.s() * sdiag(i)
165       Записывает в sdiag(i) значение -givens.s() * itk.value() + givens.c() * sdiag(i)
166       Записывает в itk.valueRef() значение temp
173 Объявляет — Index nsing;
174 Цикл — for(nsing = 0; nsing<n && sdiag(nsing) !=0; nsing++)
176 Вызывает wa.tail(n-nsing).setZero()
178 Записывает в wa.head(nsing) значение R.topLeftCorner(nsing,nsing).template triangularView<Upper>().solve/*InPlace*/(wa.head(nsing))
180 Записывает в sdiag значение R.diagonal()
182 Записывает в x значение iPerm * wa
```

<a id="sym-1805197"></a>

## Eigen::DenseFunctor::DenseFunctor

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 55 · function

```
Eigen::DenseFunctor::DenseFunctor()
```

AST · строки 55–55

```
55 Инициализирует — : m_inputs(InputsAtCompileTime), m_values(ValuesAtCompileTime)
55 Пустое тело функции.
```

<a id="sym-1805198"></a>

## Eigen::DenseFunctor::DenseFunctor

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 56 · function

```
Eigen::DenseFunctor::DenseFunctor(int inputs,int values)
```

AST · строки 56–56

```
56 Инициализирует — : m_inputs(inputs), m_values(values)
56 Пустое тело функции.
```

<a id="sym-1805199"></a>

## Eigen::DenseFunctor::inputs

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 58 · function

```
int Eigen::DenseFunctor::inputs() const
```

AST · строки 58–58

```
58 Возвращает m_inputs
```

<a id="sym-1805200"></a>

## Eigen::DenseFunctor::values

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 59 · function

```
int Eigen::DenseFunctor::values() const
```

AST · строки 59–59

```
59 Возвращает m_values
```

<a id="sym-1805201"></a>

## Eigen::SparseFunctor::SparseFunctor

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 82 · function

```
Eigen::SparseFunctor::SparseFunctor(int inputs,int values)
```

AST · строки 82–82

```
82 Инициализирует — : m_inputs(inputs), m_values(values)
82 Пустое тело функции.
```

<a id="sym-1805202"></a>

## Eigen::SparseFunctor::inputs

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 84 · function

```
int Eigen::SparseFunctor::inputs() const
```

AST · строки 84–84

```
84 Возвращает m_inputs
```

<a id="sym-1805203"></a>

## Eigen::SparseFunctor::values

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 85 · function

```
int Eigen::SparseFunctor::values() const
```

AST · строки 85–85

```
85 Возвращает m_values
```

<a id="sym-1805204"></a>

## Eigen::internal::lmpar2

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 97 · prototype

```
void Eigen::internal::lmpar2(const QRSolver & qr,const VectorType & diag,const VectorType & qtb,typename VectorType::Scalar m_delta,typename VectorType::Scalar & par,VectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805194)

<a id="sym-1805205"></a>

## Eigen::LevenbergMarquardt::LevenbergMarquardt

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 122 · function

```
Eigen::LevenbergMarquardt::LevenbergMarquardt(FunctorType & functor)
```

AST · строки 122–128

```
123 Инициализирует — : m_functor(functor),m_nfev(0),m_njev(0),m_fnorm(0.0),m_gnorm(0), m_isInitialized(false),m_info(InvalidInput)
126 Вызывает resetParameters()
127 Записывает в m_useExternalScaling значение false
```

<a id="sym-1805206"></a>

## Eigen::LevenbergMarquardt::minimize

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 130 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimize(FVectorType & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805237) · [вариант 2](symbols-1806.md#sym-1805413)

Употребления имени в той же области · [строка 361](symbols-1806.md#sym-1805239) · [строка 152](symbols-1806.md#sym-1805412)

<a id="sym-1805207"></a>

## Eigen::LevenbergMarquardt::minimizeInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 131 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeInit(FVectorType & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805238) · [вариант 2](symbols-1806.md#sym-1805414)

<a id="sym-1805208"></a>

## Eigen::LevenbergMarquardt::minimizeOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 132 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOneStep(FVectorType & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805193) · [вариант 2](symbols-1806.md#sym-1805415)

<a id="sym-1805209"></a>

## Eigen::LevenbergMarquardt::lmder1

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 133 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmder1(FVectorType & x,const Scalar tol=std::sqrt (NumTraits<Scalar>::epsilon ()))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805239) · [вариант 2](symbols-1806.md#sym-1805412)

<a id="sym-1805210"></a>

## Eigen::LevenbergMarquardt::lmdif1

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 137 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmdif1(FunctorType & functor,FVectorType & x,Index * nfev,const Scalar tol=std::sqrt (NumTraits<Scalar>::epsilon ()))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805240) · [вариант 2](symbols-1806.md#sym-1805420)

<a id="sym-1805211"></a>

## Eigen::LevenbergMarquardt::resetParameters

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 145 · function

```
void Eigen::LevenbergMarquardt::resetParameters()
```

AST · строки 145–155

```
147 Объявляет — using std::sqrt;
149 Записывает в m_factor значение 100.
150 Записывает в m_maxfev значение 400
151 Записывает в m_ftol значение sqrt(NumTraits<RealScalar>::epsilon())
152 Записывает в m_xtol значение sqrt(NumTraits<RealScalar>::epsilon())
153 Записывает в m_gtol значение 0.
154 Записывает в m_epsfcn значение 0.
```

<a id="sym-1805212"></a>

## Eigen::LevenbergMarquardt::setXtol

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 158 · function

```
void Eigen::LevenbergMarquardt::setXtol(RealScalar xtol)
```

Выполняет присваивание m_xtol из xtol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в m_xtol значение xtol
```

<a id="sym-1805213"></a>

## Eigen::LevenbergMarquardt::setFtol

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 161 · function

```
void Eigen::LevenbergMarquardt::setFtol(RealScalar ftol)
```

Выполняет присваивание m_ftol из ftol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в m_ftol значение ftol
```

<a id="sym-1805214"></a>

## Eigen::LevenbergMarquardt::setGtol

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 164 · function

```
void Eigen::LevenbergMarquardt::setGtol(RealScalar gtol)
```

Выполняет присваивание m_gtol из gtol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в m_gtol значение gtol
```

<a id="sym-1805215"></a>

## Eigen::LevenbergMarquardt::setFactor

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 167 · function

```
void Eigen::LevenbergMarquardt::setFactor(RealScalar factor)
```

Выполняет присваивание m_factor из factor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в m_factor значение factor
```

<a id="sym-1805216"></a>

## Eigen::LevenbergMarquardt::setEpsilon

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 170 · function

```
void Eigen::LevenbergMarquardt::setEpsilon(RealScalar epsfcn)
```

Выполняет присваивание m_epsfcn из epsfcn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в m_epsfcn значение epsfcn
```

<a id="sym-1805217"></a>

## Eigen::LevenbergMarquardt::setMaxfev

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 173 · function

```
void Eigen::LevenbergMarquardt::setMaxfev(Index maxfev)
```

Выполняет присваивание m_maxfev из maxfev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в m_maxfev значение maxfev
```

<a id="sym-1805218"></a>

## Eigen::LevenbergMarquardt::setExternalScaling

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 176 · function

```
void Eigen::LevenbergMarquardt::setExternalScaling(bool value)
```

Выполняет присваивание m_useExternalScaling из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в m_useExternalScaling значение value
```

<a id="sym-1805219"></a>

## Eigen::LevenbergMarquardt::xtol

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 179 · function

```
RealScalar Eigen::LevenbergMarquardt::xtol() const
```

AST · строки 179–179

```
179 Возвращает m_xtol
```

<a id="sym-1805220"></a>

## Eigen::LevenbergMarquardt::ftol

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 182 · function

```
RealScalar Eigen::LevenbergMarquardt::ftol() const
```

AST · строки 182–182

```
182 Возвращает m_ftol
```

<a id="sym-1805221"></a>

## Eigen::LevenbergMarquardt::gtol

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 185 · function

```
RealScalar Eigen::LevenbergMarquardt::gtol() const
```

AST · строки 185–185

```
185 Возвращает m_gtol
```

<a id="sym-1805222"></a>

## Eigen::LevenbergMarquardt::factor

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 188 · function

```
RealScalar Eigen::LevenbergMarquardt::factor() const
```

AST · строки 188–188

```
188 Возвращает m_factor
```

<a id="sym-1805223"></a>

## Eigen::LevenbergMarquardt::epsilon

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 191 · function

```
RealScalar Eigen::LevenbergMarquardt::epsilon() const
```

AST · строки 191–191

```
191 Возвращает m_epsfcn
```

<a id="sym-1805224"></a>

## Eigen::LevenbergMarquardt::maxfev

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 194 · function

```
Index Eigen::LevenbergMarquardt::maxfev() const
```

AST · строки 194–194

```
194 Возвращает m_maxfev
```

<a id="sym-1805225"></a>

## Eigen::LevenbergMarquardt::diag

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 197 · function

```
FVectorType & Eigen::LevenbergMarquardt::diag()
```

Границы Ctags · строки 197–197

```
197 Возвращает m_diag
```

<a id="sym-1805226"></a>

## Eigen::LevenbergMarquardt::iterations

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 200 · function

```
Index Eigen::LevenbergMarquardt::iterations()
```

AST · строки 200–200

```
200 Возвращает m_iter
```

<a id="sym-1805227"></a>

## Eigen::LevenbergMarquardt::nfev

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 203 · function

```
Index Eigen::LevenbergMarquardt::nfev()
```

AST · строки 203–203

```
203 Возвращает m_nfev
```

<a id="sym-1805228"></a>

## Eigen::LevenbergMarquardt::njev

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 206 · function

```
Index Eigen::LevenbergMarquardt::njev()
```

AST · строки 206–206

```
206 Возвращает m_njev
```

<a id="sym-1805229"></a>

## Eigen::LevenbergMarquardt::fnorm

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 209 · function

```
RealScalar Eigen::LevenbergMarquardt::fnorm()
```

AST · строки 209–209

```
209 Возвращает m_fnorm
```

<a id="sym-1805230"></a>

## Eigen::LevenbergMarquardt::gnorm

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 212 · function

```
RealScalar Eigen::LevenbergMarquardt::gnorm()
```

AST · строки 212–212

```
212 Возвращает m_gnorm
```

<a id="sym-1805231"></a>

## Eigen::LevenbergMarquardt::lm_param

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 215 · function

```
RealScalar Eigen::LevenbergMarquardt::lm_param(void)
```

AST · строки 215–215

```
215 Возвращает m_par
```

<a id="sym-1805232"></a>

## Eigen::LevenbergMarquardt::fvec

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 219 · function

```
FVectorType & Eigen::LevenbergMarquardt::fvec()
```

Границы Ctags · строки 219–219

```
219 Возвращает m_fvec
```

<a id="sym-1805233"></a>

## Eigen::LevenbergMarquardt::jacobian

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 223 · function

```
JacobianType & Eigen::LevenbergMarquardt::jacobian()
```

Границы Ctags · строки 223–223

```
223 Возвращает m_fjac
```

<a id="sym-1805234"></a>

## Eigen::LevenbergMarquardt::matrixR

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 228 · function

```
JacobianType & Eigen::LevenbergMarquardt::matrixR()
```

Границы Ctags · строки 228–228

```
228 Возвращает m_rfactor
```

<a id="sym-1805235"></a>

## Eigen::LevenbergMarquardt::permutation

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 232 · function

```
PermutationType Eigen::LevenbergMarquardt::permutation()
```

AST · строки 232–232

```
232 Возвращает m_permutation
```

<a id="sym-1805236"></a>

## Eigen::LevenbergMarquardt::info

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 243 · function

```
ComputationInfo Eigen::LevenbergMarquardt::info() const
```

AST · строки 243–247

```
246 Возвращает m_info
```

<a id="sym-1805237"></a>

## Eigen::LevenbergMarquardt::minimize

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 277 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimize(FVectorType & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT_H
```

AST · строки 277–290

```
279 Объявляет — LevenbergMarquardtSpace::Status status = minimizeInit(x);
280 Если (status==LevenbergMarquardtSpace::ImproperInputParameters)
281   Записывает в m_isInitialized значение true
282   Возвращает status
284 Тело цикла — do
286   Записывает в status значение minimizeOneStep(x)
284 Условие продолжения — (status==LevenbergMarquardtSpace::Running)
288 Записывает в m_isInitialized значение true
289 Возвращает status
```

<a id="sym-1805238"></a>

## Eigen::LevenbergMarquardt::minimizeInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 294 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeInit(FVectorType & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT_H
```

AST · строки 294–340

```
296 Записывает в n значение x.size()
297 Записывает в m значение m_functor.values()
299 Вызывает m_wa1.resize(n)
299 Вызывает m_wa2.resize(n)
299 Вызывает m_wa3.resize(n)
300 Вызывает m_wa4.resize(m)
301 Вызывает m_fvec.resize(m)
303 Вызывает m_fjac.resize(m, n)
305 Если (!m_useExternalScaling)
306   Вызывает m_diag.resize(n)
307 Вызывает eigen_assert( (!m_useExternalScaling || m_diag.size()==n) && "When m_useExternalScaling is set, the caller must provide a valid 'm_diag'")
308 Вызывает m_qtf.resize(n)
311 Записывает в m_nfev значение 0
312 Записывает в m_njev значение 0
315 Если (n <= 0 || m < n || m_ftol < 0. || m_xtol < 0. || m_gtol < 0. || m_maxfev <= 0 || m_factor <= 0.)
316   Записывает в m_info значение InvalidInput
317   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
320 Если (m_useExternalScaling)
321   Цикл — for (Index j = 0; j < n; ++j)
322     Если (m_diag[j] <= 0.)
324       Записывает в m_info значение InvalidInput
325       Возвращает LevenbergMarquardtSpace::ImproperInputParameters
330 Записывает в m_nfev значение 1
331 Если ( m_functor(x, m_fvec) < 0)
332   Возвращает LevenbergMarquardtSpace::UserAsked
333 Записывает в m_fnorm значение m_fvec.stableNorm()
336 Записывает в m_par значение 0.
337 Записывает в m_iter значение 1
339 Возвращает LevenbergMarquardtSpace::NotStarted
```

<a id="sym-1805239"></a>

## Eigen::LevenbergMarquardt::lmder1

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 344 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmder1(FVectorType & x,const Scalar tol)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT_H
```

AST · строки 344–362

```
349 Записывает в n значение x.size()
350 Записывает в m значение m_functor.values()
353 Если (n <= 0 || m < n || tol < 0.)
354   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
356 Вызывает resetParameters()
357 Записывает в m_ftol значение tol
358 Записывает в m_xtol значение tol
359 Записывает в m_maxfev значение 100*(n+1)
361 Возвращает minimize(x)
```

<a id="sym-1805240"></a>

## Eigen::LevenbergMarquardt::lmdif1

Source/ThirdParty/Eigen/unsupported/Eigen/src/LevenbergMarquardt/LevenbergMarquardt.h, строка 367 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmdif1(FunctorType & functor,FVectorType & x,Index * nfev,const Scalar tol)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT_H
```

AST · строки 367–392

```
374 Объявляет — Index n = x.size();
375 Объявляет — Index m = functor.values();
378 Если (n <= 0 || m < n || tol < 0.)
379   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
381 Объявляет — NumericalDiff<FunctorType> numDiff(functor);
383 Объявляет — LevenbergMarquardt<NumericalDiff<FunctorType> > lm(numDiff);
384 Вызывает lm.setFtol(tol)
385 Вызывает lm.setXtol(tol)
386 Вызывает lm.setMaxfev(200*(n+1))
388 Объявляет — LevenbergMarquardtSpace::Status info = LevenbergMarquardtSpace::Status(lm.minimize(x));
389 Если (nfev)
390   Записывает в * nfev значение lm.nfev()
391 Возвращает info
```

<a id="sym-1805241"></a>

## Eigen::internal::MatrixExponentialScalingOp::MatrixExponentialScalingOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 30 · function

```
Eigen::internal::MatrixExponentialScalingOp::MatrixExponentialScalingOp(int squarings)
```

AST · строки 30–30

```
30 Инициализирует — : m_squarings(squarings)
30 Пустое тело функции.
```

<a id="sym-1805242"></a>

## Eigen::internal::MatrixExponentialScalingOp::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 37 · function

```
const RealScalar Eigen::internal::MatrixExponentialScalingOp::operator () (const RealScalar & x) const
```

AST · строки 37–41

```
39 Объявляет — using std::ldexp;
40 Возвращает ldexp(x, -m_squarings)
```

<a id="sym-1805243"></a>

## Eigen::internal::MatrixExponentialScalingOp::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 49 · function

```
const ComplexScalar Eigen::internal::MatrixExponentialScalingOp::operator () (const ComplexScalar & x) const
```

AST · строки 49–53

```
51 Объявляет — using std::ldexp;
52 Возвращает ComplexScalar(ldexp(x.real(), -m_squarings), ldexp(x.imag(), -m_squarings))
```

<a id="sym-1805244"></a>

## Eigen::internal::matrix_exp_pade3

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 65 · function

```
void Eigen::internal::matrix_exp_pade3(const MatA & A,MatU & U,MatV & V)
```

AST · строки 65–74

```
67 Операция — typedef typename MatA::PlainObject MatrixType;
68 Операция — typedef typename NumTraits<typename traits<MatA>::Scalar>::Real RealScalar;
69 Объявляет — const RealScalar b[] = {120.L, 60.L, 12.L, 1.L};
70 Объявляет — const MatrixType A2 = A * A;
71 Объявляет — const MatrixType tmp = b[3] * A2 + b[1] * MatrixType::Identity(A.rows(), A.cols());
72 Записывает в U.noalias() значение A * tmp
73 Записывает в V значение b[2] * A2 + b[0] * MatrixType::Identity(A.rows(), A.cols())
```

<a id="sym-1805245"></a>

## Eigen::internal::matrix_exp_pade5

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 82 · function

```
void Eigen::internal::matrix_exp_pade5(const MatA & A,MatU & U,MatV & V)
```

AST · строки 82–92

```
84 Операция — typedef typename MatA::PlainObject MatrixType;
85 Операция — typedef typename NumTraits<typename traits<MatrixType>::Scalar>::Real RealScalar;
86 Объявляет — const RealScalar b[] = {30240.L, 15120.L, 3360.L, 420.L, 30.L, 1.L};
87 Объявляет — const MatrixType A2 = A * A;
88 Объявляет — const MatrixType A4 = A2 * A2;
89 Объявляет — const MatrixType tmp = b[5] * A4 + b[3] * A2 + b[1] * MatrixType::Identity(A.rows(), A.cols());
90 Записывает в U.noalias() значение A * tmp
91 Записывает в V значение b[4] * A4 + b[2] * A2 + b[0] * MatrixType::Identity(A.rows(), A.cols())
```

<a id="sym-1805246"></a>

## Eigen::internal::matrix_exp_pade7

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 100 · function

```
void Eigen::internal::matrix_exp_pade7(const MatA & A,MatU & U,MatV & V)
```

AST · строки 100–113

```
102 Операция — typedef typename MatA::PlainObject MatrixType;
103 Операция — typedef typename NumTraits<typename traits<MatrixType>::Scalar>::Real RealScalar;
104 Объявляет — const RealScalar b[] = {17297280.L, 8648640.L, 1995840.L, 277200.L, 25200.L, 1512.L, 56.L, 1.L};
105 Объявляет — const MatrixType A2 = A * A;
106 Объявляет — const MatrixType A4 = A2 * A2;
107 Объявляет — const MatrixType A6 = A4 * A2;
108 Объявляет — const MatrixType tmp = b[7] * A6 + b[5] * A4 + b[3] * A2 + b[1] * MatrixType::Identity(A.rows(), A.cols());
110 Записывает в U.noalias() значение A * tmp
111 Записывает в V значение b[6] * A6 + b[4] * A4 + b[2] * A2 + b[0] * MatrixType::Identity(A.rows(), A.cols())
```

<a id="sym-1805247"></a>

## Eigen::internal::matrix_exp_pade9

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 121 · function

```
void Eigen::internal::matrix_exp_pade9(const MatA & A,MatU & U,MatV & V)
```

AST · строки 121–135

```
123 Операция — typedef typename MatA::PlainObject MatrixType;
124 Операция — typedef typename NumTraits<typename traits<MatrixType>::Scalar>::Real RealScalar;
125 Объявляет — const RealScalar b[] = {17643225600.L, 8821612800.L, 2075673600.L, 302702400.L, 30270240.L, 2162160.L, 110880.L, 3960.L, 90.L, 1.L};
127 Объявляет — const MatrixType A2 = A * A;
128 Объявляет — const MatrixType A4 = A2 * A2;
129 Объявляет — const MatrixType A6 = A4 * A2;
130 Объявляет — const MatrixType A8 = A6 * A2;
131 Объявляет — const MatrixType tmp = b[9] * A8 + b[7] * A6 + b[5] * A4 + b[3] * A2 + b[1] * MatrixType::Identity(A.rows(), A.cols());
133 Записывает в U.noalias() значение A * tmp
134 Записывает в V значение b[8] * A8 + b[6] * A6 + b[4] * A4 + b[2] * A2 + b[0] * MatrixType::Identity(A.rows(), A.cols())
```

<a id="sym-1805248"></a>

## Eigen::internal::matrix_exp_pade13

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 143 · function

```
void Eigen::internal::matrix_exp_pade13(const MatA & A,MatU & U,MatV & V)
```

AST · строки 143–160

```
145 Операция — typedef typename MatA::PlainObject MatrixType;
146 Операция — typedef typename NumTraits<typename traits<MatrixType>::Scalar>::Real RealScalar;
147 Объявляет — const RealScalar b[] = {64764752532480000.L, 32382376266240000.L, 7771770303897600.L, 1187353796428800.L, 129060195264000.L, 10559470521600.L, 670442572800.L, 33522128640.L, 1323241920.L, 40840800.L, 960960.L, 16380.L, 182.L, 1.L};
150 Объявляет — const MatrixType A2 = A * A;
151 Объявляет — const MatrixType A4 = A2 * A2;
152 Объявляет — const MatrixType A6 = A4 * A2;
153 Записывает в V значение b[13] * A6 + b[11] * A4 + b[9] * A2
154 Объявляет — MatrixType tmp = A6 * V;
155 Обновляет tmp операцией += с b[7] * A6 + b[5] * A4 + b[3] * A2 + b[1] * MatrixType::Identity(A.rows(), A.cols())
156 Записывает в U.noalias() значение A * tmp
157 Записывает в tmp значение b[12] * A6 + b[10] * A4 + b[8] * A2
158 Записывает в V.noalias() значение A6 * tmp
159 Обновляет V операцией += с b[6] * A6 + b[4] * A4 + b[2] * A2 + b[0] * MatrixType::Identity(A.rows(), A.cols())
```

<a id="sym-1805249"></a>

## Eigen::internal::matrix_exp_pade17

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 171 · function

```
void Eigen::internal::matrix_exp_pade17(const MatA & A,MatU & U,MatV & V)
```

AST · строки 171–194

```
173 Операция — typedef typename MatA::PlainObject MatrixType;
174 Операция — typedef typename NumTraits<typename traits<MatrixType>::Scalar>::Real RealScalar;
175 Объявляет — const RealScalar b[] = {830034394580628357120000.L, 415017197290314178560000.L, 100610229646136770560000.L, 15720348382208870400000.L, 1774878043152614400000.L, 153822763739893248000.L, 10608466464820224000.L, 595373117923584000.L, 27563570274240000.L, 1060137318240000.L, 33924394183680.L, 899510451840.L, 19554575040.L, 341863200.L, 4651200.L, 46512.L, 306.L, 1.L};
181 Объявляет — const MatrixType A2 = A * A;
182 Объявляет — const MatrixType A4 = A2 * A2;
183 Объявляет — const MatrixType A6 = A4 * A2;
184 Объявляет — const MatrixType A8 = A4 * A4;
185 Записывает в V значение b[17] * A8 + b[15] * A6 + b[13] * A4 + b[11] * A2
186 Объявляет — MatrixType tmp = A8 * V;
187 Обновляет tmp операцией += с b[9] * A8 + b[7] * A6 + b[5] * A4 + b[3] * A2 + b[1] * MatrixType::Identity(A.rows(), A.cols())
189 Записывает в U.noalias() значение A * tmp
190 Записывает в tmp значение b[16] * A8 + b[14] * A6 + b[12] * A4 + b[10] * A2
191 Записывает в V.noalias() значение tmp * A8
192 Обновляет V операцией += с b[8] * A8 + b[6] * A6 + b[4] * A4 + b[2] * A2 + b[0] * MatrixType::Identity(A.rows(), A.cols())
```

<a id="sym-1805250"></a>

## Eigen::internal::matrix_exp_computeUV::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 207 · prototype

```
void Eigen::internal::matrix_exp_computeUV::run(const MatrixType & arg,MatrixType & U,MatrixType & V,int & squarings)
```

Комментарий исходника

```
\brief Compute Pad&eacute; approximant to the exponential.

Computes \c U, \c V and \c squarings such that \f$ (V+U)(V-U)^{-1} \f$ is a Pad&eacute;
approximant of \f$ \exp(2^{-\mbox{squarings}}M) \f$ around \f$ M = 0 \f$, where \f$ M \f$
denotes the matrix \c arg. The degree of the Pad&eacute; approximant and the value of squarings
are chosen such that the approximation error is no more than the round-off error.
```

<a id="sym-1805251"></a>

## Eigen::internal::matrix_exp_computeUV::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 214 · function

```
void Eigen::internal::matrix_exp_computeUV::run(const ArgType & arg,MatrixType & U,MatrixType & V,int & squarings)
```

AST · строки 214–231

```
216 Объявляет — using std::frexp;
217 Объявляет — using std::pow;
218 Объявляет — const float l1norm = arg.cwiseAbs().colwise().sum().maxCoeff();
219 Записывает в squarings значение 0
220 Если (l1norm < 4.258730016922831e-001f)
221   Вызывает matrix_exp_pade3(arg, U, V)
222 Иначе
222   Если (l1norm < 1.880152677804762e+000f)
223     Вызывает matrix_exp_pade5(arg, U, V)
224   Иначе
225     Объявляет — const float maxnorm = 3.925724783138660f;
226     Вызывает frexp(l1norm / maxnorm, &squarings)
227     Если (squarings < 0)
227       Записывает в squarings значение 0
228     Объявляет — MatrixType A = arg.unaryExpr(MatrixExponentialScalingOp<float>(squarings));
229     Вызывает matrix_exp_pade7(A, U, V)
```

<a id="sym-1805252"></a>

## Eigen::internal::matrix_exp_computeUV::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 239 · function

```
void Eigen::internal::matrix_exp_computeUV::run(const ArgType & arg,MatrixType & U,MatrixType & V,int & squarings)
```

AST · строки 239–260

```
241 Объявляет — using std::frexp;
242 Объявляет — using std::pow;
243 Объявляет — const RealScalar l1norm = arg.cwiseAbs().colwise().sum().maxCoeff();
244 Записывает в squarings значение 0
245 Если (l1norm < 1.495585217958292e-002)
246   Вызывает matrix_exp_pade3(arg, U, V)
247 Иначе
247   Если (l1norm < 2.539398330063230e-001)
248     Вызывает matrix_exp_pade5(arg, U, V)
249   Иначе
249     Если (l1norm < 9.504178996162932e-001)
250       Вызывает matrix_exp_pade7(arg, U, V)
251     Иначе
251       Если (l1norm < 2.097847961257068e+000)
252         Вызывает matrix_exp_pade9(arg, U, V)
253       Иначе
254         Объявляет — const RealScalar maxnorm = 5.371920351148152;
255         Вызывает frexp(l1norm / maxnorm, &squarings)
256         Если (squarings < 0)
256           Записывает в squarings значение 0
257         Объявляет — MatrixType A = arg.unaryExpr(MatrixExponentialScalingOp<RealScalar>(squarings));
258         Вызывает matrix_exp_pade13(A, U, V)
```

<a id="sym-1805253"></a>

## Eigen::internal::matrix_exp_computeUV::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 267 · function

```
void Eigen::internal::matrix_exp_computeUV::run(const ArgType & arg,MatrixType & U,MatrixType & V,int & squarings)
```

AST · строки 267–344

```
269 Ветка препроцессора — #if LDBL_MANT_DIG == 53 // double precision
270   Вызывает matrix_exp_computeUV<MatrixType, double>::run(arg, U, V, squarings)
272   Ветка препроцессора — #else
274     Объявляет — using std::frexp;
275     Объявляет — using std::pow;
276     Объявляет — const long double l1norm = arg.cwiseAbs().colwise().sum().maxCoeff();
277     Записывает в squarings значение 0
279     Ветка препроцессора — #if LDBL_MANT_DIG <= 64 // extended precision
281       Если (l1norm < 4.1968497232266989671e-003L)
282         Вызывает matrix_exp_pade3(arg, U, V)
283       Иначе
283         Если (l1norm < 1.1848116734693823091e-001L)
284           Вызывает matrix_exp_pade5(arg, U, V)
285         Иначе
285           Если (l1norm < 5.5170388480686700274e-001L)
286             Вызывает matrix_exp_pade7(arg, U, V)
287           Иначе
287             Если (l1norm < 1.3759868875587845383e+000L)
288               Вызывает matrix_exp_pade9(arg, U, V)
289             Иначе
290               Объявляет — const long double maxnorm = 4.0246098906697353063L;
291               Вызывает frexp(l1norm / maxnorm, &squarings)
292               Если (squarings < 0)
292                 Записывает в squarings значение 0
293               Объявляет — MatrixType A = arg.unaryExpr(MatrixExponentialScalingOp<long double>(squarings));
294               Вызывает matrix_exp_pade13(A, U, V)
297       Ветка препроцессора — #elif LDBL_MANT_DIG <= 106 // double-double
299         Если (l1norm < 3.2787892205607026992947488108213e-005L)
300           Вызывает matrix_exp_pade3(arg, U, V)
301         Иначе
301           Если (l1norm < 6.4467025060072760084130906076332e-003L)
302             Вызывает matrix_exp_pade5(arg, U, V)
303           Иначе
303             Если (l1norm < 6.8988028496595374751374122881143e-002L)
304               Вызывает matrix_exp_pade7(arg, U, V)
305             Иначе
305               Если (l1norm < 2.7339737518502231741495857201670e-001L)
306                 Вызывает matrix_exp_pade9(arg, U, V)
307               Иначе
307                 Если (l1norm < 1.3203382096514474905666448850278e+000L)
308                   Вызывает matrix_exp_pade13(arg, U, V)
309                 Иначе
310                   Объявляет — const long double maxnorm = 3.2579440895405400856599663723517L;
311                   Вызывает frexp(l1norm / maxnorm, &squarings)
312                   Если (squarings < 0)
312                     Записывает в squarings значение 0
313                   Объявляет — MatrixType A = arg.unaryExpr(MatrixExponentialScalingOp<long double>(squarings));
314                   Вызывает matrix_exp_pade17(A, U, V)
317         Ветка препроцессора — #elif LDBL_MANT_DIG <= 113 // quadruple precision
319           Если (l1norm < 1.639394610288918690547467954466970e-005L)
320             Вызывает matrix_exp_pade3(arg, U, V)
321           Иначе
321             Если (l1norm < 4.253237712165275566025884344433009e-003L)
322               Вызывает matrix_exp_pade5(arg, U, V)
323             Иначе
323               Если (l1norm < 5.125804063165764409885122032933142e-002L)
324                 Вызывает matrix_exp_pade7(arg, U, V)
325               Иначе
325                 Если (l1norm < 2.170000765161155195453205651889853e-001L)
326                   Вызывает matrix_exp_pade9(arg, U, V)
327                 Иначе
327                   Если (l1norm < 1.125358383453143065081397882891878e+000L)
328                     Вызывает matrix_exp_pade13(arg, U, V)
329                   Иначе
330                     Объявляет — const long double maxnorm = 2.884233277829519311757165057717815L;
331                     Вызывает frexp(l1norm / maxnorm, &squarings)
332                     Если (squarings < 0)
332                       Записывает в squarings значение 0
333                     Объявляет — MatrixType A = arg.unaryExpr(MatrixExponentialScalingOp<long double>(squarings));
334                     Вызывает matrix_exp_pade17(A, U, V)
337           Ветка препроцессора — #else
340             Вызывает eigen_assert(false && "Bug in MatrixExponential")
```

<a id="sym-1805254"></a>

## Eigen::internal::matrix_exp_compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 355 · function

```
void Eigen::internal::matrix_exp_compute(const ArgType & arg,ResultType & result,true_type)
```

AST · строки 355–366

```
357 Операция — typedef typename ArgType::PlainObject MatrixType;
358 Объявляет — MatrixType U, V;
359 Объявляет — int squarings;
360 Вызывает matrix_exp_computeUV<MatrixType>::run(arg, U, V, squarings)
361 Объявляет — MatrixType numer = U + V;
362 Объявляет — MatrixType denom = -U + V;
363 Записывает в result значение denom.partialPivLu().solve(numer)
364 Цикл — for (int i=0; i<squarings; i++)
365   Обновляет result операцией *= с result
```

<a id="sym-1805255"></a>

## Eigen::internal::matrix_exp_compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 375 · function

```
void Eigen::internal::matrix_exp_compute(const ArgType & arg,ResultType & result,false_type)
```

AST · строки 375–382

```
377 Операция — typedef typename ArgType::PlainObject MatrixType;
378 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
379 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
380 Операция — typedef typename std::complex<RealScalar> ComplexScalar;
381 Записывает в result значение arg.matrixFunction(internal::stem_function_exp<ComplexScalar>)
```

<a id="sym-1805256"></a>

## Eigen::MatrixExponentialReturnValue::MatrixExponentialReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 404 · function

```
Eigen::MatrixExponentialReturnValue::MatrixExponentialReturnValue(const Derived & src)
```

AST · строки 404–404

```
404 Инициализирует — : m_src(src)
404 Пустое тело функции.
```

<a id="sym-1805257"></a>

## Eigen::MatrixExponentialReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 411 · function

```
void Eigen::MatrixExponentialReturnValue::evalTo(ResultType & result) const
```

AST · строки 411–415

```
413 Объявляет — const typename internal::nested_eval<Derived, 10>::type tmp(m_src);
414 Вызывает internal::matrix_exp_compute(tmp, result, internal::is_exp_known_type<typename Derived::RealScalar>())
```

<a id="sym-1805258"></a>

## Eigen::MatrixExponentialReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 417 · function

```
Index Eigen::MatrixExponentialReturnValue::rows() const
```

Возвращает результат m_src.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает m_src.rows()
```

<a id="sym-1805259"></a>

## Eigen::MatrixExponentialReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 418 · function

```
Index Eigen::MatrixExponentialReturnValue::cols() const
```

Возвращает результат m_src.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает m_src.cols()
```

<a id="sym-1805260"></a>

## Eigen::MatrixBase::exp

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixExponential.h, строка 433 · function

```
const MatrixExponentialReturnValue<Derived> Eigen::MatrixBase::exp() const
```

AST · строки 433–437

```
435 Вызывает eigen_assert(rows() == cols())
436 Возвращает MatrixExponentialReturnValue<Derived>(derived())
```

<a id="sym-1805261"></a>

## Eigen::internal::MatrixFunctionAtomic::MatrixFunctionAtomic

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 40 · function

```
Eigen::internal::MatrixFunctionAtomic::MatrixFunctionAtomic(StemFunction f)
```

AST · строки 40–40

```
40 Инициализирует — : m_f(f)
40 Пустое тело функции.
```

<a id="sym-1805262"></a>

## Eigen::internal::MatrixFunctionAtomic::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 46 · prototype

```
MatrixType Eigen::internal::MatrixFunctionAtomic::compute(const MatrixType & A)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805264)

Комментарий исходника

```
\brief Compute matrix function of atomic matrix
\param[in]  A  argument of matrix function, should be upper triangular and atomic
\returns  f(A), the matrix function evaluated at the given matrix
```

<a id="sym-1805263"></a>

## Eigen::internal::matrix_function_compute_mu

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 53 · function

```
NumTraits<typename MatrixType::Scalar>::Real Eigen::internal::matrix_function_compute_mu(const MatrixType & A)
```

AST · строки 53–61

```
55 Операция — typedef typename plain_col_type<MatrixType>::type VectorType;
56 Объявляет — Index rows = A.rows();
57 Объявляет — const MatrixType N = MatrixType::Identity(rows, rows) - A;
58 Объявляет — VectorType e = VectorType::Ones(rows);
59 Вызывает N.template triangularView<Upper>().solveInPlace(e)
60 Возвращает e.cwiseAbs().maxCoeff()
```

<a id="sym-1805264"></a>

## Eigen::internal::MatrixFunctionAtomic::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 64 · function

```
MatrixType Eigen::internal::MatrixFunctionAtomic::compute(const MatrixType & A)
```

AST · строки 64–100

```
67 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
68 Объявляет — Index rows = A.rows();
69 Объявляет — Scalar avgEival = A.trace() / Scalar(RealScalar(rows));
70 Объявляет — MatrixType Ashifted = A - avgEival * MatrixType::Identity(rows, rows);
71 Объявляет — RealScalar mu = matrix_function_compute_mu(Ashifted);
72 Объявляет — MatrixType F = m_f(avgEival, 0) * MatrixType::Identity(rows, rows);
73 Объявляет — MatrixType P = Ashifted;
74 Объявляет — MatrixType Fincr;
75 Цикл — for (Index s = 1; double(s) < 1.1 * double(rows) + 10.0; s++)
76   Записывает в Fincr значение m_f(avgEival, static_cast<int>(s)) * P
77   Обновляет F операцией += с Fincr
78   Записывает в P значение Scalar(RealScalar(1)/RealScalar(s + 1)) * P * Ashifted
81   Объявляет — const RealScalar F_norm = F.cwiseAbs().rowwise().sum().maxCoeff();
82   Объявляет — const RealScalar Fincr_norm = Fincr.cwiseAbs().rowwise().sum().maxCoeff();
83   Если (Fincr_norm < NumTraits<Scalar>::epsilon() * F_norm)
84     Объявляет — RealScalar delta = 0;
85     Объявляет — RealScalar rfactorial = 1;
86     Цикл — for (Index r = 0; r < rows; r++)
87       Объявляет — RealScalar mx = 0;
88       Цикл — for (Index i = 0; i < rows; i++)
89         Записывает в mx значение (std::max)(mx, std::abs(m_f(Ashifted(i, i) + avgEival, static_cast<int>(s+r))))
90       Если (r != 0)
91         Обновляет rfactorial операцией *= с RealScalar(r)
92       Записывает в delta значение (std::max)(delta, mx / rfactorial)
94     Объявляет — const RealScalar P_norm = P.cwiseAbs().rowwise().sum().maxCoeff();
95     Если (mu * delta * P_norm < NumTraits<Scalar>::epsilon() * F_norm)
96       Выходит из ближайшего цикла или switch — break;
99 Возвращает F
```

<a id="sym-1805265"></a>

## Eigen::internal::matrix_function_find_cluster

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 108 · function

```
ListOfClusters::iterator Eigen::internal::matrix_function_find_cluster(Index key,ListOfClusters & clusters)
```

AST · строки 108–117

```
110 Объявляет — typename std::list<Index>::iterator j;
111 Цикл — for (typename ListOfClusters::iterator i = clusters.begin(); i != clusters.end(); ++i)
112   Записывает в j значение std::find(i->begin(), i->end(), key)
113   Если (j != i->end())
114     Возвращает i
116 Возвращает clusters.end()
```

<a id="sym-1805266"></a>

## Eigen::internal::matrix_function_partition_eigenvalues

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 131 · function

```
void Eigen::internal::matrix_function_partition_eigenvalues(const EivalsType & eivals,std::list<Cluster> & clusters)
```

AST · строки 131–159

```
133 Операция — typedef typename EivalsType::RealScalar RealScalar;
134 Цикл — for (Index i=0; i<eivals.rows(); ++i)
136   Объявляет — typename std::list<Cluster>::iterator qi = matrix_function_find_cluster(i, clusters);
137   Если (qi == clusters.end())
138     Объявляет — Cluster l;
139     Вызывает l.push_back(i)
140     Вызывает clusters.push_back(l)
141     Записывает в qi значение clusters.end()
142     Операция — --qi
146   Цикл — for (Index j=i+1; j<eivals.rows(); ++j)
147     Если (abs(eivals(j) - eivals(i)) <= RealScalar(matrix_function_separation) && std::find(qi->begin(), qi->end(), j) == qi->end())
149       Объявляет — typename std::list<Cluster>::iterator qj = matrix_function_find_cluster(j, clusters);
150       Если (qj == clusters.end())
151         Вызывает qi->push_back(j)
152       Иначе
153         Вызывает qi->insert(qi->end(), qj->begin(), qj->end())
154         Вызывает clusters.erase(qj)
```

<a id="sym-1805267"></a>

## Eigen::internal::matrix_function_compute_cluster_size

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 163 · function

```
void Eigen::internal::matrix_function_compute_cluster_size(const ListOfClusters & clusters,Matrix<Index,Dynamic,1> & clusterSize)
```

AST · строки 163–172

```
165 Объявляет — const Index numClusters = static_cast<Index>(clusters.size());
166 Вызывает clusterSize.setZero(numClusters)
167 Объявляет — Index clusterIndex = 0;
168 Цикл — for (typename ListOfClusters::const_iterator cluster = clusters.begin(); cluster != clusters.end(); ++cluster)
169   Записывает в clusterSize[clusterIndex] значение cluster->size()
170   Операция — ++clusterIndex
```

<a id="sym-1805268"></a>

## Eigen::internal::matrix_function_compute_block_start

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 176 · function

```
void Eigen::internal::matrix_function_compute_block_start(const VectorType & clusterSize,VectorType & blockStart)
```

AST · строки 176–183

```
178 Вызывает blockStart.resize(clusterSize.rows())
179 Записывает в blockStart(0) значение 0
180 Цикл — for (Index i = 1; i < clusterSize.rows(); i++)
181   Записывает в blockStart(i) значение blockStart(i-1) + clusterSize(i-1)
```

<a id="sym-1805269"></a>

## Eigen::internal::matrix_function_compute_map

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 187 · function

```
void Eigen::internal::matrix_function_compute_map(const EivalsType & eivals,const ListOfClusters & clusters,VectorType & eivalToCluster)
```

AST · строки 187–199

```
189 Вызывает eivalToCluster.resize(eivals.rows())
190 Объявляет — Index clusterIndex = 0;
191 Цикл — for (typename ListOfClusters::const_iterator cluster = clusters.begin(); cluster != clusters.end(); ++cluster)
192   Цикл — for (Index i = 0; i < eivals.rows(); ++i)
193     Если (std::find(cluster->begin(), cluster->end(), i) != cluster->end())
194       Записывает в eivalToCluster[i] значение clusterIndex
197   Операция — ++clusterIndex
```

<a id="sym-1805270"></a>

## Eigen::internal::matrix_function_compute_permutation

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 203 · function

```
void Eigen::internal::matrix_function_compute_permutation(const DynVectorType & blockStart,const DynVectorType & eivalToCluster,VectorType & permutation)
```

AST · строки 203–212

```
205 Объявляет — DynVectorType indexNextEntry = blockStart;
206 Вызывает permutation.resize(eivalToCluster.rows())
207 Цикл — for (Index i = 0; i < eivalToCluster.rows(); i++)
208   Объявляет — Index cluster = eivalToCluster[i];
209   Записывает в permutation[i] значение indexNextEntry[cluster]
210   Операция — ++indexNextEntry[cluster]
```

<a id="sym-1805271"></a>

## Eigen::internal::matrix_function_permute_schur

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 216 · function

```
void Eigen::internal::matrix_function_permute_schur(VectorType & permutation,MatrixType & U,MatrixType & T)
```

AST · строки 216–233

```
218 Цикл — for (Index i = 0; i < permutation.rows() - 1; i++)
219   Объявляет — Index j;
220   Цикл — for (j = i; j < permutation.rows(); j++)
221     Если (permutation(j) == i)
221       Выходит из ближайшего цикла или switch — break;
223   Вызывает eigen_assert(permutation(j) == i)
224   Цикл — for (Index k = j-1; k >= i; k--)
225     Объявляет — JacobiRotation<typename MatrixType::Scalar> rotation;
226     Вызывает rotation.makeGivens(T(k, k+1), T(k+1, k+1) - T(k, k))
227     Вызывает T.applyOnTheLeft(k, k+1, rotation.adjoint())
228     Вызывает T.applyOnTheRight(k, k+1, rotation)
229     Вызывает U.applyOnTheRight(k, k+1, rotation)
230     Вызывает std::swap(permutation.coeffRef(k), permutation.coeffRef(k+1))
```

<a id="sym-1805272"></a>

## Eigen::internal::matrix_function_compute_block_atomic

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 242 · function

```
void Eigen::internal::matrix_function_compute_block_atomic(const MatrixType & T,AtomicType & atomic,const VectorType & blockStart,const VectorType & clusterSize,MatrixType & fT)
```

AST · строки 242–249

```
244 Вызывает fT.setZero(T.rows(), T.cols())
245 Цикл — for (Index i = 0; i < clusterSize.rows(); ++i)
246   Записывает в fT.block(blockStart(i), blockStart(i), clusterSize(i), clusterSize(i)) значение atomic.compute(T.block(blockStart(i), blockStart(i), clusterSize(i), clusterSize(i)))
```

<a id="sym-1805273"></a>

## Eigen::internal::matrix_function_solve_triangular_sylvester

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 274 · function

```
MatrixType Eigen::internal::matrix_function_solve_triangular_sylvester(const MatrixType & A,const MatrixType & B,const MatrixType & C)
```

AST · строки 274–314

```
276 Вызывает eigen_assert(A.rows() == A.cols())
277 Вызывает eigen_assert(A.isUpperTriangular())
278 Вызывает eigen_assert(B.rows() == B.cols())
279 Вызывает eigen_assert(B.isUpperTriangular())
280 Вызывает eigen_assert(C.rows() == A.rows())
281 Вызывает eigen_assert(C.cols() == B.rows())
283 Операция — typedef typename MatrixType::Scalar Scalar;
285 Объявляет — Index m = A.rows();
286 Объявляет — Index n = B.rows();
287 Объявляет — MatrixType X(m, n);
289 Цикл — for (Index i = m - 1; i >= 0; --i)
290   Цикл — for (Index j = 0; j < n; ++j)
293     Объявляет — Scalar AX;
294     Если (i == m - 1)
295       Записывает в AX значение 0
296     Иначе
297       Объявляет — Matrix<Scalar,1,1> AXmatrix = A.row(i).tail(m-1-i) * X.col(j).tail(m-1-i);
298       Записывает в AX значение AXmatrix(0,0)
302     Объявляет — Scalar XB;
303     Если (j == 0)
304       Записывает в XB значение 0
305     Иначе
306       Объявляет — Matrix<Scalar,1,1> XBmatrix = X.row(i).head(j) * B.col(j).head(j);
307       Записывает в XB значение XBmatrix(0,0)
310     Записывает в X(i,j) значение (C(i,j) - AX - XB) / (A(i,i) + B(j,j))
313 Возвращает X
```

<a id="sym-1805274"></a>

## Eigen::internal::matrix_function_compute_above_diagonal

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 323 · function

```
void Eigen::internal::matrix_function_compute_above_diagonal(const MatrixType & T,const VectorType & blockStart,const VectorType & clusterSize,MatrixType & fT)
```

AST · строки 323–349

```
325 Операция — typedef internal::traits<MatrixType> Traits;
326 Операция — typedef typename MatrixType::Scalar Scalar;
327 Объявляет — static const int Options = MatrixType::Options;
328 Операция — typedef Matrix<Scalar, Dynamic, Dynamic, Options, Traits::RowsAtCompileTime, Traits::ColsAtCompileTime> DynMatrixType;
330 Цикл — for (Index k = 1; k < clusterSize.rows(); k++)
331   Цикл — for (Index i = 0; i < clusterSize.rows() - k; i++)
333     Объявляет — DynMatrixType A = T.block(blockStart(i), blockStart(i), clusterSize(i), clusterSize(i));
334     Объявляет — DynMatrixType B = -T.block(blockStart(i+k), blockStart(i+k), clusterSize(i+k), clusterSize(i+k));
335     Объявляет — DynMatrixType C = fT.block(blockStart(i), blockStart(i), clusterSize(i), clusterSize(i)) * T.block(blockStart(i), blockStart(i+k), clusterSize(i), clusterSize(i+k));
337     Обновляет C операцией -= с T.block(blockStart(i), blockStart(i+k), clusterSize(i), clusterSize(i+k)) * fT.block(blockStart(i+k), blockStart(i+k), clusterSize(i+k), clusterSize(i+k))
339     Цикл — for (Index m = i + 1; m < i + k; m++)
340       Обновляет C операцией += с fT.block(blockStart(i), blockStart(m), clusterSize(i), clusterSize(m)) * T.block(blockStart(m), blockStart(i+k), clusterSize(m), clusterSize(i+k))
342       Обновляет C операцией -= с T.block(blockStart(i), blockStart(m), clusterSize(i), clusterSize(m)) * fT.block(blockStart(m), blockStart(i+k), clusterSize(m), clusterSize(i+k))
345     Записывает в fT.block(blockStart(i), blockStart(i+k), clusterSize(i), clusterSize(i+k)) значение matrix_function_solve_triangular_sylvester(A, B, C)
```

<a id="sym-1805275"></a>

## Eigen::internal::matrix_function_compute::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 380 · prototype

```
void Eigen::internal::matrix_function_compute::run(const MatrixType & A,AtomicType & atomic,ResultType & result)
```

Комментарий исходника

```
\brief Compute the matrix function.

\param[in]  A       argument of matrix function, should be a square matrix.
\param[in]  atomic  class for computing matrix function of atomic blocks.
\param[out] result  the function \p f applied to \p A, as
specified in the constructor.

See MatrixBase::matrixFunction() for details on how this computation
is implemented.
```

<a id="sym-1805276"></a>

## Eigen::internal::matrix_function_compute::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 393 · function

```
void Eigen::internal::matrix_function_compute::run(const MatA & A,AtomicType & atomic,ResultType & result)
```

AST · строки 393–407

```
395 Операция — typedef internal::traits<MatrixType> Traits;
396 Операция — typedef typename Traits::Scalar Scalar;
397 Объявляет — static const int Rows = Traits::RowsAtCompileTime, Cols = Traits::ColsAtCompileTime;
398 Объявляет — static const int MaxRows = Traits::MaxRowsAtCompileTime, MaxCols = Traits::MaxColsAtCompileTime;
400 Операция — typedef std::complex<Scalar> ComplexScalar;
401 Операция — typedef Matrix<ComplexScalar, Rows, Cols, 0, MaxRows, MaxCols> ComplexMatrix;
403 Объявляет — ComplexMatrix CA = A.template cast<ComplexScalar>();
404 Объявляет — ComplexMatrix Cresult;
405 Вызывает matrix_function_compute<ComplexMatrix>::run(CA, atomic, Cresult)
406 Записывает в result значение Cresult.real()
```

<a id="sym-1805277"></a>

## Eigen::internal::matrix_function_compute::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 417 · function

```
void Eigen::internal::matrix_function_compute::run(const MatA & A,AtomicType & atomic,ResultType & result)
```

AST · строки 417–455

```
419 Операция — typedef internal::traits<MatrixType> Traits;
422 Объявляет — const ComplexSchur<MatrixType> schurOfA(A);
423 Вызывает eigen_assert(schurOfA.info()==Success)
424 Объявляет — MatrixType T = schurOfA.matrixT();
425 Объявляет — MatrixType U = schurOfA.matrixU();
428 Объявляет — std::list<std::list<Index> > clusters;
429 Вызывает matrix_function_partition_eigenvalues(T.diagonal(), clusters)
432 Объявляет — Matrix<Index, Dynamic, 1> clusterSize;
433 Вызывает matrix_function_compute_cluster_size(clusters, clusterSize)
436 Объявляет — Matrix<Index, Dynamic, 1> blockStart;
437 Вызывает matrix_function_compute_block_start(clusterSize, blockStart)
440 Объявляет — Matrix<Index, Dynamic, 1> eivalToCluster;
441 Вызывает matrix_function_compute_map(T.diagonal(), clusters, eivalToCluster)
444 Объявляет — Matrix<Index, Traits::RowsAtCompileTime, 1> permutation;
445 Вызывает matrix_function_compute_permutation(blockStart, eivalToCluster, permutation)
448 Вызывает matrix_function_permute_schur(permutation, U, T)
451 Объявляет — MatrixType fT;
452 Вызывает matrix_function_compute_block_atomic(T, atomic, blockStart, clusterSize, fT)
453 Вызывает matrix_function_compute_above_diagonal(T, blockStart, clusterSize, fT)
454 Записывает в result значение U * (fT.template triangularView<Upper>() * U.adjoint())
```

<a id="sym-1805278"></a>

## Eigen::MatrixFunctionReturnValue::MatrixFunctionReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 487 · function

```
Eigen::MatrixFunctionReturnValue::MatrixFunctionReturnValue(const Derived & A,StemFunction f)
```

AST · строки 487–487

```
487 Инициализирует — : m_A(A), m_f(f)
487 Пустое тело функции.
```

<a id="sym-1805279"></a>

## Eigen::MatrixFunctionReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 494 · function

```
void Eigen::MatrixFunctionReturnValue::evalTo(ResultType & result) const
```

AST · строки 494–506

```
496 Операция — typedef typename internal::nested_eval<Derived, 10>::type NestedEvalType;
497 Операция — typedef typename internal::remove_all<NestedEvalType>::type NestedEvalTypeClean;
498 Операция — typedef internal::traits<NestedEvalTypeClean> Traits;
499 Операция — typedef std::complex<typename NumTraits<Scalar>::Real> ComplexScalar;
500 Операция — typedef Matrix<ComplexScalar, Dynamic, Dynamic, 0, Traits::RowsAtCompileTime, Traits::ColsAtCompileTime> DynMatrixType;
502 Операция — typedef internal::MatrixFunctionAtomic<DynMatrixType> AtomicType;
503 Объявляет — AtomicType atomic(m_f);
505 Вызывает internal::matrix_function_compute<typename NestedEvalTypeClean::PlainObject>::run(m_A, atomic, result)
```

<a id="sym-1805280"></a>

## Eigen::MatrixFunctionReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 508 · function

```
Index Eigen::MatrixFunctionReturnValue::rows() const
```

Возвращает результат m_A.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает m_A.rows()
```

<a id="sym-1805281"></a>

## Eigen::MatrixFunctionReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 509 · function

```
Index Eigen::MatrixFunctionReturnValue::cols() const
```

Возвращает результат m_A.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–509

```
509 Возвращает m_A.cols()
```

<a id="sym-1805282"></a>

## Eigen::MatrixBase::matrixFunction

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 529 · function

```
const MatrixFunctionReturnValue<Derived> Eigen::MatrixBase::matrixFunction(typename internal::stem_function<typename internal::traits<Derived>::Scalar>::type f) const
```

AST · строки 529–533

```
531 Вызывает eigen_assert(rows() == cols())
532 Возвращает MatrixFunctionReturnValue<Derived>(derived(), f)
```

<a id="sym-1805283"></a>

## Eigen::MatrixBase::sin

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 536 · function

```
const MatrixFunctionReturnValue<Derived> Eigen::MatrixBase::sin() const
```

AST · строки 536–541

```
538 Вызывает eigen_assert(rows() == cols())
539 Операция — typedef typename internal::stem_function<Scalar>::ComplexScalar ComplexScalar;
540 Возвращает MatrixFunctionReturnValue<Derived>(derived(), internal::stem_function_sin<ComplexScalar>)
```

<a id="sym-1805284"></a>

## Eigen::MatrixBase::cos

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 544 · function

```
const MatrixFunctionReturnValue<Derived> Eigen::MatrixBase::cos() const
```

AST · строки 544–549

```
546 Вызывает eigen_assert(rows() == cols())
547 Операция — typedef typename internal::stem_function<Scalar>::ComplexScalar ComplexScalar;
548 Возвращает MatrixFunctionReturnValue<Derived>(derived(), internal::stem_function_cos<ComplexScalar>)
```

<a id="sym-1805285"></a>

## Eigen::MatrixBase::sinh

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 552 · function

```
const MatrixFunctionReturnValue<Derived> Eigen::MatrixBase::sinh() const
```

AST · строки 552–557

```
554 Вызывает eigen_assert(rows() == cols())
555 Операция — typedef typename internal::stem_function<Scalar>::ComplexScalar ComplexScalar;
556 Возвращает MatrixFunctionReturnValue<Derived>(derived(), internal::stem_function_sinh<ComplexScalar>)
```

<a id="sym-1805286"></a>

## Eigen::MatrixBase::cosh

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixFunction.h, строка 560 · function

```
const MatrixFunctionReturnValue<Derived> Eigen::MatrixBase::cosh() const
```

AST · строки 560–565

```
562 Вызывает eigen_assert(rows() == cols())
563 Операция — typedef typename internal::stem_function<Scalar>::ComplexScalar ComplexScalar;
564 Возвращает MatrixFunctionReturnValue<Derived>(derived(), internal::stem_function_cosh<ComplexScalar>)
```

<a id="sym-1805287"></a>

## Eigen::internal::matrix_log_compute_2x2

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 37 · function

```
void Eigen::internal::matrix_log_compute_2x2(const MatrixType & A,MatrixType & result)
```

AST · строки 37–68

```
39 Операция — typedef typename MatrixType::Scalar Scalar;
40 Операция — typedef typename MatrixType::RealScalar RealScalar;
41 Объявляет — using std::abs;
42 Объявляет — using std::ceil;
43 Объявляет — using std::imag;
44 Объявляет — using std::log;
46 Объявляет — Scalar logA00 = log(A(0,0));
47 Объявляет — Scalar logA11 = log(A(1,1));
49 Записывает в result(0,0) значение logA00
50 Записывает в result(1,0) значение Scalar(0)
51 Записывает в result(1,1) значение logA11
53 Объявляет — Scalar y = A(1,1) - A(0,0);
54 Если (y==Scalar(0))
56   Записывает в result(0,1) значение A(0,1) / A(0,0)
58 Иначе
58   Если ((abs(A(0,0)) < RealScalar(0.5)*abs(A(1,1))) || (abs(A(0,0)) > 2*abs(A(1,1))))
60     Записывает в result(0,1) значение A(0,1) * (logA11 - logA00) / y
62   Иначе
65     Объявляет — RealScalar unwindingNumber = ceil((imag(logA11 - logA00) - RealScalar(EIGEN_PI)) / RealScalar(2*EIGEN_PI));
66     Записывает в result(0,1) значение A(0,1) * (numext::log1p(y/A(0,0)) + Scalar(0,RealScalar(2*EIGEN_PI)*unwindingNumber)) / y
```

<a id="sym-1805288"></a>

## Eigen::internal::matrix_log_get_pade_degree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 71 · function

```
int Eigen::internal::matrix_log_get_pade_degree(float normTminusI)
```

AST · строки 71–82

```
73 Объявляет — const float maxNormForPade[] = { 2.5111573934555054e-1 /* degree = 3 */ , 4.0535837411880493e-1, 5.3149729967117310e-1 };
75 Объявляет — const int minPadeDegree = matrix_log_min_pade_degree<float>::value;
76 Объявляет — const int maxPadeDegree = matrix_log_max_pade_degree<float>::value;
77 Объявляет — int degree = minPadeDegree;
78 Цикл — for (; degree <= maxPadeDegree; ++degree)
79   Если (normTminusI <= maxNormForPade[degree - minPadeDegree])
80     Выходит из ближайшего цикла или switch — break;
81 Возвращает degree
```

<a id="sym-1805289"></a>

## Eigen::internal::matrix_log_get_pade_degree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 85 · function

```
int Eigen::internal::matrix_log_get_pade_degree(double normTminusI)
```

AST · строки 85–96

```
87 Объявляет — const double maxNormForPade[] = { 1.6206284795015624e-2 /* degree = 3 */ , 5.3873532631381171e-2, 1.1352802267628681e-1, 1.8662860613541288e-1, 2.642960831111435e-1 };
89 Объявляет — const int minPadeDegree = matrix_log_min_pade_degree<double>::value;
90 Объявляет — const int maxPadeDegree = matrix_log_max_pade_degree<double>::value;
91 Объявляет — int degree = minPadeDegree;
92 Цикл — for (; degree <= maxPadeDegree; ++degree)
93   Если (normTminusI <= maxNormForPade[degree - minPadeDegree])
94     Выходит из ближайшего цикла или switch — break;
95 Возвращает degree
```

<a id="sym-1805290"></a>

## Eigen::internal::matrix_log_get_pade_degree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 99 · function

```
int Eigen::internal::matrix_log_get_pade_degree(long double normTminusI)
```

AST · строки 99–128

```
101 Ветка препроцессора — #if LDBL_MANT_DIG == 53 // double precision
102   Объявляет — const long double maxNormForPade[] = { 1.6206284795015624e-2L /* degree = 3 */ , 5.3873532631381171e-2L, 1.1352802267628681e-1L, 1.8662860613541288e-1L, 2.642960831111435e-1L };
104   Ветка препроцессора — #elif LDBL_MANT_DIG <= 64 // extended precision
105     Объявляет — const long double maxNormForPade[] = { 5.48256690357782863103e-3L /* degree = 3 */, 2.34559162387971167321e-2L, 5.84603923897347449857e-2L, 1.08486423756725170223e-1L, 1.68385767881294446649e-1L, 2.32777776523703892094e-1L };
108     Ветка препроцессора — #elif LDBL_MANT_DIG <= 106 // double-double
109       Объявляет — const long double maxNormForPade[] = { 8.58970550342939562202529664318890e-5L /* degree = 3 */, 9.34074328446359654039446552677759e-4L, 4.26117194647672175773064114582860e-3L, 1.21546224740281848743149666560464e-2L, 2.61100544998339436713088248557444e-2L, 4.66170074627052749243018566390567e-2L, 7.32585144444135027565872014932387e-2L, 1.05026503471351080481093652651105e-1L };
114       Ветка препроцессора — #else // quadruple precision
115         Объявляет — const long double maxNormForPade[] = { 4.7419931187193005048501568167858103e-5L /* degree = 3 */, 5.8853168473544560470387769480192666e-4L, 2.9216120366601315391789493628113520e-3L, 8.8415758124319434347116734705174308e-3L, 1.9850836029449446668518049562565291e-2L, 3.6688019729653446926585242192447447e-2L, 5.9290962294020186998954055264528393e-2L, 8.6998436081634343903250580992127677e-2L, 1.1880960220216759245467951592883642e-1L };
121 Объявляет — const int minPadeDegree = matrix_log_min_pade_degree<long double>::value;
122 Объявляет — const int maxPadeDegree = matrix_log_max_pade_degree<long double>::value;
123 Объявляет — int degree = minPadeDegree;
124 Цикл — for (; degree <= maxPadeDegree; ++degree)
125   Если (normTminusI <= maxNormForPade[degree - minPadeDegree])
126     Выходит из ближайшего цикла или switch — break;
127 Возвращает degree
```

<a id="sym-1805291"></a>

## Eigen::internal::matrix_log_compute_pade

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 132 · function

```
void Eigen::internal::matrix_log_compute_pade(MatrixType & result,const MatrixType & T,int degree)
```

AST · строки 132–220

```
134 Операция — typedef typename NumTraits<typename MatrixType::Scalar>::Real RealScalar;
135 Объявляет — const int minPadeDegree = 3;
136 Объявляет — const int maxPadeDegree = 11;
137 Вызывает assert(degree >= minPadeDegree && degree <= maxPadeDegree)
140 Объявляет — const RealScalar nodes[][maxPadeDegree] = { { 0.1127016653792583114820734600217600L, 0.5000000000000000000000000000000000L, // degree 3 0.8872983346207416885179265399782400L }, { 0.0694318442029737123880267555535953L, 0.3300094782075718675986671204483777L, // degree 4 0.6699905217924281324013328795516223L, 0.9305681557970262876119732444464048L }, { 0.0469100770306680036011865608503035L, 0.2307653449471584544818427896498956L, // degree 5 0.5000000000000000000000000000000000L, 0.7692346550528415455181572103501044L, 0.9530899229693319963988134391496965L }, { 0.0337652428984239860938492227530027L, 0.1693953067668677431693002024900473L, // degree 6 0.3806904069584015456847491391596440L, 0.6193095930415984543152508608403560L, 0.8306046932331322568306997975099527L, 0.9662347571015760139061507772469973L }, { 0.0254460438286207377369051579760744L, 0.1292344072003027800680676133596058L, // degree 7 0.2970774243113014165466967939615193L, 0.5000000000000000000000000000000000L, 0.7029225756886985834533032060384807L, 0.8707655927996972199319323866403942L, 0.9745539561713792622630948420239256L }, { 0.0198550717512318841582195657152635L, 0.1016667612931866302042230317620848L, // degree 8 0.2372337950418355070911304754053768L, 0.4082826787521750975302619288199080L, 0.5917173212478249024697380711800920L, 0.7627662049581644929088695245946232L, 0.8983332387068133697957769682379152L, 0.9801449282487681158417804342847365L }, { 0.0159198802461869550822118985481636L, 0.0819844463366821028502851059651326L, // degree 9 0.1933142836497048013456489803292629L, 0.3378732882980955354807309926783317L, 0.5000000000000000000000000000000000L, 0.6621267117019044645192690073216683L, 0.8066857163502951986543510196707371L, 0.9180155536633178971497148940348674L, 0.9840801197538130449177881014518364L }, { 0.0130467357414141399610179939577740L, 0.0674683166555077446339516557882535L, // degree 10 0.1602952158504877968828363174425632L, 0.2833023029353764046003670284171079L, 0.4255628305091843945575869994351400L, 0.5744371694908156054424130005648600L, 0.7166976970646235953996329715828921L, 0.8397047841495122031171636825574368L, 0.9325316833444922553660483442117465L, 0.9869532642585858600389820060422260L }, { 0.0108856709269715035980309994385713L, 0.0564687001159523504624211153480364L, // degree 11 0.1349239972129753379532918739844233L, 0.2404519353965940920371371652706952L, 0.3652284220238275138342340072995692L, 0.5000000000000000000000000000000000L, 0.6347715779761724861657659927004308L, 0.7595480646034059079628628347293048L, 0.8650760027870246620467081260155767L, 0.9435312998840476495375788846519636L, 0.9891143290730284964019690005614287L } };
176 Объявляет — const RealScalar weights[][maxPadeDegree] = { { 0.2777777777777777777777777777777778L, 0.4444444444444444444444444444444444L, // degree 3 0.2777777777777777777777777777777778L }, { 0.1739274225687269286865319746109997L, 0.3260725774312730713134680253890003L, // degree 4 0.3260725774312730713134680253890003L, 0.1739274225687269286865319746109997L }, { 0.1184634425280945437571320203599587L, 0.2393143352496832340206457574178191L, // degree 5 0.2844444444444444444444444444444444L, 0.2393143352496832340206457574178191L, 0.1184634425280945437571320203599587L }, { 0.0856622461895851725201480710863665L, 0.1803807865240693037849167569188581L, // degree 6 0.2339569672863455236949351719947755L, 0.2339569672863455236949351719947755L, 0.1803807865240693037849167569188581L, 0.0856622461895851725201480710863665L }, { 0.0647424830844348466353057163395410L, 0.1398526957446383339507338857118898L, // degree 7 0.1909150252525594724751848877444876L, 0.2089795918367346938775510204081633L, 0.1909150252525594724751848877444876L, 0.1398526957446383339507338857118898L, 0.0647424830844348466353057163395410L }, { 0.0506142681451881295762656771549811L, 0.1111905172266872352721779972131204L, // degree 8 0.1568533229389436436689811009933007L, 0.1813418916891809914825752246385978L, 0.1813418916891809914825752246385978L, 0.1568533229389436436689811009933007L, 0.1111905172266872352721779972131204L, 0.0506142681451881295762656771549811L }, { 0.0406371941807872059859460790552618L, 0.0903240803474287020292360156214564L, // degree 9 0.1303053482014677311593714347093164L, 0.1561735385200014200343152032922218L, 0.1651196775006298815822625346434870L, 0.1561735385200014200343152032922218L, 0.1303053482014677311593714347093164L, 0.0903240803474287020292360156214564L, 0.0406371941807872059859460790552618L }, { 0.0333356721543440687967844049466659L, 0.0747256745752902965728881698288487L, // degree 10 0.1095431812579910219977674671140816L, 0.1346333596549981775456134607847347L, 0.1477621123573764350869464973256692L, 0.1477621123573764350869464973256692L, 0.1346333596549981775456134607847347L, 0.1095431812579910219977674671140816L, 0.0747256745752902965728881698288487L, 0.0333356721543440687967844049466659L }, { 0.0278342835580868332413768602212743L, 0.0627901847324523123173471496119701L, // degree 11 0.0931451054638671257130488207158280L, 0.1165968822959952399592618524215876L, 0.1314022722551233310903444349452546L, 0.1364625433889503153572417641681711L, 0.1314022722551233310903444349452546L, 0.1165968822959952399592618524215876L, 0.0931451054638671257130488207158280L, 0.0627901847324523123173471496119701L, 0.0278342835580868332413768602212743L } };
212 Объявляет — MatrixType TminusI = T - MatrixType::Identity(T.rows(), T.rows());
213 Вызывает result.setZero(T.rows(), T.rows())
214 Цикл — for (int k = 0; k < degree; ++k)
215   Объявляет — RealScalar weight = weights[degree-minPadeDegree][k];
216   Объявляет — RealScalar node = nodes[degree-minPadeDegree][k];
217   Обновляет result операцией += с weight * (MatrixType::Identity(T.rows(), T.rows()) + node * TminusI) .template triangularView<Upper>().solve(TminusI)
```

<a id="sym-1805292"></a>

## Eigen::internal::matrix_log_compute_big

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 225 · function

```
void Eigen::internal::matrix_log_compute_big(const MatrixType & A,MatrixType & result)
```

AST · строки 225–260

```
227 Операция — typedef typename MatrixType::Scalar Scalar;
228 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
229 Объявляет — using std::pow;
231 Объявляет — int numberOfSquareRoots = 0;
232 Объявляет — int numberOfExtraSquareRoots = 0;
233 Объявляет — int degree;
234 Объявляет — MatrixType T = A, sqrtT;
236 Объявляет — const int maxPadeDegree = matrix_log_max_pade_degree<Scalar>::value;
237 Объявляет — const RealScalar maxNormForPade = RealScalar( maxPadeDegree<= 5? 5.3149729967117310e-1L: // single precision maxPadeDegree<= 7? 2.6429608311114350e-1L: // double precision maxPadeDegree<= 8? 2.32777776523703892094e-1L: // extended precision maxPadeDegree<=10? 1.05026503471351080481093652651105e-1L: // double-double 1.1880960220216759245467951592883642e-1L);
244 Цикл с условием — while (true)
245   Объявляет — RealScalar normTminusI = (T - MatrixType::Identity(T.rows(), T.rows())).cwiseAbs().colwise().sum().maxCoeff();
246   Если (normTminusI < maxNormForPade)
247     Записывает в degree значение matrix_log_get_pade_degree(normTminusI)
248     Объявляет — int degree2 = matrix_log_get_pade_degree(normTminusI / RealScalar(2));
249     Если ((degree - degree2 <= 1) || (numberOfExtraSquareRoots == 1))
250       Выходит из ближайшего цикла или switch — break;
251     Операция — ++numberOfExtraSquareRoots
253   Вызывает matrix_sqrt_triangular(T, sqrtT)
254   Записывает в T значение sqrtT.template triangularView<Upper>()
255   Операция — ++numberOfSquareRoots
258 Вызывает matrix_log_compute_pade(result, T, degree)
259 Обновляет result операцией *= с pow(RealScalar(2), RealScalar(numberOfSquareRoots))
```

<a id="sym-1805293"></a>

## Eigen::internal::MatrixLogarithmAtomic::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 278 · prototype

```
MatrixType Eigen::internal::MatrixLogarithmAtomic::compute(const MatrixType & A)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805294)

Комментарий исходника

```
\brief Compute matrix logarithm of atomic matrix
\param[in]  A  argument of matrix logarithm, should be upper triangular and atomic
\returns  The logarithm of \p A.
```

<a id="sym-1805294"></a>

## Eigen::internal::MatrixLogarithmAtomic::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 282 · function

```
MatrixType Eigen::internal::MatrixLogarithmAtomic::compute(const MatrixType & A)
```

AST · строки 282–293

```
284 Объявляет — using std::log;
285 Объявляет — MatrixType result(A.rows(), A.rows());
286 Если (A.rows() == 1)
287   Записывает в result(0,0) значение log(A(0,0))
288 Иначе
288   Если (A.rows() == 2)
289     Вызывает matrix_log_compute_2x2(A, result)
290   Иначе
291     Вызывает matrix_log_compute_big(A, result)
292 Возвращает result
```

<a id="sym-1805295"></a>

## Eigen::MatrixLogarithmReturnValue::MatrixLogarithmReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 325 · function

```
Eigen::MatrixLogarithmReturnValue::MatrixLogarithmReturnValue(const Derived & A)
```

AST · строки 325–325

```
325 Инициализирует — : m_A(A)
325 Пустое тело функции.
```

<a id="sym-1805296"></a>

## Eigen::MatrixLogarithmReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 332 · function

```
void Eigen::MatrixLogarithmReturnValue::evalTo(ResultType & result) const
```

AST · строки 332–343

```
334 Операция — typedef typename internal::nested_eval<Derived, 10>::type DerivedEvalType;
335 Операция — typedef typename internal::remove_all<DerivedEvalType>::type DerivedEvalTypeClean;
336 Операция — typedef internal::traits<DerivedEvalTypeClean> Traits;
337 Операция — typedef std::complex<typename NumTraits<Scalar>::Real> ComplexScalar;
338 Операция — typedef Matrix<ComplexScalar, Dynamic, Dynamic, 0, Traits::RowsAtCompileTime, Traits::ColsAtCompileTime> DynMatrixType;
339 Операция — typedef internal::MatrixLogarithmAtomic<DynMatrixType> AtomicType;
340 Объявляет — AtomicType atomic;
342 Вызывает internal::matrix_function_compute<typename DerivedEvalTypeClean::PlainObject>::run(m_A, atomic, result)
```

<a id="sym-1805297"></a>

## Eigen::MatrixLogarithmReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 345 · function

```
Index Eigen::MatrixLogarithmReturnValue::rows() const
```

Возвращает результат m_A.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает m_A.rows()
```

<a id="sym-1805298"></a>

## Eigen::MatrixLogarithmReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 346 · function

```
Index Eigen::MatrixLogarithmReturnValue::cols() const
```

Возвращает результат m_A.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает m_A.cols()
```

<a id="sym-1805299"></a>

## Eigen::MatrixBase::log

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixLogarithm.h, строка 365 · function

```
const MatrixLogarithmReturnValue<Derived> Eigen::MatrixBase::log() const
```

AST · строки 365–369

```
367 Вызывает eigen_assert(rows() == cols())
368 Возвращает MatrixLogarithmReturnValue<Derived>(derived())
```

<a id="sym-1805300"></a>

## Eigen::MatrixPowerParenthesesReturnValue::MatrixPowerParenthesesReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 50 · function

```
Eigen::MatrixPowerParenthesesReturnValue::MatrixPowerParenthesesReturnValue(MatrixPower<MatrixType> & pow,RealScalar p)
```

AST · строки 50–51

```
50 Инициализирует — : m_pow(pow), m_p(p)
51 Пустое тело функции.
```

<a id="sym-1805301"></a>

## Eigen::MatrixPowerParenthesesReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 59 · function

```
void Eigen::MatrixPowerParenthesesReturnValue::evalTo(ResultType & result) const
```

Передаёт управление m_pow.compute с аргументами result, m_p. Сам вызов записан как отдельная инструкция.

AST · строки 59–60

```
60 Вызывает m_pow.compute(result, m_p)
```

<a id="sym-1805302"></a>

## Eigen::MatrixPowerParenthesesReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 62 · function

```
Index Eigen::MatrixPowerParenthesesReturnValue::rows() const
```

Возвращает результат m_pow.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает m_pow.rows()
```

<a id="sym-1805303"></a>

## Eigen::MatrixPowerParenthesesReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 63 · function

```
Index Eigen::MatrixPowerParenthesesReturnValue::cols() const
```

Возвращает результат m_pow.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает m_pow.cols()
```

<a id="sym-1805304"></a>

## Eigen::MatrixPowerAtomic::computePade

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 101 · prototype

```
void Eigen::MatrixPowerAtomic::computePade(int degree,const MatrixType & IminusT,ResultType & res) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805316)

<a id="sym-1805305"></a>

## Eigen::MatrixPowerAtomic::compute2x2

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 102 · prototype

```
void Eigen::MatrixPowerAtomic::compute2x2(ResultType & res,RealScalar p) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805317)

<a id="sym-1805306"></a>

## Eigen::MatrixPowerAtomic::computeBig

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 103 · prototype

```
void Eigen::MatrixPowerAtomic::computeBig(ResultType & res) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805318)

<a id="sym-1805307"></a>

## Eigen::MatrixPowerAtomic::getPadeDegree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 104 · prototype

```
int Eigen::MatrixPowerAtomic::getPadeDegree(float normIminusT)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805319)

<a id="sym-1805308"></a>

## Eigen::MatrixPowerAtomic::getPadeDegree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 105 · prototype

```
int Eigen::MatrixPowerAtomic::getPadeDegree(double normIminusT)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805320)

<a id="sym-1805309"></a>

## Eigen::MatrixPowerAtomic::getPadeDegree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 106 · prototype

```
int Eigen::MatrixPowerAtomic::getPadeDegree(long double normIminusT)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805321)

<a id="sym-1805310"></a>

## Eigen::MatrixPowerAtomic::computeSuperDiag

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 107 · prototype

```
ComplexScalar Eigen::MatrixPowerAtomic::computeSuperDiag(const ComplexScalar &,const ComplexScalar &,RealScalar p)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805322)

<a id="sym-1805311"></a>

## Eigen::MatrixPowerAtomic::computeSuperDiag

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 108 · prototype

```
RealScalar Eigen::MatrixPowerAtomic::computeSuperDiag(RealScalar,RealScalar,RealScalar p)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805323)

<a id="sym-1805312"></a>

## Eigen::MatrixPowerAtomic::MatrixPowerAtomic

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 122 · prototype

```
Eigen::MatrixPowerAtomic::MatrixPowerAtomic(const MatrixType & T,RealScalar p)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805314)

Комментарий исходника

```
\brief Constructor.

\param[in] T  the base of the matrix power.
\param[in] p  the exponent of the matrix power, should be in
\f$ (-1, 1) \f$.

The class stores a reference to T, so it should not be changed
(or destroyed) before evaluation. Only the upper triangular
part of T is read.
```

<a id="sym-1805313"></a>

## Eigen::MatrixPowerAtomic::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 130 · prototype

```
void Eigen::MatrixPowerAtomic::compute(ResultType & res) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805315)

Комментарий исходника

```
\brief Compute the matrix power.

\param[out] res  \f$ A^p \f$ where A and p are specified in the
constructor.
```

<a id="sym-1805314"></a>

## Eigen::MatrixPowerAtomic::MatrixPowerAtomic

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 134 · function

```
Eigen::MatrixPowerAtomic::MatrixPowerAtomic(const MatrixType & T,RealScalar p)
```

AST · строки 134–139

```
134 Инициализирует — : m_A(T), m_p(p)
137 Вызывает eigen_assert(T.rows() == T.cols())
138 Вызывает eigen_assert(p > -1 && p < 1)
```

<a id="sym-1805315"></a>

## Eigen::MatrixPowerAtomic::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 142 · function

```
void Eigen::MatrixPowerAtomic::compute(ResultType & res) const
```

AST · строки 142–157

```
144 Объявляет — using std::pow;
145 Выбор ветви — switch (m_A.rows())
146   Ветка 0
147     Выходит из ближайшего цикла или switch — break;
148   Ветка 1
149     Записывает в res(0,0) значение pow(m_A(0,0), m_p)
150     Выходит из ближайшего цикла или switch — break;
151   Ветка 2
152     Вызывает compute2x2(res, m_p)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка default
155     Вызывает computeBig(res)
```

<a id="sym-1805316"></a>

## Eigen::MatrixPowerAtomic::computePade

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 160 · function

```
void Eigen::MatrixPowerAtomic::computePade(int degree,const MatrixType & IminusT,ResultType & res) const
```

AST · строки 160–170

```
162 Объявляет — int i = 2*degree;
163 Записывает в res значение (m_p-RealScalar(degree)) / RealScalar(2*i-2) * IminusT
165 Цикл — for (--i; i; --i)
166   Записывает в res значение (MatrixType::Identity(IminusT.rows(), IminusT.cols()) + res).template triangularView<Upper>() .solve((i==1 ? -m_p : i&1 ? (-m_p-RealScalar(i/2))/RealScalar(2*i) : (m_p-RealScalar(i/2))/RealScalar(2*i-2)) * IminusT).eval()
169 Обновляет res операцией += с MatrixType::Identity(IminusT.rows(), IminusT.cols())
```

<a id="sym-1805317"></a>

## Eigen::MatrixPowerAtomic::compute2x2

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 174 · function

```
void Eigen::MatrixPowerAtomic::compute2x2(ResultType & res,RealScalar p) const
```

AST · строки 174–190

```
176 Объявляет — using std::abs;
177 Объявляет — using std::pow;
178 Записывает в res.coeffRef(0,0) значение pow(m_A.coeff(0,0), p)
180 Цикл — for (Index i=1; i < m_A.cols(); ++i)
181   Записывает в res.coeffRef(i,i) значение pow(m_A.coeff(i,i), p)
182   Если (m_A.coeff(i-1,i-1) == m_A.coeff(i,i))
183     Записывает в res.coeffRef(i-1,i) значение p * pow(m_A.coeff(i,i), p-1)
184   Иначе
184     Если (2*abs(m_A.coeff(i-1,i-1)) < abs(m_A.coeff(i,i)) || 2*abs(m_A.coeff(i,i)) < abs(m_A.coeff(i-1,i-1)))
185       Записывает в res.coeffRef(i-1,i) значение (res.coeff(i,i)-res.coeff(i-1,i-1)) / (m_A.coeff(i,i)-m_A.coeff(i-1,i-1))
186     Иначе
187       Записывает в res.coeffRef(i-1,i) значение computeSuperDiag(m_A.coeff(i,i), m_A.coeff(i-1,i-1), p)
188   Обновляет res.coeffRef(i-1,i) операцией *= с m_A.coeff(i-1,i)
```

<a id="sym-1805318"></a>

## Eigen::MatrixPowerAtomic::computeBig

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 193 · function

```
void Eigen::MatrixPowerAtomic::computeBig(ResultType & res) const
```

AST · строки 193–232

```
195 Объявляет — using std::ldexp;
196 Объявляет — const int digits = std::numeric_limits<RealScalar>::digits;
197 Объявляет — const RealScalar maxNormForPade = RealScalar( digits <= 24? 4.3386528e-1L // single precision : digits <= 53? 2.789358995219730e-1L // double precision : digits <= 64? 2.4471944416607995472e-1L // extended precision : digits <= 106? 1.1016843812851143391275867258512e-1L // double-double : 9.134603732914548552537150753385375e-2L);
203 Объявляет — MatrixType IminusT, sqrtT, T = m_A.template triangularView<Upper>();
204 Объявляет — RealScalar normIminusT;
205 Объявляет — int degree, degree2, numberOfSquareRoots = 0;
206 Объявляет — bool hasExtraSquareRoot = false;
208 Цикл — for (Index i=0; i < m_A.cols(); ++i)
209   Вызывает eigen_assert(m_A(i,i) != RealScalar(0))
211 Цикл с условием — while (true)
212   Записывает в IminusT значение MatrixType::Identity(m_A.rows(), m_A.cols()) - T
213   Записывает в normIminusT значение IminusT.cwiseAbs().colwise().sum().maxCoeff()
214   Если (normIminusT < maxNormForPade)
215     Записывает в degree значение getPadeDegree(normIminusT)
216     Записывает в degree2 значение getPadeDegree(normIminusT/2)
217     Если (degree - degree2 <= 1 || hasExtraSquareRoot)
218       Выходит из ближайшего цикла или switch — break;
219     Записывает в hasExtraSquareRoot значение true
221   Вызывает matrix_sqrt_triangular(T, sqrtT)
222   Записывает в T значение sqrtT.template triangularView<Upper>()
223   Операция — ++numberOfSquareRoots
225 Вызывает computePade(degree, IminusT, res)
227 Цикл — for (; numberOfSquareRoots; --numberOfSquareRoots)
228   Вызывает compute2x2(res, ldexp(m_p, -numberOfSquareRoots))
229   Записывает в res значение res.template triangularView<Upper>() * res
231 Вызывает compute2x2(res, m_p)
```

<a id="sym-1805319"></a>

## Eigen::MatrixPowerAtomic::getPadeDegree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 235 · function

```
int Eigen::MatrixPowerAtomic::getPadeDegree(float normIminusT)
```

AST · строки 235–243

```
237 Объявляет — const float maxNormForPade[] = { 2.8064004e-1f /* degree = 3 */ , 4.3386528e-1f };
238 Объявляет — int degree = 3;
239 Цикл — for (; degree <= 4; ++degree)
240   Если (normIminusT <= maxNormForPade[degree - 3])
241     Выходит из ближайшего цикла или switch — break;
242 Возвращает degree
```

<a id="sym-1805320"></a>

## Eigen::MatrixPowerAtomic::getPadeDegree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 246 · function

```
int Eigen::MatrixPowerAtomic::getPadeDegree(double normIminusT)
```

AST · строки 246–255

```
248 Объявляет — const double maxNormForPade[] = { 1.884160592658218e-2 /* degree = 3 */ , 6.038881904059573e-2, 1.239917516308172e-1, 1.999045567181744e-1, 2.789358995219730e-1 };
250 Объявляет — int degree = 3;
251 Цикл — for (; degree <= 7; ++degree)
252   Если (normIminusT <= maxNormForPade[degree - 3])
253     Выходит из ближайшего цикла или switch — break;
254 Возвращает degree
```

<a id="sym-1805321"></a>

## Eigen::MatrixPowerAtomic::getPadeDegree

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 258 · function

```
int Eigen::MatrixPowerAtomic::getPadeDegree(long double normIminusT)
```

AST · строки 258–287

```
260 Ветка препроцессора — #if LDBL_MANT_DIG == 53
261   Объявляет — const int maxPadeDegree = 7;
262   Объявляет — const double maxNormForPade[] = { 1.884160592658218e-2L /* degree = 3 */ , 6.038881904059573e-2L, 1.239917516308172e-1L, 1.999045567181744e-1L, 2.789358995219730e-1L };
264   Ветка препроцессора — #elif LDBL_MANT_DIG <= 64
265     Объявляет — const int maxPadeDegree = 8;
266     Объявляет — const long double maxNormForPade[] = { 6.3854693117491799460e-3L /* degree = 3 */ , 2.6394893435456973676e-2L, 6.4216043030404063729e-2L, 1.1701165502926694307e-1L, 1.7904284231268670284e-1L, 2.4471944416607995472e-1L };
268     Ветка препроцессора — #elif LDBL_MANT_DIG <= 106
269       Объявляет — const int maxPadeDegree = 10;
270       Объявляет — const double maxNormForPade[] = { 1.0007161601787493236741409687186e-4L /* degree = 3 */ , 1.0007161601787493236741409687186e-3L, 4.7069769360887572939882574746264e-3L, 1.3220386624169159689406653101695e-2L, 2.8063482381631737920612944054906e-2L, 4.9625993951953473052385361085058e-2L, 7.7367040706027886224557538328171e-2L, 1.1016843812851143391275867258512e-1L };
274       Ветка препроцессора — #else
275         Объявляет — const int maxPadeDegree = 10;
276         Объявляет — const double maxNormForPade[] = { 5.524506147036624377378713555116378e-5L /* degree = 3 */ , 6.640600568157479679823602193345995e-4L, 3.227716520106894279249709728084626e-3L, 9.619593944683432960546978734646284e-3L, 2.134595382433742403911124458161147e-2L, 3.908166513900489428442993794761185e-2L, 6.266780814639442865832535460550138e-2L, 9.134603732914548552537150753385375e-2L };
282 Объявляет — int degree = 3;
283 Цикл — for (; degree <= maxPadeDegree; ++degree)
284   Если (normIminusT <= maxNormForPade[degree - 3])
285     Выходит из ближайшего цикла или switch — break;
286 Возвращает degree
```

<a id="sym-1805322"></a>

## Eigen::MatrixPowerAtomic::computeSuperDiag

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 291 · function

```
MatrixPowerAtomic<MatrixType>::ComplexScalar Eigen::MatrixPowerAtomic::computeSuperDiag(const ComplexScalar & curr,const ComplexScalar & prev,RealScalar p)
```

AST · строки 291–303

```
293 Объявляет — using std::ceil;
294 Объявляет — using std::exp;
295 Объявляет — using std::log;
296 Объявляет — using std::sinh;
298 Объявляет — ComplexScalar logCurr = log(curr);
299 Объявляет — ComplexScalar logPrev = log(prev);
300 Объявляет — RealScalar unwindingNumber = ceil((numext::imag(logCurr - logPrev) - RealScalar(EIGEN_PI)) / RealScalar(2*EIGEN_PI));
301 Объявляет — ComplexScalar w = numext::log1p((curr-prev)/prev)/RealScalar(2) + ComplexScalar(0, RealScalar(EIGEN_PI)*unwindingNumber);
302 Возвращает RealScalar(2) * exp(RealScalar(0.5) * p * (logCurr + logPrev)) * sinh(p * w) / (curr - prev)
```

<a id="sym-1805323"></a>

## Eigen::MatrixPowerAtomic::computeSuperDiag

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 307 · function

```
MatrixPowerAtomic<MatrixType>::RealScalar Eigen::MatrixPowerAtomic::computeSuperDiag(RealScalar curr,RealScalar prev,RealScalar p)
```

AST · строки 307–315

```
309 Объявляет — using std::exp;
310 Объявляет — using std::log;
311 Объявляет — using std::sinh;
313 Объявляет — RealScalar w = numext::log1p((curr-prev)/prev)/RealScalar(2);
314 Возвращает 2 * exp(p * (log(curr) + log(prev)) / 2) * sinh(p * w) / (curr - prev)
```

<a id="sym-1805324"></a>

## Eigen::MatrixPower::MatrixPower

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 352 · function

```
Eigen::MatrixPower::MatrixPower(const MatrixType & A)
```

AST · строки 352–357

```
352 Инициализирует — : m_A(A), m_conditionNumber(0), m_rank(A.cols()), m_nulls(0)
357 Вызывает eigen_assert(A.rows() == A.cols())
```

<a id="sym-1805325"></a>

## Eigen::MatrixPower::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 366 · function

```
const MatrixPowerParenthesesReturnValue<MatrixType> Eigen::MatrixPower::operator ()(RealScalar p)
```

AST · строки 366–367

```
367 Возвращает MatrixPowerParenthesesReturnValue<MatrixType>(*this, p)
```

<a id="sym-1805326"></a>

## Eigen::MatrixPower::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 377 · prototype

```
void Eigen::MatrixPower::compute(ResultType & res,RealScalar p)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805335)

Комментарий исходника

```
\brief Compute the matrix power.

\param[in]  p    exponent, a real scalar.
\param[out] res  \f$ A^p \f$ where A is specified in the
constructor.
```

<a id="sym-1805327"></a>

## Eigen::MatrixPower::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 379 · function

```
Index Eigen::MatrixPower::rows() const
```

Возвращает результат m_A.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает m_A.rows()
```

<a id="sym-1805328"></a>

## Eigen::MatrixPower::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 380 · function

```
Index Eigen::MatrixPower::cols() const
```

Возвращает результат m_A.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает m_A.cols()
```

<a id="sym-1805329"></a>

## Eigen::MatrixPower::split

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 422 · prototype

```
void Eigen::MatrixPower::split(RealScalar & p,RealScalar & intpart)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805336)

Комментарий исходника

```
\brief Split p into integral part and fractional part.

\param[in]  p        The exponent.
\param[out] p        The fractional part ranging in \f$ (-1, 1) \f$.
\param[out] intpart  The integral part.

Only if the fractional part is nonzero, it calls initialize().
```

<a id="sym-1805330"></a>

## Eigen::MatrixPower::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 425 · prototype

```
void Eigen::MatrixPower::initialize()
```

[Разбор связанной реализации](symbols-1806.md#sym-1805337)

Комментарий исходника

```
\brief Perform Schur decomposition for fractional power.
```

<a id="sym-1805331"></a>

## Eigen::MatrixPower::computeIntPower

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 428 · prototype

```
void Eigen::MatrixPower::computeIntPower(ResultType & res,RealScalar p)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805338)

<a id="sym-1805332"></a>

## Eigen::MatrixPower::computeFracPower

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 431 · prototype

```
void Eigen::MatrixPower::computeFracPower(ResultType & res,RealScalar p)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805339)

<a id="sym-1805333"></a>

## Eigen::MatrixPower::revertSchur

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 434 · prototype

```
void Eigen::MatrixPower::revertSchur(Matrix<ComplexScalar,Rows,Cols,Options,MaxRows,MaxCols> & res,const ComplexMatrix & T,const ComplexMatrix & U)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805340)

<a id="sym-1805334"></a>

## Eigen::MatrixPower::revertSchur

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 440 · prototype

```
void Eigen::MatrixPower::revertSchur(Matrix<RealScalar,Rows,Cols,Options,MaxRows,MaxCols> & res,const ComplexMatrix & T,const ComplexMatrix & U)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805341)

<a id="sym-1805335"></a>

## Eigen::MatrixPower::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 448 · function

```
void Eigen::MatrixPower::compute(ResultType & res,RealScalar p)
```

AST · строки 448–465

```
450 Объявляет — using std::pow;
451 Выбор ветви — switch (cols())
452   Ветка 0
453     Выходит из ближайшего цикла или switch — break;
454   Ветка 1
455     Записывает в res(0,0) значение pow(m_A.coeff(0,0), p)
456     Выходит из ближайшего цикла или switch — break;
457   Ветка default
458     Объявляет — RealScalar intpart;
459     Вызывает split(p, intpart)
461     Записывает в res значение MatrixType::Identity(rows(), cols())
462     Вызывает computeIntPower(res, intpart)
463     Если (p)
463       Вызывает computeFracPower(res, p)
```

<a id="sym-1805336"></a>

## Eigen::MatrixPower::split

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 468 · function

```
void Eigen::MatrixPower::split(RealScalar & p,RealScalar & intpart)
```

AST · строки 468–486

```
470 Объявляет — using std::floor;
471 Объявляет — using std::pow;
473 Записывает в intpart значение floor(p)
474 Обновляет p операцией -= с intpart
478 Если (!m_conditionNumber && p)
479   Вызывает initialize()
482 Если (p > RealScalar(0.5) && p > (1-p) * pow(m_conditionNumber, p))
483   Операция — --p
484   Операция — ++intpart
```

<a id="sym-1805337"></a>

## Eigen::MatrixPower::initialize

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 489 · function

```
void Eigen::MatrixPower::initialize()
```

AST · строки 489–524

```
491 Объявляет — const ComplexSchur<MatrixType> schurOfA(m_A);
492 Объявляет — JacobiRotation<ComplexScalar> rot;
493 Объявляет — ComplexScalar eigenvalue;
495 Вызывает m_fT.resizeLike(m_A)
496 Записывает в m_T значение schurOfA.matrixT()
497 Записывает в m_U значение schurOfA.matrixU()
498 Записывает в m_conditionNumber значение m_T.diagonal().array().abs().maxCoeff() / m_T.diagonal().array().abs().minCoeff()
501 Цикл — for (Index i = cols()-1; i>=0; --i)
502   Если (m_rank <= 2)
503     Завершает вызов без значения
504   Если (m_T.coeff(i,i) == RealScalar(0))
505     Цикл — for (Index j=i+1; j < m_rank; ++j)
506       Записывает в eigenvalue значение m_T.coeff(j,j)
507       Вызывает rot.makeGivens(m_T.coeff(j-1,j), eigenvalue)
508       Вызывает m_T.applyOnTheRight(j-1, j, rot)
509       Вызывает m_T.applyOnTheLeft(j-1, j, rot.adjoint())
510       Записывает в m_T.coeffRef(j-1,j-1) значение eigenvalue
511       Записывает в m_T.coeffRef(j,j) значение RealScalar(0)
512       Вызывает m_U.applyOnTheRight(j-1, j, rot)
514     Операция — --m_rank
518 Записывает в m_nulls значение rows() - m_rank
519 Если (m_nulls)
520   Вызывает eigen_assert(m_T.bottomRightCorner(m_nulls, m_nulls).isZero() && "Base of matrix power should be invertible or with a semisimple zero eigenvalue.")
522   Вызывает m_fT.bottomRows(m_nulls).fill(RealScalar(0))
```

<a id="sym-1805338"></a>

## Eigen::MatrixPower::computeIntPower

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 528 · function

```
void Eigen::MatrixPower::computeIntPower(ResultType & res,RealScalar p)
```

AST · строки 528–547

```
530 Объявляет — using std::abs;
531 Объявляет — using std::fmod;
532 Объявляет — RealScalar pp = abs(p);
534 Если (p<0)
535   Записывает в m_tmp значение m_A.inverse()
536 Иначе
537   Записывает в m_tmp значение m_A
539 Цикл с условием — while (true)
540   Если (fmod(pp, 2) >= 1)
541     Записывает в res значение m_tmp * res
542   Обновляет pp операцией /= с 2
543   Если (pp < 1)
544     Выходит из ближайшего цикла или switch — break;
545   Обновляет m_tmp операцией *= с m_tmp
```

<a id="sym-1805339"></a>

## Eigen::MatrixPower::computeFracPower

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 551 · function

```
void Eigen::MatrixPower::computeFracPower(ResultType & res,RealScalar p)
```

AST · строки 551–564

```
553 Объявляет — Block<ComplexMatrix,Dynamic,Dynamic> blockTp(m_fT, 0, 0, m_rank, m_rank);
554 Вызывает eigen_assert(m_conditionNumber)
555 Вызывает eigen_assert(m_rank + m_nulls == rows())
557 Вызывает MatrixPowerAtomic<ComplexMatrix>(m_T.topLeftCorner(m_rank, m_rank), p).compute(blockTp)
558 Если (m_nulls)
559   Записывает в m_fT.topRightCorner(m_rank, m_nulls) значение m_T.topLeftCorner(m_rank, m_rank).template triangularView<Upper>() .solve(blockTp * m_T.topRightCorner(m_rank, m_nulls))
562 Вызывает revertSchur(m_tmp, m_fT, m_U)
563 Записывает в res значение m_tmp * res
```

<a id="sym-1805340"></a>

## Eigen::MatrixPower::revertSchur

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 568 · function

```
void Eigen::MatrixPower::revertSchur(Matrix<ComplexScalar,Rows,Cols,Options,MaxRows,MaxCols> & res,const ComplexMatrix & T,const ComplexMatrix & U)
```

AST · строки 568–572

```
572 Записывает в res.noalias() значение U * (T.template triangularView<Upper>() * U.adjoint())
```

<a id="sym-1805341"></a>

## Eigen::MatrixPower::revertSchur

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 576 · function

```
void Eigen::MatrixPower::revertSchur(Matrix<RealScalar,Rows,Cols,Options,MaxRows,MaxCols> & res,const ComplexMatrix & T,const ComplexMatrix & U)
```

AST · строки 576–580

```
580 Записывает в res.noalias() значение (U * (T.template triangularView<Upper>() * U.adjoint())).real()
```

<a id="sym-1805342"></a>

## Eigen::MatrixPowerReturnValue::MatrixPowerReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 608 · function

```
Eigen::MatrixPowerReturnValue::MatrixPowerReturnValue(const Derived & A,RealScalar p)
```

AST · строки 608–609

```
608 Инициализирует — : m_A(A), m_p(p)
609 Пустое тело функции.
```

<a id="sym-1805343"></a>

## Eigen::MatrixPowerReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 618 · function

```
void Eigen::MatrixPowerReturnValue::evalTo(ResultType & result) const
```

AST · строки 618–619

```
619 Вызывает MatrixPower<PlainObject>(m_A.eval()).compute(result, m_p)
```

<a id="sym-1805344"></a>

## Eigen::MatrixPowerReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 621 · function

```
Index Eigen::MatrixPowerReturnValue::rows() const
```

Возвращает результат m_A.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает m_A.rows()
```

<a id="sym-1805345"></a>

## Eigen::MatrixPowerReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 622 · function

```
Index Eigen::MatrixPowerReturnValue::cols() const
```

Возвращает результат m_A.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–622

```
622 Возвращает m_A.cols()
```

<a id="sym-1805346"></a>

## Eigen::MatrixComplexPowerReturnValue::MatrixComplexPowerReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 655 · function

```
Eigen::MatrixComplexPowerReturnValue::MatrixComplexPowerReturnValue(const Derived & A,const ComplexScalar & p)
```

AST · строки 655–656

```
655 Инициализирует — : m_A(A), m_p(p)
656 Пустое тело функции.
```

<a id="sym-1805347"></a>

## Eigen::MatrixComplexPowerReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 668 · function

```
void Eigen::MatrixComplexPowerReturnValue::evalTo(ResultType & result) const
```

AST · строки 668–669

```
669 Записывает в result значение (m_p * m_A.log()).exp()
```

<a id="sym-1805348"></a>

## Eigen::MatrixComplexPowerReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 671 · function

```
Index Eigen::MatrixComplexPowerReturnValue::rows() const
```

Возвращает результат m_A.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–671

```
671 Возвращает m_A.rows()
```

<a id="sym-1805349"></a>

## Eigen::MatrixComplexPowerReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 672 · function

```
Index Eigen::MatrixComplexPowerReturnValue::cols() const
```

Возвращает результат m_A.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–672

```
672 Возвращает m_A.cols()
```

<a id="sym-1805350"></a>

## Eigen::MatrixBase::pow

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 696 · function

```
const MatrixPowerReturnValue<Derived> Eigen::MatrixBase::pow(const RealScalar & p) const
```

AST · строки 696–697

```
697 Возвращает MatrixPowerReturnValue<Derived>(derived(), p)
```

<a id="sym-1805351"></a>

## Eigen::MatrixBase::pow

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixPower.h, строка 700 · function

```
const MatrixComplexPowerReturnValue<Derived> Eigen::MatrixBase::pow(const std::complex<RealScalar> & p) const
```

AST · строки 700–701

```
701 Возвращает MatrixComplexPowerReturnValue<Derived>(derived(), p)
```

<a id="sym-1805352"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_2x2_diagonal_block

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 20 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_2x2_diagonal_block(const MatrixType & T,Index i,ResultType & sqrtT)
```

AST · строки 20–29

```
24 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
25 Объявляет — Matrix<Scalar,2,2> block = T.template block<2,2>(i,i);
26 Объявляет — EigenSolver<Matrix<Scalar,2,2> > es(block);
27 Записывает в sqrtT.template block<2,2>(i,i) значение (es.eigenvectors() * es.eigenvalues().cwiseSqrt().asDiagonal() * es.eigenvectors().inverse()).real()
```

<a id="sym-1805353"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_1x1_off_diagonal_block

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 35 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_1x1_off_diagonal_block(const MatrixType & T,Index i,Index j,ResultType & sqrtT)
```

AST · строки 35–40

```
37 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
38 Объявляет — Scalar tmp = (sqrtT.row(i).segment(i+1,j-i-1) * sqrtT.col(j).segment(i+1,j-i-1)).value();
39 Записывает в sqrtT.coeffRef(i,j) значение (T.coeff(i,j) - tmp) / (sqrtT.coeff(i,i) + sqrtT.coeff(j,j))
```

<a id="sym-1805354"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_1x2_off_diagonal_block

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 44 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_1x2_off_diagonal_block(const MatrixType & T,Index i,Index j,ResultType & sqrtT)
```

AST · строки 44–53

```
46 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
47 Объявляет — Matrix<Scalar,1,2> rhs = T.template block<1,2>(i,j);
48 Если (j-i > 1)
49   Обновляет rhs операцией -= с sqrtT.block(i, i+1, 1, j-i-1) * sqrtT.block(i+1, j, j-i-1, 2)
50 Объявляет — Matrix<Scalar,2,2> A = sqrtT.coeff(i,i) * Matrix<Scalar,2,2>::Identity();
51 Обновляет A операцией += с sqrtT.template block<2,2>(j,j).transpose()
52 Записывает в sqrtT.template block<1,2>(i,j).transpose() значение A.fullPivLu().solve(rhs.transpose())
```

<a id="sym-1805355"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_2x1_off_diagonal_block

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 57 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_2x1_off_diagonal_block(const MatrixType & T,Index i,Index j,ResultType & sqrtT)
```

AST · строки 57–66

```
59 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
60 Объявляет — Matrix<Scalar,2,1> rhs = T.template block<2,1>(i,j);
61 Если (j-i > 2)
62   Обновляет rhs операцией -= с sqrtT.block(i, i+2, 2, j-i-2) * sqrtT.block(i+2, j, j-i-2, 1)
63 Объявляет — Matrix<Scalar,2,2> A = sqrtT.coeff(j,j) * Matrix<Scalar,2,2>::Identity();
64 Обновляет A операцией += с sqrtT.template block<2,2>(i,i)
65 Записывает в sqrtT.template block<2,1>(i,j) значение A.fullPivLu().solve(rhs)
```

<a id="sym-1805356"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_solve_auxiliary_equation

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 70 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_solve_auxiliary_equation(MatrixType & X,const MatrixType & A,const MatrixType & B,const MatrixType & C)
```

AST · строки 70–100

```
72 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
73 Объявляет — Matrix<Scalar,4,4> coeffMatrix = Matrix<Scalar,4,4>::Zero();
74 Записывает в coeffMatrix.coeffRef(0,0) значение A.coeff(0,0) + B.coeff(0,0)
75 Записывает в coeffMatrix.coeffRef(1,1) значение A.coeff(0,0) + B.coeff(1,1)
76 Записывает в coeffMatrix.coeffRef(2,2) значение A.coeff(1,1) + B.coeff(0,0)
77 Записывает в coeffMatrix.coeffRef(3,3) значение A.coeff(1,1) + B.coeff(1,1)
78 Записывает в coeffMatrix.coeffRef(0,1) значение B.coeff(1,0)
79 Записывает в coeffMatrix.coeffRef(0,2) значение A.coeff(0,1)
80 Записывает в coeffMatrix.coeffRef(1,0) значение B.coeff(0,1)
81 Записывает в coeffMatrix.coeffRef(1,3) значение A.coeff(0,1)
82 Записывает в coeffMatrix.coeffRef(2,0) значение A.coeff(1,0)
83 Записывает в coeffMatrix.coeffRef(2,3) значение B.coeff(1,0)
84 Записывает в coeffMatrix.coeffRef(3,1) значение A.coeff(1,0)
85 Записывает в coeffMatrix.coeffRef(3,2) значение B.coeff(0,1)
87 Объявляет — Matrix<Scalar,4,1> rhs;
88 Записывает в rhs.coeffRef(0) значение C.coeff(0,0)
89 Записывает в rhs.coeffRef(1) значение C.coeff(0,1)
90 Записывает в rhs.coeffRef(2) значение C.coeff(1,0)
91 Записывает в rhs.coeffRef(3) значение C.coeff(1,1)
93 Объявляет — Matrix<Scalar,4,1> result;
94 Записывает в result значение coeffMatrix.fullPivLu().solve(rhs)
96 Записывает в X.coeffRef(0,0) значение result.coeff(0)
97 Записывает в X.coeffRef(0,1) значение result.coeff(1)
98 Записывает в X.coeffRef(1,0) значение result.coeff(2)
99 Записывает в X.coeffRef(1,1) значение result.coeff(3)
```

<a id="sym-1805357"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_2x2_off_diagonal_block

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 104 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_2x2_off_diagonal_block(const MatrixType & T,Index i,Index j,ResultType & sqrtT)
```

AST · строки 104–115

```
106 Операция — typedef typename traits<MatrixType>::Scalar Scalar;
107 Объявляет — Matrix<Scalar,2,2> A = sqrtT.template block<2,2>(i,i);
108 Объявляет — Matrix<Scalar,2,2> B = sqrtT.template block<2,2>(j,j);
109 Объявляет — Matrix<Scalar,2,2> C = T.template block<2,2>(i,j);
110 Если (j-i > 2)
111   Обновляет C операцией -= с sqrtT.block(i, i+2, 2, j-i-2) * sqrtT.block(i+2, j, j-i-2, 2)
112 Объявляет — Matrix<Scalar,2,2> X;
113 Вызывает matrix_sqrt_quasi_triangular_solve_auxiliary_equation(X, A, B, C)
114 Записывает в sqrtT.template block<2,2>(i,j) значение X
```

<a id="sym-1805358"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_diagonal

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 120 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_diagonal(const MatrixType & T,ResultType & sqrtT)
```

AST · строки 120–134

```
122 Объявляет — using std::sqrt;
123 Объявляет — const Index size = T.rows();
124 Цикл — for (Index i = 0; i < size; i++)
125   Если (i == size - 1 || T.coeff(i+1, i) == 0)
126     Вызывает eigen_assert(T(i,i) >= 0)
127     Записывает в sqrtT.coeffRef(i,i) значение sqrt(T.coeff(i,i))
129   Иначе
130     Вызывает matrix_sqrt_quasi_triangular_2x2_diagonal_block(T, i, sqrtT)
131     Операция — ++i
```

<a id="sym-1805359"></a>

## Eigen::internal::matrix_sqrt_quasi_triangular_off_diagonal

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 139 · function

```
void Eigen::internal::matrix_sqrt_quasi_triangular_off_diagonal(const MatrixType & T,ResultType & sqrtT)
```

AST · строки 139–160

```
141 Объявляет — const Index size = T.rows();
142 Цикл — for (Index j = 1; j < size; j++)
143   Если (T.coeff(j, j-1) != 0)
144     Переходит к следующей итерации — continue;
145   Цикл — for (Index i = j-1; i >= 0; i--)
146     Если (i > 0 && T.coeff(i, i-1) != 0)
147       Переходит к следующей итерации — continue;
148     Объявляет — bool iBlockIs2x2 = (i < size - 1) && (T.coeff(i+1, i) != 0);
149     Объявляет — bool jBlockIs2x2 = (j < size - 1) && (T.coeff(j+1, j) != 0);
150     Если (iBlockIs2x2 && jBlockIs2x2)
151       Вызывает matrix_sqrt_quasi_triangular_2x2_off_diagonal_block(T, i, j, sqrtT)
152     Иначе
152       Если (iBlockIs2x2 && !jBlockIs2x2)
153         Вызывает matrix_sqrt_quasi_triangular_2x1_off_diagonal_block(T, i, j, sqrtT)
154       Иначе
154         Если (!iBlockIs2x2 && jBlockIs2x2)
155           Вызывает matrix_sqrt_quasi_triangular_1x2_off_diagonal_block(T, i, j, sqrtT)
156         Иначе
156           Если (!iBlockIs2x2 && !jBlockIs2x2)
157             Вызывает matrix_sqrt_quasi_triangular_1x1_off_diagonal_block(T, i, j, sqrtT)
```

<a id="sym-1805360"></a>

## Eigen::matrix_sqrt_quasi_triangular

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 180 · function

```
void Eigen::matrix_sqrt_quasi_triangular(const MatrixType & arg,ResultType & result)
```

AST · строки 180–186

```
182 Вызывает eigen_assert(arg.rows() == arg.cols())
183 Вызывает result.resize(arg.rows(), arg.cols())
184 Вызывает internal::matrix_sqrt_quasi_triangular_diagonal(arg, result)
185 Вызывает internal::matrix_sqrt_quasi_triangular_off_diagonal(arg, result)
```

<a id="sym-1805361"></a>

## Eigen::matrix_sqrt_triangular

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 204 · function

```
void Eigen::matrix_sqrt_triangular(const MatrixType & arg,ResultType & result)
```

AST · строки 204–225

```
206 Объявляет — using std::sqrt;
207 Операция — typedef typename MatrixType::Scalar Scalar;
209 Вызывает eigen_assert(arg.rows() == arg.cols())
213 Вызывает result.resize(arg.rows(), arg.cols())
214 Цикл — for (Index i = 0; i < arg.rows(); i++)
215   Записывает в result.coeffRef(i,i) значение sqrt(arg.coeff(i,i))
217 Цикл — for (Index j = 1; j < arg.cols(); j++)
218   Цикл — for (Index i = j-1; i >= 0; i--)
220     Объявляет — Scalar tmp = (result.row(i).segment(i+1,j-i-1) * result.col(j).segment(i+1,j-i-1)).value();
222     Записывает в result.coeffRef(i,j) значение (arg.coeff(i,j) - tmp) / (result.coeff(i,i) + result.coeff(j,j))
```

<a id="sym-1805362"></a>

## Eigen::internal::matrix_sqrt_compute::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 247 · prototype

```
void Eigen::internal::matrix_sqrt_compute::run(const MatrixType & arg,ResultType & result)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805363) · [вариант 2](symbols-1806.md#sym-1805364)

Комментарий исходника

```
\brief Compute the matrix square root

\param[in]  arg     matrix whose square root is to be computed.
\param[out] result  square root of \p arg.

See MatrixBase::sqrt() for details on how this computation is implemented.
```

<a id="sym-1805363"></a>

## Eigen::internal::matrix_sqrt_compute::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 258 · function

```
void Eigen::internal::matrix_sqrt_compute::run(const MatrixType & arg,ResultType & result)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_SQUARE_ROOT
```

AST · строки 258–273

```
260 Вызывает eigen_assert(arg.rows() == arg.cols())
263 Объявляет — const RealSchur<PlainType> schurOfA(arg);
264 Объявляет — const PlainType& T = schurOfA.matrixT();
265 Объявляет — const PlainType& U = schurOfA.matrixU();
268 Объявляет — PlainType sqrtT = PlainType::Zero(arg.rows(), arg.cols());
269 Вызывает matrix_sqrt_quasi_triangular(T, sqrtT)
272 Записывает в result значение U * sqrtT * U.adjoint()
```

<a id="sym-1805364"></a>

## Eigen::internal::matrix_sqrt_compute::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 284 · function

```
void Eigen::internal::matrix_sqrt_compute::run(const MatrixType & arg,ResultType & result)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_SQUARE_ROOT
```

AST · строки 284–299

```
286 Вызывает eigen_assert(arg.rows() == arg.cols())
289 Объявляет — const ComplexSchur<PlainType> schurOfA(arg);
290 Объявляет — const PlainType& T = schurOfA.matrixT();
291 Объявляет — const PlainType& U = schurOfA.matrixU();
294 Объявляет — PlainType sqrtT;
295 Вызывает matrix_sqrt_triangular(T, sqrtT)
298 Записывает в result значение U * (sqrtT.template triangularView<Upper>() * U.adjoint())
```

<a id="sym-1805365"></a>

## Eigen::MatrixSquareRootReturnValue::MatrixSquareRootReturnValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 328 · function

```
Eigen::MatrixSquareRootReturnValue::MatrixSquareRootReturnValue(const Derived & src)
```

AST · строки 328–328

```
328 Инициализирует — : m_src(src)
328 Пустое тело функции.
```

<a id="sym-1805366"></a>

## Eigen::MatrixSquareRootReturnValue::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 336 · function

```
void Eigen::MatrixSquareRootReturnValue::evalTo(ResultType & result) const
```

AST · строки 336–342

```
338 Операция — typedef typename internal::nested_eval<Derived, 10>::type DerivedEvalType;
339 Операция — typedef typename internal::remove_all<DerivedEvalType>::type DerivedEvalTypeClean;
340 Объявляет — DerivedEvalType tmp(m_src);
341 Вызывает internal::matrix_sqrt_compute<DerivedEvalTypeClean>::run(tmp, result)
```

<a id="sym-1805367"></a>

## Eigen::MatrixSquareRootReturnValue::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 344 · function

```
Index Eigen::MatrixSquareRootReturnValue::rows() const
```

Возвращает результат m_src.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает m_src.rows()
```

<a id="sym-1805368"></a>

## Eigen::MatrixSquareRootReturnValue::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 345 · function

```
Index Eigen::MatrixSquareRootReturnValue::cols() const
```

Возвращает результат m_src.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает m_src.cols()
```

<a id="sym-1805369"></a>

## Eigen::MatrixBase::sqrt

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/MatrixSquareRoot.h, строка 360 · function

```
const MatrixSquareRootReturnValue<Derived> Eigen::MatrixBase::sqrt() const
```

AST · строки 360–364

```
362 Вызывает eigen_assert(rows() == cols())
363 Возвращает MatrixSquareRootReturnValue<Derived>(derived())
```

<a id="sym-1805370"></a>

## Eigen::internal::stem_function_exp

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/StemFunction.h, строка 19 · function

```
Scalar Eigen::internal::stem_function_exp(Scalar x,int)
```

AST · строки 19–23

```
21 Объявляет — using std::exp;
22 Возвращает exp(x)
```

<a id="sym-1805371"></a>

## Eigen::internal::stem_function_cos

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/StemFunction.h, строка 27 · function

```
Scalar Eigen::internal::stem_function_cos(Scalar x,int n)
```

AST · строки 27–48

```
29 Объявляет — using std::cos;
30 Объявляет — using std::sin;
31 Объявляет — Scalar res;
33 Выбор ветви — switch (n % 4)
34   Ветка 0
35     Записывает в res значение std::cos(x)
36     Выходит из ближайшего цикла или switch — break;
37   Ветка 1
38     Записывает в res значение -std::sin(x)
39     Выходит из ближайшего цикла или switch — break;
40   Ветка 2
41     Записывает в res значение -std::cos(x)
42     Выходит из ближайшего цикла или switch — break;
43   Ветка 3
44     Записывает в res значение std::sin(x)
45     Выходит из ближайшего цикла или switch — break;
47 Возвращает res
```

<a id="sym-1805372"></a>

## Eigen::internal::stem_function_sin

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/StemFunction.h, строка 52 · function

```
Scalar Eigen::internal::stem_function_sin(Scalar x,int n)
```

AST · строки 52–73

```
54 Объявляет — using std::cos;
55 Объявляет — using std::sin;
56 Объявляет — Scalar res;
58 Выбор ветви — switch (n % 4)
59   Ветка 0
60     Записывает в res значение std::sin(x)
61     Выходит из ближайшего цикла или switch — break;
62   Ветка 1
63     Записывает в res значение std::cos(x)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка 2
66     Записывает в res значение -std::sin(x)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка 3
69     Записывает в res значение -std::cos(x)
70     Выходит из ближайшего цикла или switch — break;
72 Возвращает res
```

<a id="sym-1805373"></a>

## Eigen::internal::stem_function_cosh

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/StemFunction.h, строка 77 · function

```
Scalar Eigen::internal::stem_function_cosh(Scalar x,int n)
```

AST · строки 77–92

```
79 Объявляет — using std::cosh;
80 Объявляет — using std::sinh;
81 Объявляет — Scalar res;
83 Выбор ветви — switch (n % 2)
84   Ветка 0
85     Записывает в res значение std::cosh(x)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка 1
88     Записывает в res значение std::sinh(x)
89     Выходит из ближайшего цикла или switch — break;
91 Возвращает res
```

<a id="sym-1805374"></a>

## Eigen::internal::stem_function_sinh

Source/ThirdParty/Eigen/unsupported/Eigen/src/MatrixFunctions/StemFunction.h, строка 96 · function

```
Scalar Eigen::internal::stem_function_sinh(Scalar x,int n)
```

AST · строки 96–111

```
98 Объявляет — using std::cosh;
99 Объявляет — using std::sinh;
100 Объявляет — Scalar res;
102 Выбор ветви — switch (n % 2)
103   Ветка 0
104     Записывает в res значение std::sinh(x)
105     Выходит из ближайшего цикла или switch — break;
106   Ветка 1
107     Записывает в res значение std::cosh(x)
108     Выходит из ближайшего цикла или switch — break;
110 Возвращает res
```

<a id="sym-1805375"></a>

## Eigen::internal::pasin

Source/ThirdParty/Eigen/unsupported/Eigen/src/MoreVectorization/MathFunctions.h, строка 19 · function

```
Packet Eigen::internal::pasin(Packet a)
```

Возвращает результат std::asin с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает std::asin(a)
```

<a id="sym-1805376"></a>

## Eigen::internal::pasin

Source/ThirdParty/Eigen/unsupported/Eigen/src/MoreVectorization/MathFunctions.h, строка 23 · function

```
EIGEN_DONT_INLINE Packet4f Eigen::internal::pasin(Packet4f x)
```

AST · строки 23–87

```
25 Вызывает _EIGEN_DECLARE_CONST_Packet4f(half, 0.5)
26 Вызывает _EIGEN_DECLARE_CONST_Packet4f(minus_half, -0.5)
27 Вызывает _EIGEN_DECLARE_CONST_Packet4f(3half, 1.5)
29 Вызывает _EIGEN_DECLARE_CONST_Packet4f_FROM_INT(sign_mask, 0x80000000)
31 Вызывает _EIGEN_DECLARE_CONST_Packet4f(pi, 3.141592654)
32 Вызывает _EIGEN_DECLARE_CONST_Packet4f(pi_over_2, 3.141592654*0.5)
34 Вызывает _EIGEN_DECLARE_CONST_Packet4f(asin1, 4.2163199048E-2)
35 Вызывает _EIGEN_DECLARE_CONST_Packet4f(asin2, 2.4181311049E-2)
36 Вызывает _EIGEN_DECLARE_CONST_Packet4f(asin3, 4.5470025998E-2)
37 Вызывает _EIGEN_DECLARE_CONST_Packet4f(asin4, 7.4953002686E-2)
38 Вызывает _EIGEN_DECLARE_CONST_Packet4f(asin5, 1.6666752422E-1)
40 Объявляет — Packet4f a = pabs(x);
42 Объявляет — Packet4f sign_bit= _mm_and_ps(x, p4f_sign_mask);
44 Объявляет — Packet4f z1,z2;
50 Объявляет — Packet4f branch_mask= _mm_cmpgt_ps(a, p4f_half);
56 Записывает в z1 значение pmadd(p4f_minus_half,a,p4f_half)
57 Объявляет — Packet4f x1=psqrt(z1);
58 Объявляет — Packet4f s1=pmadd(p4f_asin1, z1, p4f_asin2);
59 Объявляет — Packet4f s2=pmadd(s1, z1, p4f_asin3);
60 Объявляет — Packet4f s3=pmadd(s2,z1, p4f_asin4);
61 Объявляет — Packet4f s4=pmadd(s3,z1, p4f_asin5);
62 Объявляет — Packet4f temp=pmul(s4,z1);
63 Записывает в z1 значение pmadd(temp,x1,x1)
64 Записывает в z1 значение padd(z1,z1)
65 Записывает в z1 значение psub(p4f_pi_over_2,z1)
70 Объявляет — Packet4f x2=a;
71 Записывает в z2 значение pmul(x2,x2)
72 Объявляет — Packet4f s1=pmadd(p4f_asin1, z2, p4f_asin2);
73 Объявляет — Packet4f s2=pmadd(s1, z2, p4f_asin3);
74 Объявляет — Packet4f s3=pmadd(s2,z2, p4f_asin4);
75 Объявляет — Packet4f s4=pmadd(s3,z2, p4f_asin5);
76 Объявляет — Packet4f temp=pmul(s4,z2);
77 Записывает в z2 значение pmadd(temp,x2,x2)
81 Записывает в z1 значение _mm_and_ps(branch_mask, z1)
82 Записывает в z2 значение _mm_andnot_ps(branch_mask, z2)
83 Объявляет — Packet4f z = _mm_or_ps(z1,z2);
86 Возвращает _mm_xor_ps(z, sign_bit)
```

<a id="sym-1805377"></a>

## Eigen::HybridNonLinearSolver::HybridNonLinearSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 48 · function

```
Eigen::HybridNonLinearSolver::HybridNonLinearSolver(FunctorType & _functor)
```

AST · строки 48–49

```
49 Инициализирует — : functor(_functor)
49 Записывает в nfev значение njev=iter = 0
49 Записывает в fnorm значение 0.
49 Записывает в useExternalScaling значение false
```

<a id="sym-1805378"></a>

## Eigen::HybridNonLinearSolver::Parameters::Parameters

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 52 · function

```
Eigen::HybridNonLinearSolver::Parameters::Parameters()
```

AST · строки 52–58

```
53 Инициализирует — : factor(Scalar(100.)) , maxfev(1000) , xtol(numext::sqrt(NumTraits<Scalar>::epsilon())) , nb_of_subdiagonals(-1) , nb_of_superdiagonals(-1) , epsfcn(Scalar(0.))
58 Пустое тело функции.
```

<a id="sym-1805379"></a>

## Eigen::HybridNonLinearSolver::hybrj1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 71 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::hybrj1(FVectorType & x,const Scalar tol=numext::sqrt (NumTraits<Scalar>::epsilon ()))
```

[Разбор связанной реализации](symbols-1806.md#sym-1805389)

<a id="sym-1805380"></a>

## Eigen::HybridNonLinearSolver::solveInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 76 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveInit(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805390)

<a id="sym-1805381"></a>

## Eigen::HybridNonLinearSolver::solveOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 77 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveOneStep(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805391)

<a id="sym-1805382"></a>

## Eigen::HybridNonLinearSolver::solve

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 78 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solve(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805392)

<a id="sym-1805383"></a>

## Eigen::HybridNonLinearSolver::hybrd1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 80 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::hybrd1(FVectorType & x,const Scalar tol=numext::sqrt (NumTraits<Scalar>::epsilon ()))
```

[Разбор связанной реализации](symbols-1806.md#sym-1805393)

<a id="sym-1805384"></a>

## Eigen::HybridNonLinearSolver::solveNumericalDiffInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 85 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveNumericalDiffInit(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805394)

<a id="sym-1805385"></a>

## Eigen::HybridNonLinearSolver::solveNumericalDiffOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 86 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveNumericalDiffOneStep(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805395)

<a id="sym-1805386"></a>

## Eigen::HybridNonLinearSolver::solveNumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 87 · prototype

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveNumericalDiff(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805396)

<a id="sym-1805387"></a>

## Eigen::HybridNonLinearSolver::resetParameters

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 89 · function

```
void Eigen::HybridNonLinearSolver::resetParameters(void)
```

AST · строки 89–89

```
89 Записывает в parameters значение Parameters()
```

<a id="sym-1805388"></a>

## Eigen::HybridNonLinearSolver::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 115 · prototype

```
HybridNonLinearSolver & Eigen::HybridNonLinearSolver::operator =(const HybridNonLinearSolver &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1805389"></a>

## Eigen::HybridNonLinearSolver::hybrj1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 122 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::hybrj1(FVectorType & x,const Scalar tol)
```

AST · строки 122–139

```
127 Записывает в n значение x.size()
130 Если (n <= 0 || tol < 0.)
131   Возвращает HybridNonLinearSolverSpace::ImproperInputParameters
133 Вызывает resetParameters()
134 Записывает в parameters.maxfev значение 100*(n+1)
135 Записывает в parameters.xtol значение tol
136 Вызывает diag.setConstant(n, 1.)
137 Записывает в useExternalScaling значение true
138 Возвращает solve(x)
```

<a id="sym-1805390"></a>

## Eigen::HybridNonLinearSolver::solveInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 143 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveInit(FVectorType & x)
```

AST · строки 143–182

```
145 Записывает в n значение x.size()
147 Вызывает wa1.resize(n)
147 Вызывает wa2.resize(n)
147 Вызывает wa3.resize(n)
147 Вызывает wa4.resize(n)
148 Вызывает fvec.resize(n)
149 Вызывает qtf.resize(n)
150 Вызывает fjac.resize(n, n)
151 Если (!useExternalScaling)
152   Вызывает diag.resize(n)
153 Вызывает eigen_assert( (!useExternalScaling || diag.size()==n) && "When useExternalScaling is set, the caller must provide a valid 'diag'")
156 Записывает в nfev значение 0
157 Записывает в njev значение 0
160 Если (n <= 0 || parameters.xtol < 0. || parameters.maxfev <= 0 || parameters.factor <= 0. )
161   Возвращает HybridNonLinearSolverSpace::ImproperInputParameters
162 Если (useExternalScaling)
163   Цикл — for (Index j = 0; j < n; ++j)
164     Если (diag[j] <= 0.)
165       Возвращает HybridNonLinearSolverSpace::ImproperInputParameters
169 Записывает в nfev значение 1
170 Если ( functor(x, fvec) < 0)
171   Возвращает HybridNonLinearSolverSpace::UserAsked
172 Записывает в fnorm значение fvec.stableNorm()
175 Записывает в iter значение 1
176 Записывает в ncsuc значение 0
177 Записывает в ncfail значение 0
178 Записывает в nslow1 значение 0
179 Записывает в nslow2 значение 0
181 Возвращает HybridNonLinearSolverSpace::Running
```

<a id="sym-1805391"></a>

## Eigen::HybridNonLinearSolver::solveOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 186 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveOneStep(FVectorType & x)
```

AST · строки 186–340

```
188 Объявляет — using std::abs;
190 Вызывает eigen_assert(x.size()==n)
192 Объявляет — Index j;
193 Объявляет — std::vector<JacobiRotation<Scalar> > v_givens(n), w_givens(n);
195 Записывает в jeval значение true
198 Если ( functor.df(x, fjac) < 0)
199   Возвращает HybridNonLinearSolverSpace::UserAsked
200 Операция — ++njev
202 Записывает в wa2 значение fjac.colwise().blueNorm()
206 Если (iter == 1)
207   Если (!useExternalScaling)
208     Цикл — for (j = 0; j < n; ++j)
209       Записывает в diag[j] значение (wa2[j]==0.) ? 1. : wa2[j]
213   Записывает в xnorm значение diag.cwiseProduct(x).stableNorm()
214   Записывает в delta значение parameters.factor * xnorm
215   Если (delta == 0.)
216     Записывает в delta значение parameters.factor
220 Объявляет — HouseholderQR<JacobianType> qrfac(fjac);
223 Записывает в R значение qrfac.matrixQR()
226 Записывает в fjac значение qrfac.householderQ()
229 Записывает в qtf значение fjac.transpose() * fvec
232 Если (!useExternalScaling)
233   Записывает в diag значение diag.cwiseMax(wa2)
235 Цикл с условием — while (true)
237   Вызывает internal::dogleg<Scalar>(R, diag, qtf, delta, wa1)
240   Записывает в wa1 значение -wa1
241   Записывает в wa2 значение x + wa1
242   Записывает в pnorm значение diag.cwiseProduct(wa1).stableNorm()
245   Если (iter == 1)
246     Записывает в delta значение (std::min)(delta,pnorm)
249   Если ( functor(wa2, wa4) < 0)
250     Возвращает HybridNonLinearSolverSpace::UserAsked
251   Операция — ++nfev
252   Записывает в fnorm1 значение wa4.stableNorm()
255   Записывает в actred значение -1.
256   Если (fnorm1 < fnorm)
257     Записывает в actred значение 1. - numext::abs2(fnorm1 / fnorm)
260   Записывает в wa3 значение R.template triangularView<Upper>()*wa1 + qtf
261   Записывает в temp значение wa3.stableNorm()
262   Записывает в prered значение 0.
263   Если (temp < fnorm)
264     Записывает в prered значение 1. - numext::abs2(temp / fnorm)
267   Записывает в ratio значение 0.
268   Если (prered > 0.)
269     Записывает в ratio значение actred / prered
272   Если (ratio < Scalar(.1))
273     Записывает в ncsuc значение 0
274     Операция — ++ncfail
275     Записывает в delta значение Scalar(.5) * delta
276   Иначе
277     Записывает в ncfail значение 0
278     Операция — ++ncsuc
279     Если (ratio >= Scalar(.5) || ncsuc > 1)
280       Записывает в delta значение (std::max)(delta, pnorm / Scalar(.5))
281     Если (abs(ratio - 1.) <= Scalar(.1))
282       Записывает в delta значение pnorm / Scalar(.5)
287   Если (ratio >= Scalar(1e-4))
289     Записывает в x значение wa2
290     Записывает в wa2 значение diag.cwiseProduct(x)
291     Записывает в fvec значение wa4
292     Записывает в xnorm значение wa2.stableNorm()
293     Записывает в fnorm значение fnorm1
294     Операция — ++iter
298   Операция — ++nslow1
299   Если (actred >= Scalar(.001))
300     Записывает в nslow1 значение 0
301   Если (jeval)
302     Операция — ++nslow2
303   Если (actred >= Scalar(.1))
304     Записывает в nslow2 значение 0
307   Если (delta <= parameters.xtol * xnorm || fnorm == 0.)
308     Возвращает HybridNonLinearSolverSpace::RelativeErrorTooSmall
311   Если (nfev >= parameters.maxfev)
312     Возвращает HybridNonLinearSolverSpace::TooManyFunctionEvaluation
313   Если (Scalar(.1) * (std::max)(Scalar(.1) * delta, pnorm) <= NumTraits<Scalar>::epsilon() * xnorm)
314     Возвращает HybridNonLinearSolverSpace::TolTooSmall
315   Если (nslow2 == 5)
316     Возвращает HybridNonLinearSolverSpace::NotMakingProgressJacobian
317   Если (nslow1 == 10)
318     Возвращает HybridNonLinearSolverSpace::NotMakingProgressIterations
321   Если (ncfail == 2)
322     Выходит из ближайшего цикла или switch — break;
326   Записывает в wa1 значение diag.cwiseProduct( diag.cwiseProduct(wa1)/pnorm )
327   Записывает в wa2 значение fjac.transpose() * wa4
328   Если (ratio >= Scalar(1e-4))
329     Записывает в qtf значение wa2
330   Записывает в wa2 значение (wa2-wa3)/pnorm
333   Вызывает internal::r1updt<Scalar>(R, wa1, v_givens, w_givens, wa2, wa3, &sing)
334   Вызывает internal::r1mpyq<Scalar>(n, n, fjac.data(), v_givens, w_givens)
335   Вызывает internal::r1mpyq<Scalar>(1, n, qtf.data(), v_givens, w_givens)
337   Записывает в jeval значение false
339 Возвращает HybridNonLinearSolverSpace::Running
```

<a id="sym-1805392"></a>

## Eigen::HybridNonLinearSolver::solve

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 344 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solve(FVectorType & x)
```

AST · строки 344–352

```
346 Объявляет — HybridNonLinearSolverSpace::Status status = solveInit(x);
347 Если (status==HybridNonLinearSolverSpace::ImproperInputParameters)
348   Возвращает status
349 Цикл с условием — while (status==HybridNonLinearSolverSpace::Running)
350   Записывает в status значение solveOneStep(x)
351 Возвращает status
```

<a id="sym-1805393"></a>

## Eigen::HybridNonLinearSolver::hybrd1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 358 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::hybrd1(FVectorType & x,const Scalar tol)
```

AST · строки 358–376

```
363 Записывает в n значение x.size()
366 Если (n <= 0 || tol < 0.)
367   Возвращает HybridNonLinearSolverSpace::ImproperInputParameters
369 Вызывает resetParameters()
370 Записывает в parameters.maxfev значение 200*(n+1)
371 Записывает в parameters.xtol значение tol
373 Вызывает diag.setConstant(n, 1.)
374 Записывает в useExternalScaling значение true
375 Возвращает solveNumericalDiff(x)
```

<a id="sym-1805394"></a>

## Eigen::HybridNonLinearSolver::solveNumericalDiffInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 380 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveNumericalDiffInit(FVectorType & x)
```

AST · строки 380–422

```
382 Записывает в n значение x.size()
384 Если (parameters.nb_of_subdiagonals<0)
384   Записывает в parameters.nb_of_subdiagonals значение n-1
385 Если (parameters.nb_of_superdiagonals<0)
385   Записывает в parameters.nb_of_superdiagonals значение n-1
387 Вызывает wa1.resize(n)
387 Вызывает wa2.resize(n)
387 Вызывает wa3.resize(n)
387 Вызывает wa4.resize(n)
388 Вызывает qtf.resize(n)
389 Вызывает fjac.resize(n, n)
390 Вызывает fvec.resize(n)
391 Если (!useExternalScaling)
392   Вызывает diag.resize(n)
393 Вызывает eigen_assert( (!useExternalScaling || diag.size()==n) && "When useExternalScaling is set, the caller must provide a valid 'diag'")
396 Записывает в nfev значение 0
397 Записывает в njev значение 0
400 Если (n <= 0 || parameters.xtol < 0. || parameters.maxfev <= 0 || parameters.nb_of_subdiagonals< 0 || parameters.nb_of_superdiagonals< 0 || parameters.factor <= 0. )
401   Возвращает HybridNonLinearSolverSpace::ImproperInputParameters
402 Если (useExternalScaling)
403   Цикл — for (Index j = 0; j < n; ++j)
404     Если (diag[j] <= 0.)
405       Возвращает HybridNonLinearSolverSpace::ImproperInputParameters
409 Записывает в nfev значение 1
410 Если ( functor(x, fvec) < 0)
411   Возвращает HybridNonLinearSolverSpace::UserAsked
412 Записывает в fnorm значение fvec.stableNorm()
415 Записывает в iter значение 1
416 Записывает в ncsuc значение 0
417 Записывает в ncfail значение 0
418 Записывает в nslow1 значение 0
419 Записывает в nslow2 значение 0
421 Возвращает HybridNonLinearSolverSpace::Running
```

<a id="sym-1805395"></a>

## Eigen::HybridNonLinearSolver::solveNumericalDiffOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 426 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveNumericalDiffOneStep(FVectorType & x)
```

AST · строки 426–583

```
428 Объявляет — using std::sqrt;
429 Объявляет — using std::abs;
431 Вызывает assert(x.size()==n)
433 Объявляет — Index j;
434 Объявляет — std::vector<JacobiRotation<Scalar> > v_givens(n), w_givens(n);
436 Записывает в jeval значение true
437 Если (parameters.nb_of_subdiagonals<0)
437   Записывает в parameters.nb_of_subdiagonals значение n-1
438 Если (parameters.nb_of_superdiagonals<0)
438   Записывает в parameters.nb_of_superdiagonals значение n-1
441 Если (internal::fdjac1(functor, x, fvec, fjac, parameters.nb_of_subdiagonals, parameters.nb_of_superdiagonals, parameters.epsfcn) <0)
442   Возвращает HybridNonLinearSolverSpace::UserAsked
443 Обновляет nfev операцией += с (std::min)(parameters.nb_of_subdiagonals+parameters.nb_of_superdiagonals+ 1, n)
445 Записывает в wa2 значение fjac.colwise().blueNorm()
449 Если (iter == 1)
450   Если (!useExternalScaling)
451     Цикл — for (j = 0; j < n; ++j)
452       Записывает в diag[j] значение (wa2[j]==0.) ? 1. : wa2[j]
456   Записывает в xnorm значение diag.cwiseProduct(x).stableNorm()
457   Записывает в delta значение parameters.factor * xnorm
458   Если (delta == 0.)
459     Записывает в delta значение parameters.factor
463 Объявляет — HouseholderQR<JacobianType> qrfac(fjac);
466 Записывает в R значение qrfac.matrixQR()
469 Записывает в fjac значение qrfac.householderQ()
472 Записывает в qtf значение fjac.transpose() * fvec
475 Если (!useExternalScaling)
476   Записывает в diag значение diag.cwiseMax(wa2)
478 Цикл с условием — while (true)
480   Вызывает internal::dogleg<Scalar>(R, diag, qtf, delta, wa1)
483   Записывает в wa1 значение -wa1
484   Записывает в wa2 значение x + wa1
485   Записывает в pnorm значение diag.cwiseProduct(wa1).stableNorm()
488   Если (iter == 1)
489     Записывает в delta значение (std::min)(delta,pnorm)
492   Если ( functor(wa2, wa4) < 0)
493     Возвращает HybridNonLinearSolverSpace::UserAsked
494   Операция — ++nfev
495   Записывает в fnorm1 значение wa4.stableNorm()
498   Записывает в actred значение -1.
499   Если (fnorm1 < fnorm)
500     Записывает в actred значение 1. - numext::abs2(fnorm1 / fnorm)
503   Записывает в wa3 значение R.template triangularView<Upper>()*wa1 + qtf
504   Записывает в temp значение wa3.stableNorm()
505   Записывает в prered значение 0.
506   Если (temp < fnorm)
507     Записывает в prered значение 1. - numext::abs2(temp / fnorm)
510   Записывает в ratio значение 0.
511   Если (prered > 0.)
512     Записывает в ratio значение actred / prered
515   Если (ratio < Scalar(.1))
516     Записывает в ncsuc значение 0
517     Операция — ++ncfail
518     Записывает в delta значение Scalar(.5) * delta
519   Иначе
520     Записывает в ncfail значение 0
521     Операция — ++ncsuc
522     Если (ratio >= Scalar(.5) || ncsuc > 1)
523       Записывает в delta значение (std::max)(delta, pnorm / Scalar(.5))
524     Если (abs(ratio - 1.) <= Scalar(.1))
525       Записывает в delta значение pnorm / Scalar(.5)
530   Если (ratio >= Scalar(1e-4))
532     Записывает в x значение wa2
533     Записывает в wa2 значение diag.cwiseProduct(x)
534     Записывает в fvec значение wa4
535     Записывает в xnorm значение wa2.stableNorm()
536     Записывает в fnorm значение fnorm1
537     Операция — ++iter
541   Операция — ++nslow1
542   Если (actred >= Scalar(.001))
543     Записывает в nslow1 значение 0
544   Если (jeval)
545     Операция — ++nslow2
546   Если (actred >= Scalar(.1))
547     Записывает в nslow2 значение 0
550   Если (delta <= parameters.xtol * xnorm || fnorm == 0.)
551     Возвращает HybridNonLinearSolverSpace::RelativeErrorTooSmall
554   Если (nfev >= parameters.maxfev)
555     Возвращает HybridNonLinearSolverSpace::TooManyFunctionEvaluation
556   Если (Scalar(.1) * (std::max)(Scalar(.1) * delta, pnorm) <= NumTraits<Scalar>::epsilon() * xnorm)
557     Возвращает HybridNonLinearSolverSpace::TolTooSmall
558   Если (nslow2 == 5)
559     Возвращает HybridNonLinearSolverSpace::NotMakingProgressJacobian
560   Если (nslow1 == 10)
561     Возвращает HybridNonLinearSolverSpace::NotMakingProgressIterations
564   Если (ncfail == 2)
565     Выходит из ближайшего цикла или switch — break;
569   Записывает в wa1 значение diag.cwiseProduct( diag.cwiseProduct(wa1)/pnorm )
570   Записывает в wa2 значение fjac.transpose() * wa4
571   Если (ratio >= Scalar(1e-4))
572     Записывает в qtf значение wa2
573   Записывает в wa2 значение (wa2-wa3)/pnorm
576   Вызывает internal::r1updt<Scalar>(R, wa1, v_givens, w_givens, wa2, wa3, &sing)
577   Вызывает internal::r1mpyq<Scalar>(n, n, fjac.data(), v_givens, w_givens)
578   Вызывает internal::r1mpyq<Scalar>(1, n, qtf.data(), v_givens, w_givens)
580   Записывает в jeval значение false
582 Возвращает HybridNonLinearSolverSpace::Running
```

<a id="sym-1805396"></a>

## Eigen::HybridNonLinearSolver::solveNumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/HybridNonLinearSolver.h, строка 587 · function

```
HybridNonLinearSolverSpace::Status Eigen::HybridNonLinearSolver::solveNumericalDiff(FVectorType & x)
```

AST · строки 587–595

```
589 Объявляет — HybridNonLinearSolverSpace::Status status = solveNumericalDiffInit(x);
590 Если (status==HybridNonLinearSolverSpace::ImproperInputParameters)
591   Возвращает status
592 Цикл с условием — while (status==HybridNonLinearSolverSpace::Running)
593   Записывает в status значение solveNumericalDiffOneStep(x)
594 Возвращает status
```

<a id="sym-1805397"></a>

## Eigen::LevenbergMarquardt::sqrt_epsilon

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 48 · function

```
Scalar Eigen::LevenbergMarquardt::sqrt_epsilon()
```

AST · строки 48–52

```
50 Объявляет — using std::sqrt;
51 Возвращает sqrt(NumTraits<Scalar>::epsilon())
```

<a id="sym-1805398"></a>

## Eigen::LevenbergMarquardt::LevenbergMarquardt

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 55 · function

```
Eigen::LevenbergMarquardt::LevenbergMarquardt(FunctorType & _functor)
```

AST · строки 55–56

```
56 Инициализирует — : functor(_functor)
56 Записывает в nfev значение njev = iter = 0
56 Записывает в fnorm значение gnorm = 0.
56 Записывает в useExternalScaling значение false
```

<a id="sym-1805399"></a>

## Eigen::LevenbergMarquardt::Parameters::Parameters

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 61 · function

```
Eigen::LevenbergMarquardt::Parameters::Parameters()
```

AST · строки 61–67

```
62 Инициализирует — : factor(Scalar(100.)) , maxfev(400) , ftol(sqrt_epsilon()) , xtol(sqrt_epsilon()) , gtol(Scalar(0.)) , epsfcn(Scalar(0.))
67 Пустое тело функции.
```

<a id="sym-1805400"></a>

## Eigen::LevenbergMarquardt::lmder1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 79 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmder1(FVectorType & x,const Scalar tol=sqrt_epsilon ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805239) · [вариант 2](symbols-1806.md#sym-1805412)

<a id="sym-1805401"></a>

## Eigen::LevenbergMarquardt::minimize

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 84 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimize(FVectorType & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805237) · [вариант 2](symbols-1806.md#sym-1805413)

Употребления имени в той же области · [строка 361](symbols-1806.md#sym-1805239) · [строка 152](symbols-1806.md#sym-1805412)

<a id="sym-1805402"></a>

## Eigen::LevenbergMarquardt::minimizeInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 85 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeInit(FVectorType & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805238) · [вариант 2](symbols-1806.md#sym-1805414)

<a id="sym-1805403"></a>

## Eigen::LevenbergMarquardt::minimizeOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 86 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOneStep(FVectorType & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805193) · [вариант 2](symbols-1806.md#sym-1805415)

<a id="sym-1805404"></a>

## Eigen::LevenbergMarquardt::lmdif1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 88 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmdif1(FunctorType & functor,FVectorType & x,Index * nfev,const Scalar tol=sqrt_epsilon ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1806.md#sym-1805240) · [вариант 2](symbols-1806.md#sym-1805420)

<a id="sym-1805405"></a>

## Eigen::LevenbergMarquardt::lmstr1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 95 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmstr1(FVectorType & x,const Scalar tol=sqrt_epsilon ())
```

[Разбор связанной реализации](symbols-1806.md#sym-1805416)

<a id="sym-1805406"></a>

## Eigen::LevenbergMarquardt::minimizeOptimumStorage

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 100 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOptimumStorage(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805419)

<a id="sym-1805407"></a>

## Eigen::LevenbergMarquardt::minimizeOptimumStorageInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 101 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOptimumStorageInit(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805417)

<a id="sym-1805408"></a>

## Eigen::LevenbergMarquardt::minimizeOptimumStorageOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 102 · prototype

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOptimumStorageOneStep(FVectorType & x)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805418)

<a id="sym-1805409"></a>

## Eigen::LevenbergMarquardt::resetParameters

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 104 · function

```
void Eigen::LevenbergMarquardt::resetParameters(void)
```

AST · строки 104–104

```
104 Записывает в parameters значение Parameters()
```

<a id="sym-1805410"></a>

## Eigen::LevenbergMarquardt::lm_param

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 116 · function

```
Scalar Eigen::LevenbergMarquardt::lm_param(void)
```

AST · строки 116–116

```
116 Возвращает par
```

<a id="sym-1805411"></a>

## Eigen::LevenbergMarquardt::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 130 · prototype

```
LevenbergMarquardt & Eigen::LevenbergMarquardt::operator =(const LevenbergMarquardt &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1805412"></a>

## Eigen::LevenbergMarquardt::lmder1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 135 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmder1(FVectorType & x,const Scalar tol)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT__H
```

AST · строки 135–153

```
140 Записывает в n значение x.size()
141 Записывает в m значение functor.values()
144 Если (n <= 0 || m < n || tol < 0.)
145   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
147 Вызывает resetParameters()
148 Записывает в parameters.ftol значение tol
149 Записывает в parameters.xtol значение tol
150 Записывает в parameters.maxfev значение 100*(n+1)
152 Возвращает minimize(x)
```

<a id="sym-1805413"></a>

## Eigen::LevenbergMarquardt::minimize

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 158 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimize(FVectorType & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT__H
```

AST · строки 158–167

```
160 Объявляет — LevenbergMarquardtSpace::Status status = minimizeInit(x);
161 Если (status==LevenbergMarquardtSpace::ImproperInputParameters)
162   Возвращает status
163 Тело цикла — do
164   Записывает в status значение minimizeOneStep(x)
163 Условие продолжения — (status==LevenbergMarquardtSpace::Running)
166 Возвращает status
```

<a id="sym-1805414"></a>

## Eigen::LevenbergMarquardt::minimizeInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 171 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeInit(FVectorType & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT__H
```

AST · строки 171–210

```
173 Записывает в n значение x.size()
174 Записывает в m значение functor.values()
176 Вызывает wa1.resize(n)
176 Вызывает wa2.resize(n)
176 Вызывает wa3.resize(n)
177 Вызывает wa4.resize(m)
178 Вызывает fvec.resize(m)
179 Вызывает fjac.resize(m, n)
180 Если (!useExternalScaling)
181   Вызывает diag.resize(n)
182 Вызывает eigen_assert( (!useExternalScaling || diag.size()==n) && "When useExternalScaling is set, the caller must provide a valid 'diag'")
183 Вызывает qtf.resize(n)
186 Записывает в nfev значение 0
187 Записывает в njev значение 0
190 Если (n <= 0 || m < n || parameters.ftol < 0. || parameters.xtol < 0. || parameters.gtol < 0. || parameters.maxfev <= 0 || parameters.factor <= 0.)
191   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
193 Если (useExternalScaling)
194   Цикл — for (Index j = 0; j < n; ++j)
195     Если (diag[j] <= 0.)
196       Возвращает LevenbergMarquardtSpace::ImproperInputParameters
200 Записывает в nfev значение 1
201 Если ( functor(x, fvec) < 0)
202   Возвращает LevenbergMarquardtSpace::UserAsked
203 Записывает в fnorm значение fvec.stableNorm()
206 Записывает в par значение 0.
207 Записывает в iter значение 1
209 Возвращает LevenbergMarquardtSpace::NotStarted
```

<a id="sym-1805415"></a>

## Eigen::LevenbergMarquardt::minimizeOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 214 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOneStep(FVectorType & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT__H
```

AST · строки 214–359

```
216 Объявляет — using std::abs;
217 Объявляет — using std::sqrt;
219 Вызывает eigen_assert(x.size()==n)
222 Объявляет — Index df_ret = functor.df(x, fjac);
223 Если (df_ret<0)
224   Возвращает LevenbergMarquardtSpace::UserAsked
225 Если (df_ret>0)
227   Обновляет nfev операцией += с df_ret
228 Иначе
228   Операция — njev++
231 Записывает в wa2 значение fjac.colwise().blueNorm()
232 Объявляет — ColPivHouseholderQR<JacobianType> qrfac(fjac);
233 Записывает в fjac значение qrfac.matrixQR()
234 Записывает в permutation значение qrfac.colsPermutation()
238 Если (iter == 1)
239   Если (!useExternalScaling)
240     Цикл — for (Index j = 0; j < n; ++j)
241       Записывает в diag[j] значение (wa2[j]==0.)? 1. : wa2[j]
245   Записывает в xnorm значение diag.cwiseProduct(x).stableNorm()
246   Записывает в delta значение parameters.factor * xnorm
247   Если (delta == 0.)
248     Записывает в delta значение parameters.factor
253 Записывает в wa4 значение fvec
254 Вызывает wa4.applyOnTheLeft(qrfac.householderQ().adjoint())
255 Записывает в qtf значение wa4.head(n)
258 Записывает в gnorm значение 0.
259 Если (fnorm != 0.)
260   Цикл — for (Index j = 0; j < n; ++j)
261     Если (wa2[permutation.indices()[j]] != 0.)
262       Записывает в gnorm значение (std::max)(gnorm, abs( fjac.col(j).head(j+1).dot(qtf.head(j+1)/fnorm) / wa2[permutation.indices()[j]]))
265 Если (gnorm <= parameters.gtol)
266   Возвращает LevenbergMarquardtSpace::CosinusTooSmall
269 Если (!useExternalScaling)
270   Записывает в diag значение diag.cwiseMax(wa2)
272 Тело цикла — do
275   Вызывает internal::lmpar2<Scalar>(qrfac, diag, qtf, delta, par, wa1)
278   Записывает в wa1 значение -wa1
279   Записывает в wa2 значение x + wa1
280   Записывает в pnorm значение diag.cwiseProduct(wa1).stableNorm()
283   Если (iter == 1)
284     Записывает в delta значение (std::min)(delta,pnorm)
287   Если ( functor(wa2, wa4) < 0)
288     Возвращает LevenbergMarquardtSpace::UserAsked
289   Операция — ++nfev
290   Записывает в fnorm1 значение wa4.stableNorm()
293   Записывает в actred значение -1.
294   Если (Scalar(.1) * fnorm1 < fnorm)
295     Записывает в actred значение 1. - numext::abs2(fnorm1 / fnorm)
299   Записывает в wa3 значение fjac.template triangularView<Upper>() * (qrfac.colsPermutation().inverse() *wa1)
300   Записывает в temp1 значение numext::abs2(wa3.stableNorm() / fnorm)
301   Записывает в temp2 значение numext::abs2(sqrt(par) * pnorm / fnorm)
302   Записывает в prered значение temp1 + temp2 / Scalar(.5)
303   Записывает в dirder значение -(temp1 + temp2)
307   Записывает в ratio значение 0.
308   Если (prered != 0.)
309     Записывает в ratio значение actred / prered
312   Если (ratio <= Scalar(.25))
313     Если (actred >= 0.)
314       Записывает в temp значение Scalar(.5)
315     Если (actred < 0.)
316       Записывает в temp значение Scalar(.5) * dirder / (dirder + Scalar(.5) * actred)
317     Если (Scalar(.1) * fnorm1 >= fnorm || temp < Scalar(.1))
318       Записывает в temp значение Scalar(.1)
320     Записывает в delta значение temp * (std::min)(delta, pnorm / Scalar(.1))
321     Обновляет par операцией /= с temp
322   Иначе
322     Если (!(par != 0. && ratio < Scalar(.75)))
323       Записывает в delta значение pnorm / Scalar(.5)
324       Записывает в par значение Scalar(.5) * par
328   Если (ratio >= Scalar(1e-4))
330     Записывает в x значение wa2
331     Записывает в wa2 значение diag.cwiseProduct(x)
332     Записывает в fvec значение wa4
333     Записывает в xnorm значение wa2.stableNorm()
334     Записывает в fnorm значение fnorm1
335     Операция — ++iter
339   Если (abs(actred) <= parameters.ftol && prered <= parameters.ftol && Scalar(.5) * ratio <= 1. && delta <= parameters.xtol * xnorm)
340     Возвращает LevenbergMarquardtSpace::RelativeErrorAndReductionTooSmall
341   Если (abs(actred) <= parameters.ftol && prered <= parameters.ftol && Scalar(.5) * ratio <= 1.)
342     Возвращает LevenbergMarquardtSpace::RelativeReductionTooSmall
343   Если (delta <= parameters.xtol * xnorm)
344     Возвращает LevenbergMarquardtSpace::RelativeErrorTooSmall
347   Если (nfev >= parameters.maxfev)
348     Возвращает LevenbergMarquardtSpace::TooManyFunctionEvaluation
349   Если (abs(actred) <= NumTraits<Scalar>::epsilon() && prered <= NumTraits<Scalar>::epsilon() && Scalar(.5) * ratio <= 1.)
350     Возвращает LevenbergMarquardtSpace::FtolTooSmall
351   Если (delta <= NumTraits<Scalar>::epsilon() * xnorm)
352     Возвращает LevenbergMarquardtSpace::XtolTooSmall
353   Если (gnorm <= NumTraits<Scalar>::epsilon())
354     Возвращает LevenbergMarquardtSpace::GtolTooSmall
272 Условие продолжения — (ratio < Scalar(1e-4))
358 Возвращает LevenbergMarquardtSpace::Running
```

<a id="sym-1805416"></a>

## Eigen::LevenbergMarquardt::lmstr1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 363 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmstr1(FVectorType & x,const Scalar tol)
```

AST · строки 363–381

```
368 Записывает в n значение x.size()
369 Записывает в m значение functor.values()
372 Если (n <= 0 || m < n || tol < 0.)
373   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
375 Вызывает resetParameters()
376 Записывает в parameters.ftol значение tol
377 Записывает в parameters.xtol значение tol
378 Записывает в parameters.maxfev значение 100*(n+1)
380 Возвращает minimizeOptimumStorage(x)
```

<a id="sym-1805417"></a>

## Eigen::LevenbergMarquardt::minimizeOptimumStorageInit

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 385 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOptimumStorageInit(FVectorType & x)
```

AST · строки 385–429

```
387 Записывает в n значение x.size()
388 Записывает в m значение functor.values()
390 Вызывает wa1.resize(n)
390 Вызывает wa2.resize(n)
390 Вызывает wa3.resize(n)
391 Вызывает wa4.resize(m)
392 Вызывает fvec.resize(m)
398 Вызывает fjac.resize(n, n)
399 Если (!useExternalScaling)
400   Вызывает diag.resize(n)
401 Вызывает eigen_assert( (!useExternalScaling || diag.size()==n) && "When useExternalScaling is set, the caller must provide a valid 'diag'")
402 Вызывает qtf.resize(n)
405 Записывает в nfev значение 0
406 Записывает в njev значение 0
409 Если (n <= 0 || m < n || parameters.ftol < 0. || parameters.xtol < 0. || parameters.gtol < 0. || parameters.maxfev <= 0 || parameters.factor <= 0.)
410   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
412 Если (useExternalScaling)
413   Цикл — for (Index j = 0; j < n; ++j)
414     Если (diag[j] <= 0.)
415       Возвращает LevenbergMarquardtSpace::ImproperInputParameters
419 Записывает в nfev значение 1
420 Если ( functor(x, fvec) < 0)
421   Возвращает LevenbergMarquardtSpace::UserAsked
422 Записывает в fnorm значение fvec.stableNorm()
425 Записывает в par значение 0.
426 Записывает в iter значение 1
428 Возвращает LevenbergMarquardtSpace::NotStarted
```

<a id="sym-1805418"></a>

## Eigen::LevenbergMarquardt::minimizeOptimumStorageOneStep

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 434 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOptimumStorageOneStep(FVectorType & x)
```

AST · строки 434–609

```
436 Объявляет — using std::abs;
437 Объявляет — using std::sqrt;
439 Вызывает eigen_assert(x.size()==n)
441 Объявляет — Index i, j;
442 Объявляет — bool sing;
448 Вызывает qtf.fill(0.)
449 Вызывает fjac.fill(0.)
450 Объявляет — Index rownb = 2;
451 Цикл — for (i = 0; i < m; ++i)
452   Если (functor.df(x, wa3, rownb) < 0)
452     Возвращает LevenbergMarquardtSpace::UserAsked
453   Вызывает internal::rwupdt<Scalar>(fjac, wa3, qtf, fvec[i])
454   Операция — ++rownb
456 Операция — ++njev
460 Записывает в sing значение false
461 Цикл — for (j = 0; j < n; ++j)
462   Если (fjac(j,j) == 0.)
463     Записывает в sing значение true
464   Записывает в wa2[j] значение fjac.col(j).head(j).stableNorm()
466 Вызывает permutation.setIdentity(n)
467 Если (sing)
468   Записывает в wa2 значение fjac.colwise().blueNorm()
471   Объявляет — ColPivHouseholderQR<JacobianType> qrfac(fjac);
472   Записывает в fjac значение qrfac.matrixQR()
473   Записывает в wa1 значение fjac.diagonal()
474   Записывает в fjac.diagonal() значение qrfac.hCoeffs()
475   Записывает в permutation значение qrfac.colsPermutation()
477   Цикл — for(Index ii=0; ii< fjac.cols(); ii++)
477     Обновляет fjac.col(ii).segment(ii+1, fjac.rows()-ii-1) операцией *= с fjac(ii,ii)
479   Цикл — for (j = 0; j < n; ++j)
480     Если (fjac(j,j) != 0.)
481       Записывает в sum значение 0.
482       Цикл — for (i = j; i < n; ++i)
483         Обновляет sum операцией += с fjac(i,j) * qtf[i]
484       Записывает в temp значение -sum / fjac(j,j)
485       Цикл — for (i = j; i < n; ++i)
486         Обновляет qtf[i] операцией += с fjac(i,j) * temp
488     Записывает в fjac(j,j) значение wa1[j]
494 Если (iter == 1)
495   Если (!useExternalScaling)
496     Цикл — for (j = 0; j < n; ++j)
497       Записывает в diag[j] значение (wa2[j]==0.)? 1. : wa2[j]
501   Записывает в xnorm значение diag.cwiseProduct(x).stableNorm()
502   Записывает в delta значение parameters.factor * xnorm
503   Если (delta == 0.)
504     Записывает в delta значение parameters.factor
508 Записывает в gnorm значение 0.
509 Если (fnorm != 0.)
510   Цикл — for (j = 0; j < n; ++j)
511     Если (wa2[permutation.indices()[j]] != 0.)
512       Записывает в gnorm значение (std::max)(gnorm, abs( fjac.col(j).head(j+1).dot(qtf.head(j+1)/fnorm) / wa2[permutation.indices()[j]]))
515 Если (gnorm <= parameters.gtol)
516   Возвращает LevenbergMarquardtSpace::CosinusTooSmall
519 Если (!useExternalScaling)
520   Записывает в diag значение diag.cwiseMax(wa2)
522 Тело цикла — do
525   Вызывает internal::lmpar<Scalar>(fjac, permutation.indices(), diag, qtf, delta, par, wa1)
528   Записывает в wa1 значение -wa1
529   Записывает в wa2 значение x + wa1
530   Записывает в pnorm значение diag.cwiseProduct(wa1).stableNorm()
533   Если (iter == 1)
534     Записывает в delta значение (std::min)(delta,pnorm)
537   Если ( functor(wa2, wa4) < 0)
538     Возвращает LevenbergMarquardtSpace::UserAsked
539   Операция — ++nfev
540   Записывает в fnorm1 значение wa4.stableNorm()
543   Записывает в actred значение -1.
544   Если (Scalar(.1) * fnorm1 < fnorm)
545     Записывает в actred значение 1. - numext::abs2(fnorm1 / fnorm)
549   Записывает в wa3 значение fjac.topLeftCorner(n,n).template triangularView<Upper>() * (permutation.inverse() * wa1)
550   Записывает в temp1 значение numext::abs2(wa3.stableNorm() / fnorm)
551   Записывает в temp2 значение numext::abs2(sqrt(par) * pnorm / fnorm)
552   Записывает в prered значение temp1 + temp2 / Scalar(.5)
553   Записывает в dirder значение -(temp1 + temp2)
557   Записывает в ratio значение 0.
558   Если (prered != 0.)
559     Записывает в ratio значение actred / prered
562   Если (ratio <= Scalar(.25))
563     Если (actred >= 0.)
564       Записывает в temp значение Scalar(.5)
565     Если (actred < 0.)
566       Записывает в temp значение Scalar(.5) * dirder / (dirder + Scalar(.5) * actred)
567     Если (Scalar(.1) * fnorm1 >= fnorm || temp < Scalar(.1))
568       Записывает в temp значение Scalar(.1)
570     Записывает в delta значение temp * (std::min)(delta, pnorm / Scalar(.1))
571     Обновляет par операцией /= с temp
572   Иначе
572     Если (!(par != 0. && ratio < Scalar(.75)))
573       Записывает в delta значение pnorm / Scalar(.5)
574       Записывает в par значение Scalar(.5) * par
578   Если (ratio >= Scalar(1e-4))
580     Записывает в x значение wa2
581     Записывает в wa2 значение diag.cwiseProduct(x)
582     Записывает в fvec значение wa4
583     Записывает в xnorm значение wa2.stableNorm()
584     Записывает в fnorm значение fnorm1
585     Операция — ++iter
589   Если (abs(actred) <= parameters.ftol && prered <= parameters.ftol && Scalar(.5) * ratio <= 1. && delta <= parameters.xtol * xnorm)
590     Возвращает LevenbergMarquardtSpace::RelativeErrorAndReductionTooSmall
591   Если (abs(actred) <= parameters.ftol && prered <= parameters.ftol && Scalar(.5) * ratio <= 1.)
592     Возвращает LevenbergMarquardtSpace::RelativeReductionTooSmall
593   Если (delta <= parameters.xtol * xnorm)
594     Возвращает LevenbergMarquardtSpace::RelativeErrorTooSmall
597   Если (nfev >= parameters.maxfev)
598     Возвращает LevenbergMarquardtSpace::TooManyFunctionEvaluation
599   Если (abs(actred) <= NumTraits<Scalar>::epsilon() && prered <= NumTraits<Scalar>::epsilon() && Scalar(.5) * ratio <= 1.)
600     Возвращает LevenbergMarquardtSpace::FtolTooSmall
601   Если (delta <= NumTraits<Scalar>::epsilon() * xnorm)
602     Возвращает LevenbergMarquardtSpace::XtolTooSmall
603   Если (gnorm <= NumTraits<Scalar>::epsilon())
604     Возвращает LevenbergMarquardtSpace::GtolTooSmall
522 Условие продолжения — (ratio < Scalar(1e-4))
608 Возвращает LevenbergMarquardtSpace::Running
```

<a id="sym-1805419"></a>

## Eigen::LevenbergMarquardt::minimizeOptimumStorage

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 613 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::minimizeOptimumStorage(FVectorType & x)
```

AST · строки 613–622

```
615 Объявляет — LevenbergMarquardtSpace::Status status = minimizeOptimumStorageInit(x);
616 Если (status==LevenbergMarquardtSpace::ImproperInputParameters)
617   Возвращает status
618 Тело цикла — do
619   Записывает в status значение minimizeOptimumStorageOneStep(x)
618 Условие продолжения — (status==LevenbergMarquardtSpace::Running)
621 Возвращает status
```

<a id="sym-1805420"></a>

## Eigen::LevenbergMarquardt::lmdif1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/LevenbergMarquardt.h, строка 626 · function

```
LevenbergMarquardtSpace::Status Eigen::LevenbergMarquardt::lmdif1(FunctorType & functor,FVectorType & x,Index * nfev,const Scalar tol)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_LEVENBERGMARQUARDT__H
```

AST · строки 626–651

```
633 Объявляет — Index n = x.size();
634 Объявляет — Index m = functor.values();
637 Если (n <= 0 || m < n || tol < 0.)
638   Возвращает LevenbergMarquardtSpace::ImproperInputParameters
640 Объявляет — NumericalDiff<FunctorType> numDiff(functor);
642 Объявляет — LevenbergMarquardt<NumericalDiff<FunctorType>, Scalar > lm(numDiff);
643 Записывает в lm.parameters.ftol значение tol
644 Записывает в lm.parameters.xtol значение tol
645 Записывает в lm.parameters.maxfev значение 200*(n+1)
647 Объявляет — LevenbergMarquardtSpace::Status info = LevenbergMarquardtSpace::Status(lm.minimize(x));
648 Если (nfev)
649   Записывает в * nfev значение lm.nfev
650 Возвращает info
```

<a id="sym-1805421"></a>

## Eigen::internal::chkder

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/chkder.h, строка 9 · function

```
void Eigen::internal::chkder(const Matrix<Scalar,Dynamic,1> & x,const Matrix<Scalar,Dynamic,1> & fvec,const Matrix<Scalar,Dynamic,Dynamic> & fjac,Matrix<Scalar,Dynamic,1> & xp,const Matrix<Scalar,Dynamic,1> & fvecp,int mode,Matrix<Scalar,Dynamic,1> & err)
```

AST · строки 9–62

```
19 Объявляет — using std::sqrt;
20 Объявляет — using std::abs;
21 Объявляет — using std::log;
23 Операция — typedef DenseIndex Index;
25 Объявляет — const Scalar eps = sqrt(NumTraits<Scalar>::epsilon());
26 Объявляет — const Scalar epsf = chkder_factor * NumTraits<Scalar>::epsilon();
27 Объявляет — const Scalar epslog = chkder_log10e * log(eps);
28 Объявляет — Scalar temp;
30 Объявляет — const Index m = fvec.size(), n = x.size();
32 Если (mode != 2)
34   Вызывает xp.resize(n)
35   Цикл — for (Index j = 0; j < n; ++j)
36     Записывает в temp значение eps * abs(x[j])
37     Если (temp == 0.)
38       Записывает в temp значение eps
39     Записывает в xp[j] значение x[j] + temp
42 Иначе
44   Вызывает err.setZero(m)
45   Цикл — for (Index j = 0; j < n; ++j)
46     Записывает в temp значение abs(x[j])
47     Если (temp == 0.)
48       Записывает в temp значение 1.
49     Обновляет err операцией += с temp * fjac.col(j)
51   Цикл — for (Index i = 0; i < m; ++i)
52     Записывает в temp значение 1.
53     Если (fvec[i] != 0. && fvecp[i] != 0. && abs(fvecp[i] - fvec[i]) >= epsf * abs(fvec[i]))
54       Записывает в temp значение eps * abs((fvecp[i] - fvec[i]) / eps - err[i]) / (abs(fvec[i]) + abs(fvecp[i]))
55     Записывает в err[i] значение 1.
56     Если (temp > NumTraits<Scalar>::epsilon() && temp < eps)
57       Записывает в err[i] значение (chkder_log10e * log(temp) - epslog) / epslog
58     Если (temp >= eps)
59       Записывает в err[i] значение 0.
```

<a id="sym-1805422"></a>

## Eigen::internal::covar

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/covar.h, строка 6 · function

```
void Eigen::internal::covar(Matrix<Scalar,Dynamic,Dynamic> & r,const VectorXi & ipvt,Scalar tol=std::sqrt (NumTraits<Scalar>::epsilon ()))
```

AST · строки 6–66

```
11 Объявляет — using std::abs;
12 Операция — typedef DenseIndex Index;
15 Объявляет — Index i, j, k, l, ii, jj;
16 Объявляет — bool sing;
17 Объявляет — Scalar temp;
20 Объявляет — const Index n = r.cols();
21 Объявляет — const Scalar tolr = tol * abs(r(0,0));
22 Объявляет — Matrix< Scalar, Dynamic, 1 > wa(n);
23 Вызывает eigen_assert(ipvt.size()==n)
26 Записывает в l значение -1
27 Цикл — for (k = 0; k < n; ++k)
28   Если (abs(r(k,k)) > tolr)
29     Записывает в r(k,k) значение 1. / r(k,k)
30     Цикл — for (j = 0; j <= k-1; ++j)
31       Записывает в temp значение r(k,k) * r(j,k)
32       Записывает в r(j,k) значение 0.
33       Обновляет r.col(k).head(j+1) операцией -= с r.col(j).head(j+1) * temp
35     Записывает в l значение k
40 Цикл — for (k = 0; k <= l; ++k)
41   Цикл — for (j = 0; j <= k-1; ++j)
42     Обновляет r.col(j).head(j+1) операцией += с r.col(k).head(j+1) * r(j,k)
43   Обновляет r.col(k).head(k+1) операцией *= с r(k,k)
48 Цикл — for (j = 0; j < n; ++j)
49   Записывает в jj значение ipvt[j]
50   Записывает в sing значение j > l
51   Цикл — for (i = 0; i <= j; ++i)
52     Если (sing)
53       Записывает в r(i,j) значение 0.
54     Записывает в ii значение ipvt[i]
55     Если (ii > jj)
56       Записывает в r(ii,jj) значение r(i,j)
57     Если (ii < jj)
58       Записывает в r(jj,ii) значение r(i,j)
60   Записывает в wa[jj] значение r(j,j)
64 Записывает в r.topLeftCorner(n,n).template triangularView<StrictlyUpper>() значение r.topLeftCorner(n,n).transpose()
65 Записывает в r.diagonal() значение wa
```

<a id="sym-1805423"></a>

## Eigen::internal::dogleg

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/dogleg.h, строка 6 · function

```
void Eigen::internal::dogleg(const Matrix<Scalar,Dynamic,Dynamic> & qrfac,const Matrix<Scalar,Dynamic,1> & diag,const Matrix<Scalar,Dynamic,1> & qtb,Scalar delta,Matrix<Scalar,Dynamic,1> & x)
```

AST · строки 6–103

```
13 Объявляет — using std::abs;
14 Объявляет — using std::sqrt;
16 Операция — typedef DenseIndex Index;
19 Объявляет — Index i, j;
20 Объявляет — Scalar sum, temp, alpha, bnorm;
21 Объявляет — Scalar gnorm, qnorm;
22 Объявляет — Scalar sgnorm;
25 Объявляет — const Scalar epsmch = NumTraits<Scalar>::epsilon();
26 Объявляет — const Index n = qrfac.cols();
27 Вызывает eigen_assert(n==qtb.size())
28 Вызывает eigen_assert(n==x.size())
29 Вызывает eigen_assert(n==diag.size())
30 Объявляет — Matrix< Scalar, Dynamic, 1 > wa1(n), wa2(n);
33 Цикл — for (j = n-1; j >=0; --j)
34   Записывает в temp значение qrfac(j,j)
35   Если (temp == 0.)
36     Записывает в temp значение epsmch * qrfac.col(j).head(j+1).maxCoeff()
37     Если (temp == 0.)
38       Записывает в temp значение epsmch
40   Если (j==n-1)
41     Записывает в x[j] значение qtb[j] / temp
42   Иначе
43     Записывает в x[j] значение (qtb[j] - qrfac.row(j).tail(n-j-1).dot(x.tail(n-j-1))) / temp
47 Записывает в qnorm значение diag.cwiseProduct(x).stableNorm()
48 Если (qnorm <= delta)
49   Завершает вызов без значения
56 Вызывает wa1.fill(0.)
57 Цикл — for (j = 0; j < n; ++j)
58   Обновляет wa1.tail(n-j) операцией += с qrfac.row(j).tail(n-j) * qtb[j]
59   Обновляет wa1[j] операцией /= с diag[j]
64 Записывает в gnorm значение wa1.stableNorm()
65 Записывает в sgnorm значение 0.
66 Записывает в alpha значение delta / qnorm
67 Если (gnorm == 0.)
68   Переходит к метке — goto algo_end;
72 Обновляет wa1.array() операцией /= с (diag*gnorm).array()
75 Цикл — for (j = 0; j < n; ++j)
76   Записывает в sum значение 0.
77   Цикл — for (i = j; i < n; ++i)
78     Обновляет sum операцией += с qrfac(j,i) * wa1[i]
80   Записывает в wa2[j] значение sum
82 Записывает в temp значение wa2.stableNorm()
83 Записывает в sgnorm значение gnorm / temp / temp
86 Записывает в alpha значение 0.
87 Если (sgnorm >= delta)
88   Переходит к метке — goto algo_end;
93 Записывает в bnorm значение qtb.stableNorm()
94 Записывает в temp значение bnorm / gnorm * (bnorm / qnorm) * (sgnorm / delta)
95 Записывает в temp значение temp - delta / qnorm * numext::abs2(sgnorm / delta) + sqrt(numext::abs2(temp - delta / qnorm) + (1.-numext::abs2(delta / qnorm)) * (1.-numext::abs2(sgnorm / delta)))
96 Записывает в alpha значение delta / qnorm * (1. - numext::abs2(sgnorm / delta)) / temp
97 Операция — algo_end: /* form appropriate convex combination of the gauss-newton */ /* direction and the scaled gradient direction. */ temp = (1.-alpha) * (std::min)(sgnorm,delta);
102 Записывает в x значение temp * wa1 + alpha * x
```

<a id="sym-1805424"></a>

## Eigen::internal::fdjac1

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/fdjac1.h, строка 6 · function

```
DenseIndex Eigen::internal::fdjac1(const FunctorType & Functor,Matrix<Scalar,Dynamic,1> & x,Matrix<Scalar,Dynamic,1> & fvec,Matrix<Scalar,Dynamic,Dynamic> & fjac,DenseIndex ml,DenseIndex mu,Scalar epsfcn)
```

AST · строки 6–75

```
14 Объявляет — using std::sqrt;
15 Объявляет — using std::abs;
17 Операция — typedef DenseIndex Index;
20 Объявляет — Scalar h;
21 Объявляет — Index j, k;
22 Объявляет — Scalar eps, temp;
23 Объявляет — Index msum;
24 Объявляет — int iflag;
25 Объявляет — Index start, length;
28 Объявляет — const Scalar epsmch = NumTraits<Scalar>::epsilon();
29 Объявляет — const Index n = x.size();
30 Вызывает eigen_assert(fvec.size()==n)
31 Объявляет — Matrix< Scalar, Dynamic, 1 > wa1(n);
32 Объявляет — Matrix< Scalar, Dynamic, 1 > wa2(n);
34 Записывает в eps значение sqrt((std::max)(epsfcn,epsmch))
35 Записывает в msum значение ml + mu + 1
36 Если (msum >= n)
38   Цикл — for (j = 0; j < n; ++j)
39     Записывает в temp значение x[j]
40     Записывает в h значение eps * abs(temp)
41     Если (h == 0.)
42       Записывает в h значение eps
43     Записывает в x[j] значение temp + h
44     Записывает в iflag значение Functor(x, wa1)
45     Если (iflag < 0)
46       Возвращает iflag
47     Записывает в x[j] значение temp
48     Записывает в fjac.col(j) значение (wa1-fvec)/h
51 Иначе
53   Цикл — for (k = 0; k < msum; ++k)
54     Цикл — for (j = k; (msum<0) ? (j>n): (j<n); j += msum)
55       Записывает в wa2[j] значение x[j]
56       Записывает в h значение eps * abs(wa2[j])
57       Если (h == 0.)
57         Записывает в h значение eps
58       Записывает в x[j] значение wa2[j] + h
60     Записывает в iflag значение Functor(x, wa1)
61     Если (iflag < 0)
62       Возвращает iflag
63     Цикл — for (j = k; (msum<0) ? (j>n): (j<n); j += msum)
64       Записывает в x[j] значение wa2[j]
65       Записывает в h значение eps * abs(wa2[j])
66       Если (h == 0.)
66         Записывает в h значение eps
67       Вызывает fjac.col(j).setZero()
68       Записывает в start значение std::max<Index>(0,j-mu)
69       Записывает в length значение (std::min)(n-1, j+ml) - start + 1
70       Записывает в fjac.col(j).segment(start, length) значение ( wa1.segment(start, length)-fvec.segment(start, length))/h
74 Возвращает 0
```

<a id="sym-1805425"></a>

## Eigen::internal::lmpar

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/lmpar.h, строка 6 · function

```
void Eigen::internal::lmpar(Matrix<Scalar,Dynamic,Dynamic> & r,const VectorXi & ipvt,const Matrix<Scalar,Dynamic,1> & diag,const Matrix<Scalar,Dynamic,1> & qtb,Scalar delta,Scalar & par,Matrix<Scalar,Dynamic,1> & x)
```

AST · строки 6–161

```
15 Объявляет — using std::abs;
16 Объявляет — using std::sqrt;
17 Операция — typedef DenseIndex Index;
20 Объявляет — Index i, j, l;
21 Объявляет — Scalar fp;
22 Объявляет — Scalar parc, parl;
23 Объявляет — Index iter;
24 Объявляет — Scalar temp, paru;
25 Объявляет — Scalar gnorm;
26 Объявляет — Scalar dxnorm;
30 Объявляет — const Scalar dwarf = (std::numeric_limits<Scalar>::min)();
31 Объявляет — const Index n = r.cols();
32 Вызывает eigen_assert(n==diag.size())
33 Вызывает eigen_assert(n==qtb.size())
34 Вызывает eigen_assert(n==x.size())
36 Объявляет — Matrix< Scalar, Dynamic, 1 > wa1, wa2;
40 Объявляет — Index nsing = n-1;
41 Записывает в wa1 значение qtb
42 Цикл — for (j = 0; j < n; ++j)
43   Если (r(j,j) == 0. && nsing == n-1)
44     Записывает в nsing значение j - 1
45   Если (nsing < n-1)
46     Записывает в wa1[j] значение 0.
48 Цикл — for (j = nsing; j>=0; --j)
49   Обновляет wa1[j] операцией /= с r(j,j)
50   Записывает в temp значение wa1[j]
51   Цикл — for (i = 0; i < j ; ++i)
52     Обновляет wa1[i] операцией -= с r(i,j) * temp
55 Цикл — for (j = 0; j < n; ++j)
56   Записывает в x[ipvt[j]] значение wa1[j]
61 Записывает в iter значение 0
62 Записывает в wa2 значение diag.cwiseProduct(x)
63 Записывает в dxnorm значение wa2.blueNorm()
64 Записывает в fp значение dxnorm - delta
65 Если (fp <= Scalar(0.1) * delta)
66   Записывает в par значение 0
67   Завершает вызов без значения
73 Записывает в parl значение 0.
74 Если (nsing >= n-1)
75   Цикл — for (j = 0; j < n; ++j)
76     Записывает в l значение ipvt[j]
77     Записывает в wa1[j] значение diag[l] * (wa2[l] / dxnorm)
81   Цикл — for (j = 0; j < n; ++j)
82     Объявляет — Scalar sum = 0.;
83     Цикл — for (i = 0; i < j; ++i)
84       Обновляет sum операцией += с r(i,j) * wa1[i]
85     Записывает в wa1[j] значение (wa1[j] - sum) / r(j,j)
87   Записывает в temp значение wa1.blueNorm()
88   Записывает в parl значение fp / delta / temp / temp
92 Цикл — for (j = 0; j < n; ++j)
93   Записывает в wa1[j] значение r.col(j).head(j+1).dot(qtb.head(j+1)) / diag[ipvt[j]]
95 Записывает в gnorm значение wa1.stableNorm()
96 Записывает в paru значение gnorm / delta
97 Если (paru == 0.)
98   Записывает в paru значение dwarf / (std::min)(delta,Scalar(0.1))
102 Записывает в par значение (std::max)(par,parl)
103 Записывает в par значение (std::min)(par,paru)
104 Если (par == 0.)
105   Записывает в par значение gnorm / dxnorm
108 Цикл с условием — while (true)
109   Операция — ++iter
112   Если (par == 0.)
113     Записывает в par значение (std::max)(dwarf,Scalar(.001) * paru)
114   Записывает в wa1 значение sqrt(par)* diag
116   Объявляет — Matrix< Scalar, Dynamic, 1 > sdiag(n);
117   Вызывает qrsolv<Scalar>(r, ipvt, wa1, qtb, x, sdiag)
119   Записывает в wa2 значение diag.cwiseProduct(x)
120   Записывает в dxnorm значение wa2.blueNorm()
121   Записывает в temp значение fp
122   Записывает в fp значение dxnorm - delta
127   Если (abs(fp) <= Scalar(0.1) * delta || (parl == 0. && fp <= temp && temp < 0.) || iter == 10)
128     Выходит из ближайшего цикла или switch — break;
131   Цикл — for (j = 0; j < n; ++j)
132     Записывает в l значение ipvt[j]
133     Записывает в wa1[j] значение diag[l] * (wa2[l] / dxnorm)
135   Цикл — for (j = 0; j < n; ++j)
136     Обновляет wa1[j] операцией /= с sdiag[j]
137     Записывает в temp значение wa1[j]
138     Цикл — for (i = j+1; i < n; ++i)
139       Обновляет wa1[i] операцией -= с r(i,j) * temp
141   Записывает в temp значение wa1.blueNorm()
142   Записывает в parc значение fp / delta / temp / temp
145   Если (fp > 0.)
146     Записывает в parl значение (std::max)(parl,par)
147   Если (fp < 0.)
148     Записывает в paru значение (std::min)(paru,par)
152   Записывает в par значение (std::max)(parl,par+parc)
158 Если (iter == 0)
159   Записывает в par значение 0.
160 Завершает вызов без значения
```

<a id="sym-1805426"></a>

## Eigen::internal::lmpar2

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/lmpar.h, строка 164 · function

```
void Eigen::internal::lmpar2(const ColPivHouseholderQR<Matrix<Scalar,Dynamic,Dynamic>> & qr,const Matrix<Scalar,Dynamic,1> & diag,const Matrix<Scalar,Dynamic,1> & qtb,Scalar delta,Scalar & par,Matrix<Scalar,Dynamic,1> & x)
```

AST · строки 164–294

```
173 Объявляет — using std::sqrt;
174 Объявляет — using std::abs;
175 Операция — typedef DenseIndex Index;
178 Объявляет — Index j;
179 Объявляет — Scalar fp;
180 Объявляет — Scalar parc, parl;
181 Объявляет — Index iter;
182 Объявляет — Scalar temp, paru;
183 Объявляет — Scalar gnorm;
184 Объявляет — Scalar dxnorm;
188 Объявляет — const Scalar dwarf = (std::numeric_limits<Scalar>::min)();
189 Объявляет — const Index n = qr.matrixQR().cols();
190 Вызывает eigen_assert(n==diag.size())
191 Вызывает eigen_assert(n==qtb.size())
193 Объявляет — Matrix< Scalar, Dynamic, 1 > wa1, wa2;
199 Объявляет — const Index rank = qr.rank();
200 Записывает в wa1 значение qtb
201 Вызывает wa1.tail(n-rank).setZero()
202 Вызывает qr.matrixQR().topLeftCorner(rank, rank).template triangularView<Upper>().solveInPlace(wa1.head(rank))
204 Записывает в x значение qr.colsPermutation()*wa1
209 Записывает в iter значение 0
210 Записывает в wa2 значение diag.cwiseProduct(x)
211 Записывает в dxnorm значение wa2.blueNorm()
212 Записывает в fp значение dxnorm - delta
213 Если (fp <= Scalar(0.1) * delta)
214   Записывает в par значение 0
215   Завершает вызов без значения
221 Записывает в parl значение 0.
222 Если (rank==n)
223   Записывает в wa1 значение qr.colsPermutation().inverse() * diag.cwiseProduct(wa2)/dxnorm
224   Вызывает qr.matrixQR().topLeftCorner(n, n).transpose().template triangularView<Lower>().solveInPlace(wa1)
225   Записывает в temp значение wa1.blueNorm()
226   Записывает в parl значение fp / delta / temp / temp
230 Цикл — for (j = 0; j < n; ++j)
231   Записывает в wa1[j] значение qr.matrixQR().col(j).head(j+1).dot(qtb.head(j+1)) / diag[qr.colsPermutation().indices()(j)]
233 Записывает в gnorm значение wa1.stableNorm()
234 Записывает в paru значение gnorm / delta
235 Если (paru == 0.)
236   Записывает в paru значение dwarf / (std::min)(delta,Scalar(0.1))
240 Записывает в par значение (std::max)(par,parl)
241 Записывает в par значение (std::min)(par,paru)
242 Если (par == 0.)
243   Записывает в par значение gnorm / dxnorm
246 Объявляет — Matrix< Scalar, Dynamic, Dynamic > s = qr.matrixQR();
247 Цикл с условием — while (true)
248   Операция — ++iter
251   Если (par == 0.)
252     Записывает в par значение (std::max)(dwarf,Scalar(.001) * paru)
253   Записывает в wa1 значение sqrt(par)* diag
255   Объявляет — Matrix< Scalar, Dynamic, 1 > sdiag(n);
256   Вызывает qrsolv<Scalar>(s, qr.colsPermutation().indices(), wa1, qtb, x, sdiag)
258   Записывает в wa2 значение diag.cwiseProduct(x)
259   Записывает в dxnorm значение wa2.blueNorm()
260   Записывает в temp значение fp
261   Записывает в fp значение dxnorm - delta
266   Если (abs(fp) <= Scalar(0.1) * delta || (parl == 0. && fp <= temp && temp < 0.) || iter == 10)
267     Выходит из ближайшего цикла или switch — break;
270   Записывает в wa1 значение qr.colsPermutation().inverse() * diag.cwiseProduct(wa2/dxnorm)
273   Цикл — for (j = 0; j < n; ++j)
274     Обновляет wa1[j] операцией /= с sdiag[j]
275     Записывает в temp значение wa1[j]
276     Цикл — for (Index i = j+1; i < n; ++i)
277       Обновляет wa1[i] операцией -= с s(i,j) * temp
279   Записывает в temp значение wa1.blueNorm()
280   Записывает в parc значение fp / delta / temp / temp
283   Если (fp > 0.)
284     Записывает в parl значение (std::max)(parl,par)
285   Если (fp < 0.)
286     Записывает в paru значение (std::min)(paru,par)
289   Записывает в par значение (std::max)(parl,par+parc)
291 Если (iter == 0)
292   Записывает в par значение 0.
293 Завершает вызов без значения
```

<a id="sym-1805427"></a>

## Eigen::internal::qrsolv

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/qrsolv.h, строка 7 · function

```
void Eigen::internal::qrsolv(Matrix<Scalar,Dynamic,Dynamic> & s,const VectorXi & ipvt,const Matrix<Scalar,Dynamic,1> & diag,const Matrix<Scalar,Dynamic,1> & qtb,Matrix<Scalar,Dynamic,1> & x,Matrix<Scalar,Dynamic,1> & sdiag)
```

AST · строки 7–87

```
17 Операция — typedef DenseIndex Index;
20 Объявляет — Index i, j, k, l;
21 Объявляет — Scalar temp;
22 Объявляет — Index n = s.cols();
23 Объявляет — Matrix< Scalar, Dynamic, 1 > wa(n);
24 Объявляет — JacobiRotation<Scalar> givens;
32 Записывает в x значение s.diagonal()
33 Записывает в wa значение qtb
35 Записывает в s.topLeftCorner(n,n).template triangularView<StrictlyLower>() значение s.topLeftCorner(n,n).transpose()
38 Цикл — for (j = 0; j < n; ++j)
42   Записывает в l значение ipvt[j]
43   Если (diag[l] == 0.)
44     Выходит из ближайшего цикла или switch — break;
45   Вызывает sdiag.tail(n-j).setZero()
46   Записывает в sdiag[j] значение diag[l]
51   Объявляет — Scalar qtbpj = 0.;
52   Цикл — for (k = j; k < n; ++k)
55     Вызывает givens.makeGivens(-s(k,k), sdiag[k])
59     Записывает в s(k,k) значение givens.c() * s(k,k) + givens.s() * sdiag[k]
60     Записывает в temp значение givens.c() * wa[k] + givens.s() * qtbpj
61     Записывает в qtbpj значение -givens.s() * wa[k] + givens.c() * qtbpj
62     Записывает в wa[k] значение temp
65     Цикл — for (i = k+1; i<n; ++i)
66       Записывает в temp значение givens.c() * s(i,k) + givens.s() * sdiag[i]
67       Записывает в sdiag[i] значение -givens.s() * s(i,k) + givens.c() * sdiag[i]
68       Записывает в s(i,k) значение temp
75 Объявляет — Index nsing;
76 Цикл — for(nsing=0; nsing<n && sdiag[nsing]!=0; nsing++)
78 Вызывает wa.tail(n-nsing).setZero()
79 Вызывает s.topLeftCorner(nsing, nsing).transpose().template triangularView<Upper>().solveInPlace(wa.head(nsing))
82 Записывает в sdiag значение s.diagonal()
83 Записывает в s.diagonal() значение x
86 Цикл — for (j = 0; j < n; ++j)
86   Записывает в x[ipvt[j]] значение wa[j]
```

<a id="sym-1805428"></a>

## Eigen::internal::r1mpyq

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/r1mpyq.h, строка 8 · function

```
void Eigen::internal::r1mpyq(DenseIndex m,DenseIndex n,Scalar * a,const std::vector<JacobiRotation<Scalar>> & v_givens,const std::vector<JacobiRotation<Scalar>> & w_givens)
```

AST · строки 8–26

```
10 Операция — typedef DenseIndex Index;
13 Цикл — for (Index j = n-2; j>=0; --j)
14   Цикл — for (Index i = 0; i<m; ++i)
15     Объявляет — Scalar temp = v_givens[j].c() * a[i+m*j] - v_givens[j].s() * a[i+m*(n-1)];
16     Записывает в a[i+m*(n-1)] значение v_givens[j].s() * a[i+m*j] + v_givens[j].c() * a[i+m*(n-1)]
17     Записывает в a[i+m*j] значение temp
20 Цикл — for (Index j = 0; j<n-1; ++j)
21   Цикл — for (Index i = 0; i<m; ++i)
22     Объявляет — Scalar temp = w_givens[j].c() * a[i+m*j] + w_givens[j].s() * a[i+m*(n-1)];
23     Записывает в a[i+m*(n-1)] значение -w_givens[j].s() * a[i+m*j] + w_givens[j].c() * a[i+m*(n-1)]
24     Записывает в a[i+m*j] значение temp
```

<a id="sym-1805429"></a>

## Eigen::internal::r1updt

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/r1updt.h, строка 6 · function

```
void Eigen::internal::r1updt(Matrix<Scalar,Dynamic,Dynamic> & s,const Matrix<Scalar,Dynamic,1> & u,std::vector<JacobiRotation<Scalar>> & v_givens,std::vector<JacobiRotation<Scalar>> & w_givens,Matrix<Scalar,Dynamic,1> & v,Matrix<Scalar,Dynamic,1> & w,bool * sing)
```

AST · строки 6–95

```
15 Операция — typedef DenseIndex Index;
16 Объявляет — const JacobiRotation<Scalar> IdentityRotation = JacobiRotation<Scalar>(1,0);
19 Объявляет — const Index m = s.rows();
20 Объявляет — const Index n = s.cols();
21 Объявляет — Index i, j=1;
22 Объявляет — Scalar temp;
23 Объявляет — JacobiRotation<Scalar> givens;
27 Вызывает eigen_assert(m==n)
28 Вызывает eigen_assert(u.size()==m)
29 Вызывает eigen_assert(v.size()==n)
30 Вызывает eigen_assert(w.size()==n)
33 Записывает в w[n-1] значение s(n-1,n-1)
37 Цикл — for (j=n-2; j>=0; --j)
38   Записывает в w[j] значение 0.
39   Если (v[j] != 0.)
42     Вызывает givens.makeGivens(-v[n-1], v[j])
46     Записывает в v[n-1] значение givens.s() * v[j] + givens.c() * v[n-1]
47     Записывает в v_givens[j] значение givens
50     Цикл — for (i = j; i < m; ++i)
51       Записывает в temp значение givens.c() * s(j,i) - givens.s() * w[i]
52       Записывает в w[i] значение givens.s() * s(j,i) + givens.c() * w[i]
53       Записывает в s(j,i) значение temp
55   Иначе
56     Записывает в v_givens[j] значение IdentityRotation
60 Обновляет w операцией += с v[n-1] * u
63 Записывает в *sing значение false
64 Цикл — for (j = 0; j < n-1; ++j)
65   Если (w[j] != 0.)
68     Вызывает givens.makeGivens(-s(j,j), w[j])
71     Цикл — for (i = j; i < m; ++i)
72       Записывает в temp значение givens.c() * s(j,i) + givens.s() * w[i]
73       Записывает в w[i] значение -givens.s() * s(j,i) + givens.c() * w[i]
74       Записывает в s(j,i) значение temp
79     Записывает в w_givens[j] значение givens
80   Иначе
81     Записывает в v_givens[j] значение IdentityRotation
84   Если (s(j,j) == 0.)
85     Записывает в *sing значение true
89 Записывает в s(n-1,n-1) значение w[n-1]
91 Если (s(j,j) == 0.)
92   Записывает в *sing значение true
94 Завершает вызов без значения
```

<a id="sym-1805430"></a>

## Eigen::internal::rwupdt

Source/ThirdParty/Eigen/unsupported/Eigen/src/NonLinearOptimization/rwupdt.h, строка 6 · function

```
void Eigen::internal::rwupdt(Matrix<Scalar,Dynamic,Dynamic> & r,const Matrix<Scalar,Dynamic,1> & w,Matrix<Scalar,Dynamic,1> & b,Scalar alpha)
```

AST · строки 6–45

```
12 Операция — typedef DenseIndex Index;
14 Объявляет — const Index n = r.cols();
15 Вызывает eigen_assert(r.rows()>=n)
16 Объявляет — std::vector<JacobiRotation<Scalar> > givens(n);
19 Объявляет — Scalar temp, rowj;
22 Цикл — for (Index j = 0; j < n; ++j)
23   Записывает в rowj значение w[j]
27   Цикл — for (Index i = 0; i < j; ++i)
28     Записывает в temp значение givens[i].c() * r(i,j) + givens[i].s() * rowj
29     Записывает в rowj значение -givens[i].s() * r(i,j) + givens[i].c() * rowj
30     Записывает в r(i,j) значение temp
34   Вызывает givens[j].makeGivens(-r(j,j), rowj)
36   Если (rowj == 0.)
37     Переходит к следующей итерации — continue;
40   Записывает в r(j,j) значение givens[j].c() * r(j,j) + givens[j].s() * rowj
41   Записывает в temp значение givens[j].c() * b[j] + givens[j].s() * alpha
42   Записывает в alpha значение -givens[j].s() * b[j] + givens[j].c() * alpha
43   Записывает в b[j] значение temp
```

<a id="sym-1805431"></a>

## Eigen::NumericalDiff::NumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 45 · function

```
Eigen::NumericalDiff::NumericalDiff(Scalar _epsfcn=0.)
```

AST · строки 45–45

```
45 Инициализирует — : Functor(), epsfcn(_epsfcn)
45 Пустое тело функции.
```

<a id="sym-1805432"></a>

## Eigen::NumericalDiff::NumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 46 · function

```
Eigen::NumericalDiff::NumericalDiff(const Functor & f,Scalar _epsfcn=0.)
```

AST · строки 46–46

```
46 Инициализирует — : Functor(f), epsfcn(_epsfcn)
46 Пустое тело функции.
```

<a id="sym-1805433"></a>

## Eigen::NumericalDiff::NumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 50 · function

```
Eigen::NumericalDiff::NumericalDiff(const T0 & a0)
```

AST · строки 50–50

```
50 Инициализирует — : Functor(a0), epsfcn(0)
50 Пустое тело функции.
```

<a id="sym-1805434"></a>

## Eigen::NumericalDiff::NumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 52 · function

```
Eigen::NumericalDiff::NumericalDiff(const T0 & a0,const T1 & a1)
```

AST · строки 52–52

```
52 Инициализирует — : Functor(a0, a1), epsfcn(0)
52 Пустое тело функции.
```

<a id="sym-1805435"></a>

## Eigen::NumericalDiff::NumericalDiff

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 54 · function

```
Eigen::NumericalDiff::NumericalDiff(const T0 & a0,const T1 & a1,const T2 & a2)
```

AST · строки 54–54

```
54 Инициализирует — : Functor(a0, a1, a2), epsfcn(0)
54 Пустое тело функции.
```

<a id="sym-1805436"></a>

## Eigen::NumericalDiff::df

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 64 · function

```
int Eigen::NumericalDiff::df(const InputType & _x,JacobianType & jac) const
```

AST · строки 64–119

```
66 Объявляет — using std::sqrt;
67 Объявляет — using std::abs;
69 Объявляет — Scalar h;
70 Объявляет — int nfev=0;
71 Объявляет — const typename InputType::Index n = _x.size();
72 Объявляет — const Scalar eps = sqrt(((std::max)(epsfcn,NumTraits<Scalar>::epsilon() )));
73 Объявляет — ValueType val1, val2;
74 Объявляет — InputType x = _x;
76 Вызывает val1.resize(Functor::values())
77 Вызывает val2.resize(Functor::values())
80 Выбор ветви — switch(mode)
81   Ветка Forward
83     Вызывает Functor::operator()(x, val1)
83     Операция — nfev++
84     Выходит из ближайшего цикла или switch — break;
85   Ветка Central
87     Выходит из ближайшего цикла или switch — break;
88   Ветка default
89     Вызывает eigen_assert(false)
90 Операция — ;
93 Цикл — for (int j = 0; j < n; ++j)
94   Записывает в h значение eps * abs(x[j])
95   Если (h == 0.)
96     Записывает в h значение eps
98   Выбор ветви — switch(mode)
99     Ветка Forward
100       Обновляет x[j] операцией += с h
101       Вызывает Functor::operator()(x, val2)
102       Операция — nfev++
103       Записывает в x[j] значение _x[j]
104       Записывает в jac.col(j) значение (val2-val1)/h
105       Выходит из ближайшего цикла или switch — break;
106     Ветка Central
107       Обновляет x[j] операцией += с h
108       Вызывает Functor::operator()(x, val2)
108       Операция — nfev++
109       Обновляет x[j] операцией -= с 2*h
110       Вызывает Functor::operator()(x, val1)
110       Операция — nfev++
111       Записывает в x[j] значение _x[j]
112       Записывает в jac.col(j) значение (val2-val1)/(2*h)
113       Выходит из ближайшего цикла или switch — break;
114     Ветка default
115       Вызывает eigen_assert(false)
116   Операция — ;
118 Возвращает nfev
```

<a id="sym-1805437"></a>

## Eigen::NumericalDiff::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/NumericalDiff/NumericalDiff.h, строка 123 · prototype

```
NumericalDiff & Eigen::NumericalDiff::operator =(const NumericalDiff &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1805438"></a>

## Eigen::internal::companion::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 57 · function

```
EIGEN_STRONG_INLINE const _Scalar Eigen::internal::companion::operator ()(Index row,Index col) const
```

AST · строки 57–65

```
59 Если ( m_bl_diag.rows() > col )
61   Если ( 0 < row )
61     Возвращает m_bl_diag[col]
62   Иначе
62     Возвращает 0
64 Иначе
64   Возвращает m_monic[row]
```

<a id="sym-1805439"></a>

## Eigen::internal::companion::setPolynomial

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 69 · function

```
void Eigen::internal::companion::setPolynomial(const VectorType & poly)
```

AST · строки 69–74

```
71 Объявляет — const Index deg = poly.size()-1;
72 Записывает в m_monic значение -poly.head(deg)/poly[deg]
73 Вызывает m_bl_diag.setOnes(deg-1)
```

<a id="sym-1805440"></a>

## Eigen::internal::companion::companion

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 77 · function

```
Eigen::internal::companion::companion(const VectorType & poly)
```

Передаёт управление setPolynomial с аргументами  poly . Сам вызов записан как отдельная инструкция.

AST · строки 77–78

```
78 Вызывает setPolynomial( poly )
```

<a id="sym-1805441"></a>

## Eigen::internal::companion::denseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 81 · function

```
DenseCompanionMatrixType Eigen::internal::companion::denseMatrix() const
```

AST · строки 81–92

```
83 Объявляет — const Index deg = m_monic.size();
84 Объявляет — const Index deg_1 = deg-1;
85 Объявляет — DenseCompanionMatrixType companMat(deg,deg);
86 Операция — companMat << ( LeftBlock(deg,deg_1) << LeftBlockFirstRow::Zero(1,deg_1), BottomLeftBlock::Identity(deg-1,deg-1)*m_bl_diag.asDiagonal() ).finished() , m_monic
91 Возвращает companMat
```

<a id="sym-1805442"></a>

## Eigen::internal::companion::balanced

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 103 · prototype

```
bool Eigen::internal::companion::balanced(RealScalar colNorm,RealScalar rowNorm,bool & isBalanced,RealScalar & colB,RealScalar & rowB)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805445)

Комментарий исходника

```
Helper function for the balancing algorithm.
\returns true if the row and the column, having colNorm and rowNorm
as norms, are balanced, false otherwise.
colB and rowB are respectively the multipliers for
the column and the row in order to balance them.
```

<a id="sym-1805443"></a>

## Eigen::internal::companion::balancedR

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 112 · prototype

```
bool Eigen::internal::companion::balancedR(RealScalar colNorm,RealScalar rowNorm,bool & isBalanced,RealScalar & colB,RealScalar & rowB)
```

[Разбор связанной реализации](symbols-1806.md#sym-1805446)

Комментарий исходника

```
Helper function for the balancing algorithm.
\returns true if the row and the column, having colNorm and rowNorm
as norms, are balanced, false otherwise.
colB and rowB are respectively the multipliers for
the column and the row in order to balance them.
```

<a id="sym-1805444"></a>

## Eigen::internal::companion::balance

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 124 · prototype

```
void Eigen::internal::companion::balance()
```

[Разбор связанной реализации](symbols-1806.md#sym-1805447)

Комментарий исходника

```
Balancing algorithm from B. N. PARLETT and C. REINSCH (1969)
"Balancing a matrix for calculation of eigenvalues and eigenvectors"
adapted to the case of companion matrices.
A matrix with non zero row and non zero column is balanced
for a certain norm if the i-th row and the i-th column
have same norm for all i.
```

<a id="sym-1805445"></a>

## Eigen::internal::companion::balanced

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 135 · function

```
bool Eigen::internal::companion::balanced(RealScalar colNorm,RealScalar rowNorm,bool & isBalanced,RealScalar & colB,RealScalar & rowB)
```

AST · строки 135–185

```
138 Если ( RealScalar(0) == colNorm || RealScalar(0) == rowNorm || !(numext::isfinite)(colNorm) || !(numext::isfinite)(rowNorm))
140   Возвращает true
142 Иначе
149   Объявляет — const RealScalar radix = RealScalar(2);
150   Объявляет — const RealScalar radix2 = RealScalar(4);
152   Записывает в rowB значение rowNorm / radix
153   Записывает в colB значение RealScalar(1)
154   Объявляет — const RealScalar s = colNorm + rowNorm;
157   Объявляет — RealScalar scout = colNorm;
158   Цикл с условием — while (scout < rowB)
160     Обновляет colB операцией *= с radix
161     Обновляет scout операцией *= с radix2
166   Записывает в scout значение colNorm * (colB / radix) * colB
167   Цикл с условием — while (scout >= rowNorm)
169     Обновляет colB операцией /= с radix
170     Обновляет scout операцией /= с radix2
174   Если ((rowNorm + radix * scout) < RealScalar(0.95) * s * colB)
176     Записывает в isBalanced значение false
177     Записывает в rowB значение RealScalar(1) / colB
178     Возвращает false
180   Иначе
182     Возвращает true
```

<a id="sym-1805446"></a>

## Eigen::internal::companion::balancedR

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 189 · function

```
bool Eigen::internal::companion::balancedR(RealScalar colNorm,RealScalar rowNorm,bool & isBalanced,RealScalar & colB,RealScalar & rowB)
```

AST · строки 189–211

```
192 Если ( RealScalar(0) == colNorm || RealScalar(0) == rowNorm )
192   Возвращает true
193 Иначе
199   Объявляет — const RealScalar q = colNorm/rowNorm;
200   Если ( !isApprox( q, _Scalar(1) ) )
202     Записывает в rowB значение sqrt( colNorm/rowNorm )
203     Записывает в colB значение RealScalar(1)/rowB
205     Записывает в isBalanced значение false
206     Возвращает false
208   Иначе
209     Возвращает true
```

<a id="sym-1805447"></a>

## Eigen::internal::companion::balance

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/Companion.h, строка 215 · function

```
void Eigen::internal::companion::balance()
```

AST · строки 215–274

```
217 Объявляет — using std::abs;
218 Вызывает EIGEN_STATIC_ASSERT( Deg == Dynamic || 1 < Deg, YOU_MADE_A_PROGRAMMING_MISTAKE )
219 Объявляет — const Index deg = m_monic.size();
220 Объявляет — const Index deg_1 = deg-1;
222 Объявляет — bool hasConverged=false;
223 Цикл с условием — while( !hasConverged )
225   Записывает в hasConverged значение true
226   Объявляет — RealScalar colNorm,rowNorm;
227   Объявляет — RealScalar colB,rowB;
231   Записывает в colNorm значение abs(m_bl_diag[0])
232   Записывает в rowNorm значение abs(m_monic[0])
235   Если ( !balanced( colNorm, rowNorm, hasConverged, colB, rowB ) )
237     Обновляет m_bl_diag[0] операцией *= с colB
238     Обновляет m_monic[0] операцией *= с rowB
243   Цикл — for( Index i=1; i<deg_1; ++i )
246     Записывает в colNorm значение abs(m_bl_diag[i])
249     Записывает в rowNorm значение abs(m_bl_diag[i-1]) + abs(m_monic[i])
252     Если ( !balanced( colNorm, rowNorm, hasConverged, colB, rowB ) )
254       Обновляет m_bl_diag[i] операцией *= с colB
255       Обновляет m_bl_diag[i-1] операцией *= с rowB
256       Обновляет m_monic[i] операцией *= с rowB
262   Объявляет — const Index ebl = m_bl_diag.size()-1;
263   Объявляет — VectorBlock<RightColumn,Deg_1> headMonic( m_monic, 0, deg_1 );
264   Записывает в colNorm значение headMonic.array().abs().sum()
265   Записывает в rowNorm значение abs( m_bl_diag[ebl] )
268   Если ( !balanced( colNorm, rowNorm, hasConverged, colB, rowB ) )
270     Обновляет headMonic операцией *= с colB
271     Обновляет m_bl_diag[ebl] операцией *= с rowB
```

<a id="sym-1805448"></a>

## Eigen::PolynomialSolverBase::setPolynomial

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 43 · function

```
void Eigen::PolynomialSolverBase::setPolynomial(const OtherPolynomial & poly)
```

AST · строки 43–44

```
44 Вызывает m_roots.resize(poly.size()-1)
```

<a id="sym-1805449"></a>

## Eigen::PolynomialSolverBase::PolynomialSolverBase

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 48 · function

```
Eigen::PolynomialSolverBase::PolynomialSolverBase(const OtherPolynomial & poly)
```

AST · строки 48–49

```
49 Вызывает setPolynomial( poly() )
```

<a id="sym-1805450"></a>

## Eigen::PolynomialSolverBase::PolynomialSolverBase

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 51 · function

```
Eigen::PolynomialSolverBase::PolynomialSolverBase()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1805451"></a>

## Eigen::PolynomialSolverBase::roots

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 55 · function

```
const RootsType & Eigen::PolynomialSolverBase::roots() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_roots
```

<a id="sym-1805452"></a>

## Eigen::PolynomialSolverBase::realRoots

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 69 · function

```
void Eigen::PolynomialSolverBase::realRoots(Stl_back_insertion_sequence & bi_seq,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 69–79

```
72 Объявляет — using std::abs;
73 Вызывает bi_seq.clear()
74 Цикл — for(Index i=0; i<m_roots.size(); ++i )
76   Если ( abs( m_roots[i].imag() ) < absImaginaryThreshold )
77     Вызывает bi_seq.push_back( m_roots[i].real() )
```

<a id="sym-1805453"></a>

## Eigen::PolynomialSolverBase::selectComplexRoot_withRespectToNorm

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 83 · function

```
const RootType & Eigen::PolynomialSolverBase::selectComplexRoot_withRespectToNorm(squaredNormBinaryPredicate & pred) const
```

Границы Ctags · строки 83–94

```
85 Объявляет — Index res=0;
86 Объявляет — RealScalar norm2 = numext::abs2( m_roots[0] );
87 Цикл — for( Index i=1; i<m_roots.size(); ++i )
89   Объявляет — const RealScalar currNorm2 = numext::abs2( m_roots[i] );
90   Если ( pred( currNorm2, norm2 ) )
91     Записывает в res значение i
91     Записывает в norm2 значение currNorm2
93 Возвращает m_roots[res]
```

<a id="sym-1805454"></a>

## Eigen::PolynomialSolverBase::greatestRoot

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 100 · function

```
const RootType & Eigen::PolynomialSolverBase::greatestRoot() const
```

Границы Ctags · строки 100–104

```
102 Объявляет — std::greater<RealScalar> greater;
103 Возвращает selectComplexRoot_withRespectToNorm( greater )
```

<a id="sym-1805455"></a>

## Eigen::PolynomialSolverBase::smallestRoot

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 109 · function

```
const RootType & Eigen::PolynomialSolverBase::smallestRoot() const
```

Границы Ctags · строки 109–113

```
111 Объявляет — std::less<RealScalar> less;
112 Возвращает selectComplexRoot_withRespectToNorm( less )
```

<a id="sym-1805456"></a>

## Eigen::PolynomialSolverBase::selectRealRoot_withRespectToAbsRealPart

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 117 · function

```
const RealScalar & Eigen::PolynomialSolverBase::selectRealRoot_withRespectToAbsRealPart(squaredRealPartBinaryPredicate & pred,bool & hasArealRoot,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

Границы Ctags · строки 117–154

```
122 Объявляет — using std::abs;
123 Записывает в hasArealRoot значение false
124 Объявляет — Index res=0;
125 Объявляет — RealScalar abs2(0);
127 Цикл — for( Index i=0; i<m_roots.size(); ++i )
129   Если ( abs( m_roots[i].imag() ) <= absImaginaryThreshold )
131     Если ( !hasArealRoot )
133       Записывает в hasArealRoot значение true
134       Записывает в res значение i
135       Записывает в abs2 значение m_roots[i].real() * m_roots[i].real()
137     Иначе
139       Объявляет — const RealScalar currAbs2 = m_roots[i].real() * m_roots[i].real();
140       Если ( pred( currAbs2, abs2 ) )
142         Записывает в abs2 значение currAbs2
143         Записывает в res значение i
147   Иначе
147     Если (!hasArealRoot)
149       Если ( abs( m_roots[i].imag() ) < abs( m_roots[res].imag() ) )
150         Записывает в res значение i
153 Возвращает numext::real_ref(m_roots[res])
```

<a id="sym-1805457"></a>

## Eigen::PolynomialSolverBase::selectRealRoot_withRespectToRealPart

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 158 · function

```
const RealScalar & Eigen::PolynomialSolverBase::selectRealRoot_withRespectToRealPart(RealPartBinaryPredicate & pred,bool & hasArealRoot,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

Границы Ctags · строки 158–195

```
163 Объявляет — using std::abs;
164 Записывает в hasArealRoot значение false
165 Объявляет — Index res=0;
166 Объявляет — RealScalar val(0);
168 Цикл — for( Index i=0; i<m_roots.size(); ++i )
170   Если ( abs( m_roots[i].imag() ) <= absImaginaryThreshold )
172     Если ( !hasArealRoot )
174       Записывает в hasArealRoot значение true
175       Записывает в res значение i
176       Записывает в val значение m_roots[i].real()
178     Иначе
180       Объявляет — const RealScalar curr = m_roots[i].real();
181       Если ( pred( curr, val ) )
183         Записывает в val значение curr
184         Записывает в res значение i
188   Иначе
190     Если ( abs( m_roots[i].imag() ) < abs( m_roots[res].imag() ) )
191       Записывает в res значение i
194 Возвращает numext::real_ref(m_roots[res])
```

<a id="sym-1805458"></a>

## Eigen::PolynomialSolverBase::absGreatestRealRoot

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 212 · function

```
const RealScalar & Eigen::PolynomialSolverBase::absGreatestRealRoot(bool & hasArealRoot,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

Границы Ctags · строки 212–218

```
216 Объявляет — std::greater<RealScalar> greater;
217 Возвращает selectRealRoot_withRespectToAbsRealPart( greater, hasArealRoot, absImaginaryThreshold )
```

<a id="sym-1805459"></a>

## Eigen::PolynomialSolverBase::absSmallestRealRoot

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 235 · function

```
const RealScalar & Eigen::PolynomialSolverBase::absSmallestRealRoot(bool & hasArealRoot,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

Границы Ctags · строки 235–241

```
239 Объявляет — std::less<RealScalar> less;
240 Возвращает selectRealRoot_withRespectToAbsRealPart( less, hasArealRoot, absImaginaryThreshold )
```

<a id="sym-1805460"></a>

## Eigen::PolynomialSolverBase::greatestRealRoot

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 258 · function

```
const RealScalar & Eigen::PolynomialSolverBase::greatestRealRoot(bool & hasArealRoot,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

Границы Ctags · строки 258–264

```
262 Объявляет — std::greater<RealScalar> greater;
263 Возвращает selectRealRoot_withRespectToRealPart( greater, hasArealRoot, absImaginaryThreshold )
```

<a id="sym-1805461"></a>

## Eigen::PolynomialSolverBase::smallestRealRoot

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 281 · function

```
const RealScalar & Eigen::PolynomialSolverBase::smallestRealRoot(bool & hasArealRoot,const RealScalar & absImaginaryThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

Границы Ctags · строки 281–287

```
285 Объявляет — std::less<RealScalar> less;
286 Возвращает selectRealRoot_withRespectToRealPart( less, hasArealRoot, absImaginaryThreshold )
```

<a id="sym-1805462"></a>

## Eigen::PolynomialSolver::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 348 · function

```
void Eigen::PolynomialSolver::compute(const OtherPolynomial & poly)
```

AST · строки 348–383

```
350 Вызывает eigen_assert( Scalar(0) != poly[poly.size()-1] )
351 Вызывает eigen_assert( poly.size() > 1 )
352 Если (poly.size() > 2 )
354   Объявляет — internal::companion<Scalar,_Deg> companion( poly );
355   Вызывает companion.balance()
356   Вызывает m_eigenSolver.compute( companion.denseMatrix() )
357   Записывает в m_roots значение m_eigenSolver.eigenvalues()
362   Объявляет — RealScalar coarse_prec = RealScalar(std::pow(4,poly.size()+1))*NumTraits<RealScalar>::epsilon();
363   Цикл — for(Index i = 0; i<m_roots.size(); ++i)
365     Если ( internal::isMuchSmallerThan(numext::abs(numext::imag(m_roots[i])), numext::abs(numext::real(m_roots[i])), coarse_prec) )
369       Объявляет — ComplexScalar as_real_root = ComplexScalar(numext::real(m_roots[i]));
370       Если ( numext::abs(poly_eval(poly, as_real_root)) <= numext::abs(poly_eval(poly, m_roots[i])))
373         Записывает в m_roots[i] значение as_real_root
378 Иначе
378   Если (poly.size () == 2)
380     Вызывает m_roots.resize(1)
381     Записывает в m_roots[0] значение -poly[0]/poly[1]
```

<a id="sym-1805463"></a>

## Eigen::PolynomialSolver::PolynomialSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 387 · function

```
Eigen::PolynomialSolver::PolynomialSolver(const OtherPolynomial & poly)
```

Передаёт управление compute с аргументами  poly . Сам вызов записан как отдельная инструкция.

AST · строки 387–388

```
388 Вызывает compute( poly )
```

<a id="sym-1805464"></a>

## Eigen::PolynomialSolver::PolynomialSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 390 · function

```
Eigen::PolynomialSolver::PolynomialSolver()
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1805465"></a>

## Eigen::PolynomialSolver::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 408 · function

```
void Eigen::PolynomialSolver::compute(const OtherPolynomial & poly)
```

AST · строки 408–413

```
410 Вызывает eigen_assert( poly.size() == 2 )
411 Вызывает eigen_assert( Scalar(0) != poly[1] )
412 Записывает в m_roots[0] значение -poly[0]/poly[1]
```

<a id="sym-1805466"></a>

## Eigen::PolynomialSolver::PolynomialSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 417 · function

```
Eigen::PolynomialSolver::PolynomialSolver(const OtherPolynomial & poly)
```

Передаёт управление compute с аргументами  poly . Сам вызов записан как отдельная инструкция.

AST · строки 417–418

```
418 Вызывает compute( poly )
```

<a id="sym-1805467"></a>

## Eigen::PolynomialSolver::PolynomialSolver

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialSolver.h, строка 420 · function

```
Eigen::PolynomialSolver::PolynomialSolver()
```

AST · строки 420–420

```
420 Пустое тело функции.
```

<a id="sym-1805468"></a>

## Eigen::poly_eval_horner

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialUtils.h, строка 28 · function

```
T Eigen::poly_eval_horner(const Polynomials & poly,const T & x)
```

AST · строки 28–34

```
30 Объявляет — T val=poly[poly.size()-1];
31 Цикл — for(DenseIndex i=poly.size()-2; i>=0; --i )
32   Записывает в val значение val*x + poly[i]
33 Возвращает val
```

<a id="sym-1805469"></a>

## Eigen::poly_eval

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialUtils.h, строка 46 · function

```
T Eigen::poly_eval(const Polynomials & poly,const T & x)
```

AST · строки 46–61

```
48 Операция — typedef typename NumTraits<T>::Real Real;
50 Если ( numext::abs2( x ) <= Real(1) )
51   Возвращает poly_eval_horner( poly, x )
52 Иначе
54   Объявляет — T val=poly[0];
55   Объявляет — T inv_x = T(1)/x;
56   Цикл — for( DenseIndex i=1; i<poly.size(); ++i )
57     Записывает в val значение val*inv_x + poly[i]
59   Возвращает numext::pow(x,(T)(poly.size()-1)) * val
```

<a id="sym-1805470"></a>

## Eigen::cauchy_max_bound

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialUtils.h, строка 75 · function

```
NumTraits<typename Polynomial::Scalar>::Real Eigen::cauchy_max_bound(const Polynomial & poly)
```

AST · строки 75–88

```
77 Объявляет — using std::abs;
78 Операция — typedef typename Polynomial::Scalar Scalar;
79 Операция — typedef typename NumTraits<Scalar>::Real Real;
81 Вызывает eigen_assert( Scalar(0) != poly[poly.size()-1] )
82 Объявляет — const Scalar inv_leading_coeff = Scalar(1)/poly[poly.size()-1];
83 Объявляет — Real cb(0);
85 Цикл — for( DenseIndex i=0; i<poly.size()-1; ++i )
86   Обновляет cb операцией += с abs(poly[i]*inv_leading_coeff)
87 Возвращает cb + Real(1)
```

<a id="sym-1805471"></a>

## Eigen::cauchy_min_bound

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialUtils.h, строка 98 · function

```
NumTraits<typename Polynomial::Scalar>::Real Eigen::cauchy_min_bound(const Polynomial & poly)
```

AST · строки 98–114

```
100 Объявляет — using std::abs;
101 Операция — typedef typename Polynomial::Scalar Scalar;
102 Операция — typedef typename NumTraits<Scalar>::Real Real;
104 Объявляет — DenseIndex i=0;
105 Цикл с условием — while( i<poly.size()-1 && Scalar(0) == poly(i) )
105   Операция — ++i
106 Если ( poly.size()-1 == i )
107   Возвращает Real(1)
109 Объявляет — const Scalar inv_min_coeff = Scalar(1)/poly[i];
110 Объявляет — Real cb(1);
111 Цикл — for( DenseIndex j=i+1; j<poly.size(); ++j )
112   Обновляет cb операцией += с abs(poly[j]*inv_min_coeff)
113 Возвращает Real(1)/cb
```

<a id="sym-1805472"></a>

## Eigen::roots_to_monicPolynomial

Source/ThirdParty/Eigen/unsupported/Eigen/src/Polynomials/PolynomialUtils.h, строка 127 · function

```
void Eigen::roots_to_monicPolynomial(const RootVector & rv,Polynomial & poly)
```

AST · строки 127–139

```
130 Операция — typedef typename Polynomial::Scalar Scalar;
132 Вызывает poly.setZero( rv.size()+1 )
133 Записывает в poly[0] значение -rv[0]
133 Записывает в poly[1] значение Scalar(1)
134 Цикл — for( DenseIndex i=1; i< rv.size(); ++i )
136   Цикл — for( DenseIndex j=i+1; j>0; --j )
136     Записывает в poly[j] значение poly[j-1] - rv[i]*poly[j]
137   Записывает в poly[0] значение -rv[i]*poly[0]
```

<a id="sym-1805473"></a>

## Eigen::SkylineInplaceLU::SkylineInplaceLU

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 36 · function

```
Eigen::SkylineInplaceLU::SkylineInplaceLU(MatrixType & matrix,int flags=0)
```

AST · строки 36–40

```
37 Инициализирует — : /*m_matrix(matrix.rows(), matrix.cols()),*/ m_flags(flags), m_status(0), m_lu(matrix)
38 Записывает в m_precision значение RealScalar(0.1) * Eigen::dummy_precision<RealScalar > ()
39 Операция — m_lu.IsRowMajor ? computeRowMajor() : compute()
```

<a id="sym-1805474"></a>

## Eigen::SkylineInplaceLU::setPrecision

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 52 · function

```
void Eigen::SkylineInplaceLU::setPrecision(RealScalar v)
```

Выполняет присваивание m_precision из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–54

```
53 Записывает в m_precision значение v
```

<a id="sym-1805475"></a>

## Eigen::SkylineInplaceLU::precision

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 59 · function

```
RealScalar Eigen::SkylineInplaceLU::precision() const
```

AST · строки 59–61

```
60 Возвращает m_precision
```

<a id="sym-1805476"></a>

## Eigen::SkylineInplaceLU::setFlags

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 71 · function

```
void Eigen::SkylineInplaceLU::setFlags(int f)
```

Выполняет присваивание m_flags из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–73

```
72 Записывает в m_flags значение f
```

<a id="sym-1805477"></a>

## Eigen::SkylineInplaceLU::flags

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 76 · function

```
int Eigen::SkylineInplaceLU::flags() const
```

AST · строки 76–78

```
77 Возвращает m_flags
```

<a id="sym-1805478"></a>

## Eigen::SkylineInplaceLU::setOrderingMethod

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 80 · function

```
void Eigen::SkylineInplaceLU::setOrderingMethod(int m)
```

Выполняет присваивание m_flags из m. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–82

```
81 Записывает в m_flags значение m
```

<a id="sym-1805479"></a>

## Eigen::SkylineInplaceLU::orderingMethod

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 84 · function

```
int Eigen::SkylineInplaceLU::orderingMethod() const
```

AST · строки 84–86

```
85 Возвращает m_flags
```

<a id="sym-1805480"></a>

## Eigen::SkylineInplaceLU::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 89 · prototype

```
void Eigen::SkylineInplaceLU::compute()
```

[Разбор связанной реализации](symbols-1806.md#sym-1805484)

Комментарий исходника

```
Computes/re-computes the LU factorization
```

<a id="sym-1805481"></a>

## Eigen::SkylineInplaceLU::computeRowMajor

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 90 · prototype

```
void Eigen::SkylineInplaceLU::computeRowMajor()
```

[Разбор связанной реализации](symbols-1806.md#sym-1805485)

<a id="sym-1805482"></a>

## Eigen::SkylineInplaceLU::solve

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 99 · prototype

```
bool Eigen::SkylineInplaceLU::solve(const MatrixBase<BDerived> & b,MatrixBase<XDerived> * x,const int transposed=0) const
```

[Разбор связанной реализации](symbols-1806.md#sym-1805486)

<a id="sym-1805483"></a>

## Eigen::SkylineInplaceLU::succeeded

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 103 · function

```
bool Eigen::SkylineInplaceLU::succeeded(void) const
```

AST · строки 103–105

```
104 Возвращает m_succeeded
```

<a id="sym-1805484"></a>

## Eigen::SkylineInplaceLU::compute

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 120 · function

```
void Eigen::SkylineInplaceLU::compute()
```

AST · строки 120–181

```
121 Объявляет — const size_t rows = m_lu.rows();
122 Объявляет — const size_t cols = m_lu.cols();
124 Вызывает eigen_assert(rows == cols && "We do not (yet) support rectangular LU.")
125 Вызывает eigen_assert(!m_lu.IsRowMajor && "LU decomposition does not work with rowMajor Storage")
127 Цикл — for (Index row = 0; row < rows; row++)
128   Объявляет — const double pivot = m_lu.coeffDiag(row);
131   Объявляет — const Index& col = row;
132   Цикл — for (typename MatrixType::InnerLowerIterator lIt(m_lu, col); lIt; ++lIt)
133     Обновляет lIt.valueRef() операцией /= с pivot
137   Объявляет — typename MatrixType::InnerLowerIterator lIt(m_lu, col);
138   Цикл — for (Index rrow = row + 1; rrow < m_lu.rows(); rrow++)
139     Объявляет — typename MatrixType::InnerUpperIterator uItPivot(m_lu, row);
140     Объявляет — typename MatrixType::InnerUpperIterator uIt(m_lu, rrow);
141     Объявляет — const double coef = lIt.value();
143     Обновляет uItPivot операцией += с (rrow - row - 1)
146     Цикл — for (++uItPivot; uIt && uItPivot;)
147       Обновляет uIt.valueRef() операцией -= с uItPivot.value() * coef
149       Операция — ++uIt
150       Операция — ++uItPivot
152     Операция — ++lIt
156   Объявляет — typename MatrixType::InnerLowerIterator lIt3(m_lu, col);
157   Цикл — for (Index rrow = row + 1; rrow < m_lu.rows(); rrow++)
158     Объявляет — typename MatrixType::InnerUpperIterator uItPivot(m_lu, row);
159     Объявляет — const double coef = lIt3.value();
162     Цикл — for (Index i = 0; i < rrow - row - 1; i++)
163       Обновляет m_lu.coeffRefLower(rrow, row + i + 1) операцией -= с uItPivot.value() * coef
164       Операция — ++uItPivot
166     Операция — ++lIt3
169   Объявляет — typename MatrixType::InnerLowerIterator lIt2(m_lu, col);
170   Цикл — for (Index rrow = row + 1; rrow < m_lu.rows(); rrow++)
172     Объявляет — typename MatrixType::InnerUpperIterator uItPivot(m_lu, row);
173     Объявляет — typename MatrixType::InnerUpperIterator uIt(m_lu, rrow);
174     Объявляет — const double coef = lIt2.value();
176     Обновляет uItPivot операцией += с (rrow - row - 1)
177     Обновляет m_lu.coeffRefDiag(rrow) операцией -= с uItPivot.value() * coef
178     Операция — ++lIt2
```

<a id="sym-1805485"></a>

## Eigen::SkylineInplaceLU::computeRowMajor

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 184 · function

```
void Eigen::SkylineInplaceLU::computeRowMajor()
```

AST · строки 184–295

```
185 Объявляет — const size_t rows = m_lu.rows();
186 Объявляет — const size_t cols = m_lu.cols();
188 Вызывает eigen_assert(rows == cols && "We do not (yet) support rectangular LU.")
189 Вызывает eigen_assert(m_lu.IsRowMajor && "You're trying to apply rowMajor decomposition on a ColMajor matrix !")
191 Цикл — for (Index row = 0; row < rows; row++)
192   Объявляет — typename MatrixType::InnerLowerIterator llIt(m_lu, row);
195   Цикл — for (Index col = llIt.col(); col < row; col++)
196     Если (m_lu.coeffExistLower(row, col))
197       Объявляет — const double diag = m_lu.coeffDiag(col);
199       Объявляет — typename MatrixType::InnerLowerIterator lIt(m_lu, row);
200       Объявляет — typename MatrixType::InnerUpperIterator uIt(m_lu, col);
203       Объявляет — const Index offset = lIt.col() - uIt.row();
206       Объявляет — Index stop = offset > 0 ? col - lIt.col() : col - uIt.row();
209       Ветка препроцессора — #ifdef VECTORIZE
210         Объявляет — Map<VectorXd > rowVal(lIt.valuePtr() + (offset > 0 ? 0 : -offset), stop);
211         Объявляет — Map<VectorXd > colVal(uIt.valuePtr() + (offset > 0 ? offset : 0), stop);
214         Объявляет — Scalar newCoeff = m_lu.coeffLower(row, col) - rowVal.dot(colVal);
215         Ветка препроцессора — #else
216           Если (offset > 0)
217             Обновляет uIt операцией += с offset
218           Иначе
219             Обновляет lIt операцией += с -offset
220           Объявляет — Scalar newCoeff = m_lu.coeffLower(row, col);
222           Цикл — for (Index k = 0; k < stop; ++k)
223             Объявляет — const Scalar tmp = newCoeff;
224             Записывает в newCoeff значение tmp - lIt.value() * uIt.value()
225             Операция — ++lIt
226             Операция — ++uIt
230       Записывает в m_lu.coeffRefLower(row, col) значение newCoeff / diag
235   Объявляет — const Index col = row;
236   Объявляет — typename MatrixType::InnerUpperIterator uuIt(m_lu, col);
237   Цикл — for (Index rrow = uuIt.row(); rrow < col; rrow++)
239     Объявляет — typename MatrixType::InnerLowerIterator lIt(m_lu, rrow);
240     Объявляет — typename MatrixType::InnerUpperIterator uIt(m_lu, col);
241     Объявляет — const Index offset = lIt.col() - uIt.row();
243     Объявляет — Index stop = offset > 0 ? rrow - lIt.col() : rrow - uIt.row();
245     Ветка препроцессора — #ifdef VECTORIZE
246       Объявляет — Map<VectorXd > rowVal(lIt.valuePtr() + (offset > 0 ? 0 : -offset), stop);
247       Объявляет — Map<VectorXd > colVal(uIt.valuePtr() + (offset > 0 ? offset : 0), stop);
249       Объявляет — Scalar newCoeff = m_lu.coeffUpper(rrow, col) - rowVal.dot(colVal);
250       Ветка препроцессора — #else
251         Если (offset > 0)
252           Обновляет uIt операцией += с offset
253         Иначе
254           Обновляет lIt операцией += с -offset
255         Объявляет — Scalar newCoeff = m_lu.coeffUpper(rrow, col);
256         Цикл — for (Index k = 0; k < stop; ++k)
257           Объявляет — const Scalar tmp = newCoeff;
258           Записывает в newCoeff значение tmp - lIt.value() * uIt.value()
260           Операция — ++lIt
261           Операция — ++uIt
264     Записывает в m_lu.coeffRefUpper(rrow, col) значение newCoeff
269   Объявляет — typename MatrixType::InnerLowerIterator lIt(m_lu, row);
270   Объявляет — typename MatrixType::InnerUpperIterator uIt(m_lu, row);
272   Объявляет — const Index offset = lIt.col() - uIt.row();
275   Объявляет — Index stop = offset > 0 ? lIt.size() : uIt.size();
276   Ветка препроцессора — #ifdef VECTORIZE
277     Объявляет — Map<VectorXd > rowVal(lIt.valuePtr() + (offset > 0 ? 0 : -offset), stop);
278     Объявляет — Map<VectorXd > colVal(uIt.valuePtr() + (offset > 0 ? offset : 0), stop);
279     Объявляет — Scalar newCoeff = m_lu.coeffDiag(row) - rowVal.dot(colVal);
280     Ветка препроцессора — #else
281       Если (offset > 0)
282         Обновляет uIt операцией += с offset
283       Иначе
284         Обновляет lIt операцией += с -offset
285       Объявляет — Scalar newCoeff = m_lu.coeffDiag(row);
286       Цикл — for (Index k = 0; k < stop; ++k)
287         Объявляет — const Scalar tmp = newCoeff;
288         Записывает в newCoeff значение tmp - lIt.value() * uIt.value()
289         Операция — ++lIt
290         Операция — ++uIt
293   Записывает в m_lu.coeffRefDiag(row) значение newCoeff
```

<a id="sym-1805486"></a>

## Eigen::SkylineInplaceLU::solve

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineInplaceLU.h, строка 307 · function

```
bool Eigen::SkylineInplaceLU::solve(const MatrixBase<BDerived> & b,MatrixBase<XDerived> * x,const int transposed) const
```

AST · строки 307–348

```
308 Объявляет — const size_t rows = m_lu.rows();
309 Объявляет — const size_t cols = m_lu.cols();
312 Цикл — for (Index row = 0; row < rows; row++)
313   Записывает в x->coeffRef(row) значение b.coeff(row)
314   Объявляет — Scalar newVal = x->coeff(row);
315   Объявляет — typename MatrixType::InnerLowerIterator lIt(m_lu, row);
317   Объявляет — Index col = lIt.col();
318   Цикл с условием — while (lIt.col() < row)
320     Обновляет newVal операцией -= с x->coeff(col++) * lIt.value()
321     Операция — ++lIt
324   Записывает в x->coeffRef(row) значение newVal
328 Цикл — for (Index col = rows - 1; col > 0; col--)
329   Записывает в x->coeffRef(col) значение x->coeff(col) / m_lu.coeffDiag(col)
331   Объявляет — const Scalar x_col = x->coeff(col);
333   Объявляет — typename MatrixType::InnerUpperIterator uIt(m_lu, col);
334   Обновляет uIt операцией += с uIt.size()-1
337   Цикл с условием — while (uIt)
338     Обновляет x->coeffRef(uIt.row()) операцией -= с x_col * uIt.value()
340     Обновляет uIt операцией += с -1
345 Записывает в x->coeffRef(0) значение x->coeff(0) / m_lu.coeffDiag(0)
347 Возвращает true
```

<a id="sym-1805487"></a>

## Eigen::SkylineMatrix::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 74 · function

```
Index Eigen::SkylineMatrix::rows() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_outerSize, при ложном — m_innerSize.

AST · строки 74–76

```
75 Возвращает IsRowMajor ? m_outerSize : m_innerSize
```

<a id="sym-1805488"></a>

## Eigen::SkylineMatrix::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 78 · function

```
Index Eigen::SkylineMatrix::cols() const
```

Выбирает возвращаемое выражение по условию IsRowMajor. При истинном условии вычисляется m_innerSize, при ложном — m_outerSize.

AST · строки 78–80

```
79 Возвращает IsRowMajor ? m_innerSize : m_outerSize
```

<a id="sym-1805489"></a>

## Eigen::SkylineMatrix::innerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 82 · function

```
Index Eigen::SkylineMatrix::innerSize() const
```

AST · строки 82–84

```
83 Возвращает m_innerSize
```

<a id="sym-1805490"></a>

## Eigen::SkylineMatrix::outerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 86 · function

```
Index Eigen::SkylineMatrix::outerSize() const
```

AST · строки 86–88

```
87 Возвращает m_outerSize
```

<a id="sym-1805491"></a>

## Eigen::SkylineMatrix::upperNonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 90 · function

```
Index Eigen::SkylineMatrix::upperNonZeros() const
```

Возвращает результат m_data.upperSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает m_data.upperSize()
```

<a id="sym-1805492"></a>

## Eigen::SkylineMatrix::lowerNonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 94 · function

```
Index Eigen::SkylineMatrix::lowerNonZeros() const
```

Возвращает результат m_data.lowerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–96

```
95 Возвращает m_data.lowerSize()
```

<a id="sym-1805493"></a>

## Eigen::SkylineMatrix::upperNonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 98 · function

```
Index Eigen::SkylineMatrix::upperNonZeros(Index j) const
```

AST · строки 98–100

```
99 Возвращает m_colStartIndex[j + 1] - m_colStartIndex[j]
```

<a id="sym-1805494"></a>

## Eigen::SkylineMatrix::lowerNonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 102 · function

```
Index Eigen::SkylineMatrix::lowerNonZeros(Index j) const
```

AST · строки 102–104

```
103 Возвращает m_rowStartIndex[j + 1] - m_rowStartIndex[j]
```

<a id="sym-1805495"></a>

## Eigen::SkylineMatrix::_diagPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 106 · function

```
const Scalar * Eigen::SkylineMatrix::_diagPtr() const
```

AST · строки 106–108

```
107 Возвращает &m_data.diag(0)
```

<a id="sym-1805496"></a>

## Eigen::SkylineMatrix::_diagPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 110 · function

```
Scalar * Eigen::SkylineMatrix::_diagPtr()
```

AST · строки 110–112

```
111 Возвращает &m_data.diag(0)
```

<a id="sym-1805497"></a>

## Eigen::SkylineMatrix::_upperPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 114 · function

```
const Scalar * Eigen::SkylineMatrix::_upperPtr() const
```

AST · строки 114–116

```
115 Возвращает &m_data.upper(0)
```

<a id="sym-1805498"></a>

## Eigen::SkylineMatrix::_upperPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 118 · function

```
Scalar * Eigen::SkylineMatrix::_upperPtr()
```

AST · строки 118–120

```
119 Возвращает &m_data.upper(0)
```

<a id="sym-1805499"></a>

## Eigen::SkylineMatrix::_lowerPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 122 · function

```
const Scalar * Eigen::SkylineMatrix::_lowerPtr() const
```

AST · строки 122–124

```
123 Возвращает &m_data.lower(0)
```

<a id="sym-1805500"></a>

## Eigen::SkylineMatrix::_lowerPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 126 · function

```
Scalar * Eigen::SkylineMatrix::_lowerPtr()
```

AST · строки 126–128

```
127 Возвращает &m_data.lower(0)
```

<a id="sym-1805501"></a>

## Eigen::SkylineMatrix::_upperProfilePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 130 · function

```
const Index * Eigen::SkylineMatrix::_upperProfilePtr() const
```

AST · строки 130–132

```
131 Возвращает &m_data.upperProfile(0)
```

<a id="sym-1805502"></a>

## Eigen::SkylineMatrix::_upperProfilePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 134 · function

```
Index * Eigen::SkylineMatrix::_upperProfilePtr()
```

AST · строки 134–136

```
135 Возвращает &m_data.upperProfile(0)
```

<a id="sym-1805503"></a>

## Eigen::SkylineMatrix::_lowerProfilePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 138 · function

```
const Index * Eigen::SkylineMatrix::_lowerProfilePtr() const
```

AST · строки 138–140

```
139 Возвращает &m_data.lowerProfile(0)
```

<a id="sym-1805504"></a>

## Eigen::SkylineMatrix::_lowerProfilePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 142 · function

```
Index * Eigen::SkylineMatrix::_lowerProfilePtr()
```

AST · строки 142–144

```
143 Возвращает &m_data.lowerProfile(0)
```

<a id="sym-1805505"></a>

## Eigen::SkylineMatrix::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 146 · function

```
Scalar Eigen::SkylineMatrix::coeff(Index row,Index col) const
```

AST · строки 146–193

```
147 Объявляет — const Index outer = IsRowMajor ? row : col;
148 Объявляет — const Index inner = IsRowMajor ? col : row;
150 Вызывает eigen_assert(outer < outerSize())
151 Вызывает eigen_assert(inner < innerSize())
153 Если (outer == inner)
154   Возвращает this->m_data.diag(outer)
156 Если (IsRowMajor)
157   Если (inner > outer)
159     Объявляет — const Index minOuterIndex = inner - m_data.upperProfile(inner);
160     Если (outer >= minOuterIndex)
161       Возвращает this->m_data.upper(m_colStartIndex[inner] + outer - (inner - m_data.upperProfile(inner)))
162     Иначе
163       Возвращает Scalar(0)
165   Если (inner < outer)
167     Объявляет — const Index minInnerIndex = outer - m_data.lowerProfile(outer);
168     Если (inner >= minInnerIndex)
169       Возвращает this->m_data.lower(m_rowStartIndex[outer] + inner - (outer - m_data.lowerProfile(outer)))
170     Иначе
171       Возвращает Scalar(0)
173   Возвращает m_data.upper(m_colStartIndex[inner] + outer - inner)
174 Иначе
175   Если (outer > inner)
177     Объявляет — const Index maxOuterIndex = inner + m_data.upperProfile(inner);
178     Если (outer <= maxOuterIndex)
179       Возвращает this->m_data.upper(m_colStartIndex[inner] + (outer - inner))
180     Иначе
181       Возвращает Scalar(0)
183   Если (outer < inner)
185     Объявляет — const Index maxInnerIndex = outer + m_data.lowerProfile(outer);
187     Если (inner <= maxInnerIndex)
188       Возвращает this->m_data.lower(m_rowStartIndex[outer] + (inner - outer))
189     Иначе
190       Возвращает Scalar(0)
```

<a id="sym-1805506"></a>

## Eigen::SkylineMatrix::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 195 · function

```
Scalar & Eigen::SkylineMatrix::coeffRef(Index row,Index col)
```

Границы Ctags · строки 195–232

```
196 Объявляет — const Index outer = IsRowMajor ? row : col;
197 Объявляет — const Index inner = IsRowMajor ? col : row;
199 Вызывает eigen_assert(outer < outerSize())
200 Вызывает eigen_assert(inner < innerSize())
202 Если (outer == inner)
203   Возвращает this->m_data.diag(outer)
205 Если (IsRowMajor)
206   Если (col > row)
208     Объявляет — const Index minOuterIndex = inner - m_data.upperProfile(inner);
209     Вызывает eigen_assert(outer >= minOuterIndex && "You tried to access a coeff that does not exist in the storage")
210     Возвращает this->m_data.upper(m_colStartIndex[inner] + outer - (inner - m_data.upperProfile(inner)))
212   Если (col < row)
214     Объявляет — const Index minInnerIndex = outer - m_data.lowerProfile(outer);
215     Вызывает eigen_assert(inner >= minInnerIndex && "You tried to access a coeff that does not exist in the storage")
216     Возвращает this->m_data.lower(m_rowStartIndex[outer] + inner - (outer - m_data.lowerProfile(outer)))
218 Иначе
219   Если (outer > inner)
221     Объявляет — const Index maxOuterIndex = inner + m_data.upperProfile(inner);
222     Вызывает eigen_assert(outer <= maxOuterIndex && "You tried to access a coeff that does not exist in the storage")
223     Возвращает this->m_data.upper(m_colStartIndex[inner] + (outer - inner))
225   Если (outer < inner)
227     Объявляет — const Index maxInnerIndex = outer + m_data.lowerProfile(outer);
228     Вызывает eigen_assert(inner <= maxInnerIndex && "You tried to access a coeff that does not exist in the storage")
229     Возвращает this->m_data.lower(m_rowStartIndex[outer] + (inner - outer))
```

<a id="sym-1805507"></a>

## Eigen::SkylineMatrix::coeffDiag

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 234 · function

```
Scalar Eigen::SkylineMatrix::coeffDiag(Index idx) const
```

AST · строки 234–238

```
235 Вызывает eigen_assert(idx < outerSize())
236 Вызывает eigen_assert(idx < innerSize())
237 Возвращает this->m_data.diag(idx)
```

<a id="sym-1805508"></a>

## Eigen::SkylineMatrix::coeffLower

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 240 · function

```
Scalar Eigen::SkylineMatrix::coeffLower(Index row,Index col) const
```

AST · строки 240–262

```
241 Объявляет — const Index outer = IsRowMajor ? row : col;
242 Объявляет — const Index inner = IsRowMajor ? col : row;
244 Вызывает eigen_assert(outer < outerSize())
245 Вызывает eigen_assert(inner < innerSize())
246 Вызывает eigen_assert(inner != outer)
248 Если (IsRowMajor)
249   Объявляет — const Index minInnerIndex = outer - m_data.lowerProfile(outer);
250   Если (inner >= minInnerIndex)
251     Возвращает this->m_data.lower(m_rowStartIndex[outer] + inner - (outer - m_data.lowerProfile(outer)))
252   Иначе
253     Возвращает Scalar(0)
255 Иначе
256   Объявляет — const Index maxInnerIndex = outer + m_data.lowerProfile(outer);
257   Если (inner <= maxInnerIndex)
258     Возвращает this->m_data.lower(m_rowStartIndex[outer] + (inner - outer))
259   Иначе
260     Возвращает Scalar(0)
```

<a id="sym-1805509"></a>

## Eigen::SkylineMatrix::coeffUpper

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 264 · function

```
Scalar Eigen::SkylineMatrix::coeffUpper(Index row,Index col) const
```

AST · строки 264–285

```
265 Объявляет — const Index outer = IsRowMajor ? row : col;
266 Объявляет — const Index inner = IsRowMajor ? col : row;
268 Вызывает eigen_assert(outer < outerSize())
269 Вызывает eigen_assert(inner < innerSize())
270 Вызывает eigen_assert(inner != outer)
272 Если (IsRowMajor)
273   Объявляет — const Index minOuterIndex = inner - m_data.upperProfile(inner);
274   Если (outer >= minOuterIndex)
275     Возвращает this->m_data.upper(m_colStartIndex[inner] + outer - (inner - m_data.upperProfile(inner)))
276   Иначе
277     Возвращает Scalar(0)
278 Иначе
279   Объявляет — const Index maxOuterIndex = inner + m_data.upperProfile(inner);
280   Если (outer <= maxOuterIndex)
281     Возвращает this->m_data.upper(m_colStartIndex[inner] + (outer - inner))
282   Иначе
283     Возвращает Scalar(0)
```

<a id="sym-1805510"></a>

## Eigen::SkylineMatrix::coeffRefDiag

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 287 · function

```
Scalar & Eigen::SkylineMatrix::coeffRefDiag(Index idx)
```

Границы Ctags · строки 287–291

```
288 Вызывает eigen_assert(idx < outerSize())
289 Вызывает eigen_assert(idx < innerSize())
290 Возвращает this->m_data.diag(idx)
```

<a id="sym-1805511"></a>

## Eigen::SkylineMatrix::coeffRefLower

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 293 · function

```
Scalar & Eigen::SkylineMatrix::coeffRefLower(Index row,Index col)
```

Границы Ctags · строки 293–310

```
294 Объявляет — const Index outer = IsRowMajor ? row : col;
295 Объявляет — const Index inner = IsRowMajor ? col : row;
297 Вызывает eigen_assert(outer < outerSize())
298 Вызывает eigen_assert(inner < innerSize())
299 Вызывает eigen_assert(inner != outer)
301 Если (IsRowMajor)
302   Объявляет — const Index minInnerIndex = outer - m_data.lowerProfile(outer);
303   Вызывает eigen_assert(inner >= minInnerIndex && "You tried to access a coeff that does not exist in the storage")
304   Возвращает this->m_data.lower(m_rowStartIndex[outer] + inner - (outer - m_data.lowerProfile(outer)))
305 Иначе
306   Объявляет — const Index maxInnerIndex = outer + m_data.lowerProfile(outer);
307   Вызывает eigen_assert(inner <= maxInnerIndex && "You tried to access a coeff that does not exist in the storage")
308   Возвращает this->m_data.lower(m_rowStartIndex[outer] + (inner - outer))
```

<a id="sym-1805512"></a>

## Eigen::SkylineMatrix::coeffExistLower

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 312 · function

```
bool Eigen::SkylineMatrix::coeffExistLower(Index row,Index col)
```

AST · строки 312–327

```
313 Объявляет — const Index outer = IsRowMajor ? row : col;
314 Объявляет — const Index inner = IsRowMajor ? col : row;
316 Вызывает eigen_assert(outer < outerSize())
317 Вызывает eigen_assert(inner < innerSize())
318 Вызывает eigen_assert(inner != outer)
320 Если (IsRowMajor)
321   Объявляет — const Index minInnerIndex = outer - m_data.lowerProfile(outer);
322   Возвращает inner >= minInnerIndex
323 Иначе
324   Объявляет — const Index maxInnerIndex = outer + m_data.lowerProfile(outer);
325   Возвращает inner <= maxInnerIndex
```

<a id="sym-1805513"></a>

## Eigen::SkylineMatrix::coeffRefUpper

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 329 · function

```
Scalar & Eigen::SkylineMatrix::coeffRefUpper(Index row,Index col)
```

Границы Ctags · строки 329–346

```
330 Объявляет — const Index outer = IsRowMajor ? row : col;
331 Объявляет — const Index inner = IsRowMajor ? col : row;
333 Вызывает eigen_assert(outer < outerSize())
334 Вызывает eigen_assert(inner < innerSize())
335 Вызывает eigen_assert(inner != outer)
337 Если (IsRowMajor)
338   Объявляет — const Index minOuterIndex = inner - m_data.upperProfile(inner);
339   Вызывает eigen_assert(outer >= minOuterIndex && "You tried to access a coeff that does not exist in the storage")
340   Возвращает this->m_data.upper(m_colStartIndex[inner] + outer - (inner - m_data.upperProfile(inner)))
341 Иначе
342   Объявляет — const Index maxOuterIndex = inner + m_data.upperProfile(inner);
343   Вызывает eigen_assert(outer <= maxOuterIndex && "You tried to access a coeff that does not exist in the storage")
344   Возвращает this->m_data.upper(m_colStartIndex[inner] + (outer - inner))
```

<a id="sym-1805514"></a>

## Eigen::SkylineMatrix::coeffExistUpper

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 348 · function

```
bool Eigen::SkylineMatrix::coeffExistUpper(Index row,Index col)
```

AST · строки 348–363

```
349 Объявляет — const Index outer = IsRowMajor ? row : col;
350 Объявляет — const Index inner = IsRowMajor ? col : row;
352 Вызывает eigen_assert(outer < outerSize())
353 Вызывает eigen_assert(inner < innerSize())
354 Вызывает eigen_assert(inner != outer)
356 Если (IsRowMajor)
357   Объявляет — const Index minOuterIndex = inner - m_data.upperProfile(inner);
358   Возвращает outer >= minOuterIndex
359 Иначе
360   Объявляет — const Index maxOuterIndex = inner + m_data.upperProfile(inner);
361   Возвращает outer <= maxOuterIndex
```

<a id="sym-1805515"></a>

## Eigen::SkylineMatrix::setZero

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 376 · function

```
void Eigen::SkylineMatrix::setZero()
```

AST · строки 376–380

```
377 Вызывает m_data.clear()
378 Вызывает memset(m_colStartIndex, 0, (m_outerSize + 1) * sizeof (Index))
379 Вызывает memset(m_rowStartIndex, 0, (m_outerSize + 1) * sizeof (Index))
```

<a id="sym-1805516"></a>

## Eigen::SkylineMatrix::nonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 383 · function

```
Index Eigen::SkylineMatrix::nonZeros() const
```

AST · строки 383–385

```
384 Возвращает m_data.diagSize() + m_data.upperSize() + m_data.lowerSize()
```

<a id="sym-1805517"></a>

## Eigen::SkylineMatrix::reserve

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 388 · function

```
void Eigen::SkylineMatrix::reserve(Index reserveSize,Index reserveUpperSize,Index reserveLowerSize)
```

Передаёт управление m_data.reserve с аргументами reserveSize, reserveUpperSize, reserveLowerSize. Сам вызов записан как отдельная инструкция.

AST · строки 388–390

```
389 Вызывает m_data.reserve(reserveSize, reserveUpperSize, reserveLowerSize)
```

<a id="sym-1805518"></a>

## Eigen::SkylineMatrix::insert

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 400 · function

```
EIGEN_DONT_INLINE Scalar & Eigen::SkylineMatrix::insert(Index row,Index col)
```

Границы Ctags · строки 400–530

```
401 Объявляет — const Index outer = IsRowMajor ? row : col;
402 Объявляет — const Index inner = IsRowMajor ? col : row;
404 Вызывает eigen_assert(outer < outerSize())
405 Вызывает eigen_assert(inner < innerSize())
407 Если (outer == inner)
408   Возвращает m_data.diag(col)
410 Если (IsRowMajor)
411   Если (outer < inner)
413     Объявляет — Index minOuterIndex = 0;
414     Записывает в minOuterIndex значение inner - m_data.upperProfile(inner)
416     Если (outer < minOuterIndex)
418       Объявляет — const Index previousProfile = m_data.upperProfile(inner);
420       Записывает в m_data.upperProfile(inner) значение inner - outer
423       Объявляет — const Index bandIncrement = m_data.upperProfile(inner) - previousProfile;
425       Объявляет — const Index stop = m_colStartIndex[cols()];
426       Объявляет — const Index start = m_colStartIndex[inner];
429       Цикл — for (Index innerIdx = stop; innerIdx >= start; innerIdx--)
430         Записывает в m_data.upper(innerIdx + bandIncrement) значение m_data.upper(innerIdx)
433       Цикл — for (Index innerIdx = cols(); innerIdx > inner; innerIdx--)
434         Обновляет m_colStartIndex[innerIdx] операцией += с bandIncrement
438       Вызывает memset(this->_upperPtr() + start, 0, (bandIncrement - 1) * sizeof (Scalar))
440       Возвращает m_data.upper(m_colStartIndex[inner])
441     Иначе
442       Возвращает m_data.upper(m_colStartIndex[inner] + outer - (inner - m_data.upperProfile(inner)))
446   Если (outer > inner)
448     Объявляет — const Index minInnerIndex = outer - m_data.lowerProfile(outer);
449     Если (inner < minInnerIndex)
451       Объявляет — const Index previousProfile = m_data.lowerProfile(outer);
452       Записывает в m_data.lowerProfile(outer) значение outer - inner
454       Объявляет — const Index bandIncrement = m_data.lowerProfile(outer) - previousProfile;
456       Объявляет — const Index stop = m_rowStartIndex[rows()];
457       Объявляет — const Index start = m_rowStartIndex[outer];
460       Цикл — for (Index innerIdx = stop; innerIdx >= start; innerIdx--)
461         Записывает в m_data.lower(innerIdx + bandIncrement) значение m_data.lower(innerIdx)
464       Цикл — for (Index innerIdx = rows(); innerIdx > outer; innerIdx--)
465         Обновляет m_rowStartIndex[innerIdx] операцией += с bandIncrement
469       Вызывает memset(this->_lowerPtr() + start, 0, (bandIncrement - 1) * sizeof (Scalar))
470       Возвращает m_data.lower(m_rowStartIndex[outer])
471     Иначе
472       Возвращает m_data.lower(m_rowStartIndex[outer] + inner - (outer - m_data.lowerProfile(outer)))
475 Иначе
476   Если (outer > inner)
478     Объявляет — const Index maxOuterIndex = inner + m_data.upperProfile(inner);
479     Если (outer > maxOuterIndex)
481       Объявляет — const Index previousProfile = m_data.upperProfile(inner);
482       Записывает в m_data.upperProfile(inner) значение outer - inner
484       Объявляет — const Index bandIncrement = m_data.upperProfile(inner) - previousProfile;
486       Объявляет — const Index stop = m_rowStartIndex[rows()];
487       Объявляет — const Index start = m_rowStartIndex[inner + 1];
489       Цикл — for (Index innerIdx = stop; innerIdx >= start; innerIdx--)
490         Записывает в m_data.upper(innerIdx + bandIncrement) значение m_data.upper(innerIdx)
493       Цикл — for (Index innerIdx = inner + 1; innerIdx < outerSize() + 1; innerIdx++)
494         Обновляет m_rowStartIndex[innerIdx] операцией += с bandIncrement
496       Вызывает memset(this->_upperPtr() + m_rowStartIndex[inner] + previousProfile + 1, 0, (bandIncrement - 1) * sizeof (Scalar))
497       Возвращает m_data.upper(m_rowStartIndex[inner] + m_data.upperProfile(inner))
498     Иначе
499       Возвращает m_data.upper(m_rowStartIndex[inner] + (outer - inner))
503   Если (outer < inner)
505     Объявляет — const Index maxInnerIndex = outer + m_data.lowerProfile(outer);
506     Если (inner > maxInnerIndex)
508       Объявляет — const Index previousProfile = m_data.lowerProfile(outer);
509       Записывает в m_data.lowerProfile(outer) значение inner - outer
511       Объявляет — const Index bandIncrement = m_data.lowerProfile(outer) - previousProfile;
513       Объявляет — const Index stop = m_colStartIndex[cols()];
514       Объявляет — const Index start = m_colStartIndex[outer + 1];
516       Цикл — for (Index innerIdx = stop; innerIdx >= start; innerIdx--)
517         Записывает в m_data.lower(innerIdx + bandIncrement) значение m_data.lower(innerIdx)
520       Цикл — for (Index innerIdx = outer + 1; innerIdx < outerSize() + 1; innerIdx++)
521         Обновляет m_colStartIndex[innerIdx] операцией += с bandIncrement
523       Вызывает memset(this->_lowerPtr() + m_colStartIndex[outer] + previousProfile + 1, 0, (bandIncrement - 1) * sizeof (Scalar))
524       Возвращает m_data.lower(m_colStartIndex[outer] + m_data.lowerProfile(outer))
525     Иначе
526       Возвращает m_data.lower(m_colStartIndex[outer] + (inner - outer))
```

<a id="sym-1805519"></a>

## Eigen::SkylineMatrix::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 534 · function

```
void Eigen::SkylineMatrix::finalize()
```

AST · строки 534–575

```
535 Если (IsRowMajor)
536   Если (rows() > cols())
537     Вызывает m_data.resize(cols(), cols(), rows(), m_colStartIndex[cols()] + 1, m_rowStartIndex[rows()] + 1)
538   Иначе
539     Вызывает m_data.resize(rows(), cols(), rows(), m_colStartIndex[cols()] + 1, m_rowStartIndex[rows()] + 1)
569 Иначе
570   Если (rows() > cols())
571     Вызывает m_data.resize(cols(), rows(), cols(), m_rowStartIndex[cols()] + 1, m_colStartIndex[cols()] + 1)
572   Иначе
573     Вызывает m_data.resize(rows(), rows(), cols(), m_rowStartIndex[rows()] + 1, m_colStartIndex[rows()] + 1)
```

<a id="sym-1805520"></a>

## Eigen::SkylineMatrix::squeeze

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 577 · function

```
void Eigen::SkylineMatrix::squeeze()
```

AST · строки 577–580

```
578 Вызывает finalize()
579 Вызывает m_data.squeeze()
```

<a id="sym-1805521"></a>

## Eigen::SkylineMatrix::prune

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 582 · function

```
void Eigen::SkylineMatrix::prune(Scalar reference,RealScalar epsilon=dummy_precision<RealScalar> ())
```

AST · строки 582–584

```
582 Пустое тело функции.
```

<a id="sym-1805522"></a>

## Eigen::SkylineMatrix::resize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 589 · function

```
void Eigen::SkylineMatrix::resize(size_t rows,size_t cols)
```

AST · строки 589–624

```
590 Объявляет — const Index diagSize = rows > cols ? cols : rows;
591 Записывает в m_innerSize значение IsRowMajor ? cols : rows
593 Вызывает eigen_assert(rows == cols && "Skyline matrix must be square matrix")
595 Если (diagSize % 2)
596   Объявляет — const Index k = (diagSize - 1) / 2;
598   Вызывает m_data.resize(diagSize, IsRowMajor ? cols : rows, IsRowMajor ? rows : cols, 2 * k * k + k + 1, 2 * k * k + k + 1)
602 Иначе
604   Объявляет — const Index k = diagSize / 2;
605   Вызывает m_data.resize(diagSize, IsRowMajor ? cols : rows, IsRowMajor ? rows : cols, 2 * k * k - k + 1, 2 * k * k - k + 1)
610 Если (m_colStartIndex && m_rowStartIndex)
611   Операция — delete[] m_colStartIndex
612   Операция — delete[] m_rowStartIndex
614 Записывает в m_colStartIndex значение new Index [cols + 1]
615 Записывает в m_rowStartIndex значение new Index [rows + 1]
616 Записывает в m_outerSize значение diagSize
618 Вызывает m_data.reset()
619 Вызывает m_data.clear()
621 Записывает в m_outerSize значение diagSize
622 Вызывает memset(m_colStartIndex, 0, (cols + 1) * sizeof (Index))
623 Вызывает memset(m_rowStartIndex, 0, (rows + 1) * sizeof (Index))
```

<a id="sym-1805523"></a>

## Eigen::SkylineMatrix::resizeNonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 626 · function

```
void Eigen::SkylineMatrix::resizeNonZeros(Index size)
```

Передаёт управление m_data.resize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 626–628

```
627 Вызывает m_data.resize(size)
```

<a id="sym-1805524"></a>

## Eigen::SkylineMatrix::SkylineMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 630 · function

```
Eigen::SkylineMatrix::SkylineMatrix()
```

AST · строки 630–633

```
631 Инициализирует — : m_outerSize(-1), m_innerSize(0), m_colStartIndex(0), m_rowStartIndex(0)
632 Вызывает resize(0, 0)
```

<a id="sym-1805525"></a>

## Eigen::SkylineMatrix::SkylineMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 635 · function

```
Eigen::SkylineMatrix::SkylineMatrix(size_t rows,size_t cols)
```

AST · строки 635–638

```
636 Инициализирует — : m_outerSize(0), m_innerSize(0), m_colStartIndex(0), m_rowStartIndex(0)
637 Вызывает resize(rows, cols)
```

<a id="sym-1805526"></a>

## Eigen::SkylineMatrix::SkylineMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 641 · function

```
Eigen::SkylineMatrix::SkylineMatrix(const SkylineMatrixBase<OtherDerived> & other)
```

AST · строки 641–644

```
642 Инициализирует — : m_outerSize(0), m_innerSize(0), m_colStartIndex(0), m_rowStartIndex(0)
643 Записывает в *this значение other.derived()
```

<a id="sym-1805527"></a>

## Eigen::SkylineMatrix::SkylineMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 646 · function

```
Eigen::SkylineMatrix::SkylineMatrix(const SkylineMatrix & other)
```

AST · строки 646–649

```
647 Инициализирует — : Base(), m_outerSize(0), m_innerSize(0), m_colStartIndex(0), m_rowStartIndex(0)
648 Записывает в *this значение other.derived()
```

<a id="sym-1805528"></a>

## Eigen::SkylineMatrix::swap

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 651 · function

```
void Eigen::SkylineMatrix::swap(SkylineMatrix & other)
```

AST · строки 651–658

```
653 Вызывает std::swap(m_colStartIndex, other.m_colStartIndex)
654 Вызывает std::swap(m_rowStartIndex, other.m_rowStartIndex)
655 Вызывает std::swap(m_innerSize, other.m_innerSize)
656 Вызывает std::swap(m_outerSize, other.m_outerSize)
657 Вызывает m_data.swap(other.m_data)
```

<a id="sym-1805529"></a>

## Eigen::SkylineMatrix::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 660 · function

```
SkylineMatrix & Eigen::SkylineMatrix::operator =(const SkylineMatrix & other)
```

Границы Ctags · строки 660–671

```
661 Операция — std::cout << "SkylineMatrix& operator=(const SkylineMatrix& other)\n"
662 Если (other.isRValue())
663   Вызывает swap(other.const_cast_derived())
664 Иначе
665   Вызывает resize(other.rows(), other.cols())
666   Вызывает memcpy(m_colStartIndex, other.m_colStartIndex, (m_outerSize + 1) * sizeof (Index))
667   Вызывает memcpy(m_rowStartIndex, other.m_rowStartIndex, (m_outerSize + 1) * sizeof (Index))
668   Записывает в m_data значение other.m_data
670 Возвращает *this
```

<a id="sym-1805530"></a>

## Eigen::SkylineMatrix::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 674 · function

```
SkylineMatrix & Eigen::SkylineMatrix::operator =(const SkylineMatrixBase<OtherDerived> & other)
```

Границы Ctags · строки 674–683

```
675 Объявляет — const bool needToTranspose = (Flags & RowMajorBit) != (OtherDerived::Flags & RowMajorBit);
676 Если (needToTranspose)
679 Иначе
681   Возвращает SkylineMatrixBase<SkylineMatrix>::operator=(other.derived())
```

<a id="sym-1805531"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 685 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const SkylineMatrix & m)
```

Границы Ctags с фрагментами · строки 685–722

```
687 Вызывает EIGEN_DBG_SKYLINE( std::cout << "upper elements : " << std::endl
689 Цикл — for (Index i = 0; i < m.m_data.upperSize(); i++)
690   Операция — std::cout << m.m_data.upper(i) << "\t"
691 Операция — std::cout << std::endl
692 Операция — std::cout << "upper profile : " << std::endl
693 Цикл — for (Index i = 0; i < m.m_data.upperProfileSize(); i++)
694   Операция — std::cout << m.m_data.upperProfile(i) << "\t"
695 Операция — std::cout << std::endl
696 Операция — std::cout << "lower startIdx : " << std::endl
697 Цикл — for (Index i = 0; i < m.m_data.upperProfileSize(); i++)
698   Операция — std::cout << (IsRowMajor ? m.m_colStartIndex[i] : m.m_rowStartIndex[i]) << "\t"
699 Операция — std::cout << std::endl
702 Операция — std::cout << "lower elements : " << std::endl
703 Цикл — for (Index i = 0; i < m.m_data.lowerSize(); i++)
704   Операция — std::cout << m.m_data.lower(i) << "\t"
705 Операция — std::cout << std::endl
706 Операция — std::cout << "lower profile : " << std::endl
707 Цикл — for (Index i = 0; i < m.m_data.lowerProfileSize(); i++)
708   Операция — std::cout << m.m_data.lowerProfile(i) << "\t"
709 Операция — std::cout << std::endl
710 Операция — std::cout << "lower startIdx : " << std::endl
711 Цикл — for (Index i = 0; i < m.m_data.lowerProfileSize(); i++)
712   Операция — std::cout << (IsRowMajor ? m.m_rowStartIndex[i] : m.m_colStartIndex[i]) << "\t"
713 Операция — std::cout << std::endl
714 Фрагмент с неоднозначным синтаксисом — )
714 Операция — ;
715 Цикл — for (Index rowIdx = 0; rowIdx < m.rows(); rowIdx++)
716   Цикл — for (Index colIdx = 0; colIdx < m.cols(); colIdx++)
717     Операция — s << m.coeff(rowIdx, colIdx) << "\t"
719   Операция — s << std::endl
721 Возвращает s
```

<a id="sym-1805532"></a>

## Eigen::SkylineMatrix::~SkylineMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 725 · function

```
Eigen::SkylineMatrix::~SkylineMatrix()
```

AST · строки 725–728

```
726 Операция — delete[] m_colStartIndex
727 Операция — delete[] m_rowStartIndex
```

<a id="sym-1805533"></a>

## Eigen::SkylineMatrix::sum

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 731 · prototype

```
Scalar Eigen::SkylineMatrix::sum() const
```

Комментарий исходника

```
Overloaded for performance
```

<a id="sym-1805534"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::InnerUpperIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 738 · function

```
Eigen::SkylineMatrix::InnerUpperIterator::InnerUpperIterator(const SkylineMatrix & mat,Index outer)
```

AST · строки 738–743

```
739 Инициализирует — : m_matrix(mat), m_outer(outer), m_id(_Options == RowMajor ? mat.m_colStartIndex[outer] : mat.m_rowStartIndex[outer] + 1), m_start(m_id), m_end(_Options == RowMajor ? mat.m_colStartIndex[outer + 1] : mat.m_rowStartIndex[outer + 1] + 1)
742 Пустое тело функции.
```

<a id="sym-1805535"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 745 · function

```
InnerUpperIterator & Eigen::SkylineMatrix::InnerUpperIterator::operator ++()
```

Границы Ctags · строки 745–748

```
746 Операция — m_id++
747 Возвращает *this
```

<a id="sym-1805536"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 750 · function

```
InnerUpperIterator & Eigen::SkylineMatrix::InnerUpperIterator::operator +=(Index shift)
```

Границы Ctags · строки 750–753

```
751 Обновляет m_id операцией += с shift
752 Возвращает *this
```

<a id="sym-1805537"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::value

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 755 · function

```
Scalar Eigen::SkylineMatrix::InnerUpperIterator::value() const
```

Возвращает результат m_matrix.m_data.upper с аргументами m_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–757

```
756 Возвращает m_matrix.m_data.upper(m_id)
```

<a id="sym-1805538"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::valuePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 759 · function

```
Scalar * Eigen::SkylineMatrix::InnerUpperIterator::valuePtr()
```

AST · строки 759–761

```
760 Возвращает const_cast<Scalar*> (&(m_matrix.m_data.upper(m_id)))
```

<a id="sym-1805539"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::valueRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 763 · function

```
Scalar & Eigen::SkylineMatrix::InnerUpperIterator::valueRef()
```

Границы Ctags · строки 763–765

```
764 Возвращает const_cast<Scalar&> (m_matrix.m_data.upper(m_id))
```

<a id="sym-1805540"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::index

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 767 · function

```
Index Eigen::SkylineMatrix::InnerUpperIterator::index() const
```

AST · строки 767–770

```
768 Возвращает IsRowMajor ? m_outer - m_matrix.m_data.upperProfile(m_outer) + (m_id - m_start) : m_outer + (m_id - m_start) + 1
```

<a id="sym-1805541"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::row

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 772 · function

```
Index Eigen::SkylineMatrix::InnerUpperIterator::row() const
```

AST · строки 772–774

```
773 Возвращает IsRowMajor ? index() : m_outer
```

<a id="sym-1805542"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::col

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 776 · function

```
Index Eigen::SkylineMatrix::InnerUpperIterator::col() const
```

AST · строки 776–778

```
777 Возвращает IsRowMajor ? m_outer : index()
```

<a id="sym-1805543"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::size

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 780 · function

```
size_t Eigen::SkylineMatrix::InnerUpperIterator::size() const
```

Возвращает результат m_matrix.m_data.upperProfile с аргументами m_outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–782

```
781 Возвращает m_matrix.m_data.upperProfile(m_outer)
```

<a id="sym-1805544"></a>

## Eigen::SkylineMatrix::InnerUpperIterator::operator bool

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 784 · function

```
Eigen::SkylineMatrix::InnerUpperIterator::operator bool() const
```

Границы Ctags · строки 784–786

```
785 Возвращает (m_id < m_end) && (m_id >= m_start)
```

<a id="sym-1805545"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::InnerLowerIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 800 · function

```
Eigen::SkylineMatrix::InnerLowerIterator::InnerLowerIterator(const SkylineMatrix & mat,Index outer)
```

AST · строки 800–806

```
801 Инициализирует — : m_matrix(mat), m_outer(outer), m_id(_Options == RowMajor ? mat.m_rowStartIndex[outer] : mat.m_colStartIndex[outer] + 1), m_start(m_id), m_end(_Options == RowMajor ? mat.m_rowStartIndex[outer + 1] : mat.m_colStartIndex[outer + 1] + 1)
805 Пустое тело функции.
```

<a id="sym-1805546"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 808 · function

```
InnerLowerIterator & Eigen::SkylineMatrix::InnerLowerIterator::operator ++()
```

Границы Ctags · строки 808–811

```
809 Операция — m_id++
810 Возвращает *this
```

<a id="sym-1805547"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::operator +=

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 813 · function

```
InnerLowerIterator & Eigen::SkylineMatrix::InnerLowerIterator::operator +=(Index shift)
```

Границы Ctags · строки 813–816

```
814 Обновляет m_id операцией += с shift
815 Возвращает *this
```

<a id="sym-1805548"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::value

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 818 · function

```
Scalar Eigen::SkylineMatrix::InnerLowerIterator::value() const
```

Возвращает результат m_matrix.m_data.lower с аргументами m_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–820

```
819 Возвращает m_matrix.m_data.lower(m_id)
```

<a id="sym-1805549"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::valuePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 822 · function

```
Scalar * Eigen::SkylineMatrix::InnerLowerIterator::valuePtr()
```

AST · строки 822–824

```
823 Возвращает const_cast<Scalar*> (&(m_matrix.m_data.lower(m_id)))
```

<a id="sym-1805550"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::valueRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 826 · function

```
Scalar & Eigen::SkylineMatrix::InnerLowerIterator::valueRef()
```

Границы Ctags · строки 826–828

```
827 Возвращает const_cast<Scalar&> (m_matrix.m_data.lower(m_id))
```

<a id="sym-1805551"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::index

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 830 · function

```
Index Eigen::SkylineMatrix::InnerLowerIterator::index() const
```

AST · строки 830–834

```
831 Возвращает IsRowMajor ? m_outer - m_matrix.m_data.lowerProfile(m_outer) + (m_id - m_start) : m_outer + (m_id - m_start) + 1
833 Операция — ;
```

<a id="sym-1805552"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::row

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 836 · function

```
Index Eigen::SkylineMatrix::InnerLowerIterator::row() const
```

AST · строки 836–838

```
837 Возвращает IsRowMajor ? m_outer : index()
```

<a id="sym-1805553"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::col

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 840 · function

```
Index Eigen::SkylineMatrix::InnerLowerIterator::col() const
```

AST · строки 840–842

```
841 Возвращает IsRowMajor ? index() : m_outer
```

<a id="sym-1805554"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::size

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 844 · function

```
size_t Eigen::SkylineMatrix::InnerLowerIterator::size() const
```

Возвращает результат m_matrix.m_data.lowerProfile с аргументами m_outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–846

```
845 Возвращает m_matrix.m_data.lowerProfile(m_outer)
```

<a id="sym-1805555"></a>

## Eigen::SkylineMatrix::InnerLowerIterator::operator bool

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrix.h, строка 848 · function

```
Eigen::SkylineMatrix::InnerLowerIterator::operator bool() const
```

Границы Ctags · строки 848–850

```
849 Возвращает (m_id < m_end) && (m_id >= m_start)
```

<a id="sym-1805556"></a>

## Eigen::SkylineMatrixBase::derived

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 91 · function

```
const Derived & Eigen::SkylineMatrixBase::derived() const
```

Границы Ctags · строки 91–93

```
92 Возвращает *static_cast<const Derived*> (this)
```

<a id="sym-1805557"></a>

## Eigen::SkylineMatrixBase::derived

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 95 · function

```
Derived & Eigen::SkylineMatrixBase::derived()
```

Границы Ctags · строки 95–97

```
96 Возвращает *static_cast<Derived*> (this)
```

<a id="sym-1805558"></a>

## Eigen::SkylineMatrixBase::const_cast_derived

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 99 · function

```
Derived & Eigen::SkylineMatrixBase::const_cast_derived() const
```

Границы Ctags · строки 99–101

```
100 Возвращает *static_cast<Derived*> (const_cast<SkylineMatrixBase*> (this))
```

<a id="sym-1805559"></a>

## Eigen::SkylineMatrixBase::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 105 · function

```
EIGEN_CONSTEXPR Index Eigen::SkylineMatrixBase::rows() const
```

Границы Ctags · строки 105–107

```
106 Возвращает derived().rows()
```

<a id="sym-1805560"></a>

## Eigen::SkylineMatrixBase::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 110 · function

```
EIGEN_CONSTEXPR Index Eigen::SkylineMatrixBase::cols() const
```

Границы Ctags · строки 110–112

```
111 Возвращает derived().cols()
```

<a id="sym-1805561"></a>

## Eigen::SkylineMatrixBase::size

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 116 · function

```
EIGEN_CONSTEXPR Index Eigen::SkylineMatrixBase::size() const
```

Границы Ctags · строки 116–118

```
117 Возвращает rows() * cols()
```

<a id="sym-1805562"></a>

## Eigen::SkylineMatrixBase::nonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 122 · function

```
Index Eigen::SkylineMatrixBase::nonZeros() const
```

AST · строки 122–124

```
123 Возвращает derived().nonZeros()
```

<a id="sym-1805563"></a>

## Eigen::SkylineMatrixBase::outerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 128 · function

```
Index Eigen::SkylineMatrixBase::outerSize() const
```

AST · строки 128–130

```
129 Возвращает (int(Flags) & RowMajorBit) ? this->rows() : this->cols()
```

<a id="sym-1805564"></a>

## Eigen::SkylineMatrixBase::innerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 134 · function

```
Index Eigen::SkylineMatrixBase::innerSize() const
```

AST · строки 134–136

```
135 Возвращает (int(Flags) & RowMajorBit) ? this->cols() : this->rows()
```

<a id="sym-1805565"></a>

## Eigen::SkylineMatrixBase::isRValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 138 · function

```
bool Eigen::SkylineMatrixBase::isRValue() const
```

AST · строки 138–140

```
139 Возвращает m_isRValue
```

<a id="sym-1805566"></a>

## Eigen::SkylineMatrixBase::markAsRValue

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 142 · function

```
Derived & Eigen::SkylineMatrixBase::markAsRValue()
```

Границы Ctags · строки 142–145

```
143 Записывает в m_isRValue значение true
144 Возвращает derived()
```

<a id="sym-1805567"></a>

## Eigen::SkylineMatrixBase::SkylineMatrixBase

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 147 · function

```
Eigen::SkylineMatrixBase::SkylineMatrixBase()
```

AST · строки 147–149

```
147 Инициализирует — : m_isRValue(false)
147 Пустое тело функции.
```

<a id="sym-1805568"></a>

## Eigen::SkylineMatrixBase::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 151 · function

```
Derived & Eigen::SkylineMatrixBase::operator =(const Derived & other)
```

Границы Ctags · строки 151–154

```
152 Вызывает this->operator=<Derived > (other)
153 Возвращает derived()
```

<a id="sym-1805569"></a>

## Eigen::SkylineMatrixBase::assignGeneric

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 157 · function

```
void Eigen::SkylineMatrixBase::assignGeneric(const OtherDerived & other)
```

AST · строки 157–165

```
158 Вызывает derived().resize(other.rows(), other.cols())
159 Цикл — for (Index row = 0; row < rows(); row++)
160   Цикл — for (Index col = 0; col < cols(); col++)
161     Если (other.coeff(row, col) != Scalar(0))
162       Записывает в derived().insert(row, col) значение other.coeff(row, col)
164 Вызывает derived().finalize()
```

<a id="sym-1805570"></a>

## Eigen::SkylineMatrixBase::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 168 · function

```
Derived & Eigen::SkylineMatrixBase::operator =(const SkylineMatrixBase<OtherDerived> & other)
```

Границы Ctags · строки 168–170

```
168 Пустое тело функции.
```

<a id="sym-1805571"></a>

## Eigen::SkylineMatrixBase::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 173 · prototype

```
Derived & Eigen::SkylineMatrixBase::operator =(const SkylineProduct<Lhs,Rhs,SkylineTimeSkylineProduct> & product)
```

Реализация для этой записи пока не установлена.

<a id="sym-1805572"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 175 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const SkylineMatrixBase & m)
```

Границы Ctags · строки 175–178

```
176 Операция — s << m.derived()
177 Возвращает s
```

<a id="sym-1805573"></a>

## Eigen::SkylineMatrixBase::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 182 · prototype

```
const typename SkylineProductReturnType<Derived,OtherDerived>::Type Eigen::SkylineMatrixBase::operator *(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1805574"></a>

## Eigen::SkylineMatrixBase::evalTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 186 · function

```
void Eigen::SkylineMatrixBase::evalTo(MatrixBase<DenseDerived> & dst) const
```

AST · строки 186–191

```
187 Вызывает dst.setZero()
188 Цикл — for (Index i = 0; i < rows(); i++)
189   Цикл — for (Index j = 0; j < rows(); j++)
190     Записывает в dst(i, j) значение derived().coeff(i, j)
```

<a id="sym-1805575"></a>

## Eigen::SkylineMatrixBase::toDense

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 193 · function

```
Matrix<Scalar,RowsAtCompileTime,ColsAtCompileTime> Eigen::SkylineMatrixBase::toDense() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает derived()
```

<a id="sym-1805576"></a>

## Eigen::SkylineMatrixBase::eval

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineMatrixBase.h, строка 202 · function

```
EIGEN_STRONG_INLINE const typename internal::eval<Derived,IsSkyline>::type Eigen::SkylineMatrixBase::eval() const
```

AST с фрагментами · строки 202–204

```
203 Возвращает typename internal::eval<Derived>::type(derived())
```

<a id="sym-1805577"></a>

## Eigen::internal::SkylineProduct::SkylineProduct

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 76 · function

```
EIGEN_STRONG_INLINE Eigen::internal::SkylineProduct::SkylineProduct(const Lhs & lhs,const Rhs & rhs)
```

Границы Ctags с фрагментами · строки 76–95

```
78 Вызывает eigen_assert(lhs.cols() == rhs.rows())
80 Операция — enum { ProductIsValid = _LhsNested::ColsAtCompileTime == Dynamic || _RhsNested::RowsAtCompileTime == Dynamic || int(_LhsNested::ColsAtCompileTime) == int(_RhsNested::RowsAtCompileTime), AreVectors = _LhsNested::IsVectorAtCompileTime && _RhsNested::IsVectorAtCompileTime, SameSizes = EIGEN_PREDICATE_SAME_MATRIX_SIZE(_LhsNested, _RhsNested) }
90 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || !(AreVectors && SameSizes), INVALID_VECTOR_VECTOR_PRODUCT__IF_YOU_WANTED_A_DOT_OR_COEFF_WISE_PRODUCT_YOU_MUST_USE_THE_EXPLICIT_FUNCTIONS)
92 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || !(SameSizes && !AreVectors), INVALID_MATRIX_PRODUCT__IF_YOU_WANTED_A_COEFF_WISE_PRODUCT_YOU_MUST_USE_THE_EXPLICIT_FUNCTION)
94 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || SameSizes, INVALID_MATRIX_PRODUCT)
```

<a id="sym-1805578"></a>

## Eigen::internal::SkylineProduct::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 97 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::SkylineProduct::rows() const
```

Возвращает результат m_lhs.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает m_lhs.rows()
```

<a id="sym-1805579"></a>

## Eigen::internal::SkylineProduct::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 101 · function

```
EIGEN_STRONG_INLINE Index Eigen::internal::SkylineProduct::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает m_rhs.cols()
```

<a id="sym-1805580"></a>

## Eigen::internal::SkylineProduct::lhs

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 105 · function

```
EIGEN_STRONG_INLINE const _LhsNested & Eigen::internal::SkylineProduct::lhs() const
```

Границы Ctags · строки 105–107

```
106 Возвращает m_lhs
```

<a id="sym-1805581"></a>

## Eigen::internal::SkylineProduct::rhs

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 109 · function

```
EIGEN_STRONG_INLINE const _RhsNested & Eigen::internal::SkylineProduct::rhs() const
```

Границы Ctags · строки 109–111

```
110 Возвращает m_rhs
```

<a id="sym-1805582"></a>

## Eigen::internal::skyline_row_major_time_dense_product

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 122 · function

```
EIGEN_DONT_INLINE void Eigen::internal::skyline_row_major_time_dense_product(const Lhs & lhs,const Rhs & rhs,Dest & dst)
```

AST · строки 122–182

```
123 Операция — typedef typename remove_all<Lhs>::type _Lhs;
124 Операция — typedef typename remove_all<Rhs>::type _Rhs;
125 Операция — typedef typename traits<Lhs>::Scalar Scalar;
127 Операция — enum { LhsIsRowMajor = (_Lhs::Flags & RowMajorBit) == RowMajorBit, LhsIsSelfAdjoint = (_Lhs::Flags & SelfAdjointBit) == SelfAdjointBit, ProcessFirstHalf = LhsIsSelfAdjoint && (((_Lhs::Flags & (UpperTriangularBit | LowerTriangularBit)) == 0) || ((_Lhs::Flags & UpperTriangularBit) && !LhsIsRowMajor) || ((_Lhs::Flags & LowerTriangularBit) && LhsIsRowMajor)), ProcessSecondHalf = LhsIsSelfAdjoint && (!ProcessFirstHalf) }
138 Цикл — for (Index col = 0; col < rhs.cols(); col++)
139   Цикл — for (Index row = 0; row < lhs.rows(); row++)
140     Записывает в dst(row, col) значение lhs.coeffDiag(row) * rhs(row, col)
144 Цикл — for (Index row = 0; row < lhs.rows(); row++)
145   Объявляет — typename _Lhs::InnerLowerIterator lIt(lhs, row);
146   Объявляет — const Index stop = lIt.col() + lIt.size();
147   Цикл — for (Index col = 0; col < rhs.cols(); col++)
149     Объявляет — Index k = lIt.col();
150     Объявляет — Scalar tmp = 0;
151     Цикл с условием — while (k < stop)
152       Обновляет tmp операцией += с lIt.value() * rhs(k++, col)
155       Операция — ++lIt
157     Обновляет dst(row, col) операцией += с tmp
158     Обновляет lIt операцией += с -lIt.size()
164 Цикл — for (Index lhscol = 0; lhscol < lhs.cols(); lhscol++)
165   Объявляет — typename _Lhs::InnerUpperIterator uIt(lhs, lhscol);
166   Объявляет — const Index stop = uIt.size() + uIt.row();
167   Цикл — for (Index rhscol = 0; rhscol < rhs.cols(); rhscol++)
170     Объявляет — const Scalar rhsCoeff = rhs.coeff(lhscol, rhscol);
171     Объявляет — Index k = uIt.row();
172     Цикл с условием — while (k < stop)
173       Обновляет dst(k++, rhscol) операцией += с uIt.value() * rhsCoeff
176       Операция — ++uIt
178     Обновляет uIt операцией += с -uIt.size()
```

<a id="sym-1805583"></a>

## Eigen::internal::skyline_col_major_time_dense_product

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 185 · function

```
EIGEN_DONT_INLINE void Eigen::internal::skyline_col_major_time_dense_product(const Lhs & lhs,const Rhs & rhs,Dest & dst)
```

AST · строки 185–246

```
186 Операция — typedef typename remove_all<Lhs>::type _Lhs;
187 Операция — typedef typename remove_all<Rhs>::type _Rhs;
188 Операция — typedef typename traits<Lhs>::Scalar Scalar;
190 Операция — enum { LhsIsRowMajor = (_Lhs::Flags & RowMajorBit) == RowMajorBit, LhsIsSelfAdjoint = (_Lhs::Flags & SelfAdjointBit) == SelfAdjointBit, ProcessFirstHalf = LhsIsSelfAdjoint && (((_Lhs::Flags & (UpperTriangularBit | LowerTriangularBit)) == 0) || ((_Lhs::Flags & UpperTriangularBit) && !LhsIsRowMajor) || ((_Lhs::Flags & LowerTriangularBit) && LhsIsRowMajor)), ProcessSecondHalf = LhsIsSelfAdjoint && (!ProcessFirstHalf) }
201 Цикл — for (Index col = 0; col < rhs.cols(); col++)
202   Цикл — for (Index row = 0; row < lhs.rows(); row++)
203     Записывает в dst(row, col) значение lhs.coeffDiag(row) * rhs(row, col)
208 Цикл — for (Index row = 0; row < lhs.rows(); row++)
209   Объявляет — typename _Lhs::InnerUpperIterator uIt(lhs, row);
210   Объявляет — const Index stop = uIt.col() + uIt.size();
211   Цикл — for (Index col = 0; col < rhs.cols(); col++)
213     Объявляет — Index k = uIt.col();
214     Объявляет — Scalar tmp = 0;
215     Цикл с условием — while (k < stop)
216       Обновляет tmp операцией += с uIt.value() * rhs(k++, col)
219       Операция — ++uIt
223     Обновляет dst(row, col) операцией += с tmp
224     Обновляет uIt операцией += с -uIt.size()
229 Цикл — for (Index lhscol = 0; lhscol < lhs.cols(); lhscol++)
230   Объявляет — typename _Lhs::InnerLowerIterator lIt(lhs, lhscol);
231   Объявляет — const Index stop = lIt.size() + lIt.row();
232   Цикл — for (Index rhscol = 0; rhscol < rhs.cols(); rhscol++)
234     Объявляет — const Scalar rhsCoeff = rhs.coeff(lhscol, rhscol);
235     Объявляет — Index k = lIt.row();
236     Цикл с условием — while (k < stop)
237       Обновляет dst(k++, rhscol) операцией += с lIt.value() * rhsCoeff
240       Операция — ++lIt
242     Обновляет lIt операцией += с -lIt.size()
```

<a id="sym-1805584"></a>

## Eigen::internal::skyline_product_selector::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 256 · function

```
void Eigen::internal::skyline_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 256–258

```
257 Вызывает skyline_row_major_time_dense_product<Lhs, Rhs, ResultType > (lhs, rhs, res)
```

<a id="sym-1805585"></a>

## Eigen::internal::skyline_product_selector::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 265 · function

```
void Eigen::internal::skyline_product_selector::run(const Lhs & lhs,const Rhs & rhs,ResultType & res)
```

AST · строки 265–267

```
266 Вызывает skyline_col_major_time_dense_product<Lhs, Rhs, ResultType > (lhs, rhs, res)
```

<a id="sym-1805586"></a>

## Eigen::SkylineMatrixBase::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineProduct.h, строка 288 · function

```
EIGEN_STRONG_INLINE const typename SkylineProductReturnType<Derived,OtherDerived>::Type Eigen::SkylineMatrixBase::operator *(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 288–291

```
290 Возвращает typename SkylineProductReturnType<Derived, OtherDerived>::Type(derived(), other.derived())
```

<a id="sym-1805587"></a>

## Eigen::SkylineStorage::SkylineStorage

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 27 · function

```
Eigen::SkylineStorage::SkylineStorage()
```

AST · строки 27–39

```
28 Инициализирует — : m_diag(0), m_lower(0), m_upper(0), m_lowerProfile(0), m_upperProfile(0), m_diagSize(0), m_upperSize(0), m_lowerSize(0), m_upperProfileSize(0), m_lowerProfileSize(0), m_allocatedSize(0)
38 Пустое тело функции.
```

<a id="sym-1805588"></a>

## Eigen::SkylineStorage::SkylineStorage

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 41 · function

```
Eigen::SkylineStorage::SkylineStorage(const SkylineStorage & other)
```

AST · строки 41–54

```
42 Инициализирует — : m_diag(0), m_lower(0), m_upper(0), m_lowerProfile(0), m_upperProfile(0), m_diagSize(0), m_upperSize(0), m_lowerSize(0), m_upperProfileSize(0), m_lowerProfileSize(0), m_allocatedSize(0)
53 Записывает в *this значение other
```

<a id="sym-1805589"></a>

## Eigen::SkylineStorage::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 56 · function

```
SkylineStorage & Eigen::SkylineStorage::operator =(const SkylineStorage & other)
```

Границы Ctags · строки 56–64

```
57 Вызывает resize(other.diagSize(), other.m_upperProfileSize, other.m_lowerProfileSize, other.upperSize(), other.lowerSize())
58 Вызывает memcpy(m_diag, other.m_diag, m_diagSize * sizeof (Scalar))
59 Вызывает memcpy(m_upper, other.m_upper, other.upperSize() * sizeof (Scalar))
60 Вызывает memcpy(m_lower, other.m_lower, other.lowerSize() * sizeof (Scalar))
61 Вызывает memcpy(m_upperProfile, other.m_upperProfile, m_upperProfileSize * sizeof (Index))
62 Вызывает memcpy(m_lowerProfile, other.m_lowerProfile, m_lowerProfileSize * sizeof (Index))
63 Возвращает *this
```

<a id="sym-1805590"></a>

## Eigen::SkylineStorage::swap

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 66 · function

```
void Eigen::SkylineStorage::swap(SkylineStorage & other)
```

AST · строки 66–76

```
67 Вызывает std::swap(m_diag, other.m_diag)
68 Вызывает std::swap(m_upper, other.m_upper)
69 Вызывает std::swap(m_lower, other.m_lower)
70 Вызывает std::swap(m_upperProfile, other.m_upperProfile)
71 Вызывает std::swap(m_lowerProfile, other.m_lowerProfile)
72 Вызывает std::swap(m_diagSize, other.m_diagSize)
73 Вызывает std::swap(m_upperSize, other.m_upperSize)
74 Вызывает std::swap(m_lowerSize, other.m_lowerSize)
75 Вызывает std::swap(m_allocatedSize, other.m_allocatedSize)
```

<a id="sym-1805591"></a>

## Eigen::SkylineStorage::~SkylineStorage

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 78 · function

```
Eigen::SkylineStorage::~SkylineStorage()
```

AST · строки 78–85

```
79 Операция — delete[] m_diag
80 Операция — delete[] m_upper
81 Если (m_upper != m_lower)
82   Операция — delete[] m_lower
83 Операция — delete[] m_upperProfile
84 Операция — delete[] m_lowerProfile
```

<a id="sym-1805592"></a>

## Eigen::SkylineStorage::reserve

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 87 · function

```
void Eigen::SkylineStorage::reserve(Index size,Index upperProfileSize,Index lowerProfileSize,Index upperSize,Index lowerSize)
```

AST · строки 87–91

```
88 Объявляет — Index newAllocatedSize = size + upperSize + lowerSize;
89 Если (newAllocatedSize > m_allocatedSize)
90   Вызывает reallocate(size, upperProfileSize, lowerProfileSize, upperSize, lowerSize)
```

<a id="sym-1805593"></a>

## Eigen::SkylineStorage::squeeze

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 93 · function

```
void Eigen::SkylineStorage::squeeze()
```

AST · строки 93–96

```
94 Если (m_allocatedSize > m_diagSize + m_upperSize + m_lowerSize)
95   Вызывает reallocate(m_diagSize, m_upperProfileSize, m_lowerProfileSize, m_upperSize, m_lowerSize)
```

<a id="sym-1805594"></a>

## Eigen::SkylineStorage::resize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 98 · function

```
void Eigen::SkylineStorage::resize(Index diagSize,Index upperProfileSize,Index lowerProfileSize,Index upperSize,Index lowerSize,float reserveSizeFactor=0)
```

AST · строки 98–106

```
99 Если (m_allocatedSize < diagSize + upperSize + lowerSize)
100   Вызывает reallocate(diagSize, upperProfileSize, lowerProfileSize, upperSize + Index(reserveSizeFactor * upperSize), lowerSize + Index(reserveSizeFactor * lowerSize))
101 Записывает в m_diagSize значение diagSize
102 Записывает в m_upperSize значение upperSize
103 Записывает в m_lowerSize значение lowerSize
104 Записывает в m_upperProfileSize значение upperProfileSize
105 Записывает в m_lowerProfileSize значение lowerProfileSize
```

<a id="sym-1805595"></a>

## Eigen::SkylineStorage::diagSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 108 · function

```
Index Eigen::SkylineStorage::diagSize() const
```

AST · строки 108–110

```
109 Возвращает m_diagSize
```

<a id="sym-1805596"></a>

## Eigen::SkylineStorage::upperSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 112 · function

```
Index Eigen::SkylineStorage::upperSize() const
```

AST · строки 112–114

```
113 Возвращает m_upperSize
```

<a id="sym-1805597"></a>

## Eigen::SkylineStorage::lowerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 116 · function

```
Index Eigen::SkylineStorage::lowerSize() const
```

AST · строки 116–118

```
117 Возвращает m_lowerSize
```

<a id="sym-1805598"></a>

## Eigen::SkylineStorage::upperProfileSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 120 · function

```
Index Eigen::SkylineStorage::upperProfileSize() const
```

AST · строки 120–122

```
121 Возвращает m_upperProfileSize
```

<a id="sym-1805599"></a>

## Eigen::SkylineStorage::lowerProfileSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 124 · function

```
Index Eigen::SkylineStorage::lowerProfileSize() const
```

AST · строки 124–126

```
125 Возвращает m_lowerProfileSize
```

<a id="sym-1805600"></a>

## Eigen::SkylineStorage::allocatedSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 128 · function

```
Index Eigen::SkylineStorage::allocatedSize() const
```

AST · строки 128–130

```
129 Возвращает m_allocatedSize
```

<a id="sym-1805601"></a>

## Eigen::SkylineStorage::clear

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 132 · function

```
void Eigen::SkylineStorage::clear()
```

Выполняет присваивание m_diagSize из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–134

```
133 Записывает в m_diagSize значение 0
```

<a id="sym-1805602"></a>

## Eigen::SkylineStorage::diag

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 136 · function

```
Scalar & Eigen::SkylineStorage::diag(Index i)
```

Возвращает результат индексирования m_diag значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_diag.

Границы Ctags · строки 136–138

```
137 Возвращает m_diag[i]
```

<a id="sym-1805603"></a>

## Eigen::SkylineStorage::diag

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 140 · function

```
const Scalar & Eigen::SkylineStorage::diag(Index i) const
```

Возвращает результат индексирования m_diag значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_diag.

Границы Ctags · строки 140–142

```
141 Возвращает m_diag[i]
```

<a id="sym-1805604"></a>

## Eigen::SkylineStorage::upper

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 144 · function

```
Scalar & Eigen::SkylineStorage::upper(Index i)
```

Возвращает результат индексирования m_upper значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_upper.

Границы Ctags · строки 144–146

```
145 Возвращает m_upper[i]
```

<a id="sym-1805605"></a>

## Eigen::SkylineStorage::upper

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 148 · function

```
const Scalar & Eigen::SkylineStorage::upper(Index i) const
```

Возвращает результат индексирования m_upper значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_upper.

Границы Ctags · строки 148–150

```
149 Возвращает m_upper[i]
```

<a id="sym-1805606"></a>

## Eigen::SkylineStorage::lower

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 152 · function

```
Scalar & Eigen::SkylineStorage::lower(Index i)
```

Возвращает результат индексирования m_lower значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_lower.

Границы Ctags · строки 152–154

```
153 Возвращает m_lower[i]
```

<a id="sym-1805607"></a>

## Eigen::SkylineStorage::lower

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 156 · function

```
const Scalar & Eigen::SkylineStorage::lower(Index i) const
```

Возвращает результат индексирования m_lower значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_lower.

Границы Ctags · строки 156–158

```
157 Возвращает m_lower[i]
```

<a id="sym-1805608"></a>

## Eigen::SkylineStorage::upperProfile

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 160 · function

```
Index & Eigen::SkylineStorage::upperProfile(Index i)
```

Возвращает результат индексирования m_upperProfile значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_upperProfile.

Границы Ctags · строки 160–162

```
161 Возвращает m_upperProfile[i]
```

<a id="sym-1805609"></a>

## Eigen::SkylineStorage::upperProfile

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 164 · function

```
const Index & Eigen::SkylineStorage::upperProfile(Index i) const
```

Возвращает результат индексирования m_upperProfile значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_upperProfile.

Границы Ctags · строки 164–166

```
165 Возвращает m_upperProfile[i]
```

<a id="sym-1805610"></a>

## Eigen::SkylineStorage::lowerProfile

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 168 · function

```
Index & Eigen::SkylineStorage::lowerProfile(Index i)
```

Возвращает результат индексирования m_lowerProfile значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_lowerProfile.

Границы Ctags · строки 168–170

```
169 Возвращает m_lowerProfile[i]
```

<a id="sym-1805611"></a>

## Eigen::SkylineStorage::lowerProfile

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 172 · function

```
const Index & Eigen::SkylineStorage::lowerProfile(Index i) const
```

Возвращает результат индексирования m_lowerProfile значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_lowerProfile.

Границы Ctags · строки 172–174

```
173 Возвращает m_lowerProfile[i]
```

<a id="sym-1805612"></a>

## Eigen::SkylineStorage::Map

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 176 · function

```
SkylineStorage Eigen::SkylineStorage::Map(Index * upperProfile,Index * lowerProfile,Scalar * diag,Scalar * upper,Scalar * lower,Index size,Index upperSize,Index lowerSize)
```

AST · строки 176–187

```
177 Объявляет — SkylineStorage res;
178 Записывает в res.m_upperProfile значение upperProfile
179 Записывает в res.m_lowerProfile значение lowerProfile
180 Записывает в res.m_diag значение diag
181 Записывает в res.m_upper значение upper
182 Записывает в res.m_lower значение lower
183 Записывает в res.m_allocatedSize значение res.m_diagSize = size
184 Записывает в res.m_upperSize значение upperSize
185 Записывает в res.m_lowerSize значение lowerSize
186 Возвращает res
```

<a id="sym-1805613"></a>

## Eigen::SkylineStorage::reset

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 189 · function

```
void Eigen::SkylineStorage::reset()
```

AST · строки 189–195

```
190 Вызывает memset(m_diag, 0, m_diagSize * sizeof (Scalar))
191 Вызывает memset(m_upper, 0, m_upperSize * sizeof (Scalar))
192 Вызывает memset(m_lower, 0, m_lowerSize * sizeof (Scalar))
193 Вызывает memset(m_upperProfile, 0, m_diagSize * sizeof (Index))
194 Вызывает memset(m_lowerProfile, 0, m_diagSize * sizeof (Index))
```

<a id="sym-1805614"></a>

## Eigen::SkylineStorage::prune

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 197 · function

```
void Eigen::SkylineStorage::prune(Scalar reference,RealScalar epsilon=dummy_precision<RealScalar> ())
```

AST · строки 197–199

```
197 Пустое тело функции.
```

<a id="sym-1805615"></a>

## Eigen::SkylineStorage::reallocate

Source/ThirdParty/Eigen/unsupported/Eigen/src/Skyline/SkylineStorage.h, строка 203 · function

```
void Eigen::SkylineStorage::reallocate(Index diagSize,Index upperProfileSize,Index lowerProfileSize,Index upperSize,Index lowerSize)
```

AST · строки 203–240

```
205 Объявляет — Scalar* diag = new Scalar[diagSize];
206 Объявляет — Scalar* upper = new Scalar[upperSize];
207 Объявляет — Scalar* lower = new Scalar[lowerSize];
208 Объявляет — Index* upperProfile = new Index[upperProfileSize];
209 Объявляет — Index* lowerProfile = new Index[lowerProfileSize];
211 Объявляет — Index copyDiagSize = (std::min)(diagSize, m_diagSize);
212 Объявляет — Index copyUpperSize = (std::min)(upperSize, m_upperSize);
213 Объявляет — Index copyLowerSize = (std::min)(lowerSize, m_lowerSize);
214 Объявляет — Index copyUpperProfileSize = (std::min)(upperProfileSize, m_upperProfileSize);
215 Объявляет — Index copyLowerProfileSize = (std::min)(lowerProfileSize, m_lowerProfileSize);
218 Вызывает memcpy(diag, m_diag, copyDiagSize * sizeof (Scalar))
219 Вызывает memcpy(upper, m_upper, copyUpperSize * sizeof (Scalar))
220 Вызывает memcpy(lower, m_lower, copyLowerSize * sizeof (Scalar))
221 Вызывает memcpy(upperProfile, m_upperProfile, copyUpperProfileSize * sizeof (Index))
222 Вызывает memcpy(lowerProfile, m_lowerProfile, copyLowerProfileSize * sizeof (Index))
227 Операция — delete[] m_diag
228 Операция — delete[] m_upper
229 Операция — delete[] m_lower
230 Операция — delete[] m_upperProfile
231 Операция — delete[] m_lowerProfile
232 Записывает в m_diag значение diag
233 Записывает в m_upper значение upper
234 Записывает в m_lower значение lower
235 Записывает в m_upperProfile значение upperProfile
236 Записывает в m_lowerProfile значение lowerProfile
237 Записывает в m_allocatedSize значение diagSize + upperSize + lowerSize
238 Записывает в m_upperSize значение upperSize
239 Записывает в m_lowerSize значение lowerSize
```

<a id="sym-1805616"></a>

## Eigen::internal::TripletComp::operator ()

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 90 · function

```
bool Eigen::internal::TripletComp::operator ()(const Triplet & a,const Triplet & b)
```

AST · строки 90–95

```
91 Если (IsColMajor)
92   Возвращает ((a.col() == b.col() && a.row() < b.row()) || (a.col() < b.col()))
93 Иначе
94   Возвращает ((a.row() == b.row() && a.col() < b.col()) || (a.row() < b.row()))
```

<a id="sym-1805617"></a>

## Eigen::BlockSparseMatrixView::BlockSparseMatrixView

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 118 · function

```
Eigen::BlockSparseMatrixView::BlockSparseMatrixView(const BlockSparseMatrixT & spblockmat)
```

AST · строки 118–120

```
119 Инициализирует — : m_spblockmat(spblockmat)
120 Пустое тело функции.
```

<a id="sym-1805618"></a>

## Eigen::BlockSparseMatrixView::outerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 122 · function

```
Index Eigen::BlockSparseMatrixView::outerSize() const
```

AST · строки 122–125

```
124 Возвращает (Flags&RowMajorBit) == 1 ? this->rows() : this->cols()
```

<a id="sym-1805619"></a>

## Eigen::BlockSparseMatrixView::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 126 · function

```
Index Eigen::BlockSparseMatrixView::cols() const
```

Возвращает результат m_spblockmat.blockCols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает m_spblockmat.blockCols()
```

<a id="sym-1805620"></a>

## Eigen::BlockSparseMatrixView::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 130 · function

```
Index Eigen::BlockSparseMatrixView::rows() const
```

Возвращает результат m_spblockmat.blockRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает m_spblockmat.blockRows()
```

<a id="sym-1805621"></a>

## Eigen::BlockSparseMatrixView::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 134 · function

```
Scalar Eigen::BlockSparseMatrixView::coeff(Index row,Index col)
```

Возвращает результат m_spblockmat.coeff с аргументами row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает m_spblockmat.coeff(row, col)
```

<a id="sym-1805622"></a>

## Eigen::BlockSparseMatrixView::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 138 · function

```
Scalar Eigen::BlockSparseMatrixView::coeffRef(Index row,Index col)
```

Возвращает результат m_spblockmat.coeffRef с аргументами row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает m_spblockmat.coeffRef(row, col)
```

<a id="sym-1805623"></a>

## Eigen::BlockSparseMatrixView::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 146 · function

```
Eigen::BlockSparseMatrixView::InnerIterator::InnerIterator(const BlockSparseMatrixView & mat,Index outer)
```

AST · строки 146–148

```
147 Инициализирует — : BlockSparseMatrixT::BlockInnerIterator(mat.m_spblockmat, outer)
148 Пустое тело функции.
```

<a id="sym-1805624"></a>

## Eigen::BlockVectorView::BlockVectorView

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 170 · function

```
Eigen::BlockVectorView::BlockVectorView(const BlockSparseMatrixT & spblockmat,const VectorType & vec)
```

AST · строки 170–172

```
171 Инициализирует — : m_spblockmat(spblockmat),m_vec(vec)
172 Пустое тело функции.
```

<a id="sym-1805625"></a>

## Eigen::BlockVectorView::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 173 · function

```
Index Eigen::BlockVectorView::cols() const
```

Возвращает результат m_vec.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает m_vec.cols()
```

<a id="sym-1805626"></a>

## Eigen::BlockVectorView::size

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 177 · function

```
Index Eigen::BlockVectorView::size() const
```

Возвращает результат m_spblockmat.blockRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает m_spblockmat.blockRows()
```

<a id="sym-1805627"></a>

## Eigen::BlockVectorView::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 181 · function

```
Scalar Eigen::BlockVectorView::coeff(Index bi) const
```

AST · строки 181–186

```
183 Объявляет — Index startRow = m_spblockmat.blockRowsIndex(bi);
184 Объявляет — Index rowSize = m_spblockmat.blockRowsIndex(bi+1) - startRow;
185 Возвращает m_vec.middleRows(startRow, rowSize)
```

<a id="sym-1805628"></a>

## Eigen::BlockVectorView::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 187 · function

```
Scalar Eigen::BlockVectorView::coeff(Index bi,Index j) const
```

AST · строки 187–192

```
189 Объявляет — Index startRow = m_spblockmat.blockRowsIndex(bi);
190 Объявляет — Index rowSize = m_spblockmat.blockRowsIndex(bi+1) - startRow;
191 Возвращает m_vec.block(startRow, j, rowSize, 1)
```

<a id="sym-1805629"></a>

## Eigen::BlockVectorReturn::BlockVectorReturn

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 214 · function

```
Eigen::BlockVectorReturn::BlockVectorReturn(const BlockSparseMatrixT & spblockmat,VectorType & vec)
```

AST · строки 214–216

```
215 Инициализирует — : m_spblockmat(spblockmat),m_vec(vec)
216 Пустое тело функции.
```

<a id="sym-1805630"></a>

## Eigen::BlockVectorReturn::size

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 217 · function

```
Index Eigen::BlockVectorReturn::size() const
```

Возвращает результат m_spblockmat.blockRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает m_spblockmat.blockRows()
```

<a id="sym-1805631"></a>

## Eigen::BlockVectorReturn::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 221 · function

```
Scalar Eigen::BlockVectorReturn::coeffRef(Index bi)
```

AST · строки 221–226

```
223 Объявляет — Index startRow = m_spblockmat.blockRowsIndex(bi);
224 Объявляет — Index rowSize = m_spblockmat.blockRowsIndex(bi+1) - startRow;
225 Возвращает m_vec.middleRows(startRow, rowSize)
```

<a id="sym-1805632"></a>

## Eigen::BlockVectorReturn::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 227 · function

```
Scalar Eigen::BlockVectorReturn::coeffRef(Index bi,Index j)
```

AST · строки 227–232

```
229 Объявляет — Index startRow = m_spblockmat.blockRowsIndex(bi);
230 Объявляет — Index rowSize = m_spblockmat.blockRowsIndex(bi+1) - startRow;
231 Возвращает m_vec.block(startRow, j, rowSize, 1)
```

<a id="sym-1805633"></a>

## Eigen::BlockSparseTimeDenseProduct::BlockSparseTimeDenseProduct

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 270 · function

```
BlockSparseTimeDenseProduct Eigen::BlockSparseTimeDenseProduct::BlockSparseTimeDenseProduct(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 270–271

```
270 Инициализирует — : Base(lhs,rhs)
271 Пустое тело функции.
```

<a id="sym-1805634"></a>

## Eigen::BlockSparseTimeDenseProduct::scaleAndAddTo

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 273 · function

```
void Eigen::BlockSparseTimeDenseProduct::scaleAndAddTo(Dest & dest,const typename Rhs::Scalar & alpha) const
```

AST · строки 273–277

```
275 Объявляет — BlockVectorReturn<Lhs,Dest> tmpDest(m_lhs, dest);
276 Вызывает internal::sparse_time_dense_product( BlockSparseMatrixView<Lhs>(m_lhs), BlockVectorView<Lhs, Rhs>(m_lhs, m_rhs), tmpDest, alpha)
```

<a id="sym-1805635"></a>

## Eigen::BlockSparseTimeDenseProduct::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 280 · prototype

```
BlockSparseTimeDenseProduct & Eigen::BlockSparseTimeDenseProduct::operator =(const BlockSparseTimeDenseProduct &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1805636"></a>

## Eigen::BlockSparseMatrix::BlockSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 309 · function

```
Eigen::BlockSparseMatrix::BlockSparseMatrix()
```

AST · строки 309–313

```
310 Инициализирует — : m_innerBSize(0),m_outerBSize(0),m_innerOffset(0),m_outerOffset(0), m_nonzerosblocks(0),m_values(0),m_blockPtr(0),m_indices(0), m_outerIndex(0),m_blockSize(BlockSize)
313 Пустое тело функции.
```

<a id="sym-1805637"></a>

## Eigen::BlockSparseMatrix::BlockSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 320 · function

```
Eigen::BlockSparseMatrix::BlockSparseMatrix(Index brow,Index bcol)
```

AST · строки 320–326

```
321 Инициализирует — : m_innerBSize(IsColMajor ? brow : bcol), m_outerBSize(IsColMajor ? bcol : brow), m_innerOffset(0),m_outerOffset(0),m_nonzerosblocks(0), m_values(0),m_blockPtr(0),m_indices(0), m_outerIndex(0),m_blockSize(BlockSize)
326 Пустое тело функции.
```

<a id="sym-1805638"></a>

## Eigen::BlockSparseMatrix::BlockSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 331 · function

```
Eigen::BlockSparseMatrix::BlockSparseMatrix(const BlockSparseMatrix & other)
```

AST · строки 331–348

```
332 Инициализирует — : m_innerBSize(other.m_innerBSize),m_outerBSize(other.m_outerBSize), m_nonzerosblocks(other.m_nonzerosblocks),m_nonzeros(other.m_nonzeros), m_blockPtr(0),m_blockSize(other.m_blockSize)
337 Вызывает eigen_assert(m_blockSize == BlockSize && " CAN NOT COPY BETWEEN FIXED-SIZE AND VARIABLE-SIZE BLOCKS")
339 Вызывает std::copy(other.m_innerOffset, other.m_innerOffset+m_innerBSize+1, m_innerOffset)
340 Вызывает std::copy(other.m_outerOffset, other.m_outerOffset+m_outerBSize+1, m_outerOffset)
341 Вызывает std::copy(other.m_values, other.m_values+m_nonzeros, m_values)
343 Если (m_blockSize != Dynamic)
344   Вызывает std::copy(other.m_blockPtr, other.m_blockPtr+m_nonzerosblocks, m_blockPtr)
346 Вызывает std::copy(other.m_indices, other.m_indices+m_nonzerosblocks, m_indices)
347 Вызывает std::copy(other.m_outerIndex, other.m_outerIndex+m_outerBSize, m_outerIndex)
```

<a id="sym-1805639"></a>

## Eigen::swap

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 350 · function

```
void Eigen::swap(BlockSparseMatrix & first,BlockSparseMatrix & second)
```

AST · строки 350–363

```
352 Вызывает std::swap(first.m_innerBSize, second.m_innerBSize)
353 Вызывает std::swap(first.m_outerBSize, second.m_outerBSize)
354 Вызывает std::swap(first.m_innerOffset, second.m_innerOffset)
355 Вызывает std::swap(first.m_outerOffset, second.m_outerOffset)
356 Вызывает std::swap(first.m_nonzerosblocks, second.m_nonzerosblocks)
357 Вызывает std::swap(first.m_nonzeros, second.m_nonzeros)
358 Вызывает std::swap(first.m_values, second.m_values)
359 Вызывает std::swap(first.m_blockPtr, second.m_blockPtr)
360 Вызывает std::swap(first.m_indices, second.m_indices)
361 Вызывает std::swap(first.m_outerIndex, second.m_outerIndex)
362 Вызывает std::swap(first.m_BlockSize, second.m_blockSize)
```

<a id="sym-1805640"></a>

## Eigen::BlockSparseMatrix::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 365 · function

```
BlockSparseMatrix & Eigen::BlockSparseMatrix::operator =(BlockSparseMatrix other)
```

Границы Ctags · строки 365–370

```
368 Вызывает swap(*this, other)
369 Возвращает *this
```

<a id="sym-1805641"></a>

## Eigen::BlockSparseMatrix::~BlockSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 373 · function

```
Eigen::BlockSparseMatrix::~BlockSparseMatrix()
```

AST · строки 373–381

```
375 Операция — delete[] m_outerIndex
376 Операция — delete[] m_innerOffset
377 Операция — delete[] m_outerOffset
378 Операция — delete[] m_indices
379 Операция — delete[] m_blockPtr
380 Операция — delete[] m_values
```

<a id="sym-1805642"></a>

## Eigen::BlockSparseMatrix::BlockSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 389 · function

```
Eigen::BlockSparseMatrix::BlockSparseMatrix(const MatrixType & spmat)
```

AST · строки 389–394

```
389 Инициализирует — : m_blockSize(BlockSize)
391 Вызывает EIGEN_STATIC_ASSERT((m_blockSize != Dynamic), THIS_METHOD_IS_ONLY_FOR_FIXED_SIZE)
393 Записывает в *this значение spmat
```

<a id="sym-1805643"></a>

## Eigen::BlockSparseMatrix::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 405 · function

```
BlockSparseMatrix & Eigen::BlockSparseMatrix::operator =(const MatrixType & spmat)
```

Границы Ctags · строки 405–478

```
407 Вызывает eigen_assert((m_innerBSize != 0 && m_outerBSize != 0) && "Trying to assign to a zero-size matrix, call resize() first")
409 Вызывает eigen_assert(((MatrixType::Options&RowMajorBit) != IsColMajor) && "Wrong storage order")
410 Операция — typedef SparseMatrix<bool,MatrixType::Options,typename MatrixType::Index> MatrixPatternType;
411 Объявляет — MatrixPatternType blockPattern(blockRows(), blockCols());
412 Записывает в m_nonzeros значение 0
415 Цикл — for(StorageIndex bj = 0; bj < m_outerBSize; ++bj)
418   Объявляет — std::vector<bool> nzblocksFlag(m_innerBSize,false);
419   Вызывает blockPattern.startVec(bj)
420   Цикл — for(StorageIndex j = blockOuterIndex(bj); j < blockOuterIndex(bj+1); ++j)
422     Объявляет — typename MatrixType::InnerIterator it_spmat(spmat, j);
423     Цикл — for(; it_spmat; ++it_spmat)
425       Объявляет — StorageIndex bi = innerToBlock(it_spmat.index());
426       Если (!nzblocksFlag[bi])
429         Записывает в nzblocksFlag[bi] значение true
430         Записывает в blockPattern.insertBackByOuterInnerUnordered(bj, bi) значение true
432         Обновляет m_nonzeros операцией += с blockOuterSize(bj) * blockInnerSize(bi)
437 Вызывает blockPattern.finalize()
440 Вызывает setBlockStructure(blockPattern)
442 Цикл — for(StorageIndex nz = 0; nz < m_nonzeros; ++nz)
442   Записывает в m_values[nz] значение Scalar(0)
443 Цикл — for(StorageIndex bj = 0; bj < m_outerBSize; ++bj)
446   Цикл — for(StorageIndex j = blockOuterIndex(bj); j < blockOuterIndex(bj+1); ++j)
449     Объявляет — typename MatrixType::InnerIterator it_spmat(spmat, j);
450     Цикл — for(; it_spmat; ++it_spmat)
452       Объявляет — StorageIndex idx = 0;
453       Объявляет — StorageIndex bi = innerToBlock(it_spmat.index());
455       Цикл с условием — while(bi > m_indices[m_outerIndex[bj]+idx])
455         Операция — ++idx
456       Объявляет — StorageIndex idxVal;
457       Если (m_blockSize == Dynamic)
460         Записывает в idxVal значение m_blockPtr[m_outerIndex[bj]+idx]
462         Обновляет idxVal операцией += с (j - blockOuterIndex(bj)) * blockOuterSize(bj) + it_spmat.index() - m_innerOffset[bi]
464       Иначе
467         Записывает в idxVal значение (m_outerIndex[bj] + idx) * m_blockSize * m_blockSize
469         Обновляет idxVal операцией += с (j - blockOuterIndex(bj)) * m_blockSize + (it_spmat.index()%m_blockSize)
472       Записывает в m_values[idxVal] значение it_spmat.value()
477 Возвращает *this
```

<a id="sym-1805644"></a>

## Eigen::BlockSparseMatrix::setBlockStructure

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 498 · function

```
void Eigen::BlockSparseMatrix::setBlockStructure(const MatrixType & blockPattern)
```

AST · строки 498–533

```
500 Вызывает resize(blockPattern.rows(), blockPattern.cols())
501 Вызывает reserve(blockPattern.nonZeros())
504 Записывает в m_outerIndex[0] значение 0
505 Если (m_blockSize == Dynamic)
505   Записывает в m_blockPtr[0] значение 0
506 Цикл — for(StorageIndex nz = 0; nz < m_nonzeros; ++nz)
506   Записывает в m_values[nz] значение Scalar(0)
507 Цикл — for(StorageIndex bj = 0; bj < m_outerBSize; ++bj)
513   Объявляет — std::vector<int> nzBlockIdx;
514   Объявляет — typename MatrixType::InnerIterator it(blockPattern, bj);
515   Цикл — for(; it; ++it)
517     Вызывает nzBlockIdx.push_back(it.index())
519   Вызывает std::sort(nzBlockIdx.begin(), nzBlockIdx.end())
522   Цикл — for(StorageIndex idx = 0; idx < nzBlockIdx.size(); ++idx)
524     Объявляет — StorageIndex offset = m_outerIndex[bj]+idx;
525     Записывает в m_indices[offset] значение nzBlockIdx[idx]
526     Если (m_blockSize == Dynamic)
527       Записывает в m_blockPtr[offset] значение m_blockPtr[offset-1] + blockInnerSize(nzBlockIdx[idx]) * blockOuterSize(bj)
531   Записывает в m_outerIndex[bj+1] значение m_outerIndex[bj] + nzBlockIdx.size()
```

<a id="sym-1805645"></a>

## Eigen::BlockSparseMatrix::resize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 538 · function

```
void Eigen::BlockSparseMatrix::resize(Index brow,Index bcol)
```

AST · строки 538–542

```
540 Записывает в m_innerBSize значение IsColMajor ? brow : bcol
541 Записывает в m_outerBSize значение IsColMajor ? bcol : brow
```

<a id="sym-1805646"></a>

## Eigen::BlockSparseMatrix::setBlockSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 549 · function

```
void Eigen::BlockSparseMatrix::setBlockSize(Index blockSize)
```

Выполняет присваивание m_blockSize из blockSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в m_blockSize значение blockSize
```

<a id="sym-1805647"></a>

## Eigen::BlockSparseMatrix::setBlockLayout

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 563 · function

```
void Eigen::BlockSparseMatrix::setBlockLayout(const VectorXi & rowBlocks,const VectorXi & colBlocks)
```

AST · строки 563–584

```
565 Объявляет — const VectorXi& innerBlocks = IsColMajor ? rowBlocks : colBlocks;
566 Объявляет — const VectorXi& outerBlocks = IsColMajor ? colBlocks : rowBlocks;
567 Вызывает eigen_assert(m_innerBSize == innerBlocks.size() && "CHECK THE NUMBER OF ROW OR COLUMN BLOCKS")
568 Вызывает eigen_assert(m_outerBSize == outerBlocks.size() && "CHECK THE NUMBER OF ROW OR COLUMN BLOCKS")
569 Записывает в m_outerBSize значение outerBlocks.size()
571 Записывает в m_innerOffset значение new StorageIndex[m_innerBSize+1]
572 Записывает в m_outerOffset значение new StorageIndex[m_outerBSize+1]
573 Записывает в m_innerOffset[0] значение 0
574 Записывает в m_outerOffset[0] значение 0
575 Вызывает std::partial_sum(&innerBlocks[0], &innerBlocks[m_innerBSize-1]+1, &m_innerOffset[1])
576 Вызывает std::partial_sum(&outerBlocks[0], &outerBlocks[m_outerBSize-1]+1, &m_outerOffset[1])
579 Записывает в m_nonzeros значение 0
580 Цикл — for(StorageIndex bj = 0; bj < m_outerBSize; ++bj)
581   Цикл — for(StorageIndex bi = 0; bi < m_innerBSize; ++bi)
582     Обновляет m_nonzeros операцией += с outerBlocks[bj] * innerBlocks[bi]
```

<a id="sym-1805648"></a>

## Eigen::BlockSparseMatrix::reserve

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 596 · function

```
void Eigen::BlockSparseMatrix::reserve(const Index nonzerosblocks)
```

AST · строки 596–617

```
598 Вызывает eigen_assert((m_innerBSize != 0 && m_outerBSize != 0) && "TRYING TO RESERVE ZERO-SIZE MATRICES, CALL resize() first")
602 Записывает в m_outerIndex значение new StorageIndex[m_outerBSize+1]
604 Записывает в m_nonzerosblocks значение nonzerosblocks
605 Если (m_blockSize != Dynamic)
607   Записывает в m_nonzeros значение nonzerosblocks * (m_blockSize * m_blockSize)
608   Записывает в m_blockPtr значение 0
610 Иначе
613   Записывает в m_blockPtr значение new StorageIndex[m_nonzerosblocks+1]
615 Записывает в m_indices значение new StorageIndex[m_nonzerosblocks+1]
616 Записывает в m_values значение new Scalar[m_nonzeros]
```

<a id="sym-1805649"></a>

## Eigen::BlockSparseMatrix::setFromTriplets

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 631 · function

```
void Eigen::BlockSparseMatrix::setFromTriplets(const InputIterator & begin,const InputIterator & end)
```

AST · строки 631–732

```
633 Вызывает eigen_assert((m_innerBSize!=0 && m_outerBSize !=0) && "ZERO BLOCKS, PLEASE CALL resize() before")
639 Объявляет — internal::TripletComp<InputIterator, IsColMajor> tripletcomp;
640 Вызывает std::sort(begin, end, tripletcomp)
645 Объявляет — VectorXi rowBlocks(m_innerBSize);
646 Объявляет — VectorXi colBlocks(m_outerBSize);
647 Вызывает rowBlocks.setZero()
647 Вызывает colBlocks.setZero()
648 Объявляет — VectorXi nzblock_outer(m_outerBSize);
649 Объявляет — VectorXi nz_outer(m_outerBSize);
650 Вызывает nzblock_outer.setZero()
651 Вызывает nz_outer.setZero()
652 Цикл — for(InputIterator it(begin); it !=end; ++it)
654   Вызывает eigen_assert(it->row() >= 0 && it->row() < this->blockRows() && it->col() >= 0 && it->col() < this->blockCols())
655   Вызывает eigen_assert((it->value().rows() == it->value().cols() && (it->value().rows() == m_blockSize)) || (m_blockSize == Dynamic))
658   Если (m_blockSize == Dynamic)
660     Вызывает eigen_assert((rowBlocks[it->row()] == 0 || rowBlocks[it->row()] == it->value().rows()) && "NON CORRESPONDING SIZES FOR ROW BLOCKS")
662     Вызывает eigen_assert((colBlocks[it->col()] == 0 || colBlocks[it->col()] == it->value().cols()) && "NON CORRESPONDING SIZES FOR COLUMN BLOCKS")
664     Записывает в rowBlocks[it->row()] значение it->value().rows()
665     Записывает в colBlocks[it->col()] значение it->value().cols()
667   Обновляет nz_outer(IsColMajor ? it->col() : it->row()) операцией += с it->value().rows() * it->value().cols()
668   Операция — nzblock_outer(IsColMajor ? it->col() : it->row())++
671 Если (m_blockSize == Dynamic)
671   Вызывает setBlockLayout(rowBlocks, colBlocks)
672 Объявляет — StorageIndex nzblocks = nzblock_outer.sum();
673 Вызывает reserve(nzblocks)
676 Объявляет — VectorXi block_id(m_outerBSize);
679 Записывает в m_outerIndex[0] значение 0
680 Если (m_blockSize == Dynamic)
680   Записывает в m_blockPtr[0] значение 0
681 Цикл — for(StorageIndex bj = 0; bj < m_outerBSize; ++bj)
683   Записывает в m_outerIndex[bj+1] значение m_outerIndex[bj] + nzblock_outer(bj)
684   Записывает в block_id(bj) значение m_outerIndex[bj]
685   Если (m_blockSize==Dynamic)
687     Записывает в m_blockPtr[m_outerIndex[bj+1]] значение m_blockPtr[m_outerIndex[bj]] + nz_outer(bj)
692 Цикл — for(InputIterator it(begin); it!=end; ++it)
694   Объявляет — StorageIndex outer = IsColMajor ? it->col() : it->row();
695   Объявляет — StorageIndex inner = IsColMajor ? it->row() : it->col();
696   Записывает в m_indices[block_id(outer)] значение inner
697   Объявляет — StorageIndex block_size = it->value().rows()*it->value().cols();
698   Объявляет — StorageIndex nz_marker = blockPtr(block_id[outer]);
699   Вызывает memcpy(&(m_values[nz_marker]), it->value().data(), block_size * sizeof(Scalar))
700   Если (m_blockSize == Dynamic)
702     Записывает в m_blockPtr[block_id(outer)+1] значение m_blockPtr[block_id(outer)] + block_size
704   Операция — block_id(outer)++
```

<a id="sym-1805650"></a>

## Eigen::BlockSparseMatrix::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 738 · function

```
Index Eigen::BlockSparseMatrix::rows() const
```

AST · строки 738–742

```
741 Возвращает (IsColMajor ? innerSize() : outerSize())
```

<a id="sym-1805651"></a>

## Eigen::BlockSparseMatrix::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 747 · function

```
Index Eigen::BlockSparseMatrix::cols() const
```

AST · строки 747–751

```
750 Возвращает (IsColMajor ? outerSize() : innerSize())
```

<a id="sym-1805652"></a>

## Eigen::BlockSparseMatrix::innerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 753 · function

```
Index Eigen::BlockSparseMatrix::innerSize() const
```

AST · строки 753–757

```
755 Если (m_blockSize == Dynamic)
755   Возвращает m_innerOffset[m_innerBSize]
756 Иначе
756   Возвращает (m_innerBSize * m_blockSize)
```

<a id="sym-1805653"></a>

## Eigen::BlockSparseMatrix::outerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 759 · function

```
Index Eigen::BlockSparseMatrix::outerSize() const
```

AST · строки 759–763

```
761 Если (m_blockSize == Dynamic)
761   Возвращает m_outerOffset[m_outerBSize]
762 Иначе
762   Возвращает (m_outerBSize * m_blockSize)
```

<a id="sym-1805654"></a>

## Eigen::BlockSparseMatrix::blockRows

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 765 · function

```
Index Eigen::BlockSparseMatrix::blockRows() const
```

AST · строки 765–768

```
767 Возвращает (IsColMajor ? m_innerBSize : m_outerBSize)
```

<a id="sym-1805655"></a>

## Eigen::BlockSparseMatrix::blockCols

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 770 · function

```
Index Eigen::BlockSparseMatrix::blockCols() const
```

AST · строки 770–773

```
772 Возвращает (IsColMajor ? m_outerBSize : m_innerBSize)
```

<a id="sym-1805656"></a>

## Eigen::BlockSparseMatrix::outerBlocks

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 775 · function

```
Index Eigen::BlockSparseMatrix::outerBlocks() const
```

AST · строки 775–775

```
775 Возвращает m_outerBSize
```

<a id="sym-1805657"></a>

## Eigen::BlockSparseMatrix::innerBlocks

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 776 · function

```
Index Eigen::BlockSparseMatrix::innerBlocks() const
```

AST · строки 776–776

```
776 Возвращает m_innerBSize
```

<a id="sym-1805658"></a>

## Eigen::BlockSparseMatrix::outerToBlock

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 779 · function

```
Index Eigen::BlockSparseMatrix::outerToBlock(Index outer) const
```

AST · строки 779–789

```
781 Вызывает eigen_assert(outer < outerSize() && "OUTER INDEX OUT OF BOUNDS")
783 Если (m_blockSize != Dynamic)
784   Возвращает (outer / m_blockSize)
786 Объявляет — StorageIndex b_outer = 0;
787 Цикл с условием — while(m_outerOffset[b_outer] <= outer)
787   Операция — ++b_outer
788 Возвращает b_outer - 1
```

<a id="sym-1805659"></a>

## Eigen::BlockSparseMatrix::innerToBlock

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 791 · function

```
Index Eigen::BlockSparseMatrix::innerToBlock(Index inner) const
```

AST · строки 791–801

```
793 Вызывает eigen_assert(inner < innerSize() && "OUTER INDEX OUT OF BOUNDS")
795 Если (m_blockSize != Dynamic)
796   Возвращает (inner / m_blockSize)
798 Объявляет — StorageIndex b_inner = 0;
799 Цикл с условием — while(m_innerOffset[b_inner] <= inner)
799   Операция — ++b_inner
800 Возвращает b_inner - 1
```

<a id="sym-1805660"></a>

## Eigen::BlockSparseMatrix::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 806 · function

```
Ref<BlockScalar> Eigen::BlockSparseMatrix::coeffRef(Index brow,Index bcol)
```

AST · строки 806–827

```
808 Вызывает eigen_assert(brow < blockRows() && "BLOCK ROW INDEX OUT OF BOUNDS")
809 Вызывает eigen_assert(bcol < blockCols() && "BLOCK nzblocksFlagCOLUMN OUT OF BOUNDS")
811 Объявляет — StorageIndex rsize = IsColMajor ? blockInnerSize(brow): blockOuterSize(bcol);
812 Объявляет — StorageIndex csize = IsColMajor ? blockOuterSize(bcol) : blockInnerSize(brow);
813 Объявляет — StorageIndex inner = IsColMajor ? brow : bcol;
814 Объявляет — StorageIndex outer = IsColMajor ? bcol : brow;
815 Объявляет — StorageIndex offset = m_outerIndex[outer];
816 Цикл с условием — while(offset < m_outerIndex[outer+1] && m_indices[offset] != inner)
817   Операция — offset++
818 Если (m_indices[offset] == inner)
820   Возвращает Map<BlockScalar>(&(m_values[blockPtr(offset)]), rsize, csize)
822 Иначе
825   Вызывает eigen_assert("DYNAMIC INSERTION IS NOT YET SUPPORTED")
```

<a id="sym-1805661"></a>

## Eigen::BlockSparseMatrix::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 832 · function

```
Map<const BlockScalar> Eigen::BlockSparseMatrix::coeff(Index brow,Index bcol) const
```

AST · строки 832–850

```
834 Вызывает eigen_assert(brow < blockRows() && "BLOCK ROW INDEX OUT OF BOUNDS")
835 Вызывает eigen_assert(bcol < blockCols() && "BLOCK COLUMN OUT OF BOUNDS")
837 Объявляет — StorageIndex rsize = IsColMajor ? blockInnerSize(brow): blockOuterSize(bcol);
838 Объявляет — StorageIndex csize = IsColMajor ? blockOuterSize(bcol) : blockInnerSize(brow);
839 Объявляет — StorageIndex inner = IsColMajor ? brow : bcol;
840 Объявляет — StorageIndex outer = IsColMajor ? bcol : brow;
841 Объявляет — StorageIndex offset = m_outerIndex[outer];
842 Цикл с условием — while(offset < m_outerIndex[outer+1] && m_indices[offset] != inner)
842   Операция — offset++
843 Если (m_indices[offset] == inner)
845   Возвращает Map<const BlockScalar> (&(m_values[blockPtr(offset)]), rsize, csize)
847 Иначе
849   Вызывает eigen_assert("NOT YET SUPPORTED")
```

<a id="sym-1805662"></a>

## Eigen::BlockSparseMatrix::operator *

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 854 · function

```
BlockSparseTimeDenseProduct<BlockSparseMatrix,VecType> Eigen::BlockSparseMatrix::operator *(const VecType & lhs) const
```

AST · строки 854–857

```
856 Возвращает BlockSparseTimeDenseProduct<BlockSparseMatrix, VecType>(*this, lhs)
```

<a id="sym-1805663"></a>

## Eigen::BlockSparseMatrix::nonZerosBlocks

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 860 · function

```
Index Eigen::BlockSparseMatrix::nonZerosBlocks() const
```

AST · строки 860–860

```
860 Возвращает m_nonzerosblocks
```

<a id="sym-1805664"></a>

## Eigen::BlockSparseMatrix::nonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 862 · function

```
Index Eigen::BlockSparseMatrix::nonZeros() const
```

AST · строки 862–862

```
862 Возвращает m_nonzeros
```

<a id="sym-1805665"></a>

## Eigen::BlockSparseMatrix::valuePtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 864 · function

```
BlockScalarReturnType * Eigen::BlockSparseMatrix::valuePtr()
```

AST · строки 864–864

```
864 Возвращает static_cast<BlockScalarReturnType *>(m_values)
```

<a id="sym-1805666"></a>

## Eigen::BlockSparseMatrix::innerIndexPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 866 · function

```
StorageIndex * Eigen::BlockSparseMatrix::innerIndexPtr()
```

AST · строки 866–866

```
866 Возвращает m_indices
```

<a id="sym-1805667"></a>

## Eigen::BlockSparseMatrix::innerIndexPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 867 · function

```
const StorageIndex * Eigen::BlockSparseMatrix::innerIndexPtr() const
```

AST · строки 867–867

```
867 Возвращает m_indices
```

<a id="sym-1805668"></a>

## Eigen::BlockSparseMatrix::outerIndexPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 868 · function

```
StorageIndex * Eigen::BlockSparseMatrix::outerIndexPtr()
```

AST · строки 868–868

```
868 Возвращает m_outerIndex
```

<a id="sym-1805669"></a>

## Eigen::BlockSparseMatrix::outerIndexPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 869 · function

```
const StorageIndex * Eigen::BlockSparseMatrix::outerIndexPtr() const
```

AST · строки 869–869

```
869 Возвращает m_outerIndex
```

<a id="sym-1805670"></a>

## Eigen::BlockSparseMatrix::isCompressed

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 872 · function

```
bool Eigen::BlockSparseMatrix::isCompressed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 872–872

```
872 Возвращает true
```

<a id="sym-1805671"></a>

## Eigen::BlockSparseMatrix::blockRowsIndex

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 876 · function

```
Index Eigen::BlockSparseMatrix::blockRowsIndex(Index bi) const
```

AST · строки 876–879

```
878 Возвращает IsColMajor ? blockInnerIndex(bi) : blockOuterIndex(bi)
```

<a id="sym-1805672"></a>

## Eigen::BlockSparseMatrix::blockColsIndex

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 884 · function

```
Index Eigen::BlockSparseMatrix::blockColsIndex(Index bj) const
```

AST · строки 884–887

```
886 Возвращает IsColMajor ? blockOuterIndex(bj) : blockInnerIndex(bj)
```

<a id="sym-1805673"></a>

## Eigen::BlockSparseMatrix::blockOuterIndex

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 889 · function

```
Index Eigen::BlockSparseMatrix::blockOuterIndex(Index bj) const
```

AST · строки 889–892

```
891 Возвращает (m_blockSize == Dynamic) ? m_outerOffset[bj] : (bj * m_blockSize)
```

<a id="sym-1805674"></a>

## Eigen::BlockSparseMatrix::blockInnerIndex

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 893 · function

```
Index Eigen::BlockSparseMatrix::blockInnerIndex(Index bi) const
```

AST · строки 893–896

```
895 Возвращает (m_blockSize == Dynamic) ? m_innerOffset[bi] : (bi * m_blockSize)
```

<a id="sym-1805675"></a>

## Eigen::BlockSparseMatrix::blockInnerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 899 · function

```
Index Eigen::BlockSparseMatrix::blockInnerSize(Index bi) const
```

AST · строки 899–902

```
901 Возвращает (m_blockSize == Dynamic) ? (m_innerOffset[bi+1] - m_innerOffset[bi]) : m_blockSize
```

<a id="sym-1805676"></a>

## Eigen::BlockSparseMatrix::blockOuterSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 903 · function

```
Index Eigen::BlockSparseMatrix::blockOuterSize(Index bj) const
```

AST · строки 903–906

```
905 Возвращает (m_blockSize == Dynamic) ? (m_outerOffset[bj+1]- m_outerOffset[bj]) : m_blockSize
```

<a id="sym-1805677"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 918 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const BlockSparseMatrix & m)
```

Границы Ctags · строки 918–931

```
920 Цикл — for (StorageIndex j = 0; j < m.outerBlocks(); ++j)
922   Объявляет — BlockInnerIterator itb(m, j);
923   Цикл — for(; itb; ++itb)
925     Операция — s << "("<<itb.row() << ", " << itb.col() << ")\n"
926     Операция — s << itb.value() <<"\n"
929 Операция — s << std::endl
930 Возвращает s
```

<a id="sym-1805678"></a>

## Eigen::BlockSparseMatrix::blockPtr

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 936 · function

```
Index Eigen::BlockSparseMatrix::blockPtr(Index id) const
```

AST · строки 936–941

```
938 Если (m_blockSize == Dynamic)
938   Возвращает m_blockPtr[id]
939 Иначе
939   Возвращает id * m_blockSize * m_blockSize
```

<a id="sym-1805679"></a>

## Eigen::BlockSparseMatrix::insert

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 956 · prototype

```
Map<BlockScalar> Eigen::BlockSparseMatrix::insert(Index brow,Index bcol)
```

Комментарий исходника

```
To be implemented
Insert a block at a particular location... need to make a room for that
```

<a id="sym-1805680"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::BlockInnerIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 980 · function

```
Eigen::BlockSparseMatrix::BlockInnerIterator::BlockInnerIterator(const BlockSparseMatrix & mat,const Index outer)
```

AST · строки 980–985

```
981 Инициализирует — : m_mat(mat),m_outer(outer), m_id(mat.m_outerIndex[outer]), m_end(mat.m_outerIndex[outer+1])
984 Пустое тело функции.
```

<a id="sym-1805681"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 987 · function

```
BlockInnerIterator & Eigen::BlockSparseMatrix::BlockInnerIterator::operator ++()
```

Границы Ctags · строки 987–987

```
987 Операция — m_id++
987 Возвращает *this
```

<a id="sym-1805682"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::value

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 989 · function

```
const Map<const BlockScalar> Eigen::BlockSparseMatrix::BlockInnerIterator::value() const
```

AST · строки 989–993

```
991 Возвращает Map<const BlockScalar>(&(m_mat.m_values[m_mat.blockPtr(m_id)]), rows(),cols())
```

<a id="sym-1805683"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::valueRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 994 · function

```
Map<BlockScalar> Eigen::BlockSparseMatrix::BlockInnerIterator::valueRef()
```

AST · строки 994–998

```
996 Возвращает Map<BlockScalar>(&(m_mat.m_values[m_mat.blockPtr(m_id)]), rows(),cols())
```

<a id="sym-1805684"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::index

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1000 · function

```
Index Eigen::BlockSparseMatrix::BlockInnerIterator::index() const
```

Возвращает результат индексирования m_mat.m_indices значением m_id. Проверка допустимости индекса внутри оператора [] зависит от типа m_mat.m_indices.

AST · строки 1000–1000

```
1000 Возвращает m_mat.m_indices[m_id]
```

<a id="sym-1805685"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::outer

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1001 · function

```
Index Eigen::BlockSparseMatrix::BlockInnerIterator::outer() const
```

AST · строки 1001–1001

```
1001 Возвращает m_outer
```

<a id="sym-1805686"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::row

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1003 · function

```
Index Eigen::BlockSparseMatrix::BlockInnerIterator::row() const
```

Возвращает результат index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1003

```
1003 Возвращает index()
```

<a id="sym-1805687"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::col

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1005 · function

```
Index Eigen::BlockSparseMatrix::BlockInnerIterator::col() const
```

Возвращает результат outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1005–1005

```
1005 Возвращает outer()
```

<a id="sym-1805688"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1007 · function

```
Index Eigen::BlockSparseMatrix::BlockInnerIterator::rows() const
```

AST · строки 1007–1007

```
1007 Возвращает (m_mat.m_blockSize==Dynamic) ? (m_mat.m_innerOffset[index()+1] - m_mat.m_innerOffset[index()]) : m_mat.m_blockSize
```

<a id="sym-1805689"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1009 · function

```
Index Eigen::BlockSparseMatrix::BlockInnerIterator::cols() const
```

AST · строки 1009–1009

```
1009 Возвращает (m_mat.m_blockSize==Dynamic) ? (m_mat.m_outerOffset[m_outer+1]-m_mat.m_outerOffset[m_outer]) : m_mat.m_blockSize
```

<a id="sym-1805690"></a>

## Eigen::BlockSparseMatrix::BlockInnerIterator::operator bool

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1010 · function

```
Eigen::BlockSparseMatrix::BlockInnerIterator::operator bool() const
```

Границы Ctags · строки 1010–1010

```
1010 Возвращает (m_id < m_end)
```

<a id="sym-1805691"></a>

## Eigen::BlockSparseMatrix::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1023 · function

```
Eigen::BlockSparseMatrix::InnerIterator::InnerIterator(const BlockSparseMatrix & mat,Index outer)
```

AST · строки 1023–1034

```
1024 Инициализирует — : m_mat(mat),m_outerB(mat.outerToBlock(outer)),m_outer(outer), itb(mat, mat.outerToBlock(outer)), m_offset(outer - mat.blockOuterIndex(m_outerB))
1028 Если (itb)
1030   Записывает в m_id значение m_mat.blockInnerIndex(itb.index())
1031   Записывает в m_start значение m_id
1032   Записывает в m_end значение m_mat.blockInnerIndex(itb.index()+1)
```

<a id="sym-1805692"></a>

## Eigen::BlockSparseMatrix::InnerIterator::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1035 · function

```
InnerIterator & Eigen::BlockSparseMatrix::InnerIterator::operator ++()
```

Границы Ctags · строки 1035–1049

```
1037 Операция — m_id++
1038 Если (m_id >= m_end)
1040   Операция — ++itb
1041   Если (itb)
1043     Записывает в m_id значение m_mat.blockInnerIndex(itb.index())
1044     Записывает в m_start значение m_id
1045     Записывает в m_end значение m_mat.blockInnerIndex(itb.index()+1)
1048 Возвращает *this
```

<a id="sym-1805693"></a>

## Eigen::BlockSparseMatrix::InnerIterator::value

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1050 · function

```
const Scalar & Eigen::BlockSparseMatrix::InnerIterator::value() const
```

Границы Ctags · строки 1050–1053

```
1052 Возвращает itb.value().coeff(m_id - m_start, m_offset)
```

<a id="sym-1805694"></a>

## Eigen::BlockSparseMatrix::InnerIterator::valueRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1054 · function

```
Scalar & Eigen::BlockSparseMatrix::InnerIterator::valueRef()
```

Границы Ctags · строки 1054–1057

```
1056 Возвращает itb.valueRef().coeff(m_id - m_start, m_offset)
```

<a id="sym-1805695"></a>

## Eigen::BlockSparseMatrix::InnerIterator::index

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1058 · function

```
Index Eigen::BlockSparseMatrix::InnerIterator::index() const
```

AST · строки 1058–1058

```
1058 Возвращает m_id
```

<a id="sym-1805696"></a>

## Eigen::BlockSparseMatrix::InnerIterator::outer

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1059 · function

```
Index Eigen::BlockSparseMatrix::InnerIterator::outer() const
```

AST · строки 1059–1059

```
1059 Возвращает m_outer
```

<a id="sym-1805697"></a>

## Eigen::BlockSparseMatrix::InnerIterator::col

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1060 · function

```
Index Eigen::BlockSparseMatrix::InnerIterator::col() const
```

Возвращает результат outer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1060

```
1060 Возвращает outer()
```

<a id="sym-1805698"></a>

## Eigen::BlockSparseMatrix::InnerIterator::row

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1061 · function

```
Index Eigen::BlockSparseMatrix::InnerIterator::row() const
```

Возвращает результат index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1061

```
1061 Возвращает index()
```

<a id="sym-1805699"></a>

## Eigen::BlockSparseMatrix::InnerIterator::operator bool

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/BlockSparseMatrix.h, строка 1062 · function

```
Eigen::BlockSparseMatrix::InnerIterator::operator bool() const
```

Границы Ctags · строки 1062–1065

```
1064 Возвращает itb
```

<a id="sym-1805700"></a>

## Eigen::DynamicSparseMatrix::rows

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 82 · function

```
Index Eigen::DynamicSparseMatrix::rows() const
```

AST · строки 82–82

```
82 Возвращает IsRowMajor ? outerSize() : m_innerSize
```

<a id="sym-1805701"></a>

## Eigen::DynamicSparseMatrix::cols

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 83 · function

```
Index Eigen::DynamicSparseMatrix::cols() const
```

AST · строки 83–83

```
83 Возвращает IsRowMajor ? m_innerSize : outerSize()
```

<a id="sym-1805702"></a>

## Eigen::DynamicSparseMatrix::innerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 84 · function

```
Index Eigen::DynamicSparseMatrix::innerSize() const
```

AST · строки 84–84

```
84 Возвращает m_innerSize
```

<a id="sym-1805703"></a>

## Eigen::DynamicSparseMatrix::outerSize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 85 · function

```
Index Eigen::DynamicSparseMatrix::outerSize() const
```

AST · строки 85–85

```
85 Возвращает convert_index(m_data.size())
```

<a id="sym-1805704"></a>

## Eigen::DynamicSparseMatrix::innerNonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 86 · function

```
Index Eigen::DynamicSparseMatrix::innerNonZeros(Index j) const
```

AST · строки 86–86

```
86 Возвращает m_data[j].size()
```

<a id="sym-1805705"></a>

## Eigen::DynamicSparseMatrix::_data

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 88 · function

```
std::vector<internal::CompressedStorage<Scalar,StorageIndex>> & Eigen::DynamicSparseMatrix::_data()
```

Границы Ctags · строки 88–88

```
88 Возвращает m_data
```

<a id="sym-1805706"></a>

## Eigen::DynamicSparseMatrix::_data

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 89 · function

```
const std::vector<internal::CompressedStorage<Scalar,StorageIndex>> & Eigen::DynamicSparseMatrix::_data() const
```

Границы Ctags · строки 89–89

```
89 Возвращает m_data
```

<a id="sym-1805707"></a>

## Eigen::DynamicSparseMatrix::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 94 · function

```
Scalar Eigen::DynamicSparseMatrix::coeff(Index row,Index col) const
```

AST · строки 94–99

```
96 Объявляет — const Index outer = IsRowMajor ? row : col;
97 Объявляет — const Index inner = IsRowMajor ? col : row;
98 Возвращает m_data[outer].at(inner)
```

<a id="sym-1805708"></a>

## Eigen::DynamicSparseMatrix::coeffRef

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 105 · function

```
Scalar & Eigen::DynamicSparseMatrix::coeffRef(Index row,Index col)
```

Границы Ctags · строки 105–110

```
107 Объявляет — const Index outer = IsRowMajor ? row : col;
108 Объявляет — const Index inner = IsRowMajor ? col : row;
109 Возвращает m_data[outer].atWithInsertion(inner)
```

<a id="sym-1805709"></a>

## Eigen::DynamicSparseMatrix::setZero

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 115 · function

```
void Eigen::DynamicSparseMatrix::setZero()
```

AST · строки 115–119

```
117 Цикл — for (Index j=0; j<outerSize(); ++j)
118   Вызывает m_data[j].clear()
```

<a id="sym-1805710"></a>

## Eigen::DynamicSparseMatrix::nonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 122 · function

```
Index Eigen::DynamicSparseMatrix::nonZeros() const
```

AST · строки 122–128

```
124 Объявляет — Index res = 0;
125 Цикл — for (Index j=0; j<outerSize(); ++j)
126   Обновляет res операцией += с m_data[j].size()
127 Возвращает res
```

<a id="sym-1805711"></a>

## Eigen::DynamicSparseMatrix::reserve

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 132 · function

```
void Eigen::DynamicSparseMatrix::reserve(Index reserveSize=1000)
```

AST · строки 132–142

```
134 Если (outerSize()>0)
136   Объявляет — Index reserveSizePerVector = (std::max)(reserveSize/outerSize(),Index(4));
137   Цикл — for (Index j=0; j<outerSize(); ++j)
139     Вызывает m_data[j].reserve(reserveSizePerVector)
```

<a id="sym-1805712"></a>

## Eigen::DynamicSparseMatrix::startVec

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 145 · function

```
void Eigen::DynamicSparseMatrix::startVec(Index)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1805713"></a>

## Eigen::DynamicSparseMatrix::insertBack

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 152 · function

```
Scalar & Eigen::DynamicSparseMatrix::insertBack(Index row,Index col)
```

Возвращает результат insertBackByOuterInner с аргументами IsRowMajor?row:col, IsRowMajor?col:row. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает insertBackByOuterInner(IsRowMajor?row:col, IsRowMajor?col:row)
```

<a id="sym-1805714"></a>

## Eigen::DynamicSparseMatrix::insertBackByOuterInner

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 158 · function

```
Scalar & Eigen::DynamicSparseMatrix::insertBackByOuterInner(Index outer,Index inner)
```

Границы Ctags · строки 158–165

```
160 Вызывает eigen_assert(outer<Index(m_data.size()) && inner<m_innerSize && "out of range")
161 Вызывает eigen_assert(((m_data[outer].size()==0) || (m_data[outer].index(m_data[outer].size()-1)<inner)) && "wrong sorted insertion")
163 Вызывает m_data[outer].append(0, inner)
164 Возвращает m_data[outer].value(m_data[outer].size()-1)
```

<a id="sym-1805715"></a>

## Eigen::DynamicSparseMatrix::insert

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 167 · function

```
Scalar & Eigen::DynamicSparseMatrix::insert(Index row,Index col)
```

Границы Ctags · строки 167–185

```
169 Объявляет — const Index outer = IsRowMajor ? row : col;
170 Объявляет — const Index inner = IsRowMajor ? col : row;
172 Объявляет — Index startId = 0;
173 Объявляет — Index id = static_cast<Index>(m_data[outer].size()) - 1;
174 Вызывает m_data[outer].resize(id+2,1)
176 Цикл с условием — while ( (id >= startId) && (m_data[outer].index(id) > inner) )
178   Записывает в m_data[outer].index(id+1) значение m_data[outer].index(id)
179   Записывает в m_data[outer].value(id+1) значение m_data[outer].value(id)
180   Операция — --id
182 Записывает в m_data[outer].index(id+1) значение inner
183 Записывает в m_data[outer].value(id+1) значение 0
184 Возвращает m_data[outer].value(id+1)
```

<a id="sym-1805716"></a>

## Eigen::DynamicSparseMatrix::finalize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 188 · function

```
void Eigen::DynamicSparseMatrix::finalize()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1805717"></a>

## Eigen::DynamicSparseMatrix::prune

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 191 · function

```
void Eigen::DynamicSparseMatrix::prune(Scalar reference,RealScalar epsilon=NumTraits<RealScalar>::dummy_precision ())
```

AST · строки 191–195

```
193 Цикл — for (Index j=0; j<outerSize(); ++j)
194   Вызывает m_data[j].prune(reference,epsilon)
```

<a id="sym-1805718"></a>

## Eigen::DynamicSparseMatrix::resize

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 199 · function

```
void Eigen::DynamicSparseMatrix::resize(Index rows,Index cols)
```

AST · строки 199–208

```
201 Объявляет — const Index outerSize = IsRowMajor ? rows : cols;
202 Записывает в m_innerSize значение convert_index(IsRowMajor ? cols : rows)
203 Вызывает setZero()
204 Если (Index(m_data.size()) != outerSize)
206   Вызывает m_data.resize(outerSize)
```

<a id="sym-1805719"></a>

## Eigen::DynamicSparseMatrix::resizeAndKeepData

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 210 · function

```
void Eigen::DynamicSparseMatrix::resizeAndKeepData(Index rows,Index cols)
```

AST · строки 210–225

```
212 Объявляет — const Index outerSize = IsRowMajor ? rows : cols;
213 Объявляет — const Index innerSize = IsRowMajor ? cols : rows;
214 Если (m_innerSize>innerSize)
219   Вызывает exit(2)
221 Если (m_data.size() != outerSize)
223   Вызывает m_data.resize(outerSize)
```

<a id="sym-1805720"></a>

## Eigen::DynamicSparseMatrix::DynamicSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 228 · function

```
EIGEN_DEPRECATED Eigen::DynamicSparseMatrix::DynamicSparseMatrix()
```

Границы Ctags с фрагментами · строки 228–235

```
231 Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
232   Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
234 Вызывает eigen_assert(innerSize()==0 && outerSize()==0)
```

<a id="sym-1805721"></a>

## Eigen::DynamicSparseMatrix::DynamicSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 238 · function

```
EIGEN_DEPRECATED Eigen::DynamicSparseMatrix::DynamicSparseMatrix(Index rows,Index cols)
```

Границы Ctags с фрагментами · строки 238–245

```
241 Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
242   Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
244 Вызывает resize(rows, cols)
```

<a id="sym-1805722"></a>

## Eigen::DynamicSparseMatrix::DynamicSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 249 · function

```
EIGEN_DEPRECATED Eigen::DynamicSparseMatrix::DynamicSparseMatrix(const SparseMatrixBase<OtherDerived> & other)
```

Границы Ctags с фрагментами · строки 249–256

```
252 Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
253   Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
255 Вызывает Base::operator=(other.derived())
```

<a id="sym-1805723"></a>

## Eigen::DynamicSparseMatrix::DynamicSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 258 · function

```
Eigen::DynamicSparseMatrix::DynamicSparseMatrix(const DynamicSparseMatrix & other)
```

AST с фрагментами · строки 258–265

```
259 Инициализирует — : Base(), m_innerSize(0)
261 Ветка препроцессора — #ifdef EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
262   Операция — EIGEN_SPARSE_CREATE_TEMPORARY_PLUGIN
264 Записывает в *this значение other.derived()
```

<a id="sym-1805724"></a>

## Eigen::DynamicSparseMatrix::swap

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 267 · function

```
void Eigen::DynamicSparseMatrix::swap(DynamicSparseMatrix & other)
```

AST · строки 267–273

```
270 Вызывает std::swap(m_innerSize, other.m_innerSize)
272 Вызывает m_data.swap(other.m_data)
```

<a id="sym-1805725"></a>

## Eigen::DynamicSparseMatrix::operator =

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 275 · function

```
DynamicSparseMatrix & Eigen::DynamicSparseMatrix::operator =(const DynamicSparseMatrix & other)
```

Границы Ctags · строки 275–287

```
277 Если (other.isRValue())
279   Вызывает swap(other.const_cast_derived())
281 Иначе
283   Вызывает resize(other.rows(), other.cols())
284   Записывает в m_data значение other.m_data
286 Возвращает *this
```

<a id="sym-1805726"></a>

## Eigen::DynamicSparseMatrix::~DynamicSparseMatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 290 · function

```
Eigen::DynamicSparseMatrix::~DynamicSparseMatrix()
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-1805727"></a>

## Eigen::DynamicSparseMatrix::startFill

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 296 · function

```
EIGEN_DEPRECATED void Eigen::DynamicSparseMatrix::startFill(Index reserveSize=1000)
```

AST · строки 296–300

```
298 Вызывает setZero()
299 Вызывает reserve(reserveSize)
```

<a id="sym-1805728"></a>

## Eigen::DynamicSparseMatrix::fill

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 311 · function

```
EIGEN_DEPRECATED Scalar & Eigen::DynamicSparseMatrix::fill(Index row,Index col)
```

Границы Ctags · строки 311–316

```
313 Объявляет — const Index outer = IsRowMajor ? row : col;
314 Объявляет — const Index inner = IsRowMajor ? col : row;
315 Возвращает insertBack(outer,inner)
```

<a id="sym-1805729"></a>

## Eigen::DynamicSparseMatrix::fillrand

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 323 · function

```
EIGEN_DEPRECATED Scalar & Eigen::DynamicSparseMatrix::fillrand(Index row,Index col)
```

Возвращает результат insert с аргументами row,col. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 323–326

```
325 Возвращает insert(row,col)
```

<a id="sym-1805730"></a>

## Eigen::DynamicSparseMatrix::endFill

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 330 · function

```
EIGEN_DEPRECATED void Eigen::DynamicSparseMatrix::endFill()
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1805731"></a>

## Eigen::DynamicSparseMatrix::InnerIterator::InnerIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 342 · function

```
Eigen::DynamicSparseMatrix::InnerIterator::InnerIterator(const DynamicSparseMatrix & mat,Index outer)
```

AST · строки 342–344

```
343 Инициализирует — : Base(mat.m_data[outer]), m_outer(outer)
344 Пустое тело функции.
```

<a id="sym-1805732"></a>

## Eigen::DynamicSparseMatrix::InnerIterator::row

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 346 · function

```
Index Eigen::DynamicSparseMatrix::InnerIterator::row() const
```

AST · строки 346–346

```
346 Возвращает IsRowMajor ? m_outer : Base::index()
```

<a id="sym-1805733"></a>

## Eigen::DynamicSparseMatrix::InnerIterator::col

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 347 · function

```
Index Eigen::DynamicSparseMatrix::InnerIterator::col() const
```

AST · строки 347–347

```
347 Возвращает IsRowMajor ? Base::index() : m_outer
```

<a id="sym-1805734"></a>

## Eigen::DynamicSparseMatrix::InnerIterator::outer

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 348 · function

```
Index Eigen::DynamicSparseMatrix::InnerIterator::outer() const
```

AST · строки 348–348

```
348 Возвращает m_outer
```

<a id="sym-1805735"></a>

## Eigen::DynamicSparseMatrix::ReverseInnerIterator::ReverseInnerIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 359 · function

```
Eigen::DynamicSparseMatrix::ReverseInnerIterator::ReverseInnerIterator(const DynamicSparseMatrix & mat,Index outer)
```

AST · строки 359–361

```
360 Инициализирует — : Base(mat.m_data[outer]), m_outer(outer)
361 Пустое тело функции.
```

<a id="sym-1805736"></a>

## Eigen::DynamicSparseMatrix::ReverseInnerIterator::row

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 363 · function

```
Index Eigen::DynamicSparseMatrix::ReverseInnerIterator::row() const
```

AST · строки 363–363

```
363 Возвращает IsRowMajor ? m_outer : Base::index()
```

<a id="sym-1805737"></a>

## Eigen::DynamicSparseMatrix::ReverseInnerIterator::col

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 364 · function

```
Index Eigen::DynamicSparseMatrix::ReverseInnerIterator::col() const
```

AST · строки 364–364

```
364 Возвращает IsRowMajor ? Base::index() : m_outer
```

<a id="sym-1805738"></a>

## Eigen::DynamicSparseMatrix::ReverseInnerIterator::outer

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 365 · function

```
Index Eigen::DynamicSparseMatrix::ReverseInnerIterator::outer() const
```

AST · строки 365–365

```
365 Возвращает m_outer
```

<a id="sym-1805739"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 387 · function

```
Eigen::internal::evaluator::evaluator()
```

AST · строки 387–387

```
387 Инициализирует — : m_matrix(0)
387 Пустое тело функции.
```

<a id="sym-1805740"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 388 · function

```
Eigen::internal::evaluator::evaluator(const SparseMatrixType & mat)
```

AST · строки 388–388

```
388 Инициализирует — : m_matrix(&mat)
388 Пустое тело функции.
```

<a id="sym-1805741"></a>

## Eigen::internal::evaluator::operator SparseMatrixType&

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 390 · function

```
Eigen::internal::evaluator::operator SparseMatrixType&()
```

Возвращает результат m_matrix->const_cast_derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 390–390

```
390 Возвращает m_matrix->const_cast_derived()
```

<a id="sym-1805742"></a>

## Eigen::internal::evaluator::operator const SparseMatrixType&

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 391 · function

```
Eigen::internal::evaluator::operator const SparseMatrixType&() const
```

Границы Ctags · строки 391–391

```
391 Возвращает *m_matrix
```

<a id="sym-1805743"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 393 · function

```
Scalar Eigen::internal::evaluator::coeff(Index row,Index col) const
```

Возвращает результат m_matrix->coeff с аргументами row,col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает m_matrix->coeff(row,col)
```

<a id="sym-1805744"></a>

## Eigen::internal::evaluator::nonZerosEstimate

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/DynamicSparseMatrix.h, строка 395 · function

```
Index Eigen::internal::evaluator::nonZerosEstimate() const
```

Возвращает результат m_matrix->nonZeros без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает m_matrix->nonZeros()
```

<a id="sym-1805745"></a>

## Eigen::internal::GetMarketLine

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 22 · function

```
void Eigen::internal::GetMarketLine(const char * line,StorageIndex & i,StorageIndex & j,Scalar & value)
```

AST · строки 22–26

```
24 Объявляет — std::stringstream sline(line);
25 Операция — sline >> i >> j >> value
```

<a id="sym-1805746"></a>

## Eigen::internal::GetMarketLine

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 28 · function

```
void Eigen::internal::GetMarketLine(const char * line,int & i,int & j,float & value)
```

Передаёт управление std::sscanf с аргументами line, "%d %d %g", &i, &j, &value. Сам вызов записан как отдельная инструкция.

AST · строки 28–29

```
29 Вызывает std::sscanf(line, "%d %d %g", &i, &j, &value)
```

<a id="sym-1805747"></a>

## Eigen::internal::GetMarketLine

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 31 · function

```
void Eigen::internal::GetMarketLine(const char * line,int & i,int & j,double & value)
```

Передаёт управление std::sscanf с аргументами line, "%d %d %lg", &i, &j, &value. Сам вызов записан как отдельная инструкция.

AST · строки 31–32

```
32 Вызывает std::sscanf(line, "%d %d %lg", &i, &j, &value)
```

<a id="sym-1805748"></a>

## Eigen::internal::GetMarketLine

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 34 · function

```
void Eigen::internal::GetMarketLine(const char * line,int & i,int & j,std::complex<float> & value)
```

AST · строки 34–35

```
35 Вызывает std::sscanf(line, "%d %d %g %g", &i, &j, &numext::real_ref(value), &numext::imag_ref(value))
```

<a id="sym-1805749"></a>

## Eigen::internal::GetMarketLine

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 37 · function

```
void Eigen::internal::GetMarketLine(const char * line,int & i,int & j,std::complex<double> & value)
```

AST · строки 37–38

```
38 Вызывает std::sscanf(line, "%d %d %lg %lg", &i, &j, &numext::real_ref(value), &numext::imag_ref(value))
```

<a id="sym-1805750"></a>

## Eigen::internal::GetMarketLine

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 41 · function

```
void Eigen::internal::GetMarketLine(const char * line,StorageIndex & i,StorageIndex & j,std::complex<Scalar> & value)
```

AST · строки 41–47

```
43 Объявляет — std::stringstream sline(line);
44 Объявляет — Scalar valR, valI;
45 Операция — sline >> i >> j >> valR >> valI
46 Записывает в value значение std::complex<Scalar>(valR,valI)
```

<a id="sym-1805751"></a>

## Eigen::internal::GetVectorElt

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 50 · function

```
void Eigen::internal::GetVectorElt(const std::string & line,RealScalar & val)
```

AST · строки 50–54

```
52 Объявляет — std::istringstream newline(line);
53 Операция — newline >> val
```

<a id="sym-1805752"></a>

## Eigen::internal::GetVectorElt

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 57 · function

```
void Eigen::internal::GetVectorElt(const std::string & line,std::complex<RealScalar> & val)
```

AST · строки 57–63

```
59 Объявляет — RealScalar valR, valI;
60 Объявляет — std::istringstream newline(line);
61 Операция — newline >> valR >> valI
62 Записывает в val значение std::complex<RealScalar>(valR, valI)
```

<a id="sym-1805753"></a>

## Eigen::internal::putMarketHeader

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 66 · function

```
void Eigen::internal::putMarketHeader(std::string & header,int sym)
```

AST · строки 66–82

```
68 Записывает в header значение "%%MatrixMarket matrix coordinate "
69 Если (internal::is_same<Scalar, std::complex<float> >::value || internal::is_same<Scalar, std::complex<double> >::value)
71   Обновляет header операцией += с " complex"
72   Если (sym == Symmetric)
72     Обновляет header операцией += с " symmetric"
73   Иначе
73     Если (sym == SelfAdjoint)
73       Обновляет header операцией += с " Hermitian"
74     Иначе
74       Обновляет header операцией += с " general"
76 Иначе
78   Обновляет header операцией += с " real"
79   Если (sym == Symmetric)
79     Обновляет header операцией += с " symmetric"
80   Иначе
80     Обновляет header операцией += с " general"
```

<a id="sym-1805754"></a>

## Eigen::internal::PutMatrixElt

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 85 · function

```
void Eigen::internal::PutMatrixElt(Scalar value,StorageIndex row,StorageIndex col,std::ofstream & out)
```

AST · строки 85–88

```
87 Операция — out << row << " "<< col << " " << value << "\n"
```

<a id="sym-1805755"></a>

## Eigen::internal::PutMatrixElt

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 90 · function

```
void Eigen::internal::PutMatrixElt(std::complex<Scalar> value,StorageIndex row,StorageIndex col,std::ofstream & out)
```

AST · строки 90–93

```
92 Операция — out << row << " " << col << " " << value.real() << " " << value.imag() << "\n"
```

<a id="sym-1805756"></a>

## Eigen::internal::putVectorElt

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 97 · function

```
void Eigen::internal::putVectorElt(Scalar value,std::ofstream & out)
```

AST · строки 97–100

```
99 Операция — out << value << "\n"
```

<a id="sym-1805757"></a>

## Eigen::internal::putVectorElt

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 102 · function

```
void Eigen::internal::putVectorElt(std::complex<Scalar> value,std::ofstream & out)
```

AST · строки 102–105

```
104 Операция — out << value.real() << " " << value.imag()<< "\n"
```

<a id="sym-1805758"></a>

## Eigen::getMarketHeader

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 109 · function

```
bool Eigen::getMarketHeader(const std::string & filename,int & sym,bool & iscomplex,bool & isvector)
```

AST · строки 109–131

```
111 Записывает в sym значение 0
112 Записывает в iscomplex значение false
113 Записывает в isvector значение false
114 Объявляет — std::ifstream in(filename.c_str(),std::ios::in);
115 Если (!in)
116   Возвращает false
118 Объявляет — std::string line;
120 Вызывает std::getline(in, line)
120 Вызывает eigen_assert(in.good())
122 Объявляет — std::stringstream fmtline(line);
123 Объявляет — std::string substr[5];
124 Операция — fmtline>> substr[0] >> substr[1] >> substr[2] >> substr[3] >> substr[4]
125 Если (substr[2].compare("array") == 0)
125   Записывает в isvector значение true
126 Если (substr[3].compare("complex") == 0)
126   Записывает в iscomplex значение true
127 Если (substr[4].compare("symmetric") == 0)
127   Записывает в sym значение Symmetric
128 Иначе
128   Если (substr[4].compare("Hermitian") == 0)
128     Записывает в sym значение SelfAdjoint
130 Возвращает true
```

<a id="sym-1805759"></a>

## Eigen::loadMarket

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 134 · function

```
bool Eigen::loadMarket(SparseMatrixType & mat,const std::string & filename)
```

AST · строки 134–197

```
136 Операция — typedef typename SparseMatrixType::Scalar Scalar;
137 Операция — typedef typename SparseMatrixType::StorageIndex StorageIndex;
138 Объявляет — std::ifstream input(filename.c_str(),std::ios::in);
139 Если (!input)
140   Возвращает false
142 Объявляет — char rdbuffer[4096];
143 Вызывает input.rdbuf()->pubsetbuf(rdbuffer, 4096)
145 Объявляет — const int maxBuffersize = 2048;
146 Объявляет — char buffer[maxBuffersize];
148 Объявляет — bool readsizes = false;
150 Операция — typedef Triplet<Scalar,StorageIndex> T;
151 Объявляет — std::vector<T> elements;
153 Объявляет — Index M(-1), N(-1), NNZ(-1);
154 Объявляет — Index count = 0;
155 Цикл с условием — while(input.getline(buffer, maxBuffersize))
159   Если (buffer[0]=='%')
160     Переходит к следующей итерации — continue;
162   Если (!readsizes)
164     Объявляет — std::stringstream line(buffer);
165     Операция — line >> M >> N >> NNZ
166     Если (M > 0 && N > 0)
168       Записывает в readsizes значение true
169       Вызывает mat.resize(M,N)
170       Вызывает mat.reserve(NNZ)
173   Иначе
175     Объявляет — StorageIndex i(-1), j(-1);
176     Объявляет — Scalar value;
177     Вызывает internal::GetMarketLine(buffer, i, j, value)
179     Операция — i--
180     Операция — j--
181     Если (i>=0 && j>=0 && i<M && j<N)
183       Операция — ++count
184       Вызывает elements.push_back(T(i,j,value))
186     Иначе
187       Операция — std::cerr << "Invalid read: " << i << "," << j << "\n"
191 Вызывает mat.setFromTriplets(elements.begin(), elements.end())
192 Если (count!=NNZ)
193   Операция — std::cerr << count << "!=" << NNZ << "\n"
195 Вызывает input.close()
196 Возвращает true
```

<a id="sym-1805760"></a>

## Eigen::loadMarketVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 200 · function

```
bool Eigen::loadMarketVector(VectorType & vec,const std::string & filename)
```

AST · строки 200–229

```
202 Операция — typedef typename VectorType::Scalar Scalar;
203 Объявляет — std::ifstream in(filename.c_str(), std::ios::in);
204 Если (!in)
205   Возвращает false
207 Объявляет — std::string line;
208 Объявляет — int n(0), col(0);
209 Тело цикла — do
211   Вызывает std::getline(in, line)
211   Вызывает eigen_assert(in.good())
209 Условие продолжения — (line[0] == '%')
213 Объявляет — std::istringstream newline(line);
214 Операция — newline >> n >> col
215 Вызывает eigen_assert(n>0 && col>0)
216 Вызывает vec.resize(n)
217 Объявляет — int i = 0;
218 Объявляет — Scalar value;
219 Цикл с условием — while ( std::getline(in, line) && (i < n) )
220   Вызывает internal::GetVectorElt(line, value)
221   Записывает в vec(i++) значение value
223 Вызывает in.close()
224 Если (i!=n)
225   Операция — std::cerr<< "Unable to read all elements from file " << filename << "\n"
226   Возвращает false
228 Возвращает true
```

<a id="sym-1805761"></a>

## Eigen::saveMarket

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 232 · function

```
bool Eigen::saveMarket(const SparseMatrixType & mat,const std::string & filename,int sym=0)
```

AST · строки 232–255

```
234 Операция — typedef typename SparseMatrixType::Scalar Scalar;
235 Операция — typedef typename SparseMatrixType::RealScalar RealScalar;
236 Объявляет — std::ofstream out(filename.c_str(),std::ios::out);
237 Если (!out)
238   Возвращает false
240 Вызывает out.flags(std::ios_base::scientific)
241 Вызывает out.precision(std::numeric_limits<RealScalar>::digits10 + 2)
242 Объявляет — std::string header;
243 Вызывает internal::putMarketHeader<Scalar>(header, sym)
244 Операция — out << header << std::endl
245 Операция — out << mat.rows() << " " << mat.cols() << " " << mat.nonZeros() << "\n"
246 Объявляет — int count = 0;
247 Цикл — for(int j=0; j<mat.outerSize(); ++j)
248   Цикл — for(typename SparseMatrixType::InnerIterator it(mat,j); it; ++it)
250     Операция — ++ count
251     Вызывает internal::PutMatrixElt(it.value(), it.row()+1, it.col()+1, out)
253 Вызывает out.close()
254 Возвращает true
```

<a id="sym-1805762"></a>

## Eigen::saveMarketVector

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MarketIO.h, строка 258 · function

```
bool Eigen::saveMarketVector(const VectorType & vec,const std::string & filename)
```

AST · строки 258–278

```
260 Операция — typedef typename VectorType::Scalar Scalar;
261 Операция — typedef typename VectorType::RealScalar RealScalar;
262 Объявляет — std::ofstream out(filename.c_str(),std::ios::out);
263 Если (!out)
264   Возвращает false
266 Вызывает out.flags(std::ios_base::scientific)
267 Вызывает out.precision(std::numeric_limits<RealScalar>::digits10 + 2)
268 Если (internal::is_same<Scalar, std::complex<float> >::value || internal::is_same<Scalar, std::complex<double> >::value)
269   Операция — out << "%%MatrixMarket matrix array complex general\n"
270 Иначе
271   Операция — out << "%%MatrixMarket matrix array real general\n"
272 Операция — out << vec.size() << " "<< 1 << "\n"
273 Цикл — for (int i=0; i < vec.size(); i++)
274   Вызывает internal::putVectorElt(vec(i), out)
276 Вызывает out.close()
277 Возвращает true
```

<a id="sym-1805763"></a>

## Eigen::MatrixMarketIterator::MatrixMarketIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 50 · function

```
Eigen::MatrixMarketIterator::MatrixMarketIterator(const std::string & folder)
```

AST · строки 50–56

```
51 Инициализирует — : m_sym(0), m_isvalid(false), m_matIsLoaded(false), m_hasRhs(false), m_hasrefX(false), m_folder(folder)
53 Записывает в m_folder_id значение opendir(folder.c_str())
54 Если (m_folder_id)
55   Вызывает Getnextvalidmatrix()
```

<a id="sym-1805764"></a>

## Eigen::MatrixMarketIterator::~MatrixMarketIterator

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 58 · function

```
Eigen::MatrixMarketIterator::~MatrixMarketIterator()
```

AST · строки 58–61

```
60 Если (m_folder_id)
60   Вызывает closedir(m_folder_id)
```

<a id="sym-1805765"></a>

## Eigen::MatrixMarketIterator::operator ++

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 63 · function

```
MatrixMarketIterator & Eigen::MatrixMarketIterator::operator ++()
```

Границы Ctags · строки 63–70

```
65 Записывает в m_matIsLoaded значение false
66 Записывает в m_hasrefX значение false
67 Записывает в m_hasRhs значение false
68 Вызывает Getnextvalidmatrix()
69 Возвращает *this
```

<a id="sym-1805766"></a>

## Eigen::MatrixMarketIterator::operator bool

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 71 · function

```
Eigen::MatrixMarketIterator::operator bool() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_isvalid
```

<a id="sym-1805767"></a>

## Eigen::MatrixMarketIterator::matrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 74 · function

```
MatrixType & Eigen::MatrixMarketIterator::matrix()
```

Границы Ctags · строки 74–108

```
77 Если (m_matIsLoaded)
77   Возвращает m_mat
79 Объявляет — std::string matrix_file = m_folder + "/" + m_matname + ".mtx";
80 Если ( !loadMarket(m_mat, matrix_file))
82   Операция — std::cerr << "Warning loadMarket failed when loading \"" << matrix_file << "\"" << std::endl
83   Записывает в m_matIsLoaded значение false
84   Возвращает m_mat
86 Записывает в m_matIsLoaded значение true
88 Если (m_sym != NonSymmetric)
91   Объявляет — RealScalar diag_norm = m_mat.diagonal().norm();
92   Объявляет — RealScalar lower_norm = m_mat.template triangularView<Lower>().norm();
93   Объявляет — RealScalar upper_norm = m_mat.template triangularView<Upper>().norm();
94   Если (lower_norm>diag_norm && upper_norm==diag_norm)
97     Объявляет — MatrixType tmp(m_mat);
98     Записывает в m_mat значение tmp.template selfadjointView<Lower>()
100   Иначе
100     Если (upper_norm>diag_norm && lower_norm==diag_norm)
103       Объявляет — MatrixType tmp(m_mat);
104       Записывает в m_mat значение tmp.template selfadjointView<Upper>()
107 Возвращает m_mat
```

<a id="sym-1805768"></a>

## Eigen::MatrixMarketIterator::rhs

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 113 · function

```
VectorType & Eigen::MatrixMarketIterator::rhs()
```

Границы Ctags · строки 113–137

```
116 Если (m_hasRhs)
116   Возвращает m_rhs
118 Объявляет — std::string rhs_file;
119 Записывает в rhs_file значение m_folder + "/" + m_matname + "_b.mtx"
120 Записывает в m_hasRhs значение Fileexists(rhs_file)
121 Если (m_hasRhs)
123   Вызывает m_rhs.resize(m_mat.cols())
124   Записывает в m_hasRhs значение loadMarketVector(m_rhs, rhs_file)
126 Если (!m_hasRhs)
129   Если (!m_matIsLoaded)
129     Вызывает this->matrix()
130   Вызывает m_refX.resize(m_mat.cols())
131   Вызывает m_refX.setRandom()
132   Записывает в m_rhs значение m_mat * m_refX
133   Записывает в m_hasrefX значение true
134   Записывает в m_hasRhs значение true
136 Возвращает m_rhs
```

<a id="sym-1805769"></a>

## Eigen::MatrixMarketIterator::refX

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 145 · function

```
VectorType & Eigen::MatrixMarketIterator::refX()
```

Границы Ctags · строки 145–161

```
148 Если (m_hasrefX)
148   Возвращает m_refX
150 Объявляет — std::string lhs_file;
151 Записывает в lhs_file значение m_folder + "/" + m_matname + "_x.mtx"
152 Записывает в m_hasrefX значение Fileexists(lhs_file)
153 Если (m_hasrefX)
155   Вызывает m_refX.resize(m_mat.cols())
156   Записывает в m_hasrefX значение loadMarketVector(m_refX, lhs_file)
158 Иначе
159   Вызывает m_refX.resize(0)
160 Возвращает m_refX
```

<a id="sym-1805770"></a>

## Eigen::MatrixMarketIterator::matname

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 163 · function

```
std::string & Eigen::MatrixMarketIterator::matname()
```

Границы Ctags · строки 163–163

```
163 Возвращает m_matname
```

<a id="sym-1805771"></a>

## Eigen::MatrixMarketIterator::sym

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 165 · function

```
int Eigen::MatrixMarketIterator::sym()
```

AST · строки 165–165

```
165 Возвращает m_sym
```

<a id="sym-1805772"></a>

## Eigen::MatrixMarketIterator::hasRhs

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 167 · function

```
bool Eigen::MatrixMarketIterator::hasRhs()
```

AST · строки 167–167

```
167 Возвращает m_hasRhs
```

<a id="sym-1805773"></a>

## Eigen::MatrixMarketIterator::hasrefX

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 168 · function

```
bool Eigen::MatrixMarketIterator::hasrefX()
```

AST · строки 168–168

```
168 Возвращает m_hasrefX
```

<a id="sym-1805774"></a>

## Eigen::MatrixMarketIterator::isFolderValid

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 169 · function

```
bool Eigen::MatrixMarketIterator::isFolderValid()
```

Возвращает результат bool с аргументами m_folder_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает bool(m_folder_id)
```

<a id="sym-1805775"></a>

## Eigen::MatrixMarketIterator::Fileexists

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 173 · function

```
bool Eigen::MatrixMarketIterator::Fileexists(std::string file)
```

AST · строки 173–185

```
175 Объявляет — std::ifstream file_id(file.c_str());
176 Если (!file_id.good() )
178   Возвращает false
180 Иначе
182   Вызывает file_id.close()
183   Возвращает true
```

<a id="sym-1805776"></a>

## Eigen::MatrixMarketIterator::Getnextvalidmatrix

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/MatrixMarketIterator.h, строка 187 · function

```
void Eigen::MatrixMarketIterator::Getnextvalidmatrix()
```

AST · строки 187–229

```
189 Записывает в m_isvalid значение false
191 Цикл с условием — while ( (m_curs_id = readdir(m_folder_id)) != NULL)
192   Записывает в m_isvalid значение false
193   Объявляет — std::string curfile;
194   Записывает в curfile значение m_folder + "/" + m_curs_id->d_name
196   Если (m_curs_id->d_type == DT_DIR)
196     Переходит к следующей итерации — continue;
202   Объявляет — bool isvector,iscomplex=false;
203   Если (!getMarketHeader(curfile,m_sym,iscomplex,isvector))
203     Переходит к следующей итерации — continue;
204   Если (isvector)
204     Переходит к следующей итерации — continue;
205   Если (!iscomplex)
207     Если (internal::is_same<Scalar, std::complex<float> >::value || internal::is_same<Scalar, std::complex<double> >::value)
208       Переходит к следующей итерации — continue;
210   Если (iscomplex)
212     Если (internal::is_same<Scalar, float>::value || internal::is_same<Scalar, double>::value)
213       Переходит к следующей итерации — continue;
218   Объявляет — std::string filename = m_curs_id->d_name;
219   Записывает в m_matname значение filename.substr(0, filename.length()-4)
222   Объявляет — size_t found = m_matname.find("SPD");
223   Если ( (found!=std::string::npos) && (m_sym != NonSymmetric) )
224     Записывает в m_sym значение SPD
226   Записывает в m_isvalid значение true
227   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1805777"></a>

## Eigen::StdMapTraits::setInvalidKey

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 33 · function

```
void Eigen::StdMapTraits::setInvalidKey(Type &,const KeyType &)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1805778"></a>

## Eigen::StdUnorderedMapTraits::setInvalidKey

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 61 · function

```
void Eigen::StdUnorderedMapTraits::setInvalidKey(Type &,const KeyType &)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1805779"></a>

## Eigen::GoogleDenseHashMapTraits::setInvalidKey

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 97 · function

```
void Eigen::GoogleDenseHashMapTraits::setInvalidKey(Type & map,const KeyType & k)
```

Передаёт управление map.set_empty_key с аргументами k. Сам вызов записан как отдельная инструкция.

AST · строки 97–98

```
98 Вызывает map.set_empty_key(k)
```

<a id="sym-1805780"></a>

## Eigen::GoogleSparseHashMapTraits::setInvalidKey

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 113 · function

```
void Eigen::GoogleSparseHashMapTraits::setInvalidKey(Type &,const KeyType &)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1805781"></a>

## Eigen::RandomSetter::ScalarWrapper::ScalarWrapper

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 183 · function

```
Eigen::RandomSetter::ScalarWrapper::ScalarWrapper()
```

AST · строки 183–183

```
183 Инициализирует — : value(0)
183 Пустое тело функции.
```

<a id="sym-1805782"></a>

## Eigen::RandomSetter::RandomSetter

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 203 · function

```
Eigen::RandomSetter::RandomSetter(SparseMatrixType & target)
```

AST · строки 203–228

```
204 Инициализирует — : mp_target(&target)
206 Объявляет — const Index outerSize = SwapStorage ? target.innerSize() : target.outerSize();
207 Объявляет — const Index innerSize = SwapStorage ? target.outerSize() : target.innerSize();
208 Записывает в m_outerPackets значение outerSize >> OuterPacketBits
209 Если (outerSize&OuterPacketMask)
210   Обновляет m_outerPackets операцией += с 1
211 Записывает в m_hashmaps значение new HashMapType[m_outerPackets]
213 Объявляет — Index aux = innerSize - 1;
214 Записывает в m_keyBitsOffset значение 0
215 Цикл с условием — while (aux)
217   Операция — ++m_keyBitsOffset
218   Записывает в aux значение aux >> 1
220 Объявляет — KeyType ik = (1<<(OuterPacketBits+m_keyBitsOffset));
221 Цикл — for (Index k=0; k<m_outerPackets; ++k)
222   Вызывает MapTraits<ScalarWrapper>::setInvalidKey(m_hashmaps[k],ik)
225 Цикл — for (Index j=0; j<mp_target->outerSize(); ++j)
226   Цикл — for (typename SparseMatrixType::InnerIterator it(*mp_target,j); it; ++it)
227     Записывает в (*this)(TargetRowMajor?j:it.index(), TargetRowMajor?it.index():j) значение it.value()
```

<a id="sym-1805783"></a>

## Eigen::RandomSetter::~RandomSetter

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 231 · function

```
Eigen::RandomSetter::~RandomSetter()
```

AST · строки 231–312

```
233 Объявляет — KeyType keyBitsMask = (1<<m_keyBitsOffset)-1;
234 Если (!SwapStorage)
236   Вызывает mp_target->setZero()
237   Вызывает mp_target->makeCompressed()
238   Вызывает mp_target->reserve(nonZeros())
239   Объявляет — Index prevOuter = -1;
240   Цикл — for (Index k=0; k<m_outerPackets; ++k)
242     Объявляет — const Index outerOffset = (1<<OuterPacketBits) * k;
243     Объявляет — typename HashMapType::iterator end = m_hashmaps[k].end();
244     Цикл — for (typename HashMapType::iterator it = m_hashmaps[k].begin(); it!=end; ++it)
246       Объявляет — const Index outer = (it->first >> m_keyBitsOffset) + outerOffset;
247       Объявляет — const Index inner = it->first & keyBitsMask;
248       Если (prevOuter!=outer)
250         Цикл — for (Index j=prevOuter+1;j<=outer;++j)
251           Вызывает mp_target->startVec(j)
252         Записывает в prevOuter значение outer
254       Записывает в mp_target->insertBackByOuterInner(outer, inner) значение it->second.value
257   Вызывает mp_target->finalize()
259 Иначе
261   Объявляет — VectorXi positions(mp_target->outerSize());
262   Вызывает positions.setZero()
264   Цикл — for (Index k=0; k<m_outerPackets; ++k)
266     Объявляет — typename HashMapType::iterator end = m_hashmaps[k].end();
267     Цикл — for (typename HashMapType::iterator it = m_hashmaps[k].begin(); it!=end; ++it)
269       Объявляет — const Index outer = it->first & keyBitsMask;
270       Операция — ++positions[outer]
274   Объявляет — StorageIndex count = 0;
275   Цикл — for (Index j=0; j<mp_target->outerSize(); ++j)
277     Объявляет — StorageIndex tmp = positions[j];
278     Записывает в mp_target->outerIndexPtr()[j] значение count
279     Записывает в positions[j] значение count
280     Обновляет count операцией += с tmp
282   Вызывает mp_target->makeCompressed()
283   Записывает в mp_target->outerIndexPtr()[mp_target->outerSize()] значение count
284   Вызывает mp_target->resizeNonZeros(count)
286   Цикл — for (Index k=0; k<m_outerPackets; ++k)
288     Объявляет — const Index outerOffset = (1<<OuterPacketBits) * k;
289     Объявляет — typename HashMapType::iterator end = m_hashmaps[k].end();
290     Цикл — for (typename HashMapType::iterator it = m_hashmaps[k].begin(); it!=end; ++it)
292       Объявляет — const Index inner = (it->first >> m_keyBitsOffset) + outerOffset;
293       Объявляет — const Index outer = it->first & keyBitsMask;
298       Объявляет — Index posStart = mp_target->outerIndexPtr()[outer];
299       Объявляет — Index i = (positions[outer]++) - 1;
300       Цикл с условием — while ( (i >= posStart) && (mp_target->innerIndexPtr()[i] > inner) )
302         Записывает в mp_target->valuePtr()[i+1] значение mp_target->valuePtr()[i]
303         Записывает в mp_target->innerIndexPtr()[i+1] значение mp_target->innerIndexPtr()[i]
304         Операция — --i
306       Записывает в mp_target->innerIndexPtr()[i+1] значение internal::convert_index<StorageIndex>(inner)
307       Записывает в mp_target->valuePtr()[i+1] значение it->second.value
311 Операция — delete[] m_hashmaps
```

<a id="sym-1805784"></a>

## Eigen::RandomSetter::operator () 

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 315 · function

```
Scalar & Eigen::RandomSetter::operator () (Index row,Index col)
```

Границы Ctags · строки 315–323

```
317 Объявляет — const Index outer = SetterRowMajor ? row : col;
318 Объявляет — const Index inner = SetterRowMajor ? col : row;
319 Объявляет — const Index outerMajor = outer >> OuterPacketBits;
320 Объявляет — const Index outerMinor = outer & OuterPacketMask;
321 Объявляет — const KeyType key = internal::convert_index<KeyType>((outerMinor<<m_keyBitsOffset) | inner);
322 Возвращает m_hashmaps[outerMajor][key].value
```

<a id="sym-1805785"></a>

## Eigen::RandomSetter::nonZeros

Source/ThirdParty/Eigen/unsupported/Eigen/src/SparseExtra/RandomSetter.h, строка 330 · function

```
Index Eigen::RandomSetter::nonZeros() const
```

AST · строки 330–336

```
332 Объявляет — Index nz = 0;
333 Цикл — for (Index k=0; k<m_outerPackets; ++k)
334   Обновляет nz операцией += с static_cast<Index>(m_hashmaps[k].size())
335 Возвращает nz
```

<a id="sym-1805786"></a>

## Eigen::bessel_i0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 32 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_i0_op<typename Derived::Scalar>,const Derived> Eigen::bessel_i0(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 32–36

```
33 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_i0_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805787"></a>

## Eigen::bessel_i0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 55 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_i0e_op<typename Derived::Scalar>,const Derived> Eigen::bessel_i0e(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 55–59

```
56 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_i0e_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805788"></a>

## Eigen::bessel_i1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 77 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_i1_op<typename Derived::Scalar>,const Derived> Eigen::bessel_i1(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 77–81

```
78 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_i1_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805789"></a>

## Eigen::bessel_i1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 100 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_i1e_op<typename Derived::Scalar>,const Derived> Eigen::bessel_i1e(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 100–104

```
101 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_i1e_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805790"></a>

## Eigen::bessel_k0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 122 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_k0_op<typename Derived::Scalar>,const Derived> Eigen::bessel_k0(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 122–126

```
123 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_k0_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805791"></a>

## Eigen::bessel_k0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 145 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_k0e_op<typename Derived::Scalar>,const Derived> Eigen::bessel_k0e(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 145–149

```
146 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_k0e_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805792"></a>

## Eigen::bessel_k1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 167 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_k1_op<typename Derived::Scalar>,const Derived> Eigen::bessel_k1(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 167–171

```
168 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_k1_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805793"></a>

## Eigen::bessel_k1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 190 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_k1e_op<typename Derived::Scalar>,const Derived> Eigen::bessel_k1e(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 190–194

```
191 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_k1e_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805794"></a>

## Eigen::bessel_j0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 212 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_j0_op<typename Derived::Scalar>,const Derived> Eigen::bessel_j0(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 212–216

```
213 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_j0_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805795"></a>

## Eigen::bessel_y0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 234 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_y0_op<typename Derived::Scalar>,const Derived> Eigen::bessel_y0(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 234–238

```
235 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_y0_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805796"></a>

## Eigen::bessel_j1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 256 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_j1_op<typename Derived::Scalar>,const Derived> Eigen::bessel_j1(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 256–260

```
257 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_j1_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805797"></a>

## Eigen::bessel_y1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsArrayAPI.h, строка 278 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseUnaryOp<Eigen::internal::scalar_bessel_y1_op<typename Derived::Scalar>,const Derived> Eigen::bessel_y1(const Eigen::ArrayBase<Derived> & x)
```

AST · строки 278–282

```
279 Возвращает Eigen::CwiseUnaryOp< Eigen::internal::scalar_bessel_y1_op<typename Derived::Scalar>, const Derived>(x.derived())
```

<a id="sym-1805798"></a>

## Eigen::numext::bessel_i0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 16 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_i0(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 16–18

```
17 Возвращает Eigen::bfloat16(Eigen::numext::bessel_i0(static_cast<float>(x)))
```

<a id="sym-1805799"></a>

## Eigen::numext::bessel_i0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 20 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_i0e(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 20–22

```
21 Возвращает Eigen::bfloat16(Eigen::numext::bessel_i0e(static_cast<float>(x)))
```

<a id="sym-1805800"></a>

## Eigen::numext::bessel_i1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 24 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_i1(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 24–26

```
25 Возвращает Eigen::bfloat16(Eigen::numext::bessel_i1(static_cast<float>(x)))
```

<a id="sym-1805801"></a>

## Eigen::numext::bessel_i1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 28 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_i1e(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 28–30

```
29 Возвращает Eigen::bfloat16(Eigen::numext::bessel_i1e(static_cast<float>(x)))
```

<a id="sym-1805802"></a>

## Eigen::numext::bessel_j0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 32 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_j0(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 32–34

```
33 Возвращает Eigen::bfloat16(Eigen::numext::bessel_j0(static_cast<float>(x)))
```

<a id="sym-1805803"></a>

## Eigen::numext::bessel_j1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 36 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_j1(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 36–38

```
37 Возвращает Eigen::bfloat16(Eigen::numext::bessel_j1(static_cast<float>(x)))
```

<a id="sym-1805804"></a>

## Eigen::numext::bessel_y0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 40 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_y0(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 40–42

```
41 Возвращает Eigen::bfloat16(Eigen::numext::bessel_y0(static_cast<float>(x)))
```

<a id="sym-1805805"></a>

## Eigen::numext::bessel_y1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 44 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_y1(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 44–46

```
45 Возвращает Eigen::bfloat16(Eigen::numext::bessel_y1(static_cast<float>(x)))
```

<a id="sym-1805806"></a>

## Eigen::numext::bessel_k0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 48 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_k0(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 48–50

```
49 Возвращает Eigen::bfloat16(Eigen::numext::bessel_k0(static_cast<float>(x)))
```

<a id="sym-1805807"></a>

## Eigen::numext::bessel_k0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 52 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_k0e(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 52–54

```
53 Возвращает Eigen::bfloat16(Eigen::numext::bessel_k0e(static_cast<float>(x)))
```

<a id="sym-1805808"></a>

## Eigen::numext::bessel_k1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 56 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_k1(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 56–58

```
57 Возвращает Eigen::bfloat16(Eigen::numext::bessel_k1(static_cast<float>(x)))
```

<a id="sym-1805809"></a>

## Eigen::numext::bessel_k1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsBFloat16.h, строка 60 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bessel_k1e(const Eigen::bfloat16 & x)
```

Границы Ctags · строки 60–62

```
61 Возвращает Eigen::bfloat16(Eigen::numext::bessel_k1e(static_cast<float>(x)))
```

<a id="sym-1805810"></a>

## Eigen::internal::scalar_bessel_i0_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 25 · function

```
Eigen::internal::scalar_bessel_i0_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_i0_op)
```

Границы Ctags · строки 25–29

```
27 Объявляет — using numext::bessel_i0;
28 Возвращает bessel_i0(x)
```

<a id="sym-1805811"></a>

## Eigen::internal::scalar_bessel_i0_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 31 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_i0_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_i0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает internal::pbessel_i0(x)
```

<a id="sym-1805812"></a>

## Eigen::internal::scalar_bessel_i0e_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 53 · function

```
Eigen::internal::scalar_bessel_i0e_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_i0e_op)
```

Границы Ctags · строки 53–57

```
55 Объявляет — using numext::bessel_i0e;
56 Возвращает bessel_i0e(x)
```

<a id="sym-1805813"></a>

## Eigen::internal::scalar_bessel_i0e_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 59 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_i0e_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_i0e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает internal::pbessel_i0e(x)
```

<a id="sym-1805814"></a>

## Eigen::internal::scalar_bessel_i1_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 80 · function

```
Eigen::internal::scalar_bessel_i1_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_i1_op)
```

Границы Ctags · строки 80–84

```
82 Объявляет — using numext::bessel_i1;
83 Возвращает bessel_i1(x)
```

<a id="sym-1805815"></a>

## Eigen::internal::scalar_bessel_i1_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_i1_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_i1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает internal::pbessel_i1(x)
```

<a id="sym-1805816"></a>

## Eigen::internal::scalar_bessel_i1e_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 108 · function

```
Eigen::internal::scalar_bessel_i1e_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_i1e_op)
```

Границы Ctags · строки 108–112

```
110 Объявляет — using numext::bessel_i1e;
111 Возвращает bessel_i1e(x)
```

<a id="sym-1805817"></a>

## Eigen::internal::scalar_bessel_i1e_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_i1e_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_i1e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает internal::pbessel_i1e(x)
```

<a id="sym-1805818"></a>

## Eigen::internal::scalar_bessel_j0_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 135 · function

```
Eigen::internal::scalar_bessel_j0_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_j0_op)
```

Границы Ctags · строки 135–139

```
137 Объявляет — using numext::bessel_j0;
138 Возвращает bessel_j0(x)
```

<a id="sym-1805819"></a>

## Eigen::internal::scalar_bessel_j0_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 141 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_j0_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_j0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает internal::pbessel_j0(x)
```

<a id="sym-1805820"></a>

## Eigen::internal::scalar_bessel_y0_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 163 · function

```
Eigen::internal::scalar_bessel_y0_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_y0_op)
```

Границы Ctags · строки 163–167

```
165 Объявляет — using numext::bessel_y0;
166 Возвращает bessel_y0(x)
```

<a id="sym-1805821"></a>

## Eigen::internal::scalar_bessel_y0_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_y0_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_y0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает internal::pbessel_y0(x)
```

<a id="sym-1805822"></a>

## Eigen::internal::scalar_bessel_j1_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 191 · function

```
Eigen::internal::scalar_bessel_j1_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_j1_op)
```

Границы Ctags · строки 191–195

```
193 Объявляет — using numext::bessel_j1;
194 Возвращает bessel_j1(x)
```

<a id="sym-1805823"></a>

## Eigen::internal::scalar_bessel_j1_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 197 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_j1_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_j1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–199

```
198 Возвращает internal::pbessel_j1(x)
```

<a id="sym-1805824"></a>

## Eigen::internal::scalar_bessel_y1_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 219 · function

```
Eigen::internal::scalar_bessel_y1_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_y1_op)
```

Границы Ctags · строки 219–223

```
221 Объявляет — using numext::bessel_y1;
222 Возвращает bessel_y1(x)
```

<a id="sym-1805825"></a>

## Eigen::internal::scalar_bessel_y1_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 225 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_y1_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_y1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает internal::pbessel_y1(x)
```

<a id="sym-1805826"></a>

## Eigen::internal::scalar_bessel_k0_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 247 · function

```
Eigen::internal::scalar_bessel_k0_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_k0_op)
```

Границы Ctags · строки 247–251

```
249 Объявляет — using numext::bessel_k0;
250 Возвращает bessel_k0(x)
```

<a id="sym-1805827"></a>

## Eigen::internal::scalar_bessel_k0_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 253 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_k0_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_k0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает internal::pbessel_k0(x)
```

<a id="sym-1805828"></a>

## Eigen::internal::scalar_bessel_k0e_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 275 · function

```
Eigen::internal::scalar_bessel_k0e_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_k0e_op)
```

Границы Ctags · строки 275–279

```
277 Объявляет — using numext::bessel_k0e;
278 Возвращает bessel_k0e(x)
```

<a id="sym-1805829"></a>

## Eigen::internal::scalar_bessel_k0e_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_k0e_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_k0e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает internal::pbessel_k0e(x)
```

<a id="sym-1805830"></a>

## Eigen::internal::scalar_bessel_k1_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 303 · function

```
Eigen::internal::scalar_bessel_k1_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_k1_op)
```

Границы Ctags · строки 303–307

```
305 Объявляет — using numext::bessel_k1;
306 Возвращает bessel_k1(x)
```

<a id="sym-1805831"></a>

## Eigen::internal::scalar_bessel_k1_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 309 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_k1_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_k1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–311

```
310 Возвращает internal::pbessel_k1(x)
```

<a id="sym-1805832"></a>

## Eigen::internal::scalar_bessel_k1e_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 331 · function

```
Eigen::internal::scalar_bessel_k1e_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_bessel_k1e_op)
```

Границы Ctags · строки 331–335

```
333 Объявляет — using numext::bessel_k1e;
334 Возвращает bessel_k1e(x)
```

<a id="sym-1805833"></a>

## Eigen::internal::scalar_bessel_k1e_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsFunctors.h, строка 337 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_bessel_k1e_op::packetOp(const Packet & x) const
```

Возвращает результат internal::pbessel_k1e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает internal::pbessel_k1e(x)
```

<a id="sym-1805834"></a>

## Eigen::numext::bessel_i0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 16 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_i0(const Eigen::half & x)
```

Границы Ctags · строки 16–18

```
17 Возвращает Eigen::half(Eigen::numext::bessel_i0(static_cast<float>(x)))
```

<a id="sym-1805835"></a>

## Eigen::numext::bessel_i0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 20 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_i0e(const Eigen::half & x)
```

Границы Ctags · строки 20–22

```
21 Возвращает Eigen::half(Eigen::numext::bessel_i0e(static_cast<float>(x)))
```

<a id="sym-1805836"></a>

## Eigen::numext::bessel_i1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 24 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_i1(const Eigen::half & x)
```

Границы Ctags · строки 24–26

```
25 Возвращает Eigen::half(Eigen::numext::bessel_i1(static_cast<float>(x)))
```

<a id="sym-1805837"></a>

## Eigen::numext::bessel_i1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 28 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_i1e(const Eigen::half & x)
```

Границы Ctags · строки 28–30

```
29 Возвращает Eigen::half(Eigen::numext::bessel_i1e(static_cast<float>(x)))
```

<a id="sym-1805838"></a>

## Eigen::numext::bessel_j0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 31 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_j0(const Eigen::half & x)
```

Границы Ctags · строки 31–33

```
32 Возвращает Eigen::half(Eigen::numext::bessel_j0(static_cast<float>(x)))
```

<a id="sym-1805839"></a>

## Eigen::numext::bessel_j1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 35 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_j1(const Eigen::half & x)
```

Границы Ctags · строки 35–37

```
36 Возвращает Eigen::half(Eigen::numext::bessel_j1(static_cast<float>(x)))
```

<a id="sym-1805840"></a>

## Eigen::numext::bessel_y0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 39 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_y0(const Eigen::half & x)
```

Границы Ctags · строки 39–41

```
40 Возвращает Eigen::half(Eigen::numext::bessel_y0(static_cast<float>(x)))
```

<a id="sym-1805841"></a>

## Eigen::numext::bessel_y1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 43 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_y1(const Eigen::half & x)
```

Границы Ctags · строки 43–45

```
44 Возвращает Eigen::half(Eigen::numext::bessel_y1(static_cast<float>(x)))
```

<a id="sym-1805842"></a>

## Eigen::numext::bessel_k0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 46 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_k0(const Eigen::half & x)
```

Границы Ctags · строки 46–48

```
47 Возвращает Eigen::half(Eigen::numext::bessel_k0(static_cast<float>(x)))
```

<a id="sym-1805843"></a>

## Eigen::numext::bessel_k0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 50 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_k0e(const Eigen::half & x)
```

Границы Ctags · строки 50–52

```
51 Возвращает Eigen::half(Eigen::numext::bessel_k0e(static_cast<float>(x)))
```

<a id="sym-1805844"></a>

## Eigen::numext::bessel_k1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 54 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_k1(const Eigen::half & x)
```

Границы Ctags · строки 54–56

```
55 Возвращает Eigen::half(Eigen::numext::bessel_k1(static_cast<float>(x)))
```

<a id="sym-1805845"></a>

## Eigen::numext::bessel_k1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsHalf.h, строка 58 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bessel_k1e(const Eigen::half & x)
```

Границы Ctags · строки 58–60

```
59 Возвращает Eigen::half(Eigen::numext::bessel_k1e(static_cast<float>(x)))
```

<a id="sym-1805846"></a>

## Eigen::internal::generic_i0e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 52 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i0e::run(const T &)
```

AST · строки 52–56

```
53 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
55 Возвращает ScalarType(0)
```

<a id="sym-1805847"></a>

## Eigen::internal::generic_i0e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i0e::run(const T & x)
```

AST · строки 62–121

```
96 Объявляет — const float A[] = {-1.30002500998624804212E-8f, 6.04699502254191894932E-8f, -2.67079385394061173391E-7f, 1.11738753912010371815E-6f, -4.41673835845875056359E-6f, 1.64484480707288970893E-5f, -5.75419501008210370398E-5f, 1.88502885095841655729E-4f, -5.76375574538582365885E-4f, 1.63947561694133579842E-3f, -4.32430999505057594430E-3f, 1.05464603945949983183E-2f, -2.37374148058994688156E-2f, 4.93052842396707084878E-2f, -9.49010970480476444210E-2f, 1.71620901522208775349E-1f, -3.04682672343198398683E-1f, 6.76795274409476084995E-1f};
106 Объявляет — const float B[] = {3.39623202570838634515E-9f, 2.26666899049817806459E-8f, 2.04891858946906374183E-7f, 2.89137052083475648297E-6f, 6.88975834691682398426E-5f, 3.36911647825569408990E-3f, 8.04490411014108831608E-1f};
110 Объявляет — T y = pabs(x);
111 Объявляет — T y_le_eight = internal::pchebevl<T, 18>::run( pmadd(pset1<T>(0.5f), y, pset1<T>(-2.0f)), A);
113 Объявляет — T y_gt_eight = pmul( internal::pchebevl<T, 7>::run( psub(pdiv(pset1<T>(32.0f), y), pset1<T>(2.0f)), B), prsqrt(y));
120 Возвращает pselect(pcmp_le(y, pset1<T>(8.0f)), y_le_eight, y_gt_eight)
```

<a id="sym-1805848"></a>

## Eigen::internal::generic_i0e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 127 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i0e::run(const T & x)
```

AST · строки 127–201

```
161 Объявляет — const double A[] = {-4.41534164647933937950E-18, 3.33079451882223809783E-17, -2.43127984654795469359E-16, 1.71539128555513303061E-15, -1.16853328779934516808E-14, 7.67618549860493561688E-14, -4.85644678311192946090E-13, 2.95505266312963983461E-12, -1.72682629144155570723E-11, 9.67580903537323691224E-11, -5.18979560163526290666E-10, 2.65982372468238665035E-9, -1.30002500998624804212E-8, 6.04699502254191894932E-8, -2.67079385394061173391E-7, 1.11738753912010371815E-6, -4.41673835845875056359E-6, 1.64484480707288970893E-5, -5.75419501008210370398E-5, 1.88502885095841655729E-4, -5.76375574538582365885E-4, 1.63947561694133579842E-3, -4.32430999505057594430E-3, 1.05464603945949983183E-2, -2.37374148058994688156E-2, 4.93052842396707084878E-2, -9.49010970480476444210E-2, 1.71620901522208775349E-1, -3.04682672343198398683E-1, 6.76795274409476084995E-1};
176 Объявляет — const double B[] = { -7.23318048787475395456E-18, -4.83050448594418207126E-18, 4.46562142029675999901E-17, 3.46122286769746109310E-17, -2.82762398051658348494E-16, -3.42548561967721913462E-16, 1.77256013305652638360E-15, 3.81168066935262242075E-15, -9.55484669882830764870E-15, -4.15056934728722208663E-14, 1.54008621752140982691E-14, 3.85277838274214270114E-13, 7.18012445138366623367E-13, -1.79417853150680611778E-12, -1.32158118404477131188E-11, -3.14991652796324136454E-11, 1.18891471078464383424E-11, 4.94060238822496958910E-10, 3.39623202570838634515E-9, 2.26666899049817806459E-8, 2.04891858946906374183E-7, 2.89137052083475648297E-6, 6.88975834691682398426E-5, 3.36911647825569408990E-3, 8.04490411014108831608E-1};
190 Объявляет — T y = pabs(x);
191 Объявляет — T y_le_eight = internal::pchebevl<T, 30>::run( pmadd(pset1<T>(0.5), y, pset1<T>(-2.0)), A);
193 Объявляет — T y_gt_eight = pmul( internal::pchebevl<T, 25>::run( psub(pdiv(pset1<T>(32.0), y), pset1<T>(2.0)), B), prsqrt(y));
200 Возвращает pselect(pcmp_le(y, pset1<T>(8.0)), y_le_eight, y_gt_eight)
```

<a id="sym-1805849"></a>

## Eigen::internal::bessel_i0e_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_i0e_impl::run(const T x)
```

AST · строки 207–209

```
208 Возвращает generic_i0e<T>::run(x)
```

<a id="sym-1805850"></a>

## Eigen::internal::generic_i0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 220 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i0::run(const T & x)
```

AST · строки 220–224

```
221 Возвращает pmul( pexp(pabs(x)), generic_i0e<T, ScalarType>::run(x))
```

<a id="sym-1805851"></a>

## Eigen::internal::bessel_i0_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 230 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_i0_impl::run(const T x)
```

AST · строки 230–232

```
231 Возвращает generic_i0<T>::run(x)
```

<a id="sym-1805852"></a>

## Eigen::internal::generic_i1e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 243 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i1e::run(const T &)
```

AST · строки 243–247

```
244 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
246 Возвращает ScalarType(0)
```

<a id="sym-1805853"></a>

## Eigen::internal::generic_i1e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 253 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i1e::run(const T & x)
```

AST · строки 253–315

```
286 Объявляет — const float A[] = {9.38153738649577178388E-9f, -4.44505912879632808065E-8f, 2.00329475355213526229E-7f, -8.56872026469545474066E-7f, 3.47025130813767847674E-6f, -1.32731636560394358279E-5f, 4.78156510755005422638E-5f, -1.61760815825896745588E-4f, 5.12285956168575772895E-4f, -1.51357245063125314899E-3f, 4.15642294431288815669E-3f, -1.05640848946261981558E-2f, 2.47264490306265168283E-2f, -5.29459812080949914269E-2f, 1.02643658689847095384E-1f, -1.76416518357834055153E-1f, 2.52587186443633654823E-1f};
296 Объявляет — const float B[] = {-3.83538038596423702205E-9f, -2.63146884688951950684E-8f, -2.51223623787020892529E-7f, -3.88256480887769039346E-6f, -1.10588938762623716291E-4f, -9.76109749136146840777E-3f, 7.78576235018280120474E-1f};
302 Объявляет — T y = pabs(x);
303 Объявляет — T y_le_eight = pmul(y, internal::pchebevl<T, 17>::run( pmadd(pset1<T>(0.5f), y, pset1<T>(-2.0f)), A));
305 Объявляет — T y_gt_eight = pmul( internal::pchebevl<T, 7>::run( psub(pdiv(pset1<T>(32.0f), y), pset1<T>(2.0f)), B), prsqrt(y));
313 Записывает в y значение pselect(pcmp_le(y, pset1<T>(8.0f)), y_le_eight, y_gt_eight)
314 Возвращает pselect(pcmp_lt(x, pset1<T>(0.0f)), pnegate(y), y)
```

<a id="sym-1805854"></a>

## Eigen::internal::generic_i1e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 321 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i1e::run(const T & x)
```

AST · строки 321–396

```
354 Объявляет — const double A[] = {2.77791411276104639959E-18, -2.11142121435816608115E-17, 1.55363195773620046921E-16, -1.10559694773538630805E-15, 7.60068429473540693410E-15, -5.04218550472791168711E-14, 3.22379336594557470981E-13, -1.98397439776494371520E-12, 1.17361862988909016308E-11, -6.66348972350202774223E-11, 3.62559028155211703701E-10, -1.88724975172282928790E-9, 9.38153738649577178388E-9, -4.44505912879632808065E-8, 2.00329475355213526229E-7, -8.56872026469545474066E-7, 3.47025130813767847674E-6, -1.32731636560394358279E-5, 4.78156510755005422638E-5, -1.61760815825896745588E-4, 5.12285956168575772895E-4, -1.51357245063125314899E-3, 4.15642294431288815669E-3, -1.05640848946261981558E-2, 2.47264490306265168283E-2, -5.29459812080949914269E-2, 1.02643658689847095384E-1, -1.76416518357834055153E-1, 2.52587186443633654823E-1};
369 Объявляет — const double B[] = { 7.51729631084210481353E-18, 4.41434832307170791151E-18, -4.65030536848935832153E-17, -3.20952592199342395980E-17, 2.96262899764595013876E-16, 3.30820231092092828324E-16, -1.88035477551078244854E-15, -3.81440307243700780478E-15, 1.04202769841288027642E-14, 4.27244001671195135429E-14, -2.10154184277266431302E-14, -4.08355111109219731823E-13, -7.19855177624590851209E-13, 2.03562854414708950722E-12, 1.41258074366137813316E-11, 3.25260358301548823856E-11, -1.89749581235054123450E-11, -5.58974346219658380687E-10, -3.83538038596423702205E-9, -2.63146884688951950684E-8, -2.51223623787020892529E-7, -3.88256480887769039346E-6, -1.10588938762623716291E-4, -9.76109749136146840777E-3, 7.78576235018280120474E-1};
383 Объявляет — T y = pabs(x);
384 Объявляет — T y_le_eight = pmul(y, internal::pchebevl<T, 29>::run( pmadd(pset1<T>(0.5), y, pset1<T>(-2.0)), A));
386 Объявляет — T y_gt_eight = pmul( internal::pchebevl<T, 25>::run( psub(pdiv(pset1<T>(32.0), y), pset1<T>(2.0)), B), prsqrt(y));
394 Записывает в y значение pselect(pcmp_le(y, pset1<T>(8.0)), y_le_eight, y_gt_eight)
395 Возвращает pselect(pcmp_lt(x, pset1<T>(0.0)), pnegate(y), y)
```

<a id="sym-1805855"></a>

## Eigen::internal::bessel_i1e_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 402 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_i1e_impl::run(const T x)
```

AST · строки 402–404

```
403 Возвращает generic_i1e<T>::run(x)
```

<a id="sym-1805856"></a>

## Eigen::internal::generic_i1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 415 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_i1::run(const T & x)
```

AST · строки 415–419

```
416 Возвращает pmul( pexp(pabs(x)), generic_i1e<T, ScalarType>::run(x))
```

<a id="sym-1805857"></a>

## Eigen::internal::bessel_i1_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 425 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_i1_impl::run(const T x)
```

AST · строки 425–427

```
426 Возвращает generic_i1<T>::run(x)
```

<a id="sym-1805858"></a>

## Eigen::internal::generic_k0e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 438 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k0e::run(const T &)
```

AST · строки 438–442

```
439 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
441 Возвращает ScalarType(0)
```

<a id="sym-1805859"></a>

## Eigen::internal::generic_k0e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 448 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k0e::run(const T & x)
```

AST · строки 448–505

```
479 Объявляет — const float A[] = {1.90451637722020886025E-9f, 2.53479107902614945675E-7f, 2.28621210311945178607E-5f, 1.26461541144692592338E-3f, 3.59799365153615016266E-2f, 3.44289899924628486886E-1f, -5.35327393233902768720E-1f};
484 Объявляет — const float B[] = {-1.69753450938905987466E-9f, 8.57403401741422608519E-9f, -4.66048989768794782956E-8f, 2.76681363944501510342E-7f, -1.83175552271911948767E-6f, 1.39498137188764993662E-5f, -1.28495495816278026384E-4f, 1.56988388573005337491E-3f, -3.14481013119645005427E-2f, 2.44030308206595545468E0f};
489 Объявляет — const T MAXNUM = pset1<T>(NumTraits<float>::infinity());
490 Объявляет — const T two = pset1<T>(2.0);
491 Объявляет — T x_le_two = internal::pchebevl<T, 7>::run( pmadd(x, x, pset1<T>(-2.0)), A);
493 Записывает в x_le_two значение pmadd( generic_i0<T, float>::run(x), pnegate( plog(pmul(pset1<T>(0.5), x))), x_le_two)
496 Записывает в x_le_two значение pmul(pexp(x), x_le_two)
497 Объявляет — T x_gt_two = pmul( internal::pchebevl<T, 10>::run( psub(pdiv(pset1<T>(8.0), x), two), B), prsqrt(x));
501 Возвращает pselect( pcmp_le(x, pset1<T>(0.0)), MAXNUM, pselect(pcmp_le(x, two), x_le_two, x_gt_two))
```

<a id="sym-1805860"></a>

## Eigen::internal::generic_k0e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 511 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k0e::run(const T & x)
```

AST · строки 511–582

```
542 Объявляет — const double A[] = { 1.37446543561352307156E-16, 4.25981614279661018399E-14, 1.03496952576338420167E-11, 1.90451637722020886025E-9, 2.53479107902614945675E-7, 2.28621210311945178607E-5, 1.26461541144692592338E-3, 3.59799365153615016266E-2, 3.44289899924628486886E-1, -5.35327393233902768720E-1};
553 Объявляет — const double B[] = { 5.30043377268626276149E-18, -1.64758043015242134646E-17, 5.21039150503902756861E-17, -1.67823109680541210385E-16, 5.51205597852431940784E-16, -1.84859337734377901440E-15, 6.34007647740507060557E-15, -2.22751332699166985548E-14, 8.03289077536357521100E-14, -2.98009692317273043925E-13, 1.14034058820847496303E-12, -4.51459788337394416547E-12, 1.85594911495471785253E-11, -7.95748924447710747776E-11, 3.57739728140030116597E-10, -1.69753450938905987466E-9, 8.57403401741422608519E-9, -4.66048989768794782956E-8, 2.76681363944501510342E-7, -1.83175552271911948767E-6, 1.39498137188764993662E-5, -1.28495495816278026384E-4, 1.56988388573005337491E-3, -3.14481013119645005427E-2, 2.44030308206595545468E0 };
568 Объявляет — const T MAXNUM = pset1<T>(NumTraits<double>::infinity());
569 Объявляет — const T two = pset1<T>(2.0);
570 Объявляет — T x_le_two = internal::pchebevl<T, 10>::run( pmadd(x, x, pset1<T>(-2.0)), A);
572 Записывает в x_le_two значение pmadd( generic_i0<T, double>::run(x), pmul( pset1<T>(-1.0), plog(pmul(pset1<T>(0.5), x))), x_le_two)
575 Записывает в x_le_two значение pmul(pexp(x), x_le_two)
576 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
577 Объявляет — T x_gt_two = pmul( internal::pchebevl<T, 25>::run( psub(pdiv(pset1<T>(8.0), x), two), B), prsqrt(x));
581 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805861"></a>

## Eigen::internal::bessel_k0e_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 588 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_k0e_impl::run(const T x)
```

AST · строки 588–590

```
589 Возвращает generic_k0e<T>::run(x)
```

<a id="sym-1805862"></a>

## Eigen::internal::generic_k0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 601 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k0::run(const T &)
```

AST · строки 601–605

```
602 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
604 Возвращает ScalarType(0)
```

<a id="sym-1805863"></a>

## Eigen::internal::generic_k0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 611 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k0::run(const T & x)
```

AST · строки 611–676

```
651 Объявляет — const float A[] = {1.90451637722020886025E-9f, 2.53479107902614945675E-7f, 2.28621210311945178607E-5f, 1.26461541144692592338E-3f, 3.59799365153615016266E-2f, 3.44289899924628486886E-1f, -5.35327393233902768720E-1f};
656 Объявляет — const float B[] = {-1.69753450938905987466E-9f, 8.57403401741422608519E-9f, -4.66048989768794782956E-8f, 2.76681363944501510342E-7f, -1.83175552271911948767E-6f, 1.39498137188764993662E-5f, -1.28495495816278026384E-4f, 1.56988388573005337491E-3f, -3.14481013119645005427E-2f, 2.44030308206595545468E0f};
661 Объявляет — const T MAXNUM = pset1<T>(NumTraits<float>::infinity());
662 Объявляет — const T two = pset1<T>(2.0);
663 Объявляет — T x_le_two = internal::pchebevl<T, 7>::run( pmadd(x, x, pset1<T>(-2.0)), A);
665 Записывает в x_le_two значение pmadd( generic_i0<T, float>::run(x), pnegate( plog(pmul(pset1<T>(0.5), x))), x_le_two)
668 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
669 Объявляет — T x_gt_two = pmul( pmul( pexp(pnegate(x)), internal::pchebevl<T, 10>::run( psub(pdiv(pset1<T>(8.0), x), two), B)), prsqrt(x));
675 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805864"></a>

## Eigen::internal::generic_k0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 682 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k0::run(const T & x)
```

AST · строки 682–754

```
713 Объявляет — const double A[] = { 1.37446543561352307156E-16, 4.25981614279661018399E-14, 1.03496952576338420167E-11, 1.90451637722020886025E-9, 2.53479107902614945675E-7, 2.28621210311945178607E-5, 1.26461541144692592338E-3, 3.59799365153615016266E-2, 3.44289899924628486886E-1, -5.35327393233902768720E-1};
724 Объявляет — const double B[] = { 5.30043377268626276149E-18, -1.64758043015242134646E-17, 5.21039150503902756861E-17, -1.67823109680541210385E-16, 5.51205597852431940784E-16, -1.84859337734377901440E-15, 6.34007647740507060557E-15, -2.22751332699166985548E-14, 8.03289077536357521100E-14, -2.98009692317273043925E-13, 1.14034058820847496303E-12, -4.51459788337394416547E-12, 1.85594911495471785253E-11, -7.95748924447710747776E-11, 3.57739728140030116597E-10, -1.69753450938905987466E-9, 8.57403401741422608519E-9, -4.66048989768794782956E-8, 2.76681363944501510342E-7, -1.83175552271911948767E-6, 1.39498137188764993662E-5, -1.28495495816278026384E-4, 1.56988388573005337491E-3, -3.14481013119645005427E-2, 2.44030308206595545468E0 };
739 Объявляет — const T MAXNUM = pset1<T>(NumTraits<double>::infinity());
740 Объявляет — const T two = pset1<T>(2.0);
741 Объявляет — T x_le_two = internal::pchebevl<T, 10>::run( pmadd(x, x, pset1<T>(-2.0)), A);
743 Записывает в x_le_two значение pmadd( generic_i0<T, double>::run(x), pnegate( plog(pmul(pset1<T>(0.5), x))), x_le_two)
746 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
747 Объявляет — T x_gt_two = pmul( pmul( pexp(-x), internal::pchebevl<T, 25>::run( psub(pdiv(pset1<T>(8.0), x), two), B)), prsqrt(x));
753 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805865"></a>

## Eigen::internal::bessel_k0_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 760 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_k0_impl::run(const T x)
```

AST · строки 760–762

```
761 Возвращает generic_k0<T>::run(x)
```

<a id="sym-1805866"></a>

## Eigen::internal::generic_k1e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 773 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k1e::run(const T &)
```

AST · строки 773–777

```
774 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
776 Возвращает ScalarType(0)
```

<a id="sym-1805867"></a>

## Eigen::internal::generic_k1e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 783 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k1e::run(const T & x)
```

AST · строки 783–839

```
817 Объявляет — const float A[] = {-2.21338763073472585583E-8f, -2.43340614156596823496E-6f, -1.73028895751305206302E-4f, -6.97572385963986435018E-3f, -1.22611180822657148235E-1f, -3.53155960776544875667E-1f, 1.52530022733894777053E0f};
821 Объявляет — const float B[] = {2.01504975519703286596E-9f, -1.03457624656780970260E-8f, 5.74108412545004946722E-8f, -3.50196060308781257119E-7f, 2.40648494783721712015E-6f, -1.93619797416608296024E-5f, 1.95215518471351631108E-4f, -2.85781685962277938680E-3f, 1.03923736576817238437E-1f, 2.72062619048444266945E0f};
826 Объявляет — const T MAXNUM = pset1<T>(NumTraits<float>::infinity());
827 Объявляет — const T two = pset1<T>(2.0);
828 Объявляет — T x_le_two = pdiv(internal::pchebevl<T, 7>::run( pmadd(x, x, pset1<T>(-2.0)), A), x);
830 Записывает в x_le_two значение pmadd( generic_i1<T, float>::run(x), plog(pmul(pset1<T>(0.5), x)), x_le_two)
832 Записывает в x_le_two значение pmul(x_le_two, pexp(x))
833 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
834 Объявляет — T x_gt_two = pmul( internal::pchebevl<T, 10>::run( psub(pdiv(pset1<T>(8.0), x), two), B), prsqrt(x));
838 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805868"></a>

## Eigen::internal::generic_k1e::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 845 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k1e::run(const T & x)
```

AST · строки 845–910

```
878 Объявляет — const double A[] = {-7.02386347938628759343E-18, -2.42744985051936593393E-15, -6.66690169419932900609E-13, -1.41148839263352776110E-10, -2.21338763073472585583E-8, -2.43340614156596823496E-6, -1.73028895751305206302E-4, -6.97572385963986435018E-3, -1.22611180822657148235E-1, -3.53155960776544875667E-1, 1.52530022733894777053E0};
884 Объявляет — const double B[] = {-5.75674448366501715755E-18, 1.79405087314755922667E-17, -5.68946255844285935196E-17, 1.83809354436663880070E-16, -6.05704724837331885336E-16, 2.03870316562433424052E-15, -7.01983709041831346144E-15, 2.47715442448130437068E-14, -8.97670518232499435011E-14, 3.34841966607842919884E-13, -1.28917396095102890680E-12, 5.13963967348173025100E-12, -2.12996783842756842877E-11, 9.21831518760500529508E-11, -4.19035475934189648750E-10, 2.01504975519703286596E-9, -1.03457624656780970260E-8, 5.74108412545004946722E-8, -3.50196060308781257119E-7, 2.40648494783721712015E-6, -1.93619797416608296024E-5, 1.95215518471351631108E-4, -2.85781685962277938680E-3, 1.03923736576817238437E-1, 2.72062619048444266945E0};
897 Объявляет — const T MAXNUM = pset1<T>(NumTraits<double>::infinity());
898 Объявляет — const T two = pset1<T>(2.0);
899 Объявляет — T x_le_two = pdiv(internal::pchebevl<T, 11>::run( pmadd(x, x, pset1<T>(-2.0)), A), x);
901 Записывает в x_le_two значение pmadd( generic_i1<T, double>::run(x), plog(pmul(pset1<T>(0.5), x)), x_le_two)
903 Записывает в x_le_two значение pmul(x_le_two, pexp(x))
904 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
905 Объявляет — T x_gt_two = pmul( internal::pchebevl<T, 25>::run( psub(pdiv(pset1<T>(8.0), x), two), B), prsqrt(x));
909 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805869"></a>

## Eigen::internal::bessel_k1e_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 916 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_k1e_impl::run(const T x)
```

AST · строки 916–918

```
917 Возвращает generic_k1e<T>::run(x)
```

<a id="sym-1805870"></a>

## Eigen::internal::generic_k1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 929 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k1::run(const T &)
```

AST · строки 929–933

```
930 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
932 Возвращает ScalarType(0)
```

<a id="sym-1805871"></a>

## Eigen::internal::generic_k1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 939 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k1::run(const T & x)
```

AST · строки 939–1000

```
977 Объявляет — const float A[] = {-2.21338763073472585583E-8f, -2.43340614156596823496E-6f, -1.73028895751305206302E-4f, -6.97572385963986435018E-3f, -1.22611180822657148235E-1f, -3.53155960776544875667E-1f, 1.52530022733894777053E0f};
981 Объявляет — const float B[] = {2.01504975519703286596E-9f, -1.03457624656780970260E-8f, 5.74108412545004946722E-8f, -3.50196060308781257119E-7f, 2.40648494783721712015E-6f, -1.93619797416608296024E-5f, 1.95215518471351631108E-4f, -2.85781685962277938680E-3f, 1.03923736576817238437E-1f, 2.72062619048444266945E0f};
986 Объявляет — const T MAXNUM = pset1<T>(NumTraits<float>::infinity());
987 Объявляет — const T two = pset1<T>(2.0);
988 Объявляет — T x_le_two = pdiv(internal::pchebevl<T, 7>::run( pmadd(x, x, pset1<T>(-2.0)), A), x);
990 Записывает в x_le_two значение pmadd( generic_i1<T, float>::run(x), plog(pmul(pset1<T>(0.5), x)), x_le_two)
992 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
993 Объявляет — T x_gt_two = pmul( pexp(pnegate(x)), pmul( internal::pchebevl<T, 10>::run( psub(pdiv(pset1<T>(8.0), x), two), B), prsqrt(x)));
999 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805872"></a>

## Eigen::internal::generic_k1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1006 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_k1::run(const T & x)
```

AST · строки 1006–1076

```
1043 Объявляет — const double A[] = {-7.02386347938628759343E-18, -2.42744985051936593393E-15, -6.66690169419932900609E-13, -1.41148839263352776110E-10, -2.21338763073472585583E-8, -2.43340614156596823496E-6, -1.73028895751305206302E-4, -6.97572385963986435018E-3, -1.22611180822657148235E-1, -3.53155960776544875667E-1, 1.52530022733894777053E0};
1049 Объявляет — const double B[] = {-5.75674448366501715755E-18, 1.79405087314755922667E-17, -5.68946255844285935196E-17, 1.83809354436663880070E-16, -6.05704724837331885336E-16, 2.03870316562433424052E-15, -7.01983709041831346144E-15, 2.47715442448130437068E-14, -8.97670518232499435011E-14, 3.34841966607842919884E-13, -1.28917396095102890680E-12, 5.13963967348173025100E-12, -2.12996783842756842877E-11, 9.21831518760500529508E-11, -4.19035475934189648750E-10, 2.01504975519703286596E-9, -1.03457624656780970260E-8, 5.74108412545004946722E-8, -3.50196060308781257119E-7, 2.40648494783721712015E-6, -1.93619797416608296024E-5, 1.95215518471351631108E-4, -2.85781685962277938680E-3, 1.03923736576817238437E-1, 2.72062619048444266945E0};
1062 Объявляет — const T MAXNUM = pset1<T>(NumTraits<double>::infinity());
1063 Объявляет — const T two = pset1<T>(2.0);
1064 Объявляет — T x_le_two = pdiv(internal::pchebevl<T, 11>::run( pmadd(x, x, pset1<T>(-2.0)), A), x);
1066 Записывает в x_le_two значение pmadd( generic_i1<T, double>::run(x), plog(pmul(pset1<T>(0.5), x)), x_le_two)
1068 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), MAXNUM, x_le_two)
1069 Объявляет — T x_gt_two = pmul( pexp(-x), pmul( internal::pchebevl<T, 25>::run( psub(pdiv(pset1<T>(8.0), x), two), B), prsqrt(x)));
1075 Возвращает pselect(pcmp_le(x, two), x_le_two, x_gt_two)
```

<a id="sym-1805873"></a>

## Eigen::internal::bessel_k1_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1082 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_k1_impl::run(const T x)
```

AST · строки 1082–1084

```
1083 Возвращает generic_k1<T>::run(x)
```

<a id="sym-1805874"></a>

## Eigen::internal::generic_j0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1095 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_j0::run(const T &)
```

AST · строки 1095–1099

```
1096 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
1098 Возвращает ScalarType(0)
```

<a id="sym-1805875"></a>

## Eigen::internal::generic_j0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1105 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_j0::run(const T & x)
```

AST · строки 1105–1178

```
1152 Объявляет — const float JP[] = {-6.068350350393235E-008f, 6.388945720783375E-006f, -3.969646342510940E-004f, 1.332913422519003E-002f, -1.729150680240724E-001f};
1155 Объявляет — const float MO[] = {-6.838999669318810E-002f, 1.864949361379502E-001f, -2.145007480346739E-001f, 1.197549369473540E-001f, -3.560281861530129E-003f, -4.969382655296620E-002f, -3.355424622293709E-006f, 7.978845717621440E-001f};
1159 Объявляет — const float PH[] = {3.242077816988247E+001f, -3.630592630518434E+001f, 1.756221482109099E+001f, -4.974978466280903E+000f, 1.001973420681837E+000f, -1.939906941791308E-001f, 6.490598792654666E-002f, -1.249992184872738E-001f};
1163 Объявляет — const T DR1 = pset1<T>(5.78318596294678452118f);
1164 Объявляет — const T NEG_PIO4F = pset1<T>(-0.7853981633974483096f);
1165 Объявляет — T y = pabs(x);
1166 Объявляет — T z = pmul(y, y);
1167 Объявляет — T y_le_two = pselect( pcmp_lt(y, pset1<T>(1.0e-3f)), pmadd(z, pset1<T>(-0.25f), pset1<T>(1.0f)), pmul(psub(z, DR1), internal::ppolevl<T, 4>::run(z, JP)));
1171 Объявляет — T q = pdiv(pset1<T>(1.0f), y);
1172 Объявляет — T w = prsqrt(y);
1173 Объявляет — T p = pmul(w, internal::ppolevl<T, 7>::run(q, MO));
1174 Записывает в w значение pmul(q, q)
1175 Объявляет — T yn = pmadd(q, internal::ppolevl<T, 7>::run(w, PH), NEG_PIO4F);
1176 Объявляет — T y_gt_two = pmul(p, pcos(padd(yn, y)));
1177 Возвращает pselect(pcmp_le(y, pset1<T>(2.0)), y_le_two, y_gt_two)
```

<a id="sym-1805876"></a>

## Eigen::internal::generic_j0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1184 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_j0::run(const T & x)
```

AST · строки 1184–1276

```
1228 Объявляет — const double PP[] = {7.96936729297347051624E-4, 8.28352392107440799803E-2, 1.23953371646414299388E0, 5.44725003058768775090E0, 8.74716500199817011941E0, 5.30324038235394892183E0, 9.99999999999999997821E-1};
1232 Объявляет — const double PQ[] = {9.24408810558863637013E-4, 8.56288474354474431428E-2, 1.25352743901058953537E0, 5.47097740330417105182E0, 8.76190883237069594232E0, 5.30605288235394617618E0, 1.00000000000000000218E0};
1236 Объявляет — const double QP[] = {-1.13663838898469149931E-2, -1.28252718670509318512E0, -1.95539544257735972385E1, -9.32060152123768231369E1, -1.77681167980488050595E2, -1.47077505154951170175E2, -5.14105326766599330220E1, -6.05014350600728481186E0};
1240 Объявляет — const double QQ[] = {1.00000000000000000000E0, 6.43178256118178023184E1, 8.56430025976980587198E2, 3.88240183605401609683E3, 7.24046774195652478189E3, 5.93072701187316984827E3, 2.06209331660327847417E3, 2.42005740240291393179E2};
1244 Объявляет — const double RP[] = {-4.79443220978201773821E9, 1.95617491946556577543E12, -2.49248344360967716204E14, 9.70862251047306323952E15};
1246 Объявляет — const double RQ[] = {1.00000000000000000000E0, 4.99563147152651017219E2, 1.73785401676374683123E5, 4.84409658339962045305E7, 1.11855537045356834862E10, 2.11277520115489217587E12, 3.10518229857422583814E14, 3.18121955943204943306E16, 1.71086294081043136091E18};
1251 Объявляет — const T DR1 = pset1<T>(5.78318596294678452118E0);
1252 Объявляет — const T DR2 = pset1<T>(3.04712623436620863991E1);
1253 Объявляет — const T SQ2OPI = pset1<T>(7.9788456080286535587989E-1);
1254 Объявляет — const T NEG_PIO4 = pset1<T>(-0.7853981633974483096);
1256 Объявляет — T y = pabs(x);
1257 Объявляет — T z = pmul(y, y);
1258 Объявляет — T y_le_five = pselect( pcmp_lt(y, pset1<T>(1.0e-5)), pmadd(z, pset1<T>(-0.25), pset1<T>(1.0)), pmul(pmul(psub(z, DR1), psub(z, DR2)), pdiv(internal::ppolevl<T, 3>::run(z, RP), internal::ppolevl<T, 8>::run(z, RQ))));
1264 Объявляет — T s = pdiv(pset1<T>(25.0), z);
1265 Объявляет — T p = pdiv( internal::ppolevl<T, 6>::run(s, PP), internal::ppolevl<T, 6>::run(s, PQ));
1268 Объявляет — T q = pdiv( internal::ppolevl<T, 7>::run(s, QP), internal::ppolevl<T, 7>::run(s, QQ));
1271 Объявляет — T yn = padd(y, NEG_PIO4);
1272 Объявляет — T w = pdiv(pset1<T>(-5.0), y);
1273 Записывает в p значение pmadd(p, pcos(yn), pmul(w, pmul(q, psin(yn))))
1274 Объявляет — T y_gt_five = pmul(p, pmul(SQ2OPI, prsqrt(y)));
1275 Возвращает pselect(pcmp_le(y, pset1<T>(5.0)), y_le_five, y_gt_five)
```

<a id="sym-1805877"></a>

## Eigen::internal::bessel_j0_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1282 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_j0_impl::run(const T x)
```

AST · строки 1282–1284

```
1283 Возвращает generic_j0<T>::run(x)
```

<a id="sym-1805878"></a>

## Eigen::internal::generic_y0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1295 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_y0::run(const T &)
```

AST · строки 1295–1299

```
1296 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
1298 Возвращает ScalarType(0)
```

<a id="sym-1805879"></a>

## Eigen::internal::generic_y0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1305 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_y0::run(const T & x)
```

AST · строки 1305–1381

```
1354 Объявляет — const float YP[] = {9.454583683980369E-008f, -9.413212653797057E-006f, 5.344486707214273E-004f, -1.584289289821316E-002f, 1.707584643733568E-001f};
1357 Объявляет — const float MO[] = {-6.838999669318810E-002f, 1.864949361379502E-001f, -2.145007480346739E-001f, 1.197549369473540E-001f, -3.560281861530129E-003f, -4.969382655296620E-002f, -3.355424622293709E-006f, 7.978845717621440E-001f};
1361 Объявляет — const float PH[] = {3.242077816988247E+001f, -3.630592630518434E+001f, 1.756221482109099E+001f, -4.974978466280903E+000f, 1.001973420681837E+000f, -1.939906941791308E-001f, 6.490598792654666E-002f, -1.249992184872738E-001f};
1365 Объявляет — const T YZ1 = pset1<T>(0.43221455686510834878f);
1366 Объявляет — const T TWOOPI = pset1<T>(0.636619772367581343075535f);
1367 Объявляет — const T NEG_PIO4F = pset1<T>(-0.7853981633974483096f);
1368 Объявляет — const T NEG_MAXNUM = pset1<T>(-NumTraits<float>::infinity());
1369 Объявляет — T z = pmul(x, x);
1370 Объявляет — T x_le_two = pmul(TWOOPI, pmul(plog(x), generic_j0<T, float>::run(x)));
1371 Записывает в x_le_two значение pmadd( psub(z, YZ1), internal::ppolevl<T, 4>::run(z, YP), x_le_two)
1373 Записывает в x_le_two значение pselect(pcmp_le(x, pset1<T>(0.0)), NEG_MAXNUM, x_le_two)
1374 Объявляет — T q = pdiv(pset1<T>(1.0), x);
1375 Объявляет — T w = prsqrt(x);
1376 Объявляет — T p = pmul(w, internal::ppolevl<T, 7>::run(q, MO));
1377 Объявляет — T u = pmul(q, q);
1378 Объявляет — T xn = pmadd(q, internal::ppolevl<T, 7>::run(u, PH), NEG_PIO4F);
1379 Объявляет — T x_gt_two = pmul(p, psin(padd(xn, x)));
1380 Возвращает pselect(pcmp_le(x, pset1<T>(2.0)), x_le_two, x_gt_two)
```

<a id="sym-1805880"></a>

## Eigen::internal::generic_y0::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1387 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_y0::run(const T & x)
```

AST · строки 1387–1474

```
1427 Объявляет — const double PP[] = {7.96936729297347051624E-4, 8.28352392107440799803E-2, 1.23953371646414299388E0, 5.44725003058768775090E0, 8.74716500199817011941E0, 5.30324038235394892183E0, 9.99999999999999997821E-1};
1431 Объявляет — const double PQ[] = {9.24408810558863637013E-4, 8.56288474354474431428E-2, 1.25352743901058953537E0, 5.47097740330417105182E0, 8.76190883237069594232E0, 5.30605288235394617618E0, 1.00000000000000000218E0};
1435 Объявляет — const double QP[] = {-1.13663838898469149931E-2, -1.28252718670509318512E0, -1.95539544257735972385E1, -9.32060152123768231369E1, -1.77681167980488050595E2, -1.47077505154951170175E2, -5.14105326766599330220E1, -6.05014350600728481186E0};
1439 Объявляет — const double QQ[] = {1.00000000000000000000E0, 6.43178256118178023184E1, 8.56430025976980587198E2, 3.88240183605401609683E3, 7.24046774195652478189E3, 5.93072701187316984827E3, 2.06209331660327847417E3, 2.42005740240291393179E2};
1443 Объявляет — const double YP[] = {1.55924367855235737965E4, -1.46639295903971606143E7, 5.43526477051876500413E9, -9.82136065717911466409E11, 8.75906394395366999549E13, -3.46628303384729719441E15, 4.42733268572569800351E16, -1.84950800436986690637E16};
1447 Объявляет — const double YQ[] = {1.00000000000000000000E0, 1.04128353664259848412E3, 6.26107330137134956842E5, 2.68919633393814121987E8, 8.64002487103935000337E10, 2.02979612750105546709E13, 3.17157752842975028269E15, 2.50596256172653059228E17};
1451 Объявляет — const T SQ2OPI = pset1<T>(7.9788456080286535587989E-1);
1452 Объявляет — const T TWOOPI = pset1<T>(0.636619772367581343075535);
1453 Объявляет — const T NEG_PIO4 = pset1<T>(-0.7853981633974483096);
1454 Объявляет — const T NEG_MAXNUM = pset1<T>(-NumTraits<double>::infinity());
1456 Объявляет — T z = pmul(x, x);
1457 Объявляет — T x_le_five = pdiv(internal::ppolevl<T, 7>::run(z, YP), internal::ppolevl<T, 7>::run(z, YQ));
1459 Записывает в x_le_five значение pmadd( pmul(TWOOPI, plog(x)), generic_j0<T, double>::run(x), x_le_five)
1461 Записывает в x_le_five значение pselect(pcmp_le(x, pset1<T>(0.0)), NEG_MAXNUM, x_le_five)
1462 Объявляет — T s = pdiv(pset1<T>(25.0), z);
1463 Объявляет — T p = pdiv( internal::ppolevl<T, 6>::run(s, PP), internal::ppolevl<T, 6>::run(s, PQ));
1466 Объявляет — T q = pdiv( internal::ppolevl<T, 7>::run(s, QP), internal::ppolevl<T, 7>::run(s, QQ));
1469 Объявляет — T xn = padd(x, NEG_PIO4);
1470 Объявляет — T w = pdiv(pset1<T>(5.0), x);
1471 Записывает в p значение pmadd(p, psin(xn), pmul(w, pmul(q, pcos(xn))))
1472 Объявляет — T x_gt_five = pmul(p, pmul(SQ2OPI, prsqrt(x)));
1473 Возвращает pselect(pcmp_le(x, pset1<T>(5.0)), x_le_five, x_gt_five)
```

<a id="sym-1805881"></a>

## Eigen::internal::bessel_y0_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1480 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_y0_impl::run(const T x)
```

AST · строки 1480–1482

```
1481 Возвращает generic_y0<T>::run(x)
```

<a id="sym-1805882"></a>

## Eigen::internal::generic_j1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1493 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_j1::run(const T &)
```

AST · строки 1493–1497

```
1494 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
1496 Возвращает ScalarType(0)
```

<a id="sym-1805883"></a>

## Eigen::internal::generic_j1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1503 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_j1::run(const T & x)
```

AST · строки 1503–1577

```
1547 Объявляет — const float JP[] = {-4.878788132172128E-009f, 6.009061827883699E-007f, -4.541343896997497E-005f, 1.937383947804541E-003f, -3.405537384615824E-002f};
1550 Объявляет — const float MO1[] = {6.913942741265801E-002f, -2.284801500053359E-001f, 3.138238455499697E-001f, -2.102302420403875E-001f, 5.435364690523026E-003f, 1.493389585089498E-001f, 4.976029650847191E-006f, 7.978845453073848E-001f};
1554 Объявляет — const float PH1[] = {-4.497014141919556E+001f, 5.073465654089319E+001f, -2.485774108720340E+001f, 7.222973196770240E+000f, -1.544842782180211E+000f, 3.503787691653334E-001f, -1.637986776941202E-001f, 3.749989509080821E-001f};
1558 Объявляет — const T Z1 = pset1<T>(1.46819706421238932572E1f);
1559 Объявляет — const T NEG_THPIO4F = pset1<T>(-2.35619449019234492885f);
1561 Объявляет — T y = pabs(x);
1562 Объявляет — T z = pmul(y, y);
1563 Объявляет — T y_le_two = pmul( psub(z, Z1), pmul(x, internal::ppolevl<T, 4>::run(z, JP)));
1566 Объявляет — T q = pdiv(pset1<T>(1.0f), y);
1567 Объявляет — T w = prsqrt(y);
1568 Объявляет — T p = pmul(w, internal::ppolevl<T, 7>::run(q, MO1));
1569 Записывает в w значение pmul(q, q)
1570 Объявляет — T yn = pmadd(q, internal::ppolevl<T, 7>::run(w, PH1), NEG_THPIO4F);
1571 Объявляет — T y_gt_two = pmul(p, pcos(padd(yn, y)));
1574 Записывает в y_gt_two значение pselect( pcmp_lt(x, pset1<T>(0.0f)), pnegate(y_gt_two), y_gt_two)
1576 Возвращает pselect(pcmp_le(y, pset1<T>(2.0f)), y_le_two, y_gt_two)
```

<a id="sym-1805884"></a>

## Eigen::internal::generic_j1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1583 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_j1::run(const T & x)
```

AST · строки 1583–1665

```
1617 Объявляет — const double PP[] = {7.62125616208173112003E-4, 7.31397056940917570436E-2, 1.12719608129684925192E0, 5.11207951146807644818E0, 8.42404590141772420927E0, 5.21451598682361504063E0, 1.00000000000000000254E0};
1621 Объявляет — const double PQ[] = {5.71323128072548699714E-4, 6.88455908754495404082E-2, 1.10514232634061696926E0, 5.07386386128601488557E0, 8.39985554327604159757E0, 5.20982848682361821619E0, 9.99999999999999997461E-1};
1625 Объявляет — const double QP[] = {5.10862594750176621635E-2, 4.98213872951233449420E0, 7.58238284132545283818E1, 3.66779609360150777800E2, 7.10856304998926107277E2, 5.97489612400613639965E2, 2.11688757100572135698E2, 2.52070205858023719784E1};
1629 Объявляет — const double QQ[] = {1.00000000000000000000E0, 7.42373277035675149943E1, 1.05644886038262816351E3, 4.98641058337653607651E3, 9.56231892404756170795E3, 7.99704160447350683650E3, 2.82619278517639096600E3, 3.36093607810698293419E2};
1633 Объявляет — const double RP[] = {-8.99971225705559398224E8, 4.52228297998194034323E11, -7.27494245221818276015E13, 3.68295732863852883286E15};
1635 Объявляет — const double RQ[] = {1.00000000000000000000E0, 6.20836478118054335476E2, 2.56987256757748830383E5, 8.35146791431949253037E7, 2.21511595479792499675E10, 4.74914122079991414898E12, 7.84369607876235854894E14, 8.95222336184627338078E16, 5.32278620332680085395E18};
1640 Объявляет — const T Z1 = pset1<T>(1.46819706421238932572E1);
1641 Объявляет — const T Z2 = pset1<T>(4.92184563216946036703E1);
1642 Объявляет — const T NEG_THPIO4 = pset1<T>(-2.35619449019234492885);
1643 Объявляет — const T SQ2OPI = pset1<T>(7.9788456080286535587989E-1);
1644 Объявляет — T y = pabs(x);
1645 Объявляет — T z = pmul(y, y);
1646 Объявляет — T y_le_five = pdiv(internal::ppolevl<T, 3>::run(z, RP), internal::ppolevl<T, 8>::run(z, RQ));
1648 Записывает в y_le_five значение pmul(pmul(pmul(y_le_five, x), psub(z, Z1)), psub(z, Z2))
1649 Объявляет — T s = pdiv(pset1<T>(25.0), z);
1650 Объявляет — T p = pdiv( internal::ppolevl<T, 6>::run(s, PP), internal::ppolevl<T, 6>::run(s, PQ));
1653 Объявляет — T q = pdiv( internal::ppolevl<T, 7>::run(s, QP), internal::ppolevl<T, 7>::run(s, QQ));
1656 Объявляет — T yn = padd(y, NEG_THPIO4);
1657 Объявляет — T w = pdiv(pset1<T>(-5.0), y);
1658 Записывает в p значение pmadd(p, pcos(yn), pmul(w, pmul(q, psin(yn))))
1659 Объявляет — T y_gt_five = pmul(p, pmul(SQ2OPI, prsqrt(y)));
1662 Записывает в y_gt_five значение pselect( pcmp_lt(x, pset1<T>(0.0)), pnegate(y_gt_five), y_gt_five)
1664 Возвращает pselect(pcmp_le(y, pset1<T>(5.0)), y_le_five, y_gt_five)
```

<a id="sym-1805885"></a>

## Eigen::internal::bessel_j1_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1671 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_j1_impl::run(const T x)
```

AST · строки 1671–1673

```
1672 Возвращает generic_j1<T>::run(x)
```

<a id="sym-1805886"></a>

## Eigen::internal::generic_y1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1684 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_y1::run(const T &)
```

AST · строки 1684–1688

```
1685 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<T, T>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
1687 Возвращает ScalarType(0)
```

<a id="sym-1805887"></a>

## Eigen::internal::generic_y1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1694 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_y1::run(const T & x)
```

AST · строки 1694–1775

```
1743 Объявляет — const float YP[] = {8.061978323326852E-009f, -9.496460629917016E-007f, 6.719543806674249E-005f, -2.641785726447862E-003f, 4.202369946500099E-002f};
1746 Объявляет — const float MO1[] = {6.913942741265801E-002f, -2.284801500053359E-001f, 3.138238455499697E-001f, -2.102302420403875E-001f, 5.435364690523026E-003f, 1.493389585089498E-001f, 4.976029650847191E-006f, 7.978845453073848E-001f};
1750 Объявляет — const float PH1[] = {-4.497014141919556E+001f, 5.073465654089319E+001f, -2.485774108720340E+001f, 7.222973196770240E+000f, -1.544842782180211E+000f, 3.503787691653334E-001f, -1.637986776941202E-001f, 3.749989509080821E-001f};
1754 Объявляет — const T YO1 = pset1<T>(4.66539330185668857532f);
1755 Объявляет — const T NEG_THPIO4F = pset1<T>(-2.35619449019234492885f);
1756 Объявляет — const T TWOOPI = pset1<T>(0.636619772367581343075535f);
1757 Объявляет — const T NEG_MAXNUM = pset1<T>(-NumTraits<float>::infinity());
1759 Объявляет — T z = pmul(x, x);
1760 Объявляет — T x_le_two = pmul(psub(z, YO1), internal::ppolevl<T, 4>::run(z, YP));
1761 Записывает в x_le_two значение pmadd( x_le_two, x, pmul(TWOOPI, pmadd( generic_j1<T, float>::run(x), plog(x), pdiv(pset1<T>(-1.0f), x))))
1766 Записывает в x_le_two значение pselect(pcmp_lt(x, pset1<T>(0.0f)), NEG_MAXNUM, x_le_two)
1768 Объявляет — T q = pdiv(pset1<T>(1.0), x);
1769 Объявляет — T w = prsqrt(x);
1770 Объявляет — T p = pmul(w, internal::ppolevl<T, 7>::run(q, MO1));
1771 Записывает в w значение pmul(q, q)
1772 Объявляет — T xn = pmadd(q, internal::ppolevl<T, 7>::run(w, PH1), NEG_THPIO4F);
1773 Объявляет — T x_gt_two = pmul(p, psin(padd(xn, x)));
1774 Возвращает pselect(pcmp_le(x, pset1<T>(2.0)), x_le_two, x_gt_two)
```

<a id="sym-1805888"></a>

## Eigen::internal::generic_y1::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1781 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_y1::run(const T & x)
```

AST · строки 1781–1868

```
1818 Объявляет — const double PP[] = {7.62125616208173112003E-4, 7.31397056940917570436E-2, 1.12719608129684925192E0, 5.11207951146807644818E0, 8.42404590141772420927E0, 5.21451598682361504063E0, 1.00000000000000000254E0};
1822 Объявляет — const double PQ[] = {5.71323128072548699714E-4, 6.88455908754495404082E-2, 1.10514232634061696926E0, 5.07386386128601488557E0, 8.39985554327604159757E0, 5.20982848682361821619E0, 9.99999999999999997461E-1};
1826 Объявляет — const double QP[] = {5.10862594750176621635E-2, 4.98213872951233449420E0, 7.58238284132545283818E1, 3.66779609360150777800E2, 7.10856304998926107277E2, 5.97489612400613639965E2, 2.11688757100572135698E2, 2.52070205858023719784E1};
1830 Объявляет — const double QQ[] = {1.00000000000000000000E0, 7.42373277035675149943E1, 1.05644886038262816351E3, 4.98641058337653607651E3, 9.56231892404756170795E3, 7.99704160447350683650E3, 2.82619278517639096600E3, 3.36093607810698293419E2};
1834 Объявляет — const double YP[] = {1.26320474790178026440E9, -6.47355876379160291031E11, 1.14509511541823727583E14, -8.12770255501325109621E15, 2.02439475713594898196E17, -7.78877196265950026825E17};
1837 Объявляет — const double YQ[] = {1.00000000000000000000E0, 5.94301592346128195359E2, 2.35564092943068577943E5, 7.34811944459721705660E7, 1.87601316108706159478E10, 3.88231277496238566008E12, 6.20557727146953693363E14, 6.87141087355300489866E16, 3.97270608116560655612E18};
1842 Объявляет — const T SQ2OPI = pset1<T>(.79788456080286535588);
1843 Объявляет — const T NEG_THPIO4 = pset1<T>(-2.35619449019234492885);
1844 Объявляет — const T TWOOPI = pset1<T>(0.636619772367581343075535);
1845 Объявляет — const T NEG_MAXNUM = pset1<T>(-NumTraits<double>::infinity());
1847 Объявляет — T z = pmul(x, x);
1848 Объявляет — T x_le_five = pdiv(internal::ppolevl<T, 5>::run(z, YP), internal::ppolevl<T, 8>::run(z, YQ));
1850 Записывает в x_le_five значение pmadd( x_le_five, x, pmul( TWOOPI, pmadd(generic_j1<T, double>::run(x), plog(x), pdiv(pset1<T>(-1.0), x))))
1855 Записывает в x_le_five значение pselect(pcmp_le(x, pset1<T>(0.0)), NEG_MAXNUM, x_le_five)
1856 Объявляет — T s = pdiv(pset1<T>(25.0), z);
1857 Объявляет — T p = pdiv( internal::ppolevl<T, 6>::run(s, PP), internal::ppolevl<T, 6>::run(s, PQ));
1860 Объявляет — T q = pdiv( internal::ppolevl<T, 7>::run(s, QP), internal::ppolevl<T, 7>::run(s, QQ));
1863 Объявляет — T xn = padd(x, NEG_THPIO4);
1864 Объявляет — T w = pdiv(pset1<T>(5.0), x);
1865 Записывает в p значение pmadd(p, psin(xn), pmul(w, pmul(q, pcos(xn))))
1866 Объявляет — T x_gt_five = pmul(p, pmul(SQ2OPI, prsqrt(x)));
1867 Возвращает pselect(pcmp_le(x, pset1<T>(5.0)), x_le_five, x_gt_five)
```

<a id="sym-1805889"></a>

## Eigen::internal::bessel_y1_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1874 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::bessel_y1_impl::run(const T x)
```

AST · строки 1874–1876

```
1875 Возвращает generic_y1<T>::run(x)
```

<a id="sym-1805890"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1884 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_i0,Scalar)
```

Границы Ctags с фрагментами · строки 1884–1887

```
1886 Возвращает EIGEN_MATHFUNC_IMPL(bessel_i0, Scalar)::run(x)
```

<a id="sym-1805891"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1890 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_i0e,Scalar)
```

Границы Ctags с фрагментами · строки 1890–1893

```
1892 Возвращает EIGEN_MATHFUNC_IMPL(bessel_i0e, Scalar)::run(x)
```

<a id="sym-1805892"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1896 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_i1,Scalar)
```

Границы Ctags с фрагментами · строки 1896–1899

```
1898 Возвращает EIGEN_MATHFUNC_IMPL(bessel_i1, Scalar)::run(x)
```

<a id="sym-1805893"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1902 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_i1e,Scalar)
```

Границы Ctags с фрагментами · строки 1902–1905

```
1904 Возвращает EIGEN_MATHFUNC_IMPL(bessel_i1e, Scalar)::run(x)
```

<a id="sym-1805894"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1908 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_k0,Scalar)
```

Границы Ctags с фрагментами · строки 1908–1911

```
1910 Возвращает EIGEN_MATHFUNC_IMPL(bessel_k0, Scalar)::run(x)
```

<a id="sym-1805895"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1914 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_k0e,Scalar)
```

Границы Ctags с фрагментами · строки 1914–1917

```
1916 Возвращает EIGEN_MATHFUNC_IMPL(bessel_k0e, Scalar)::run(x)
```

<a id="sym-1805896"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1920 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_k1,Scalar)
```

Границы Ctags с фрагментами · строки 1920–1923

```
1922 Возвращает EIGEN_MATHFUNC_IMPL(bessel_k1, Scalar)::run(x)
```

<a id="sym-1805897"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1926 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_k1e,Scalar)
```

Границы Ctags с фрагментами · строки 1926–1929

```
1928 Возвращает EIGEN_MATHFUNC_IMPL(bessel_k1e, Scalar)::run(x)
```

<a id="sym-1805898"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1932 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_j0,Scalar)
```

Границы Ctags с фрагментами · строки 1932–1935

```
1934 Возвращает EIGEN_MATHFUNC_IMPL(bessel_j0, Scalar)::run(x)
```

<a id="sym-1805899"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1938 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_y0,Scalar)
```

Границы Ctags с фрагментами · строки 1938–1941

```
1940 Возвращает EIGEN_MATHFUNC_IMPL(bessel_y0, Scalar)::run(x)
```

<a id="sym-1805900"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1944 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_j1,Scalar)
```

Границы Ctags с фрагментами · строки 1944–1947

```
1946 Возвращает EIGEN_MATHFUNC_IMPL(bessel_j1, Scalar)::run(x)
```

<a id="sym-1805901"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsImpl.h, строка 1950 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(bessel_y1,Scalar)
```

Границы Ctags с фрагментами · строки 1950–1953

```
1952 Возвращает EIGEN_MATHFUNC_IMPL(bessel_y1, Scalar)::run(x)
```

<a id="sym-1805902"></a>

## Eigen::internal::pbessel_i0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 21 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_i0(const Packet & x)
```

Возвращает результат numext::bessel_i0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает numext::bessel_i0(x)
```

<a id="sym-1805903"></a>

## Eigen::internal::pbessel_i0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 29 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_i0e(const Packet & x)
```

Возвращает результат numext::bessel_i0e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает numext::bessel_i0e(x)
```

<a id="sym-1805904"></a>

## Eigen::internal::pbessel_i1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 37 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_i1(const Packet & x)
```

Возвращает результат numext::bessel_i1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает numext::bessel_i1(x)
```

<a id="sym-1805905"></a>

## Eigen::internal::pbessel_i1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 45 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_i1e(const Packet & x)
```

Возвращает результат numext::bessel_i1e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает numext::bessel_i1e(x)
```

<a id="sym-1805906"></a>

## Eigen::internal::pbessel_j0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 53 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_j0(const Packet & x)
```

Возвращает результат numext::bessel_j0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает numext::bessel_j0(x)
```

<a id="sym-1805907"></a>

## Eigen::internal::pbessel_j1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 61 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_j1(const Packet & x)
```

Возвращает результат numext::bessel_j1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает numext::bessel_j1(x)
```

<a id="sym-1805908"></a>

## Eigen::internal::pbessel_y0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_y0(const Packet & x)
```

Возвращает результат numext::bessel_y0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает numext::bessel_y0(x)
```

<a id="sym-1805909"></a>

## Eigen::internal::pbessel_y1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 77 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_y1(const Packet & x)
```

Возвращает результат numext::bessel_y1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает numext::bessel_y1(x)
```

<a id="sym-1805910"></a>

## Eigen::internal::pbessel_k0

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_k0(const Packet & x)
```

Возвращает результат numext::bessel_k0 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает numext::bessel_k0(x)
```

<a id="sym-1805911"></a>

## Eigen::internal::pbessel_k0e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 93 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_k0e(const Packet & x)
```

Возвращает результат numext::bessel_k0e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает numext::bessel_k0e(x)
```

<a id="sym-1805912"></a>

## Eigen::internal::pbessel_k1

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 101 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_k1(const Packet & x)
```

Возвращает результат numext::bessel_k1 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает numext::bessel_k1(x)
```

<a id="sym-1805913"></a>

## Eigen::internal::pbessel_k1e

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/BesselFunctionsPacketMath.h, строка 109 · function

```
EIGEN_DEVICE_FUNC EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pbessel_k1e(const Packet & x)
```

Возвращает результат numext::bessel_k1e с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает numext::bessel_k1e(x)
```

<a id="sym-1805914"></a>

## Eigen::igamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 28 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseBinaryOp<Eigen::internal::scalar_igamma_op<typename Derived::Scalar>,const Derived,const ExponentDerived> Eigen::igamma(const Eigen::ArrayBase<Derived> & a,const Eigen::ArrayBase<ExponentDerived> & x)
```

AST · строки 28–34

```
30 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_igamma_op<typename Derived::Scalar>, const Derived, const ExponentDerived>( a.derived(), x.derived() )
```

<a id="sym-1805915"></a>

## Eigen::igamma_der_a

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 51 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseBinaryOp<Eigen::internal::scalar_igamma_der_a_op<typename Derived::Scalar>,const Derived,const ExponentDerived> Eigen::igamma_der_a(const Eigen::ArrayBase<Derived> & a,const Eigen::ArrayBase<ExponentDerived> & x)
```

AST · строки 51–55

```
52 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_igamma_der_a_op<typename Derived::Scalar>, const Derived, const ExponentDerived>( a.derived(), x.derived())
```

<a id="sym-1805916"></a>

## Eigen::gamma_sample_der_alpha

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 72 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseBinaryOp<Eigen::internal::scalar_gamma_sample_der_alpha_op<typename AlphaDerived::Scalar>,const AlphaDerived,const SampleDerived> Eigen::gamma_sample_der_alpha(const Eigen::ArrayBase<AlphaDerived> & alpha,const Eigen::ArrayBase<SampleDerived> & sample)
```

AST · строки 72–76

```
73 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_gamma_sample_der_alpha_op<typename AlphaDerived::Scalar>, const AlphaDerived, const SampleDerived>( alpha.derived(), sample.derived())
```

<a id="sym-1805917"></a>

## Eigen::igammac

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 90 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseBinaryOp<Eigen::internal::scalar_igammac_op<typename Derived::Scalar>,const Derived,const ExponentDerived> Eigen::igammac(const Eigen::ArrayBase<Derived> & a,const Eigen::ArrayBase<ExponentDerived> & x)
```

AST · строки 90–96

```
92 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_igammac_op<typename Derived::Scalar>, const Derived, const ExponentDerived>( a.derived(), x.derived() )
```

<a id="sym-1805918"></a>

## Eigen::polygamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 112 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseBinaryOp<Eigen::internal::scalar_polygamma_op<typename DerivedX::Scalar>,const DerivedN,const DerivedX> Eigen::polygamma(const Eigen::ArrayBase<DerivedN> & n,const Eigen::ArrayBase<DerivedX> & x)
```

AST · строки 112–118

```
114 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_polygamma_op<typename DerivedX::Scalar>, const DerivedN, const DerivedX>( n.derived(), x.derived() )
```

<a id="sym-1805919"></a>

## Eigen::betainc

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 132 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseTernaryOp<Eigen::internal::scalar_betainc_op<typename ArgXDerived::Scalar>,const ArgADerived,const ArgBDerived,const ArgXDerived> Eigen::betainc(const Eigen::ArrayBase<ArgADerived> & a,const Eigen::ArrayBase<ArgBDerived> & b,const Eigen::ArrayBase<ArgXDerived> & x)
```

AST · строки 132–139

```
134 Возвращает Eigen::CwiseTernaryOp<Eigen::internal::scalar_betainc_op<typename ArgXDerived::Scalar>, const ArgADerived, const ArgBDerived, const ArgXDerived>( a.derived(), b.derived(), x.derived() )
```

<a id="sym-1805920"></a>

## Eigen::zeta

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsArrayAPI.h, строка 156 · function

```
EIGEN_STRONG_INLINE const Eigen::CwiseBinaryOp<Eigen::internal::scalar_zeta_op<typename DerivedX::Scalar>,const DerivedX,const DerivedQ> Eigen::zeta(const Eigen::ArrayBase<DerivedX> & x,const Eigen::ArrayBase<DerivedQ> & q)
```

AST · строки 156–162

```
158 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_zeta_op<typename DerivedX::Scalar>, const DerivedX, const DerivedQ>( x.derived(), q.derived() )
```

<a id="sym-1805921"></a>

## Eigen::numext::lgamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 15 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::lgamma(const Eigen::bfloat16 & a)
```

Границы Ctags · строки 15–17

```
16 Возвращает Eigen::bfloat16(Eigen::numext::lgamma(static_cast<float>(a)))
```

<a id="sym-1805922"></a>

## Eigen::numext::digamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 18 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::digamma(const Eigen::bfloat16 & a)
```

Границы Ctags · строки 18–20

```
19 Возвращает Eigen::bfloat16(Eigen::numext::digamma(static_cast<float>(a)))
```

<a id="sym-1805923"></a>

## Eigen::numext::zeta

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 21 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::zeta(const Eigen::bfloat16 & x,const Eigen::bfloat16 & q)
```

Границы Ctags · строки 21–23

```
22 Возвращает Eigen::bfloat16(Eigen::numext::zeta(static_cast<float>(x), static_cast<float>(q)))
```

<a id="sym-1805924"></a>

## Eigen::numext::polygamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 24 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::polygamma(const Eigen::bfloat16 & n,const Eigen::bfloat16 & x)
```

Границы Ctags · строки 24–26

```
25 Возвращает Eigen::bfloat16(Eigen::numext::polygamma(static_cast<float>(n), static_cast<float>(x)))
```

<a id="sym-1805925"></a>

## Eigen::numext::erf

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 27 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::erf(const Eigen::bfloat16 & a)
```

Границы Ctags · строки 27–29

```
28 Возвращает Eigen::bfloat16(Eigen::numext::erf(static_cast<float>(a)))
```

<a id="sym-1805926"></a>

## Eigen::numext::erfc

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 30 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::erfc(const Eigen::bfloat16 & a)
```

Границы Ctags · строки 30–32

```
31 Возвращает Eigen::bfloat16(Eigen::numext::erfc(static_cast<float>(a)))
```

<a id="sym-1805927"></a>

## Eigen::numext::ndtri

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 33 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::ndtri(const Eigen::bfloat16 & a)
```

Границы Ctags · строки 33–35

```
34 Возвращает Eigen::bfloat16(Eigen::numext::ndtri(static_cast<float>(a)))
```

<a id="sym-1805928"></a>

## Eigen::numext::igamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 36 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::igamma(const Eigen::bfloat16 & a,const Eigen::bfloat16 & x)
```

Границы Ctags · строки 36–38

```
37 Возвращает Eigen::bfloat16(Eigen::numext::igamma(static_cast<float>(a), static_cast<float>(x)))
```

<a id="sym-1805929"></a>

## Eigen::numext::igamma_der_a

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 40 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::igamma_der_a(const Eigen::bfloat16 & a,const Eigen::bfloat16 & x)
```

Границы Ctags · строки 40–42

```
41 Возвращает Eigen::bfloat16(Eigen::numext::igamma_der_a(static_cast<float>(a), static_cast<float>(x)))
```

<a id="sym-1805930"></a>

## Eigen::numext::gamma_sample_der_alpha

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 44 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::gamma_sample_der_alpha(const Eigen::bfloat16 & alpha,const Eigen::bfloat16 & sample)
```

Границы Ctags · строки 44–46

```
45 Возвращает Eigen::bfloat16(Eigen::numext::gamma_sample_der_alpha(static_cast<float>(alpha), static_cast<float>(sample)))
```

<a id="sym-1805931"></a>

## Eigen::numext::igammac

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 47 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::igammac(const Eigen::bfloat16 & a,const Eigen::bfloat16 & x)
```

Границы Ctags · строки 47–49

```
48 Возвращает Eigen::bfloat16(Eigen::numext::igammac(static_cast<float>(a), static_cast<float>(x)))
```

<a id="sym-1805932"></a>

## Eigen::numext::betainc

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsBFloat16.h, строка 50 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::betainc(const Eigen::bfloat16 & a,const Eigen::bfloat16 & b,const Eigen::bfloat16 & x)
```

Границы Ctags · строки 50–52

```
51 Возвращает Eigen::bfloat16(Eigen::numext::betainc(static_cast<float>(a), static_cast<float>(b), static_cast<float>(x)))
```

<a id="sym-1805933"></a>

## Eigen::internal::scalar_igamma_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 26 · function

```
Eigen::internal::scalar_igamma_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_igamma_op)
```

Границы Ctags · строки 26–29

```
28 Объявляет — using numext::igamma;
28 Возвращает igamma(a, x)
```

<a id="sym-1805934"></a>

## Eigen::internal::scalar_igamma_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 31 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_igamma_op::packetOp(const Packet & a,const Packet & x) const
```

Возвращает результат internal::pigamma с аргументами a, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает internal::pigamma(a, x)
```

<a id="sym-1805935"></a>

## Eigen::internal::scalar_igamma_der_a_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 52 · function

```
Eigen::internal::scalar_igamma_der_a_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_igamma_der_a_op)
```

Границы Ctags · строки 52–56

```
54 Объявляет — using numext::igamma_der_a;
55 Возвращает igamma_der_a(a, x)
```

<a id="sym-1805936"></a>

## Eigen::internal::scalar_igamma_der_a_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 58 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_igamma_der_a_op::packetOp(const Packet & a,const Packet & x) const
```

Возвращает результат internal::pigamma_der_a с аргументами a, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает internal::pigamma_der_a(a, x)
```

<a id="sym-1805937"></a>

## Eigen::internal::scalar_gamma_sample_der_alpha_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 80 · function

```
Eigen::internal::scalar_gamma_sample_der_alpha_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_gamma_sample_der_alpha_op)
```

Границы Ctags · строки 80–84

```
82 Объявляет — using numext::gamma_sample_der_alpha;
83 Возвращает gamma_sample_der_alpha(alpha, sample)
```

<a id="sym-1805938"></a>

## Eigen::internal::scalar_gamma_sample_der_alpha_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_gamma_sample_der_alpha_op::packetOp(const Packet & alpha,const Packet & sample) const
```

Возвращает результат internal::pgamma_sample_der_alpha с аргументами alpha, sample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает internal::pgamma_sample_der_alpha(alpha, sample)
```

<a id="sym-1805939"></a>

## Eigen::internal::scalar_igammac_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 106 · function

```
Eigen::internal::scalar_igammac_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_igammac_op)
```

Границы Ctags · строки 106–109

```
108 Объявляет — using numext::igammac;
108 Возвращает igammac(a, x)
```

<a id="sym-1805940"></a>

## Eigen::internal::scalar_igammac_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 111 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_igammac_op::packetOp(const Packet & a,const Packet & x) const
```

Возвращает результат internal::pigammac с аргументами a, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает internal::pigammac(a, x)
```

<a id="sym-1805941"></a>

## Eigen::internal::scalar_betainc_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 131 · function

```
Eigen::internal::scalar_betainc_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_betainc_op)
```

Границы Ctags · строки 131–134

```
133 Объявляет — using numext::betainc;
133 Возвращает betainc(x, a, b)
```

<a id="sym-1805942"></a>

## Eigen::internal::scalar_betainc_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 136 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_betainc_op::packetOp(const Packet & x,const Packet & a,const Packet & b) const
```

Возвращает результат internal::pbetainc с аргументами x, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает internal::pbetainc(x, a, b)
```

<a id="sym-1805943"></a>

## Eigen::internal::scalar_lgamma_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 157 · function

```
Eigen::internal::scalar_lgamma_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_lgamma_op)
```

Границы Ctags · строки 157–160

```
159 Объявляет — using numext::lgamma;
159 Возвращает lgamma(a)
```

<a id="sym-1805944"></a>

## Eigen::internal::scalar_lgamma_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 162 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_lgamma_op::packetOp(const Packet & a) const
```

Возвращает результат internal::plgamma с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает internal::plgamma(a)
```

<a id="sym-1805945"></a>

## Eigen::internal::scalar_digamma_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 179 · function

```
Eigen::internal::scalar_digamma_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_digamma_op)
```

Границы Ctags · строки 179–182

```
181 Объявляет — using numext::digamma;
181 Возвращает digamma(a)
```

<a id="sym-1805946"></a>

## Eigen::internal::scalar_digamma_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 184 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_digamma_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pdigamma с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает internal::pdigamma(a)
```

<a id="sym-1805947"></a>

## Eigen::internal::scalar_zeta_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 201 · function

```
Eigen::internal::scalar_zeta_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_zeta_op)
```

Границы Ctags · строки 201–204

```
203 Объявляет — using numext::zeta;
203 Возвращает zeta(x, q)
```

<a id="sym-1805948"></a>

## Eigen::internal::scalar_zeta_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 206 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_zeta_op::packetOp(const Packet & x,const Packet & q) const
```

Возвращает результат internal::pzeta с аргументами x, q. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает internal::pzeta(x, q)
```

<a id="sym-1805949"></a>

## Eigen::internal::scalar_polygamma_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 223 · function

```
Eigen::internal::scalar_polygamma_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_polygamma_op)
```

Границы Ctags · строки 223–226

```
225 Объявляет — using numext::polygamma;
225 Возвращает polygamma(n, x)
```

<a id="sym-1805950"></a>

## Eigen::internal::scalar_polygamma_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 228 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_polygamma_op::packetOp(const Packet & n,const Packet & x) const
```

Возвращает результат internal::ppolygamma с аргументами n, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает internal::ppolygamma(n, x)
```

<a id="sym-1805951"></a>

## Eigen::internal::scalar_erf_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 245 · function

```
Eigen::internal::scalar_erf_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_erf_op)
```

Возвращает результат numext::erf с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 245–249

```
248 Возвращает numext::erf(a)
```

<a id="sym-1805952"></a>

## Eigen::internal::scalar_erf_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 251 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_erf_op::packetOp(const Packet & x) const
```

Возвращает результат perf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–253

```
252 Возвращает perf(x)
```

<a id="sym-1805953"></a>

## Eigen::internal::scalar_erfc_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 284 · function

```
Eigen::internal::scalar_erfc_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_erfc_op)
```

Границы Ctags · строки 284–287

```
286 Объявляет — using numext::erfc;
286 Возвращает erfc(a)
```

<a id="sym-1805954"></a>

## Eigen::internal::scalar_erfc_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 289 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_erfc_op::packetOp(const Packet & a) const
```

Возвращает результат internal::perfc с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает internal::perfc(a)
```

<a id="sym-1805955"></a>

## Eigen::internal::scalar_ndtri_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 307 · function

```
Eigen::internal::scalar_ndtri_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_ndtri_op)
```

Границы Ctags · строки 307–310

```
309 Объявляет — using numext::ndtri;
309 Возвращает ndtri(a)
```

<a id="sym-1805956"></a>

## Eigen::internal::scalar_ndtri_op::packetOp

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsFunctors.h, строка 312 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_ndtri_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pndtri с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает internal::pndtri(a)
```

<a id="sym-1805957"></a>

## Eigen::numext::lgamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 15 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::lgamma(const Eigen::half & a)
```

Границы Ctags · строки 15–17

```
16 Возвращает Eigen::half(Eigen::numext::lgamma(static_cast<float>(a)))
```

<a id="sym-1805958"></a>

## Eigen::numext::digamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 18 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::digamma(const Eigen::half & a)
```

Границы Ctags · строки 18–20

```
19 Возвращает Eigen::half(Eigen::numext::digamma(static_cast<float>(a)))
```

<a id="sym-1805959"></a>

## Eigen::numext::zeta

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 21 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::zeta(const Eigen::half & x,const Eigen::half & q)
```

Границы Ctags · строки 21–23

```
22 Возвращает Eigen::half(Eigen::numext::zeta(static_cast<float>(x), static_cast<float>(q)))
```

<a id="sym-1805960"></a>

## Eigen::numext::polygamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 24 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::polygamma(const Eigen::half & n,const Eigen::half & x)
```

Границы Ctags · строки 24–26

```
25 Возвращает Eigen::half(Eigen::numext::polygamma(static_cast<float>(n), static_cast<float>(x)))
```

<a id="sym-1805961"></a>

## Eigen::numext::erf

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 27 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::erf(const Eigen::half & a)
```

Границы Ctags · строки 27–29

```
28 Возвращает Eigen::half(Eigen::numext::erf(static_cast<float>(a)))
```

<a id="sym-1805962"></a>

## Eigen::numext::erfc

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 30 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::erfc(const Eigen::half & a)
```

Границы Ctags · строки 30–32

```
31 Возвращает Eigen::half(Eigen::numext::erfc(static_cast<float>(a)))
```

<a id="sym-1805963"></a>

## Eigen::numext::ndtri

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 33 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::ndtri(const Eigen::half & a)
```

Границы Ctags · строки 33–35

```
34 Возвращает Eigen::half(Eigen::numext::ndtri(static_cast<float>(a)))
```

<a id="sym-1805964"></a>

## Eigen::numext::igamma

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 36 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::igamma(const Eigen::half & a,const Eigen::half & x)
```

Границы Ctags · строки 36–38

```
37 Возвращает Eigen::half(Eigen::numext::igamma(static_cast<float>(a), static_cast<float>(x)))
```

<a id="sym-1805965"></a>

## Eigen::numext::igamma_der_a

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 40 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::igamma_der_a(const Eigen::half & a,const Eigen::half & x)
```

Границы Ctags · строки 40–42

```
41 Возвращает Eigen::half(Eigen::numext::igamma_der_a(static_cast<float>(a), static_cast<float>(x)))
```

<a id="sym-1805966"></a>

## Eigen::numext::gamma_sample_der_alpha

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 44 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::gamma_sample_der_alpha(const Eigen::half & alpha,const Eigen::half & sample)
```

Границы Ctags · строки 44–46

```
45 Возвращает Eigen::half(Eigen::numext::gamma_sample_der_alpha(static_cast<float>(alpha), static_cast<float>(sample)))
```

<a id="sym-1805967"></a>

## Eigen::numext::igammac

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 47 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::igammac(const Eigen::half & a,const Eigen::half & x)
```

Границы Ctags · строки 47–49

```
48 Возвращает Eigen::half(Eigen::numext::igammac(static_cast<float>(a), static_cast<float>(x)))
```

<a id="sym-1805968"></a>

## Eigen::numext::betainc

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsHalf.h, строка 50 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::betainc(const Eigen::half & a,const Eigen::half & b,const Eigen::half & x)
```

Границы Ctags · строки 50–52

```
51 Возвращает Eigen::half(Eigen::numext::betainc(static_cast<float>(a), static_cast<float>(b), static_cast<float>(x)))
```

<a id="sym-1805969"></a>

## Eigen::internal::lgamma_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::lgamma_impl::run(const Scalar)
```

AST · строки 47–51

```
48 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, Scalar>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
50 Возвращает Scalar(0)
```

<a id="sym-1805970"></a>

## Eigen::internal::lgamma_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::lgamma_impl::run(float x)
```

AST · строки 75–84

```
76 Ветка препроцессора — #if !defined(EIGEN_GPU_COMPILE_PHASE) && defined (EIGEN_HAS_LGAMMA_R) && !defined(__APPLE__)
77   Объявляет — int dummy;
78   Возвращает ::lgammaf_r(x, &dummy)
79   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
80     Возвращает cl::sycl::lgamma(x)
81     Ветка препроцессора — #else
82       Возвращает ::lgammaf(x)
```

<a id="sym-1805971"></a>

## Eigen::internal::lgamma_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 90 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::lgamma_impl::run(double x)
```

AST · строки 90–99

```
91 Ветка препроцессора — #if !defined(EIGEN_GPU_COMPILE_PHASE) && defined(EIGEN_HAS_LGAMMA_R) && !defined(__APPLE__)
92   Объявляет — int dummy;
93   Возвращает ::lgamma_r(x, &dummy)
94   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
95     Возвращает cl::sycl::lgamma(x)
96     Ветка препроцессора — #else
97       Возвращает ::lgamma(x)
```

<a id="sym-1805972"></a>

## Eigen::internal::digamma_impl_maybe_poly::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 130 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::digamma_impl_maybe_poly::run(const Scalar)
```

AST · строки 130–134

```
131 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, Scalar>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
133 Возвращает Scalar(0)
```

<a id="sym-1805973"></a>

## Eigen::internal::digamma_impl_maybe_poly::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 141 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::digamma_impl_maybe_poly::run(const float s)
```

AST · строки 141–154

```
142 Объявляет — const float A[] = { -4.16666666666666666667E-3f, 3.96825396825396825397E-3f, -8.33333333333333333333E-3f, 8.33333333333333333333E-2f };
149 Объявляет — float z;
150 Если (s < 1.0e8f)
151   Записывает в z значение 1.0f / (s * s)
152   Возвращает z * internal::ppolevl<float, 3>::run(z, A)
153 Иначе
153   Возвращает 0.0f
```

<a id="sym-1805974"></a>

## Eigen::internal::digamma_impl_maybe_poly::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 160 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::digamma_impl_maybe_poly::run(const double s)
```

AST · строки 160–177

```
161 Объявляет — const double A[] = { 8.33333333333333333333E-2, -2.10927960927960927961E-2, 7.57575757575757575758E-3, -4.16666666666666666667E-3, 3.96825396825396825397E-3, -8.33333333333333333333E-3, 8.33333333333333333333E-2 };
171 Объявляет — double z;
172 Если (s < 1.0e17)
173   Записывает в z значение 1.0 / (s * s)
174   Возвращает z * internal::ppolevl<double, 6>::run(z, A)
176 Иначе
176   Возвращает 0.0
```

<a id="sym-1805975"></a>

## Eigen::internal::digamma_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 183 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::digamma_impl::run(Scalar x)
```

AST · строки 183–289

```
241 Объявляет — Scalar p, q, nz, s, w, y;
242 Объявляет — bool negative = false;
244 Объявляет — const Scalar nan = NumTraits<Scalar>::quiet_NaN();
245 Объявляет — const Scalar m_pi = Scalar(EIGEN_PI);
247 Объявляет — const Scalar zero = Scalar(0);
248 Объявляет — const Scalar one = Scalar(1);
249 Объявляет — const Scalar half = Scalar(0.5);
250 Записывает в nz значение zero
252 Если (x <= zero)
253   Записывает в negative значение true
254   Записывает в q значение x
255   Записывает в p значение numext::floor(q)
256   Если (p == q)
257     Возвращает nan
262   Записывает в nz значение q - p
263   Если (nz != half)
264     Если (nz > half)
265       Обновляет p операцией += с one
266       Записывает в nz значение q - p
268     Записывает в nz значение m_pi / numext::tan(m_pi * nz)
270   Иначе
271     Записывает в nz значение zero
273   Записывает в x значение one - x
277 Записывает в s значение x
278 Записывает в w значение zero
279 Цикл с условием — while (s < Scalar(10))
280   Обновляет w операцией += с one / s
281   Обновляет s операцией += с one
284 Записывает в y значение digamma_impl_maybe_poly<Scalar>::run(s)
286 Записывает в y значение numext::log(s) - (half / s) - y - w
288 Возвращает (negative) ? y - nz : y
```

<a id="sym-1805976"></a>

## Eigen::internal::generic_fast_erf_float

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 304 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_fast_erf_float(const T & a_x)
```

AST · строки 304–346

```
307 Объявляет — const T plus_4 = pset1<T>(4.f);
308 Объявляет — const T minus_4 = pset1<T>(-4.f);
309 Объявляет — const T x = pmax(pmin(a_x, plus_4), minus_4);
311 Объявляет — const T alpha_1 = pset1<T>(-1.60960333262415e-02f);
312 Объявляет — const T alpha_3 = pset1<T>(-2.95459980854025e-03f);
313 Объявляет — const T alpha_5 = pset1<T>(-7.34990630326855e-04f);
314 Объявляет — const T alpha_7 = pset1<T>(-5.69250639462346e-05f);
315 Объявляет — const T alpha_9 = pset1<T>(-2.10102402082508e-06f);
316 Объявляет — const T alpha_11 = pset1<T>(2.77068142495902e-08f);
317 Объявляет — const T alpha_13 = pset1<T>(-2.72614225801306e-10f);
320 Объявляет — const T beta_0 = pset1<T>(-1.42647390514189e-02f);
321 Объявляет — const T beta_2 = pset1<T>(-7.37332916720468e-03f);
322 Объявляет — const T beta_4 = pset1<T>(-1.68282697438203e-03f);
323 Объявляет — const T beta_6 = pset1<T>(-2.13374055278905e-04f);
324 Объявляет — const T beta_8 = pset1<T>(-1.45660718464996e-05f);
327 Объявляет — const T x2 = pmul(x, x);
330 Объявляет — T p = pmadd(x2, alpha_13, alpha_11);
331 Записывает в p значение pmadd(x2, p, alpha_9)
332 Записывает в p значение pmadd(x2, p, alpha_7)
333 Записывает в p значение pmadd(x2, p, alpha_5)
334 Записывает в p значение pmadd(x2, p, alpha_3)
335 Записывает в p значение pmadd(x2, p, alpha_1)
336 Записывает в p значение pmul(x, p)
339 Объявляет — T q = pmadd(x2, beta_8, beta_6);
340 Записывает в q значение pmadd(x2, q, beta_4)
341 Записывает в q значение pmadd(x2, q, beta_2)
342 Записывает в q значение pmadd(x2, q, beta_0)
345 Возвращает pdiv(p, q)
```

<a id="sym-1805977"></a>

## Eigen::internal::erf_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 351 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::erf_impl::run(const T & x)
```

Возвращает результат generic_fast_erf_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–353

```
352 Возвращает generic_fast_erf_float(x)
```

<a id="sym-1805978"></a>

## Eigen::internal::erf_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 365 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::erf_impl::run(float x)
```

AST · строки 365–371

```
366 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
367   Возвращает cl::sycl::erf(x)
368   Ветка препроцессора — #else
369     Возвращает generic_fast_erf_float(x)
```

<a id="sym-1805979"></a>

## Eigen::internal::erf_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 377 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::erf_impl::run(double x)
```

AST · строки 377–383

```
378 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
379   Возвращает cl::sycl::erf(x)
380   Ветка препроцессора — #else
381     Возвращает ::erf(x)
```

<a id="sym-1805980"></a>

## Eigen::internal::erfc_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 394 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::erfc_impl::run(const Scalar)
```

AST · строки 394–398

```
395 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, Scalar>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
397 Возвращает Scalar(0)
```

<a id="sym-1805981"></a>

## Eigen::internal::erfc_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 410 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::erfc_impl::run(const float x)
```

AST · строки 410–416

```
411 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
412   Возвращает cl::sycl::erfc(x)
413   Ветка препроцессора — #else
414     Возвращает ::erfcf(x)
```

<a id="sym-1805982"></a>

## Eigen::internal::erfc_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 422 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::erfc_impl::run(const double x)
```

AST · строки 422–428

```
423 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
424   Возвращает cl::sycl::erfc(x)
425   Ветка препроцессора — #else
426     Возвращает ::erfc(x)
```

<a id="sym-1805983"></a>

## Eigen::internal::flipsign

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 491 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::flipsign(const T & should_flipsign,const T & x)
```

AST · строки 491–497

```
493 Операция — typedef typename unpacket_traits<T>::type Scalar;
494 Объявляет — const T sign_mask = pset1<T>(Scalar(-0.0));
495 Объявляет — T sign_bit = pand<T>(should_flipsign, sign_mask);
496 Возвращает pxor<T>(sign_bit, x)
```

<a id="sym-1805984"></a>

## Eigen::internal::flipsign

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 500 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::flipsign(const double & should_flipsign,const double & x)
```

Границы Ctags · строки 500–503

```
502 Возвращает should_flipsign == 0 ? x : -x
```

<a id="sym-1805985"></a>

## Eigen::internal::flipsign

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 506 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::flipsign(const float & should_flipsign,const float & x)
```

Границы Ctags · строки 506–509

```
508 Возвращает should_flipsign == 0 ? x : -x
```

<a id="sym-1805986"></a>

## Eigen::internal::generic_ndtri_gt_exp_neg_two

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 516 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_ndtri_gt_exp_neg_two(const T & b)
```

AST · строки 516–546

```
517 Объявляет — const ScalarType p0[] = { ScalarType(-5.99633501014107895267e1), ScalarType(9.80010754185999661536e1), ScalarType(-5.66762857469070293439e1), ScalarType(1.39312609387279679503e1), ScalarType(-1.23916583867381258016e0) };
524 Объявляет — const ScalarType q0[] = { ScalarType(1.0), ScalarType(1.95448858338141759834e0), ScalarType(4.67627912898881538453e0), ScalarType(8.63602421390890590575e1), ScalarType(-2.25462687854119370527e2), ScalarType(2.00260212380060660359e2), ScalarType(-8.20372256168333339912e1), ScalarType(1.59056225126211695515e1), ScalarType(-1.18331621121330003142e0) };
535 Объявляет — const T sqrt2pi = pset1<T>(ScalarType(2.50662827463100050242e0));
536 Объявляет — const T half = pset1<T>(ScalarType(0.5));
537 Объявляет — T c, c2, ndtri_gt_exp_neg_two;
539 Записывает в c значение psub(b, half)
540 Записывает в c2 значение pmul(c, c)
541 Записывает в ndtri_gt_exp_neg_two значение pmadd(c, pmul( c2, pdiv( internal::ppolevl<T, 4>::run(c2, p0), internal::ppolevl<T, 8>::run(c2, q0))), c)
545 Возвращает pmul(ndtri_gt_exp_neg_two, sqrt2pi)
```

<a id="sym-1805987"></a>

## Eigen::internal::generic_ndtri_lt_exp_neg_two

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 549 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::generic_ndtri_lt_exp_neg_two(const T & b,const T & should_flipsign)
```

AST · строки 549–617

```
554 Объявляет — const ScalarType p1[] = { ScalarType(4.05544892305962419923e0), ScalarType(3.15251094599893866154e1), ScalarType(5.71628192246421288162e1), ScalarType(4.40805073893200834700e1), ScalarType(1.46849561928858024014e1), ScalarType(2.18663306850790267539e0), ScalarType(-1.40256079171354495875e-1), ScalarType(-3.50424626827848203418e-2), ScalarType(-8.57456785154685413611e-4) };
565 Объявляет — const ScalarType q1[] = { ScalarType(1.0), ScalarType(1.57799883256466749731e1), ScalarType(4.53907635128879210584e1), ScalarType(4.13172038254672030440e1), ScalarType(1.50425385692907503408e1), ScalarType(2.50464946208309415979e0), ScalarType(-1.42182922854787788574e-1), ScalarType(-3.80806407691578277194e-2), ScalarType(-9.33259480895457427372e-4) };
579 Объявляет — const ScalarType p2[] = { ScalarType(3.23774891776946035970e0), ScalarType(6.91522889068984211695e0), ScalarType(3.93881025292474443415e0), ScalarType(1.33303460815807542389e0), ScalarType(2.01485389549179081538e-1), ScalarType(1.23716634817820021358e-2), ScalarType(3.01581553508235416007e-4), ScalarType(2.65806974686737550832e-6), ScalarType(6.23974539184983293730e-9) };
590 Объявляет — const ScalarType q2[] = { ScalarType(1.0), ScalarType(6.02427039364742014255e0), ScalarType(3.67983563856160859403e0), ScalarType(1.37702099489081330271e0), ScalarType(2.16236993594496635890e-1), ScalarType(1.34204006088543189037e-2), ScalarType(3.28014464682127739104e-4), ScalarType(2.89247864745380683936e-6), ScalarType(6.79019408009981274425e-9) };
601 Объявляет — const T eight = pset1<T>(ScalarType(8.0));
602 Объявляет — const T one = pset1<T>(ScalarType(1));
603 Объявляет — const T neg_two = pset1<T>(ScalarType(-2));
604 Объявляет — T x, x0, x1, z;
606 Записывает в x значение psqrt(pmul(neg_two, plog(b)))
607 Записывает в x0 значение psub(x, pdiv(plog(x), x))
608 Записывает в z значение pdiv(one, x)
609 Записывает в x1 значение pmul( z, pselect( pcmp_lt(x, eight), pdiv(internal::ppolevl<T, 8>::run(z, p1), internal::ppolevl<T, 8>::run(z, q1)), pdiv(internal::ppolevl<T, 8>::run(z, p2), internal::ppolevl<T, 8>::run(z, q2))))
616 Возвращает flipsign(should_flipsign, psub(x0, x1))
```

<a id="sym-1805988"></a>

## Eigen::internal::generic_ndtri

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 621 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::internal::generic_ndtri(const T & a)
```

AST · строки 621–642

```
622 Объявляет — const T maxnum = pset1<T>(NumTraits<ScalarType>::infinity());
623 Объявляет — const T neg_maxnum = pset1<T>(-NumTraits<ScalarType>::infinity());
625 Объявляет — const T zero = pset1<T>(ScalarType(0));
626 Объявляет — const T one = pset1<T>(ScalarType(1));
628 Объявляет — const T exp_neg_two = pset1<T>(ScalarType(0.13533528323661269189));
629 Объявляет — T b, ndtri, should_flipsign;
631 Записывает в should_flipsign значение pcmp_le(a, psub(one, exp_neg_two))
632 Записывает в b значение pselect(should_flipsign, a, psub(one, a))
634 Записывает в ndtri значение pselect( pcmp_lt(exp_neg_two, b), generic_ndtri_gt_exp_neg_two<T, ScalarType>(b), generic_ndtri_lt_exp_neg_two<T, ScalarType>(b, should_flipsign))
639 Возвращает pselect( pcmp_le(a, zero), neg_maxnum, pselect(pcmp_le(one, a), maxnum, ndtri))
```

<a id="sym-1805989"></a>

## Eigen::internal::ndtri_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 654 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::ndtri_impl::run(const Scalar)
```

AST · строки 654–658

```
655 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, Scalar>::value == false), THIS_TYPE_IS_NOT_SUPPORTED)
657 Возвращает Scalar(0)
```

<a id="sym-1805990"></a>

## Eigen::internal::ndtri_impl::run

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 666 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::ndtri_impl::run(const Scalar x)
```

AST · строки 666–668

```
667 Возвращает generic_ndtri<Scalar, Scalar>(x)
```

<a id="sym-1805991"></a>

## Eigen::internal::cephes_helper::machep

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 687 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::cephes_helper::machep()
```

AST · строки 687–687

```
687 Вызывает assert(false && "machep not supported for this type")
687 Возвращает 0.0
```

<a id="sym-1805992"></a>

## Eigen::internal::cephes_helper::big

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 689 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::cephes_helper::big()
```

AST · строки 689–689

```
689 Вызывает assert(false && "big not supported for this type")
689 Возвращает 0.0
```

<a id="sym-1805993"></a>

## Eigen::internal::cephes_helper::biginv

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 691 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::cephes_helper::biginv()
```

AST · строки 691–691

```
691 Вызывает assert(false && "biginv not supported for this type")
691 Возвращает 0.0
```

<a id="sym-1805994"></a>

## Eigen::internal::cephes_helper::machep

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 697 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::cephes_helper::machep()
```

AST · строки 697–699

```
698 Возвращает NumTraits<float>::epsilon() / 2
```

<a id="sym-1805995"></a>

## Eigen::internal::cephes_helper::big

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 701 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::cephes_helper::big()
```

AST · строки 701–704

```
703 Возвращает 1.0f / (NumTraits<float>::epsilon() / 2)
```

<a id="sym-1805996"></a>

## Eigen::internal::cephes_helper::biginv

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 706 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::cephes_helper::biginv()
```

Возвращает результат machep без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает machep()
```

<a id="sym-1805997"></a>

## Eigen::internal::cephes_helper::machep

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 715 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::cephes_helper::machep()
```

AST · строки 715–717

```
716 Возвращает NumTraits<double>::epsilon() / 2
```

<a id="sym-1805998"></a>

## Eigen::internal::cephes_helper::big

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 719 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::cephes_helper::big()
```

AST · строки 719–721

```
720 Возвращает 1.0 / NumTraits<double>::epsilon()
```

<a id="sym-1805999"></a>

## Eigen::internal::cephes_helper::biginv

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 723 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::cephes_helper::biginv()
```

AST · строки 723–726

```
725 Возвращает NumTraits<double>::epsilon()
```

<a id="sym-1806000"></a>

## Eigen::internal::main_igamma_term

Source/ThirdParty/Eigen/unsupported/Eigen/src/SpecialFunctions/SpecialFunctionsImpl.h, строка 733 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::internal::main_igamma_term(Scalar a,Scalar x)
```

AST · строки 733–742

```
735 Объявляет — Scalar logax = a * numext::log(x) - x - lgamma_impl<Scalar>::run(a);
736 Если (logax < -numext::log(NumTraits<Scalar>::highest()) || // Assuming x and a aren't Nan. (numext::isnan)(logax))
739   Возвращает Scalar(0)
741 Возвращает numext::exp(logax)
```

