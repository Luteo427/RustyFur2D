# Записи 641001–642000

[По модулям](README.md) · [Предыдущий том](symbols-0641.md) · [Следующий том](symbols-0643.md)

<a id="sym-641001"></a>

## gte::ApprPolynomialSpecial2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 45 · prototype

```
Real gte::ApprPolynomialSpecial2::Error(std::array<Real,2> const & observation) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641010)

Комментарий исходника

```
Compute the model error for the specified observation for the current
model parameters.  The returned value for observation (x0,w0) is
|w(x0) - w0|, where w(x) is the fitted polynomial.
```

<a id="sym-641002"></a>

## gte::ApprPolynomialSpecial2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 48 · prototype

```
std::vector<Real> const & gte::ApprPolynomialSpecial2::GetParameters() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641011)

Комментарий исходника

```
Get the parameters of the model.
```

<a id="sym-641003"></a>

## gte::ApprPolynomialSpecial2::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 52 · prototype

```
std::array<Real,2> const & gte::ApprPolynomialSpecial2::GetXDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641012)

Комментарий исходника

```
Evaluate the polynomial.  The domain interval is provided so you can
interpolate (x in domain) or extrapolate (x not in domain).
```

<a id="sym-641004"></a>

## gte::ApprPolynomialSpecial2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 53 · prototype

```
Real gte::ApprPolynomialSpecial2::Evaluate(Real x) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641013)

<a id="sym-641005"></a>

## gte::ApprPolynomialSpecial2::Transform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 57 · prototype

```
void gte::ApprPolynomialSpecial2::Transform(std::vector<std::array<Real,2>> const & observations,std::vector<int> const & indices,std::vector<std::array<Real,2>> & transformed)
```

[Разбор связанной реализации](symbols-0642.md#sym-641014)

Комментарий исходника

```
Transform the (x,w) values to (x',w') in [-1,1]^2.
```

<a id="sym-641006"></a>

## gte::ApprPolynomialSpecial2::DoLeastSquares

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 62 · prototype

```
bool gte::ApprPolynomialSpecial2::DoLeastSquares(std::vector<std::array<Real,2>> & transformed)
```

[Разбор связанной реализации](symbols-0642.md#sym-641015)

Комментарий исходника

```
The least-squares fitting algorithm for the transformed data.
```

<a id="sym-641007"></a>

## gte::ApprPolynomialSpecial2::ApprPolynomialSpecial2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 82 · function

```
gte::ApprPolynomialSpecial2::ApprPolynomialSpecial2(std::vector<int> const & degrees)
```

AST · строки 82–113

```
84 Инициализирует — : mDegrees(degrees), mParameters(degrees.size())
88 Ветка препроцессора — #if !defined(GTE_NO_LOGGER)
89   Вызывает LogAssert(mDegrees.size() > 0, "The input array must have elements.")
90   Объявляет — int lastDegree = -1;
91   Перебор — for (auto degree : mDegrees)
93     Вызывает LogAssert(degree > lastDegree, "Degrees must be increasing.")
94     Записывает в lastDegree значение degree
98 Записывает в mXDomain[0] значение std::numeric_limits<Real>::max()
99 Записывает в mXDomain[1] значение -mXDomain[0]
100 Записывает в mWDomain[0] значение std::numeric_limits<Real>::max()
101 Записывает в mWDomain[1] значение -mWDomain[0]
102 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
104 Записывает в mScale[0] значение (Real)0
105 Записывает в mScale[1] значение (Real)0
106 Записывает в mInvTwoWScale значение (Real)0
111 Вызывает mXPowers.resize(2 * mDegrees.back() + 1)
112 Записывает в mXPowers[0] значение (Real)1
```

<a id="sym-641008"></a>

## gte::ApprPolynomialSpecial2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 116 · function

```
int gte::ApprPolynomialSpecial2::GetMinimumRequired() const
```

AST · строки 116–119

```
118 Возвращает static_cast<int>(mParameters.size())
```

<a id="sym-641009"></a>

## gte::ApprPolynomialSpecial2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 122 · function

```
bool gte::ApprPolynomialSpecial2::Fit(std::vector<std::array<Real,2>> const & observations,std::vector<int> const & indices)
```

AST · строки 122–138

```
126 Если (indices.size() > 0)
129   Объявляет — std::vector<std::array<Real, 2>> transformed;
130   Вызывает Transform(observations, indices, transformed)
133   Возвращает DoLeastSquares(transformed)
136 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
137 Возвращает false
```

<a id="sym-641010"></a>

## gte::ApprPolynomialSpecial2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 141 · function

```
Real gte::ApprPolynomialSpecial2::Error(std::array<Real,2> const & observation) const
```

AST · строки 141–147

```
144 Объявляет — Real w = Evaluate(observation[0]);
145 Объявляет — Real error = std::abs(w - observation[1]);
146 Возвращает error
```

<a id="sym-641011"></a>

## gte::ApprPolynomialSpecial2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 150 · function

```
std::vector<Real> const & gte::ApprPolynomialSpecial2::GetParameters() const
```

Границы Ctags · строки 150–153

```
152 Возвращает mParameters
```

<a id="sym-641012"></a>

## gte::ApprPolynomialSpecial2::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 156 · function

```
std::array<Real,2> const & gte::ApprPolynomialSpecial2::GetXDomain() const
```

Границы Ctags · строки 156–159

```
158 Возвращает mXDomain
```

<a id="sym-641013"></a>

## gte::ApprPolynomialSpecial2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 162 · function

```
Real gte::ApprPolynomialSpecial2::Evaluate(Real x) const
```

AST · строки 162–185

```
165 Записывает в x значение (Real)-1 + ((Real)2) * mScale[0] * (x - mXDomain[0])
168 Объявляет — int jmax = mDegrees.back();
169 Цикл — for (int j = 1; j <= jmax; ++j)
171   Записывает в mXPowers[j] значение mXPowers[j - 1] * x
174 Объявляет — Real w = (Real)0;
175 Объявляет — int isup = static_cast<int>(mDegrees.size());
176 Цикл — for (int i = 0; i < isup; ++i)
178   Объявляет — Real xp = mXPowers[mDegrees[i]];
179   Обновляет w операцией += с mParameters[i] * xp
183 Записывает в w значение (w + (Real)1) * mInvTwoWScale + mWDomain[0]
184 Возвращает w
```

<a id="sym-641014"></a>

## gte::ApprPolynomialSpecial2::Transform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 188 · function

```
void gte::ApprPolynomialSpecial2::Transform(std::vector<std::array<Real,2>> const & observations,std::vector<int> const & indices,std::vector<std::array<Real,2>> & transformed)
```

AST · строки 188–235

```
193 Объявляет — int numSamples = static_cast<int>(indices.size());
194 Вызывает transformed.resize(numSamples)
196 Объявляет — std::array<Real, 2> omin = observations[indices[0]];
197 Объявляет — std::array<Real, 2> omax = omin;
198 Объявляет — std::array<Real, 2> obs;
199 Объявляет — int s, i;
200 Цикл — for (s = 1; s < numSamples; ++s)
202   Записывает в obs значение observations[indices[s]]
203   Цикл — for (i = 0; i < 2; ++i)
205     Если (obs[i] < omin[i])
207       Записывает в omin[i] значение obs[i]
209     Иначе
209       Если (obs[i] > omax[i])
211         Записывает в omax[i] значение obs[i]
216 Записывает в mXDomain[0] значение omin[0]
217 Записывает в mXDomain[1] значение omax[0]
218 Записывает в mWDomain[0] значение omin[1]
219 Записывает в mWDomain[1] значение omax[1]
220 Цикл — for (i = 0; i < 2; ++i)
222   Записывает в mScale[i] значение ((Real)1) / (omax[i] - omin[i])
225 Цикл — for (s = 0; s < numSamples; ++s)
227   Записывает в obs значение observations[indices[s]]
228   Цикл — for (i = 0; i < 2; ++i)
230     Записывает в transformed[s][i] значение (Real)-1 + ((Real)2) * mScale[i] * (obs[i] - omin[i])
234 Записывает в mInvTwoWScale значение ((Real)0.5) / mScale[1]
```

<a id="sym-641015"></a>

## gte::ApprPolynomialSpecial2::DoLeastSquares

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 238 · function

```
bool gte::ApprPolynomialSpecial2::DoLeastSquares(std::vector<std::array<Real,2>> & transformed)
```

AST · строки 238–302

```
243 Объявляет — int size = static_cast<int>(mDegrees.size());
244 Объявляет — GMatrix<Real> A(size, size);
245 Вызывает A.MakeZero()
246 Объявляет — GVector<Real> B(size);
247 Вызывает B.MakeZero()
249 Объявляет — int numSamples = static_cast<int>(transformed.size());
250 Объявляет — int twoMaxXDegree = 2 * mDegrees.back();
251 Объявляет — int row, col;
252 Цикл — for (int i = 0; i < numSamples; ++i)
255   Объявляет — Real x = transformed[i][0];
256   Объявляет — Real w = transformed[i][1];
257   Цикл — for (int j = 0; j <= twoMaxXDegree; ++j)
259     Записывает в mXPowers[j] значение mXPowers[j - 1] * x
262   Цикл — for (row = 0; row < size; ++row)
265     Цикл — for (col = row; col < size; ++col)
267       Обновляет A(row, col) операцией += с mXPowers[mDegrees[row] + mDegrees[col]]
271     Обновляет B[row] операцией += с mXPowers[mDegrees[row]] * w
277 Цикл — for (row = 0; row < size; ++row)
279   Цикл — for (col = 0; col < row; ++col)
281     Записывает в A(row, col) значение A(col, row)
286 Объявляет — Real invNumSamples = ((Real)1) / (Real)numSamples;
287 Обновляет A операцией *= с invNumSamples
288 Обновляет B операцией *= с invNumSamples
291 Объявляет — GVector<Real> coefficients = Inverse(A) * B;
292 Объявляет — bool hasNonzero = false;
293 Цикл — for (int i = 0; i < size; ++i)
295   Записывает в mParameters[i] значение coefficients[i]
296   Если (coefficients[i] != (Real)0)
298     Записывает в hasNonzero значение true
301 Возвращает hasNonzero
```

<a id="sym-641016"></a>

## gte::ApprPolynomialSpecial3::ApprPolynomialSpecial3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 32 · prototype

```
gte::ApprPolynomialSpecial3::ApprPolynomialSpecial3(std::vector<int> const & xDegrees,std::vector<int> const & yDegrees)
```

[Разбор связанной реализации](symbols-0642.md#sym-641026)

Комментарий исходника

```
Initialize the model parameters to zero.  The degrees must be
nonnegative and strictly increasing.
```

<a id="sym-641017"></a>

## gte::ApprPolynomialSpecial3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 36 · prototype

```
int gte::ApprPolynomialSpecial3::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641027)

Комментарий исходника

```
The minimum number of observations required to fit the model.
```

<a id="sym-641018"></a>

## gte::ApprPolynomialSpecial3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 40 · prototype

```
bool gte::ApprPolynomialSpecial3::Fit(std::vector<std::array<Real,3>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0642.md#sym-641028)

Комментарий исходника

```
Estimate the model parameters for all observations specified by the
indices.  This function is called by the base-class Fit(...) functions.
```

<a id="sym-641019"></a>

## gte::ApprPolynomialSpecial3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 46 · prototype

```
Real gte::ApprPolynomialSpecial3::Error(std::array<Real,3> const & observation) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641029)

Комментарий исходника

```
Compute the model error for the specified observation for the current
model parameters.  The returned value for observation (x0,w0) is
|w(x0) - w0|, where w(x) is the fitted polynomial.
```

<a id="sym-641020"></a>

## gte::ApprPolynomialSpecial3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 49 · prototype

```
std::vector<Real> const & gte::ApprPolynomialSpecial3::GetParameters() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641030)

Комментарий исходника

```
Get the parameters of the model.
```

<a id="sym-641021"></a>

## gte::ApprPolynomialSpecial3::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 53 · prototype

```
std::array<Real,2> const & gte::ApprPolynomialSpecial3::GetXDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641031)

Комментарий исходника

```
Evaluate the polynomial.  The domain interval is provided so you can
interpolate ((x,y) in domain) or extrapolate ((x,y) not in domain).
```

<a id="sym-641022"></a>

## gte::ApprPolynomialSpecial3::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 54 · prototype

```
std::array<Real,2> const & gte::ApprPolynomialSpecial3::GetYDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641032)

<a id="sym-641023"></a>

## gte::ApprPolynomialSpecial3::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 55 · prototype

```
Real gte::ApprPolynomialSpecial3::Evaluate(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641033)

<a id="sym-641024"></a>

## gte::ApprPolynomialSpecial3::Transform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 59 · prototype

```
void gte::ApprPolynomialSpecial3::Transform(std::vector<std::array<Real,3>> const & observations,std::vector<int> const & indices,std::vector<std::array<Real,3>> & transformed)
```

[Разбор связанной реализации](symbols-0642.md#sym-641034)

Комментарий исходника

```
Transform the (x,y,w) values to (x',y',w') in [-1,1]^3.
```

<a id="sym-641025"></a>

## gte::ApprPolynomialSpecial3::DoLeastSquares

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 64 · prototype

```
bool gte::ApprPolynomialSpecial3::DoLeastSquares(std::vector<std::array<Real,3>> & transformed)
```

[Разбор связанной реализации](symbols-0642.md#sym-641035)

Комментарий исходника

```
The least-squares fitting algorithm for the transformed data.
```

<a id="sym-641026"></a>

## gte::ApprPolynomialSpecial3::ApprPolynomialSpecial3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 85 · function

```
gte::ApprPolynomialSpecial3::ApprPolynomialSpecial3(std::vector<int> const & xDegrees,std::vector<int> const & yDegrees)
```

AST · строки 85–133

```
87 Инициализирует — : mXDegrees(xDegrees), mYDegrees(yDegrees), mParameters(mXDegrees.size() * mYDegrees.size())
92 Ветка препроцессора — #if !defined(GTE_NO_LOGGER)
93   Вызывает LogAssert(mXDegrees.size() == mYDegrees.size(), "The input arrays must have the same size.")
96   Вызывает LogAssert(mXDegrees.size() > 0, "The input array must have elements.")
97   Объявляет — int lastDegree = -1;
98   Перебор — for (auto degree : mXDegrees)
100     Вызывает LogAssert(degree > lastDegree, "Degrees must be increasing.")
101     Записывает в lastDegree значение degree
104   Вызывает LogAssert(mYDegrees.size() > 0, "The input array must have elements.")
105   Записывает в lastDegree значение -1
106   Перебор — for (auto degree : mYDegrees)
108     Вызывает LogAssert(degree > lastDegree, "Degrees must be increasing.")
109     Записывает в lastDegree значение degree
113 Записывает в mXDomain[0] значение std::numeric_limits<Real>::max()
114 Записывает в mXDomain[1] значение -mXDomain[0]
115 Записывает в mYDomain[0] значение std::numeric_limits<Real>::max()
116 Записывает в mYDomain[1] значение -mYDomain[0]
117 Записывает в mWDomain[0] значение std::numeric_limits<Real>::max()
118 Записывает в mWDomain[1] значение -mWDomain[0]
119 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
121 Записывает в mScale[0] значение (Real)0
122 Записывает в mScale[1] значение (Real)0
123 Записывает в mScale[2] значение (Real)0
124 Записывает в mInvTwoWScale значение (Real)0
129 Вызывает mXPowers.resize(2 * mXDegrees.back() + 1)
130 Записывает в mXPowers[0] значение (Real)1
131 Вызывает mYPowers.resize(2 * mYDegrees.back() + 1)
132 Записывает в mYPowers[0] значение (Real)1
```

<a id="sym-641027"></a>

## gte::ApprPolynomialSpecial3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 136 · function

```
int gte::ApprPolynomialSpecial3::GetMinimumRequired() const
```

AST · строки 136–139

```
138 Возвращает static_cast<int>(mParameters.size())
```

<a id="sym-641028"></a>

## gte::ApprPolynomialSpecial3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 142 · function

```
bool gte::ApprPolynomialSpecial3::Fit(std::vector<std::array<Real,3>> const & observations,std::vector<int> const & indices)
```

AST · строки 142–158

```
146 Если (indices.size() > 0)
149   Объявляет — std::vector<std::array<Real, 3>> transformed;
150   Вызывает Transform(observations, indices, transformed)
153   Возвращает DoLeastSquares(transformed)
156 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
157 Возвращает false
```

<a id="sym-641029"></a>

## gte::ApprPolynomialSpecial3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 161 · function

```
Real gte::ApprPolynomialSpecial3::Error(std::array<Real,3> const & observation) const
```

AST · строки 161–167

```
164 Объявляет — Real w = Evaluate(observation[0], observation[1]);
165 Объявляет — Real error = std::abs(w - observation[2]);
166 Возвращает error
```

<a id="sym-641030"></a>

## gte::ApprPolynomialSpecial3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 170 · function

```
std::vector<Real> const & gte::ApprPolynomialSpecial3::GetParameters() const
```

Границы Ctags · строки 170–173

```
172 Возвращает mParameters
```

<a id="sym-641031"></a>

## gte::ApprPolynomialSpecial3::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 176 · function

```
std::array<Real,2> const & gte::ApprPolynomialSpecial3::GetXDomain() const
```

Границы Ctags · строки 176–179

```
178 Возвращает mXDomain
```

<a id="sym-641032"></a>

## gte::ApprPolynomialSpecial3::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 182 · function

```
std::array<Real,2> const & gte::ApprPolynomialSpecial3::GetYDomain() const
```

Границы Ctags · строки 182–185

```
184 Возвращает mYDomain
```

<a id="sym-641033"></a>

## gte::ApprPolynomialSpecial3::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 188 · function

```
Real gte::ApprPolynomialSpecial3::Evaluate(Real x,Real y) const
```

AST · строки 188–219

```
191 Записывает в x значение (Real)-1 + ((Real)2) * mScale[0] * (x - mXDomain[0])
192 Записывает в y значение (Real)-1 + ((Real)2) * mScale[1] * (y - mYDomain[0])
195 Объявляет — int jmax = mXDegrees.back();
196 Цикл — for (int j = 1; j <= jmax; ++j)
198   Записывает в mXPowers[j] значение mXPowers[j - 1] * x
201 Записывает в jmax значение mYDegrees.back()
202 Цикл — for (int j = 1; j <= jmax; ++j)
204   Записывает в mYPowers[j] значение mYPowers[j - 1] * y
207 Объявляет — Real w = (Real)0;
208 Объявляет — int isup = static_cast<int>(mXDegrees.size());
209 Цикл — for (int i = 0; i < isup; ++i)
211   Объявляет — Real xp = mXPowers[mXDegrees[i]];
212   Объявляет — Real yp = mYPowers[mYDegrees[i]];
213   Обновляет w операцией += с mParameters[i] * xp * yp
217 Записывает в w значение (w + (Real)1) * mInvTwoWScale + mWDomain[0]
218 Возвращает w
```

<a id="sym-641034"></a>

## gte::ApprPolynomialSpecial3::Transform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 222 · function

```
void gte::ApprPolynomialSpecial3::Transform(std::vector<std::array<Real,3>> const & observations,std::vector<int> const & indices,std::vector<std::array<Real,3>> & transformed)
```

AST · строки 222–271

```
227 Объявляет — int numSamples = static_cast<int>(indices.size());
228 Вызывает transformed.resize(numSamples)
230 Объявляет — std::array<Real, 3> omin = observations[indices[0]];
231 Объявляет — std::array<Real, 3> omax = omin;
232 Объявляет — std::array<Real, 3> obs;
233 Объявляет — int s, i;
234 Цикл — for (s = 1; s < numSamples; ++s)
236   Записывает в obs значение observations[indices[s]]
237   Цикл — for (i = 0; i < 3; ++i)
239     Если (obs[i] < omin[i])
241       Записывает в omin[i] значение obs[i]
243     Иначе
243       Если (obs[i] > omax[i])
245         Записывает в omax[i] значение obs[i]
250 Записывает в mXDomain[0] значение omin[0]
251 Записывает в mXDomain[1] значение omax[0]
252 Записывает в mYDomain[0] значение omin[1]
253 Записывает в mYDomain[1] значение omax[1]
254 Записывает в mWDomain[0] значение omin[2]
255 Записывает в mWDomain[1] значение omax[2]
256 Цикл — for (i = 0; i < 3; ++i)
258   Записывает в mScale[i] значение ((Real)1) / (omax[i] - omin[i])
261 Цикл — for (s = 0; s < numSamples; ++s)
263   Записывает в obs значение observations[indices[s]]
264   Цикл — for (i = 0; i < 3; ++i)
266     Записывает в transformed[s][i] значение (Real)-1 + ((Real)2) * mScale[i] * (obs[i] - omin[i])
270 Записывает в mInvTwoWScale значение ((Real)0.5) / mScale[2]
```

<a id="sym-641035"></a>

## gte::ApprPolynomialSpecial3::DoLeastSquares

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial3.h, строка 274 · function

```
bool gte::ApprPolynomialSpecial3::DoLeastSquares(std::vector<std::array<Real,3>> & transformed)
```

AST · строки 274–349

```
279 Объявляет — int size = static_cast<int>(mXDegrees.size());
280 Объявляет — GMatrix<Real> A(size, size);
281 Вызывает A.MakeZero()
282 Объявляет — GVector<Real> B(size);
283 Вызывает B.MakeZero()
285 Объявляет — int numSamples = static_cast<int>(transformed.size());
286 Объявляет — int twoMaxXDegree = 2 * mXDegrees.back();
287 Объявляет — int twoMaxYDegree = 2 * mYDegrees.back();
288 Объявляет — int row, col;
289 Цикл — for (int i = 0; i < numSamples; ++i)
292   Объявляет — Real x = transformed[i][0];
293   Объявляет — Real y = transformed[i][1];
294   Объявляет — Real w = transformed[i][2];
295   Цикл — for (int j = 1; j <= 2 * twoMaxXDegree; ++j)
297     Записывает в mXPowers[j] значение mXPowers[j - 1] * x
299   Цикл — for (int j = 1; j <= 2 * twoMaxYDegree; ++j)
301     Записывает в mYPowers[j] значение mYPowers[j - 1] * y
304   Цикл — for (row = 0; row < size; ++row)
307     Объявляет — Real xp, yp;
308     Цикл — for (col = row; col < size; ++col)
310       Записывает в xp значение mXPowers[mXDegrees[row] + mXDegrees[col]]
311       Записывает в yp значение mYPowers[mYDegrees[row] + mYDegrees[col]]
312       Обновляет A(row, col) операцией += с xp * yp
316     Записывает в xp значение mXPowers[mXDegrees[row]]
317     Записывает в yp значение mYPowers[mYDegrees[row]]
318     Обновляет B[row] операцией += с xp * yp * w
324 Цикл — for (row = 0; row < size; ++row)
326   Цикл — for (col = 0; col < row; ++col)
328     Записывает в A(row, col) значение A(col, row)
333 Объявляет — Real invNumSamples = ((Real)1) / (Real)numSamples;
334 Обновляет A операцией *= с invNumSamples
335 Обновляет B операцией *= с invNumSamples
338 Объявляет — GVector<Real> coefficients = Inverse(A) * B;
339 Объявляет — bool hasNonzero = false;
340 Цикл — for (int i = 0; i < size; ++i)
342   Записывает в mParameters[i] значение coefficients[i]
343   Если (coefficients[i] != (Real)0)
345     Записывает в hasNonzero значение true
348 Возвращает hasNonzero
```

<a id="sym-641036"></a>

## gte::ApprPolynomialSpecial4::ApprPolynomialSpecial4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 32 · prototype

```
gte::ApprPolynomialSpecial4::ApprPolynomialSpecial4(std::vector<int> const & xDegrees,std::vector<int> const & yDegrees,std::vector<int> const & zDegrees)
```

[Разбор связанной реализации](symbols-0642.md#sym-641047)

Комментарий исходника

```
Initialize the model parameters to zero.  The degrees must be
nonnegative and strictly increasing.
```

<a id="sym-641037"></a>

## gte::ApprPolynomialSpecial4::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 36 · prototype

```
int gte::ApprPolynomialSpecial4::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641048)

Комментарий исходника

```
The minimum number of observations required to fit the model.
```

<a id="sym-641038"></a>

## gte::ApprPolynomialSpecial4::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 40 · prototype

```
bool gte::ApprPolynomialSpecial4::Fit(std::vector<std::array<Real,4>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0642.md#sym-641049)

Комментарий исходника

```
Estimate the model parameters for all observations specified by the
indices.  This function is called by the base-class Fit(...) functions.
```

<a id="sym-641039"></a>

## gte::ApprPolynomialSpecial4::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 46 · prototype

```
Real gte::ApprPolynomialSpecial4::Error(std::array<Real,4> const & observation) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641050)

Комментарий исходника

```
Compute the model error for the specified observation for the current
model parameters.  The returned value for observation (x0,w0) is
|w(x0) - w0|, where w(x) is the fitted polynomial.
```

<a id="sym-641040"></a>

## gte::ApprPolynomialSpecial4::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 49 · prototype

```
std::vector<Real> const & gte::ApprPolynomialSpecial4::GetParameters() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641051)

Комментарий исходника

```
Get the parameters of the model.
```

<a id="sym-641041"></a>

## gte::ApprPolynomialSpecial4::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 53 · prototype

```
std::array<Real,2> const & gte::ApprPolynomialSpecial4::GetXDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641052)

Комментарий исходника

```
Evaluate the polynomial.  The domain interval is provided so you can
interpolate ((x,y,z) in domain) or extrapolate ((x,y,z) not in domain).
```

<a id="sym-641042"></a>

## gte::ApprPolynomialSpecial4::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 54 · prototype

```
std::array<Real,2> const & gte::ApprPolynomialSpecial4::GetYDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641053)

<a id="sym-641043"></a>

## gte::ApprPolynomialSpecial4::GetZDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 55 · prototype

```
std::array<Real,2> const & gte::ApprPolynomialSpecial4::GetZDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641054)

<a id="sym-641044"></a>

## gte::ApprPolynomialSpecial4::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 56 · prototype

```
Real gte::ApprPolynomialSpecial4::Evaluate(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641055)

<a id="sym-641045"></a>

## gte::ApprPolynomialSpecial4::Transform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 60 · prototype

```
void gte::ApprPolynomialSpecial4::Transform(std::vector<std::array<Real,4>> const & observations,std::vector<int> const & indices,std::vector<std::array<Real,4>> & transformed)
```

[Разбор связанной реализации](symbols-0642.md#sym-641056)

Комментарий исходника

```
Transform the (x,y,z,w) values to (x',y',z',w') in [-1,1]^4.
```

<a id="sym-641046"></a>

## gte::ApprPolynomialSpecial4::DoLeastSquares

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 65 · prototype

```
bool gte::ApprPolynomialSpecial4::DoLeastSquares(std::vector<std::array<Real,4>> & transformed)
```

[Разбор связанной реализации](symbols-0642.md#sym-641057)

Комментарий исходника

```
The least-squares fitting algorithm for the transformed data.
```

<a id="sym-641047"></a>

## gte::ApprPolynomialSpecial4::ApprPolynomialSpecial4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 86 · function

```
gte::ApprPolynomialSpecial4::ApprPolynomialSpecial4(std::vector<int> const & xDegrees,std::vector<int> const & yDegrees,std::vector<int> const & zDegrees)
```

AST · строки 86–150

```
89 Инициализирует — : mXDegrees(xDegrees), mYDegrees(yDegrees), mZDegrees(zDegrees), mParameters(mXDegrees.size() * mYDegrees.size() * mZDegrees.size())
95 Ветка препроцессора — #if !defined(GTE_NO_LOGGER)
96   Вызывает LogAssert(mXDegrees.size() == mYDegrees.size() && mXDegrees.size() == mZDegrees.size(), "The input arrays must have the same size.")
100   Вызывает LogAssert(mXDegrees.size() > 0, "The input array must have elements.")
101   Объявляет — int lastDegree = -1;
102   Перебор — for (auto degree : mXDegrees)
104     Вызывает LogAssert(degree > lastDegree, "Degrees must be increasing.")
105     Записывает в lastDegree значение degree
108   Вызывает LogAssert(mYDegrees.size() > 0, "The input array must have elements.")
109   Записывает в lastDegree значение -1
110   Перебор — for (auto degree : mYDegrees)
112     Вызывает LogAssert(degree > lastDegree, "Degrees must be increasing.")
113     Записывает в lastDegree значение degree
116   Вызывает LogAssert(mZDegrees.size() > 0, "The input array must have elements.")
117   Записывает в lastDegree значение -1
118   Перебор — for (auto degree : mZDegrees)
120     Вызывает LogAssert(degree > lastDegree, "Degrees must be increasing.")
121     Записывает в lastDegree значение degree
125 Записывает в mXDomain[0] значение std::numeric_limits<Real>::max()
126 Записывает в mXDomain[1] значение -mXDomain[0]
127 Записывает в mYDomain[0] значение std::numeric_limits<Real>::max()
128 Записывает в mYDomain[1] значение -mYDomain[0]
129 Записывает в mZDomain[0] значение std::numeric_limits<Real>::max()
130 Записывает в mZDomain[1] значение -mZDomain[0]
131 Записывает в mWDomain[0] значение std::numeric_limits<Real>::max()
132 Записывает в mWDomain[1] значение -mWDomain[0]
133 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
135 Записывает в mScale[0] значение (Real)0
136 Записывает в mScale[1] значение (Real)0
137 Записывает в mScale[2] значение (Real)0
138 Записывает в mScale[3] значение (Real)0
139 Записывает в mInvTwoWScale значение (Real)0
144 Вызывает mXPowers.resize(2 * mXDegrees.back() + 1)
145 Записывает в mXPowers[0] значение (Real)1
146 Вызывает mYPowers.resize(2 * mYDegrees.back() + 1)
147 Записывает в mYPowers[0] значение (Real)1
148 Вызывает mZPowers.resize(2 * mZDegrees.back() + 1)
149 Записывает в mZPowers[0] значение (Real)1
```

<a id="sym-641048"></a>

## gte::ApprPolynomialSpecial4::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 153 · function

```
int gte::ApprPolynomialSpecial4::GetMinimumRequired() const
```

AST · строки 153–156

```
155 Возвращает static_cast<int>(mParameters.size())
```

<a id="sym-641049"></a>

## gte::ApprPolynomialSpecial4::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 159 · function

```
bool gte::ApprPolynomialSpecial4::Fit(std::vector<std::array<Real,4>> const & observations,std::vector<int> const & indices)
```

AST · строки 159–175

```
163 Если (indices.size() > 0)
166   Объявляет — std::vector<std::array<Real, 4>> transformed;
167   Вызывает Transform(observations, indices, transformed)
170   Возвращает DoLeastSquares(transformed)
173 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
174 Возвращает false
```

<a id="sym-641050"></a>

## gte::ApprPolynomialSpecial4::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 178 · function

```
Real gte::ApprPolynomialSpecial4::Error(std::array<Real,4> const & observation) const
```

AST · строки 178–184

```
181 Объявляет — Real w = Evaluate(observation[0], observation[1], observation[2]);
182 Объявляет — Real error = std::abs(w - observation[3]);
183 Возвращает error
```

<a id="sym-641051"></a>

## gte::ApprPolynomialSpecial4::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 187 · function

```
std::vector<Real> const & gte::ApprPolynomialSpecial4::GetParameters() const
```

Границы Ctags · строки 187–190

```
189 Возвращает mParameters
```

<a id="sym-641052"></a>

## gte::ApprPolynomialSpecial4::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 193 · function

```
std::array<Real,2> const & gte::ApprPolynomialSpecial4::GetXDomain() const
```

Границы Ctags · строки 193–196

```
195 Возвращает mXDomain
```

<a id="sym-641053"></a>

## gte::ApprPolynomialSpecial4::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 199 · function

```
std::array<Real,2> const & gte::ApprPolynomialSpecial4::GetYDomain() const
```

Границы Ctags · строки 199–202

```
201 Возвращает mYDomain
```

<a id="sym-641054"></a>

## gte::ApprPolynomialSpecial4::GetZDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 205 · function

```
std::array<Real,2> const & gte::ApprPolynomialSpecial4::GetZDomain() const
```

Границы Ctags · строки 205–208

```
207 Возвращает mZDomain
```

<a id="sym-641055"></a>

## gte::ApprPolynomialSpecial4::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 211 · function

```
Real gte::ApprPolynomialSpecial4::Evaluate(Real x,Real y,Real z) const
```

AST · строки 211–250

```
214 Записывает в x значение (Real)-1 + ((Real)2) * mScale[0] * (x - mXDomain[0])
215 Записывает в y значение (Real)-1 + ((Real)2) * mScale[1] * (y - mYDomain[0])
216 Записывает в z значение (Real)-1 + ((Real)2) * mScale[2] * (z - mZDomain[0])
219 Объявляет — int jmax = mXDegrees.back();
219 Операция — ;
220 Цикл — for (int j = 1; j <= jmax; ++j)
222   Записывает в mXPowers[j] значение mXPowers[j - 1] * x
225 Записывает в jmax значение mYDegrees.back()
225 Операция — ;
226 Цикл — for (int j = 1; j <= jmax; ++j)
228   Записывает в mYPowers[j] значение mYPowers[j - 1] * y
231 Записывает в jmax значение mZDegrees.back()
231 Операция — ;
232 Цикл — for (int j = 1; j <= jmax; ++j)
234   Записывает в mZPowers[j] значение mZPowers[j - 1] * z
237 Объявляет — Real w = (Real)0;
238 Объявляет — int isup = static_cast<int>(mXDegrees.size());
239 Цикл — for (int i = 0; i < isup; ++i)
241   Объявляет — Real xp = mXPowers[mXDegrees[i]];
242   Объявляет — Real yp = mYPowers[mYDegrees[i]];
243   Объявляет — Real zp = mYPowers[mZDegrees[i]];
244   Обновляет w операцией += с mParameters[i] * xp * yp * zp
248 Записывает в w значение (w + (Real)1) * mInvTwoWScale + mWDomain[0]
249 Возвращает w
```

<a id="sym-641056"></a>

## gte::ApprPolynomialSpecial4::Transform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 253 · function

```
void gte::ApprPolynomialSpecial4::Transform(std::vector<std::array<Real,4>> const & observations,std::vector<int> const & indices,std::vector<std::array<Real,4>> & transformed)
```

AST · строки 253–304

```
258 Объявляет — int numSamples = static_cast<int>(indices.size());
259 Вызывает transformed.resize(numSamples)
261 Объявляет — std::array<Real, 4> omin = observations[indices[0]];
262 Объявляет — std::array<Real, 4> omax = omin;
263 Объявляет — std::array<Real, 4> obs;
264 Объявляет — int s, i;
265 Цикл — for (s = 1; s < numSamples; ++s)
267   Записывает в obs значение observations[indices[s]]
268   Цикл — for (i = 0; i < 4; ++i)
270     Если (obs[i] < omin[i])
272       Записывает в omin[i] значение obs[i]
274     Иначе
274       Если (obs[i] > omax[i])
276         Записывает в omax[i] значение obs[i]
281 Записывает в mXDomain[0] значение omin[0]
282 Записывает в mXDomain[1] значение omax[0]
283 Записывает в mYDomain[0] значение omin[1]
284 Записывает в mYDomain[1] значение omax[1]
285 Записывает в mZDomain[0] значение omin[2]
286 Записывает в mZDomain[1] значение omax[2]
287 Записывает в mWDomain[0] значение omin[3]
288 Записывает в mWDomain[1] значение omax[3]
289 Цикл — for (i = 0; i < 4; ++i)
291   Записывает в mScale[i] значение ((Real)1) / (omax[i] - omin[i])
294 Цикл — for (s = 0; s < numSamples; ++s)
296   Записывает в obs значение observations[indices[s]]
297   Цикл — for (i = 0; i < 4; ++i)
299     Записывает в transformed[s][i] значение (Real)-1 + ((Real)2) * mScale[i] * (obs[i] - omin[i])
303 Записывает в mInvTwoWScale значение ((Real)0.5) / mScale[3]
```

<a id="sym-641057"></a>

## gte::ApprPolynomialSpecial4::DoLeastSquares

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial4.h, строка 307 · function

```
bool gte::ApprPolynomialSpecial4::DoLeastSquares(std::vector<std::array<Real,4>> & transformed)
```

AST · строки 307–390

```
312 Объявляет — int size = static_cast<int>(mXDegrees.size());
313 Объявляет — GMatrix<Real> A(size, size);
314 Вызывает A.MakeZero()
315 Объявляет — GVector<Real> B(size);
316 Вызывает B.MakeZero()
318 Объявляет — int numSamples = static_cast<int>(transformed.size());
319 Объявляет — int twoMaxXDegree = 2 * mXDegrees.back();
320 Объявляет — int twoMaxYDegree = 2 * mYDegrees.back();
321 Объявляет — int twoMaxZDegree = 2 * mZDegrees.back();
322 Объявляет — int row, col;
323 Цикл — for (int i = 0; i < numSamples; ++i)
326   Объявляет — Real x = transformed[i][0];
327   Объявляет — Real y = transformed[i][1];
328   Объявляет — Real z = transformed[i][2];
329   Объявляет — Real w = transformed[i][3];
330   Цикл — for (int j = 1; j <= twoMaxXDegree; ++j)
332     Записывает в mXPowers[j] значение mXPowers[j - 1] * x
334   Цикл — for (int j = 1; j <= twoMaxYDegree; ++j)
336     Записывает в mYPowers[j] значение mYPowers[j - 1] * y
338   Цикл — for (int j = 1; j <= twoMaxZDegree; ++j)
340     Записывает в mZPowers[j] значение mZPowers[j - 1] * z
343   Цикл — for (row = 0; row < size; ++row)
346     Объявляет — Real xp, yp, zp;
347     Цикл — for (col = row; col < size; ++col)
349       Записывает в xp значение mXPowers[mXDegrees[row] + mXDegrees[col]]
350       Записывает в yp значение mYPowers[mYDegrees[row] + mYDegrees[col]]
351       Записывает в zp значение mZPowers[mZDegrees[row] + mZDegrees[col]]
352       Обновляет A(row, col) операцией += с xp * yp * zp
356     Записывает в xp значение mXPowers[mXDegrees[row]]
357     Записывает в yp значение mYPowers[mYDegrees[row]]
358     Записывает в zp значение mZPowers[mZDegrees[row]]
359     Обновляет B[row] операцией += с xp * yp * zp * w
365 Цикл — for (row = 0; row < size; ++row)
367   Цикл — for (col = 0; col < row; ++col)
369     Записывает в A(row, col) значение A(col, row)
374 Объявляет — Real invNumSamples = ((Real)1) / (Real)numSamples;
375 Обновляет A операцией *= с invNumSamples
376 Обновляет B операцией *= с invNumSamples
379 Объявляет — GVector<Real> coefficients = Inverse(A) * B;
380 Объявляет — bool hasNonzero = false;
381 Цикл — for (int i = 0; i < size; ++i)
383   Записывает в mParameters[i] значение coefficients[i]
384   Если (coefficients[i] != (Real)0)
386     Записывает в hasNonzero значение true
389 Возвращает hasNonzero
```

<a id="sym-641058"></a>

## gte::ApprQuadratic2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic2.h, строка 55 · prototype

```
Real gte::ApprQuadratic2::operator ()(int numPoints,Vector2<Real> const * points,Real coefficients[6])
```

[Разбор связанной реализации](symbols-0642.md#sym-641060)

<a id="sym-641059"></a>

## gte::ApprQuadraticCircle2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic2.h, строка 70 · prototype

```
Real gte::ApprQuadraticCircle2::operator ()(int numPoints,Vector2<Real> const * points,Circle2<Real> & circle)
```

[Разбор связанной реализации](symbols-0642.md#sym-641061)

<a id="sym-641060"></a>

## gte::ApprQuadratic2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic2.h, строка 76 · function

```
Real gte::ApprQuadratic2::operator ()(int numPoints,Vector2<Real> const * points,Real coefficients[6])
```

AST · строки 76–146

```
79 Объявляет — Matrix<6, 6, Real> A;
80 Цикл — for (int i = 0; i < numPoints; ++i)
82   Объявляет — Real x = points[i][0];
83   Объявляет — Real y = points[i][1];
84   Объявляет — Real x2 = x*x;
85   Объявляет — Real y2 = y*y;
86   Объявляет — Real xy = x*y;
87   Объявляет — Real x3 = x*x2;
88   Объявляет — Real xy2 = x*y2;
89   Объявляет — Real x2y = x*xy;
90   Объявляет — Real y3 = y*y2;
91   Объявляет — Real x4 = x*x3;
92   Объявляет — Real x2y2 = x*xy2;
93   Объявляет — Real x3y = x*x2y;
94   Объявляет — Real y4 = y*y3;
95   Объявляет — Real xy3 = x*y3;
97   Обновляет A(0, 1) операцией += с x
98   Обновляет A(0, 2) операцией += с y
99   Обновляет A(0, 3) операцией += с x2
100   Обновляет A(0, 4) операцией += с y2
101   Обновляет A(0, 5) операцией += с xy
102   Обновляет A(1, 3) операцией += с x3
103   Обновляет A(1, 4) операцией += с xy2
104   Обновляет A(1, 5) операцией += с x2y
105   Обновляет A(2, 4) операцией += с y3
106   Обновляет A(3, 3) операцией += с x4
107   Обновляет A(3, 4) операцией += с x2y2
108   Обновляет A(3, 5) операцией += с x3y
109   Обновляет A(4, 4) операцией += с y4
110   Обновляет A(4, 5) операцией += с xy3
113 Записывает в A(0, 0) значение static_cast<Real>(numPoints)
114 Записывает в A(1, 1) значение A(0, 3)
115 Записывает в A(1, 2) значение A(0, 5)
116 Записывает в A(2, 2) значение A(0, 4)
117 Записывает в A(2, 3) значение A(1, 5)
118 Записывает в A(2, 5) значение A(1, 4)
119 Записывает в A(5, 5) значение A(3, 4)
121 Цикл — for (int row = 0; row < 6; ++row)
123   Цикл — for (int col = 0; col < row; ++col)
125     Записывает в A(row, col) значение A(col, row)
129 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
130 Цикл — for (int row = 0; row < 6; ++row)
132   Цикл — for (int col = 0; col < 6; ++col)
134     Обновляет A(row, col) операцией *= с invNumPoints
138 Объявляет — SymmetricEigensolver<Real> es(6, 1024);
139 Вызывает es.Solve(&A[0], +1)
140 Вызывает es.GetEigenvector(0, &coefficients[0])
145 Возвращает std::abs(es.GetEigenvalue(0))
```

<a id="sym-641061"></a>

## gte::ApprQuadraticCircle2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic2.h, строка 149 · function

```
Real gte::ApprQuadraticCircle2::operator ()(int numPoints,Vector2<Real> const * points,Circle2<Real> & circle)
```

AST · строки 149–215

```
152 Объявляет — Matrix<4, 4, Real> A;
153 Цикл — for (int i = 0; i < numPoints; ++i)
155   Объявляет — Real x = points[i][0];
156   Объявляет — Real y = points[i][1];
157   Объявляет — Real x2 = x*x;
158   Объявляет — Real y2 = y*y;
159   Объявляет — Real xy = x*y;
160   Объявляет — Real r2 = x2 + y2;
161   Объявляет — Real xr2 = x*r2;
162   Объявляет — Real yr2 = y*r2;
163   Объявляет — Real r4 = r2*r2;
165   Обновляет A(0, 1) операцией += с x
166   Обновляет A(0, 2) операцией += с y
167   Обновляет A(0, 3) операцией += с r2
168   Обновляет A(1, 1) операцией += с x2
169   Обновляет A(1, 2) операцией += с xy
170   Обновляет A(1, 3) операцией += с xr2
171   Обновляет A(2, 2) операцией += с y2
172   Обновляет A(2, 3) операцией += с yr2
173   Обновляет A(3, 3) операцией += с r4
176 Записывает в A(0, 0) значение static_cast<Real>(numPoints)
178 Цикл — for (int row = 0; row < 4; ++row)
180   Цикл — for (int col = 0; col < row; ++col)
182     Записывает в A(row, col) значение A(col, row)
186 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
187 Цикл — for (int row = 0; row < 4; ++row)
189   Цикл — for (int col = 0; col < 4; ++col)
191     Обновляет A(row, col) операцией *= с invNumPoints
195 Объявляет — SymmetricEigensolver<Real> es(4, 1024);
196 Вызывает es.Solve(&A[0], +1)
197 Объявляет — Vector<4, Real> evector;
198 Вызывает es.GetEigenvector(0, &evector[0])
200 Объявляет — Real inv = ((Real)1) / evector[3];
201 Объявляет — Real coefficients[3];
202 Цикл — for (int row = 0; row < 3; ++row)
204   Записывает в coefficients[row] значение inv * evector[row]
207 Записывает в circle.center[0] значение ((Real)-0.5) * coefficients[1]
208 Записывает в circle.center[1] значение ((Real)-0.5) * coefficients[2]
209 Записывает в circle.radius значение std::sqrt(std::abs(Dot(circle.center, circle.center) - coefficients[0]))
214 Возвращает std::abs(es.GetEigenvalue(0))
```

<a id="sym-641062"></a>

## gte::ApprQuadratic3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic3.h, строка 56 · prototype

```
Real gte::ApprQuadratic3::operator ()(int numPoints,Vector3<Real> const * points,Real coefficidents[10])
```

Реализация для этой записи пока не установлена.

<a id="sym-641063"></a>

## gte::ApprQuadraticSphere3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic3.h, строка 71 · prototype

```
Real gte::ApprQuadraticSphere3::operator ()(int numPoints,Vector3<Real> const * points,Sphere3<Real> & sphere)
```

[Разбор связанной реализации](symbols-0642.md#sym-641065)

<a id="sym-641064"></a>

## gte::ApprQuadratic3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic3.h, строка 77 · function

```
Real gte::ApprQuadratic3::operator ()(int numPoints,Vector3<Real> const * points,Real coefficients[10])
```

AST · строки 77–202

```
80 Объявляет — Matrix<10, 10, Real> A;
81 Цикл — for (int i = 0; i < numPoints; ++i)
83   Объявляет — Real x = points[i][0];
84   Объявляет — Real y = points[i][1];
85   Объявляет — Real z = points[i][2];
86   Объявляет — Real x2 = x*x;
87   Объявляет — Real y2 = y*y;
88   Объявляет — Real z2 = z*z;
89   Объявляет — Real xy = x*y;
90   Объявляет — Real xz = x*z;
91   Объявляет — Real yz = y*z;
92   Объявляет — Real x3 = x*x2;
93   Объявляет — Real xy2 = x*y2;
94   Объявляет — Real xz2 = x*z2;
95   Объявляет — Real x2y = x*xy;
96   Объявляет — Real x2z = x*xz;
97   Объявляет — Real xyz = x*y*z;
98   Объявляет — Real y3 = y*y2;
99   Объявляет — Real yz2 = y*z2;
100   Объявляет — Real y2z = y*yz;
101   Объявляет — Real z3 = z*z2;
102   Объявляет — Real x4 = x*x3;
103   Объявляет — Real x2y2 = x*xy2;
104   Объявляет — Real x2z2 = x*xz2;
105   Объявляет — Real x3y = x*x2y;
106   Объявляет — Real x3z = x*x2z;
107   Объявляет — Real x2yz = x*xyz;
108   Объявляет — Real y4 = y*y3;
109   Объявляет — Real y2z2 = y*yz2;
110   Объявляет — Real xy3 = x*y3;
111   Объявляет — Real xy2z = x*y2z;
112   Объявляет — Real y3z = y*y2z;
113   Объявляет — Real z4 = z*z3;
114   Объявляет — Real xyz2 = x*yz2;
115   Объявляет — Real xz3 = x*z3;
116   Объявляет — Real yz3 = y*z3;
118   Обновляет A(0, 1) операцией += с x
119   Обновляет A(0, 2) операцией += с y
120   Обновляет A(0, 3) операцией += с z
121   Обновляет A(0, 4) операцией += с x2
122   Обновляет A(0, 5) операцией += с y2
123   Обновляет A(0, 6) операцией += с z2
124   Обновляет A(0, 7) операцией += с xy
125   Обновляет A(0, 8) операцией += с xz
126   Обновляет A(0, 9) операцией += с yz
127   Обновляет A(1, 4) операцией += с x3
128   Обновляет A(1, 5) операцией += с xy2
129   Обновляет A(1, 6) операцией += с xz2
130   Обновляет A(1, 7) операцией += с x2y
131   Обновляет A(1, 8) операцией += с x2z
132   Обновляет A(1, 9) операцией += с xyz
133   Обновляет A(2, 5) операцией += с y3
134   Обновляет A(2, 6) операцией += с yz2
135   Обновляет A(2, 9) операцией += с y2z
136   Обновляет A(3, 6) операцией += с z3
137   Обновляет A(4, 4) операцией += с x4
138   Обновляет A(4, 5) операцией += с x2y2
139   Обновляет A(4, 6) операцией += с x2z2
140   Обновляет A(4, 7) операцией += с x3y
141   Обновляет A(4, 8) операцией += с x3z
142   Обновляет A(4, 9) операцией += с x2yz
143   Обновляет A(5, 5) операцией += с y4
144   Обновляет A(5, 6) операцией += с y2z2
145   Обновляет A(5, 7) операцией += с xy3
146   Обновляет A(5, 8) операцией += с xy2z
147   Обновляет A(5, 9) операцией += с y3z
148   Обновляет A(6, 6) операцией += с z4
149   Обновляет A(6, 7) операцией += с xyz2
150   Обновляет A(6, 8) операцией += с xz3
151   Обновляет A(6, 9) операцией += с yz3
152   Обновляет A(9, 9) операцией += с y2z2
155 Записывает в A(0, 0) значение static_cast<Real>(numPoints)
156 Записывает в A(1, 1) значение A(0, 4)
157 Записывает в A(1, 2) значение A(0, 7)
158 Записывает в A(1, 3) значение A(0, 8)
159 Записывает в A(2, 2) значение A(0, 5)
160 Записывает в A(2, 3) значение A(0, 9)
161 Записывает в A(2, 4) значение A(1, 7)
162 Записывает в A(2, 7) значение A(1, 5)
163 Записывает в A(2, 8) значение A(1, 9)
164 Записывает в A(3, 3) значение A(0, 6)
165 Записывает в A(3, 4) значение A(1, 8)
166 Записывает в A(3, 5) значение A(2, 9)
167 Записывает в A(3, 7) значение A(1, 9)
168 Записывает в A(3, 8) значение A(1, 6)
169 Записывает в A(3, 9) значение A(2, 6)
170 Записывает в A(7, 7) значение A(4, 5)
171 Записывает в A(7, 8) значение A(4, 9)
172 Записывает в A(7, 9) значение A(5, 8)
173 Записывает в A(8, 8) значение A(4, 6)
174 Записывает в A(8, 9) значение A(6, 7)
175 Записывает в A(9, 9) значение A(5, 6)
177 Цикл — for (int row = 0; row < 10; ++row)
179   Цикл — for (int col = 0; col < row; ++col)
181     Записывает в A(row, col) значение A(col, row)
185 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
186 Цикл — for (int row = 0; row < 10; ++row)
188   Цикл — for (int col = 0; col < 10; ++col)
190     Обновляет A(row, col) операцией *= с invNumPoints
194 Объявляет — SymmetricEigensolver<Real> es(10, 1024);
195 Вызывает es.Solve(&A[0], +1)
196 Вызывает es.GetEigenvector(0, &coefficients[0])
201 Возвращает std::abs(es.GetEigenvalue(0))
```

<a id="sym-641065"></a>

## gte::ApprQuadraticSphere3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuadratic3.h, строка 205 · function

```
Real gte::ApprQuadraticSphere3::operator ()(int numPoints,Vector3<Real> const * points,Sphere3<Real> & sphere)
```

AST · строки 205–282

```
208 Объявляет — Matrix<5, 5, Real> A;
209 Цикл — for (int i = 0; i < numPoints; ++i)
211   Объявляет — Real x = points[i][0];
212   Объявляет — Real y = points[i][1];
213   Объявляет — Real z = points[i][2];
214   Объявляет — Real x2 = x*x;
215   Объявляет — Real y2 = y*y;
216   Объявляет — Real z2 = z*z;
217   Объявляет — Real xy = x*y;
218   Объявляет — Real xz = x*z;
219   Объявляет — Real yz = y*z;
220   Объявляет — Real r2 = x2 + y2 + z2;
221   Объявляет — Real xr2 = x*r2;
222   Объявляет — Real yr2 = y*r2;
223   Объявляет — Real zr2 = z*r2;
224   Объявляет — Real r4 = r2*r2;
226   Обновляет A(0, 1) операцией += с x
227   Обновляет A(0, 2) операцией += с y
228   Обновляет A(0, 3) операцией += с z
229   Обновляет A(0, 4) операцией += с r2
230   Обновляет A(1, 1) операцией += с x2
231   Обновляет A(1, 2) операцией += с xy
232   Обновляет A(1, 3) операцией += с xz
233   Обновляет A(1, 4) операцией += с xr2
234   Обновляет A(2, 2) операцией += с y2
235   Обновляет A(2, 3) операцией += с yz
236   Обновляет A(2, 4) операцией += с yr2
237   Обновляет A(3, 3) операцией += с z2
238   Обновляет A(3, 4) операцией += с zr2
239   Обновляет A(4, 4) операцией += с r4
242 Записывает в A(0, 0) значение static_cast<Real>(numPoints)
244 Цикл — for (int row = 0; row < 5; ++row)
246   Цикл — for (int col = 0; col < row; ++col)
248     Записывает в A(row, col) значение A(col, row)
252 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
253 Цикл — for (int row = 0; row < 5; ++row)
255   Цикл — for (int col = 0; col < 5; ++col)
257     Обновляет A(row, col) операцией *= с invNumPoints
261 Объявляет — SymmetricEigensolver<Real> es(5, 1024);
262 Вызывает es.Solve(&A[0], +1)
263 Объявляет — Vector<5, Real> evector;
264 Вызывает es.GetEigenvector(0, &evector[0])
266 Объявляет — Real inv = ((Real)1) / evector[4];
267 Объявляет — Real coefficients[4];
268 Цикл — for (int row = 0; row < 4; ++row)
270   Записывает в coefficients[row] значение inv * evector[row]
273 Записывает в sphere.center[0] значение ((Real)-0.5) * coefficients[1]
274 Записывает в sphere.center[1] значение ((Real)-0.5) * coefficients[2]
275 Записывает в sphere.center[2] значение ((Real)-0.5) * coefficients[3]
276 Записывает в sphere.radius значение std::sqrt(std::abs(Dot(sphere.center, sphere.center) - coefficients[0]))
281 Возвращает std::abs(es.GetEigenvalue(0))
```

<a id="sym-641066"></a>

## gte::ApprQuery::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 40 · prototype

```
bool gte::ApprQuery::Fit(std::vector<ObservationType> const & observations)
```

[Разбор связанной реализации](symbols-0642.md#sym-641070)

Комментарий исходника

```
Estimate the model parameters for all observations.
```

<a id="sym-641067"></a>

## gte::ApprQuery::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 43 · prototype

```
bool gte::ApprQuery::Fit(std::vector<ObservationType> const & observations,int const imin,int const imax)
```

[Разбор связанной реализации](symbols-0642.md#sym-641071)

Комментарий исходника

```
Estimate the model parameters for a contiguous subset of observations.
```

<a id="sym-641068"></a>

## gte::ApprQuery::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 49 · prototype

```
bool gte::ApprQuery::Fit(std::vector<ObservationType> const & observations,std::vector<int> const & indices,int const numIndices)
```

[Разбор связанной реализации](symbols-0642.md#sym-641072)

Комментарий исходника

```
Estimate the model parameters for the subset of observations specified
by the indices and the number of indices that is possibly smaller than
indices.size().
```

<a id="sym-641069"></a>

## gte::ApprQuery::RANSAC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 54 · prototype

```
bool gte::ApprQuery::RANSAC(ModelType & candidateModel,std::vector<ObservationType> const & observations,int const numRequiredForGoodFit,Real const maxErrorForGoodFit,int const numIterations,std::vector<int> & bestConsensus,ModelType & bestModel)
```

[Разбор связанной реализации](symbols-0642.md#sym-641073)

Комментарий исходника

```
Apply the RANdom SAmple Consensus algorithm for fitting a model to
observations.
```

<a id="sym-641070"></a>

## gte::ApprQuery::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 64 · function

```
bool gte::ApprQuery::Fit(std::vector<ObservationType> const & observations)
```

AST · строки 64–75

```
67 Объявляет — std::vector<int> indices(observations.size());
68 Объявляет — int i = 0;
69 Перебор — for (auto& index : indices)
71   Записывает в index значение i++
74 Возвращает ((ModelType*)this)->Fit(observations, indices)
```

<a id="sym-641071"></a>

## gte::ApprQuery::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 78 · function

```
bool gte::ApprQuery::Fit(std::vector<ObservationType> const & observations,int const imin,int const imax)
```

AST · строки 78–98

```
82 Если (imin <= imax)
84   Объявляет — int numIndices = imax - imin + 1;
85   Объявляет — std::vector<int> indices(numIndices);
86   Объявляет — int i = imin;
87   Перебор — for (auto& index : indices)
89     Записывает в index значение i++
92   Возвращает ((ModelType*)this)->Fit(observations, indices)
94 Иначе
96   Возвращает false
```

<a id="sym-641072"></a>

## gte::ApprQuery::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 101 · function

```
bool gte::ApprQuery::Fit(std::vector<ObservationType> const & observations,std::vector<int> const & indices,int const numIndices)
```

AST · строки 101–114

```
105 Объявляет — int imax = std::min(numIndices, static_cast<int>(observations.size()));
106 Объявляет — std::vector<int> localindices(imax);
107 Объявляет — int i = 0;
108 Перебор — for (auto& index : localindices)
110   Записывает в index значение indices[i++]
113 Возвращает ((ModelType*)this)->Fit(observations, indices)
```

<a id="sym-641073"></a>

## gte::ApprQuery::RANSAC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprQuery.h, строка 117 · function

```
bool gte::ApprQuery::RANSAC(ModelType & candidateModel,std::vector<ObservationType> const & observations,int const numRequiredForGoodFit,Real const maxErrorForGoodFit,int const numIterations,std::vector<int> & bestConsensus,ModelType & bestModel)
```

AST · строки 117–204

```
124 Объявляет — int const numObservations = static_cast<int>(observations.size());
125 Объявляет — int const minRequired = candidateModel.GetMinimumRequired();
126 Если (numObservations < minRequired)
129   Возвращает false
138 Объявляет — std::vector<int> candidates(numObservations);
139 Объявляет — int j = 0;
140 Перебор — for (auto& c : candidates)
142   Записывает в c значение j++
145 Если (numObservations == minRequired)
150   Записывает в bestConsensus значение candidates
151   Возвращает bestModel.Fit(observations)
154 Объявляет — int bestNumFittedObservations = minRequired;
156 Цикл — for (int i = 0; i < numIterations; ++i)
162   Вызывает std::shuffle(candidates.begin(), candidates.end(), std::default_random_engine())
166   Если (candidateModel.Fit(observations, candidates, minRequired))
170     Объявляет — int numFittedObservations = minRequired;
171     Цикл — for (j = minRequired; j < numObservations; ++j)
173       Если (candidateModel.Error(observations[candidates[j]]) <= maxErrorForGoodFit)
176         Вызывает std::swap(candidates[j], candidates[numFittedObservations])
178         Операция — ++numFittedObservations
182     Если (numFittedObservations >= numRequiredForGoodFit)
186       Вызывает candidateModel.Fit(observations, candidates, numFittedObservations)
188       Если (numFittedObservations > bestNumFittedObservations)
192         Записывает в bestModel значение candidateModel
193         Вызывает bestConsensus.resize(numFittedObservations)
194         Вызывает std::copy(candidates.begin(), candidates.begin() + numFittedObservations, bestConsensus.begin())
197         Записывает в bestNumFittedObservations значение numFittedObservations
203 Возвращает bestNumFittedObservations >= numRequiredForGoodFit
```

<a id="sym-641074"></a>

## gte::ApprSphere3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprSphere3.h, строка 34 · prototype

```
unsigned int gte::ApprSphere3::operator ()(int numPoints,Vector3<Real> const * points,unsigned int maxIterations,bool initialCenterIsAverage,Sphere3<Real> & sphere)
```

[Разбор связанной реализации](symbols-0642.md#sym-641075)

<a id="sym-641075"></a>

## gte::ApprSphere3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprSphere3.h, строка 41 · function

```
unsigned int gte::ApprSphere3::operator ()(int numPoints,Vector3<Real> const * points,unsigned int maxIterations,bool initialCenterIsAverage,Sphere3<Real> & sphere)
```

AST · строки 41–98

```
46 Объявляет — Vector3<Real> average = points[0];
47 Цикл — for (int i = 1; i < numPoints; ++i)
49   Обновляет average операцией += с points[i]
51 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
52 Обновляет average операцией *= с invNumPoints
55 Если (initialCenterIsAverage)
57   Записывает в sphere.center значение average
59 Иначе
61   Вызывает ApprQuadraticSphere3<Real>()(numPoints, points, sphere)
64 Объявляет — unsigned int iteration;
65 Цикл — for (iteration = 0; iteration < maxIterations; ++iteration)
68   Объявляет — Vector3<Real> current = sphere.center;
71   Объявляет — Real lenAverage = (Real)0;
72   Объявляет — Vector3<Real> derLenAverage = Vector3<Real>::Zero();
73   Цикл — for (int i = 0; i < numPoints; ++i)
75     Объявляет — Vector3<Real> diff = points[i] - sphere.center;
76     Объявляет — Real length = Length(diff);
77     Если (length >(Real)0)
79       Обновляет lenAverage операцией += с length
80       Объявляет — Real invLength = ((Real)1) / length;
81       Обновляет derLenAverage операцией -= с invLength * diff
84   Обновляет lenAverage операцией *= с invNumPoints
85   Обновляет derLenAverage операцией *= с invNumPoints
87   Записывает в sphere.center значение average + lenAverage * derLenAverage
88   Записывает в sphere.radius значение lenAverage
90   Объявляет — Vector3<Real> diff = sphere.center - current;
91   Если (diff == Vector3<Real>::Zero())
93     Выходит из ближайшего цикла или switch — break;
97 Возвращает ++iteration
```

<a id="sym-641076"></a>

## gte::ApprTorus3::ApprTorus3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprTorus3.h, строка 67 · function

```
gte::ApprTorus3::ApprTorus3()
```

AST · строки 67–131

```
79 Записывает в mFFunction значение [this](GVector<Real> const& P, GVector<Real>& F) { Real csTheta = std::cos(P[3]); Real snTheta = std::sin(P[3]); Real csPhi = std::cos(P[4]); Real snPhi = std::sin(P[4]); Vector<3, Real> C = { P[0], P[1], P[2] }; Vector<3, Real> N = { csTheta * snPhi, snTheta * snPhi, csPhi }; Real u = P[5]; Real v = P[6]; for (int i = 0; i < mNumPoints; ++i) { Vector<3, Real> D = C - mPoints[i]; Real DdotD = Dot(D, D), NdotD = Dot(N, D); Real sum = DdotD + v; F[i] = sum * sum - (Real)4 * u * (DdotD - NdotD * NdotD); } }
103 Записывает в mJFunction значение [this](GVector<Real> const& P, GMatrix<Real>& J) { Real const r2(2), r4(4), r8(8); Real csTheta = std::cos(P[3]); Real snTheta = std::sin(P[3]); Real csPhi = std::cos(P[4]); Real snPhi = std::sin(P[4]); Vector<3, Real> C = { P[0], P[1], P[2] }; Vector<3, Real> N = { csTheta * snPhi, snTheta * snPhi, csPhi }; Real u = P[5]; Real v = P[6]; for (int row = 0; row < mNumPoints; ++row) { Vector<3, Real> D = C - mPoints[row]; Real DdotD = Dot(D, D), NdotD = Dot(N, D); Real sum = DdotD + v; Vector<3, Real> dNdTheta{ -snTheta * snPhi, csTheta * snPhi, (Real)0 }; Vector<3, Real> dNdPhi{ csTheta * csPhi, snTheta * csPhi, -snPhi }; Vector<3, Real> temp = r4 * sum * D - r8 * u * (D - NdotD * N); J(row, 0) = temp[0]; J(row, 1) = temp[1]; J(row, 2) = temp[2]; J(row, 3) = r8 * u * Dot(dNdTheta, D); J(row, 4) = r8 * u * Dot(dNdPhi, D); J(row, 5) = -r4 * u * (DdotD - NdotD * NdotD); J(row, 6) = r2 * sum; } }
```

<a id="sym-641077"></a>

## gte::ApprTorus3::ApprTorus3::__anonb4142cf20102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprTorus3.h, строка 80 · function

```
gte::ApprTorus3::ApprTorus3::__anonb4142cf20102(GVector<Real> const& P, GVector<Real>& F)
```

Лямбда AST · строки 80–96

```
79 Захват лямбды — [this]
81 Объявляет — Real csTheta = std::cos(P[3]);
82 Объявляет — Real snTheta = std::sin(P[3]);
83 Объявляет — Real csPhi = std::cos(P[4]);
84 Объявляет — Real snPhi = std::sin(P[4]);
85 Объявляет — Vector<3, Real> C = { P[0], P[1], P[2] };
86 Объявляет — Vector<3, Real> N = { csTheta * snPhi, snTheta * snPhi, csPhi };
87 Объявляет — Real u = P[5];
88 Объявляет — Real v = P[6];
89 Цикл — for (int i = 0; i < mNumPoints; ++i)
91   Объявляет — Vector<3, Real> D = C - mPoints[i];
92   Объявляет — Real DdotD = Dot(D, D), NdotD = Dot(N, D);
93   Объявляет — Real sum = DdotD + v;
94   Записывает в F[i] значение sum * sum - (Real)4 * u * (DdotD - NdotD * NdotD)
```

<a id="sym-641078"></a>

## gte::ApprTorus3::ApprTorus3::__anonb4142cf20202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprTorus3.h, строка 104 · function

```
gte::ApprTorus3::ApprTorus3::__anonb4142cf20202(GVector<Real> const& P, GMatrix<Real>& J)
```

Лямбда AST · строки 104–130

```
103 Захват лямбды — [this]
105 Объявляет — Real const r2(2), r4(4), r8(8);
106 Объявляет — Real csTheta = std::cos(P[3]);
107 Объявляет — Real snTheta = std::sin(P[3]);
108 Объявляет — Real csPhi = std::cos(P[4]);
109 Объявляет — Real snPhi = std::sin(P[4]);
110 Объявляет — Vector<3, Real> C = { P[0], P[1], P[2] };
111 Объявляет — Vector<3, Real> N = { csTheta * snPhi, snTheta * snPhi, csPhi };
112 Объявляет — Real u = P[5];
113 Объявляет — Real v = P[6];
114 Цикл — for (int row = 0; row < mNumPoints; ++row)
116   Объявляет — Vector<3, Real> D = C - mPoints[row];
117   Объявляет — Real DdotD = Dot(D, D), NdotD = Dot(N, D);
118   Объявляет — Real sum = DdotD + v;
119   Объявляет — Vector<3, Real> dNdTheta{ -snTheta * snPhi, csTheta * snPhi, (Real)0 };
120   Объявляет — Vector<3, Real> dNdPhi{ csTheta * csPhi, snTheta * csPhi, -snPhi };
121   Объявляет — Vector<3, Real> temp = r4 * sum * D - r8 * u * (D - NdotD * N);
122   Записывает в J(row, 0) значение temp[0]
123   Записывает в J(row, 1) значение temp[1]
124   Записывает в J(row, 2) значение temp[2]
125   Записывает в J(row, 3) значение r8 * u * Dot(dNdTheta, D)
126   Записывает в J(row, 4) значение r8 * u * Dot(dNdPhi, D)
127   Записывает в J(row, 5) значение -r4 * u * (DdotD - NdotD * NdotD)
128   Записывает в J(row, 6) значение r2 * sum
```

<a id="sym-641079"></a>

## gte::ApprTorus3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprTorus3.h, строка 148 · function

```
std::pair<bool,Real> gte::ApprTorus3::operator ()(int numPoints,Vector<3,Real> const * points,Vector<3,Real> & C,Vector<3,Real> & N,Real & r0,Real & r1)
```

AST · строки 148–232

```
151 Объявляет — ApprOrthogonalPlane3<Real> fitter;
152 Если (!fitter.Fit(numPoints, points))
154   Возвращает std::make_pair(false, std::numeric_limits<Real>::max())
156 Записывает в C значение fitter.GetParameters().first
157 Записывает в N значение fitter.GetParameters().second
159 Объявляет — Real const zero(0);
160 Объявляет — Real a0 = zero, a1 = zero, a2 = zero, b0 = zero;
161 Объявляет — Real c0 = zero, c1 = zero, c2 = zero, c3 = (Real)numPoints;
162 Цикл — for (int i = 0; i < numPoints; ++i)
164   Объявляет — Vector<3, Real> delta = points[i] - C;
165   Объявляет — Real dot = Dot(N, delta);
166   Объявляет — Real L = Dot(delta, delta), L2 = L * L, L3 = L * L2;
167   Объявляет — Real S = (Real)4 * (L - dot * dot), S2 = S * S;
168   Обновляет a2 операцией += с S
169   Обновляет a1 операцией += с S * L
170   Обновляет a0 операцией += с S * L2
171   Обновляет b0 операцией += с S2
172   Обновляет c2 операцией += с L
173   Обновляет c1 операцией += с L2
174   Обновляет c0 операцией += с L3
176 Объявляет — Real d1 = a2;
177 Объявляет — Real d0 = a1;
178 Обновляет a1 операцией *= с (Real)2
179 Обновляет c2 операцией *= с (Real)3
180 Обновляет c1 операцией *= с (Real)3
181 Объявляет — Real invB0 = (Real)1 / b0;
182 Объявляет — Real e0 = a0 * invB0;
183 Объявляет — Real e1 = a1 * invB0;
184 Объявляет — Real e2 = a2 * invB0;
186 Объявляет — Rational f0 = c0 - d0 * e0;
187 Объявляет — Rational f1 = c1 - d1 * e0 - d0 * e1;
188 Объявляет — Rational f2 = c2 - d1 * e1 - d0 * e2;
189 Объявляет — Rational f3 = c3 - d1 * e2;
190 Объявляет — std::map<Real, int> rmMap;
191 Вызывает RootsPolynomial<Real>::SolveCubic(f0, f1, f2, f3, rmMap)
193 Объявляет — Real hmin = std::numeric_limits<Real>::max();
194 Объявляет — Real umin = zero, vmin = zero;
195 Перебор — for (auto const& element : rmMap)
197   Объявляет — Real v = element.first;
198   Если (v > zero)
200     Объявляет — Real u = e0 + v * (e1 + v * e2);
201     Если (u > v)
203       Объявляет — Real h = zero;
204       Цикл — for (int i = 0; i < numPoints; ++i)
206         Объявляет — Vector<3, Real> delta = points[i] - C;
207         Объявляет — Real dot = Dot(N, delta);
208         Объявляет — Real L = Dot(delta, delta);
209         Объявляет — Real S = (Real)4 * (L - dot * dot);
210         Объявляет — Real sum = v + L;
211         Объявляет — Real term = sum * sum - S * u;
212         Обновляет h операцией += с term * term
214       Если (h < hmin)
216         Записывает в hmin значение h
217         Записывает в umin значение u
218         Записывает в vmin значение v
224 Если (hmin == std::numeric_limits<Real>::max())
226   Возвращает std::make_pair(false, std::numeric_limits<Real>::max())
229 Записывает в r0 значение std::sqrt(umin)
230 Записывает в r1 значение std::sqrt(umin - vmin)
231 Возвращает std::make_pair(true, hmin)
```

<a id="sym-641080"></a>

## gte::ApprTorus3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprTorus3.h, строка 243 · function

```
GaussNewtonMinimizer<Real>::Result gte::ApprTorus3::operator ()(int numPoints,Vector<3,Real> const * points,size_t maxIterations,Real updateLengthTolerance,Real errorDifferenceTolerance,bool useTorusInputAsInitialGuess,Vector<3,Real> & C,Vector<3,Real> & N,Real & r0,Real & r1)
```

AST с фрагментами · строки 243–309

```
248 Записывает в mNumPoints значение numPoints
249 Записывает в mPoints значение points
250 Объявляет — GaussNewtonMinimizer<Real> minimizer(7, mNumPoints, mFFunction, mJFunction);
252 Если (!useTorusInputAsInitialGuess)
254   Фрагмент с неоднозначным синтаксисом — operator()(numPoints, points, C, N, r0, r1)
254   Операция — ;
257 Объявляет — GVector<Real> initial(7);
260 Записывает в initial[0] значение C[0]
261 Записывает в initial[1] значение C[1]
262 Записывает в initial[2] значение C[2]
266 Если (std::abs(N[2]) < (Real)1)
268   Записывает в initial[3] значение std::atan2(N[1], N[0])
269   Записывает в initial[4] значение std::acos(N[2])
271 Иначе
273   Записывает в initial[3] значение (Real)0
274   Записывает в initial[4] значение (Real)0
278 Записывает в initial[5] значение r0 * r0
279 Записывает в initial[6] значение initial[5] - r1 * r1
281 Объявляет — auto result = minimizer(initial, maxIterations, updateLengthTolerance, errorDifferenceTolerance);
287 Записывает в C[0] значение result.minLocation[0]
288 Записывает в C[1] значение result.minLocation[1]
289 Записывает в C[2] значение result.minLocation[2]
291 Объявляет — Real theta = result.minLocation[3];
292 Объявляет — Real phi = result.minLocation[4];
293 Объявляет — Real csTheta = std::cos(theta);
294 Объявляет — Real snTheta = std::sin(theta);
295 Объявляет — Real csPhi = std::cos(phi);
296 Объявляет — Real snPhi = std::sin(phi);
297 Записывает в N[0] значение csTheta * snPhi
298 Записывает в N[1] значение snTheta * snPhi
299 Записывает в N[2] значение csPhi
301 Объявляет — Real u = result.minLocation[5];
302 Объявляет — Real v = result.minLocation[6];
303 Записывает в r0 значение std::sqrt(u)
304 Записывает в r1 значение std::sqrt(u - v)
306 Записывает в mNumPoints значение 0
307 Записывает в mPoints значение nullptr
308 Возвращает result
```

<a id="sym-641081"></a>

## gte::ApprTorus3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprTorus3.h, строка 320 · function

```
LevenbergMarquardtMinimizer<Real>::Result gte::ApprTorus3::operator ()(int numPoints,Vector<3,Real> const * points,size_t maxIterations,Real updateLengthTolerance,Real errorDifferenceTolerance,Real lambdaFactor,Real lambdaAdjust,size_t maxAdjustments,bool useTorusInputAsInitialGuess,Vector<3,Real> & C,Vector<3,Real> & N,Real & r0,Real & r1)
```

AST с фрагментами · строки 320–387

```
326 Записывает в mNumPoints значение numPoints
327 Записывает в mPoints значение points
328 Объявляет — LevenbergMarquardtMinimizer<Real> minimizer(7, mNumPoints, mFFunction, mJFunction);
330 Если (!useTorusInputAsInitialGuess)
332   Фрагмент с неоднозначным синтаксисом — operator()(numPoints, points, C, N, r0, r1)
332   Операция — ;
335 Объявляет — GVector<Real> initial(7);
338 Записывает в initial[0] значение C[0]
339 Записывает в initial[1] значение C[1]
340 Записывает в initial[2] значение C[2]
344 Если (std::abs(N[2]) < (Real)1)
346   Записывает в initial[3] значение std::atan2(N[1], N[0])
347   Записывает в initial[4] значение std::acos(N[2])
349 Иначе
351   Записывает в initial[3] значение (Real)0
352   Записывает в initial[4] значение (Real)0
356 Записывает в initial[5] значение r0 * r0
357 Записывает в initial[6] значение initial[5] - r1 * r1
359 Объявляет — auto result = minimizer(initial, maxIterations, updateLengthTolerance, errorDifferenceTolerance, lambdaFactor, lambdaAdjust, maxAdjustments);
365 Записывает в C[0] значение result.minLocation[0]
366 Записывает в C[1] значение result.minLocation[1]
367 Записывает в C[2] значение result.minLocation[2]
369 Объявляет — Real theta = result.minLocation[3];
370 Объявляет — Real phi = result.minLocation[4];
371 Объявляет — Real csTheta = std::cos(theta);
372 Объявляет — Real snTheta = std::sin(theta);
373 Объявляет — Real csPhi = std::cos(phi);
374 Объявляет — Real snPhi = std::sin(phi);
375 Записывает в N[0] значение csTheta * snPhi
376 Записывает в N[1] значение snTheta * snPhi
377 Записывает в N[2] значение csPhi
379 Объявляет — Real u = result.minLocation[5];
380 Объявляет — Real v = result.minLocation[6];
381 Записывает в r0 значение std::sqrt(u)
382 Записывает в r1 значение std::sqrt(u - v)
384 Записывает в mNumPoints значение 0
385 Записывает в mPoints значение nullptr
386 Возвращает result
```

<a id="sym-641082"></a>

## gte::Arc2::Arc2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 27 · prototype

```
gte::Arc2::Arc2()
```

[Разбор связанной реализации](symbols-0642.md#sym-641091)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the center
to (0,0), radius to 1, end0 to (1,0), and end1 to (0,1).
```

<a id="sym-641083"></a>

## gte::Arc2::Arc2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 28 · prototype

```
gte::Arc2::Arc2(Vector2<Real> const & inCenter,Real inRadius,Vector2<Real> const & inEnd0,Vector2<Real> const & inEnd1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641092)

<a id="sym-641084"></a>

## gte::Arc2::Contains

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 34 · prototype

```
bool gte::Arc2::Contains(Vector2<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641093)

Комментарий исходника

```
Test whether P is on the arc.  The application must ensure that P is on
the circle; that is, |P-C| = R.  This test works for any angle between
B-C and A-C, not just those between 0 and pi radians.
```

<a id="sym-641085"></a>

## gte::Arc2::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 42 · prototype

```
bool gte::Arc2::operator ==(Arc2 const & arc) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641094)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-641086"></a>

## gte::Arc2::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 43 · prototype

```
bool gte::Arc2::operator !=(Arc2 const & arc) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641095)

<a id="sym-641087"></a>

## gte::Arc2::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 44 · prototype

```
bool gte::Arc2::operator <(Arc2 const & arc) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641096)

<a id="sym-641088"></a>

## gte::Arc2::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 45 · prototype

```
bool gte::Arc2::operator <=(Arc2 const & arc) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641097)

<a id="sym-641089"></a>

## gte::Arc2::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 46 · prototype

```
bool gte::Arc2::operator >(Arc2 const & arc) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641098)

<a id="sym-641090"></a>

## gte::Arc2::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 47 · prototype

```
bool gte::Arc2::operator >=(Arc2 const & arc) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641099)

<a id="sym-641091"></a>

## gte::Arc2::Arc2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 52 · function

```
gte::Arc2::Arc2()
```

AST · строки 52–59

```
53 Инициализирует — : center(Vector2<Real>::Zero()), radius((Real)1)
57 Записывает в end[0] значение Vector2<Real>::Unit(0)
58 Записывает в end[1] значение Vector2<Real>::Unit(1)
```

<a id="sym-641092"></a>

## gte::Arc2::Arc2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 62 · function

```
gte::Arc2::Arc2(Vector2<Real> const & inCenter,Real inRadius,Vector2<Real> const & inEnd0,Vector2<Real> const & inEnd1)
```

AST · строки 62–70

```
64 Инициализирует — : center(inCenter), radius(inRadius)
68 Записывает в end[0] значение inEnd0
69 Записывает в end[1] значение inEnd1
```

<a id="sym-641093"></a>

## gte::Arc2::Contains

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 73 · function

```
bool gte::Arc2::Contains(Vector2<Real> const & p) const
```

AST · строки 73–84

```
80 Объявляет — Vector2<Real> diffPE0 = p - end[0];
81 Объявляет — Vector2<Real> diffE1E0 = end[1] - end[0];
82 Объявляет — Real dotPerp = DotPerp(diffPE0, diffE1E0);
83 Возвращает dotPerp >= (Real)0
```

<a id="sym-641094"></a>

## gte::Arc2::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 87 · function

```
bool gte::Arc2::operator ==(Arc2 const & arc) const
```

AST · строки 87–91

```
89 Возвращает center == arc.center && radius == arc.radius && end[0] == arc.end[0] && end[1] == arc.end[1]
```

<a id="sym-641095"></a>

## gte::Arc2::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 94 · function

```
bool gte::Arc2::operator !=(Arc2 const & arc) const
```

AST · строки 94–97

```
96 Возвращает !operator==(arc)
```

<a id="sym-641096"></a>

## gte::Arc2::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 100 · function

```
bool gte::Arc2::operator <(Arc2 const & arc) const
```

AST · строки 100–133

```
102 Если (center < arc.center)
104   Возвращает true
107 Если (center > arc.center)
109   Возвращает false
112 Если (radius < arc.radius)
114   Возвращает true
117 Если (radius > arc.radius)
119   Возвращает false
122 Если (end[0] < arc.end[0])
124   Возвращает true
127 Если (end[0] > arc.end[0])
129   Возвращает false
132 Возвращает end[1] < arc.end[1]
```

<a id="sym-641097"></a>

## gte::Arc2::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 136 · function

```
bool gte::Arc2::operator <=(Arc2 const & arc) const
```

AST · строки 136–139

```
138 Возвращает operator<(arc) || operator==(arc)
```

<a id="sym-641098"></a>

## gte::Arc2::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 142 · function

```
bool gte::Arc2::operator >(Arc2 const & arc) const
```

AST · строки 142–145

```
144 Возвращает !operator<=(arc)
```

<a id="sym-641099"></a>

## gte::Arc2::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteArc2.h, строка 148 · function

```
bool gte::Arc2::operator >=(Arc2 const & arc) const
```

AST · строки 148–151

```
150 Возвращает !operator<(arc)
```

<a id="sym-641100"></a>

## gte::AxisAngle::AxisAngle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAxisAngle.h, строка 23 · prototype

```
gte::AxisAngle::AxisAngle()
```

[Разбор связанной реализации](symbols-0642.md#sym-641102)

<a id="sym-641101"></a>

## gte::AxisAngle::AxisAngle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAxisAngle.h, строка 24 · prototype

```
gte::AxisAngle::AxisAngle(Vector<N,Real> const & inAxis,Real inAngle)
```

[Разбор связанной реализации](symbols-0642.md#sym-641103)

<a id="sym-641102"></a>

## gte::AxisAngle::AxisAngle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAxisAngle.h, строка 32 · function

```
gte::AxisAngle::AxisAngle()
```

AST · строки 32–36

```
34 Операция — static_assert(N == 3 || N == 4, "Dimension must be 3 or 4.");
```

<a id="sym-641103"></a>

## gte::AxisAngle::AxisAngle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAxisAngle.h, строка 39 · function

```
gte::AxisAngle::AxisAngle(Vector<N,Real> const & inAxis,Real inAngle)
```

AST · строки 39–45

```
40 Инициализирует — : axis(inAxis), angle(inAngle)
44 Операция — static_assert(N == 3 || N == 4, "Dimension must be 3 or 4.");
```

<a id="sym-641104"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 76 · function

```
gte::BSNumber::BSNumber()
```

AST · строки 76–84

```
77 Инициализирует — : mSign(0), mBiasedExponent(0)
81 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
82   Записывает в mValue значение (double)*this
```

<a id="sym-641105"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 86 · function

```
gte::BSNumber::BSNumber(BSNumber const & number)
```

AST · строки 86–89

```
88 Записывает в *this значение number
```

<a id="sym-641106"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 91 · function

```
gte::BSNumber::BSNumber(float number)
```

AST · строки 91–97

```
93 Вызывает ConvertFrom<IEEEBinary32>(number)
94 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
95   Записывает в mValue значение (double)*this
```

<a id="sym-641107"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 99 · function

```
gte::BSNumber::BSNumber(double number)
```

AST · строки 99–105

```
101 Вызывает ConvertFrom<IEEEBinary64>(number)
102 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
103   Записывает в mValue значение (double)*this
```

<a id="sym-641108"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 107 · function

```
gte::BSNumber::BSNumber(int32_t number)
```

AST · строки 107–132

```
109 Если (number == 0)
111   Записывает в mSign значение 0
112   Записывает в mBiasedExponent значение 0
114 Иначе
116   Если (number < 0)
118     Записывает в mSign значение -1
119     Записывает в number значение -number
121   Иначе
123     Записывает в mSign значение 1
126   Записывает в mBiasedExponent значение GetTrailingBit(number)
127   Записывает в mUInteger значение (uint32_t)number
129 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
130   Записывает в mValue значение (double)*this
```

<a id="sym-641109"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 134 · function

```
gte::BSNumber::BSNumber(uint32_t number)
```

AST · строки 134–150

```
136 Если (number == 0)
138   Записывает в mSign значение 0
139   Записывает в mBiasedExponent значение 0
141 Иначе
143   Записывает в mSign значение 1
144   Записывает в mBiasedExponent значение GetTrailingBit(number)
145   Записывает в mUInteger значение number
147 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
148   Записывает в mValue значение (double)*this
```

<a id="sym-641110"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 152 · function

```
gte::BSNumber::BSNumber(int64_t number)
```

AST · строки 152–177

```
154 Если (number == 0)
156   Записывает в mSign значение 0
157   Записывает в mBiasedExponent значение 0
159 Иначе
161   Если (number < 0)
163     Записывает в mSign значение -1
164     Записывает в number значение -number
166   Иначе
168     Записывает в mSign значение 1
171   Записывает в mBiasedExponent значение GetTrailingBit(number)
172   Записывает в mUInteger значение (uint64_t)number
174 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
175   Записывает в mValue значение (double)*this
```

<a id="sym-641111"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 179 · function

```
gte::BSNumber::BSNumber(uint64_t number)
```

AST · строки 179–195

```
181 Если (number == 0)
183   Записывает в mSign значение 0
184   Записывает в mBiasedExponent значение 0
186 Иначе
188   Записывает в mSign значение 1
189   Записывает в mBiasedExponent значение GetTrailingBit(number)
190   Записывает в mUInteger значение number
192 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
193   Записывает в mValue значение (double)*this
```

<a id="sym-641112"></a>

## gte::BSNumber::operator float

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 198 · function

```
gte::BSNumber::operator float() const
```

Границы Ctags · строки 198–201

```
200 Возвращает ConvertTo<IEEEBinary32>()
```

<a id="sym-641113"></a>

## gte::BSNumber::operator double

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 203 · function

```
gte::BSNumber::operator double() const
```

Границы Ctags · строки 203–206

```
205 Возвращает ConvertTo<IEEEBinary64>()
```

<a id="sym-641114"></a>

## gte::BSNumber::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 209 · function

```
BSNumber & gte::BSNumber::operator =(BSNumber const & number)
```

Границы Ctags · строки 209–218

```
211 Записывает в mSign значение number.mSign
212 Записывает в mBiasedExponent значение number.mBiasedExponent
213 Записывает в mUInteger значение number.mUInteger
214 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
215   Записывает в mValue значение number.mValue
217 Возвращает *this
```

<a id="sym-641115"></a>

## gte::BSNumber::BSNumber

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 221 · function

```
gte::BSNumber::BSNumber(BSNumber && number)
```

AST · строки 221–224

```
223 Записывает в *this значение std::move(number)
```

<a id="sym-641116"></a>

## gte::BSNumber::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 226 · function

```
BSNumber & gte::BSNumber::operator =(BSNumber && number)
```

Границы Ctags · строки 226–237

```
228 Записывает в mSign значение number.mSign
229 Записывает в mBiasedExponent значение number.mBiasedExponent
230 Записывает в mUInteger значение std::move(number.mUInteger)
231 Записывает в number.mSign значение 0
232 Записывает в number.mBiasedExponent значение 0
233 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
234   Записывает в mValue значение number.mValue
236 Возвращает *this
```

<a id="sym-641117"></a>

## gte::BSNumber::GetSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 240 · function

```
int32_t gte::BSNumber::GetSign() const
```

AST · строки 240–243

```
242 Возвращает mSign
```

<a id="sym-641118"></a>

## gte::BSNumber::GetBiasedExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 245 · function

```
int32_t gte::BSNumber::GetBiasedExponent() const
```

AST · строки 245–248

```
247 Возвращает mBiasedExponent
```

<a id="sym-641119"></a>

## gte::BSNumber::GetExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 250 · function

```
int32_t gte::BSNumber::GetExponent() const
```

AST · строки 250–253

```
252 Возвращает mBiasedExponent + mUInteger.GetNumBits() - 1
```

<a id="sym-641120"></a>

## gte::BSNumber::GetUInteger

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 255 · function

```
UIntegerType const & gte::BSNumber::GetUInteger() const
```

Границы Ctags · строки 255–258

```
257 Возвращает mUInteger
```

<a id="sym-641121"></a>

## gte::BSNumber::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 261 · function

```
bool gte::BSNumber::operator ==(BSNumber const & number) const
```

AST · строки 261–264

```
263 Возвращает (mSign == number.mSign ? EqualIgnoreSign(*this, number) : false)
```

<a id="sym-641122"></a>

## gte::BSNumber::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 266 · function

```
bool gte::BSNumber::operator !=(BSNumber const & number) const
```

AST · строки 266–269

```
268 Возвращает !operator==(number)
```

<a id="sym-641123"></a>

## gte::BSNumber::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 271 · function

```
bool gte::BSNumber::operator <(BSNumber const & number) const
```

AST · строки 271–297

```
273 Если (mSign > 0)
275   Если (number.mSign <= 0)
277     Возвращает false
281   Возвращает LessThanIgnoreSign(*this, number)
283 Иначе
283   Если (mSign < 0)
285     Если (number.mSign >= 0)
287       Возвращает true
291     Возвращает LessThanIgnoreSign(number, *this)
293   Иначе
295     Возвращает number.mSign > 0
```

<a id="sym-641124"></a>

## gte::BSNumber::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 299 · function

```
bool gte::BSNumber::operator <=(BSNumber const & number) const
```

AST с фрагментами · строки 299–302

```
301 Возвращает !number.operator<(*this)
```

<a id="sym-641125"></a>

## gte::BSNumber::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 304 · function

```
bool gte::BSNumber::operator >(BSNumber const & number) const
```

AST с фрагментами · строки 304–307

```
306 Возвращает number.operator<(*this)
```

<a id="sym-641126"></a>

## gte::BSNumber::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 309 · function

```
bool gte::BSNumber::operator >=(BSNumber const & number) const
```

AST · строки 309–312

```
311 Возвращает !operator<(number)
```

<a id="sym-641127"></a>

## gte::BSNumber::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 315 · function

```
BSNumber gte::BSNumber::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 315–318

```
317 Возвращает *this
```

<a id="sym-641128"></a>

## gte::BSNumber::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 320 · function

```
BSNumber gte::BSNumber::operator -() const
```

AST · строки 320–328

```
322 Объявляет — BSNumber result = *this;
323 Записывает в result.mSign значение -result.mSign
324 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
325   Записывает в result.mValue значение (double)result
327 Возвращает result
```

<a id="sym-641129"></a>

## gte::BSNumber::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 331 · function

```
BSNumber gte::BSNumber::operator +(BSNumber const & n1) const
```

AST · строки 331–397

```
333 Объявляет — BSNumber const& n0 = *this;
335 Если (n0.mSign == 0)
337   Возвращает n1
340 Если (n1.mSign == 0)
342   Возвращает n0
345 Если (n0.mSign > 0)
347   Если (n1.mSign > 0)
350     Возвращает AddIgnoreSign(n0, n1, +1)
352   Иначе
354     Если (!EqualIgnoreSign(n0, n1))
356       Если (LessThanIgnoreSign(n1, n0))
359         Возвращает SubIgnoreSign(n0, n1, +1)
361       Иначе
364         Возвращает SubIgnoreSign(n1, n0, -1)
370 Иначе
372   Если (n1.mSign < 0)
375     Возвращает AddIgnoreSign(n0, n1, -1)
377   Иначе
379     Если (!EqualIgnoreSign(n0, n1))
381       Если (LessThanIgnoreSign(n1, n0))
384         Возвращает SubIgnoreSign(n0, n1, -1)
386       Иначе
389         Возвращает SubIgnoreSign(n1, n0, +1)
396 Возвращает BSNumber()
```

<a id="sym-641130"></a>

## gte::BSNumber::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 399 · function

```
BSNumber gte::BSNumber::operator -(BSNumber const & n1) const
```

AST · строки 399–465

```
401 Объявляет — BSNumber const& n0 = *this;
403 Если (n0.mSign == 0)
405   Возвращает -n1
408 Если (n1.mSign == 0)
410   Возвращает n0
413 Если (n0.mSign > 0)
415   Если (n1.mSign < 0)
418     Возвращает AddIgnoreSign(n0, n1, +1)
420   Иначе
422     Если (!EqualIgnoreSign(n0, n1))
424       Если (LessThanIgnoreSign(n1, n0))
427         Возвращает SubIgnoreSign(n0, n1, +1)
429       Иначе
432         Возвращает SubIgnoreSign(n1, n0, -1)
438 Иначе
440   Если (n1.mSign > 0)
443     Возвращает AddIgnoreSign(n0, n1, -1)
445   Иначе
447     Если (!EqualIgnoreSign(n0, n1))
449       Если (LessThanIgnoreSign(n1, n0))
452         Возвращает SubIgnoreSign(n0, n1, -1)
454       Иначе
457         Возвращает SubIgnoreSign(n1, n0, +1)
464 Возвращает BSNumber()
```

<a id="sym-641131"></a>

## gte::BSNumber::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 467 · function

```
BSNumber gte::BSNumber::operator *(BSNumber const & number) const
```

AST · строки 467–481

```
469 Объявляет — BSNumber result;
470 Объявляет — int sign = mSign * number.mSign;
471 Если (sign != 0)
473   Записывает в result.mSign значение sign
474   Записывает в result.mBiasedExponent значение mBiasedExponent + number.mBiasedExponent
475   Вызывает result.mUInteger.Mul(mUInteger, number.mUInteger)
477 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
478   Записывает в result.mValue значение (double)result
480 Возвращает result
```

<a id="sym-641132"></a>

## gte::BSNumber::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 483 · function

```
BSNumber & gte::BSNumber::operator +=(BSNumber const & number)
```

Границы Ctags · строки 483–487

```
485 Записывает в *this значение operator+(number)
486 Возвращает *this
```

<a id="sym-641133"></a>

## gte::BSNumber::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 489 · function

```
BSNumber & gte::BSNumber::operator -=(BSNumber const & number)
```

Границы Ctags · строки 489–493

```
491 Записывает в *this значение operator-(number)
492 Возвращает *this
```

<a id="sym-641134"></a>

## gte::BSNumber::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 495 · function

```
BSNumber & gte::BSNumber::operator *=(BSNumber const & number)
```

Границы Ctags · строки 495–499

```
497 Записывает в *this значение operator*(number)
498 Возвращает *this
```

<a id="sym-641135"></a>

## gte::BSNumber::Write

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 504 · function

```
bool gte::BSNumber::Write(std::ofstream & output) const
```

AST · строки 504–518

```
506 Если (output.write((char const*)&mSign, sizeof(mSign)).bad())
508   Возвращает false
511 Если (output.write((char const*)&mBiasedExponent, sizeof(mBiasedExponent)).bad())
514   Возвращает false
517 Возвращает mUInteger.Write(output)
```

<a id="sym-641136"></a>

## gte::BSNumber::Read

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 520 · function

```
bool gte::BSNumber::Read(std::ifstream & input)
```

AST · строки 520–533

```
522 Если (input.read((char*)&mSign, sizeof(mSign)).bad())
524   Возвращает false
527 Если (input.read((char*)&mBiasedExponent, sizeof(mBiasedExponent)).bad())
529   Возвращает false
532 Возвращает mUInteger.Read(input)
```

<a id="sym-641137"></a>

## gte::BSNumber::EqualIgnoreSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 537 · function

```
bool gte::BSNumber::EqualIgnoreSign(BSNumber const & n0,BSNumber const & n1)
```

AST · строки 537–540

```
539 Возвращает n0.mBiasedExponent == n1.mBiasedExponent && n0.mUInteger == n1.mUInteger
```

<a id="sym-641138"></a>

## gte::BSNumber::LessThanIgnoreSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 542 · function

```
bool gte::BSNumber::LessThanIgnoreSign(BSNumber const & n0,BSNumber const & n1)
```

AST · строки 542–554

```
544 Объявляет — int32_t e0 = n0.GetExponent(), e1 = n1.GetExponent();
545 Если (e0 < e1)
547   Возвращает true
549 Если (e0 > e1)
551   Возвращает false
553 Возвращает n0.mUInteger < n1.mUInteger
```

<a id="sym-641139"></a>

## gte::BSNumber::AddIgnoreSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 557 · function

```
BSNumber gte::BSNumber::AddIgnoreSign(BSNumber const & n0,BSNumber const & n1,int32_t resultSign)
```

AST · строки 557–586

```
559 Объявляет — BSNumber result, temp;
561 Объявляет — int32_t diff = n0.mBiasedExponent - n1.mBiasedExponent;
562 Если (diff > 0)
564   Вызывает temp.mUInteger.ShiftLeft(n0.mUInteger, diff)
565   Вызывает result.mUInteger.Add(temp.mUInteger, n1.mUInteger)
566   Записывает в result.mBiasedExponent значение n1.mBiasedExponent
568 Иначе
568   Если (diff < 0)
570     Вызывает temp.mUInteger.ShiftLeft(n1.mUInteger, -diff)
571     Вызывает result.mUInteger.Add(n0.mUInteger, temp.mUInteger)
572     Записывает в result.mBiasedExponent значение n0.mBiasedExponent
574   Иначе
576     Вызывает temp.mUInteger.Add(n0.mUInteger, n1.mUInteger)
577     Объявляет — int32_t shift = result.mUInteger.ShiftRightToOdd(temp.mUInteger);
578     Записывает в result.mBiasedExponent значение n0.mBiasedExponent + shift
581 Записывает в result.mSign значение resultSign
582 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
583   Записывает в result.mValue значение (double)result
585 Возвращает result
```

<a id="sym-641140"></a>

## gte::BSNumber::SubIgnoreSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 589 · function

```
BSNumber gte::BSNumber::SubIgnoreSign(BSNumber const & n0,BSNumber const & n1,int32_t resultSign)
```

AST · строки 589–618

```
591 Объявляет — BSNumber result, temp;
593 Объявляет — int32_t diff = n0.mBiasedExponent - n1.mBiasedExponent;
594 Если (diff > 0)
596   Вызывает temp.mUInteger.ShiftLeft(n0.mUInteger, diff)
597   Вызывает result.mUInteger.Sub(temp.mUInteger, n1.mUInteger)
598   Записывает в result.mBiasedExponent значение n1.mBiasedExponent
600 Иначе
600   Если (diff < 0)
602     Вызывает temp.mUInteger.ShiftLeft(n1.mUInteger, -diff)
603     Вызывает result.mUInteger.Sub(n0.mUInteger, temp.mUInteger)
604     Записывает в result.mBiasedExponent значение n0.mBiasedExponent
606   Иначе
608     Вызывает temp.mUInteger.Sub(n0.mUInteger, n1.mUInteger)
609     Объявляет — int32_t shift = result.mUInteger.ShiftRightToOdd(temp.mUInteger);
610     Записывает в result.mBiasedExponent значение n0.mBiasedExponent + shift
613 Записывает в result.mSign значение resultSign
614 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
615   Записывает в result.mValue значение (double)result
617 Возвращает result
```

<a id="sym-641141"></a>

## gte::BSNumber::ConvertFrom

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 622 · function

```
void gte::BSNumber::ConvertFrom(typename IEEE::FloatType number)
```

AST · строки 622–695

```
624 Объявляет — IEEE x(number);
627 Объявляет — typename IEEE::UIntType s = x.GetSign();
628 Объявляет — typename IEEE::UIntType e = x.GetBiased();
629 Объявляет — typename IEEE::UIntType t = x.GetTrailing();
631 Если (e == 0)
633   Если (t == 0)
636     Записывает в mSign значение 0
637     Записывает в mBiasedExponent значение 0
639   Иначе
642     Объявляет — int32_t last = GetTrailingBit(t);
643     Объявляет — int32_t diff = IEEE::NUM_TRAILING_BITS - last;
644     Записывает в mSign значение (s > 0 ? -1 : 1)
645     Записывает в mBiasedExponent значение IEEE::MIN_SUB_EXPONENT - diff
646     Записывает в mUInteger значение (t >> last)
649 Иначе
649   Если (e < IEEE::MAX_BIASED_EXPONENT)
652     Если (t > 0)
654       Объявляет — int32_t last = GetTrailingBit(t);
655       Объявляет — int32_t diff = IEEE::NUM_TRAILING_BITS - last;
656       Записывает в mSign значение (s > 0 ? -1 : 1)
657       Записывает в mBiasedExponent значение static_cast<int32_t>(e) - IEEE::EXPONENT_BIAS - diff
659       Записывает в mUInteger значение ((t | IEEE::SUP_TRAILING) >> last)
661     Иначе
663       Записывает в mSign значение (s > 0 ? -1 : 1)
664       Записывает в mBiasedExponent значение static_cast<int32_t>(e) - IEEE::EXPONENT_BIAS
665       Записывает в mUInteger значение (typename IEEE::UIntType)1
668   Иначе
670     Если (t == 0)
673       Вызывает LogWarning("Input is " + std::string(s > 0 ? "-" : "+") + "infinity.")
677       Записывает в mSign значение (s > 0 ? -1 : 1)
678       Записывает в mBiasedExponent значение 1 + IEEE::EXPONENT_BIAS
679       Записывает в mUInteger значение (typename IEEE::UIntType)1
681     Иначе
683       Вызывает LogError("Input is a " + std::string(t & IEEE::NAN_QUIET_MASK ? "quiet" : "signaling") + " NaN with payload [redacted]" // disabling this because std::to_string is not available on some platforms and mscver ifdef causes a weird error //+ std::to_string(t & IEEE::NAN_PAYLOAD_MASK) + "." )
691       Записывает в mSign значение 0
692       Записывает в mBiasedExponent значение 0
```

<a id="sym-641142"></a>

## gte::BSNumber::ConvertTo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 699 · function

```
IEEE::FloatType gte::BSNumber::ConvertTo() const
```

AST · строки 699–770

```
701 Объявляет — typename IEEE::UIntType s = (mSign < 0 ? 1 : 0);
702 Объявляет — typename IEEE::UIntType e, t;
704 Если (mSign != 0)
707   Объявляет — int32_t exponent = GetExponent();
708   Если (exponent < IEEE::MIN_EXPONENT)
710     Если (exponent < IEEE::MIN_EXPONENT - 1 || mUInteger.GetNumBits() == 1)
714       Записывает в e значение 0
715       Записывает в t значение 0
717     Иначе
720       Записывает в e значение 0
721       Записывает в t значение 1
724   Иначе
724     Если (exponent < IEEE::MIN_SUB_EXPONENT)
727       Записывает в t значение GetTrailing<IEEE>(0, IEEE::MIN_SUB_EXPONENT - exponent - 1)
728       Если (t & IEEE::SUP_TRAILING)
732         Записывает в e значение 1
733         Записывает в t значение 0
735       Иначе
737         Записывает в e значение 0
740     Иначе
740       Если (exponent <= IEEE::EXPONENT_BIAS)
742         Записывает в e значение static_cast<uint32_t>(exponent + IEEE::EXPONENT_BIAS)
743         Записывает в t значение GetTrailing<IEEE>(1, 0)
744         Если (t & (IEEE::SUP_TRAILING << 1))
748           Операция — ++e
749           Обновляет t операцией >>= с 1
752         Обновляет t операцией &= с ~IEEE::SUP_TRAILING
754       Иначе
757         Записывает в e значение IEEE::MAX_BIASED_EXPONENT
758         Записывает в t значение 0
761 Иначе
764   Записывает в e значение 0
765   Записывает в t значение 0
768 Объявляет — IEEE x(s, e, t);
769 Возвращает x.number
```

<a id="sym-641143"></a>

## gte::BSNumber::GetTrailing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 773 · function

```
IEEE::UIntType gte::BSNumber::GetTrailing(int32_t normal,int32_t sigma) const
```

AST · строки 773–828

```
775 Объявляет — int32_t const numRequested = IEEE::NUM_SIGNIFICAND_BITS + normal;
779 Объявляет — uint64_t prefix = mUInteger.GetPrefix(numRequested);
782 Объявляет — int32_t diff = numRequested - sigma;
783 Объявляет — int32_t roundBitIndex = 64 - diff;
786 Объявляет — uint64_t mask = (1ull << roundBitIndex);
787 Объявляет — uint64_t round;
788 Если (prefix & mask)
791   Если (mUInteger.GetNumBits() == diff)
795     Если (prefix & (mask << 1))
799       Записывает в round значение 1
801     Иначе
805       Записывает в round значение 0
808   Иначе
813     Записывает в round значение 1
816 Иначе
819   Записывает в round значение 0
823 Объявляет — uint64_t trailing = prefix >> (roundBitIndex + 1);
826 Обновляет trailing операцией += с round
827 Возвращает static_cast<typename IEEE::UIntType>(trailing)
```

<a id="sym-641144"></a>

## std::abs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 856 · function

```
gte::BSNumber<UIntegerType> std::abs(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 856–859

```
858 Возвращает (x.GetSign() >= 0 ? x : -x)
```

<a id="sym-641145"></a>

## std::acos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 862 · function

```
gte::BSNumber<UIntegerType> std::acos(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 862–865

```
864 Возвращает (gte::BSNumber<UIntegerType>)std::acos((double)x)
```

<a id="sym-641146"></a>

## std::acosh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 868 · function

```
gte::BSNumber<UIntegerType> std::acosh(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 868–876

```
870 Ветка препроцессора — #if defined(__ANDROID__)
871   Вызывает checkf(false, TEXT("not supported on Android"))
872   Возвращает (gte::BSNumber<UIntegerType>)0
873   Ветка препроцессора — #else
874     Возвращает (gte::BSNumber<UIntegerType>)std::acosh((double)x)
```

<a id="sym-641147"></a>

## std::asin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 879 · function

```
gte::BSNumber<UIntegerType> std::asin(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 879–882

```
881 Возвращает (gte::BSNumber<UIntegerType>)std::asin((double)x)
```

<a id="sym-641148"></a>

## std::asinh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 885 · function

```
gte::BSNumber<UIntegerType> std::asinh(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 885–893

```
887 Ветка препроцессора — #if defined(__ANDROID__)
888   Вызывает checkf(false, TEXT("not supported on Android"))
889   Возвращает (gte::BSNumber<UIntegerType>)0
890   Ветка препроцессора — #else
891     Возвращает (gte::BSNumber<UIntegerType>)std::asinh((double)x)
```

<a id="sym-641149"></a>

## std::atan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 896 · function

```
gte::BSNumber<UIntegerType> std::atan(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 896–899

```
898 Возвращает (gte::BSNumber<UIntegerType>)std::atan((double)x)
```

<a id="sym-641150"></a>

## std::atanh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 902 · function

```
gte::BSNumber<UIntegerType> std::atanh(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 902–910

```
904 Ветка препроцессора — #if defined(__ANDROID__)
905   Вызывает checkf(false, TEXT("not supported on Android"))
906   Возвращает (gte::BSNumber<UIntegerType>)0
907   Ветка препроцессора — #else
908     Возвращает (gte::BSNumber<UIntegerType>)std::atanh((double)x)
```

<a id="sym-641151"></a>

## std::atan2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 913 · function

```
gte::BSNumber<UIntegerType> std::atan2(gte::BSNumber<UIntegerType> const & y,gte::BSNumber<UIntegerType> const & x)
```

AST · строки 913–916

```
915 Возвращает (gte::BSNumber<UIntegerType>)std::atan2((double)y, (double)x)
```

<a id="sym-641152"></a>

## std::ceil

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 919 · function

```
gte::BSNumber<UIntegerType> std::ceil(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 919–922

```
921 Возвращает (gte::BSNumber<UIntegerType>)std::ceil((double)x)
```

<a id="sym-641153"></a>

## std::cos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 925 · function

```
gte::BSNumber<UIntegerType> std::cos(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 925–928

```
927 Возвращает (gte::BSNumber<UIntegerType>)std::cos((double)x)
```

<a id="sym-641154"></a>

## std::cosh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 931 · function

```
gte::BSNumber<UIntegerType> std::cosh(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 931–934

```
933 Возвращает (gte::BSNumber<UIntegerType>)std::cosh((double)x)
```

<a id="sym-641155"></a>

## std::exp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 937 · function

```
gte::BSNumber<UIntegerType> std::exp(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 937–940

```
939 Возвращает (gte::BSNumber<UIntegerType>)std::exp((double)x)
```

<a id="sym-641156"></a>

## std::exp2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 943 · function

```
gte::BSNumber<UIntegerType> std::exp2(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 943–951

```
945 Ветка препроцессора — #if defined(__ANDROID__)
946   Вызывает checkf(false, TEXT("not supported on Android"))
947   Возвращает (gte::BSNumber<UIntegerType>)0
948   Ветка препроцессора — #else
949     Возвращает (gte::BSNumber<UIntegerType>)std::exp2((double)x)
```

<a id="sym-641157"></a>

## std::floor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 954 · function

```
gte::BSNumber<UIntegerType> std::floor(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 954–957

```
956 Возвращает (gte::BSNumber<UIntegerType>)std::floor((double)x)
```

<a id="sym-641158"></a>

## std::fmod

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 960 · function

```
gte::BSNumber<UIntegerType> std::fmod(gte::BSNumber<UIntegerType> const & x,gte::BSNumber<UIntegerType> const & y)
```

AST · строки 960–963

```
962 Возвращает (gte::BSNumber<UIntegerType>)std::fmod((double)x, (double)y)
```

<a id="sym-641159"></a>

## std::frexp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 966 · function

```
gte::BSNumber<UIntegerType> std::frexp(gte::BSNumber<UIntegerType> const & x,int * exponent)
```

AST · строки 966–969

```
968 Возвращает (gte::BSNumber<UIntegerType>)std::frexp((double)x, exponent)
```

<a id="sym-641160"></a>

## std::ldexp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 972 · function

```
gte::BSNumber<UIntegerType> std::ldexp(gte::BSNumber<UIntegerType> const & x,int exponent)
```

AST · строки 972–975

```
974 Возвращает (gte::BSNumber<UIntegerType>)std::ldexp((double)x, exponent)
```

<a id="sym-641161"></a>

## std::log

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 978 · function

```
gte::BSNumber<UIntegerType> std::log(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 978–981

```
980 Возвращает (gte::BSNumber<UIntegerType>)std::log((double)x)
```

<a id="sym-641162"></a>

## std::log2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 984 · function

```
gte::BSNumber<UIntegerType> std::log2(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 984–992

```
986 Ветка препроцессора — #if defined(__ANDROID__)
987   Вызывает checkf(false, TEXT("not supported on Android"))
988   Возвращает (gte::BSNumber<UIntegerType>)0
989   Ветка препроцессора — #else
990     Возвращает (gte::BSNumber<UIntegerType>)std::log2((double)x)
```

<a id="sym-641163"></a>

## std::log10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 995 · function

```
gte::BSNumber<UIntegerType> std::log10(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 995–998

```
997 Возвращает (gte::BSNumber<UIntegerType>)std::log10((double)x)
```

<a id="sym-641164"></a>

## std::pow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1001 · function

```
gte::BSNumber<UIntegerType> std::pow(gte::BSNumber<UIntegerType> const & x,gte::BSNumber<UIntegerType> const & y)
```

AST · строки 1001–1004

```
1003 Возвращает (gte::BSNumber<UIntegerType>)std::pow((double)x, (double)y)
```

<a id="sym-641165"></a>

## std::sin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1007 · function

```
gte::BSNumber<UIntegerType> std::sin(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 1007–1010

```
1009 Возвращает (gte::BSNumber<UIntegerType>)std::sin((double)x)
```

<a id="sym-641166"></a>

## std::sinh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1013 · function

```
gte::BSNumber<UIntegerType> std::sinh(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 1013–1016

```
1015 Возвращает (gte::BSNumber<UIntegerType>)std::sinh((double)x)
```

<a id="sym-641167"></a>

## std::sqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1019 · function

```
gte::BSNumber<UIntegerType> std::sqrt(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 1019–1022

```
1021 Возвращает (gte::BSNumber<UIntegerType>)std::sqrt((double)x)
```

<a id="sym-641168"></a>

## std::tan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1025 · function

```
gte::BSNumber<UIntegerType> std::tan(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 1025–1028

```
1027 Возвращает (gte::BSNumber<UIntegerType>)std::tan((double)x)
```

<a id="sym-641169"></a>

## std::tanh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1031 · function

```
gte::BSNumber<UIntegerType> std::tanh(gte::BSNumber<UIntegerType> const & x)
```

AST · строки 1031–1034

```
1033 Возвращает (gte::BSNumber<UIntegerType>)std::tanh((double)x)
```

<a id="sym-641170"></a>

## gte::atandivpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1040 · function

```
BSNumber<UIntegerType> gte::atandivpi(BSNumber<UIntegerType> const & x)
```

AST · строки 1040–1043

```
1042 Возвращает (BSNumber<UIntegerType>)atandivpi((double)x)
```

<a id="sym-641171"></a>

## gte::atan2divpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1046 · function

```
BSNumber<UIntegerType> gte::atan2divpi(BSNumber<UIntegerType> const & y,BSNumber<UIntegerType> const & x)
```

AST · строки 1046–1049

```
1048 Возвращает (BSNumber<UIntegerType>)atan2divpi((double)y, (double)x)
```

<a id="sym-641172"></a>

## gte::clamp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1052 · function

```
BSNumber<UIntegerType> gte::clamp(BSNumber<UIntegerType> const & x,BSNumber<UIntegerType> const & xmin,BSNumber<UIntegerType> const & xmax)
```

AST · строки 1052–1055

```
1054 Возвращает (BSNumber<UIntegerType>)clamp((double)x, (double)xmin, (double)xmax)
```

<a id="sym-641173"></a>

## gte::cospi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1058 · function

```
BSNumber<UIntegerType> gte::cospi(BSNumber<UIntegerType> const & x)
```

AST · строки 1058–1061

```
1060 Возвращает (BSNumber<UIntegerType>)cospi((double)x)
```

<a id="sym-641174"></a>

## gte::exp10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1064 · function

```
BSNumber<UIntegerType> gte::exp10(BSNumber<UIntegerType> const & x)
```

AST · строки 1064–1067

```
1066 Возвращает (BSNumber<UIntegerType>)exp10((double)x)
```

<a id="sym-641175"></a>

## gte::invsqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1070 · function

```
BSNumber<UIntegerType> gte::invsqrt(BSNumber<UIntegerType> const & x)
```

AST · строки 1070–1073

```
1072 Возвращает (BSNumber<UIntegerType>)invsqrt((double)x)
```

<a id="sym-641176"></a>

## gte::isign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1076 · function

```
int gte::isign(BSNumber<UIntegerType> const & x)
```

AST · строки 1076–1079

```
1078 Возвращает isign((double)x)
```

<a id="sym-641177"></a>

## gte::saturate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1082 · function

```
BSNumber<UIntegerType> gte::saturate(BSNumber<UIntegerType> const & x)
```

AST · строки 1082–1085

```
1084 Возвращает (BSNumber<UIntegerType>)saturate((double)x)
```

<a id="sym-641178"></a>

## gte::sign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1088 · function

```
BSNumber<UIntegerType> gte::sign(BSNumber<UIntegerType> const & x)
```

AST · строки 1088–1091

```
1090 Возвращает (BSNumber<UIntegerType>)sign((double)x)
```

<a id="sym-641179"></a>

## gte::sinpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1094 · function

```
BSNumber<UIntegerType> gte::sinpi(BSNumber<UIntegerType> const & x)
```

AST · строки 1094–1097

```
1096 Возвращает (BSNumber<UIntegerType>)sinpi((double)x)
```

<a id="sym-641180"></a>

## gte::sqr

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSNumber.h, строка 1100 · function

```
BSNumber<UIntegerType> gte::sqr(BSNumber<UIntegerType> const & x)
```

AST · строки 1100–1103

```
1102 Возвращает (BSNumber<UIntegerType>)sqr((double)x)
```

<a id="sym-641181"></a>

## BSPrecision::BSPrecision

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 14 · function

```
BSPrecision::BSPrecision(bool isFloat,bool forBSNumber)
```

AST · строки 14–42

```
15 Инициализирует — : mForBSNumber(forBSNumber)
28 Если (isFloat)
30   Записывает в mNumBits значение std::numeric_limits<float>::digits
31   Записывает в mMinBiasedExponent значение std::numeric_limits<float>::min_exponent - mNumBits
33   Записывает в mMaxExponent значение std::numeric_limits<float>::max_exponent - 1
35 Иначе
37   Записывает в mNumBits значение std::numeric_limits<double>::digits
38   Записывает в mMinBiasedExponent значение std::numeric_limits<double>::min_exponent - mNumBits
40   Записывает в mMaxExponent значение std::numeric_limits<double>::max_exponent - 1
```

<a id="sym-641182"></a>

## BSPrecision::BSPrecision

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 44 · function

```
BSPrecision::BSPrecision(bool isFloat,int32_t maxExponent,bool forBSNumber)
```

AST · строки 44–62

```
45 Инициализирует — : mForBSNumber(forBSNumber)
48 Если (isFloat)
50   Записывает в mNumBits значение std::numeric_limits<float>::digits
51   Записывает в mMinBiasedExponent значение std::numeric_limits<float>::min_exponent - mNumBits
53   Записывает в mMaxExponent значение maxExponent
55 Иначе
57   Записывает в mNumBits значение std::numeric_limits<double>::digits
58   Записывает в mMinBiasedExponent значение std::numeric_limits<double>::min_exponent - mNumBits
60   Записывает в mMaxExponent значение maxExponent
```

<a id="sym-641183"></a>

## BSPrecision::BSPrecision

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 64 · function

```
BSPrecision::BSPrecision(int32_t numBits,int32_t minBiasedExponent,int32_t maxExponent,bool forBSNumber)
```

AST · строки 64–72

```
66 Инициализирует — : mNumBits(numBits), mMinBiasedExponent(minBiasedExponent), mMaxExponent(maxExponent), mForBSNumber(forBSNumber)
71 Пустое тело функции.
```

<a id="sym-641184"></a>

## BSPrecision::GetNumWords

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 74 · function

```
int32_t BSPrecision::GetNumWords() const
```

AST · строки 74–77

```
76 Возвращает mNumBits / 32 + ((mNumBits % 32) > 0 ? 1 : 0)
```

<a id="sym-641185"></a>

## BSPrecision::GetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 79 · function

```
int32_t BSPrecision::GetNumBits() const
```

AST · строки 79–82

```
81 Возвращает mNumBits
```

<a id="sym-641186"></a>

## BSPrecision::GetMinBiasedExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 84 · function

```
int32_t BSPrecision::GetMinBiasedExponent() const
```

AST · строки 84–87

```
86 Возвращает mMinBiasedExponent
```

<a id="sym-641187"></a>

## BSPrecision::GetMinExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 89 · function

```
int32_t BSPrecision::GetMinExponent() const
```

AST · строки 89–92

```
91 Возвращает mMinBiasedExponent + mNumBits - 1
```

<a id="sym-641188"></a>

## BSPrecision::GetMaxExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 94 · function

```
int32_t BSPrecision::GetMaxExponent() const
```

AST · строки 94–97

```
96 Возвращает mMaxExponent
```

<a id="sym-641189"></a>

## BSPrecision::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 99 · function

```
BSPrecision BSPrecision::operator *(BSPrecision const & precision)
```

AST · строки 99–110

```
105 Объявляет — int32_t numBits = mNumBits + precision.mNumBits;
106 Объявляет — int32_t maxExponent = mMaxExponent + precision.mMaxExponent + 1;
107 Объявляет — int32_t minBiasedExponent = mMinBiasedExponent + precision.mMinBiasedExponent;
109 Возвращает BSPrecision(numBits, minBiasedExponent, maxExponent, mForBSNumber)
```

<a id="sym-641190"></a>

## BSPrecision::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 112 · function

```
BSPrecision BSPrecision::operator +(BSPrecision const & precision)
```

AST · строки 112–135

```
114 Если (mForBSNumber)
116   Объявляет — int32_t minBiasedExponent = std::min(mMinBiasedExponent, precision.mMinBiasedExponent);
118   Объявляет — int32_t maxExponent = std::max(mMaxExponent, precision.mMaxExponent) + 1;
120   Объявляет — int32_t numBits = maxExponent - minBiasedExponent;
121   Возвращает BSPrecision(numBits, minBiasedExponent, maxExponent, mForBSNumber)
124 Иначе
127   Объявляет — BSPrecision product = operator*(precision);
128   Записывает в product.mForBSNumber значение true
129   Объявляет — BSPrecision sum = product + product;
130   Записывает в sum.mForBSNumber значение false
131   Объявляет — BSPrecision division = sum / product;
132   Записывает в division.mForBSNumber значение false
133   Возвращает division
```

<a id="sym-641191"></a>

## BSPrecision::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 137 · function

```
BSPrecision BSPrecision::operator -(BSPrecision const & precision)
```

AST · строки 137–140

```
139 Возвращает operator+(precision)
```

<a id="sym-641192"></a>

## BSPrecision::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 142 · function

```
BSPrecision BSPrecision::operator /(BSPrecision const & precision)
```

AST · строки 142–153

```
144 Если (mForBSNumber)
146   Возвращает precision
148 Иначе
151   Возвращает operator*(precision)
```

<a id="sym-641193"></a>

## BSPrecision::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 155 · function

```
BSPrecision BSPrecision::operator ==(BSPrecision const & precision)
```

AST · строки 155–166

```
157 Если (mForBSNumber)
159   Возвращает precision
161 Иначе
164   Возвращает operator*(precision)
```

<a id="sym-641194"></a>

## BSPrecision::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 168 · function

```
BSPrecision BSPrecision::operator !=(BSPrecision const & precision)
```

AST · строки 168–179

```
170 Если (mForBSNumber)
172   Возвращает precision
174 Иначе
177   Возвращает operator*(precision)
```

<a id="sym-641195"></a>

## BSPrecision::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 181 · function

```
BSPrecision BSPrecision::operator <(BSPrecision const & precision)
```

AST · строки 181–192

```
183 Если (mForBSNumber)
185   Возвращает precision
187 Иначе
190   Возвращает operator*(precision)
```

<a id="sym-641196"></a>

## BSPrecision::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 194 · function

```
BSPrecision BSPrecision::operator <=(BSPrecision const & precision)
```

AST · строки 194–205

```
196 Если (mForBSNumber)
198   Возвращает precision
200 Иначе
203   Возвращает operator*(precision)
```

<a id="sym-641197"></a>

## BSPrecision::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 207 · function

```
BSPrecision BSPrecision::operator >(BSPrecision const & precision)
```

AST · строки 207–218

```
209 Если (mForBSNumber)
211   Возвращает precision
213 Иначе
216   Возвращает operator*(precision)
```

<a id="sym-641198"></a>

## BSPrecision::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.cpp, строка 220 · function

```
BSPrecision BSPrecision::operator >=(BSPrecision const & precision)
```

AST · строки 220–231

```
222 Если (mForBSNumber)
224   Возвращает precision
226 Иначе
229   Возвращает operator*(precision)
```

<a id="sym-641199"></a>

## gte::BSPrecision::BSPrecision

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 28 · prototype

```
gte::BSPrecision::BSPrecision(bool isFloat,bool forBSNumber)
```

[Разбор связанной реализации](symbols-0642.md#sym-641181)

Комментарий исходника

```
This constructor is used for 'float' or 'double'.  The floating-point
inputs for the expressions have no restrictions; that is, the inputs
can be any finite floating-point numbers (normal or subnormal).
```

<a id="sym-641200"></a>

## gte::BSPrecision::BSPrecision

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 34 · prototype

```
gte::BSPrecision::BSPrecision(bool isFloat,int32_t maxExponent,bool forBSNumber)
```

[Разбор связанной реализации](symbols-0642.md#sym-641182)

Комментарий исходника

```
If you know that your inputs are limited in magnitude, use this
constructor.  For example, if you know that your inputs x satisfy
|x| <= 8, you can specify maxExponent of 3.  The minimum power will
still be that for the smallest positive subnormal.
```

<a id="sym-641201"></a>

## gte::BSPrecision::BSPrecision

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 46 · prototype

```
gte::BSPrecision::BSPrecision(int32_t numBits,int32_t minBiasedExponent,int32_t maxExponent,bool forBSNumber)
```

[Разбор связанной реализации](symbols-0642.md#sym-641183)

Комментарий исходника

```
You must use this constructor carefully based on knowledge of your
expressions.  For example, if you know that your inputs are 'float'
and in the interval [1,2), you would choose 24 for the number of bits
of precision, a minimum biased exponent of -23 because the largest
'float' smaller than 2 is 1.1^{23}*2^0 = 1^{24}*2^{-23}, and a maximum
exponent of 0.  These numbers work to determine bits of precision to
compute x*y+z*w.  However, if you then compute an expression such as
x-y for x and y in [1,2) and multiply by powers of 1/2, the bit
counting will not be correct because the results can be subnormals
where the minimum biased exponent is -149, not -23.
```

<a id="sym-641202"></a>

## gte::BSPrecision::GetNumWords

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 50 · prototype

```
int32_t gte::BSPrecision::GetNumWords() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641184)

Комментарий исходника

```
Member access.
```

<a id="sym-641203"></a>

## gte::BSPrecision::GetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 51 · prototype

```
int32_t gte::BSPrecision::GetNumBits() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641185)

<a id="sym-641204"></a>

## gte::BSPrecision::GetMinBiasedExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 52 · prototype

```
int32_t gte::BSPrecision::GetMinBiasedExponent() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641186)

<a id="sym-641205"></a>

## gte::BSPrecision::GetMinExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 53 · prototype

```
int32_t gte::BSPrecision::GetMinExponent() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641187)

<a id="sym-641206"></a>

## gte::BSPrecision::GetMaxExponent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 54 · prototype

```
int32_t gte::BSPrecision::GetMaxExponent() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641188)

<a id="sym-641207"></a>

## gte::BSPrecision::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 58 · prototype

```
BSPrecision gte::BSPrecision::operator *(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641189)

Комментарий исходника

```
Support for determining the number of bits of precision required to
compute an expression using BSNumber or BSRational.
```

<a id="sym-641208"></a>

## gte::BSPrecision::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 59 · prototype

```
BSPrecision gte::BSPrecision::operator +(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641190)

<a id="sym-641209"></a>

## gte::BSPrecision::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 60 · prototype

```
BSPrecision gte::BSPrecision::operator -(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641191)

<a id="sym-641210"></a>

## gte::BSPrecision::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 64 · prototype

```
BSPrecision gte::BSPrecision::operator /(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641192)

Комментарий исходника

```
Support for determining the number of bits of precision required to
compute a BSRational expression (operations not relevant for BSNumber).
```

<a id="sym-641211"></a>

## gte::BSPrecision::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 65 · prototype

```
BSPrecision gte::BSPrecision::operator ==(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641193)

<a id="sym-641212"></a>

## gte::BSPrecision::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 66 · prototype

```
BSPrecision gte::BSPrecision::operator !=(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641194)

<a id="sym-641213"></a>

## gte::BSPrecision::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 67 · prototype

```
BSPrecision gte::BSPrecision::operator <(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641195)

<a id="sym-641214"></a>

## gte::BSPrecision::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 68 · prototype

```
BSPrecision gte::BSPrecision::operator <=(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641196)

<a id="sym-641215"></a>

## gte::BSPrecision::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 69 · prototype

```
BSPrecision gte::BSPrecision::operator >(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641197)

<a id="sym-641216"></a>

## gte::BSPrecision::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSPrecision.h, строка 70 · prototype

```
BSPrecision gte::BSPrecision::operator >=(BSPrecision const & precision)
```

[Разбор связанной реализации](symbols-0642.md#sym-641198)

<a id="sym-641217"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 25 · function

```
gte::BSRational::BSRational()
```

AST · строки 25–33

```
26 Инициализирует — : mNumerator(0), mDenominator(1)
30 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
31   Записывает в mValue значение (double)*this
```

<a id="sym-641218"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 35 · function

```
gte::BSRational::BSRational(BSRational const & r)
```

AST · строки 35–38

```
37 Записывает в *this значение r
```

<a id="sym-641219"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 40 · function

```
gte::BSRational::BSRational(float numerator)
```

AST · строки 40–48

```
41 Инициализирует — : mNumerator(numerator), mDenominator(1.0f)
45 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
46   Записывает в mValue значение (double)*this
```

<a id="sym-641220"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 50 · function

```
gte::BSRational::BSRational(double numerator)
```

AST · строки 50–58

```
51 Инициализирует — : mNumerator(numerator), mDenominator(1.0)
55 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
56   Записывает в mValue значение (double)*this
```

<a id="sym-641221"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 60 · function

```
gte::BSRational::BSRational(int32_t numerator)
```

AST · строки 60–68

```
61 Инициализирует — : mNumerator(numerator), mDenominator(1)
65 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
66   Записывает в mValue значение (double)*this
```

<a id="sym-641222"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 70 · function

```
gte::BSRational::BSRational(uint32_t numerator)
```

AST · строки 70–78

```
71 Инициализирует — : mNumerator(numerator), mDenominator(1)
75 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
76   Записывает в mValue значение (double)*this
```

<a id="sym-641223"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 80 · function

```
gte::BSRational::BSRational(int64_t numerator)
```

AST · строки 80–88

```
81 Инициализирует — : mNumerator(numerator), mDenominator(1)
85 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
86   Записывает в mValue значение (double)*this
```

<a id="sym-641224"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 90 · function

```
gte::BSRational::BSRational(uint64_t numerator)
```

AST · строки 90–98

```
91 Инициализирует — : mNumerator(numerator), mDenominator(1)
95 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
96   Записывает в mValue значение (double)*this
```

<a id="sym-641225"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 100 · function

```
gte::BSRational::BSRational(BSNumber<UIntegerType> const & numerator)
```

AST · строки 100–108

```
101 Инициализирует — : mNumerator(numerator), mDenominator(1)
105 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
106   Записывает в mValue значение (double)*this
```

<a id="sym-641226"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 110 · function

```
gte::BSRational::BSRational(float numerator,float denominator)
```

AST · строки 110–124

```
111 Инициализирует — : mNumerator(numerator), mDenominator(denominator)
115 Вызывает LogAssert(mDenominator.mSign != 0, "Division by zero not allowed.")
116 Если (mDenominator.mSign < 0)
118   Записывает в mNumerator.mSign значение -mNumerator.mSign
119   Записывает в mDenominator.mSign значение 1
121 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
122   Записывает в mValue значение (double)*this
```

<a id="sym-641227"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 126 · function

```
gte::BSRational::BSRational(double numerator,double denominator)
```

AST · строки 126–140

```
127 Инициализирует — : mNumerator(numerator), mDenominator(denominator)
131 Вызывает LogAssert(mDenominator.mSign != 0, "Division by zero not allowed.")
132 Если (mDenominator.mSign < 0)
134   Записывает в mNumerator.mSign значение -mNumerator.mSign
135   Записывает в mDenominator.mSign значение 1
137 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
138   Записывает в mValue значение (double)*this
```

<a id="sym-641228"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 142 · function

```
gte::BSRational::BSRational(BSNumber<UIntegerType> const & numerator,BSNumber<UIntegerType> const & denominator)
```

AST · строки 142–165

```
143 Инициализирует — : mNumerator(numerator), mDenominator(denominator)
147 Вызывает LogAssert(mDenominator.mSign != 0, "Division by zero not allowed.")
148 Если (mDenominator.mSign < 0)
150   Записывает в mNumerator.mSign значение -mNumerator.mSign
151   Записывает в mDenominator.mSign значение 1
158 Обновляет mNumerator.mBiasedExponent операцией -= с mDenominator.GetExponent()
159 Записывает в mDenominator.mBiasedExponent значение -(mDenominator.GetUInteger().GetNumBits() - 1)
162 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
163   Записывает в mValue значение (double)*this
```

<a id="sym-641229"></a>

## gte::BSRational::operator float

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 168 · function

```
gte::BSRational::operator float() const
```

Границы Ctags · строки 168–171

```
170 Возвращает Convert<uint32_t, float>()
```

<a id="sym-641230"></a>

## gte::BSRational::operator double

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 173 · function

```
gte::BSRational::operator double() const
```

Границы Ctags · строки 173–176

```
175 Возвращает Convert<uint64_t, double>()
```

<a id="sym-641231"></a>

## gte::BSRational::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 179 · function

```
BSRational & gte::BSRational::operator =(BSRational const & r)
```

Границы Ctags · строки 179–187

```
181 Записывает в mNumerator значение r.mNumerator
182 Записывает в mDenominator значение r.mDenominator
183 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
184   Записывает в mValue значение (double)*this
186 Возвращает *this
```

<a id="sym-641232"></a>

## gte::BSRational::BSRational

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 190 · function

```
gte::BSRational::BSRational(BSRational && r)
```

AST · строки 190–193

```
192 Записывает в *this значение std::move(r)
```

<a id="sym-641233"></a>

## gte::BSRational::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 195 · function

```
BSRational & gte::BSRational::operator =(BSRational && r)
```

Границы Ctags · строки 195–203

```
197 Записывает в mNumerator значение std::move(r.mNumerator)
198 Записывает в mDenominator значение std::move(r.mDenominator)
199 Ветка препроцессора — #if defined(GTE_BINARY_SCIENTIFIC_SHOW_DOUBLE)
200   Записывает в mValue значение (double)*this
202 Возвращает *this
```

<a id="sym-641234"></a>

## gte::BSRational::GetSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 206 · function

```
int gte::BSRational::GetSign() const
```

AST · строки 206–209

```
208 Возвращает mNumerator.GetSign() * mDenominator.GetSign()
```

<a id="sym-641235"></a>

## gte::BSRational::GetNumerator

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 211 · function

```
BSNumber<UIntegerType> const & gte::BSRational::GetNumerator() const
```

Границы Ctags · строки 211–214

```
213 Возвращает mNumerator
```

<a id="sym-641236"></a>

## gte::BSRational::GetDenominator

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 216 · function

```
BSNumber<UIntegerType> const & gte::BSRational::GetDenominator() const
```

Границы Ctags · строки 216–219

```
218 Возвращает mDenominator
```

<a id="sym-641237"></a>

## gte::BSRational::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 222 · function

```
bool gte::BSRational::operator ==(BSRational const & r) const
```

AST · строки 222–236

```
225 Если (mNumerator.mSign != r.mNumerator.mSign)
227   Возвращает false
229 Если (mNumerator.mSign == 0)
232   Возвращает true
235 Возвращает mNumerator * r.mDenominator == mDenominator * r.mNumerator
```

<a id="sym-641238"></a>

## gte::BSRational::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 238 · function

```
bool gte::BSRational::operator !=(BSRational const & r) const
```

AST · строки 238–241

```
240 Возвращает !operator==(r)
```

<a id="sym-641239"></a>

## gte::BSRational::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 243 · function

```
bool gte::BSRational::operator <(BSRational const & r) const
```

AST · строки 243–266

```
246 Если (mNumerator.mSign > 0)
248   Если (r.mNumerator.mSign <= 0)
250     Возвращает false
253 Иначе
253   Если (mNumerator.mSign == 0)
255     Возвращает r.mNumerator.mSign > 0
257   Иначе
257     Если (mNumerator.mSign < 0)
259       Если (r.mNumerator.mSign >= 0)
261         Возвращает true
265 Возвращает mNumerator * r.mDenominator < mDenominator * r.mNumerator
```

<a id="sym-641240"></a>

## gte::BSRational::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 268 · function

```
bool gte::BSRational::operator <=(BSRational const & r) const
```

AST с фрагментами · строки 268–271

```
270 Возвращает !r.operator<(*this)
```

<a id="sym-641241"></a>

## gte::BSRational::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 273 · function

```
bool gte::BSRational::operator >(BSRational const & r) const
```

AST с фрагментами · строки 273–276

```
275 Возвращает r.operator<(*this)
```

<a id="sym-641242"></a>

## gte::BSRational::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 278 · function

```
bool gte::BSRational::operator >=(BSRational const & r) const
```

AST · строки 278–281

```
280 Возвращает !operator<(r)
```

<a id="sym-641243"></a>

## gte::BSRational::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 284 · function

```
BSRational gte::BSRational::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 284–287

```
286 Возвращает *this
```

<a id="sym-641244"></a>

## gte::BSRational::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 289 · function

```
BSRational gte::BSRational::operator -() const
```

Возвращает результат BSRational с аргументами -mNumerator, mDenominator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает BSRational(-mNumerator, mDenominator)
```

<a id="sym-641245"></a>

## gte::BSRational::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 295 · function

```
BSRational gte::BSRational::operator +(BSRational const & r) const
```

AST · строки 295–311

```
297 Объявляет — BSNumber<UIntegerType> product0 = mNumerator * r.mDenominator;
298 Объявляет — BSNumber<UIntegerType> product1 = mDenominator * r.mNumerator;
299 Объявляет — BSNumber<UIntegerType> numerator = product0 + product1;
302 Если (numerator.mSign != 0)
304   Объявляет — BSNumber<UIntegerType> denominator = mDenominator * r.mDenominator;
305   Возвращает BSRational(numerator, denominator)
307 Иначе
309   Возвращает BSRational(0)
```

<a id="sym-641246"></a>

## gte::BSRational::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 313 · function

```
BSRational gte::BSRational::operator -(BSRational const & r) const
```

AST · строки 313–329

```
315 Объявляет — BSNumber<UIntegerType> product0 = mNumerator * r.mDenominator;
316 Объявляет — BSNumber<UIntegerType> product1 = mDenominator * r.mNumerator;
317 Объявляет — BSNumber<UIntegerType> numerator = product0 - product1;
320 Если (numerator.mSign != 0)
322   Объявляет — BSNumber<UIntegerType> denominator = mDenominator * r.mDenominator;
323   Возвращает BSRational(numerator, denominator)
325 Иначе
327   Возвращает BSRational(0)
```

<a id="sym-641247"></a>

## gte::BSRational::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 331 · function

```
BSRational gte::BSRational::operator *(BSRational const & r) const
```

AST · строки 331–345

```
333 Объявляет — BSNumber<UIntegerType> numerator = mNumerator * r.mNumerator;
336 Если (numerator.mSign != 0)
338   Объявляет — BSNumber<UIntegerType> denominator = mDenominator * r.mDenominator;
339   Возвращает BSRational(numerator, denominator)
341 Иначе
343   Возвращает BSRational(0)
```

<a id="sym-641248"></a>

## gte::BSRational::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 347 · function

```
BSRational gte::BSRational::operator /(BSRational const & r) const
```

AST · строки 347–368

```
349 Вызывает LogAssert(r.mNumerator.mSign != 0, "Division by zero not allowed.")
351 Объявляет — BSNumber<UIntegerType> numerator = mNumerator * r.mDenominator;
354 Если (numerator.mSign != 0)
356   Объявляет — BSNumber<UIntegerType> denominator = mDenominator * r.mNumerator;
357   Если (denominator.mSign < 0)
359     Записывает в numerator.mSign значение -numerator.mSign
360     Записывает в denominator.mSign значение 1
362   Возвращает BSRational(numerator, denominator)
364 Иначе
366   Возвращает BSRational(0)
```

<a id="sym-641249"></a>

## gte::BSRational::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 370 · function

```
BSRational & gte::BSRational::operator +=(BSRational const & r)
```

Границы Ctags · строки 370–374

```
372 Записывает в *this значение operator+(r)
373 Возвращает *this
```

<a id="sym-641250"></a>

## gte::BSRational::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 376 · function

```
BSRational & gte::BSRational::operator -=(BSRational const & r)
```

Границы Ctags · строки 376–380

```
378 Записывает в *this значение operator-(r)
379 Возвращает *this
```

<a id="sym-641251"></a>

## gte::BSRational::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 382 · function

```
BSRational & gte::BSRational::operator *=(BSRational const & r)
```

Границы Ctags · строки 382–386

```
384 Записывает в *this значение operator*(r)
385 Возвращает *this
```

<a id="sym-641252"></a>

## gte::BSRational::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 388 · function

```
BSRational & gte::BSRational::operator /=(BSRational const & r)
```

Границы Ctags · строки 388–392

```
390 Записывает в *this значение operator/(r)
391 Возвращает *this
```

<a id="sym-641253"></a>

## gte::BSRational::Write

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 397 · function

```
bool gte::BSRational::Write(std::ofstream & output) const
```

AST · строки 397–400

```
399 Возвращает mNumerator.Write(output) && mDenominator.Write(output)
```

<a id="sym-641254"></a>

## gte::BSRational::Read

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 402 · function

```
bool gte::BSRational::Read(std::ifstream & input)
```

AST · строки 402–405

```
404 Возвращает mNumerator.Read(input) && mDenominator.Read(input)
```

<a id="sym-641255"></a>

## gte::BSRational::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 411 · function

```
RealType gte::BSRational::Convert() const
```

AST · строки 411–495

```
413 Если (mNumerator.mSign == 0)
415   Возвращает (RealType)0
422 Объявляет — BSNumber<UIntegerType> n = mNumerator, d = mDenominator;
423 Объявляет — int32_t sign = n.mSign * d.mSign;
424 Записывает в n.mSign значение 1
425 Записывает в d.mSign значение 1
426 Объявляет — int32_t pmq = n.GetExponent() - d.GetExponent();
427 Записывает в n.mBiasedExponent значение 1 - n.GetUInteger().GetNumBits()
428 Записывает в d.mBiasedExponent значение 1 - d.GetUInteger().GetNumBits()
429 Если (BSNumber<UIntegerType>::LessThanIgnoreSign(n, d))
431   Операция — ++n.mBiasedExponent
432   Операция — --pmq
441 Объявляет — BSNumber<UIntegerType> one(1), two(2);
442 Объявляет — int const imax = std::numeric_limits<RealType>::digits - 1;
443 Объявляет — UIntType w = 0;
444 Объявляет — UIntType mask = ((UIntType)1 << imax);
445 Цикл — for (int i = imax; i >= 0; --i, mask >>= 1)
447   Если (BSNumber<UIntegerType>::LessThanIgnoreSign(n, d))
449     Записывает в n значение two * n
451   Иначе
453     Записывает в n значение two * (n - d)
454     Обновляет w операцией |= с mask
466 Записывает в n значение n - d
467 Если (n.mSign > 0 || (n.mSign == 0 && (w & 1) == 1))
469   Операция — ++w
472 Если (w > 0)
476   Объявляет — int32_t trailing = GetTrailingBit(w);
477   Обновляет w операцией >>= с trailing
478   Обновляет pmq операцией += с trailing
482   Объявляет — BSNumber<UIntegerType> result(w);
483   Записывает в result.mBiasedExponent значение pmq - imax
484   Объявляет — RealType converted = (RealType)result;
485   Если (sign < 0)
487     Записывает в converted значение -converted
489   Возвращает converted
491 Иначе
493   Возвращает (RealType)0
```

<a id="sym-641256"></a>

## std::abs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 517 · function

```
gte::BSRational<UIntegerType> std::abs(gte::BSRational<UIntegerType> const & x)
```

AST · строки 517–520

```
519 Возвращает (x.GetSign() >= 0 ? x : -x)
```

<a id="sym-641257"></a>

## std::acos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 523 · function

```
gte::BSRational<UIntegerType> std::acos(gte::BSRational<UIntegerType> const & x)
```

AST · строки 523–526

```
525 Возвращает (gte::BSRational<UIntegerType>)std::acos((double)x)
```

<a id="sym-641258"></a>

## std::acosh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 529 · function

```
gte::BSRational<UIntegerType> std::acosh(gte::BSRational<UIntegerType> const & x)
```

AST · строки 529–532

```
531 Возвращает (gte::BSRational<UIntegerType>)std::acosh((double)x)
```

<a id="sym-641259"></a>

## std::asin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 535 · function

```
gte::BSRational<UIntegerType> std::asin(gte::BSRational<UIntegerType> const & x)
```

AST · строки 535–538

```
537 Возвращает (gte::BSRational<UIntegerType>)std::asin((double)x)
```

<a id="sym-641260"></a>

## std::asinh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 541 · function

```
gte::BSRational<UIntegerType> std::asinh(gte::BSRational<UIntegerType> const & x)
```

AST · строки 541–544

```
543 Возвращает (gte::BSRational<UIntegerType>)std::asinh((double)x)
```

<a id="sym-641261"></a>

## std::atan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 547 · function

```
gte::BSRational<UIntegerType> std::atan(gte::BSRational<UIntegerType> const & x)
```

AST · строки 547–550

```
549 Возвращает (gte::BSRational<UIntegerType>)std::atan((double)x)
```

<a id="sym-641262"></a>

## std::atanh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 553 · function

```
gte::BSRational<UIntegerType> std::atanh(gte::BSRational<UIntegerType> const & x)
```

AST · строки 553–556

```
555 Возвращает (gte::BSRational<UIntegerType>)std::atanh((double)x)
```

<a id="sym-641263"></a>

## std::atan2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 559 · function

```
gte::BSRational<UIntegerType> std::atan2(gte::BSRational<UIntegerType> const & y,gte::BSRational<UIntegerType> const & x)
```

AST · строки 559–562

```
561 Возвращает (gte::BSRational<UIntegerType>)std::atan2((double)y, (double)x)
```

<a id="sym-641264"></a>

## std::ceil

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 565 · function

```
gte::BSRational<UIntegerType> std::ceil(gte::BSRational<UIntegerType> const & x)
```

AST · строки 565–568

```
567 Возвращает (gte::BSRational<UIntegerType>)std::ceil((double)x)
```

<a id="sym-641265"></a>

## std::cos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 571 · function

```
gte::BSRational<UIntegerType> std::cos(gte::BSRational<UIntegerType> const & x)
```

AST · строки 571–574

```
573 Возвращает (gte::BSRational<UIntegerType>)std::cos((double)x)
```

<a id="sym-641266"></a>

## std::cosh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 577 · function

```
gte::BSRational<UIntegerType> std::cosh(gte::BSRational<UIntegerType> const & x)
```

AST · строки 577–580

```
579 Возвращает (gte::BSRational<UIntegerType>)std::cosh((double)x)
```

<a id="sym-641267"></a>

## std::exp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 583 · function

```
gte::BSRational<UIntegerType> std::exp(gte::BSRational<UIntegerType> const & x)
```

AST · строки 583–586

```
585 Возвращает (gte::BSRational<UIntegerType>)std::exp((double)x)
```

<a id="sym-641268"></a>

## std::exp2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 589 · function

```
gte::BSRational<UIntegerType> std::exp2(gte::BSRational<UIntegerType> const & x)
```

AST · строки 589–592

```
591 Возвращает (gte::BSRational<UIntegerType>)std::exp2((double)x)
```

<a id="sym-641269"></a>

## std::floor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 595 · function

```
gte::BSRational<UIntegerType> std::floor(gte::BSRational<UIntegerType> const & x)
```

AST · строки 595–598

```
597 Возвращает (gte::BSRational<UIntegerType>)std::floor((double)x)
```

<a id="sym-641270"></a>

## std::fmod

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 601 · function

```
gte::BSRational<UIntegerType> std::fmod(gte::BSRational<UIntegerType> const & x,gte::BSRational<UIntegerType> const & y)
```

AST · строки 601–604

```
603 Возвращает (gte::BSRational<UIntegerType>)std::fmod((double)x, (double)y)
```

<a id="sym-641271"></a>

## std::frexp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 607 · function

```
gte::BSRational<UIntegerType> std::frexp(gte::BSRational<UIntegerType> const & x,int * exponent)
```

AST · строки 607–610

```
609 Возвращает (gte::BSRational<UIntegerType>)std::frexp((double)x, exponent)
```

<a id="sym-641272"></a>

## std::ldexp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 613 · function

```
gte::BSRational<UIntegerType> std::ldexp(gte::BSRational<UIntegerType> const & x,int exponent)
```

AST · строки 613–616

```
615 Возвращает (gte::BSRational<UIntegerType>)std::ldexp((double)x, exponent)
```

<a id="sym-641273"></a>

## std::log

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 619 · function

```
gte::BSRational<UIntegerType> std::log(gte::BSRational<UIntegerType> const & x)
```

AST · строки 619–622

```
621 Возвращает (gte::BSRational<UIntegerType>)std::log((double)x)
```

<a id="sym-641274"></a>

## std::log2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 625 · function

```
gte::BSRational<UIntegerType> std::log2(gte::BSRational<UIntegerType> const & x)
```

AST · строки 625–628

```
627 Возвращает (gte::BSRational<UIntegerType>)std::log2((double)x)
```

<a id="sym-641275"></a>

## std::log10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 631 · function

```
gte::BSRational<UIntegerType> std::log10(gte::BSRational<UIntegerType> const & x)
```

AST · строки 631–634

```
633 Возвращает (gte::BSRational<UIntegerType>)std::log10((double)x)
```

<a id="sym-641276"></a>

## std::pow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 637 · function

```
gte::BSRational<UIntegerType> std::pow(gte::BSRational<UIntegerType> const & x,gte::BSRational<UIntegerType> const & y)
```

AST · строки 637–640

```
639 Возвращает (gte::BSRational<UIntegerType>)std::pow((double)x, (double)y)
```

<a id="sym-641277"></a>

## std::sin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 643 · function

```
gte::BSRational<UIntegerType> std::sin(gte::BSRational<UIntegerType> const & x)
```

AST · строки 643–646

```
645 Возвращает (gte::BSRational<UIntegerType>)std::sin((double)x)
```

<a id="sym-641278"></a>

## std::sinh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 649 · function

```
gte::BSRational<UIntegerType> std::sinh(gte::BSRational<UIntegerType> const & x)
```

AST · строки 649–652

```
651 Возвращает (gte::BSRational<UIntegerType>)std::sinh((double)x)
```

<a id="sym-641279"></a>

## std::sqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 655 · function

```
gte::BSRational<UIntegerType> std::sqrt(gte::BSRational<UIntegerType> const & x)
```

AST · строки 655–658

```
657 Возвращает (gte::BSRational<UIntegerType>)std::sqrt((double)x)
```

<a id="sym-641280"></a>

## std::tan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 661 · function

```
gte::BSRational<UIntegerType> std::tan(gte::BSRational<UIntegerType> const & x)
```

AST · строки 661–664

```
663 Возвращает (gte::BSRational<UIntegerType>)std::tan((double)x)
```

<a id="sym-641281"></a>

## std::tanh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 667 · function

```
gte::BSRational<UIntegerType> std::tanh(gte::BSRational<UIntegerType> const & x)
```

AST · строки 667–670

```
669 Возвращает (gte::BSRational<UIntegerType>)std::tanh((double)x)
```

<a id="sym-641282"></a>

## gte::atandivpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 676 · function

```
BSRational<UIntegerType> gte::atandivpi(BSRational<UIntegerType> const & x)
```

AST · строки 676–679

```
678 Возвращает (BSRational<UIntegerType>)atandivpi((double)x)
```

<a id="sym-641283"></a>

## gte::atan2divpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 682 · function

```
BSRational<UIntegerType> gte::atan2divpi(BSRational<UIntegerType> const & y,BSRational<UIntegerType> const & x)
```

AST · строки 682–685

```
684 Возвращает (BSRational<UIntegerType>)atan2divpi((double)y, (double)x)
```

<a id="sym-641284"></a>

## gte::clamp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 688 · function

```
BSRational<UIntegerType> gte::clamp(BSRational<UIntegerType> const & x,BSRational<UIntegerType> const & xmin,BSRational<UIntegerType> const & xmax)
```

AST · строки 688–691

```
690 Возвращает (BSRational<UIntegerType>)clamp((double)x, (double)xmin, (double)xmax)
```

<a id="sym-641285"></a>

## gte::cospi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 694 · function

```
BSRational<UIntegerType> gte::cospi(BSRational<UIntegerType> const & x)
```

AST · строки 694–697

```
696 Возвращает (BSRational<UIntegerType>)cospi((double)x)
```

<a id="sym-641286"></a>

## gte::exp10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 700 · function

```
BSRational<UIntegerType> gte::exp10(BSRational<UIntegerType> const & x)
```

AST · строки 700–703

```
702 Возвращает (BSRational<UIntegerType>)exp10((double)x)
```

<a id="sym-641287"></a>

## gte::invsqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 706 · function

```
BSRational<UIntegerType> gte::invsqrt(BSRational<UIntegerType> const & x)
```

AST · строки 706–709

```
708 Возвращает (BSRational<UIntegerType>)invsqrt((double)x)
```

<a id="sym-641288"></a>

## gte::isign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 712 · function

```
int gte::isign(BSRational<UIntegerType> const & x)
```

AST · строки 712–715

```
714 Возвращает isign((double)x)
```

<a id="sym-641289"></a>

## gte::saturate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 718 · function

```
BSRational<UIntegerType> gte::saturate(BSRational<UIntegerType> const & x)
```

AST · строки 718–721

```
720 Возвращает (BSRational<UIntegerType>)saturate((double)x)
```

<a id="sym-641290"></a>

## gte::sign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 724 · function

```
BSRational<UIntegerType> gte::sign(BSRational<UIntegerType> const & x)
```

AST · строки 724–727

```
726 Возвращает (BSRational<UIntegerType>)sign((double)x)
```

<a id="sym-641291"></a>

## gte::sinpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 730 · function

```
BSRational<UIntegerType> gte::sinpi(BSRational<UIntegerType> const & x)
```

AST · строки 730–733

```
732 Возвращает (BSRational<UIntegerType>)sinpi((double)x)
```

<a id="sym-641292"></a>

## gte::sqr

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSRational.h, строка 736 · function

```
BSRational<UIntegerType> gte::sqr(BSRational<UIntegerType> const & x)
```

AST · строки 736–739

```
738 Возвращает (BSRational<UIntegerType>)sqr((double)x)
```

<a id="sym-641293"></a>

## gte::BSplineCurve::BSplineCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 28 · prototype

```
gte::BSplineCurve::BSplineCurve(BasisFunctionInput<Real> const & input,Vector<N,Real> const * controls)
```

[Разбор связанной реализации](symbols-0642.md#sym-641302)

Комментарий исходника

```
Construction.  If the input controls is non-null, a copy is made of
the controls.  To defer setting the control points, pass a null pointer
and later access the control points via GetControls() or SetControl()
member functions.  The domain is t in [t[d],t[n]], where t[d] and t[n]
are knots with d the degree and n the number of control points.  To
validate construction, create an object as shown:
BSplineCurve<N, Real> curve(parameters);
if (!curve) { <constructor failed, handle accordingly>; }
```

<a id="sym-641294"></a>

## gte::BSplineCurve::GetBasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 32 · prototype

```
BasisFunction<Real> const & gte::BSplineCurve::GetBasisFunction() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641303)

Комментарий исходника

```
Member access.
```

<a id="sym-641295"></a>

## gte::BSplineCurve::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 33 · prototype

```
int gte::BSplineCurve::GetNumControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641304)

<a id="sym-641296"></a>

## gte::BSplineCurve::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 34 · prototype

```
Vector<N,Real> const * gte::BSplineCurve::GetControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641305)

<a id="sym-641297"></a>

## gte::BSplineCurve::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 35 · prototype

```
Vector<N,Real> * gte::BSplineCurve::GetControls()
```

[Разбор связанной реализации](symbols-0642.md#sym-641306)

<a id="sym-641298"></a>

## gte::BSplineCurve::SetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 36 · prototype

```
void gte::BSplineCurve::SetControl(int i,Vector<N,Real> const & control)
```

[Разбор связанной реализации](symbols-0642.md#sym-641307)

<a id="sym-641299"></a>

## gte::BSplineCurve::GetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 37 · prototype

```
Vector<N,Real> const & gte::BSplineCurve::GetControl(int i) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641308)

<a id="sym-641300"></a>

## gte::BSplineCurve::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 45 · prototype

```
void gte::BSplineCurve::Evaluate(Real t,unsigned int maxOrder,Vector<N,Real> values[4]) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641309)

Комментарий исходника

```
Evaluation of the curve.  The function supports derivative calculation
through order 3; that is, maxOrder <= 3 is required.  If you want
only the position, pass in maxOrder of 0.  If you want the position and
first derivative, pass in maxOrder of 1, and so on.  The output
'values' are ordered as: position, first derivative, second derivative,
third derivative.
```

<a id="sym-641301"></a>

## gte::BSplineCurve::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 50 · prototype

```
Vector<N,Real> gte::BSplineCurve::Compute(unsigned int order,int imin,int imax) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641310)

Комментарий исходника

```
Support for Evaluate(...).
```

<a id="sym-641302"></a>

## gte::BSplineCurve::BSplineCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 58 · function

```
gte::BSplineCurve::BSplineCurve(BasisFunctionInput<Real> const & input,Vector<N,Real> const * controls)
```

AST · строки 58–88

```
60 Инициализирует — : ParametricCurve<N, Real>((Real)0, (Real)1), mBasisFunction(input)
64 Если (!mBasisFunction)
68   Завершает вызов без значения
72 Записывает в this->mTime.front() значение mBasisFunction.GetMinDomain()
73 Записывает в this->mTime.back() значение mBasisFunction.GetMaxDomain()
77 Вызывает mControls.resize(input.numControls)
78 Если (controls)
80   Вызывает std::copy(controls, controls + input.numControls, mControls.begin())
82 Иначе
84   Объявляет — Vector<N, Real> zero{ (Real)0 };
85   Вызывает std::fill(mControls.begin(), mControls.end(), zero)
87 Записывает в this->mConstructed значение true
```

<a id="sym-641303"></a>

## gte::BSplineCurve::GetBasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 91 · function

```
BasisFunction<Real> const & gte::BSplineCurve::GetBasisFunction() const
```

Границы Ctags · строки 91–94

```
93 Возвращает mBasisFunction
```

<a id="sym-641304"></a>

## gte::BSplineCurve::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 97 · function

```
int gte::BSplineCurve::GetNumControls() const
```

AST · строки 97–100

```
99 Возвращает static_cast<int>(mControls.size())
```

<a id="sym-641305"></a>

## gte::BSplineCurve::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 103 · function

```
Vector<N,Real> const * gte::BSplineCurve::GetControls() const
```

Возвращает результат mControls.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает mControls.data()
```

<a id="sym-641306"></a>

## gte::BSplineCurve::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 109 · function

```
Vector<N,Real> * gte::BSplineCurve::GetControls()
```

Возвращает результат mControls.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает mControls.data()
```

<a id="sym-641307"></a>

## gte::BSplineCurve::SetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 115 · function

```
void gte::BSplineCurve::SetControl(int i,Vector<N,Real> const & control)
```

AST · строки 115–121

```
117 Если (0 <= i && i < GetNumControls())
119   Записывает в mControls[i] значение control
```

<a id="sym-641308"></a>

## gte::BSplineCurve::GetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 124 · function

```
Vector<N,Real> const & gte::BSplineCurve::GetControl(int i) const
```

Границы Ctags · строки 124–134

```
126 Если (0 <= i && i < GetNumControls())
128   Возвращает mControls[i]
130 Иначе
132   Возвращает mControls[0]
```

<a id="sym-641309"></a>

## gte::BSplineCurve::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 137 · function

```
void gte::BSplineCurve::Evaluate(Real t,unsigned int maxOrder,Vector<N,Real> values[4]) const
```

AST · строки 137–173

```
140 Если (!this->mConstructed)
143   Цикл — for (unsigned int order = 0; order < 4; ++order)
145     Вызывает values[order].MakeZero()
147   Завершает вызов без значения
150 Объявляет — int imin, imax;
151 Вызывает mBasisFunction.Evaluate(t, maxOrder, imin, imax)
154 Записывает в values[0] значение Compute(0, imin, imax)
155 Если (maxOrder >= 1)
158   Записывает в values[1] значение Compute(1, imin, imax)
159   Если (maxOrder >= 2)
162     Записывает в values[2] значение Compute(2, imin, imax)
163     Если (maxOrder == 3)
165       Записывает в values[3] значение Compute(3, imin, imax)
167     Иначе
169       Вызывает values[3].MakeZero()
```

<a id="sym-641310"></a>

## gte::BSplineCurve::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurve.h, строка 176 · function

```
Vector<N,Real> gte::BSplineCurve::Compute(unsigned int order,int imin,int imax) const
```

AST · строки 176–193

```
183 Объявляет — int numControls = GetNumControls();
184 Объявляет — Vector<N, Real> result;
185 Вызывает result.MakeZero()
186 Цикл — for (int i = imin; i <= imax; ++i)
188   Объявляет — Real tmp = mBasisFunction.GetValue(order, i);
189   Объявляет — int j = (i >= numControls ? i - numControls : i);
190   Обновляет result операцией += с tmp * mControls[j]
192 Возвращает result
```

<a id="sym-641311"></a>

## gte::BSplineCurveFit::BSplineCurveFit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 24 · prototype

```
gte::BSplineCurveFit::BSplineCurveFit(int dimension,int numSamples,Real const * sampleData,int degree,int numControls)
```

[Разбор связанной реализации](symbols-0642.md#sym-641320)

Комментарий исходника

```
Construction.  The preconditions for calling the constructor are
1 <= degree && degree < numControls <= numSamples
The samples points are contiguous blocks of 'dimension' real values
stored in sampleData.
```

<a id="sym-641312"></a>

## gte::BSplineCurveFit::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 28 · prototype

```
int gte::BSplineCurveFit::GetDimension() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641321)

Комментарий исходника

```
Access to input sample information.
```

<a id="sym-641313"></a>

## gte::BSplineCurveFit::GetNumSamples

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 29 · prototype

```
int gte::BSplineCurveFit::GetNumSamples() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641322)

<a id="sym-641314"></a>

## gte::BSplineCurveFit::GetSampleData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 30 · prototype

```
Real const * gte::BSplineCurveFit::GetSampleData() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641323)

<a id="sym-641315"></a>

## gte::BSplineCurveFit::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 33 · prototype

```
int gte::BSplineCurveFit::GetDegree() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641324)

Комментарий исходника

```
Access to output control point and curve information.
```

<a id="sym-641316"></a>

## gte::BSplineCurveFit::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 34 · prototype

```
int gte::BSplineCurveFit::GetNumControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641325)

<a id="sym-641317"></a>

## gte::BSplineCurveFit::GetControlData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 35 · prototype

```
Real const * gte::BSplineCurveFit::GetControlData() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641326)

<a id="sym-641318"></a>

## gte::BSplineCurveFit::GetBasis

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 36 · prototype

```
BasisFunction<Real> const & gte::BSplineCurveFit::GetBasis() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641327)

<a id="sym-641319"></a>

## gte::BSplineCurveFit::GetPosition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 41 · prototype

```
void gte::BSplineCurveFit::GetPosition(Real t,Real * position) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641328)

Комментарий исходника

```
Evaluation of the B-spline curve.  It is defined for 0 <= t <= 1.  If a
t-value is outside [0,1], an open spline clamps it to [0,1].  The
caller must ensure that position[] has at least 'dimension' elements.
```

<a id="sym-641320"></a>

## gte::BSplineCurveFit::BSplineCurveFit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 58 · function

```
gte::BSplineCurveFit::BSplineCurveFit(int dimension,int numSamples,Real const * sampleData,int degree,int numControls)
```

AST · строки 58–189

```
60 Инициализирует — : mDimension(dimension), mNumSamples(numSamples), mSampleData(sampleData), mDegree(degree), mNumControls(numControls), mControlData(dimension * numControls)
68 Вызывает LogAssert(dimension >= 1, "Invalid dimension.")
69 Вызывает LogAssert(1 <= degree && degree < numControls, "Invalid degree.")
70 Вызывает LogAssert(sampleData, "Invalid sample data.")
71 Вызывает LogAssert(numControls <= numSamples, "Invalid number of controls.")
73 Объявляет — BasisFunctionInput<Real> input;
74 Записывает в input.numControls значение numControls
75 Записывает в input.degree значение degree
76 Записывает в input.uniform значение true
77 Записывает в input.periodic значение false
78 Записывает в input.numUniqueKnots значение numControls - degree + 1
79 Вызывает input.uniqueKnots.resize(input.numUniqueKnots)
80 Записывает в input.uniqueKnots[0].t значение (Real)0
81 Записывает в input.uniqueKnots[0].multiplicity значение degree + 1
82 Объявляет — int last = input.numUniqueKnots - 1;
83 Объявляет — Real factor = ((Real)1) / (Real)last;
84 Цикл — for (int i = 1; i < last; ++i)
86   Записывает в input.uniqueKnots[i].t значение factor * (Real)i
87   Записывает в input.uniqueKnots[i].multiplicity значение 1
89 Записывает в input.uniqueKnots[last].t значение (Real)1
90 Записывает в input.uniqueKnots[last].multiplicity значение degree + 1
91 Вызывает mBasis.Create(input)
97 Объявляет — Real tMultiplier = ((Real)1) / (Real)(mNumSamples - 1);
98 Объявляет — Real t;
99 Объявляет — int i0, i1, i2, imin, imax, j;
102 Объявляет — int degp1 = mDegree + 1;
103 Объявляет — int numBands = (mNumControls > degp1 ? degp1 : mDegree);
104 Объявляет — BandedMatrix<Real> ATAMat(mNumControls, numBands, numBands);
105 Цикл — for (i0 = 0; i0 < mNumControls; ++i0)
107   Цикл — for (i1 = 0; i1 < i0; ++i1)
109     Записывает в ATAMat(i0, i1) значение ATAMat(i1, i0)
112   Объявляет — int i1Max = i0 + mDegree;
113   Если (i1Max >= mNumControls)
115     Записывает в i1Max значение mNumControls - 1
118   Цикл — for (i1 = i0; i1 <= i1Max; ++i1)
120     Объявляет — Real value = (Real)0;
121     Цикл — for (i2 = 0; i2 < mNumSamples; ++i2)
123       Записывает в t значение tMultiplier * (Real)i2
124       Вызывает mBasis.Evaluate(t, 0, imin, imax)
125       Если (imin <= i0 && i0 <= imax && imin <= i1 && i1 <= imax)
127         Объявляет — Real b0 = mBasis.GetValue(0, i0);
128         Объявляет — Real b1 = mBasis.GetValue(0, i1);
129         Обновляет value операцией += с b0 * b1
132     Записывает в ATAMat(i0, i1) значение value
137 Объявляет — Array2<Real> ATMat(mNumSamples, mNumControls);
138 Вызывает memset(ATMat[0], 0, mNumControls * mNumSamples * sizeof(Real))
139 Цикл — for (i0 = 0; i0 < mNumControls; ++i0)
141   Цикл — for (i1 = 0; i1 < mNumSamples; ++i1)
143     Записывает в t значение tMultiplier * (Real)i1
144     Вызывает mBasis.Evaluate(t, 0, imin, imax)
145     Если (imin <= i0 && i0 <= imax)
147       Записывает в ATMat[i0][i1] значение mBasis.GetValue(0, i0)
154 Объявляет — bool solved = ATAMat.template SolveSystem<true>(ATMat[0], mNumSamples);
155 Вызывает LogAssert(solved, "Failed to solve linear system.")
156 Операция — (void)solved
160 Вызывает std::fill(mControlData.begin(), mControlData.end(), (Real)0)
161 Цикл — for (i0 = 0; i0 < mNumControls; ++i0)
163   Объявляет — Real* Q = &mControlData[i0 * mDimension];
164   Цикл — for (i1 = 0; i1 < mNumSamples; ++i1)
166     Объявляет — Real const* P = mSampleData + i1 * mDimension;
167     Объявляет — Real xValue = ATMat[i0][i1];
168     Цикл — for (j = 0; j < mDimension; ++j)
170       Обновляет Q[j] операцией += с xValue*P[j]
180 Объявляет — Real* cEnd0 = &mControlData[0];
181 Объявляет — Real const* sEnd0 = mSampleData;
182 Объявляет — Real* cEnd1 = &mControlData[mDimension * (mNumControls - 1)];
183 Объявляет — Real const* sEnd1 = &mSampleData[mDimension * (mNumSamples - 1)];
184 Цикл — for (j = 0; j < mDimension; ++j)
186   Записывает в *cEnd0++ значение *sEnd0++
187   Записывает в *cEnd1++ значение *sEnd1++
```

<a id="sym-641321"></a>

## gte::BSplineCurveFit::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 192 · function

```
int gte::BSplineCurveFit::GetDimension() const
```

AST · строки 192–195

```
194 Возвращает mDimension
```

<a id="sym-641322"></a>

## gte::BSplineCurveFit::GetNumSamples

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 198 · function

```
int gte::BSplineCurveFit::GetNumSamples() const
```

AST · строки 198–201

```
200 Возвращает mNumSamples
```

<a id="sym-641323"></a>

## gte::BSplineCurveFit::GetSampleData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 204 · function

```
Real const * gte::BSplineCurveFit::GetSampleData() const
```

AST · строки 204–207

```
206 Возвращает mSampleData
```

<a id="sym-641324"></a>

## gte::BSplineCurveFit::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 210 · function

```
int gte::BSplineCurveFit::GetDegree() const
```

AST · строки 210–213

```
212 Возвращает mDegree
```

<a id="sym-641325"></a>

## gte::BSplineCurveFit::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 216 · function

```
int gte::BSplineCurveFit::GetNumControls() const
```

AST · строки 216–219

```
218 Возвращает mNumControls
```

<a id="sym-641326"></a>

## gte::BSplineCurveFit::GetControlData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 222 · function

```
Real const * gte::BSplineCurveFit::GetControlData() const
```

AST · строки 222–225

```
224 Возвращает &mControlData[0]
```

<a id="sym-641327"></a>

## gte::BSplineCurveFit::GetBasis

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 228 · function

```
BasisFunction<Real> const & gte::BSplineCurveFit::GetBasis() const
```

Границы Ctags · строки 228–231

```
230 Возвращает mBasis
```

<a id="sym-641328"></a>

## gte::BSplineCurveFit::GetPosition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineCurveFit.h, строка 234 · function

```
void gte::BSplineCurveFit::GetPosition(Real t,Real * position) const
```

AST · строки 234–254

```
236 Объявляет — int imin, imax;
237 Вызывает mBasis.Evaluate(t, 0, imin, imax)
239 Объявляет — Real const* source = &mControlData[mDimension * imin];
240 Объявляет — Real basisValue = mBasis.GetValue(0, imin);
241 Цикл — for (int j = 0; j < mDimension; ++j)
243   Записывает в position[j] значение basisValue * (*source++)
246 Цикл — for (int i = imin + 1; i <= imax; ++i)
248   Записывает в basisValue значение mBasis.GetValue(0, i)
249   Цикл — for (int j = 0; j < mDimension; ++j)
251     Обновляет position[j] операцией += с basisValue * (*source++)
```

<a id="sym-641329"></a>

## gte::BSplineSurface::BSplineSurface

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 29 · prototype

```
gte::BSplineSurface::BSplineSurface(BasisFunctionInput<Real> const input[2],Vector<N,Real> const * controls)
```

[Разбор связанной реализации](symbols-0642.md#sym-641338)

Комментарий исходника

```
Construction.  If the input controls is non-null, a copy is made of
the controls.  To defer setting the control points, pass a null pointer
and later access the control points via GetControls() or SetControl()
member functions.  The input 'controls' must be stored in row-major
order, control[i0 + numControls0*i1].  As a 2D array, this corresponds
to control2D[i1][i0].  To validate construction, create an object as
shown:
BSplineSurface<N,Real> surface(parameters);
if (!surface) { <constructor failed, handle accordingly>; }
```

<a id="sym-641330"></a>

## gte::BSplineSurface::GetBasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 33 · prototype

```
BasisFunction<Real> const & gte::BSplineSurface::GetBasisFunction(int dim) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641339)

Комментарий исходника

```
Member access.  The index 'dim' must be in {0,1}.
```

<a id="sym-641331"></a>

## gte::BSplineSurface::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 34 · prototype

```
int gte::BSplineSurface::GetNumControls(int dim) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641340)

<a id="sym-641332"></a>

## gte::BSplineSurface::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 35 · prototype

```
Vector<N,Real> * gte::BSplineSurface::GetControls()
```

[Разбор связанной реализации](symbols-0642.md#sym-641342)

<a id="sym-641333"></a>

## gte::BSplineSurface::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 36 · prototype

```
Vector<N,Real> const * gte::BSplineSurface::GetControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641341)

<a id="sym-641334"></a>

## gte::BSplineSurface::SetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 37 · prototype

```
void gte::BSplineSurface::SetControl(int i0,int i1,Vector<N,Real> const & control)
```

[Разбор связанной реализации](symbols-0642.md#sym-641343)

<a id="sym-641335"></a>

## gte::BSplineSurface::GetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 38 · prototype

```
Vector<N,Real> const & gte::BSplineSurface::GetControl(int i0,int i1) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641344)

<a id="sym-641336"></a>

## gte::BSplineSurface::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 46 · prototype

```
void gte::BSplineSurface::Evaluate(Real u,Real v,unsigned int maxOrder,Vector<N,Real> values[6]) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641345)

Комментарий исходника

```
Evaluation of the surface.  The function supports derivative
calculation through order 2; that is, maxOrder <= 2 is required.  If
you want only the position, pass in maxOrder of 0.  If you want the
position and first-order derivatives, pass in maxOrder of 1, and so on.
The output 'values' are ordered as: position X; first-order derivatives
dX/du, dX/dv; second-order derivatives d2X/du2, d2X/dudv, d2X/dv2.
```

<a id="sym-641337"></a>

## gte::BSplineSurface::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 51 · prototype

```
Vector<N,Real> gte::BSplineSurface::Compute(unsigned int uOrder,unsigned int vOrder,int iumin,int iumax,int ivmin,int ivmax) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641346)

Комментарий исходника

```
Support for Evaluate(...).
```

<a id="sym-641338"></a>

## gte::BSplineSurface::BSplineSurface

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 61 · function

```
gte::BSplineSurface::BSplineSurface(BasisFunctionInput<Real> const input[2],Vector<N,Real> const * controls)
```

AST · строки 61–98

```
63 Инициализирует — : ParametricSurface<N, Real>((Real)0, (Real)1, (Real)0, (Real)1, true)
66 Цикл — for (int i = 0; i < 2; ++i)
68   Записывает в mNumControls[i] значение input[i].numControls
69   Вызывает mBasisFunction[i].Create(input[i])
70   Если (!mBasisFunction[i])
74     Завершает вызов без значения
79 Записывает в this->mUMin значение mBasisFunction[0].GetMinDomain()
80 Записывает в this->mUMax значение mBasisFunction[0].GetMaxDomain()
81 Записывает в this->mVMin значение mBasisFunction[1].GetMinDomain()
82 Записывает в this->mVMax значение mBasisFunction[1].GetMaxDomain()
86 Объявляет — int numControls = mNumControls[0] * mNumControls[1];
87 Вызывает mControls.resize(numControls)
88 Если (controls)
90   Вызывает std::copy(controls, controls + numControls, mControls.begin())
92 Иначе
94   Объявляет — Vector<N, Real> zero{ (Real)0 };
95   Вызывает std::fill(mControls.begin(), mControls.end(), zero)
97 Записывает в this->mConstructed значение true
```

<a id="sym-641339"></a>

## gte::BSplineSurface::GetBasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 101 · function

```
BasisFunction<Real> const & gte::BSplineSurface::GetBasisFunction(int dim) const
```

Возвращает результат индексирования mBasisFunction значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mBasisFunction.

Границы Ctags · строки 101–104

```
103 Возвращает mBasisFunction[dim]
```

<a id="sym-641340"></a>

## gte::BSplineSurface::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 107 · function

```
int gte::BSplineSurface::GetNumControls(int dim) const
```

Возвращает результат индексирования mNumControls значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mNumControls.

AST · строки 107–110

```
109 Возвращает mNumControls[dim]
```

<a id="sym-641341"></a>

## gte::BSplineSurface::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 113 · function

```
Vector<N,Real> const * gte::BSplineSurface::GetControls() const
```

Возвращает результат mControls.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает mControls.data()
```

<a id="sym-641342"></a>

## gte::BSplineSurface::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 119 · function

```
Vector<N,Real> * gte::BSplineSurface::GetControls()
```

Возвращает результат mControls.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает mControls.data()
```

<a id="sym-641343"></a>

## gte::BSplineSurface::SetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 125 · function

```
void gte::BSplineSurface::SetControl(int i0,int i1,Vector<N,Real> const & control)
```

AST · строки 125–132

```
127 Если (0 <= i0 && i0 < GetNumControls(0) && 0 <= i1 && i1 < GetNumControls(1))
130   Записывает в mControls[i0 + mNumControls[0] * i1] значение control
```

<a id="sym-641344"></a>

## gte::BSplineSurface::GetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 135 · function

```
Vector<N,Real> const & gte::BSplineSurface::GetControl(int i0,int i1) const
```

Границы Ctags · строки 135–145

```
137 Если (0 <= i0 && i0 < GetNumControls(0) && 0 <= i1 && i1 < GetNumControls(1))
139   Возвращает mControls[i0 + mNumControls[0] * i1]
141 Иначе
143   Возвращает mControls[0]
```

<a id="sym-641345"></a>

## gte::BSplineSurface::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 148 · function

```
void gte::BSplineSurface::Evaluate(Real u,Real v,unsigned int maxOrder,Vector<N,Real> values[6]) const
```

AST · строки 148–180

```
151 Если (!this->mConstructed)
154   Цикл — for (int i = 0; i < 6; ++i)
156     Вызывает values[i].MakeZero()
158   Завершает вызов без значения
161 Объявляет — int iumin, iumax, ivmin, ivmax;
162 Вызывает mBasisFunction[0].Evaluate(u, maxOrder, iumin, iumax)
163 Вызывает mBasisFunction[1].Evaluate(v, maxOrder, ivmin, ivmax)
166 Записывает в values[0] значение Compute(0, 0, iumin, iumax, ivmin, ivmax)
167 Если (maxOrder >= 1)
170   Записывает в values[1] значение Compute(1, 0, iumin, iumax, ivmin, ivmax)
171   Записывает в values[2] значение Compute(0, 1, iumin, iumax, ivmin, ivmax)
172   Если (maxOrder >= 2)
175     Записывает в values[3] значение Compute(2, 0, iumin, iumax, ivmin, ivmax)
176     Записывает в values[4] значение Compute(1, 1, iumin, iumax, ivmin, ivmax)
177     Записывает в values[5] значение Compute(0, 2, iumin, iumax, ivmin, ivmax)
```

<a id="sym-641346"></a>

## gte::BSplineSurface::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurface.h, строка 183 · function

```
Vector<N,Real> gte::BSplineSurface::Compute(unsigned int uOrder,unsigned int vOrder,int iumin,int iumax,int ivmin,int ivmax) const
```

AST · строки 183–206

```
190 Объявляет — int const numControls0 = mNumControls[0];
191 Объявляет — int const numControls1 = mNumControls[1];
192 Объявляет — Vector<N, Real> result;
193 Вызывает result.MakeZero()
194 Цикл — for (int iv = ivmin; iv <= ivmax; ++iv)
196   Объявляет — Real tmpv = mBasisFunction[1].GetValue(vOrder, iv);
197   Объявляет — int jv = (iv >= numControls1 ? iv - numControls1 : iv);
198   Цикл — for (int iu = iumin; iu <= iumax; ++iu)
200     Объявляет — Real tmpu = mBasisFunction[0].GetValue(uOrder, iu);
201     Объявляет — int ju = (iu >= numControls0 ? iu - numControls0 : iu);
202     Обновляет result операцией += с (tmpu * tmpv) * mControls[ju + numControls0 * jv]
205 Возвращает result
```

<a id="sym-641347"></a>

## gte::BSplineSurfaceFit::BSplineSurfaceFit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 26 · prototype

```
gte::BSplineSurfaceFit::BSplineSurfaceFit(int degree0,int numControls0,int numSamples0,int degree1,int numControls1,int numSamples1,Vector3<Real> const * sampleData)
```

[Разбор связанной реализации](symbols-0642.md#sym-641355)

Комментарий исходника

```
Construction.  The preconditions for calling the constructor are
1 <= degree0 && degree0 + 1 < numControls0 <= numSamples0
1 <= degree1 && degree1 + 1 < numControls1 <= numSamples1
The sample data must be in row-major order.  The control data is
also stored in row-major order.
```

<a id="sym-641348"></a>

## gte::BSplineSurfaceFit::GetNumSamples

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 31 · prototype

```
int gte::BSplineSurfaceFit::GetNumSamples(int dimension) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641356)

Комментарий исходника

```
Access to input sample information.
```

<a id="sym-641349"></a>

## gte::BSplineSurfaceFit::GetSampleData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 32 · prototype

```
Vector3<Real> const * gte::BSplineSurfaceFit::GetSampleData() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641357)

<a id="sym-641350"></a>

## gte::BSplineSurfaceFit::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 35 · prototype

```
int gte::BSplineSurfaceFit::GetDegree(int dimension) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641358)

Комментарий исходника

```
Access to output control point and surface information.
```

<a id="sym-641351"></a>

## gte::BSplineSurfaceFit::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 36 · prototype

```
int gte::BSplineSurfaceFit::GetNumControls(int dimension) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641359)

<a id="sym-641352"></a>

## gte::BSplineSurfaceFit::GetControlData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 37 · prototype

```
Vector3<Real> const * gte::BSplineSurfaceFit::GetControlData() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641360)

<a id="sym-641353"></a>

## gte::BSplineSurfaceFit::GetBasis

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 38 · prototype

```
BasisFunction<Real> const & gte::BSplineSurfaceFit::GetBasis(int dimension) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641361)

<a id="sym-641354"></a>

## gte::BSplineSurfaceFit::GetPosition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 43 · prototype

```
Vector3<Real> gte::BSplineSurfaceFit::GetPosition(Real u,Real v) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641362)

Комментарий исходника

```
Evaluation of the B-spline surface.  It is defined for 0 <= u <= 1
and 0 <= v <= 1.  If a parameter value is outside [0,1], it is clamped
to [0,1].
```

<a id="sym-641355"></a>

## gte::BSplineSurfaceFit::BSplineSurfaceFit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 59 · function

```
gte::BSplineSurfaceFit::BSplineSurfaceFit(int degree0,int numControls0,int numSamples0,int degree1,int numControls1,int numSamples1,Vector3<Real> const * sampleData)
```

AST · строки 59–207

```
62 Инициализирует — : mSampleData(sampleData), mControlData(numControls0 * numControls1)
66 Вызывает LogAssert(1 <= degree0 && degree0 + 1 < numControls0, "Invalid degree.")
67 Вызывает LogAssert(numControls0 <= numSamples0, "Invalid number of controls.")
68 Вызывает LogAssert(1 <= degree1 && degree1 + 1 < numControls1, "Invalid degree.")
69 Вызывает LogAssert(numControls1 <= numSamples1, "Invalid number of controls.")
70 Вызывает LogAssert(sampleData, "Invalid sample data.")
72 Записывает в mDegree[0] значение degree0
73 Записывает в mNumSamples[0] значение numSamples0
74 Записывает в mNumControls[0] значение numControls0
75 Записывает в mDegree[1] значение degree1
76 Записывает в mNumSamples[1] значение numSamples1
77 Записывает в mNumControls[1] значение numControls1
79 Объявляет — BasisFunctionInput<Real> input;
80 Объявляет — Real tMultiplier[2];
81 Объявляет — int dim;
82 Цикл — for (dim = 0; dim < 2; ++dim)
84   Записывает в input.numControls значение mNumControls[dim]
85   Записывает в input.degree значение mDegree[dim]
86   Записывает в input.uniform значение true
87   Записывает в input.periodic значение false
88   Записывает в input.numUniqueKnots значение mNumControls[dim] - mDegree[dim] + 1
89   Вызывает input.uniqueKnots.resize(input.numUniqueKnots)
90   Записывает в input.uniqueKnots[0].t значение (Real)0
91   Записывает в input.uniqueKnots[0].multiplicity значение mDegree[dim] + 1
92   Объявляет — int last = input.numUniqueKnots - 1;
93   Объявляет — Real factor = ((Real)1) / (Real)last;
94   Цикл — for (int i = 1; i < last; ++i)
96     Записывает в input.uniqueKnots[i].t значение factor * (Real)i
97     Записывает в input.uniqueKnots[i].multiplicity значение 1
99   Записывает в input.uniqueKnots[last].t значение (Real)1
100   Записывает в input.uniqueKnots[last].multiplicity значение mDegree[dim] + 1
101   Вызывает mBasis[dim].Create(input)
103   Записывает в tMultiplier[dim] значение ((Real)1) / (Real)(mNumSamples[dim] - 1)
110 Объявляет — Real t;
111 Объявляет — int i0, i1, i2, imin, imax;
114 Объявляет — BandedMatrix<Real> ATAMat[2] = { BandedMatrix<Real>(mNumControls[0], mDegree[0] + 1, mDegree[0] + 1), BandedMatrix<Real>(mNumControls[1], mDegree[1] + 1, mDegree[1] + 1) };
120 Цикл — for (dim = 0; dim < 2; ++dim)
122   Цикл — for (i0 = 0; i0 < mNumControls[dim]; ++i0)
124     Цикл — for (i1 = 0; i1 < i0; ++i1)
126       Объявляет — ATAMat[dim](i0, i1) = ATAMat[dim](i1, i0);
129     Объявляет — int i1Max = i0 + mDegree[dim];
130     Если (i1Max >= mNumControls[dim])
132       Записывает в i1Max значение mNumControls[dim] - 1
135     Цикл — for (i1 = i0; i1 <= i1Max; ++i1)
137       Объявляет — Real value = (Real)0;
138       Цикл — for (i2 = 0; i2 < mNumSamples[dim]; ++i2)
140         Записывает в t значение tMultiplier[dim] * (Real)i2
141         Вызывает mBasis[dim].Evaluate(t, 0, imin, imax)
142         Если (imin <= i0 && i0 <= imax && imin <= i1 && i1 <= imax)
144           Объявляет — Real b0 = mBasis[dim].GetValue(0, i0);
145           Объявляет — Real b1 = mBasis[dim].GetValue(0, i1);
146           Обновляет value операцией += с b0 * b1
149       Записывает в ATAMat[dim](i0, i1) значение value
156 Объявляет — Array2<Real> ATMat[2];
157 Цикл — for (dim = 0; dim < 2; dim++)
159   Записывает в ATMat[dim] значение Array2<Real>(mNumSamples[dim], mNumControls[dim])
160   Объявляет — size_t numBytes = mNumControls[dim] * mNumSamples[dim] * sizeof(Real);
161   Вызывает memset(ATMat[dim][0], 0, numBytes)
162   Цикл — for (i0 = 0; i0 < mNumControls[dim]; ++i0)
164     Цикл — for (i1 = 0; i1 < mNumSamples[dim]; ++i1)
166       Записывает в t значение tMultiplier[dim] * (Real)i1
167       Вызывает mBasis[dim].Evaluate(t, 0, imin, imax)
168       Если (imin <= i0 && i0 <= imax)
170         Записывает в ATMat[dim][i0][i1] значение mBasis[dim].GetValue(0, i0)
178 Цикл — for (dim = 0; dim < 2; ++dim)
180   Объявляет — bool solved = ATAMat[dim].template SolveSystem<true>(ATMat[dim][0], mNumSamples[dim]);
182   Вызывает LogAssert(solved, "Failed to solve linear system.")
183   Операция — (void)solved
188 Цикл — for (i1 = 0; i1 < mNumControls[1]; ++i1)
190   Цикл — for (i0 = 0; i0 < mNumControls[0]; ++i0)
192     Объявляет — Vector3<Real> sum = Vector3<Real>::Zero();
193     Цикл — for (int j1 = 0; j1 < mNumSamples[1]; ++j1)
195       Объявляет — Real x1Value = ATMat[1][i1][j1];
196       Цикл — for (int j0 = 0; j0 < mNumSamples[0]; ++j0)
198         Объявляет — Real x0Value = ATMat[0][i0][j0];
199         Объявляет — Vector3<Real> sample = mSampleData[j0 + mNumSamples[0] * j1];
201         Обновляет sum операцией += с (x0Value * x1Value) * sample
204     Записывает в mControlData[i0 + mNumControls[0] * i1] значение sum
```

<a id="sym-641356"></a>

## gte::BSplineSurfaceFit::GetNumSamples

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 210 · function

```
int gte::BSplineSurfaceFit::GetNumSamples(int dimension) const
```

Возвращает результат индексирования mNumSamples значением dimension. Проверка допустимости индекса внутри оператора [] зависит от типа mNumSamples.

AST · строки 210–213

```
212 Возвращает mNumSamples[dimension]
```

<a id="sym-641357"></a>

## gte::BSplineSurfaceFit::GetSampleData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 216 · function

```
Vector3<Real> const * gte::BSplineSurfaceFit::GetSampleData() const
```

AST · строки 216–219

```
218 Возвращает mSampleData
```

<a id="sym-641358"></a>

## gte::BSplineSurfaceFit::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 222 · function

```
int gte::BSplineSurfaceFit::GetDegree(int dimension) const
```

Возвращает результат индексирования mDegree значением dimension. Проверка допустимости индекса внутри оператора [] зависит от типа mDegree.

AST · строки 222–225

```
224 Возвращает mDegree[dimension]
```

<a id="sym-641359"></a>

## gte::BSplineSurfaceFit::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 228 · function

```
int gte::BSplineSurfaceFit::GetNumControls(int dimension) const
```

Возвращает результат индексирования mNumControls значением dimension. Проверка допустимости индекса внутри оператора [] зависит от типа mNumControls.

AST · строки 228–231

```
230 Возвращает mNumControls[dimension]
```

<a id="sym-641360"></a>

## gte::BSplineSurfaceFit::GetControlData

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 234 · function

```
Vector3<Real> const * gte::BSplineSurfaceFit::GetControlData() const
```

AST · строки 234–237

```
236 Возвращает &mControlData[0]
```

<a id="sym-641361"></a>

## gte::BSplineSurfaceFit::GetBasis

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 240 · function

```
BasisFunction<Real> const & gte::BSplineSurfaceFit::GetBasis(int dimension) const
```

Возвращает результат индексирования mBasis значением dimension. Проверка допустимости индекса внутри оператора [] зависит от типа mBasis.

Границы Ctags · строки 240–244

```
243 Возвращает mBasis[dimension]
```

<a id="sym-641362"></a>

## gte::BSplineSurfaceFit::GetPosition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineSurfaceFit.h, строка 247 · function

```
Vector3<Real> gte::BSplineSurfaceFit::GetPosition(Real u,Real v) const
```

AST · строки 247–265

```
249 Объявляет — int iumin, iumax, ivmin, ivmax;
250 Вызывает mBasis[0].Evaluate(u, 0, iumin, iumax)
251 Вызывает mBasis[1].Evaluate(v, 0, ivmin, ivmax)
253 Объявляет — Vector3<Real> position = Vector3<Real>::Zero();
254 Цикл — for (int iv = ivmin; iv <= ivmax; ++iv)
256   Объявляет — Real value1 = mBasis[1].GetValue(0, iv);
257   Цикл — for (int iu = iumin; iu <= iumax; ++iu)
259     Объявляет — Real value0 = mBasis[0].GetValue(0, iu);
260     Объявляет — Vector3<Real> control = mControlData[iu + mNumControls[0] * iv];
261     Обновляет position операцией += с (value0 * value1) * control
264 Возвращает position
```

<a id="sym-641363"></a>

## gte::BSplineVolume::BSplineVolume

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 26 · prototype

```
gte::BSplineVolume::BSplineVolume(BasisFunctionInput<Real> const input[3],Vector<N,Real> const * controls)
```

[Разбор связанной реализации](symbols-0642.md#sym-641375)

Комментарий исходника

```
Construction.  If the input controls is non-null, a copy is made of
the controls.  To defer setting the control points, pass a null pointer
and later access the control points via GetControls() or SetControl()
member functions.  The input 'controls' must be stored in
lexicographical order, control[i0+numControls0*(i1+numControls1*i2)].
As a 3D array, this corresponds to control3D[i2][i1][i0].
```

<a id="sym-641364"></a>

## gte::BSplineVolume::operator bool

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 32 · prototype

```
gte::BSplineVolume::operator bool() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641379)

Комментарий исходника

```
To validate construction, create an object as shown:
BSplineVolume<N, Real> volume(parameters);
if (!volume) { <constructor failed, handle accordingly>; }
```

<a id="sym-641365"></a>

## gte::BSplineVolume::GetBasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 35 · prototype

```
BasisFunction<Real> const & gte::BSplineVolume::GetBasisFunction(int dim) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641376)

Комментарий исходника

```
Member access.  The index 'dim' must be in {0,1,2}.
```

<a id="sym-641366"></a>

## gte::BSplineVolume::GetMinDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 36 · prototype

```
Real gte::BSplineVolume::GetMinDomain(int dim) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641377)

<a id="sym-641367"></a>

## gte::BSplineVolume::GetMaxDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 37 · prototype

```
Real gte::BSplineVolume::GetMaxDomain(int dim) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641378)

<a id="sym-641368"></a>

## gte::BSplineVolume::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 38 · prototype

```
int gte::BSplineVolume::GetNumControls(int dim) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641380)

<a id="sym-641369"></a>

## gte::BSplineVolume::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 39 · prototype

```
Vector<N,Real> const * gte::BSplineVolume::GetControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641381)

<a id="sym-641370"></a>

## gte::BSplineVolume::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 40 · prototype

```
Vector<N,Real> * gte::BSplineVolume::GetControls()
```

[Разбор связанной реализации](symbols-0642.md#sym-641382)

<a id="sym-641371"></a>

## gte::BSplineVolume::SetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 41 · prototype

```
void gte::BSplineVolume::SetControl(int i0,int i1,int i2,Vector<N,Real> const & control)
```

[Разбор связанной реализации](symbols-0642.md#sym-641383)

<a id="sym-641372"></a>

## gte::BSplineVolume::GetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 42 · prototype

```
Vector<N,Real> const & gte::BSplineVolume::GetControl(int i0,int i1,int i2) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641384)

<a id="sym-641373"></a>

## gte::BSplineVolume::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 51 · prototype

```
void gte::BSplineVolume::Evaluate(Real u,Real v,Real w,unsigned int maxOrder,Vector<N,Real> values[10]) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641385)

Комментарий исходника

```
Evaluation of the volume.  The function supports derivative
calculation through order 2; that is, maxOrder <= 2 is required.  If
you want only the position, pass in maxOrder of 0.  If you want the
position and first-order derivatives, pass in maxOrder of 1, and so on.
The output 'values' are ordered as: position X; first-order derivatives
dX/du, dX/dv, dX/dw; second-order derivatives d2X/du2, d2X/dv2,
d2X/dw2, d2X/dudv, d2X/dudw, d2X/dvdw.
```

<a id="sym-641374"></a>

## gte::BSplineVolume::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 56 · prototype

```
Vector<N,Real> gte::BSplineVolume::Compute(unsigned int uOrder,unsigned int vOrder,unsigned int wOrder,int iumin,int iumax,int ivmin,int ivmax,int iwmin,int iwmax) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641386)

Комментарий исходника

```
Support for Evaluate(...).
```

<a id="sym-641375"></a>

## gte::BSplineVolume::BSplineVolume

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 68 · function

```
gte::BSplineVolume::BSplineVolume(BasisFunctionInput<Real> const input[3],Vector<N,Real> const * controls)
```

AST · строки 68–99

```
70 Инициализирует — : mConstructed(false)
73 Цикл — for (int i = 0; i < 3; ++i)
75   Записывает в mNumControls[i] значение input[i].numControls
76   Вызывает mBasisFunction[i].Create(input[i])
77   Если (!mBasisFunction[i])
81     Завершает вызов без значения
87 Объявляет — int numControls = mNumControls[0] * mNumControls[1] * mNumControls[2];
88 Вызывает mControls.resize(numControls)
89 Если (controls)
91   Вызывает std::copy(controls, controls + numControls, mControls.begin())
93 Иначе
95   Объявляет — Vector<N, Real> zero{ (Real)0 };
96   Вызывает std::fill(mControls.begin(), mControls.end(), zero)
98 Записывает в mConstructed значение true
```

<a id="sym-641376"></a>

## gte::BSplineVolume::GetBasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 102 · function

```
BasisFunction<Real> const & gte::BSplineVolume::GetBasisFunction(int dim) const
```

Возвращает результат индексирования mBasisFunction значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mBasisFunction.

Границы Ctags · строки 102–105

```
104 Возвращает mBasisFunction[dim]
```

<a id="sym-641377"></a>

## gte::BSplineVolume::GetMinDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 108 · function

```
Real gte::BSplineVolume::GetMinDomain(int dim) const
```

AST · строки 108–111

```
110 Возвращает mBasisFunction[dim].GetMinDomain()
```

<a id="sym-641378"></a>

## gte::BSplineVolume::GetMaxDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 114 · function

```
Real gte::BSplineVolume::GetMaxDomain(int dim) const
```

AST · строки 114–117

```
116 Возвращает mBasisFunction[dim].GetMaxDomain()
```

<a id="sym-641379"></a>

## gte::BSplineVolume::operator bool

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 120 · function

```
gte::BSplineVolume::operator bool() const
```

Границы Ctags · строки 120–123

```
122 Возвращает mConstructed
```

<a id="sym-641380"></a>

## gte::BSplineVolume::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 126 · function

```
int gte::BSplineVolume::GetNumControls(int dim) const
```

Возвращает результат индексирования mNumControls значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mNumControls.

AST · строки 126–129

```
128 Возвращает mNumControls[dim]
```

<a id="sym-641381"></a>

## gte::BSplineVolume::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 132 · function

```
Vector<N,Real> const * gte::BSplineVolume::GetControls() const
```

Возвращает результат mControls.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает mControls.data()
```

<a id="sym-641382"></a>

## gte::BSplineVolume::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 138 · function

```
Vector<N,Real> * gte::BSplineVolume::GetControls()
```

Возвращает результат mControls.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает mControls.data()
```

<a id="sym-641383"></a>

## gte::BSplineVolume::SetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 144 · function

```
void gte::BSplineVolume::SetControl(int i0,int i1,int i2,Vector<N,Real> const & control)
```

AST · строки 144–153

```
147 Если (0 <= i0 && i0 < GetNumControls(0) && 0 <= i1 && i1 < GetNumControls(1) && 0 <= i2 && i2 < GetNumControls(2))
151   Записывает в mControls[i0 + mNumControls[0] * (i1 + mNumControls[1] * i2)] значение control
```

<a id="sym-641384"></a>

## gte::BSplineVolume::GetControl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 156 · function

```
Vector<N,Real> const & gte::BSplineVolume::GetControl(int i0,int i1,int i2) const
```

Границы Ctags · строки 156–168

```
158 Если (0 <= i0 && i0 < GetNumControls(0) && 0 <= i1 && i1 < GetNumControls(1) && 0 <= i2 && i2 < GetNumControls(2))
162   Возвращает mControls[i0 + mNumControls[0] * (i1 + mNumControls[1] * i2)]
164 Иначе
166   Возвращает mControls[0]
```

<a id="sym-641385"></a>

## gte::BSplineVolume::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 171 · function

```
void gte::BSplineVolume::Evaluate(Real u,Real v,Real w,unsigned int maxOrder,Vector<N,Real> values[10]) const
```

AST · строки 171–217

```
174 Если (!mConstructed)
177   Цикл — for (int i = 0; i < 10; ++i)
179     Вызывает values[i].MakeZero()
181   Завершает вызов без значения
184 Объявляет — int iumin, iumax, ivmin, ivmax, iwmin, iwmax;
185 Вызывает mBasisFunction[0].Evaluate(u, maxOrder, iumin, iumax)
186 Вызывает mBasisFunction[1].Evaluate(v, maxOrder, ivmin, ivmax)
187 Вызывает mBasisFunction[2].Evaluate(w, maxOrder, iwmin, iwmax)
190 Записывает в values[0] значение Compute(0, 0, 0, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
191 Если (maxOrder >= 1)
194   Записывает в values[1] значение Compute(1, 0, 0, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
196   Записывает в values[2] значение Compute(0, 1, 0, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
198   Записывает в values[3] значение Compute(0, 0, 1, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
200   Если (maxOrder >= 2)
203     Записывает в values[4] значение Compute(2, 0, 0, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
205     Записывает в values[5] значение Compute(0, 2, 0, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
207     Записывает в values[6] значение Compute(0, 0, 2, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
209     Записывает в values[7] значение Compute(1, 1, 0, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
211     Записывает в values[8] значение Compute(1, 0, 1, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
213     Записывает в values[9] значение Compute(0, 1, 1, iumin, iumax, ivmin, ivmax, iwmin, iwmax)
```

<a id="sym-641386"></a>

## gte::BSplineVolume::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBSplineVolume.h, строка 220 · function

```
Vector<N,Real> gte::BSplineVolume::Compute(unsigned int uOrder,unsigned int vOrder,unsigned int wOrder,int iumin,int iumax,int ivmin,int ivmax,int iwmin,int iwmax) const
```

AST · строки 220–252

```
228 Объявляет — int const numControls0 = mNumControls[0];
229 Объявляет — int const numControls1 = mNumControls[1];
230 Объявляет — int const numControls2 = mNumControls[2];
231 Объявляет — Vector<N, Real> result;
232 Вызывает result.MakeZero()
233 Цикл — for (int iw = iwmin; iw <= iwmax; ++iw)
235   Объявляет — Real tmpw = mBasisFunction[2].GetValue(wOrder, iw);
236   Объявляет — int jw = (iw >= numControls2 ? iw - numControls2 : iw);
237   Цикл — for (int iv = ivmin; iv <= ivmax; ++iv)
239     Объявляет — Real tmpv = mBasisFunction[1].GetValue(vOrder, iv);
240     Объявляет — Real tmpvw = tmpv * tmpw;
241     Объявляет — int jv = (iv >= numControls1 ? iv - numControls1 : iv);
242     Цикл — for (int iu = iumin; iu <= iumax; ++iu)
244       Объявляет — Real tmpu = mBasisFunction[0].GetValue(uOrder, iu);
245       Объявляет — int ju = (iu >= numControls0 ? iu - numControls0 : iu);
246       Обновляет result операцией += с (tmpu * tmpvw) * mControls[ju + numControls0*(jv + numControls1*jw)]
251 Возвращает result
```

<a id="sym-641387"></a>

## gte::BandedMatrix::~BandedMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 22 · prototype

```
gte::BandedMatrix::~BandedMatrix()
```

[Разбор связанной реализации](symbols-0642.md#sym-641406)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-641388"></a>

## gte::BandedMatrix::BandedMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 23 · prototype

```
gte::BandedMatrix::BandedMatrix(int size,int numLBands,int numUBands)
```

[Разбор связанной реализации](symbols-0642.md#sym-641407)

<a id="sym-641389"></a>

## gte::BandedMatrix::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 26 · prototype

```
int gte::BandedMatrix::GetSize() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641408)

Комментарий исходника

```
Member access.
```

<a id="sym-641390"></a>

## gte::BandedMatrix::GetDBand

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 27 · prototype

```
std::vector<Real> & gte::BandedMatrix::GetDBand()
```

[Разбор связанной реализации](symbols-0642.md#sym-641409)

<a id="sym-641391"></a>

## gte::BandedMatrix::GetDBand

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 28 · prototype

```
std::vector<Real> const & gte::BandedMatrix::GetDBand() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641410)

<a id="sym-641392"></a>

## gte::BandedMatrix::GetLBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 29 · prototype

```
std::vector<std::vector<Real>> & gte::BandedMatrix::GetLBands()
```

[Разбор связанной реализации](symbols-0642.md#sym-641411)

<a id="sym-641393"></a>

## gte::BandedMatrix::GetLBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 30 · prototype

```
std::vector<std::vector<Real>> const & gte::BandedMatrix::GetLBands() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641412)

<a id="sym-641394"></a>

## gte::BandedMatrix::GetUBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 31 · prototype

```
std::vector<std::vector<Real>> & gte::BandedMatrix::GetUBands()
```

[Разбор связанной реализации](symbols-0642.md#sym-641413)

<a id="sym-641395"></a>

## gte::BandedMatrix::GetUBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 32 · prototype

```
std::vector<std::vector<Real>> const & gte::BandedMatrix::GetUBands() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641414)

<a id="sym-641396"></a>

## gte::BandedMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 33 · prototype

```
Real & gte::BandedMatrix::operator ()(int r,int c)
```

[Разбор связанной реализации](symbols-0642.md#sym-641415)

<a id="sym-641397"></a>

## gte::BandedMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 34 · prototype

```
Real const & gte::BandedMatrix::operator ()(int r,int c) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641416)

<a id="sym-641398"></a>

## gte::BandedMatrix::CholeskyFactor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 43 · prototype

```
bool gte::BandedMatrix::CholeskyFactor()
```

[Разбор связанной реализации](symbols-0642.md#sym-641417)

Комментарий исходника

```
Factor the square banded matrix A into A = L*L^T, where L is a
lower-triangular matrix (L^T is an upper-triangular matrix).  This is
an LU decomposition that allows for stable inversion of A to solve
A*X = B.  The return value is 'true' iff the factorizing is successful
(L is invertible).  If successful, A contains the Cholesky
factorization: L in the lower-triangular part of A and L^T in the
upper-triangular part of A.
```

<a id="sym-641399"></a>

## gte::BandedMatrix::SolveSystem

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 52 · prototype

```
bool gte::BandedMatrix::SolveSystem(Real * bVector)
```

[Разбор связанной реализации](symbols-0642.md#sym-641418)

Комментарий исходника

```
Solve the linear system A*X = B, where A is an NxN banded matrix and B
is an Nx1 vector.  The unknown X is also Nx1.  The input to this
function is B.  The output X is computed and stored in B.  The return
value is 'true' iff the system has a solution.  The matrix A and the
vector B are both modified by this function.  If successful, A contains
the Cholesky factorization: L in the lower-triangular part of A and
L^T in the upper-triangular part of A.
```

<a id="sym-641400"></a>

## gte::BandedMatrix::SolveSystem

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 65 · prototype

```
bool gte::BandedMatrix::SolveSystem(Real * bMatrix,int numBColumns)
```

[Разбор связанной реализации](symbols-0642.md#sym-641419)

Комментарий исходника

```
Solve the linear system A*X = B, where A is an NxN banded matrix and
B is an NxM matrix.  The unknown X is also NxM.  The input to this
function is B.  The output X is computed and stored in B.  The return
value is 'true' iff the system has a solution.  The matrix A and the
vector B are both modified by this function.  If successful, A contains
the Cholesky factorization: L in the lower-triangular part of A and
L^T in the upper-triangular part of A.

'bMatrix' must have the storage order specified by the template
parameter.
```

<a id="sym-641401"></a>

## gte::BandedMatrix::ComputeInverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 76 · prototype

```
bool gte::BandedMatrix::ComputeInverse(Real * inverse) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641420)

Комментарий исходника

```
Compute the inverse of the banded matrix.  The return value is 'true'
when the matrix is invertible, in which case the 'inverse' output is
valid.  The return value is 'false' when the matrix is not invertible,
in which case 'inverse' is invalid and should not be used.  The
input matrix 'inverse' must be the same size as 'this'.

'bMatrix' must have the storage order specified by the template
parameter.
```

<a id="sym-641402"></a>

## gte::BandedMatrix::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 82 · prototype

```
bool gte::BandedMatrix::SolveLower(Real * dataVector) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641421)

Комментарий исходника

```
The linear system is L*U*X = B, where A = L*U and U = L^T,  Reduce this
to U*X = L^{-1}*B.  The return value is 'true' iff the operation is
successful.
```

<a id="sym-641403"></a>

## gte::BandedMatrix::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 87 · prototype

```
bool gte::BandedMatrix::SolveUpper(Real * dataVector) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641422)

Комментарий исходника

```
The linear system is U*X = L^{-1}*B.  Reduce this to
X = U^{-1}*L^{-1}*B.  The return value is 'true' iff the operation is
successful.
```

<a id="sym-641404"></a>

## gte::BandedMatrix::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 94 · prototype

```
bool gte::BandedMatrix::SolveLower(Real * dataMatrix,int numColumns) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641423)

Комментарий исходника

```
The linear system is L*U*X = B, where A = L*U and U = L^T,  Reduce this
to U*X = L^{-1}*B.  The return value is 'true' iff the operation is
successful.  See the comments for SolveSystem(Real*,int) about the
storage for dataMatrix.
```

<a id="sym-641405"></a>

## gte::BandedMatrix::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 101 · prototype

```
bool gte::BandedMatrix::SolveUpper(Real * dataMatrix,int numColumns) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641424)

Комментарий исходника

```
The linear system is U*X = L^{-1}*B.  Reduce this to
X = U^{-1}*L^{-1}*B.  The return value is 'true' iff the operation is
successful.  See the comments for SolveSystem(Real*,int) about the
storage for dataMatrix.
```

<a id="sym-641406"></a>

## gte::BandedMatrix::~BandedMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 114 · function

```
gte::BandedMatrix::~BandedMatrix()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-641407"></a>

## gte::BandedMatrix::BandedMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 119 · function

```
gte::BandedMatrix::BandedMatrix(int size,int numLBands,int numUBands)
```

AST · строки 119–158

```
120 Инициализирует — : mSize(size), mZero((Real)0)
124 Если (size > 0 && 0 <= numLBands && numLBands < size && 0 <= numUBands && numUBands < size)
128   Вызывает mDBand.resize(size)
129   Вызывает std::fill(mDBand.begin(), mDBand.end(), (Real)0)
131   Если (numLBands > 0)
133     Вызывает mLBands.resize(numLBands)
134     Объявляет — int numElements = size - 1;
135     Перебор — for (auto& band : mLBands)
137       Вызывает band.resize(numElements--)
138       Вызывает std::fill(band.begin(), band.end(), (Real)0)
142   Если (numUBands > 0)
144     Вызывает mUBands.resize(numUBands)
145     Объявляет — int numElements = size - 1;
146     Перебор — for (auto& band : mUBands)
148       Вызывает band.resize(numElements--)
149       Вызывает std::fill(band.begin(), band.end(), (Real)0)
153 Иначе
156   Записывает в mSize значение 0
```

<a id="sym-641408"></a>

## gte::BandedMatrix::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 161 · function

```
int gte::BandedMatrix::GetSize() const
```

AST · строки 161–164

```
163 Возвращает mSize
```

<a id="sym-641409"></a>

## gte::BandedMatrix::GetDBand

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 167 · function

```
std::vector<Real> & gte::BandedMatrix::GetDBand()
```

Границы Ctags · строки 167–170

```
169 Возвращает mDBand
```

<a id="sym-641410"></a>

## gte::BandedMatrix::GetDBand

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 173 · function

```
std::vector<Real> const & gte::BandedMatrix::GetDBand() const
```

Границы Ctags · строки 173–176

```
175 Возвращает mDBand
```

<a id="sym-641411"></a>

## gte::BandedMatrix::GetLBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 179 · function

```
std::vector<std::vector<Real>> & gte::BandedMatrix::GetLBands()
```

Границы Ctags · строки 179–182

```
181 Возвращает mLBands
```

<a id="sym-641412"></a>

## gte::BandedMatrix::GetLBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 185 · function

```
std::vector<std::vector<Real>> const & gte::BandedMatrix::GetLBands() const
```

Границы Ctags · строки 185–188

```
187 Возвращает mLBands
```

<a id="sym-641413"></a>

## gte::BandedMatrix::GetUBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 191 · function

```
std::vector<std::vector<Real>> & gte::BandedMatrix::GetUBands()
```

Границы Ctags · строки 191–194

```
193 Возвращает mUBands
```

<a id="sym-641414"></a>

## gte::BandedMatrix::GetUBands

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 197 · function

```
std::vector<std::vector<Real>> const & gte::BandedMatrix::GetUBands() const
```

Границы Ctags · строки 197–200

```
199 Возвращает mUBands
```

<a id="sym-641415"></a>

## gte::BandedMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 203 · function

```
Real & gte::BandedMatrix::operator ()(int r,int c)
```

Границы Ctags · строки 203–237

```
205 Если (0 <= r && r < mSize && 0 <= c && c < mSize)
207   Объявляет — int band = c - r;
208   Если (band > 0)
210     Объявляет — int const numUBands = static_cast<int>(mUBands.size());
211     Если (--band < numUBands && r < mSize - 1 - band)
213       Возвращает mUBands[band][r]
216   Иначе
216     Если (band < 0)
218       Записывает в band значение -band
219       Объявляет — int const numLBands = static_cast<int>(mLBands.size());
220       Если (--band < numLBands && c < mSize - 1 - band)
222         Возвращает mLBands[band][c]
225     Иначе
227       Возвращает mDBand[r]
235 Записывает в mZero значение (Real)0
236 Возвращает mZero
```

<a id="sym-641416"></a>

## gte::BandedMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 240 · function

```
Real const & gte::BandedMatrix::operator ()(int r,int c) const
```

Границы Ctags · строки 240–274

```
242 Если (0 <= r && r < mSize && 0 <= c && c < mSize)
244   Объявляет — int band = c - r;
245   Если (band > 0)
247     Объявляет — int const numUBands = static_cast<int>(mUBands.size());
248     Если (--band < numUBands && r < mSize - 1 - band)
250       Возвращает mUBands[band][r]
253   Иначе
253     Если (band < 0)
255       Записывает в band значение -band
256       Объявляет — int const numLBands = static_cast<int>(mLBands.size());
257       Если (--band < numLBands && c < mSize - 1 - band)
259         Возвращает mLBands[band][c]
262     Иначе
264       Возвращает mDBand[r]
272 Записывает в mZero значение (Real)0
273 Возвращает mZero
```

<a id="sym-641417"></a>

## gte::BandedMatrix::CholeskyFactor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 277 · function

```
bool gte::BandedMatrix::CholeskyFactor()
```

AST с фрагментами · строки 277–336

```
279 Если (mDBand.size() == 0 || mLBands.size() != mUBands.size())
282   Возвращает false
285 Объявляет — int const sizeM1 = mSize - 1;
286 Объявляет — int const numBands = static_cast<int>(mLBands.size());
288 Объявляет — int k, kMax;
289 Цикл — for (int i = 0; i < mSize; ++i)
291   Объявляет — int jMin = i - numBands;
292   Если (jMin < 0)
294     Записывает в jMin значение 0
297   Объявляет — int j;
298   Цикл — for (j = jMin; j < i; ++j)
300     Записывает в kMax значение j + numBands
301     Если (kMax > sizeM1)
303       Записывает в kMax значение sizeM1
306     Цикл — for (k = i; k <= kMax; ++k)
308       Фрагмент с неоднозначным синтаксисом — operator()(k, i) -= operator()(i, j)*operator()(k, j)
308       Операция — ;
312   Записывает в kMax значение j + numBands
313   Если (kMax > sizeM1)
315     Записывает в kMax значение sizeM1
318   Цикл — for (k = 0; k < i; ++k)
320     Фрагмент с неоднозначным синтаксисом — operator()(k, i) = operator()(i, k)
320     Операция — ;
323   Объявляет — Real diagonal = operator()(i, i);
324   Если (diagonal <= (Real)0)
326     Возвращает false
328   Объявляет — Real invSqrt = ((Real)1) / std::sqrt(diagonal);
329   Цикл — for (k = i; k <= kMax; ++k)
331     Фрагмент с неоднозначным синтаксисом — operator()(k, i) *=
331     Операция — invSqrt
335 Возвращает true
```

<a id="sym-641418"></a>

## gte::BandedMatrix::SolveSystem

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 339 · function

```
bool gte::BandedMatrix::SolveSystem(Real * bVector)
```

AST · строки 339–344

```
341 Возвращает CholeskyFactor() && SolveLower(bVector) && SolveUpper(bVector)
```

<a id="sym-641419"></a>

## gte::BandedMatrix::SolveSystem

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 348 · function

```
bool gte::BandedMatrix::SolveSystem(Real * bMatrix,int numBColumns)
```

AST · строки 348–353

```
350 Возвращает CholeskyFactor() && SolveLower<RowMajor>(bMatrix, numBColumns) && SolveUpper<RowMajor>(bMatrix, numBColumns)
```

<a id="sym-641420"></a>

## gte::BandedMatrix::ComputeInverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 357 · function

```
bool gte::BandedMatrix::ComputeInverse(Real * inverse) const
```

AST · строки 357–453

```
359 Объявляет — LexicoArray2<RowMajor, Real> invA(mSize, mSize, inverse);
361 Объявляет — BandedMatrix<Real> tmpA = *this;
362 Цикл — for (int row = 0; row < mSize; ++row)
364   Цикл — for (int col = 0; col < mSize; ++col)
366     Если (row != col)
368       Записывает в invA(row, col) значение (Real)0
370     Иначе
372       Записывает в invA(row, row) значение (Real)1
378 Цикл — for (int row = 0; row < mSize; ++row)
381   Объявляет — Real diag = tmpA(row, row);
382   Если (diag == (Real)0)
384     Возвращает false
387   Объявляет — Real invDiag = ((Real)1) / diag;
388   Записывает в tmpA(row, row) значение (Real)1
391   Объявляет — int colMin = row + 1;
392   Объявляет — int colMax = colMin + static_cast<int>(mUBands.size());
393   Если (colMax > mSize)
395     Записывает в colMax значение mSize
398   Объявляет — int c;
399   Цикл — for (c = colMin; c < colMax; ++c)
401     Обновляет tmpA(row, c) операцией *= с invDiag
403   Цикл — for (c = 0; c <= row; ++c)
405     Обновляет invA(row, c) операцией *= с invDiag
409   Объявляет — int rowMin = row + 1;
410   Объявляет — int rowMax = rowMin + static_cast<int>(mLBands.size());
411   Если (rowMax > mSize)
413     Записывает в rowMax значение mSize
416   Цикл — for (int r = rowMin; r < rowMax; ++r)
418     Объявляет — Real mult = tmpA(r, row);
419     Записывает в tmpA(r, row) значение (Real)0
420     Цикл — for (c = colMin; c < colMax; ++c)
422       Обновляет tmpA(r, c) операцией -= с mult*tmpA(row, c)
424     Цикл — for (c = 0; c <= row; ++c)
426       Обновляет invA(r, c) операцией -= с mult*invA(row, c)
432 Цикл — for (int row = mSize - 1; row >= 1; --row)
434   Объявляет — int rowMax = row - 1;
435   Объявляет — int rowMin = row - static_cast<int>(mUBands.size());
436   Если (rowMin < 0)
438     Записывает в rowMin значение 0
441   Цикл — for (int r = rowMax; r >= rowMin; --r)
443     Объявляет — Real mult = tmpA(r, row);
444     Записывает в tmpA(r, row) значение (Real)0
445     Цикл — for (int c = 0; c < mSize; ++c)
447       Обновляет invA(r, c) операцией -= с mult*invA(row, c)
452 Возвращает true
```

<a id="sym-641421"></a>

## gte::BandedMatrix::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 456 · function

```
bool gte::BandedMatrix::SolveLower(Real * dataVector) const
```

AST · строки 456–477

```
458 Объявляет — int const size = static_cast<int>(mDBand.size());
459 Цикл — for (int r = 0; r < size; ++r)
461   Объявляет — Real lowerRR = operator()(r, r);
462   Если (lowerRR >(Real)0)
464     Цикл — for (int c = 0; c < r; ++c)
466       Объявляет — Real lowerRC = operator()(r, c);
467       Обновляет dataVector[r] операцией -= с lowerRC * dataVector[c]
469     Обновляет dataVector[r] операцией /= с lowerRR
471   Иначе
473     Возвращает false
476 Возвращает true
```

<a id="sym-641422"></a>

## gte::BandedMatrix::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 480 · function

```
bool gte::BandedMatrix::SolveUpper(Real * dataVector) const
```

AST · строки 480–502

```
482 Объявляет — int const size = static_cast<int>(mDBand.size());
483 Цикл — for (int r = size - 1; r >= 0; --r)
485   Объявляет — Real upperRR = operator()(r, r);
486   Если (upperRR > (Real)0)
488     Цикл — for (int c = r + 1; c < size; ++c)
490       Объявляет — Real upperRC = operator()(r, c);
491       Обновляет dataVector[r] операцией -= с upperRC * dataVector[c]
494     Обновляет dataVector[r] операцией /= с upperRR
496   Иначе
498     Возвращает false
501 Возвращает true
```

<a id="sym-641423"></a>

## gte::BandedMatrix::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 506 · function

```
bool gte::BandedMatrix::SolveLower(Real * dataMatrix,int numColumns) const
```

AST · строки 506–536

```
508 Объявляет — LexicoArray2<RowMajor, Real> data(mSize, numColumns, dataMatrix);
510 Цикл — for (int r = 0; r < mSize; ++r)
512   Объявляет — Real lowerRR = operator()(r, r);
513   Если (lowerRR >(Real)0)
515     Цикл — for (int c = 0; c < r; ++c)
517       Объявляет — Real lowerRC = operator()(r, c);
518       Цикл — for (int bCol = 0; bCol < numColumns; ++bCol)
520         Обновляет data(r, bCol) операцией -= с lowerRC * data(c, bCol)
524     Объявляет — Real inverse = ((Real)1) / lowerRR;
525     Цикл — for (int bCol = 0; bCol < numColumns; ++bCol)
527       Обновляет data(r, bCol) операцией *= с inverse
530   Иначе
532     Возвращает false
535 Возвращает true
```

<a id="sym-641424"></a>

## gte::BandedMatrix::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBandedMatrix.h, строка 540 · function

```
bool gte::BandedMatrix::SolveUpper(Real * dataMatrix,int numColumns) const
```

AST · строки 540–570

```
542 Объявляет — LexicoArray2<RowMajor, Real> data(mSize, numColumns, dataMatrix);
544 Цикл — for (int r = mSize - 1; r >= 0; --r)
546   Объявляет — Real upperRR = operator()(r, r);
547   Если (upperRR > (Real)0)
549     Цикл — for (int c = r + 1; c < mSize; ++c)
551       Объявляет — Real upperRC = operator()(r, c);
552       Цикл — for (int bCol = 0; bCol < numColumns; ++bCol)
554         Обновляет data(r, bCol) операцией -= с upperRC * data(c, bCol)
558     Объявляет — Real inverse = ((Real)1) / upperRR;
559     Цикл — for (int bCol = 0; bCol < numColumns; ++bCol)
561       Обновляет data(r, bCol) операцией *= с inverse
564   Иначе
566     Возвращает false
569 Возвращает true
```

<a id="sym-641425"></a>

## gte::BasisFunctionInput::BasisFunctionInput

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 29 · prototype

```
gte::BasisFunctionInput::BasisFunctionInput()
```

[Разбор связанной реализации](symbols-0642.md#sym-641448)

Комментарий исходника

```
The members are uninitialized.
```

<a id="sym-641426"></a>

## gte::BasisFunctionInput::BasisFunctionInput

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 32 · prototype

```
gte::BasisFunctionInput::BasisFunctionInput(int inNumControls,int inDegree)
```

[Разбор связанной реализации](symbols-0642.md#sym-641449)

Комментарий исходника

```
Construct an open uniform curve with t in [0,1].
```

<a id="sym-641427"></a>

## gte::BasisFunction::~BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 94 · prototype

```
gte::BasisFunction::~BasisFunction()
```

[Разбор связанной реализации](symbols-0642.md#sym-641450)

<a id="sym-641428"></a>

## gte::BasisFunction::BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 95 · prototype

```
gte::BasisFunction::BasisFunction()
```

[Разбор связанной реализации](symbols-0642.md#sym-641451)

<a id="sym-641429"></a>

## gte::BasisFunction::BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 96 · prototype

```
gte::BasisFunction::BasisFunction(BasisFunctionInput<Real> const & input)
```

[Разбор связанной реализации](symbols-0642.md#sym-641452)

<a id="sym-641430"></a>

## gte::BasisFunction::BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 99 · prototype

```
gte::BasisFunction::BasisFunction(BasisFunction const &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641431"></a>

## gte::BasisFunction::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 100 · prototype

```
BasisFunction & gte::BasisFunction::operator =(BasisFunction const &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641432"></a>

## gte::BasisFunction::Create

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 104 · prototype

```
void gte::BasisFunction::Create(BasisFunctionInput<Real> const & input)
```

[Разбор связанной реализации](symbols-0642.md#sym-641453)

Комментарий исходника

```
Support for explicit creation in classes that have std::array
members involving BasisFunction.  This is a call-once function.
```

<a id="sym-641433"></a>

## gte::BasisFunction::operator bool

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 110 · prototype

```
gte::BasisFunction::operator bool() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641454)

Комментарий исходника

```
The inputs have complicated validation tests.  You should create a
BasisFunction object as shown:
BasisFunction<Real> function(parameters);
if (!function) { <constructor failed, respond accordingly>; }
```

<a id="sym-641434"></a>

## gte::BasisFunction::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 113 · prototype

```
int gte::BasisFunction::GetNumControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641455)

Комментарий исходника

```
Member access.
```

<a id="sym-641435"></a>

## gte::BasisFunction::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 114 · prototype

```
int gte::BasisFunction::GetDegree() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641456)

<a id="sym-641436"></a>

## gte::BasisFunction::GetNumUniqueKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 115 · prototype

```
int gte::BasisFunction::GetNumUniqueKnots() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641457)

<a id="sym-641437"></a>

## gte::BasisFunction::GetNumKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 116 · prototype

```
int gte::BasisFunction::GetNumKnots() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641458)

<a id="sym-641438"></a>

## gte::BasisFunction::GetMinDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 117 · prototype

```
Real gte::BasisFunction::GetMinDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641459)

<a id="sym-641439"></a>

## gte::BasisFunction::GetMaxDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 118 · prototype

```
Real gte::BasisFunction::GetMaxDomain() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641460)

<a id="sym-641440"></a>

## gte::BasisFunction::IsOpen

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 119 · prototype

```
bool gte::BasisFunction::IsOpen() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641461)

<a id="sym-641441"></a>

## gte::BasisFunction::IsUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 120 · prototype

```
bool gte::BasisFunction::IsUniform() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641462)

<a id="sym-641442"></a>

## gte::BasisFunction::IsPeriodic

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 121 · prototype

```
bool gte::BasisFunction::IsPeriodic() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641463)

<a id="sym-641443"></a>

## gte::BasisFunction::GetUniqueKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 122 · prototype

```
UniqueKnot<Real> const * gte::BasisFunction::GetUniqueKnots() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641464)

<a id="sym-641444"></a>

## gte::BasisFunction::GetKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 123 · prototype

```
Real const * gte::BasisFunction::GetKnots() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641465)

<a id="sym-641445"></a>

## gte::BasisFunction::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 128 · prototype

```
void gte::BasisFunction::Evaluate(Real t,unsigned int order,int & minIndex,int & maxIndex) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641466)

Комментарий исходника

```
Evaluation of the basis function and its derivatives through order 3.
For the function value only, pass order 0.  For the function and first
derivative, pass order 1, and so on.
```

<a id="sym-641446"></a>

## gte::BasisFunction::GetValue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 136 · prototype

```
Real gte::BasisFunction::GetValue(unsigned int order,int i) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641467)

Комментарий исходника

```
Access the results of the call to Evaluate(...).  The index i must
satisfy minIndex <= i <= maxIndex.  If it is not, the function returns
zero.  The separation of evaluation and access is based on local
control of the basis function; that is, only the accessible values are
(potentially) not zero.
```

<a id="sym-641447"></a>

## gte::BasisFunction::GetIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 142 · prototype

```
int gte::BasisFunction::GetIndex(Real & t) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641468)

Комментарий исходника

```
Determine the index i for which knot[i] <= t < knot[i+1].  The t-value
is modified (wrapped for periodic splines, clamped for nonperiodic
splines).
```

<a id="sym-641448"></a>

## gte::BasisFunctionInput::BasisFunctionInput

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 171 · function

```
gte::BasisFunctionInput::BasisFunctionInput()
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-641449"></a>

## gte::BasisFunctionInput::BasisFunctionInput

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 176 · function

```
gte::BasisFunctionInput::BasisFunctionInput(int inNumControls,int inDegree)
```

AST · строки 176–194

```
177 Инициализирует — : numControls(inNumControls), degree(inDegree), uniform(true), periodic(false), numUniqueKnots(numControls - degree + 1), uniqueKnots(numUniqueKnots)
185 Записывает в uniqueKnots.front().t значение (Real)0
186 Записывает в uniqueKnots.front().multiplicity значение degree + 1
187 Цикл — for (int i = 1; i <= numUniqueKnots - 2; ++i)
189   Записывает в uniqueKnots[i].t значение i / (numUniqueKnots - (Real)1)
190   Записывает в uniqueKnots[i].multiplicity значение 1
192 Записывает в uniqueKnots.back().t значение (Real)1
193 Записывает в uniqueKnots.back().multiplicity значение degree + 1
```

<a id="sym-641450"></a>

## gte::BasisFunction::~BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 197 · function

```
gte::BasisFunction::~BasisFunction()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-641451"></a>

## gte::BasisFunction::BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 202 · function

```
gte::BasisFunction::BasisFunction()
```

AST · строки 202–214

```
203 Инициализирует — : mNumControls(0), mDegree(0), mTMin((Real)0), mTMax((Real)0), mTLength((Real)0), mOpen(false), mUniform(false), mPeriodic(false), mConstructed(false)
213 Пустое тело функции.
```

<a id="sym-641452"></a>

## gte::BasisFunction::BasisFunction

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 217 · function

```
gte::BasisFunction::BasisFunction(BasisFunctionInput<Real> const & input)
```

AST · строки 217–222

```
218 Инициализирует — : mConstructed(false)
221 Вызывает Create(input)
```

<a id="sym-641453"></a>

## gte::BasisFunction::Create

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 226 · function

```
void gte::BasisFunction::Create(BasisFunctionInput<Real> const & input)
```

AST · строки 226–338

```
228 Если (mConstructed)
230   Вызывает LogError("Object already created.")
231   Завершает вызов без значения
234 Записывает в mNumControls значение (input.periodic ? input.numControls + input.degree : input.numControls)
235 Записывает в mDegree значение input.degree
236 Записывает в mTMin значение (Real)0
237 Записывает в mTMax значение (Real)0
238 Записывает в mTLength значение (Real)0
239 Записывает в mOpen значение false
240 Записывает в mUniform значение input.uniform
241 Записывает в mPeriodic значение input.periodic
242 Цикл — for (int i = 0; i < 4; ++i)
244   Записывает в mValue[i] значение Array2<Real>()
247 Если (input.numControls < 2)
249   Вызывает LogError("Invalid number of control points.")
250   Завершает вызов без значения
253 Если (input.degree < 1 || input.degree >= input.numControls)
255   Вызывает LogError("Invalid degree.")
256   Завершает вызов без значения
259 Если (input.numUniqueKnots < 2)
261   Вызывает LogError("Invalid number of unique knots.")
262   Завершает вызов без значения
265 Вызывает mUniqueKnots.resize(input.numUniqueKnots)
266 Вызывает std::copy(input.uniqueKnots.begin(), input.uniqueKnots.begin() + input.numUniqueKnots, mUniqueKnots.begin())
269 Объявляет — Real u = mUniqueKnots.front().t;
270 Цикл — for (int i = 1; i < input.numUniqueKnots - 1; ++i)
272   Объявляет — Real uNext = mUniqueKnots[i].t;
273   Если (u >= uNext)
275     Вызывает LogError("Unique knots are not strictly increasing.")
276     Завершает вызов без значения
278   Записывает в u значение uNext
281 Объявляет — int mult0 = mUniqueKnots.front().multiplicity;
282 Если (mult0 < 1 || mult0 > mDegree + 1)
284   Вызывает LogError("Invalid first multiplicity.")
285   Завершает вызов без значения
288 Объявляет — int mult1 = mUniqueKnots.back().multiplicity;
289 Если (mult1 < 1 || mult1 > mDegree + 1)
291   Вызывает LogError("Invalid last multiplicity.")
292   Завершает вызов без значения
295 Цикл — for (int i = 1; i <= input.numUniqueKnots - 2; ++i)
297   Объявляет — int mult = mUniqueKnots[i].multiplicity;
298   Если (mult < 1 || mult > mDegree)
300     Вызывает LogError("Invalid interior multiplicity.")
301     Завершает вызов без значения
305 Записывает в mOpen значение (mult0 == mult1 && mult0 == mDegree + 1)
307 Вызывает mKnots.resize(mNumControls + mDegree + 1)
308 Вызывает mKeys.resize(input.numUniqueKnots)
309 Объявляет — int sum = 0;
310 Цикл — for (int i = 0, j = 0; i < input.numUniqueKnots; ++i)
312   Объявляет — Real tCommon = mUniqueKnots[i].t;
313   Объявляет — int mult = mUniqueKnots[i].multiplicity;
314   Цикл — for (int k = 0; k < mult; ++k, ++j)
316     Записывает в mKnots[j] значение tCommon
319   Записывает в mKeys[i].first значение tCommon
320   Записывает в mKeys[i].second значение sum - 1
321   Обновляет sum операцией += с mult
324 Записывает в mTMin значение mKnots[mDegree]
325 Записывает в mTMax значение mKnots[mNumControls]
326 Записывает в mTLength значение mTMax - mTMin
328 Объявляет — size_t numRows = mDegree + 1;
329 Объявляет — size_t numCols = mNumControls + mDegree;
330 Объявляет — size_t numBytes = numRows * numCols * sizeof(Real);
331 Цикл — for (int i = 0; i < 4; ++i)
333   Записывает в mValue[i] значение Array2<Real>(numCols, numRows)
334   Вызывает memset(mValue[i][0], 0, numBytes)
337 Записывает в mConstructed значение true
```

<a id="sym-641454"></a>

## gte::BasisFunction::operator bool

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 341 · function

```
gte::BasisFunction::operator bool() const
```

Границы Ctags · строки 341–344

```
343 Возвращает mConstructed
```

<a id="sym-641455"></a>

## gte::BasisFunction::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 347 · function

```
int gte::BasisFunction::GetNumControls() const
```

AST · строки 347–350

```
349 Возвращает mNumControls
```

<a id="sym-641456"></a>

## gte::BasisFunction::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 353 · function

```
int gte::BasisFunction::GetDegree() const
```

AST · строки 353–356

```
355 Возвращает mDegree
```

<a id="sym-641457"></a>

## gte::BasisFunction::GetNumUniqueKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 359 · function

```
int gte::BasisFunction::GetNumUniqueKnots() const
```

AST · строки 359–362

```
361 Возвращает static_cast<int>(mUniqueKnots.size())
```

<a id="sym-641458"></a>

## gte::BasisFunction::GetNumKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 365 · function

```
int gte::BasisFunction::GetNumKnots() const
```

AST · строки 365–368

```
367 Возвращает static_cast<int>(mKnots.size())
```

<a id="sym-641459"></a>

## gte::BasisFunction::GetMinDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 371 · function

```
Real gte::BasisFunction::GetMinDomain() const
```

AST · строки 371–374

```
373 Возвращает mTMin
```

<a id="sym-641460"></a>

## gte::BasisFunction::GetMaxDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 377 · function

```
Real gte::BasisFunction::GetMaxDomain() const
```

AST · строки 377–380

```
379 Возвращает mTMax
```

<a id="sym-641461"></a>

## gte::BasisFunction::IsOpen

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 383 · function

```
bool gte::BasisFunction::IsOpen() const
```

AST · строки 383–386

```
385 Возвращает mOpen
```

<a id="sym-641462"></a>

## gte::BasisFunction::IsUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 389 · function

```
bool gte::BasisFunction::IsUniform() const
```

AST · строки 389–392

```
391 Возвращает mUniform
```

<a id="sym-641463"></a>

## gte::BasisFunction::IsPeriodic

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 395 · function

```
bool gte::BasisFunction::IsPeriodic() const
```

AST · строки 395–398

```
397 Возвращает mPeriodic
```

<a id="sym-641464"></a>

## gte::BasisFunction::GetUniqueKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 401 · function

```
UniqueKnot<Real> const * gte::BasisFunction::GetUniqueKnots() const
```

AST · строки 401–404

```
403 Возвращает &mUniqueKnots[0]
```

<a id="sym-641465"></a>

## gte::BasisFunction::GetKnots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 407 · function

```
Real const * gte::BasisFunction::GetKnots() const
```

AST · строки 407–410

```
409 Возвращает &mKnots[0]
```

<a id="sym-641466"></a>

## gte::BasisFunction::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 413 · function

```
void gte::BasisFunction::Evaluate(Real t,unsigned int order,int & minIndex,int & maxIndex) const
```

AST · строки 413–529

```
416 Если (!mConstructed)
420   Записывает в minIndex значение -1
421   Записывает в maxIndex значение -1
422   Завершает вызов без значения
425 Если (order > 3)
427   Вызывает LogError("Only derivatives through order 3 are supported.")
428   Записывает в minIndex значение 0
429   Записывает в maxIndex значение 0
430   Завершает вызов без значения
433 Объявляет — int i = GetIndex(t);
434 Записывает в mValue[0][0][i] значение (Real)1
436 Если (order >= 1)
438   Записывает в mValue[1][0][i] значение (Real)0
439   Если (order >= 2)
441     Записывает в mValue[2][0][i] значение (Real)0
442     Если (order >= 3)
444       Записывает в mValue[3][0][i] значение (Real)0
449 Объявляет — Real n0 = t - mKnots[i], n1 = mKnots[i + 1] - t;
450 Объявляет — Real e0, e1, d0, d1, invD0, invD1;
451 Объявляет — int j;
452 Цикл — for (j = 1; j <= mDegree; j++)
454   Записывает в d0 значение mKnots[i + j] - mKnots[i]
455   Записывает в d1 значение mKnots[i + 1] - mKnots[i - j + 1]
456   Записывает в invD0 значение (d0 > (Real)0 ? (Real)1 / d0 : (Real)0)
457   Записывает в invD1 значение (d1 > (Real)0 ? (Real)1 / d1 : (Real)0)
459   Записывает в e0 значение n0*mValue[0][j - 1][i]
460   Записывает в mValue[0][j][i] значение e0*invD0
461   Записывает в e1 значение n1*mValue[0][j - 1][i - j + 1]
462   Записывает в mValue[0][j][i - j] значение e1*invD1
464   Если (order >= 1)
466     Записывает в e0 значение n0 * mValue[1][j - 1][i] + mValue[0][j - 1][i]
467     Записывает в mValue[1][j][i] значение e0 * invD0
468     Записывает в e1 значение n1 * mValue[1][j - 1][i - j + 1] - mValue[0][j - 1][i - j + 1]
469     Записывает в mValue[1][j][i - j] значение e1 * invD1
471     Если (order >= 2)
473       Записывает в e0 значение n0 * mValue[2][j - 1][i] + ((Real)2) * mValue[1][j - 1][i]
474       Записывает в mValue[2][j][i] значение e0 * invD0
475       Записывает в e1 значение n1 * mValue[2][j - 1][i - j + 1] - ((Real)2) * mValue[1][j - 1][i - j + 1]
476       Записывает в mValue[2][j][i - j] значение e1 * invD1
478       Если (order >= 3)
480         Записывает в e0 значение n0 * mValue[3][j - 1][i] + ((Real)3) * mValue[2][j - 1][i]
481         Записывает в mValue[3][j][i] значение e0 * invD0
482         Записывает в e1 значение n1 * mValue[3][j - 1][i - j + 1] - ((Real)3) * mValue[2][j - 1][i - j + 1]
483         Записывает в mValue[3][j][i - j] значение e1 * invD1
489 Цикл — for (j = 2; j <= mDegree; ++j)
491   Цикл — for (int k = i - j + 1; k < i; ++k)
493     Записывает в n0 значение t - mKnots[k]
494     Записывает в n1 значение mKnots[k + j + 1] - t
495     Записывает в d0 значение mKnots[k + j] - mKnots[k]
496     Записывает в d1 значение mKnots[k + j + 1] - mKnots[k + 1]
497     Записывает в invD0 значение (d0 >(Real)0 ? (Real)1 / d0 : (Real)0)
498     Записывает в invD1 значение (d1 > (Real)0 ? (Real)1 / d1 : (Real)0)
500     Записывает в e0 значение n0*mValue[0][j - 1][k]
501     Записывает в e1 значение n1*mValue[0][j - 1][k + 1]
502     Записывает в mValue[0][j][k] значение e0 * invD0 + e1 * invD1
504     Если (order >= 1)
506       Записывает в e0 значение n0 * mValue[1][j - 1][k] + mValue[0][j - 1][k]
507       Записывает в e1 значение n1 * mValue[1][j - 1][k + 1] - mValue[0][j - 1][k + 1]
508       Записывает в mValue[1][j][k] значение e0 * invD0 + e1 * invD1
510       Если (order >= 2)
512         Записывает в e0 значение n0 * mValue[2][j - 1][k] + ((Real)2) * mValue[1][j - 1][k]
513         Записывает в e1 значение n1 * mValue[2][j - 1][k + 1] - ((Real)2) * mValue[1][j - 1][k + 1]
514         Записывает в mValue[2][j][k] значение e0 * invD0 + e1 * invD1
516         Если (order >= 3)
518           Записывает в e0 значение n0 * mValue[3][j - 1][k] + ((Real)3) * mValue[2][j - 1][k]
519           Записывает в e1 значение n1 * mValue[3][j - 1][k + 1] - ((Real)3) * mValue[2][j - 1][k + 1]
520           Записывает в mValue[3][j][k] значение e0 * invD0 + e1 * invD1
527 Записывает в minIndex значение i - mDegree
528 Записывает в maxIndex значение i
```

<a id="sym-641467"></a>

## gte::BasisFunction::GetValue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 532 · function

```
Real gte::BasisFunction::GetValue(unsigned int order,int i) const
```

AST · строки 532–551

```
534 Если (!mConstructed)
538   Возвращает (Real)0
541 Если (order < 4)
543   Если (0 <= i && i < mNumControls + mDegree)
545     Возвращает mValue[order][mDegree][i]
549 Вызывает LogError("Invalid input.")
550 Возвращает (Real)0
```

<a id="sym-641468"></a>

## gte::BasisFunction::GetIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBasisFunction.h, строка 554 · function

```
int gte::BasisFunction::GetIndex(Real & t) const
```

AST · строки 554–594

```
557 Если (mPeriodic)
560   Объявляет — Real r = std::fmod(t - mTMin, mTLength);
561   Если (r < (Real)0)
563     Обновляет r операцией += с mTLength
565   Записывает в t значение mTMin + r
570 Если (t <= mTMin)
572   Записывает в t значение mTMin
573   Возвращает mDegree
575 Если (t >= mTMax)
577   Записывает в t значение mTMax
578   Возвращает mNumControls - 1
582 Перебор — for (auto const& key : mKeys)
584   Если (t < key.first)
586     Возвращает key.second
591 Вызывает LogError("Unexpected condition.")
592 Записывает в t значение mTMin
593 Возвращает mDegree
```

<a id="sym-641469"></a>

## gte::BezierCurve::~BezierCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 26 · prototype

```
gte::BezierCurve::~BezierCurve()
```

[Разбор связанной реализации](symbols-0642.md#sym-641476)

Комментарий исходника

```
Construction and destruction.  The number of control points must be
degree + 1.  This object copies the input array.  The domain is t
in [0,1].  To validate construction, create an object as shown:
BezierCurve<N, Real> curve(parameters);
if (!curve) { <constructor failed, handle accordingly>; }
```

<a id="sym-641470"></a>

## gte::BezierCurve::BezierCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 27 · prototype

```
gte::BezierCurve::BezierCurve(int degree,Vector<N,Real> const * controls)
```

[Разбор связанной реализации](symbols-0642.md#sym-641477)

<a id="sym-641471"></a>

## gte::BezierCurve::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 30 · prototype

```
int gte::BezierCurve::GetDegree() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641478)

Комментарий исходника

```
Member access.
```

<a id="sym-641472"></a>

## gte::BezierCurve::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 31 · prototype

```
int gte::BezierCurve::GetNumControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641479)

<a id="sym-641473"></a>

## gte::BezierCurve::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 32 · prototype

```
Vector<N,Real> const * gte::BezierCurve::GetControls() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641480)

<a id="sym-641474"></a>

## gte::BezierCurve::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 40 · prototype

```
void gte::BezierCurve::Evaluate(Real t,unsigned int maxOrder,Vector<N,Real> values[4]) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641481)

Комментарий исходника

```
Evaluation of the curve.  The function supports derivative calculation
through order 3; that is, maxOrder <= 3 is required.  If you want
only the position, pass in maxOrder of 0.  If you want the position and
first derivative, pass in maxOrder of 1, and so on.  The output
'values' are ordered as: position, first derivative, second derivative,
third derivative.
```

<a id="sym-641475"></a>

## gte::BezierCurve::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 45 · prototype

```
Vector<N,Real> gte::BezierCurve::Compute(Real t,Real omt,int order) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641482)

Комментарий исходника

```
Support for Evaluate(...).
```

<a id="sym-641476"></a>

## gte::BezierCurve::~BezierCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 54 · function

```
gte::BezierCurve::~BezierCurve()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-641477"></a>

## gte::BezierCurve::BezierCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 59 · function

```
gte::BezierCurve::BezierCurve(int degree,Vector<N,Real> const * controls)
```

AST · строки 59–117

```
60 Инициализирует — : ParametricCurve<N, Real>((Real)0, (Real)1), mDegree(degree), mNumControls(degree + 1), mChoose(mNumControls, mNumControls)
66 Если (degree < 2 || !controls)
68   Вызывает LogError("Invalid input.")
69   Завершает вызов без значения
73 Вызывает mControls[0].resize(mNumControls)
74 Вызывает std::copy(controls, controls + mNumControls, mControls[0].begin())
77 Вызывает mControls[1].resize(mNumControls - 1)
78 Цикл — for (int i = 0; i < mNumControls - 1; ++i)
80   Записывает в mControls[1][i] значение mControls[0][i + 1] - mControls[0][i]
84 Вызывает mControls[2].resize(mNumControls - 2)
85 Цикл — for (int i = 0; i < mNumControls - 2; ++i)
87   Записывает в mControls[2][i] значение mControls[1][i + 1] - mControls[1][i]
91 Если (degree >= 3)
93   Вызывает mControls[3].resize(mNumControls - 3)
94   Цикл — for (int i = 0; i < mNumControls - 3; ++i)
96     Записывает в mControls[3][i] значение mControls[2][i + 1] - mControls[2][i]
103 Записывает в mChoose[0][0] значение (Real)1
104 Записывает в mChoose[1][0] значение (Real)1
105 Записывает в mChoose[1][1] значение (Real)1
106 Цикл — for (int i = 2; i <= mDegree; ++i)
108   Записывает в mChoose[i][0] значение (Real)1
109   Записывает в mChoose[i][i] значение (Real)1
110   Цикл — for (int j = 1; j < i; ++j)
112     Записывает в mChoose[i][j] значение mChoose[i - 1][j - 1] + mChoose[i - 1][j]
116 Записывает в this->mConstructed значение true
```

<a id="sym-641478"></a>

## gte::BezierCurve::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 120 · function

```
int gte::BezierCurve::GetDegree() const
```

AST · строки 120–123

```
122 Возвращает mDegree
```

<a id="sym-641479"></a>

## gte::BezierCurve::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 126 · function

```
int gte::BezierCurve::GetNumControls() const
```

AST · строки 126–129

```
128 Возвращает mNumControls
```

<a id="sym-641480"></a>

## gte::BezierCurve::GetControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 132 · function

```
Vector<N,Real> const * gte::BezierCurve::GetControls() const
```

AST · строки 132–135

```
134 Возвращает &mControls[0][0]
```

<a id="sym-641481"></a>

## gte::BezierCurve::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 138 · function

```
void gte::BezierCurve::Evaluate(Real t,unsigned int maxOrder,Vector<N,Real> values[4]) const
```

AST · строки 138–173

```
141 Если (!this->mConstructed)
144   Цикл — for (unsigned int order = 0; order < 4; ++order)
146     Вызывает values[order].MakeZero()
148   Завершает вызов без значения
152 Объявляет — Real omt = (Real)1 - t;
153 Записывает в values[0] значение Compute(t, omt, 0)
154 Если (maxOrder >= 1)
157   Записывает в values[1] значение Compute(t, omt, 1)
158   Если (maxOrder >= 2)
161     Записывает в values[2] значение Compute(t, omt, 2)
162     Если (maxOrder >= 3 && mDegree >= 3)
165       Записывает в values[3] значение Compute(t, omt, 3)
167     Иначе
169       Вызывает values[3].MakeZero()
```

<a id="sym-641482"></a>

## gte::BezierCurve::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBezierCurve.h, строка 176 · function

```
Vector<N,Real> gte::BezierCurve::Compute(Real t,Real omt,int order) const
```

AST · строки 176–199

```
179 Объявляет — Vector<N, Real> result = omt * mControls[order][0];
181 Объявляет — Real tpow = t;
182 Объявляет — int isup = mDegree - order;
183 Цикл — for (int i = 1; i < isup; ++i)
185   Объявляет — Real c = mChoose[isup][i] * tpow;
186   Записывает в result значение (result + c * mControls[order][i]) * omt
187   Обновляет tpow операцией *= с t
189 Записывает в result значение (result + tpow * mControls[order][isup])
191 Объявляет — int multiplier = 1;
192 Цикл — for (int i = 0; i < order; ++i)
194   Обновляет multiplier операцией *= с mDegree - i
196 Обновляет result операцией *= с (Real)multiplier
198 Возвращает result
```

<a id="sym-641483"></a>

## gte::IsPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 31 · function

```
bool gte::IsPowerOfTwo(uint32_t value)
```

AST · строки 31–34

```
33 Возвращает (value > 0) && ((value & (value - 1)) == 0)
```

<a id="sym-641484"></a>

## gte::IsPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 36 · function

```
bool gte::IsPowerOfTwo(int32_t value)
```

AST · строки 36–39

```
38 Возвращает (value > 0) && ((value & (value - 1)) == 0)
```

<a id="sym-641485"></a>

## gte::Log2OfPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 41 · function

```
uint32_t gte::Log2OfPowerOfTwo(uint32_t powerOfTwo)
```

AST · строки 41–49

```
43 Объявляет — uint32_t log2 = (powerOfTwo & 0xAAAAAAAAu) != 0;
44 Обновляет log2 операцией |= с ((powerOfTwo & 0xFFFF0000u) != 0) << 4
45 Обновляет log2 операцией |= с ((powerOfTwo & 0xFF00FF00u) != 0) << 3
46 Обновляет log2 операцией |= с ((powerOfTwo & 0xF0F0F0F0u) != 0) << 2
47 Обновляет log2 операцией |= с ((powerOfTwo & 0xCCCCCCCCu) != 0) << 1
48 Возвращает log2
```

<a id="sym-641486"></a>

## gte::Log2OfPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 51 · function

```
int32_t gte::Log2OfPowerOfTwo(int32_t powerOfTwo)
```

AST · строки 51–59

```
53 Объявляет — uint32_t log2 = (powerOfTwo & 0xAAAAAAAAu) != 0;
54 Обновляет log2 операцией |= с ((powerOfTwo & 0xFFFF0000u) != 0) << 4
55 Обновляет log2 операцией |= с ((powerOfTwo & 0xFF00FF00u) != 0) << 3
56 Обновляет log2 операцией |= с ((powerOfTwo & 0xF0F0F0F0u) != 0) << 2
57 Обновляет log2 операцией |= с ((powerOfTwo & 0xCCCCCCCCu) != 0) << 1
58 Возвращает static_cast<int32_t>(log2)
```

<a id="sym-641487"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 61 · function

```
int32_t gte::GetLeadingBit(uint32_t value)
```

AST · строки 61–70

```
63 Обновляет value операцией |= с value >> 1
64 Обновляет value операцией |= с value >> 2
65 Обновляет value операцией |= с value >> 4
66 Обновляет value операцией |= с value >> 8
67 Обновляет value операцией |= с value >> 16
68 Объявляет — uint32_t key = (value * 0x07C4ACDDu) >> 27;
69 Возвращает gsLeadingBitTable[key]
```

<a id="sym-641488"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 72 · function

```
int32_t gte::GetLeadingBit(int32_t value)
```

AST · строки 72–81

```
74 Обновляет value операцией |= с value >> 1
75 Обновляет value операцией |= с value >> 2
76 Обновляет value операцией |= с value >> 4
77 Обновляет value операцией |= с value >> 8
78 Обновляет value операцией |= с value >> 16
79 Объявляет — uint32_t key = (value * 0x07C4ACDDu) >> 27;
80 Возвращает gsLeadingBitTable[key]
```

<a id="sym-641489"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 83 · function

```
int32_t gte::GetLeadingBit(uint64_t value)
```

AST · строки 83–93

```
85 Объявляет — uint32_t v1 = (uint32_t)((value >> 32) & 0x00000000FFFFFFFFull);
86 Если (v1 != 0)
88   Возвращает GetLeadingBit(v1) + 32
91 Объявляет — uint32_t v0 = (uint32_t)(value & 0x00000000FFFFFFFFull);
92 Возвращает GetLeadingBit(v0)
```

<a id="sym-641490"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 95 · function

```
int32_t gte::GetLeadingBit(int64_t value)
```

AST · строки 95–105

```
97 Объявляет — int32_t v1 = (int32_t)((value >> 32) & 0x00000000FFFFFFFFull);
98 Если (v1 != 0)
100   Возвращает GetLeadingBit(v1) + 32
103 Объявляет — int32_t v0 = (int32_t)(value & 0x00000000FFFFFFFFull);
104 Возвращает GetLeadingBit(v0)
```

<a id="sym-641491"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 107 · function

```
int32_t gte::GetTrailingBit(uint32_t value)
```

AST · строки 107–113

```
110 Объявляет — int32_t const& iValue = reinterpret_cast<int32_t const&>(value);
111 Объявляет — uint32_t key = ((uint32_t)((iValue & -iValue) * 0x077CB531u)) >> 27;
112 Возвращает gsTrailingBitTable[key]
```

<a id="sym-641492"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 115 · function

```
int32_t gte::GetTrailingBit(int32_t value)
```

AST · строки 115–119

```
117 Объявляет — uint32_t key = ((uint32_t)((value & -value) * 0x077CB531u)) >> 27;
118 Возвращает gsTrailingBitTable[key]
```

<a id="sym-641493"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 121 · function

```
int32_t gte::GetTrailingBit(uint64_t value)
```

AST · строки 121–135

```
123 Объявляет — uint32_t v0 = (uint32_t)(value & 0x00000000FFFFFFFFull);
124 Если (v0 != 0)
126   Возвращает GetTrailingBit(v0)
129 Объявляет — uint32_t v1 = (uint32_t)((value >> 32) & 0x00000000FFFFFFFFull);
130 Если (v1 != 0)
132   Возвращает GetTrailingBit(v1) + 32
134 Возвращает 0
```

<a id="sym-641494"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 137 · function

```
int32_t gte::GetTrailingBit(int64_t value)
```

AST · строки 137–151

```
139 Объявляет — int32_t v0 = (int32_t)(value & 0x00000000FFFFFFFFull);
140 Если (v0 != 0)
142   Возвращает GetTrailingBit(v0)
145 Объявляет — int32_t v1 = (int32_t)((value >> 32) & 0x00000000FFFFFFFFull);
146 Если (v1 != 0)
148   Возвращает GetTrailingBit(v1) + 32
150 Возвращает 0
```

<a id="sym-641495"></a>

## gte::RoundUpToPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 153 · function

```
uint64_t gte::RoundUpToPowerOfTwo(uint32_t value)
```

AST · строки 153–175

```
155 Если (value > 0)
157   Объявляет — int32_t leading = GetLeadingBit(value);
158   Объявляет — uint32_t mask = (1 << leading);
159   Если ((value & ~mask) == 0)
162     Возвращает static_cast<uint64_t>(value)
164   Иначе
167     Возвращает (static_cast<uint64_t>(mask) << 1)
171 Иначе
173   Возвращает 1ull
```

<a id="sym-641496"></a>

## gte::RoundDownToPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.cpp, строка 177 · function

```
uint32_t gte::RoundDownToPowerOfTwo(uint32_t value)
```

AST · строки 177–189

```
179 Если (value > 0)
181   Объявляет — int32_t leading = GetLeadingBit(value);
182   Объявляет — uint32_t mask = (1 << leading);
183   Возвращает mask
185 Иначе
187   Возвращает 0
```

<a id="sym-641497"></a>

## gte::IsPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 16 · prototype

```
GTE_IMPEXP bool gte::IsPowerOfTwo(uint32_t value)
```

[Одноимённые определения макроса](macros.md#macro-711)

<a id="sym-641498"></a>

## gte::IsPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 17 · prototype

```
GTE_IMPEXP bool gte::IsPowerOfTwo(int32_t value)
```

[Одноимённые определения макроса](macros.md#macro-711)

<a id="sym-641499"></a>

## gte::Log2OfPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 19 · prototype

```
GTE_IMPEXP uint32_t gte::Log2OfPowerOfTwo(uint32_t powerOfTwo)
```

Реализация для этой записи пока не установлена.

<a id="sym-641500"></a>

## gte::Log2OfPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 20 · prototype

```
GTE_IMPEXP int32_t gte::Log2OfPowerOfTwo(int32_t powerOfTwo)
```

Реализация для этой записи пока не установлена.

<a id="sym-641501"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 24 · prototype

```
GTE_IMPEXP int32_t gte::GetLeadingBit(uint32_t value)
```

Комментарий исходника

```
Call these only for nonzero values.  If value is zero, then GetLeadingBit
and GetTrailingBit return zero.
```

<a id="sym-641502"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 25 · prototype

```
GTE_IMPEXP int32_t gte::GetLeadingBit(int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641503"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 26 · prototype

```
GTE_IMPEXP int32_t gte::GetLeadingBit(uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641504"></a>

## gte::GetLeadingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 27 · prototype

```
GTE_IMPEXP int32_t gte::GetLeadingBit(int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641505"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 28 · prototype

```
GTE_IMPEXP int32_t gte::GetTrailingBit(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641506"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 29 · prototype

```
GTE_IMPEXP int32_t gte::GetTrailingBit(int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641507"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 30 · prototype

```
GTE_IMPEXP int32_t gte::GetTrailingBit(uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641508"></a>

## gte::GetTrailingBit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 31 · prototype

```
GTE_IMPEXP int32_t gte::GetTrailingBit(int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-641509"></a>

## gte::RoundUpToPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 35 · prototype

```
GTE_IMPEXP uint64_t gte::RoundUpToPowerOfTwo(uint32_t value)
```

Комментарий исходника

```
Round up to a power of two.  If input is zero, the return is 1.  If input
is larger than 2^{31}, the return is 2^{32}.
```

<a id="sym-641510"></a>

## gte::RoundDownToPowerOfTwo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteBitHacks.h, строка 38 · prototype

```
GTE_IMPEXP uint32_t gte::RoundDownToPowerOfTwo(uint32_t value)
```

Комментарий исходника

```
Round down to a power of two.  If input is zero, the return is 0.
```

<a id="sym-641511"></a>

## gte::Capsule::Capsule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 25 · prototype

```
gte::Capsule::Capsule()
```

[Разбор связанной реализации](symbols-0642.md#sym-641519)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the segment
to have endpoints p0 = (-1,0,...,0) and p1 = (1,0,...,0), and the
radius is 1.
```

<a id="sym-641512"></a>

## gte::Capsule::Capsule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 26 · prototype

```
gte::Capsule::Capsule(Segment<N,Real> const & inSegment,Real inRadius)
```

[Разбор связанной реализации](symbols-0642.md#sym-641520)

<a id="sym-641513"></a>

## gte::Capsule::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 34 · prototype

```
bool gte::Capsule::operator ==(Capsule const & capsule) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641521)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-641514"></a>

## gte::Capsule::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 35 · prototype

```
bool gte::Capsule::operator !=(Capsule const & capsule) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641522)

<a id="sym-641515"></a>

## gte::Capsule::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 36 · prototype

```
bool gte::Capsule::operator <(Capsule const & capsule) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641523)

<a id="sym-641516"></a>

## gte::Capsule::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 37 · prototype

```
bool gte::Capsule::operator <=(Capsule const & capsule) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641524)

<a id="sym-641517"></a>

## gte::Capsule::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 38 · prototype

```
bool gte::Capsule::operator >(Capsule const & capsule) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641525)

<a id="sym-641518"></a>

## gte::Capsule::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 39 · prototype

```
bool gte::Capsule::operator >=(Capsule const & capsule) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641526)

<a id="sym-641519"></a>

## gte::Capsule::Capsule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 48 · function

```
gte::Capsule::Capsule()
```

AST · строки 48–52

```
49 Инициализирует — : radius((Real)1)
51 Пустое тело функции.
```

<a id="sym-641520"></a>

## gte::Capsule::Capsule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 55 · function

```
gte::Capsule::Capsule(Segment<N,Real> const & inSegment,Real inRadius)
```

AST · строки 55–60

```
56 Инициализирует — : segment(inSegment), radius(inRadius)
59 Пустое тело функции.
```

<a id="sym-641521"></a>

## gte::Capsule::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 63 · function

```
bool gte::Capsule::operator ==(Capsule const & capsule) const
```

AST · строки 63–66

```
65 Возвращает segment == capsule.segment && radius == capsule.radius
```

<a id="sym-641522"></a>

## gte::Capsule::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 69 · function

```
bool gte::Capsule::operator !=(Capsule const & capsule) const
```

AST · строки 69–72

```
71 Возвращает !operator==(capsule)
```

<a id="sym-641523"></a>

## gte::Capsule::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 75 · function

```
bool gte::Capsule::operator <(Capsule const & capsule) const
```

AST · строки 75–88

```
77 Если (segment < capsule.segment)
79   Возвращает true
82 Если (segment > capsule.segment)
84   Возвращает false
87 Возвращает radius < capsule.radius
```

<a id="sym-641524"></a>

## gte::Capsule::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 91 · function

```
bool gte::Capsule::operator <=(Capsule const & capsule) const
```

AST · строки 91–94

```
93 Возвращает operator<(capsule) || operator==(capsule)
```

<a id="sym-641525"></a>

## gte::Capsule::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 97 · function

```
bool gte::Capsule::operator >(Capsule const & capsule) const
```

AST · строки 97–100

```
99 Возвращает !operator<=(capsule)
```

<a id="sym-641526"></a>

## gte::Capsule::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCapsule.h, строка 103 · function

```
bool gte::Capsule::operator >=(Capsule const & capsule) const
```

AST · строки 103–106

```
105 Возвращает !operator<(capsule)
```

<a id="sym-641527"></a>

## gte::ChebyshevRatio::Get

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteChebyshevRatio.h, строка 76 · prototype

```
void gte::ChebyshevRatio::Get(Real t,Real cosA,Real & f0,Real & f1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641529)

Комментарий исходника

```
Compute f(t,A) = sin(t*A)/sin(A), where t in [0,1], A in [0,pi/2],
cosA = cos(A), f0 = f(1-t,A), and f1 = f(t,A).
```

<a id="sym-641528"></a>

## gte::ChebyshevRatio::GetEstimate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteChebyshevRatio.h, строка 84 · prototype

```
void gte::ChebyshevRatio::GetEstimate(Real t,Real y,Real & f0,Real & f1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641530)

Комментарий исходника

```
Compute estimates for f(t,y) = sin(t*A)/sin(A), where t in [0,1],
A in [0,pi/2], y = 1 - cos(A), f0 is the estimate for f(1-t,y), and
f1 is the estimate for f(t,y).  The approximating function is a
polynomial of two variables. The template parameter N must be in
{1..16}.  The degree in t is 2*N+1 and the degree in Y is N.
```

<a id="sym-641529"></a>

## gte::ChebyshevRatio::Get

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteChebyshevRatio.h, строка 89 · function

```
void gte::ChebyshevRatio::Get(Real t,Real cosA,Real & f0,Real & f1)
```

AST · строки 89–105

```
91 Если (cosA < (Real)1)
94   Объявляет — Real A = std::acos(cosA);
95   Объявляет — Real invSinA = ((Real)1) / std::sin(A);
96   Записывает в f0 значение std::sin(((Real)1 - t) * A) * invSinA
97   Записывает в f1 значение std::sin(t * A) * invSinA
99 Иначе
102   Записывает в f0 значение (Real)1 - t
103   Записывает в f1 значение (Real)t
```

<a id="sym-641530"></a>

## gte::ChebyshevRatio::GetEstimate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteChebyshevRatio.h, строка 109 · function

```
void gte::ChebyshevRatio::GetEstimate(Real t,Real y,Real & f0,Real & f1)
```

AST · строки 109–189

```
111 Операция — static_assert(1 <= N && N <= 16, "Invalid degree.");
118 Объявляет — Real const onePlusMu[16] = { (Real)1.62943436108234530, (Real)1.73965850021313961, (Real)1.79701067629566813, (Real)1.83291820510335812, (Real)1.85772477879039977, (Real)1.87596835698904785, (Real)1.88998444919711206, (Real)1.90110745351730037, (Real)1.91015881189952352, (Real)1.91767344933047190, (Real)1.92401541194159076, (Real)1.92944142668012797, (Real)1.93413793373091059, (Real)1.93824371262559758, (Real)1.94186426368404708, (Real)1.94508125972497303 };
138 Объявляет — Real const a[16] = { (N != 1 ? (Real)1 : onePlusMu[0]) / ((Real)1 * (Real)3), (N != 2 ? (Real)1 : onePlusMu[1]) / ((Real)2 * (Real)5), (N != 3 ? (Real)1 : onePlusMu[2]) / ((Real)3 * (Real)7), (N != 4 ? (Real)1 : onePlusMu[3]) / ((Real)4 * (Real)9), (N != 5 ? (Real)1 : onePlusMu[4]) / ((Real)5 * (Real)11), (N != 6 ? (Real)1 : onePlusMu[5]) / ((Real)6 * (Real)13), (N != 7 ? (Real)1 : onePlusMu[6]) / ((Real)7 * (Real)15), (N != 8 ? (Real)1 : onePlusMu[7]) / ((Real)8 * (Real)17), (N != 9 ? (Real)1 : onePlusMu[8]) / ((Real)9 * (Real)19), (N != 10 ? (Real)1 : onePlusMu[9]) / ((Real)10 * (Real)21), (N != 11 ? (Real)1 : onePlusMu[10]) / ((Real)11 * (Real)23), (N != 12 ? (Real)1 : onePlusMu[11]) / ((Real)12 * (Real)25), (N != 13 ? (Real)1 : onePlusMu[12]) / ((Real)13 * (Real)27), (N != 14 ? (Real)1 : onePlusMu[13]) / ((Real)14 * (Real)29), (N != 15 ? (Real)1 : onePlusMu[14]) / ((Real)15 * (Real)31), (N != 16 ? (Real)1 : onePlusMu[15]) / ((Real)16 * (Real)33) };
158 Объявляет — Real const b[16] = { (N != 1 ? (Real)1 : onePlusMu[0]) * (Real)1 / (Real)3, (N != 2 ? (Real)1 : onePlusMu[1]) * (Real)2 / (Real)5, (N != 3 ? (Real)1 : onePlusMu[2]) * (Real)3 / (Real)7, (N != 4 ? (Real)1 : onePlusMu[3]) * (Real)4 / (Real)9, (N != 5 ? (Real)1 : onePlusMu[4]) * (Real)5 / (Real)11, (N != 6 ? (Real)1 : onePlusMu[5]) * (Real)6 / (Real)13, (N != 7 ? (Real)1 : onePlusMu[6]) * (Real)7 / (Real)15, (N != 8 ? (Real)1 : onePlusMu[7]) * (Real)8 / (Real)17, (N != 9 ? (Real)1 : onePlusMu[8]) * (Real)9 / (Real)19, (N != 10 ? (Real)1 : onePlusMu[9]) * (Real)10 / (Real)21, (N != 11 ? (Real)1 : onePlusMu[10]) * (Real)11 / (Real)23, (N != 12 ? (Real)1 : onePlusMu[11]) * (Real)12 / (Real)25, (N != 13 ? (Real)1 : onePlusMu[12]) * (Real)13 / (Real)27, (N != 14 ? (Real)1 : onePlusMu[13]) * (Real)14 / (Real)29, (N != 15 ? (Real)1 : onePlusMu[14]) * (Real)15 / (Real)31, (N != 16 ? (Real)1 : onePlusMu[15]) * (Real)16 / (Real)33 };
178 Объявляет — Real term0 = (Real)1 - t, term1 = t;
179 Объявляет — Real sqr0 = term0 * term0, sqr1 = term1 * term1;
180 Записывает в f0 значение term0
181 Записывает в f1 значение term1
182 Цикл — for (int i = 0; i < N; ++i)
184   Обновляет term0 операцией *= с (b[i] - a[i] * sqr0) * y
185   Обновляет term1 операцией *= с (b[i] - a[i] * sqr1) * y
186   Обновляет f0 операцией += с term0
187   Обновляет f1 операцией += с term1
```

<a id="sym-641531"></a>

## gte::CholeskyDecomposition::CholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 22 · function

```
gte::CholeskyDecomposition::CholeskyDecomposition()
```

AST · строки 22–25

```
24 Операция — static_assert(N > 0, "Invalid size in CholeskyDecomposition constructor.");
```

<a id="sym-641532"></a>

## gte::CholeskyDecomposition::CholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 28 · prototype

```
gte::CholeskyDecomposition::CholeskyDecomposition(CholeskyDecomposition const &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641533"></a>

## gte::CholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 29 · prototype

```
CholeskyDecomposition & gte::CholeskyDecomposition::operator =(CholeskyDecomposition const &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641534"></a>

## gte::CholeskyDecomposition::CholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 30 · prototype

```
gte::CholeskyDecomposition::CholeskyDecomposition(CholeskyDecomposition &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641535"></a>

## gte::CholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 31 · prototype

```
CholeskyDecomposition & gte::CholeskyDecomposition::operator =(CholeskyDecomposition &&)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641536"></a>

## gte::CholeskyDecomposition::Factor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 36 · function

```
bool gte::CholeskyDecomposition::Factor(Matrix<N,N,Real> & A)
```

AST · строки 36–60

```
38 Цикл — for (int c = 0; c < N; ++c)
40   Если (A(c, c) <= (Real)0)
42     Возвращает false
44   Записывает в A(c, c) значение std::sqrt(A(c, c))
46   Цикл — for (int r = c + 1; r < N; ++r)
48     Обновляет A(r, c) операцией /= с A(c, c)
51   Цикл — for (int k = c + 1; k < N; ++k)
53     Цикл — for (int r = k; r < N; ++r)
55       Обновляет A(r, k) операцией -= с A(r, c) * A(k, c)
59 Возвращает true
```

<a id="sym-641537"></a>

## gte::CholeskyDecomposition::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 64 · function

```
void gte::CholeskyDecomposition::SolveLower(Matrix<N,N,Real> const & L,Vector<N,Real> & Y)
```

AST · строки 64–74

```
66 Цикл — for (int r = 0; r < N; ++r)
68   Цикл — for (int c = 0; c < r; ++c)
70     Обновляет Y[r] операцией -= с L(r, c) * Y[c]
72   Обновляет Y[r] операцией /= с L(r, r)
```

<a id="sym-641538"></a>

## gte::CholeskyDecomposition::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 79 · function

```
void gte::CholeskyDecomposition::SolveUpper(Matrix<N,N,Real> const & L,Vector<N,Real> & X)
```

AST · строки 79–89

```
81 Цикл — for (int r = N - 1; r >= 0; --r)
83   Цикл — for (int c = r + 1; c < N; ++c)
85     Обновляет X[r] операцией -= с L(c, r) * X[c]
87   Обновляет X[r] операцией /= с L(r, r)
```

<a id="sym-641539"></a>

## gte::CholeskyDecomposition::CholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 100 · function

```
gte::CholeskyDecomposition::CholeskyDecomposition(int n)
```

AST · строки 100–104

```
101 Инициализирует — : N(n)
103 Пустое тело функции.
```

<a id="sym-641540"></a>

## gte::CholeskyDecomposition::CholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 108 · prototype

```
gte::CholeskyDecomposition::CholeskyDecomposition(CholeskyDecomposition const &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641541"></a>

## gte::CholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 109 · prototype

```
CholeskyDecomposition & gte::CholeskyDecomposition::operator =(CholeskyDecomposition const &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641542"></a>

## gte::CholeskyDecomposition::CholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 110 · prototype

```
gte::CholeskyDecomposition::CholeskyDecomposition(CholeskyDecomposition &&)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641543"></a>

## gte::CholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 111 · prototype

```
CholeskyDecomposition & gte::CholeskyDecomposition::operator =(CholeskyDecomposition &&)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641544"></a>

## gte::CholeskyDecomposition::Factor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 116 · function

```
bool gte::CholeskyDecomposition::Factor(GMatrix<Real> & A)
```

AST · строки 116–148

```
118 Если (A.GetNumRows() == N && A.GetNumCols() == N)
120   Цикл — for (int c = 0; c < N; ++c)
122     Если (A(c, c) <= (Real)0)
124       Возвращает false
126     Записывает в A(c, c) значение std::sqrt(A(c, c))
128     Цикл — for (int r = c + 1; r < N; ++r)
130       Обновляет A(r, c) операцией /= с A(c, c)
133     Цикл — for (int k = c + 1; k < N; ++k)
135       Цикл — for (int r = k; r < N; ++r)
137         Обновляет A(r, k) операцией -= с A(r, c) * A(k, c)
141   Возвращает true
143 Иначе
145   Вызывает LogError("Matrix must be square in CholeskyDecomposition::Factor.")
146   Возвращает false
```

<a id="sym-641545"></a>

## gte::CholeskyDecomposition::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 152 · function

```
void gte::CholeskyDecomposition::SolveLower(GMatrix<Real> const & L,GVector<Real> & Y)
```

AST · строки 152–170

```
154 Если (L.GetNumRows() == N && L.GetNumCols() == N && Y.GetSize() == N)
156   Цикл — for (int r = 0; r < N; ++r)
158     Цикл — for (int c = 0; c < r; ++c)
160       Обновляет Y[r] операцией -= с L(r, c) * Y[c]
162     Обновляет Y[r] операцией /= с L(r, r)
165 Иначе
167   Вызывает LogError("Invalid size in CholeskyDecomposition::SolveLower.")
168   Вызывает Y.MakeZero()
```

<a id="sym-641546"></a>

## gte::CholeskyDecomposition::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 175 · function

```
void gte::CholeskyDecomposition::SolveUpper(GMatrix<Real> const & L,GVector<Real> & X)
```

AST · строки 175–193

```
177 Если (L.GetNumRows() == N && L.GetNumCols() == N && X.GetSize() == N)
179   Цикл — for (int r = N - 1; r >= 0; --r)
181     Цикл — for (int c = r + 1; c < N; ++c)
183       Обновляет X[r] операцией -= с L(c, r) * X[c]
185     Обновляет X[r] операцией /= с L(r, r)
188 Иначе
190   Вызывает LogError("Invalid size in CholeskyDecomposition::SolveLower.")
191   Вызывает X.MakeZero()
```

<a id="sym-641547"></a>

## gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 215 · function

```
gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition()
```

AST · строки 215–218

```
217 Операция — static_assert(BlockSize > 0 && NumBlocks > 0, "Invalid size in BlockCholeskyDecomposition constructor.");
```

<a id="sym-641548"></a>

## gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 221 · prototype

```
gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition(BlockCholeskyDecomposition const &)
```

Явное объявление · строки 221–221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641549"></a>

## gte::BlockCholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 222 · prototype

```
BlockCholeskyDecomposition & gte::BlockCholeskyDecomposition::operator =(BlockCholeskyDecomposition const &)
```

Явное объявление · строки 222–222

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641550"></a>

## gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 223 · prototype

```
gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition(BlockCholeskyDecomposition &&)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641551"></a>

## gte::BlockCholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 224 · prototype

```
BlockCholeskyDecomposition & gte::BlockCholeskyDecomposition::operator =(BlockCholeskyDecomposition &&)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641552"></a>

## gte::BlockCholeskyDecomposition::Get

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 229 · function

```
Real gte::BlockCholeskyDecomposition::Get(BlockMatrix const & M,int row,int col)
```

AST · строки 229–235

```
231 Объявляет — int b0 = col / BlockSize, b1 = row / BlockSize;
232 Объявляет — int i0 = col % BlockSize, i1 = row % BlockSize;
233 Объявляет — auto const& block = M[b1][b0];
234 Возвращает block(i1, i0)
```

<a id="sym-641553"></a>

## gte::BlockCholeskyDecomposition::Set

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 237 · function

```
void gte::BlockCholeskyDecomposition::Set(BlockMatrix & M,int row,int col,Real value)
```

AST · строки 237–243

```
239 Объявляет — int b0 = col / BlockSize, b1 = row / BlockSize;
240 Объявляет — int i0 = col % BlockSize, i1 = row % BlockSize;
241 Объявляет — auto& block = M[b1][b0];
242 Записывает в block(i1, i0) значение value
```

<a id="sym-641554"></a>

## gte::BlockCholeskyDecomposition::Factor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 245 · function

```
bool gte::BlockCholeskyDecomposition::Factor(BlockMatrix & A)
```

AST · строки 245–268

```
247 Цикл — for (int c = 0; c < NumBlocks; ++c)
249   Если (!mDecomposer.Factor(A[c][c]))
251     Возвращает false
254   Цикл — for (int r = c + 1; r < NumBlocks; ++r)
256     Вызывает LowerTriangularSolver(r, c, A)
259   Цикл — for (int k = c + 1; k < NumBlocks; ++k)
261     Цикл — for (int r = k; r < NumBlocks; ++r)
263       Вызывает SubtractiveUpdate(r, k, c, A)
267 Возвращает true
```

<a id="sym-641555"></a>

## gte::BlockCholeskyDecomposition::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 274 · function

```
void gte::BlockCholeskyDecomposition::SolveLower(BlockMatrix const & L,BlockVector & Y)
```

AST · строки 274–293

```
276 Цикл — for (int r = 0; r < NumBlocks; ++r)
278   Объявляет — auto& Yr = Y[r];
279   Цикл — for (int c = 0; c < r; ++c)
281     Объявляет — auto const& Lrc = L[r][c];
282     Объявляет — auto const& Yc = Y[c];
283     Цикл — for (int i = 0; i < BlockSize; ++i)
285       Цикл — for (int j = 0; j < BlockSize; ++j)
287         Обновляет Yr[i] операцией -= с Lrc(i, j) * Yc[j]
291   Вызывает mDecomposer.SolveLower(L[r][r], Yr)
```

<a id="sym-641556"></a>

## gte::BlockCholeskyDecomposition::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 299 · function

```
void gte::BlockCholeskyDecomposition::SolveUpper(BlockMatrix const & L,BlockVector & X)
```

AST · строки 299–318

```
301 Цикл — for (int r = NumBlocks - 1; r >= 0; --r)
303   Объявляет — auto& Xr = X[r];
304   Цикл — for (int c = r + 1; c < NumBlocks; ++c)
306     Объявляет — auto const& Lcr = L[c][r];
307     Объявляет — auto const& Xc = X[c];
308     Цикл — for (int i = 0; i < BlockSize; ++i)
310       Цикл — for (int j = 0; j < BlockSize; ++j)
312         Обновляет Xr[i] операцией -= с Lcr(j, i) * Xc[j]
316   Вызывает mDecomposer.SolveUpper(L[r][r], Xr)
```

<a id="sym-641557"></a>

## gte::BlockCholeskyDecomposition::LowerTriangularSolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 325 · function

```
void gte::BlockCholeskyDecomposition::LowerTriangularSolver(int r,int c,BlockMatrix & A)
```

AST · строки 325–346

```
327 Объявляет — auto const& Acc = A[c][c];
328 Объявляет — auto& Arc = A[r][c];
329 Цикл — for (int j = 0; j < BlockSize; ++j)
331   Цикл — for (int i = 0; i < j; ++i)
333     Объявляет — Real Lji = Acc(j, i);
334     Цикл — for (int k = 0; k < BlockSize; ++k)
336       Обновляет Arc(k, j) операцией -= с Lji * Arc(k, i)
340   Объявляет — Real Ljj = Acc(j, j);
341   Цикл — for (int k = 0; k < BlockSize; ++k)
343     Обновляет Arc(k, j) операцией /= с Ljj
```

<a id="sym-641558"></a>

## gte::BlockCholeskyDecomposition::SubtractiveUpdate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 348 · function

```
void gte::BlockCholeskyDecomposition::SubtractiveUpdate(int r,int k,int c,BlockMatrix & A)
```

AST · строки 348–363

```
350 Объявляет — auto const& Arc = A[r][c];
351 Объявляет — auto const& Akc = A[k][c];
352 Объявляет — auto& Ark = A[r][k];
353 Цикл — for (int j = 0; j < BlockSize; ++j)
355   Цикл — for (int i = 0; i < BlockSize; ++i)
357     Цикл — for (int m = 0; m < BlockSize; ++m)
359       Обновляет Ark(j, i) операцией -= с Arc(j, m) * Akc(i, m)
```

<a id="sym-641559"></a>

## gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 394 · function

```
gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition(int blockSize,int numBlocks)
```

AST · строки 394–402

```
395 Инициализирует — : BlockSize(blockSize), NumBlocks(numBlocks), NumDimensions(numBlocks * blockSize), mDecomposer(blockSize)
401 Вызывает LogAssert(blockSize > 0 && numBlocks > 0, "Invalid size in BlockCholeskyDecomposition constructor.")
```

<a id="sym-641560"></a>

## gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 406 · prototype

```
gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition(BlockCholeskyDecomposition const &)
```

Явное объявление · строки 406–406

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641561"></a>

## gte::BlockCholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 407 · prototype

```
BlockCholeskyDecomposition & gte::BlockCholeskyDecomposition::operator =(BlockCholeskyDecomposition const &)
```

Явное объявление · строки 407–407

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641562"></a>

## gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 408 · prototype

```
gte::BlockCholeskyDecomposition::BlockCholeskyDecomposition(BlockCholeskyDecomposition &&)
```

Явное объявление · строки 408–408

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-641563"></a>

## gte::BlockCholeskyDecomposition::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 409 · prototype

```
BlockCholeskyDecomposition & gte::BlockCholeskyDecomposition::operator =(BlockCholeskyDecomposition &&)
```

Явное объявление · строки 409–409

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-641564"></a>

## gte::BlockCholeskyDecomposition::Get

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 414 · function

```
Real gte::BlockCholeskyDecomposition::Get(BlockMatrix const & M,int row,int col)
```

AST · строки 414–420

```
416 Объявляет — int b0 = col / BlockSize, b1 = row / BlockSize;
417 Объявляет — int i0 = col % BlockSize, i1 = row % BlockSize;
418 Объявляет — auto const& block = M[GetIndex(b1, b0)];
419 Возвращает block(i1, i0)
```

<a id="sym-641565"></a>

## gte::BlockCholeskyDecomposition::Set

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 422 · function

```
void gte::BlockCholeskyDecomposition::Set(BlockMatrix & M,int row,int col,Real value)
```

AST · строки 422–428

```
424 Объявляет — int b0 = col / BlockSize, b1 = row / BlockSize;
425 Объявляет — int i0 = col % BlockSize, i1 = row % BlockSize;
426 Объявляет — auto& block = M[GetIndex(b1, b0)];
427 Записывает в block(i1, i0) значение value
```

<a id="sym-641566"></a>

## gte::BlockCholeskyDecomposition::Factor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 430 · function

```
bool gte::BlockCholeskyDecomposition::Factor(BlockMatrix & A)
```

AST · строки 430–453

```
432 Цикл — for (int c = 0; c < NumBlocks; ++c)
434   Если (!mDecomposer.Factor(A[GetIndex(c, c)]))
436     Возвращает false
439   Цикл — for (int r = c + 1; r < NumBlocks; ++r)
441     Вызывает LowerTriangularSolver(r, c, A)
444   Цикл — for (int k = c + 1; k < NumBlocks; ++k)
446     Цикл — for (int r = k; r < NumBlocks; ++r)
448       Вызывает SubtractiveUpdate(r, k, c, A)
452 Возвращает true
```

<a id="sym-641567"></a>

## gte::BlockCholeskyDecomposition::SolveLower

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 459 · function

```
void gte::BlockCholeskyDecomposition::SolveLower(BlockMatrix const & L,BlockVector & Y)
```

AST · строки 459–478

```
461 Цикл — for (int r = 0; r < NumBlocks; ++r)
463   Объявляет — auto& Yr = Y[r];
464   Цикл — for (int c = 0; c < r; ++c)
466     Объявляет — auto const& Lrc = L[GetIndex(r, c)];
467     Объявляет — auto const& Yc = Y[c];
468     Цикл — for (int i = 0; i < NumBlocks; ++i)
470       Цикл — for (int j = 0; j < NumBlocks; ++j)
472         Обновляет Yr[i] операцией -= с Lrc[GetIndex(i, j)] * Yc[j]
476   Вызывает mDecomposer.SolveLower(L[GetIndex(r, r)], Yr)
```

<a id="sym-641568"></a>

## gte::BlockCholeskyDecomposition::SolveUpper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 484 · function

```
void gte::BlockCholeskyDecomposition::SolveUpper(BlockMatrix const & L,BlockVector & X)
```

AST · строки 484–503

```
486 Цикл — for (int r = NumBlocks - 1; r >= 0; --r)
488   Объявляет — auto& Xr = X[r];
489   Цикл — for (int c = r + 1; c < NumBlocks; ++c)
491     Объявляет — auto const& Lcr = L[GetIndex(c, r)];
492     Объявляет — auto const& Xc = X[c];
493     Цикл — for (int i = 0; i < BlockSize; ++i)
495       Цикл — for (int j = 0; j < BlockSize; ++j)
497         Обновляет Xr[i] операцией -= с Lcr[GetIndex(j, i)] * Xc[j]
501   Вызывает mDecomposer.SolveUpper(L[GetIndex(r, r)], Xr)
```

<a id="sym-641569"></a>

## gte::BlockCholeskyDecomposition::GetIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 508 · function

```
int gte::BlockCholeskyDecomposition::GetIndex(int row,int col) const
```

AST · строки 508–511

```
510 Возвращает col + row * NumBlocks
```

<a id="sym-641570"></a>

## gte::BlockCholeskyDecomposition::LowerTriangularSolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 517 · function

```
void gte::BlockCholeskyDecomposition::LowerTriangularSolver(int r,int c,BlockMatrix & A)
```

AST · строки 517–538

```
519 Объявляет — auto const& Acc = A[GetIndex(c, c)];
520 Объявляет — auto& Arc = A[GetIndex(r, c)];
521 Цикл — for (int j = 0; j < BlockSize; ++j)
523   Цикл — for (int i = 0; i < j; ++i)
525     Объявляет — Real Lji = Acc[GetIndex(j, i)];
526     Цикл — for (int k = 0; k < BlockSize; ++k)
528       Обновляет Arc[GetIndex(k, j)] операцией -= с Lji * Arc[GetIndex(k, i)]
532   Объявляет — Real Ljj = Acc[GetIndex(j, j)];
533   Цикл — for (int k = 0; k < BlockSize; ++k)
535     Обновляет Arc[GetIndex(k, j)] операцией /= с Ljj
```

<a id="sym-641571"></a>

## gte::BlockCholeskyDecomposition::SubtractiveUpdate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCholeskyDecomposition.h, строка 540 · function

```
void gte::BlockCholeskyDecomposition::SubtractiveUpdate(int r,int k,int c,BlockMatrix & A)
```

AST · строки 540–555

```
542 Объявляет — auto const& Arc = A[GetIndex(r, c)];
543 Объявляет — auto const& Akc = A[GetIndex(k, c)];
544 Объявляет — auto& Ark = A[GetIndex(r, k)];
545 Цикл — for (int j = 0; j < BlockSize; ++j)
547   Цикл — for (int i = 0; i < BlockSize; ++i)
549     Цикл — for (int m = 0; m < BlockSize; ++m)
551       Обновляет Ark[GetIndex(j, i)] операцией -= с Arc[GetIndex(j, m)] * Akc[GetIndex(i, m)]
```

<a id="sym-641572"></a>

## gte::Circle3::Circle3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 26 · prototype

```
gte::Circle3::Circle3()
```

[Разбор связанной реализации](symbols-0642.md#sym-641580)

Комментарий исходника

```
Construction and destruction.  The default constructor sets center to
(0,0,0), normal to (0,0,1), and radius to 1.
```

<a id="sym-641573"></a>

## gte::Circle3::Circle3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 27 · prototype

```
gte::Circle3::Circle3(Vector3<Real> const & inCenter,Vector3<Real> const & inNormal,Real inRadius)
```

[Разбор связанной реализации](symbols-0642.md#sym-641581)

<a id="sym-641574"></a>

## gte::Circle3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 36 · prototype

```
bool gte::Circle3::operator ==(Circle3 const & circle) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641582)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-641575"></a>

## gte::Circle3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 37 · prototype

```
bool gte::Circle3::operator !=(Circle3 const & circle) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641583)

<a id="sym-641576"></a>

## gte::Circle3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 38 · prototype

```
bool gte::Circle3::operator <(Circle3 const & circle) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641584)

<a id="sym-641577"></a>

## gte::Circle3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 39 · prototype

```
bool gte::Circle3::operator <=(Circle3 const & circle) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641585)

<a id="sym-641578"></a>

## gte::Circle3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 40 · prototype

```
bool gte::Circle3::operator >(Circle3 const & circle) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641586)

<a id="sym-641579"></a>

## gte::Circle3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 41 · prototype

```
bool gte::Circle3::operator >=(Circle3 const & circle) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641587)

<a id="sym-641580"></a>

## gte::Circle3::Circle3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 46 · function

```
gte::Circle3::Circle3()
```

AST · строки 46–52

```
47 Инициализирует — : center(Vector3<Real>::Zero()), normal(Vector3<Real>::Unit(2)), radius((Real)1)
51 Пустое тело функции.
```

<a id="sym-641581"></a>

## gte::Circle3::Circle3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 55 · function

```
gte::Circle3::Circle3(Vector3<Real> const & inCenter,Vector3<Real> const & inNormal,Real inRadius)
```

AST · строки 55–62

```
57 Инициализирует — : center(inCenter), normal(inNormal), radius(inRadius)
61 Пустое тело функции.
```

<a id="sym-641582"></a>

## gte::Circle3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 65 · function

```
bool gte::Circle3::operator ==(Circle3 const & circle) const
```

AST · строки 65–70

```
67 Возвращает center == circle.center && normal == circle.normal && radius == circle.radius
```

<a id="sym-641583"></a>

## gte::Circle3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 73 · function

```
bool gte::Circle3::operator !=(Circle3 const & circle) const
```

AST · строки 73–76

```
75 Возвращает !operator==(circle)
```

<a id="sym-641584"></a>

## gte::Circle3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 79 · function

```
bool gte::Circle3::operator <(Circle3 const & circle) const
```

AST · строки 79–102

```
81 Если (center < circle.center)
83   Возвращает true
86 Если (center > circle.center)
88   Возвращает false
91 Если (normal < circle.normal)
93   Возвращает true
96 Если (normal > circle.normal)
98   Возвращает false
101 Возвращает radius < circle.radius
```

<a id="sym-641585"></a>

## gte::Circle3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 105 · function

```
bool gte::Circle3::operator <=(Circle3 const & circle) const
```

AST · строки 105–108

```
107 Возвращает operator<(circle) || operator==(circle)
```

<a id="sym-641586"></a>

## gte::Circle3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 111 · function

```
bool gte::Circle3::operator >(Circle3 const & circle) const
```

AST · строки 111–114

```
113 Возвращает !operator<=(circle)
```

<a id="sym-641587"></a>

## gte::Circle3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCircle3.h, строка 117 · function

```
bool gte::Circle3::operator >=(Circle3 const & circle) const
```

AST · строки 117–120

```
119 Возвращает !operator<(circle)
```

<a id="sym-641588"></a>

## gte::Cone::Cone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 43 · function

```
gte::Cone::Cone()
```

AST · строки 43–51

```
44 Инициализирует — : minHeight((Real)0), maxHeight(std::numeric_limits<Real>::max())
48 Вызывает ray.origin.MakeZero()
49 Вызывает ray.direction.MakeUnit(N - 1)
50 Вызывает SetAngle((Real)GTE_C_QUARTER_PI)
```

<a id="sym-641589"></a>

## gte::Cone::Cone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 57 · function

```
gte::Cone::Cone(Ray<N,Real> const & inRay,Real inAngle)
```

AST · строки 57–64

```
58 Инициализирует — : ray(inRay), minHeight((Real)0), maxHeight(std::numeric_limits<Real>::max())
63 Вызывает SetAngle(inAngle)
```

<a id="sym-641590"></a>

## gte::Cone::Cone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 67 · function

```
gte::Cone::Cone(Ray<N,Real> const & inRay,Real inAngle,Real inMinHeight,Real inMaxHeight)
```

AST · строки 67–75

```
68 Инициализирует — : ray(inRay), minHeight(inMinHeight), maxHeight(inMaxHeight)
73 Вызывает LogAssert((Real)0 <= minHeight && minHeight < maxHeight, "Invalid height interval.")
74 Вызывает SetAngle(inAngle)
```

<a id="sym-641591"></a>

## gte::Cone::SetAngle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 80 · function

```
void gte::Cone::SetAngle(Real inAngle)
```

AST · строки 80–90

```
82 Вызывает LogAssert((Real)0 < inAngle && inAngle < (Real)GTE_C_HALF_PI, "Invalid angle.")
83 Записывает в angle значение inAngle
84 Записывает в cosAngle значение std::cos(angle)
85 Записывает в sinAngle значение std::sin(angle)
86 Записывает в tanAngle значение std::tan(angle)
87 Записывает в cosAngleSqr значение cosAngle * cosAngle
88 Записывает в sinAngleSqr значение sinAngle * sinAngle
89 Записывает в invSinAngle значение (Real)1 / sinAngle
```

<a id="sym-641592"></a>

## gte::Cone::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 108 · function

```
bool gte::Cone::operator ==(Cone const & cone) const
```

AST · строки 108–114

```
110 Возвращает ray == cone.ray && angle == cone.angle && minHeight == cone.minHeight && maxHeight == cone.maxHeight
```

<a id="sym-641593"></a>

## gte::Cone::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 116 · function

```
bool gte::Cone::operator !=(Cone const & cone) const
```

AST · строки 116–119

```
118 Возвращает !operator==(cone)
```

<a id="sym-641594"></a>

## gte::Cone::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 121 · function

```
bool gte::Cone::operator <(Cone const & cone) const
```

AST · строки 121–154

```
123 Если (ray < cone.ray)
125   Возвращает true
128 Если (ray > cone.ray)
130   Возвращает false
133 Если (angle < cone.angle)
135   Возвращает true
138 Если (angle > cone.angle)
140   Возвращает false
143 Если (minHeight < cone.minHeight)
145   Возвращает true
148 Если (minHeight > cone.minHeight)
150   Возвращает false
153 Возвращает maxHeight < cone.maxHeight
```

<a id="sym-641595"></a>

## gte::Cone::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 156 · function

```
bool gte::Cone::operator <=(Cone const & cone) const
```

AST с фрагментами · строки 156–159

```
158 Возвращает !cone.operator<(*this)
```

<a id="sym-641596"></a>

## gte::Cone::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 161 · function

```
bool gte::Cone::operator >(Cone const & cone) const
```

AST с фрагментами · строки 161–164

```
163 Возвращает cone.operator<(*this)
```

<a id="sym-641597"></a>

## gte::Cone::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCone.h, строка 166 · function

```
bool gte::Cone::operator >=(Cone const & cone) const
```

AST · строки 166–169

```
168 Возвращает !operator<(cone)
```

<a id="sym-641598"></a>

## gte::ConstrainedDelaunay2::~ConstrainedDelaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 34 · prototype

```
gte::ConstrainedDelaunay2::~ConstrainedDelaunay2()
```

[Разбор связанной реализации](symbols-0642.md#sym-641617)

Комментарий исходника

```
The class is a functor to support computing the constrained Delaunay
triangulation of multiple data sets using the same class object.
```

<a id="sym-641599"></a>

## gte::ConstrainedDelaunay2::ConstrainedDelaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 35 · prototype

```
gte::ConstrainedDelaunay2::ConstrainedDelaunay2()
```

[Разбор связанной реализации](symbols-0642.md#sym-641618)

<a id="sym-641600"></a>

## gte::ConstrainedDelaunay2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 41 · prototype

```
bool gte::ConstrainedDelaunay2::operator ()(int numVertices,Vector2<InputType> const * vertices,InputType epsilon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641619)

Комментарий исходника

```
This operator computes the Delaunay triangulation only.  Read the
Delaunay2 constructor comments about 'vertices' and 'epsilon'.  The
'edges' array has indices into the 'vertices' array.  No two edges
should intersect except at endpoints.
```

<a id="sym-641601"></a>

## gte::ConstrainedDelaunay2::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 56 · prototype

```
bool gte::ConstrainedDelaunay2::Insert(std::array<int,2> const & edge,std::vector<int> & outEdge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641620)

Комментарий исходника

```
Insert required edges into the triangulation.  For correctness of the
algorithm, if two edges passed to this function intersect, they must
do so only at vertices passed to operator().  If you have two edges
that intersect at a point not in the vertices, compute that point of
intersection and subdivide the edges at that intersection (to form
more edges), and add the point to the vertices before calling
operator().  This function has an output array that contains the
input edge when the only vertices on the edge are its endpoints.  If
the input edge passes through more vertices, the edge is subdivided
in this function.  The output edge is that subdivision with first
vertex edge[0] and last vertex edge[1], and the other vertices are
correctly ordered along the edge.
```

<a id="sym-641602"></a>

## gte::ConstrainedDelaunay2::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 60 · prototype

```
bool gte::ConstrainedDelaunay2::Insert(std::array<int,2> const & edge,int v0Triangle,std::vector<int> & outEdge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641621)

Комментарий исходника

```
The top-level entry point for inserting an edge in the triangulation.
```

<a id="sym-641603"></a>

## gte::ConstrainedDelaunay2::ProcessCoincident

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 64 · prototype

```
bool gte::ConstrainedDelaunay2::ProcessCoincident(int tri,int v0,int v1,int vOther,std::vector<int> & outEdge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641622)

Комментарий исходника

```
Process the coincident edge.
```

<a id="sym-641604"></a>

## gte::ConstrainedDelaunay2::ProcessInterior

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 69 · prototype

```
bool gte::ConstrainedDelaunay2::ProcessInterior(int tri,int v0,int v1,int vNext,int vPrev,std::vector<int> & outEdge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641623)

Комментарий исходника

```
Process the triangle strip originating at the first endpoint of the
edge.
```

<a id="sym-641605"></a>

## gte::ConstrainedDelaunay2::Retriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 74 · prototype

```
bool gte::ConstrainedDelaunay2::Retriangulate(std::vector<int> & polygon,std::vector<std::array<int,2>> const & lBoundary,std::vector<std::array<int,2>> const & rBoundary)
```

[Разбор связанной реализации](symbols-0642.md#sym-641624)

Комментарий исходника

```
Remove the triangles in the triangle strip and retriangulate the
left and right polygons using the empty circumcircle condition.
```

<a id="sym-641606"></a>

## gte::ConstrainedDelaunay2::RetriangulateLRecurse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 78 · prototype

```
int gte::ConstrainedDelaunay2::RetriangulateLRecurse(std::vector<std::array<int,2>> const & lBoundary,int i0,int i1,int a0,std::vector<int> & polygon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641625)

<a id="sym-641607"></a>

## gte::ConstrainedDelaunay2::RetriangulateRRecurse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 82 · prototype

```
int gte::ConstrainedDelaunay2::RetriangulateRRecurse(std::vector<std::array<int,2>> const & rBoundary,int i0,int i1,int a0,std::vector<int> & polygon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641626)

<a id="sym-641608"></a>

## gte::ConstrainedDelaunay2::SelectSplit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 86 · prototype

```
int gte::ConstrainedDelaunay2::SelectSplit(std::vector<std::array<int,2>> const & boundary,int i0,int i1) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641627)

<a id="sym-641609"></a>

## gte::ConstrainedDelaunay2::ComputePSD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 91 · prototype

```
ComputeType gte::ConstrainedDelaunay2::ComputePSD(int v0,int v1,int v2) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641628)

Комментарий исходника

```
Compute a pseudosquared distance from the vertex at v2 to the edge
<v0,v1>.
```

<a id="sym-641610"></a>

## gte::ConstrainedDelaunay2::GetLinkTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 95 · prototype

```
int gte::ConstrainedDelaunay2::GetLinkTriangle(int v) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641629)

Комментарий исходника

```
Search the triangulation for a triangle that contains the specified
vertex.
```

<a id="sym-641611"></a>

## gte::ConstrainedDelaunay2::GetIndexOfVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 99 · prototype

```
int gte::ConstrainedDelaunay2::GetIndexOfVertex(int tri,int v) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641630)

Комментарий исходника

```
Determine the index in {0,1,2} for the triangle 'tri' that contains
the vertex 'v'.
```

<a id="sym-641612"></a>

## gte::ConstrainedDelaunay2::GetAdjInterior

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 107 · prototype

```
std::array<int,2> gte::ConstrainedDelaunay2::GetAdjInterior(int tri,int v0,int v1) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641631)

Комментарий исходника

```
Given a triangle 'tri' with CCW-edge <v0,v1>, return <adj,v2> where
'adj' is the index of the triangle adjacent to 'tri' that shares the
edge and 'v2' is the vertex of the adjacent triangle opposite the
edge.  This function supports traversing a triangle strip that contains
a constraint edge, so it is called only when an adjacent triangle
actually exists.
```

<a id="sym-641613"></a>

## gte::ConstrainedDelaunay2::GetAdjBoundary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 115 · prototype

```
std::array<int,2> gte::ConstrainedDelaunay2::GetAdjBoundary(int tri,int needBndVertex,int needAdjVIndex) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641632)

Комментарий исходника

```
Given a triangle 'tri' of the triangle strip, the boundary edge must
contain the vertex with index 'needBndVertex'.  The input
'needAdjVIndex' specifies where to look for the index of the triangle
outside the strip but adjacent to the boundary edge.  The return
value is <needBndVertex, adj> and is used to connect 'tri' and 'adj'
across a triangle strip boundary.
```

<a id="sym-641614"></a>

## gte::ConstrainedDelaunay2::Connect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 121 · prototype

```
bool gte::ConstrainedDelaunay2::Connect(int tri,int adj,int v0,int v1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641633)

Комментарий исходника

```
Set the indices and adjacencies arrays so that 'tri' and 'adj' share
the common edge; 'tri' has CCW-edge <v0,v1> and 'adj' has CCW-edge
<v1,v0>.
```

<a id="sym-641615"></a>

## gte::ConstrainedDelaunay2::BuildLink

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 129 · prototype

```
bool gte::ConstrainedDelaunay2::BuildLink(int v,int vTriangle,std::list<std::pair<int,int>> & link,bool & isOpen) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641634)

Комментарий исходника

```
Create an ordered list of triangles forming the link of a vertex.  The
pair of the list is <triangle,GetIndexOfV(triangle)>.  This allows us
to cache the index of v relative to each triangle in the link.  The
vertex v might be a boundary vertex, in which case the neighborhood is
open; otherwise, v is an interior vertex and the neighborhood is
closed.  The 'isOpen' parameter specifies the case.
```

<a id="sym-641616"></a>

## gte::ConstrainedDelaunay2::Trap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 135 · prototype

```
void gte::ConstrainedDelaunay2::Trap() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641635)

Комментарий исходника

```
Support for return-false-on-error.  This allows us to investigate the
error by setting a break point, trigger an assert when the logger is
active, and get a call stack.
```

<a id="sym-641617"></a>

## gte::ConstrainedDelaunay2::~ConstrainedDelaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 140 · function

```
gte::ConstrainedDelaunay2::~ConstrainedDelaunay2()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-641618"></a>

## gte::ConstrainedDelaunay2::ConstrainedDelaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 145 · function

```
gte::ConstrainedDelaunay2::ConstrainedDelaunay2()
```

AST · строки 145–149

```
146 Инициализирует — : Delaunay2<InputType, ComputeType>()
148 Пустое тело функции.
```

<a id="sym-641619"></a>

## gte::ConstrainedDelaunay2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 152 · function

```
bool gte::ConstrainedDelaunay2::operator ()(int numVertices,Vector2<InputType> const * vertices,InputType epsilon)
```

AST · строки 152–157

```
155 Возвращает Delaunay2<InputType, ComputeType>::operator()(numVertices, vertices, epsilon)
```

<a id="sym-641620"></a>

## gte::ConstrainedDelaunay2::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 160 · function

```
bool gte::ConstrainedDelaunay2::Insert(std::array<int,2> const & edge,std::vector<int> & outEdge)
```

AST · строки 160–180

```
163 Объявляет — int v0 = edge[0], v1 = edge[1];
164 Если (0 <= v0 && v0 < this->mNumVertices && 0 <= v1 && v1 < this->mNumVertices)
167   Объявляет — int v0Triangle = GetLinkTriangle(v0);
168   Если (v0Triangle >= 0)
173     Вызывает this->mGraph.Clear()
175     Вызывает outEdge.clear()
176     Возвращает Insert(edge, v0Triangle, outEdge)
179 Возвращает false
```

<a id="sym-641621"></a>

## gte::ConstrainedDelaunay2::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 183 · function

```
bool gte::ConstrainedDelaunay2::Insert(std::array<int,2> const & edge,int v0Triangle,std::vector<int> & outEdge)
```

AST · строки 183–287

```
188 Вызывает GTE_CDT_REQUIRE(outEdge.size() <= this->mComputeVertices.size())
192 Объявляет — int v0 = edge[0], v1 = edge[1];
193 Объявляет — std::list<std::pair<int, int>> link;
194 Объявляет — bool isOpen = true;
195 Вызывает GTE_CDT_REQUIRE(BuildLink(v0, v0Triangle, link, isOpen))
200 Объявляет — auto item = link.begin();
201 Объявляет — std::array<int, 3> indices;
202 Вызывает GTE_CDT_REQUIRE(this->GetIndices(item->first, indices))
203 Объявляет — int vNext = indices[(item->second + 1) % 3];
204 Объявляет — int qr0 = this->mQuery.ToLine(v1, v0, vNext);
205 Цикл с условием — while (item != link.end())
207   Если (qr0 == 0)
211     Объявляет — Vector2<ComputeType> const& ctv0 = this->mComputeVertices[v0];
212     Объявляет — Vector2<ComputeType> const& ctv1 = this->mComputeVertices[v1];
213     Объявляет — Vector2<ComputeType> const& ctvnext = this->mComputeVertices[vNext];
215     Если (Dot(ctv1 - ctv0, ctvnext - ctv0) > (ComputeType)0)
218       Возвращает ProcessCoincident(item->first, v0, v1, vNext, outEdge)
224     Записывает в qr0 значение 1
227   Если (qr0 > 0)
230     Если (++item == link.end())
232       Возвращает false
234     Вызывает GTE_CDT_REQUIRE(this->GetIndices(item->first, indices))
235     Записывает в vNext значение indices[(item->second + 1) % 3]
236     Записывает в qr0 значение this->mQuery.ToLine(v1, v0, vNext)
237     Переходит к следующей итерации — continue;
240   Объявляет — int vPrev = indices[(item->second + 2) % 3];
241   Объявляет — int qr1 = this->mQuery.ToLine(v1, v0, vPrev);
242   Цикл с условием — while (item != link.end())
244     Если (qr1 == 0)
248       Объявляет — Vector2<ComputeType> const& ctv0 = this->mComputeVertices[v0];
249       Объявляет — Vector2<ComputeType> const& ctv1 = this->mComputeVertices[v1];
250       Объявляет — Vector2<ComputeType> const& ctvprev = this->mComputeVertices[vPrev];
252       Если (Dot(ctv1 - ctv0, ctvprev - ctv0) > (ComputeType)0)
255         Возвращает ProcessCoincident(item->first, v0, v1, vPrev, outEdge)
261       Записывает в qr1 значение -1
264     Если (qr1 < 0)
267       Если (++item == link.end())
269         Возвращает false
271       Вызывает this->GetIndices(item->first, indices)
272       Записывает в vNext значение vPrev
273       Записывает в vPrev значение indices[(item->second + 2) % 3]
274       Записывает в qr1 значение this->mQuery.ToLine(v1, v0, vPrev)
275       Переходит к следующей итерации — continue;
279     Возвращает ProcessInterior(item->first, v0, v1, vNext, vPrev, outEdge)
282   Выходит из ближайшего цикла или switch — break;
286 Операция — GTE_CDT_FAILURE
```

<a id="sym-641622"></a>

## gte::ConstrainedDelaunay2::ProcessCoincident

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 290 · function

```
bool gte::ConstrainedDelaunay2::ProcessCoincident(int tri,int v0,int v1,int vOther,std::vector<int> & outEdge)
```

AST · строки 290–305

```
293 Вызывает outEdge.push_back(v0)
294 Если (v1 != vOther)
297   Возвращает Insert({{ vOther, v1 }}, tri, outEdge)
299 Иначе
302   Вызывает outEdge.push_back(v1)
303   Возвращает true
```

<a id="sym-641623"></a>

## gte::ConstrainedDelaunay2::ProcessInterior

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 308 · function

```
bool gte::ConstrainedDelaunay2::ProcessInterior(int tri,int v0,int v1,int vNext,int vPrev,std::vector<int> & outEdge)
```

AST · строки 308–400

```
315 Объявляет — std::vector<int> polygon;
325 Объявляет — std::vector<std::array<int, 2>> lBoundary, rBoundary;
326 Объявляет — std::array<int, 2> binfo;
328 Вызывает polygon.push_back(tri)
330 Вызывает lBoundary.push_back({{ v0, -1 }})
331 Записывает в binfo значение GetAdjBoundary(tri, vPrev, vPrev)
332 Вызывает GTE_CDT_REQUIRE(binfo[0] != -2)
333 Вызывает lBoundary.push_back(binfo)
335 Вызывает rBoundary.push_back({{ v0, -1 }})
336 Записывает в binfo значение GetAdjBoundary(tri, vNext, v0)
337 Вызывает GTE_CDT_REQUIRE(binfo[0] != -2)
338 Вызывает rBoundary.push_back(binfo)
341 Цикл — for (int i = 0; i < this->mNumTriangles; ++i)
345   Объявляет — auto iinfo = GetAdjInterior(tri, vNext, vPrev);
346   Объявляет — int adj = iinfo[0], vOpposite = iinfo[1];
347   Вызывает GTE_CDT_REQUIRE(vOpposite >= 0)
350   Записывает в tri значение adj
351   Вызывает polygon.push_back(tri)
353   Объявляет — int qr = this->mQuery.ToLine(vOpposite, v0, v1);
354   Если (qr == 0)
360     Записывает в binfo значение GetAdjBoundary(tri, vOpposite, vOpposite)
361     Вызывает GTE_CDT_REQUIRE(binfo[0] != -2)
362     Вызывает lBoundary.push_back(binfo)
364     Записывает в binfo значение GetAdjBoundary(tri, vOpposite, vNext)
365     Вызывает GTE_CDT_REQUIRE(binfo[0] != -2)
366     Вызывает rBoundary.push_back(binfo)
368     Вызывает Retriangulate(polygon, lBoundary, rBoundary)
369     Если (vOpposite != v1)
371       Вызывает outEdge.push_back(v0)
372       Возвращает Insert({{ vOpposite, v1 }}, tri, outEdge)
374     Иначе
376       Вызывает outEdge.push_back(v0)
377       Вызывает outEdge.push_back(v1)
378       Возвращает true
382   Если (qr < 0)
384     Записывает в binfo значение GetAdjBoundary(tri, vOpposite, vOpposite)
385     Вызывает GTE_CDT_REQUIRE(binfo[0] != -2)
386     Вызывает lBoundary.push_back(binfo)
387     Записывает в vPrev значение vOpposite
389   Иначе
391     Записывает в binfo значение GetAdjBoundary(tri, vOpposite, vNext)
392     Вызывает GTE_CDT_REQUIRE(binfo[0] != -2)
393     Вызывает rBoundary.push_back(binfo)
394     Записывает в vNext значение vOpposite
399 Операция — GTE_CDT_FAILURE
```

<a id="sym-641624"></a>

## gte::ConstrainedDelaunay2::Retriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 403 · function

```
bool gte::ConstrainedDelaunay2::Retriangulate(std::vector<int> & polygon,std::vector<std::array<int,2>> const & lBoundary,std::vector<std::array<int,2>> const & rBoundary)
```

AST · строки 403–418

```
408 Объявляет — int t0 = RetriangulateLRecurse(lBoundary, 0, static_cast<int>(lBoundary.size()) - 1, -1, polygon);
411 Объявляет — int t1 = RetriangulateRRecurse(rBoundary, 0, static_cast<int>(rBoundary.size()) - 1, -1, polygon);
414 Объявляет — int v0 = lBoundary.front()[0];
415 Объявляет — int v1 = lBoundary.back()[0];
416 Вызывает GTE_CDT_REQUIRE(Connect(t0, t1, v0, v1))
417 Возвращает true
```

<a id="sym-641625"></a>

## gte::ConstrainedDelaunay2::RetriangulateLRecurse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 421 · function

```
int gte::ConstrainedDelaunay2::RetriangulateLRecurse(std::vector<std::array<int,2>> const & lBoundary,int i0,int i1,int a0,std::vector<int> & polygon)
```

AST · строки 421–459

```
428 Объявляет — int v0 = lBoundary[i0][0];
429 Объявляет — int v1 = lBoundary[i1][0];
431 Если (i1 - i0 == 1)
433   Вызывает GTE_CDT_REQUIRE_RET(Connect(a0, lBoundary[i1][1], v1, v0), -2)
434   Возвращает -1
436 Иначе
439   Объявляет — int i2 = SelectSplit(lBoundary, i0, i1);
440   Объявляет — int v2 = lBoundary[i2][0];
443   Объявляет — int tri = polygon.back();
444   Вызывает polygon.pop_back()
445   Записывает в this->mIndices[3 * tri + 0] значение v0
446   Записывает в this->mIndices[3 * tri + 1] значение v1
447   Записывает в this->mIndices[3 * tri + 2] значение v2
450   Объявляет — int ret0 = RetriangulateLRecurse(lBoundary, i0, i2, tri, polygon);
451   Вызывает GTE_CDT_REQUIRE_RET(ret0 >= -1, -2)
452   Объявляет — int ret1 = RetriangulateLRecurse(lBoundary, i2, i1, tri, polygon);
453   Вызывает GTE_CDT_REQUIRE_RET(ret1 >= -1, -2)
456   Вызывает GTE_CDT_REQUIRE_RET(Connect(a0, tri, v1, v0), -2)
457   Возвращает tri
```

<a id="sym-641626"></a>

## gte::ConstrainedDelaunay2::RetriangulateRRecurse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 462 · function

```
int gte::ConstrainedDelaunay2::RetriangulateRRecurse(std::vector<std::array<int,2>> const & rBoundary,int i0,int i1,int a0,std::vector<int> & polygon)
```

AST · строки 462–500

```
469 Объявляет — int v0 = rBoundary[i0][0];
470 Объявляет — int v1 = rBoundary[i1][0];
472 Если (i1 - i0 == 1)
474   Вызывает GTE_CDT_REQUIRE_RET(Connect(a0, rBoundary[i1][1], v0, v1), -2)
475   Возвращает -1
477 Иначе
480   Объявляет — int i2 = SelectSplit(rBoundary, i0, i1);
481   Объявляет — int v2 = rBoundary[i2][0];
484   Объявляет — int tri = polygon.back();
485   Вызывает polygon.pop_back()
486   Записывает в this->mIndices[3 * tri + 0] значение v1
487   Записывает в this->mIndices[3 * tri + 1] значение v0
488   Записывает в this->mIndices[3 * tri + 2] значение v2
491   Объявляет — int ret0 = RetriangulateRRecurse(rBoundary, i0, i2, tri, polygon);
492   Вызывает GTE_CDT_REQUIRE_RET(ret0 >= -1, -2)
493   Объявляет — int ret1 = RetriangulateRRecurse(rBoundary, i2, i1, tri, polygon);
494   Вызывает GTE_CDT_REQUIRE_RET(ret1 >= -1, -2)
497   Вызывает GTE_CDT_REQUIRE_RET(Connect(a0, tri, v0, v1), -2)
498   Возвращает tri
```

<a id="sym-641627"></a>

## gte::ConstrainedDelaunay2::SelectSplit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 503 · function

```
int gte::ConstrainedDelaunay2::SelectSplit(std::vector<std::array<int,2>> const & boundary,int i0,int i1) const
```

AST · строки 503–535

```
506 Объявляет — int i2;
507 Если (i1 - i0 == 2)
510   Записывает в i2 значение i0 + 1
512 Иначе
518   Записывает в i2 значение i0 + 1
519   Объявляет — int v0 = boundary[i0][0];
520   Объявляет — int v1 = boundary[i1][0];
521   Объявляет — int v2 = boundary[i2][0];
522   Объявляет — ComputeType minpsd = ComputePSD(v0, v1, v2);
523   Цикл — for (int i = i2 + 1; i < i1; ++i)
525     Записывает в v2 значение boundary[i][0]
526     Объявляет — ComputeType psd = ComputePSD(v0, v1, v2);
527     Если (psd < minpsd)
529       Записывает в minpsd значение psd
530       Записывает в i2 значение i
534 Возвращает i2
```

<a id="sym-641628"></a>

## gte::ConstrainedDelaunay2::ComputePSD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 538 · function

```
ComputeType gte::ConstrainedDelaunay2::ComputePSD(int v0,int v1,int v2) const
```

AST · строки 538–575

```
541 Объявляет — ComputeType psd;
543 Объявляет — Vector2<ComputeType> const& ctv0 = this->mComputeVertices[v0];
544 Объявляет — Vector2<ComputeType> const& ctv1 = this->mComputeVertices[v1];
545 Объявляет — Vector2<ComputeType> const& ctv2 = this->mComputeVertices[v2];
547 Объявляет — Vector2<ComputeType> V1mV0 = ctv1 - ctv0;
548 Объявляет — Vector2<ComputeType> V2mV0 = ctv2 - ctv0;
549 Объявляет — ComputeType sqrlen10 = Dot(V1mV0, V1mV0);
550 Объявляет — ComputeType dot = Dot(V1mV0, V2mV0);
551 Объявляет — ComputeType zero(0);
553 Если (dot <= zero)
555   Объявляет — ComputeType sqrlen20 = Dot(V2mV0, V2mV0);
556   Записывает в psd значение sqrlen10 * sqrlen20
558 Иначе
560   Объявляет — Vector2<ComputeType> V2mV1 = ctv2 - ctv1;
561   Записывает в dot значение Dot(V1mV0, V2mV1)
562   Если (dot >= zero)
564     Объявляет — ComputeType sqrlen21 = Dot(V2mV1, V2mV1);
565     Записывает в psd значение sqrlen10 * sqrlen21
567   Иначе
569     Записывает в dot значение DotPerp(V2mV0, V1mV0)
570     Записывает в psd значение dot * dot
574 Возвращает psd
```

<a id="sym-641629"></a>

## gte::ConstrainedDelaunay2::GetLinkTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 578 · function

```
int gte::ConstrainedDelaunay2::GetLinkTriangle(int v) const
```

AST · строки 578–636

```
581 Записывает в v значение this->mDuplicates[v]
587 Объявляет — int tri = 0;
588 Цикл — for (int i = 0; i < this->mNumTriangles; ++i)
591   Объявляет — std::array<int, 3> indices;
592   Вызывает GTE_CDT_REQUIRE(this->GetIndices(tri, indices))
593   Цикл — for (int j = 0; j < 3; ++j)
595     Если (v == indices[j])
597       Возвращает tri
602   Цикл — for (int j0 = 2, j1 = 0; j1 < 3; j0 = j1++)
604     Если (this->mQuery.ToLine(v, indices[j0], indices[j1]) > 0)
608       Объявляет — std::array<int, 3> adjacencies;
609       Вызывает GTE_CDT_REQUIRE(this->GetAdjacencies(tri, adjacencies))
610       Объявляет — int adj = adjacencies[j0];
611       Вызывает GTE_CDT_REQUIRE_RET(adj >= 0, -1)
612       Записывает в tri значение adj
613       Выходит из ближайшего цикла или switch — break;
620 Цикл — for (tri = 0; tri < this->mNumTriangles; ++tri)
623   Объявляет — std::array<int, 3> indices;
624   Вызывает GTE_CDT_REQUIRE(this->GetIndices(tri, indices))
625   Цикл — for (int j = 0; j < 3; ++j)
627     Если (v == indices[j])
629       Возвращает tri
635 Вызывает GTE_CDT_FAILURE_RET(-1)
```

<a id="sym-641630"></a>

## gte::ConstrainedDelaunay2::GetIndexOfVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 639 · function

```
int gte::ConstrainedDelaunay2::GetIndexOfVertex(int tri,int v) const
```

AST · строки 639–655

```
642 Объявляет — std::array<int, 3> indices;
643 Вызывает GTE_CDT_REQUIRE_RET(this->GetIndices(tri, indices), -1)
644 Объявляет — int indexOfV;
645 Цикл — for (indexOfV = 0; indexOfV < 3; ++indexOfV)
647   Если (v == indices[indexOfV])
649     Возвращает indexOfV
654 Вызывает GTE_CDT_FAILURE_RET(-1)
```

<a id="sym-641631"></a>

## gte::ConstrainedDelaunay2::GetAdjInterior

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 659 · function

```
std::array<int,2> gte::ConstrainedDelaunay2::GetAdjInterior(int tri,int v0,int v1) const
```

AST · строки 659–682

```
661 Объявляет — std::array<int, 2> error = {{ -2, -2 }};
662 Объявляет — int vIndex = GetIndexOfVertex(tri, v0);
663 Вызывает GTE_CDT_REQUIRE_RET(vIndex >= 0, error)
664 Объявляет — int adj = this->mAdjacencies[3 * tri + vIndex];
665 Если (adj >= 0)
667   Цикл — for (int v2Index = 0; v2Index < 3; ++v2Index)
669     Объявляет — int v2 = this->mIndices[3 * adj + v2Index];
670     Если (v2 != v0 && v2 != v1)
672       Возвращает {{ adj, v2 }}
676 Иначе
678   Возвращает {{ -1, -1 }}
681 Вызывает GTE_CDT_FAILURE_RET(error)
```

<a id="sym-641632"></a>

## gte::ConstrainedDelaunay2::GetAdjBoundary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 686 · function

```
std::array<int,2> gte::ConstrainedDelaunay2::GetAdjBoundary(int tri,int needBndVertex,int needAdjVIndex) const
```

AST · строки 686–693

```
688 Объявляет — std::array<int, 2> error = {{ -2, -2 }};
689 Объявляет — int vIndex = GetIndexOfVertex(tri, needAdjVIndex);
690 Вызывает GTE_CDT_REQUIRE_RET(vIndex >= 0, error)
691 Объявляет — int adj = this->mAdjacencies[3 * tri + vIndex];
692 Возвращает {{ needBndVertex, adj }}
```

<a id="sym-641633"></a>

## gte::ConstrainedDelaunay2::Connect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 696 · function

```
bool gte::ConstrainedDelaunay2::Connect(int tri,int adj,int v0,int v1)
```

AST · строки 696–714

```
699 Если (tri >= 0)
701   Объявляет — int v0Index = GetIndexOfVertex(tri, v0);
702   Вызывает GTE_CDT_REQUIRE(v0Index >= 0)
703   Если (adj >= 0)
705     Объявляет — int v1Index = GetIndexOfVertex(adj, v1);
706     Вызывает GTE_CDT_REQUIRE(v1Index >= 0)
707     Записывает в this->mAdjacencies[3 * adj + v1Index] значение tri
710   Записывает в this->mAdjacencies[3 * tri + v0Index] значение adj
713 Возвращает true
```

<a id="sym-641634"></a>

## gte::ConstrainedDelaunay2::BuildLink

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 717 · function

```
bool gte::ConstrainedDelaunay2::BuildLink(int v,int vTriangle,std::list<std::pair<int,int>> & link,bool & isOpen) const
```

AST · строки 717–781

```
721 Объявляет — int vStartIndex = GetIndexOfVertex(vTriangle, v);
722 Вызывает GTE_CDT_REQUIRE(vStartIndex >= 0)
723 Вызывает link.push_front(std::make_pair(vTriangle, vStartIndex))
727 Объявляет — int tri = vTriangle, vIndex = vStartIndex;
728 Объявляет — std::array<int, 3> adjacencies;
729 Цикл — for (int i = 0; i < this->mNumTriangles; ++i)
731   Вызывает GTE_CDT_REQUIRE(this->GetAdjacencies(tri, adjacencies))
732   Объявляет — int adjPrev = adjacencies[(vIndex + 2) % 3];
733   Если (adjPrev >= 0)
735     Если (adjPrev != vTriangle)
737       Записывает в tri значение adjPrev
738       Записывает в vIndex значение GetIndexOfVertex(tri, v)
739       Вызывает GTE_CDT_REQUIRE(vIndex >= 0)
740       Вызывает link.push_back(std::make_pair(tri, vIndex))
742     Иначе
746       Записывает в isOpen значение false
747       Возвращает true
750   Иначе
755     Записывает в isOpen значение true
756     Записывает в tri значение vTriangle
757     Записывает в vIndex значение vStartIndex
758     Цикл — for (int j = 0; j < this->mNumTriangles; ++j)
760       Вызывает this->GetAdjacencies(tri, adjacencies)
761       Объявляет — int adjNext = adjacencies[vIndex];
762       Если (adjNext >= 0)
764         Записывает в tri значение adjNext
765         Записывает в vIndex значение GetIndexOfVertex(tri, v)
766         Вызывает GTE_CDT_REQUIRE(vIndex >= 0)
767         Вызывает link.push_front(std::make_pair(tri, vIndex))
769       Иначе
772         Возвращает true
775     Выходит из ближайшего цикла или switch — break;
780 Операция — GTE_CDT_FAILURE
```

<a id="sym-641635"></a>

## gte::ConstrainedDelaunay2::Trap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConstrainedDelaunay2.h, строка 784 · function

```
void gte::ConstrainedDelaunay2::Trap() const
```

Передаёт управление LogError с аргументами "CDT failure.". Сам вызов записан как отдельная инструкция.

AST · строки 784–787

```
786 Вызывает LogError("CDT failure.")
```

<a id="sym-641636"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContAlignedBox.h, строка 18 · prototype

```
bool gte::GetContainer(int numPoints,Vector<N,Real> const * points,AlignedBox<N,Real> & box)
```

[Разбор связанной реализации](symbols-0642.md#sym-641639)

Комментарий исходника

```
Compute the minimum size aligned bounding box of the points.  The extreme
values are the minima and maxima of the point coordinates.
```

<a id="sym-641637"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContAlignedBox.h, строка 23 · prototype

```
bool gte::InContainer(Vector<N,Real> const & point,AlignedBox<N,Real> const & box)
```

[Разбор связанной реализации](symbols-0642.md#sym-641640)

Комментарий исходника

```
Test for containment.
```

<a id="sym-641638"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContAlignedBox.h, строка 28 · prototype

```
bool gte::MergeContainers(AlignedBox<N,Real> const & box0,AlignedBox<N,Real> const & box1,AlignedBox<N,Real> & merge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641641)

Комментарий исходника

```
Construct an aligned box that contains two other aligned boxes.  The
result is the minimum size box containing the input boxes.
```

<a id="sym-641639"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContAlignedBox.h, строка 33 · function

```
bool gte::GetContainer(int numPoints,Vector<N,Real> const * points,AlignedBox<N,Real> & box)
```

Возвращает результат ComputeExtremes с аргументами numPoints, points, box.min, box.max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает ComputeExtremes(numPoints, points, box.min, box.max)
```

<a id="sym-641640"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContAlignedBox.h, строка 40 · function

```
bool gte::InContainer(Vector<N,Real> const & point,AlignedBox<N,Real> const & box)
```

AST · строки 40–51

```
42 Цикл — for (int i = 0; i < N; ++i)
44   Объявляет — Real value = point[i];
45   Если (value < box.min[i] || value > box.max[i])
47     Возвращает false
50 Возвращает true
```

<a id="sym-641641"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContAlignedBox.h, строка 54 · function

```
bool gte::MergeContainers(AlignedBox<N,Real> const & box0,AlignedBox<N,Real> const & box1,AlignedBox<N,Real> & merge)
```

AST · строки 54–63

```
57 Цикл — for (int i = 0; i < N; ++i)
59   Записывает в merge.min[i] значение std::min(box0.min[i], box1.min[i])
60   Записывает в merge.max[i] значение std::max(box0.max[i], box1.max[i])
62 Возвращает true
```

<a id="sym-641642"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 23 · prototype

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Capsule3<Real> & capsule)
```

[Разбор связанной реализации](symbols-0642.md#sym-641647)

Комментарий исходника

```
Compute the axis of the capsule segment using least-squares fitting.  The
radius is the maximum distance from the points to the axis.  Hemispherical
caps are chosen as close together as possible.
```

<a id="sym-641643"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 28 · prototype

```
bool gte::InContainer(Vector3<Real> const & point,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0642.md#sym-641648)

Комментарий исходника

```
Test for containment of a point by a capsule.
```

<a id="sym-641644"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 32 · prototype

```
bool gte::InContainer(Sphere3<Real> const & sphere,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0642.md#sym-641649)

Комментарий исходника

```
Test for containment of a sphere by a capsule.
```

<a id="sym-641645"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 36 · prototype

```
bool gte::InContainer(Capsule3<Real> const & testCapsule,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0642.md#sym-641650)

Комментарий исходника

```
Test for containment of a capsule by a capsule.
```

<a id="sym-641646"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 42 · prototype

```
bool gte::MergeContainers(Capsule3<Real> const & capsule0,Capsule3<Real> const & capsule1,Capsule3<Real> & merge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641651)

Комментарий исходника

```
Compute a capsule that contains the input capsules.  The returned capsule
is not necessarily the one of smallest volume that contains the inputs.
```

<a id="sym-641647"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 47 · function

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Capsule3<Real> & capsule)
```

AST · строки 47–111

```
50 Объявляет — ApprOrthogonalLine3<Real> fitter;
51 Вызывает fitter.Fit(numPoints, points)
52 Объявляет — Line3<Real> line = fitter.GetParameters();
54 Объявляет — DCPQuery<Real, Vector3<Real>, Line3<Real>> plQuery;
55 Объявляет — Real maxRadiusSqr = (Real)0;
56 Цикл — for (int i = 0; i < numPoints; ++i)
58   Объявляет — auto result = plQuery(points[i], line);
59   Если (result.sqrDistance > maxRadiusSqr)
61     Записывает в maxRadiusSqr значение result.sqrDistance
65 Объявляет — Vector3<Real> basis[3];
66 Записывает в basis[0] значение line.direction
67 Вызывает ComputeOrthogonalComplement(1, basis)
69 Объявляет — Real minValue = std::numeric_limits<Real>::max();
70 Объявляет — Real maxValue = -std::numeric_limits<Real>::max();
71 Цикл — for (int i = 0; i < numPoints; ++i)
73   Объявляет — Vector3<Real> diff = points[i] - line.origin;
74   Объявляет — Real uDotDiff = Dot(diff, basis[1]);
75   Объявляет — Real vDotDiff = Dot(diff, basis[2]);
76   Объявляет — Real wDotDiff = Dot(diff, basis[0]);
77   Объявляет — Real discr = maxRadiusSqr - (uDotDiff*uDotDiff + vDotDiff*vDotDiff);
78   Объявляет — Real radical = std::sqrt(std::max(discr, (Real)0));
80   Объявляет — Real test = wDotDiff + radical;
81   Если (test < minValue)
83     Записывает в minValue значение test
86   Записывает в test значение wDotDiff - radical
87   Если (test > maxValue)
89     Записывает в maxValue значение test
93 Объявляет — Vector3<Real> center = line.origin + (((Real)0.5)*(minValue + maxValue))*line.direction;
96 Объявляет — Real extent;
97 Если (maxValue > minValue)
100   Записывает в extent значение ((Real)0.5)*(maxValue - minValue)
102 Иначе
105   Записывает в extent значение (Real)0
108 Записывает в capsule.segment значение Segment3<Real>(center, line.direction, extent)
109 Записывает в capsule.radius значение std::sqrt(maxRadiusSqr)
110 Возвращает true
```

<a id="sym-641648"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 114 · function

```
bool gte::InContainer(Vector3<Real> const & point,Capsule3<Real> const & capsule)
```

AST · строки 114–119

```
116 Объявляет — DCPQuery<Real, Vector3<Real>, Segment3<Real>> psQuery;
117 Объявляет — auto result = psQuery(point, capsule.segment);
118 Возвращает result.distance <= capsule.radius
```

<a id="sym-641649"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 122 · function

```
bool gte::InContainer(Sphere3<Real> const & sphere,Capsule3<Real> const & capsule)
```

AST · строки 122–132

```
124 Объявляет — Real rDiff = capsule.radius - sphere.radius;
125 Если (rDiff >= (Real)0)
127   Объявляет — DCPQuery<Real, Vector3<Real>, Segment3<Real>> psQuery;
128   Объявляет — auto result = psQuery(sphere.center, capsule.segment);
129   Возвращает result.distance <= rDiff
131 Возвращает false
```

<a id="sym-641650"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 135 · function

```
bool gte::InContainer(Capsule3<Real> const & testCapsule,Capsule3<Real> const & capsule)
```

AST · строки 135–142

```
138 Объявляет — Sphere3<Real> spherePosEnd(testCapsule.segment.p[1], testCapsule.radius);
139 Объявляет — Sphere3<Real> sphereNegEnd(testCapsule.segment.p[0], testCapsule.radius);
140 Возвращает InContainer<Real>(spherePosEnd, capsule) && InContainer<Real>(sphereNegEnd, capsule)
```

<a id="sym-641651"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCapsule3.h, строка 145 · function

```
bool gte::MergeContainers(Capsule3<Real> const & capsule0,Capsule3<Real> const & capsule1,Capsule3<Real> & merge)
```

AST · строки 145–287

```
148 Если (InContainer<Real>(capsule0, capsule1))
150   Записывает в merge значение capsule1
151   Возвращает true
154 Если (InContainer<Real>(capsule1, capsule0))
156   Записывает в merge значение capsule0
157   Возвращает true
160 Объявляет — Vector3<Real> P0, P1, D0, D1;
161 Объявляет — Real extent0, extent1;
162 Вызывает capsule0.segment.GetCenteredForm(P0, D0, extent0)
163 Вызывает capsule1.segment.GetCenteredForm(P1, D1, extent1)
166 Объявляет — Line3<Real> line;
169 Записывает в line.origin значение ((Real)0.5)*(P0 + P1)
172 Если (Dot(D0, D1) >= (Real)0)
174   Записывает в line.direction значение D0 + D1
176 Иначе
178   Записывает в line.direction значение D0 - D1
180 Вызывает Normalize(line.direction)
184 Объявляет — DCPQuery<Real, Vector3<Real>, Line3<Real>> plQuery;
185 Объявляет — Vector3<Real> posEnd0 = capsule0.segment.p[1];
186 Объявляет — Real radius = plQuery(posEnd0, line).distance + capsule0.radius;
188 Объявляет — Vector3<Real> negEnd0 = capsule0.segment.p[0];
189 Объявляет — Real tmp = plQuery(negEnd0, line).distance + capsule0.radius;
191 Объявляет — Vector3<Real> posEnd1 = capsule1.segment.p[1];
192 Записывает в tmp значение plQuery(posEnd1, line).distance + capsule1.radius
193 Если (tmp > radius)
195   Записывает в radius значение tmp
198 Объявляет — Vector3<Real> negEnd1 = capsule1.segment.p[0];
199 Записывает в tmp значение plQuery(negEnd1, line).distance + capsule1.radius
200 Если (tmp > radius)
202   Записывает в radius значение tmp
206 Объявляет — Real rDiff = radius - capsule0.radius;
207 Объявляет — Real rDiffSqr = rDiff*rDiff;
208 Объявляет — Vector3<Real> diff = line.origin - posEnd0;
209 Объявляет — Real k0 = Dot(diff, diff) - rDiffSqr;
210 Объявляет — Real k1 = Dot(diff, line.direction);
211 Объявляет — Real discr = k1*k1 - k0;
212 Объявляет — Real root = std::sqrt(std::max(discr, (Real)0));
213 Объявляет — Real tPos = -k1 - root;
214 Объявляет — Real tNeg = -k1 + root;
217 Записывает в diff значение line.origin - negEnd0
218 Записывает в k0 значение Dot(diff, diff) - rDiffSqr
219 Записывает в k1 значение Dot(diff, line.direction)
220 Записывает в discr значение k1*k1 - k0
221 Записывает в root значение std::sqrt(std::max(discr, (Real)0))
222 Записывает в tmp значение -k1 - root
223 Если (tmp > tPos)
225   Записывает в tPos значение tmp
227 Записывает в tmp значение -k1 + root
228 Если (tmp < tNeg)
230   Записывает в tNeg значение tmp
234 Записывает в rDiff значение radius - capsule1.radius
235 Записывает в rDiffSqr значение rDiff*rDiff
236 Записывает в diff значение line.origin - posEnd1
237 Записывает в k0 значение Dot(diff, diff) - rDiffSqr
238 Записывает в k1 значение Dot(diff, line.direction)
239 Записывает в discr значение k1*k1 - k0
240 Записывает в root значение std::sqrt(std::max(discr, (Real)0))
241 Записывает в tmp значение -k1 - root
242 Если (tmp > tPos)
244   Записывает в tPos значение tmp
246 Записывает в tmp значение -k1 + root
247 Если (tmp < tNeg)
249   Записывает в tNeg значение tmp
253 Записывает в diff значение line.origin - negEnd1
254 Записывает в k0 значение Dot(diff, diff) - rDiffSqr
255 Записывает в k1 значение Dot(diff, line.direction)
256 Записывает в discr значение k1*k1 - k0
257 Записывает в root значение std::sqrt(std::max(discr, (Real)0))
258 Записывает в tmp значение -k1 - root
259 Если (tmp > tPos)
261   Записывает в tPos значение tmp
263 Записывает в tmp значение -k1 + root
264 Если (tmp < tNeg)
266   Записывает в tNeg значение tmp
269 Объявляет — Vector3<Real> center = line.origin + ((Real)0.5)*(tPos + tNeg)*line.direction;
272 Объявляет — Real extent;
273 Если (tPos > tNeg)
276   Записывает в extent значение ((Real)0.5)*(tPos - tNeg)
278 Иначе
281   Записывает в extent значение (Real)0
284 Записывает в merge.segment значение Segment3<Real>(center, line.direction, extent)
285 Записывает в merge.radius значение radius
286 Возвращает true
```

<a id="sym-641652"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCircle2.h, строка 18 · function

```
bool gte::GetContainer(int numPoints,Vector2<Real> const * points,Circle2<Real> & circle)
```

AST · строки 18–40

```
20 Записывает в circle.center значение points[0]
21 Цикл — for (int i = 1; i < numPoints; ++i)
23   Обновляет circle.center операцией += с points[i]
25 Обновляет circle.center операцией /= с (Real)numPoints
27 Записывает в circle.radius значение (Real)0
28 Цикл — for (int i = 0; i < numPoints; ++i)
30   Объявляет — Vector2<Real> diff = points[i] - circle.center;
31   Объявляет — Real radiusSqr = Dot(diff, diff);
32   Если (radiusSqr > circle.radius)
34     Записывает в circle.radius значение radiusSqr
38 Записывает в circle.radius значение std::sqrt(circle.radius)
39 Возвращает true
```

<a id="sym-641653"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCircle2.h, строка 44 · function

```
bool gte::InContainer(Vector2<Real> const & point,Circle2<Real> const & circle)
```

AST · строки 44–48

```
46 Объявляет — Vector2<Real> diff = point - circle.center;
47 Возвращает Length(diff) <= circle.radius
```

<a id="sym-641654"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCircle2.h, строка 52 · function

```
bool gte::MergeContainers(Circle2<Real> const & circle0,Circle2<Real> const & circle1,Circle2<Real> & merge)
```

AST · строки 52–80

```
54 Объявляет — Vector2<Real> cenDiff = circle1.center - circle0.center;
55 Объявляет — Real lenSqr = Dot(cenDiff, cenDiff);
56 Объявляет — Real rDiff = circle1.radius - circle0.radius;
57 Объявляет — Real rDiffSqr = rDiff * rDiff;
59 Если (rDiffSqr >= lenSqr)
61   Записывает в merge значение (rDiff >= (Real)0 ? circle1 : circle0)
63 Иначе
65   Объявляет — Real length = std::sqrt(lenSqr);
66   Если (length > (Real)0)
68     Объявляет — Real coeff = (length + rDiff) / (((Real)2)*length);
69     Записывает в merge.center значение circle0.center + coeff * cenDiff
71   Иначе
73     Записывает в merge.center значение circle0.center
76   Записывает в merge.radius значение ((Real)0.5)*(length + circle0.radius + circle1.radius)
79 Возвращает true
```

<a id="sym-641655"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCone.h, строка 16 · function

```
bool gte::InContainer(Vector<N,Real> const & point,Cone<N,Real> const & cone)
```

AST · строки 16–21

```
18 Объявляет — Vector<N, Real> diff = point - cone.ray.origin;
19 Объявляет — Real h = Dot(cone.ray.direction, diff);
20 Возвращает cone.minHeight <= h && h <= cone.maxHeight && h >= cone.cosAngle * Length(diff)
```

<a id="sym-641656"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCylinder3.h, строка 21 · prototype

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Cylinder3<Real> & cylinder)
```

[Разбор связанной реализации](symbols-0642.md#sym-641658)

Комментарий исходника

```
Compute the cylinder axis segment using least-squares fit.  The radius is
the maximum distance from points to the axis.  The height is determined by
projection of points onto the axis and determining the containing interval.
```

<a id="sym-641657"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCylinder3.h, строка 26 · prototype

```
bool gte::InContainer(Vector3<Real> const & point,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0642.md#sym-641659)

Комментарий исходника

```
Test for containment of a point by a cylinder.
```

<a id="sym-641658"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCylinder3.h, строка 30 · function

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Cylinder3<Real> & cylinder)
```

AST · строки 30–71

```
33 Объявляет — ApprOrthogonalLine3<Real> fitter;
34 Вызывает fitter.Fit(numPoints, points)
35 Объявляет — Line3<Real> line = fitter.GetParameters();
37 Объявляет — DCPQuery<Real, Vector3<Real>, Line3<Real>> plQuery;
38 Объявляет — Real maxRadiusSqr = (Real)0;
39 Цикл — for (int i = 0; i < numPoints; ++i)
41   Объявляет — auto result = plQuery(points[i], line);
42   Если (result.sqrDistance > maxRadiusSqr)
44     Записывает в maxRadiusSqr значение result.sqrDistance
48 Объявляет — Vector3<Real> diff = points[0] - line.origin;
49 Объявляет — Real wMin = Dot(line.direction, diff);
50 Объявляет — Real wMax = wMin;
51 Цикл — for (int i = 1; i < numPoints; ++i)
53   Записывает в diff значение points[i] - line.origin
54   Объявляет — Real w = Dot(line.direction, diff);
55   Если (w < wMin)
57     Записывает в wMin значение w
59   Иначе
59     Если (w > wMax)
61       Записывает в wMax значение w
65 Записывает в cylinder.axis.origin значение line.origin + (((Real)0.5)*(wMax + wMin))*line.direction
67 Записывает в cylinder.axis.direction значение line.direction
68 Записывает в cylinder.radius значение std::sqrt(maxRadiusSqr)
69 Записывает в cylinder.height значение wMax - wMin
70 Возвращает true
```

<a id="sym-641659"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContCylinder3.h, строка 74 · function

```
bool gte::InContainer(Vector3<Real> const & point,Cylinder3<Real> const & cylinder)
```

AST · строки 74–85

```
76 Объявляет — Vector3<Real> diff = point - cylinder.axis.origin;
77 Объявляет — Real zProj = Dot(diff, cylinder.axis.direction);
78 Если (std::abs(zProj)*(Real)2 > cylinder.height)
80   Возвращает false
83 Объявляет — Vector3<Real> xyProj = diff - zProj*cylinder.axis.direction;
84 Возвращает Length(xyProj) <= cylinder.radius
```

<a id="sym-641660"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2.h, строка 25 · prototype

```
bool gte::GetContainer(int numPoints,Vector2<Real> const * points,Ellipse2<Real> & ellipse)
```

[Разбор связанной реализации](symbols-0642.md#sym-641663)

Комментарий исходника

```
The input points are fit with a Gaussian distribution.  The center C of the
ellipsoid is chosen to be the mean of the distribution.  The axes of the
ellipsoid are chosen to be the eigenvectors of the covariance matrix M.
The shape of the ellipsoid is determined by the absolute values of the
eigenvalues.  NOTE: The construction is ill-conditioned if the points are
(nearly) collinear.  In this case M has a (nearly) zero eigenvalue, so
inverting M can be a problem numerically.
```

<a id="sym-641661"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2.h, строка 30 · prototype

```
bool gte::InContainer(Vector2<Real> const & point,Ellipse2<Real> const & ellipse)
```

[Разбор связанной реализации](symbols-0642.md#sym-641664)

Комментарий исходника

```
Test for containment of a point inside an ellipse.
```

<a id="sym-641662"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2.h, строка 35 · prototype

```
bool gte::MergeContainers(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1,Ellipse2<Real> & merge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641665)

Комментарий исходника

```
Construct a bounding ellipse for the two input ellipses.  The result is
not necessarily the minimum-area ellipse containing the two ellipses.
```

<a id="sym-641663"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2.h, строка 40 · function

```
bool gte::GetContainer(int numPoints,Vector2<Real> const * points,Ellipse2<Real> & ellipse)
```

AST · строки 40–102

```
46 Объявляет — ApprGaussian2<Real> fitter;
47 Если (fitter.Fit(numPoints, points))
49   Объявляет — OrientedBox2<Real> box = fitter.GetParameters();
53   Цикл — for (int j = 0; j < 2; ++j)
55     Если (box.extent[j] < (Real)0)
57       Записывает в box.extent[j] значение -box.extent[j]
70   Объявляет — Real maxValue = (Real)0;
71   Цикл — for (int i = 0; i < numPoints; ++i)
73     Объявляет — Vector2<Real> diff = points[i] - box.center;
74     Объявляет — Real dot[2] = { Dot(box.axis[0], diff), Dot(box.axis[1], diff) };
80     Объявляет — Real value = box.extent[0] * dot[0] * dot[0] + box.extent[1] * dot[1] * dot[1];
84     Если (value > maxValue)
86       Записывает в maxValue значение value
91   Записывает в ellipse.center значение box.center
92   Цикл — for (int j = 0; j < 2; ++j)
94     Записывает в ellipse.axis[j] значение box.axis[j]
95     Записывает в ellipse.extent[j] значение std::sqrt(maxValue / box.extent[j])
97   Возвращает true
101 Возвращает false
```

<a id="sym-641664"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2.h, строка 105 · function

```
bool gte::InContainer(Vector2<Real> const & point,Ellipse2<Real> const & ellipse)
```

AST · строки 105–112

```
107 Объявляет — Vector2<Real> diff = point - ellipse.center;
108 Объявляет — Vector2<Real> standardized{ Dot(diff, ellipse.axis[0]) / ellipse.extent[0], Dot(diff, ellipse.axis[1]) / ellipse.extent[1] };
111 Возвращает Length(standardized) <= (Real)1
```

<a id="sym-641665"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2.h, строка 115 · function

```
bool gte::MergeContainers(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1,Ellipse2<Real> & merge)
```

AST · строки 115–161

```
119 Записывает в merge.center значение ((Real)0.5)*(ellipse0.center + ellipse1.center)
123 Если (Dot(ellipse0.axis[0], ellipse1.axis[0]) >= (Real)0)
125   Записывает в merge.axis[0] значение ((Real)0.5)*(ellipse0.axis[0] + ellipse1.axis[0])
127 Иначе
129   Записывает в merge.axis[0] значение ((Real)0.5)*(ellipse0.axis[0] - ellipse1.axis[0])
131 Вызывает Normalize(merge.axis[0])
132 Записывает в merge.axis[1] значение -Perp(merge.axis[0])
137 Цикл — for (int j = 0; j < 2; ++j)
140   Объявляет — Line2<Real> line(merge.center, merge.axis[j]);
143   Объявляет — Real min0, max0, min1, max1;
144   Вызывает Project(ellipse0, line, min0, max0)
145   Вызывает Project(ellipse1, line, min1, max1)
149   Объявляет — Real maxIntr = (max0 >= max1 ? max0 : max1);
150   Объявляет — Real minIntr = (min0 <= min1 ? min0 : min1);
154   Обновляет merge.center операцией += с line.direction*(((Real)0.5)*(minIntr + maxIntr))
157   Записывает в merge.extent[j] значение ((Real)0.5)*(maxIntr - minIntr)
160 Возвращает true
```

<a id="sym-641666"></a>

## gte::ContEllipse2MinCR::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 32 · prototype

```
void gte::ContEllipse2MinCR::operator ()(int numPoints,Vector2<Real> const * points,Vector2<Real> const & C,Matrix2x2<Real> const & R,Real D[2]) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641668)

<a id="sym-641667"></a>

## gte::ContEllipse2MinCR::MaxProduct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 36 · prototype

```
void gte::ContEllipse2MinCR::MaxProduct(std::vector<Vector2<Real>> & A,Real D[2])
```

[Разбор связанной реализации](symbols-0642.md#sym-641673)

<a id="sym-641668"></a>

## gte::ContEllipse2MinCR::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 41 · function

```
void gte::ContEllipse2MinCR::operator ()(int numPoints,Vector2<Real> const * points,Vector2<Real> const & C,Matrix2x2<Real> const & R,Real D[2]) const
```

AST · строки 41–105

```
47 Объявляет — std::vector<Vector2<Real>> A(numPoints);
48 Цикл — for (int i = 0; i < numPoints; ++i)
50   Объявляет — Vector2<Real> diff = points[i] - C;
51   Объявляет — Vector2<Real> prod = diff*R;
52   Записывает в A[i] значение prod * prod
60 Вызывает std::sort(A.begin(), A.end(), [](Vector2<Real> const& P0, Vector2<Real> const& P1) { if (P0[0] > P1[0]) { return true; } if (P0[0] < P1[0]) { return false; } return P0[1] > P1[1]; } )
68 Объявляет — auto end = std::unique(A.begin(), A.end(), [](Vector2<Real> const& P0, Vector2<Real> const& P1) { return P0[0] == P1[0]; } );
74 Вызывает A.erase(end, A.end())
80 Вызывает std::sort(A.begin(), A.end(), [](Vector2<Real> const& P0, Vector2<Real> const& P1) { if (P0[1] > P1[1]) { return true; } if (P0[1] < P1[1]) { return false; } return P0[0] > P1[0]; } )
96 Записывает в end значение std::unique(A.begin(), A.end(), [](Vector2<Real> const& P0, Vector2<Real> const& P1) { return P0[1] == P1[1]; } )
102 Вызывает A.erase(end, A.end())
104 Вызывает MaxProduct(A, D)
```

<a id="sym-641669"></a>

## gte::ContEllipse2MinCR::operator ()::__anon3fae865c0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 62 · function

```
gte::ContEllipse2MinCR::operator ()::__anon3fae865c0102(Vector2<Real> const& P0, Vector2<Real> const& P1)
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — []
63 Если (P0[0] > P1[0])
63   Возвращает true
64 Если (P0[0] < P1[0])
64   Возвращает false
65 Возвращает P0[1] > P1[1]
```

<a id="sym-641670"></a>

## gte::ContEllipse2MinCR::operator ()::__anon3fae865c0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 70 · function

```
gte::ContEllipse2MinCR::operator ()::__anon3fae865c0202(Vector2<Real> const& P0, Vector2<Real> const& P1)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Возвращает P0[0] == P1[0]
```

<a id="sym-641671"></a>

## gte::ContEllipse2MinCR::operator ()::__anon3fae865c0302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 82 · function

```
gte::ContEllipse2MinCR::operator ()::__anon3fae865c0302(Vector2<Real> const& P0, Vector2<Real> const& P1)
```

Лямбда AST · строки 82–94

```
81 Захват лямбды — []
83 Если (P0[1] > P1[1])
85   Возвращает true
88 Если (P0[1] < P1[1])
90   Возвращает false
93 Возвращает P0[0] > P1[0]
```

<a id="sym-641672"></a>

## gte::ContEllipse2MinCR::operator ()::__anon3fae865c0402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 98 · function

```
gte::ContEllipse2MinCR::operator ()::__anon3fae865c0402(Vector2<Real> const& P0, Vector2<Real> const& P1)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает P0[1] == P1[1]
```

<a id="sym-641673"></a>

## gte::ContEllipse2MinCR::MaxProduct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipse2MinCR.h, строка 108 · function

```
void gte::ContEllipse2MinCR::MaxProduct(std::vector<Vector2<Real>> & A,Real D[2])
```

AST · строки 108–230

```
113 Объявляет — int numConstraints = static_cast<int>(A.size());
114 Объявляет — std::vector<bool> used(A.size());
115 Вызывает std::fill(used.begin(), used.end(), false)
123 Объявляет — int i, iYMin = -1;
124 Объявляет — int iXMin = -1;
125 Объявляет — Real axMax = (Real)0, ayMax = (Real)0;
126 Цикл — for (i = 0; i < numConstraints; ++i)
130   Если (A[i][0] > axMax)
132     Записывает в axMax значение A[i][0]
133     Записывает в iXMin значение i
138   Если (A[i][1] > ayMax)
140     Записывает в ayMax значение A[i][1]
141     Записывает в iYMin значение i
144 Вызывает LogAssert(iXMin != -1 && iYMin != -1, "Unexpected condition.")
145 Записывает в used[iYMin] значение true
151 Объявляет — Real x0 = (Real)0, xMax = ((Real)1) / axMax;
152 Объявляет — int j;
153 Цикл — for (j = 0; j < numConstraints; ++j)
158   Объявляет — Real x1 = xMax;
159   Объявляет — int line = -1;
160   Цикл — for (i = 0; i < numConstraints; ++i)
162     Если (!used[i])
171       Объявляет — Real det = DotPerp(A[iYMin], A[i]);
172       Если (det < (Real)0)
178         Записывает в D[0] значение (A[i][1] - A[iYMin][1]) / det
179         Если (x0 < D[0] && D[0] <= x1)
181           Записывает в line значение i
182           Записывает в x1 значение D[0]
199   Если ((Real)0.5 < A[iYMin][0] * x0)
203     Записывает в D[0] значение x0
204     Записывает в D[1] значение ((Real)1 - A[iYMin][0] * D[0]) / A[iYMin][1]
205     Выходит из ближайшего цикла или switch — break;
209   Если ((Real)0.5 < A[iYMin][0] * x1)
215     Записывает в D[0] значение ((Real)0.5) / A[iYMin][0]
216     Записывает в D[1] значение ((Real)0.5) / A[iYMin][1]
217     Выходит из ближайшего цикла или switch — break;
222   Вызывает LogAssert(line != -1, "Unexpected condition.")
223   Записывает в x0 значение x1
224   Записывает в x1 значение xMax
225   Записывает в used[line] значение true
226   Записывает в iYMin значение line
229 Вызывает LogAssert(j < numConstraints, "Unexpected condition.")
```

<a id="sym-641674"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3.h, строка 27 · prototype

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Ellipsoid3<Real> & ellipsoid)
```

[Разбор связанной реализации](symbols-0642.md#sym-641677)

Комментарий исходника

```
The input points are fit with a Gaussian distribution.  The center C of the
ellipsoid is chosen to be the mean of the distribution.  The axes of the
ellipsoid are chosen to be the eigenvectors of the covariance matrix M.
The shape of the ellipsoid is determined by the absolute values of the
eigenvalues.  NOTE: The construction is ill-conditioned if the points are
(nearly) collinear or (nearly) planar.  In this case M has a (nearly) zero
eigenvalue, so inverting M is problematic.
```

<a id="sym-641675"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3.h, строка 32 · prototype

```
bool gte::InContainer(Vector3<Real> const & point,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0642.md#sym-641678)

Комментарий исходника

```
Test for containment of a point inside an ellipsoid.
```

<a id="sym-641676"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3.h, строка 38 · prototype

```
bool gte::MergeContainers(Ellipsoid3<Real> const & ellipsoid0,Ellipsoid3<Real> const & ellipsoid1,Ellipsoid3<Real> & merge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641679)

Комментарий исходника

```
Construct a bounding ellipsoid for the two input ellipsoids.  The result is
not necessarily the minimum-volume ellipsoid containing the two ellipsoids.
```

<a id="sym-641677"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3.h, строка 43 · function

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Ellipsoid3<Real> & ellipsoid)
```

AST · строки 43–106

```
49 Объявляет — ApprGaussian3<Real> fitter;
50 Если (fitter.Fit(numPoints, points))
52   Объявляет — OrientedBox3<Real> box = fitter.GetParameters();
56   Цикл — for (int j = 0; j < 3; ++j)
58     Если (box.extent[j] < (Real)0)
60       Записывает в box.extent[j] значение -box.extent[j]
73   Объявляет — Real maxValue = (Real)0;
74   Цикл — for (int i = 0; i < numPoints; ++i)
76     Объявляет — Vector3<Real> diff = points[i] - box.center;
77     Объявляет — Real dot[3] = { Dot(box.axis[0], diff), Dot(box.axis[1], diff), Dot(box.axis[2], diff) };
84     Объявляет — Real value = box.extent[0] * dot[0] * dot[0] + box.extent[1] * dot[1] * dot[1] + box.extent[2] * dot[2] * dot[2];
89     Если (value > maxValue)
91       Записывает в maxValue значение value
96   Записывает в ellipsoid.center значение box.center
97   Цикл — for (int j = 0; j < 3; ++j)
99     Записывает в ellipsoid.axis[j] значение box.axis[j]
100     Записывает в ellipsoid.extent[j] значение std::sqrt(maxValue / box.extent[j])
102   Возвращает true
105 Возвращает false
```

<a id="sym-641678"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3.h, строка 109 · function

```
bool gte::InContainer(Vector3<Real> const & point,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 109–118

```
112 Объявляет — Vector3<Real> diff = point - ellipsoid.center;
113 Объявляет — Vector3<Real> standardized{ Dot(diff, ellipsoid.axis[0]) / ellipsoid.extent[0], Dot(diff, ellipsoid.axis[1]) / ellipsoid.extent[1], Dot(diff, ellipsoid.axis[2]) / ellipsoid.extent[2] };
117 Возвращает Length(standardized) <= (Real)1
```

<a id="sym-641679"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3.h, строка 121 · function

```
bool gte::MergeContainers(Ellipsoid3<Real> const & ellipsoid0,Ellipsoid3<Real> const & ellipsoid1,Ellipsoid3<Real> & merge)
```

AST · строки 121–178

```
125 Записывает в merge.center значение ((Real)0.5)*(ellipsoid0.center + ellipsoid1.center)
129 Объявляет — Matrix3x3<Real> rot0, rot1;
130 Вызывает rot0.SetCol(0, ellipsoid0.axis[0])
131 Вызывает rot0.SetCol(1, ellipsoid0.axis[1])
132 Вызывает rot0.SetCol(2, ellipsoid0.axis[2])
133 Вызывает rot1.SetCol(0, ellipsoid1.axis[0])
134 Вызывает rot1.SetCol(1, ellipsoid1.axis[1])
135 Вызывает rot1.SetCol(2, ellipsoid1.axis[2])
136 Объявляет — Quaternion<Real> q0 = Rotation<3, Real>(rot0);
137 Объявляет — Quaternion<Real> q1 = Rotation<3, Real>(rot1);
138 Если (Dot(q0, q1) < (Real)0)
140   Записывает в q1 значение -q1
143 Объявляет — Quaternion<Real> q = q0 + q1;
144 Вызывает Normalize(q)
145 Объявляет — Matrix3x3<Real> rot = Rotation<3, Real>(q);
146 Цикл — for (int j = 0; j < 3; ++j)
148   Записывает в merge.axis[j] значение rot.GetCol(j)
154 Цикл — for (int i = 0; i < 3; ++i)
157   Объявляет — Line3<Real> line(merge.center, merge.axis[i]);
160   Объявляет — Real min0, max0, min1, max1;
161   Вызывает Project(ellipsoid0, line, min0, max0)
162   Вызывает Project(ellipsoid1, line, min1, max1)
166   Объявляет — Real maxIntr = (max0 >= max1 ? max0 : max1);
167   Объявляет — Real minIntr = (min0 <= min1 ? min0 : min1);
171   Обновляет merge.center операцией += с line.direction*(((Real)0.5)*(minIntr + maxIntr))
174   Записывает в merge.extent[i] значение ((Real)0.5)*(maxIntr - minIntr)
177 Возвращает true
```

<a id="sym-641680"></a>

## gte::ContEllipsoid3MinCR::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 32 · prototype

```
void gte::ContEllipsoid3MinCR::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> const & C,Matrix3x3<Real> const & R,Real D[3])
```

[Разбор связанной реализации](symbols-0642.md#sym-641684)

<a id="sym-641681"></a>

## gte::ContEllipsoid3MinCR::FindEdgeMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 36 · prototype

```
void gte::ContEllipsoid3MinCR::FindEdgeMax(std::vector<Vector3<Real>> & A,int & plane0,int & plane1,Real D[3])
```

[Разбор связанной реализации](symbols-0642.md#sym-641685)

<a id="sym-641682"></a>

## gte::ContEllipsoid3MinCR::FindFacetMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 39 · prototype

```
void gte::ContEllipsoid3MinCR::FindFacetMax(std::vector<Vector3<Real>> & A,int & plane0,Real D[3])
```

[Разбор связанной реализации](symbols-0642.md#sym-641686)

<a id="sym-641683"></a>

## gte::ContEllipsoid3MinCR::MaxProduct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 42 · prototype

```
void gte::ContEllipsoid3MinCR::MaxProduct(std::vector<Vector3<Real>> & A,Real D[3])
```

[Разбор связанной реализации](symbols-0642.md#sym-641687)

<a id="sym-641684"></a>

## gte::ContEllipsoid3MinCR::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 47 · function

```
void gte::ContEllipsoid3MinCR::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> const & C,Matrix3x3<Real> const & R,Real D[3])
```

AST · строки 47–65

```
53 Объявляет — std::vector<Vector3<Real>> A(numPoints);
54 Цикл — for (int i = 0; i < numPoints; ++i)
56   Объявляет — Vector3<Real> diff = points[i] - C;
57   Объявляет — Vector3<Real> prod = diff*R;
58   Записывает в A[i] значение prod * prod
64 Вызывает MaxProduct(A, D)
```

<a id="sym-641685"></a>

## gte::ContEllipsoid3MinCR::FindEdgeMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 68 · function

```
void gte::ContEllipsoid3MinCR::FindEdgeMax(std::vector<Vector3<Real>> & A,int & plane0,int & plane1,Real D[3])
```

AST · строки 68–173

```
72 Объявляет — Real xDir = A[plane0][1] * A[plane1][2] - A[plane1][1] * A[plane0][2];
73 Объявляет — Real yDir = A[plane0][2] * A[plane1][0] - A[plane1][2] * A[plane0][0];
74 Объявляет — Real zDir = A[plane0][0] * A[plane1][1] - A[plane1][0] * A[plane0][1];
77 Объявляет — Real a0 = D[0] * D[1] * zDir + D[0] * D[2] * yDir + D[1] * D[2] * xDir;
78 Объявляет — Real a1 = ((Real)2)*(D[2] * xDir*yDir + D[1] * xDir*zDir + D[0] * yDir*zDir);
79 Объявляет — Real a2 = ((Real)3)*(xDir*yDir*zDir);
82 Объявляет — Real tFinal;
83 Если (a2 != (Real)0)
85   Объявляет — Real invA2 = ((Real)1) / a2;
86   Объявляет — Real discr = a1*a1 - ((Real)4)*a0*a2;
87   Записывает в discr значение std::sqrt(std::max(discr, (Real)0))
88   Записывает в tFinal значение -((Real)0.5)*(a1 + discr)*invA2
89   Если (a1 + ((Real)2)*a2*tFinal > (Real)0)
91     Записывает в tFinal значение ((Real)0.5)*(-a1 + discr)*invA2
94 Иначе
94   Если (a1 != (Real)0)
96     Записывает в tFinal значение -a0 / a1
98   Иначе
98     Если (a0 != (Real)0)
100       Объявляет — Real fmax = std::numeric_limits<Real>::max();
101       Записывает в tFinal значение (a0 >= (Real)0 ? fmax : -fmax)
103     Иначе
105       Завершает вызов без значения
108 Если (tFinal < (Real)0)
111   Записывает в tFinal значение -tFinal
112   Записывает в xDir значение -xDir
113   Записывает в yDir значение -yDir
114   Записывает в zDir значение -zDir
118 Объявляет — Real tMax = tFinal;
119 Объявляет — int plane2 = -1;
120 Объявляет — int numPoints = static_cast<int>(A.size());
121 Цикл — for (int i = 0; i < numPoints; ++i)
123   Если (i == plane0 || i == plane1)
125     Переходит к следующей итерации — continue;
128   Объявляет — Real norDotDir = A[i][0] * xDir + A[i][1] * yDir + A[i][2] * zDir;
129   Если (norDotDir <= (Real)0)
131     Переходит к следующей итерации — continue;
139   Объявляет — Real numer = (Real)1 - A[i][0] * D[0] - A[i][1] * D[1] - A[i][2] * D[2];
140   Если (numer < (Real)0)
142     Вызывает LogError("Unexpected condition.")
143     Записывает в plane2 значение i
144     Записывает в tMax значение (Real)0
145     Выходит из ближайшего цикла или switch — break;
148   Объявляет — Real t = numer / norDotDir;
149   Если (0 <= t && t < tMax)
151     Записывает в plane2 значение i
152     Записывает в tMax значение t
156 Обновляет D[0] операцией += с tMax*xDir
157 Обновляет D[1] операцией += с tMax*yDir
158 Обновляет D[2] операцией += с tMax*zDir
160 Если (tMax == tFinal)
162   Завершает вызов без значения
165 Если (tMax > (Real)0)
167   Записывает в plane0 значение plane2
168   Вызывает FindFacetMax(A, plane0, D)
169   Завершает вызов без значения
```

<a id="sym-641686"></a>

## gte::ContEllipsoid3MinCR::FindFacetMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 176 · function

```
void gte::ContEllipsoid3MinCR::FindFacetMax(std::vector<Vector3<Real>> & A,int & plane0,Real D[3])
```

AST · строки 176–285

```
179 Объявляет — Real tFinal, xDir, yDir, zDir;
181 Если (A[plane0][0] > (Real)0 && A[plane0][1] > (Real)0 && A[plane0][2] > (Real)0)
186   Объявляет — Real oneThird = ((Real)1) / (Real)3;
187   Объявляет — Real xMax = oneThird / A[plane0][0];
188   Объявляет — Real yMax = oneThird / A[plane0][1];
189   Объявляет — Real zMax = oneThird / A[plane0][2];
192   Записывает в tFinal значение (Real)1
193   Записывает в xDir значение xMax - D[0]
194   Записывает в yDir значение yMax - D[1]
195   Записывает в zDir значение zMax - D[2]
197 Иначе
199   Записывает в tFinal значение std::numeric_limits<Real>::max()
201   Если (A[plane0][0] > (Real)0)
203     Записывает в xDir значение (Real)0
205   Иначе
207     Записывает в xDir значение (Real)1
210   Если (A[plane0][1] > (Real)0)
212     Записывает в yDir значение (Real)0
214   Иначе
216     Записывает в yDir значение (Real)1
219   Если (A[plane0][2] > (Real)0)
221     Записывает в zDir значение (Real)0
223   Иначе
225     Записывает в zDir значение (Real)1
230 Объявляет — Real tMax = tFinal;
231 Объявляет — int plane1 = -1;
232 Объявляет — int numPoints = static_cast<int>(A.size());
233 Цикл — for (int i = 0; i < numPoints; ++i)
235   Если (i == plane0)
237     Переходит к следующей итерации — continue;
240   Объявляет — Real norDotDir = A[i][0] * xDir + A[i][1] * yDir + A[i][2] * zDir;
241   Если (norDotDir <= (Real)0)
243     Переходит к следующей итерации — continue;
251   Объявляет — Real numer = (Real)1 - A[i][0] * D[0] - A[i][1] * D[1] - A[i][2] * D[2];
252   Если (numer < (Real)0)
254     Вызывает LogError("Unexpected condition.")
255     Записывает в plane1 значение i
256     Записывает в tMax значение (Real)0
257     Выходит из ближайшего цикла или switch — break;
260   Объявляет — Real t = numer / norDotDir;
261   Если (0 <= t && t < tMax)
263     Записывает в plane1 значение i
264     Записывает в tMax значение t
268 Обновляет D[0] операцией += с tMax*xDir
269 Обновляет D[1] операцией += с tMax*yDir
270 Обновляет D[2] операцией += с tMax*zDir
272 Если (tMax == (Real)1)
274   Завершает вызов без значения
277 Если (tMax > (Real)0)
279   Записывает в plane0 значение plane1
280   Вызывает FindFacetMax(A, plane0, D)
281   Завершает вызов без значения
284 Вызывает FindEdgeMax(A, plane0, plane1, D)
```

<a id="sym-641687"></a>

## gte::ContEllipsoid3MinCR::MaxProduct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContEllipsoid3MinCR.h, строка 288 · function

```
void gte::ContEllipsoid3MinCR::MaxProduct(std::vector<Vector3<Real>> & A,Real D[3])
```

AST · строки 288–328

```
298 Объявляет — std::mt19937 mte;
299 Объявляет — std::uniform_real_distribution<Real> rnd((Real)0, (Real)1);
300 Объявляет — Real maxJitter = (Real)1e-12;
301 Объявляет — int numPoints = static_cast<int>(A.size());
302 Объявляет — int i;
303 Цикл — for (i = 0; i < numPoints; ++i)
305   Обновляет A[i][0] операцией += с maxJitter*rnd(mte)
306   Обновляет A[i][1] операцией += с maxJitter*rnd(mte)
307   Обновляет A[i][2] операцией += с maxJitter*rnd(mte)
311 Объявляет — int plane = -1;
312 Объявляет — Real zmax = (Real)0;
313 Цикл — for (i = 0; i < numPoints; ++i)
315   Если (A[i][2] > zmax)
317     Записывает в zmax значение A[i][2]
318     Записывает в plane значение i
321 Вызывает LogAssert(plane != -1, "Unexpected condition.")
324 Записывает в D[0] значение (Real)0
325 Записывает в D[1] значение (Real)0
326 Записывает в D[2] значение ((Real)1) / zmax
327 Вызывает FindFacetMax(A, plane, D)
```

<a id="sym-641688"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox2.h, строка 19 · prototype

```
bool gte::GetContainer(int numPoints,Vector2<Real> const * points,OrientedBox2<Real> & box)
```

[Разбор связанной реализации](symbols-0642.md#sym-641691)

Комментарий исходника

```
Compute an oriented bounding box of the points.  The box center is the
average of the points.  The box axes are the eigenvectors of the covariance
matrix.
```

<a id="sym-641689"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox2.h, строка 26 · prototype

```
bool gte::InContainer(Vector2<Real> const & point,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0642.md#sym-641692)

Комментарий исходника

```
Test for containment.  Let X = C + y0*U0 + y1*U1 where C is the box center
and U0 and U1 are the orthonormal axes of the box.  X is in the box when
|y_i| <= E_i for all i, where E_i are the extents of the box.
```

<a id="sym-641690"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox2.h, строка 32 · prototype

```
bool gte::MergeContainers(OrientedBox2<Real> const & box0,OrientedBox2<Real> const & box1,OrientedBox2<Real> & merge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641693)

Комментарий исходника

```
Construct an oriented box that contains two other oriented boxes.  The
result is not guaranteed to be the minimum area box containing the input
boxes.
```

<a id="sym-641691"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox2.h, строка 37 · function

```
bool gte::GetContainer(int numPoints,Vector2<Real> const * points,OrientedBox2<Real> & box)
```

AST · строки 37–81

```
41 Объявляет — ApprGaussian2<Real> fitter;
42 Если (fitter.Fit(numPoints, points))
44   Записывает в box значение fitter.GetParameters()
52   Объявляет — Vector2<Real> diff = points[0] - box.center;
53   Объявляет — Vector2<Real> pmin{ Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
54   Объявляет — Vector2<Real> pmax = pmin;
55   Цикл — for (int i = 1; i < numPoints; ++i)
57     Записывает в diff значение points[i] - box.center
58     Цикл — for (int j = 0; j < 2; ++j)
60       Объявляет — Real dot = Dot(diff, box.axis[j]);
61       Если (dot < pmin[j])
63         Записывает в pmin[j] значение dot
65       Иначе
65         Если (dot > pmax[j])
67           Записывает в pmax[j] значение dot
72   Цикл — for (int j = 0; j < 2; ++j)
74     Обновляет box.center операцией += с (((Real)0.5)*(pmin[j] + pmax[j]))*box.axis[j]
75     Записывает в box.extent[j] значение ((Real)0.5)*(pmax[j] - pmin[j])
77   Возвращает true
80 Возвращает false
```

<a id="sym-641692"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox2.h, строка 84 · function

```
bool gte::InContainer(Vector2<Real> const & point,OrientedBox2<Real> const & box)
```

AST · строки 84–96

```
86 Объявляет — Vector2<Real> diff = point - box.center;
87 Цикл — for (int i = 0; i < 2; ++i)
89   Объявляет — Real coeff = Dot(diff, box.axis[i]);
90   Если (std::abs(coeff) > box.extent[i])
92     Возвращает false
95 Возвращает true
```

<a id="sym-641693"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox2.h, строка 99 · function

```
bool gte::MergeContainers(OrientedBox2<Real> const & box0,OrientedBox2<Real> const & box1,OrientedBox2<Real> & merge)
```

AST · строки 99–183

```
105 Записывает в merge.center значение ((Real)0.5)*(box0.center + box1.center)
110 Если (Dot(box0.axis[0], box1.axis[0]) >= (Real)0)
112   Записывает в merge.axis[0] значение ((Real)0.5)*(box0.axis[0] + box1.axis[0])
114 Иначе
116   Записывает в merge.axis[0] значение ((Real)0.5)*(box0.axis[0] - box1.axis[0])
118 Вызывает Normalize(merge.axis[0])
119 Записывает в merge.axis[1] значение -Perp(merge.axis[0])
132 Объявляет — std::array<Vector2<Real>, 4> vertex;
133 Объявляет — Vector2<Real> pmin{ (Real)0, (Real)0 };
134 Объявляет — Vector2<Real> pmax{ (Real)0, (Real)0 };
136 Вызывает box0.GetVertices(vertex)
137 Цикл — for (int i = 0; i < 4; ++i)
139   Объявляет — Vector2<Real> diff = vertex[i] - merge.center;
140   Цикл — for (int j = 0; j < 2; ++j)
142     Объявляет — Real dot = Dot(diff, merge.axis[j]);
143     Если (dot > pmax[j])
145       Записывает в pmax[j] значение dot
147     Иначе
147       Если (dot < pmin[j])
149         Записывает в pmin[j] значение dot
154 Вызывает box1.GetVertices(vertex)
155 Цикл — for (int i = 0; i < 4; ++i)
157   Объявляет — Vector2<Real> diff = vertex[i] - merge.center;
158   Цикл — for (int j = 0; j < 2; ++j)
160     Объявляет — Real dot = Dot(diff, merge.axis[j]);
161     Если (dot > pmax[j])
163       Записывает в pmax[j] значение dot
165     Иначе
165       Если (dot < pmin[j])
167         Записывает в pmin[j] значение dot
175 Объявляет — Real const half = (Real)0.5;
176 Цикл — for (int j = 0; j < 2; ++j)
178   Обновляет merge.center операцией += с half*(pmax[j] + pmin[j])*merge.axis[j]
179   Записывает в merge.extent[j] значение half*(pmax[j] - pmin[j])
182 Возвращает true
```

<a id="sym-641694"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox3.h, строка 21 · prototype

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,OrientedBox3<Real> & box)
```

[Разбор связанной реализации](symbols-0642.md#sym-641697)

Комментарий исходника

```
Compute an oriented bounding box of the points.  The box center is the
average of the points.  The box axes are the eigenvectors of the covariance
matrix.
```

<a id="sym-641695"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox3.h, строка 28 · prototype

```
bool gte::InContainer(Vector3<Real> const & point,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0642.md#sym-641698)

Комментарий исходника

```
Test for containment.  Let X = C + y0*U0 + y1*U1 + y2*U2 where C is the
box center and U0, U1, U2 are the orthonormal axes of the box.  X is in
the box if |y_i| <= E_i for all i where E_i are the extents of the box.
```

<a id="sym-641696"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox3.h, строка 34 · prototype

```
bool gte::MergeContainers(OrientedBox3<Real> const & box0,OrientedBox3<Real> const & box1,OrientedBox3<Real> & merge)
```

[Разбор связанной реализации](symbols-0642.md#sym-641699)

Комментарий исходника

```
Construct an oriented box that contains two other oriented boxes.  The
result is not guaranteed to be the minimum volume box containing the
input boxes.
```

<a id="sym-641697"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox3.h, строка 39 · function

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,OrientedBox3<Real> & box)
```

AST · строки 39–85

```
43 Объявляет — ApprGaussian3<Real> fitter;
44 Если (fitter.Fit(numPoints, points))
46   Записывает в box значение fitter.GetParameters()
55   Объявляет — Vector3<Real> diff = points[0] - box.center;
56   Объявляет — Vector3<Real> pmin{ Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
58   Объявляет — Vector3<Real> pmax = pmin;
59   Цикл — for (int i = 1; i < numPoints; ++i)
61     Записывает в diff значение points[i] - box.center
62     Цикл — for (int j = 0; j < 3; ++j)
64       Объявляет — Real dot = Dot(diff, box.axis[j]);
65       Если (dot < pmin[j])
67         Записывает в pmin[j] значение dot
69       Иначе
69         Если (dot > pmax[j])
71           Записывает в pmax[j] значение dot
76   Цикл — for (int j = 0; j < 3; ++j)
78     Обновляет box.center операцией += с (((Real)0.5)*(pmin[j] + pmax[j]))*box.axis[j]
79     Записывает в box.extent[j] значение ((Real)0.5)*(pmax[j] - pmin[j])
81   Возвращает true
84 Возвращает false
```

<a id="sym-641698"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox3.h, строка 88 · function

```
bool gte::InContainer(Vector3<Real> const & point,OrientedBox3<Real> const & box)
```

AST · строки 88–100

```
90 Объявляет — Vector3<Real> diff = point - box.center;
91 Цикл — for (int i = 0; i < 3; ++i)
93   Объявляет — Real coeff = Dot(diff, box.axis[i]);
94   Если (std::abs(coeff) > box.extent[i])
96     Возвращает false
99 Возвращает true
```

<a id="sym-641699"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContOrientedBox3.h, строка 103 · function

```
bool gte::MergeContainers(OrientedBox3<Real> const & box0,OrientedBox3<Real> const & box1,OrientedBox3<Real> & merge)
```

AST · строки 103–201

```
109 Записывает в merge.center значение ((Real)0.5)*(box0.center + box1.center)
117 Объявляет — Matrix3x3<Real> rot0, rot1;
118 Вызывает rot0.SetCol(0, box0.axis[0])
119 Вызывает rot0.SetCol(1, box0.axis[1])
120 Вызывает rot0.SetCol(2, box0.axis[2])
121 Вызывает rot1.SetCol(0, box1.axis[0])
122 Вызывает rot1.SetCol(1, box1.axis[1])
123 Вызывает rot1.SetCol(2, box1.axis[2])
124 Объявляет — Quaternion<Real> q0 = Rotation<3, Real>(rot0);
125 Объявляет — Quaternion<Real> q1 = Rotation<3, Real>(rot1);
126 Если (Dot(q0, q1) < (Real)0)
128   Записывает в q1 значение -q1
131 Объявляет — Quaternion<Real> q = q0 + q1;
132 Вызывает Normalize(q)
133 Объявляет — Matrix3x3<Real> rot = Rotation<3, Real>(q);
134 Цикл — for (int j = 0; j < 3; ++j)
136   Записывает в merge.axis[j] значение rot.GetCol(j)
150 Объявляет — std::array<Vector3<Real>, 8> vertex;
151 Объявляет — Vector3<Real> pmin{ (Real)0, (Real)0, (Real)0 };
152 Объявляет — Vector3<Real> pmax{ (Real)0, (Real)0, (Real)0 };
154 Вызывает box0.GetVertices(vertex)
155 Цикл — for (int i = 0; i < 8; ++i)
157   Объявляет — Vector3<Real> diff = vertex[i] - merge.center;
158   Цикл — for (int j = 0; j < 3; ++j)
160     Объявляет — Real dot = Dot(diff, merge.axis[j]);
161     Если (dot > pmax[j])
163       Записывает в pmax[j] значение dot
165     Иначе
165       Если (dot < pmin[j])
167         Записывает в pmin[j] значение dot
172 Вызывает box1.GetVertices(vertex)
173 Цикл — for (int i = 0; i < 8; ++i)
175   Объявляет — Vector3<Real> diff = vertex[i] - merge.center;
176   Цикл — for (int j = 0; j < 3; ++j)
178     Объявляет — Real dot = Dot(diff, merge.axis[j]);
179     Если (dot > pmax[j])
181       Записывает в pmax[j] значение dot
183     Иначе
183       Если (dot < pmin[j])
185         Записывает в pmin[j] значение dot
193 Объявляет — Real const half = (Real)0.5;
194 Цикл — for (int j = 0; j < 3; ++j)
196   Обновляет merge.center операцией += с half*(pmax[j] + pmin[j])*merge.axis[j]
197   Записывает в merge.extent[j] значение half*(pmax[j] - pmin[j])
200 Возвращает true
```

<a id="sym-641700"></a>

## gte::PointInPolygon2::PointInPolygon2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 26 · prototype

```
gte::PointInPolygon2::PointInPolygon2(int numPoints,Vector2<Real> const * points)
```

[Разбор связанной реализации](symbols-0642.md#sym-641706)

Комментарий исходника

```
The class object stores a copy of 'points', so be careful about the
persistence of 'points' when you have created a PointInPolygon2 object.
```

<a id="sym-641701"></a>

## gte::PointInPolygon2::Contains

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 29 · prototype

```
bool gte::PointInPolygon2::Contains(Vector2<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641707)

Комментарий исходника

```
Simple polygons (ray-intersection counting).
```

<a id="sym-641702"></a>

## gte::PointInPolygon2::ContainsConvexOrderN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 35 · prototype

```
bool gte::PointInPolygon2::ContainsConvexOrderN(Vector2<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641708)

Комментарий исходника

```
O(N) algorithm (which-side-of-edge tests)
```

<a id="sym-641703"></a>

## gte::PointInPolygon2::ContainsConvexOrderLogN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 38 · prototype

```
bool gte::PointInPolygon2::ContainsConvexOrderLogN(Vector2<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641709)

Комментарий исходника

```
O(log N) algorithm (bisection and recursion, like BSP tree)
```

<a id="sym-641704"></a>

## gte::PointInPolygon2::ContainsQuadrilateral

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 44 · prototype

```
bool gte::PointInPolygon2::ContainsQuadrilateral(Vector2<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641710)

Комментарий исходника

```
The polygon must have exactly four vertices.  This method is like the
O(log N) and uses three which-side-of-segment test instead of four
which-side-of-edge tests.  If the polygon does not have four vertices,
the function returns false.
```

<a id="sym-641705"></a>

## gte::PointInPolygon2::SubContainsPoint

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 48 · prototype

```
bool gte::PointInPolygon2::SubContainsPoint(Vector2<Real> const & p,int i0,int i1) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641711)

Комментарий исходника

```
For recursion in ContainsConvexOrderLogN.
```

<a id="sym-641706"></a>

## gte::PointInPolygon2::PointInPolygon2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 56 · function

```
gte::PointInPolygon2::PointInPolygon2(int numPoints,Vector2<Real> const * points)
```

AST · строки 56–62

```
58 Инициализирует — : mNumPoints(numPoints), mPoints(points)
61 Пустое тело функции.
```

<a id="sym-641707"></a>

## gte::PointInPolygon2::Contains

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 65 · function

```
bool gte::PointInPolygon2::Contains(Vector2<Real> const & p) const
```

AST · строки 65–97

```
67 Объявляет — bool inside = false;
68 Цикл — for (int i = 0, j = mNumPoints - 1; i < mNumPoints; j = i++)
70   Объявляет — Vector2<Real> const& U0 = mPoints[i];
71   Объявляет — Vector2<Real> const& U1 = mPoints[j];
72   Объявляет — Real rhs, lhs;
74   Если (p[1] < U1[1])
76     Если (U0[1] <= p[1])
78       Записывает в lhs значение (p[1] - U0[1])*(U1[0] - U0[0])
79       Записывает в rhs значение (p[0] - U0[0])*(U1[1] - U0[1])
80       Если (lhs > rhs)
82         Записывает в inside значение !inside
86   Иначе
86     Если (p[1] < U0[1])
88       Записывает в lhs значение (p[1] - U0[1])*(U1[0] - U0[0])
89       Записывает в rhs значение (p[0] - U0[0])*(U1[1] - U0[1])
90       Если (lhs < rhs)
92         Записывает в inside значение !inside
96 Возвращает inside
```

<a id="sym-641708"></a>

## gte::PointInPolygon2::ContainsConvexOrderN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 100 · function

```
bool gte::PointInPolygon2::ContainsConvexOrderN(Vector2<Real> const & p) const
```

AST · строки 100–114

```
102 Цикл — for (int i1 = 0, i0 = mNumPoints - 1; i1 < mNumPoints; i0 = i1++)
104   Объявляет — Real nx = mPoints[i1][1] - mPoints[i0][1];
105   Объявляет — Real ny = mPoints[i0][0] - mPoints[i1][0];
106   Объявляет — Real dx = p[0] - mPoints[i0][0];
107   Объявляет — Real dy = p[1] - mPoints[i0][1];
108   Если (nx*dx + ny*dy >(Real)0)
110     Возвращает false
113 Возвращает true
```

<a id="sym-641709"></a>

## gte::PointInPolygon2::ContainsConvexOrderLogN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 117 · function

```
bool gte::PointInPolygon2::ContainsConvexOrderLogN(Vector2<Real> const & p) const
```

Возвращает результат SubContainsPoint с аргументами p, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–121

```
120 Возвращает SubContainsPoint(p, 0, 0)
```

<a id="sym-641710"></a>

## gte::PointInPolygon2::ContainsQuadrilateral

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 124 · function

```
bool gte::PointInPolygon2::ContainsQuadrilateral(Vector2<Real> const & p) const
```

AST · строки 124–176

```
127 Если (mNumPoints != 4)
129   Возвращает false
132 Объявляет — Real nx = mPoints[2][1] - mPoints[0][1];
133 Объявляет — Real ny = mPoints[0][0] - mPoints[2][0];
134 Объявляет — Real dx = p[0] - mPoints[0][0];
135 Объявляет — Real dy = p[1] - mPoints[0][1];
137 Если (nx*dx + ny*dy > (Real)0)
140   Записывает в nx значение mPoints[1][1] - mPoints[0][1]
141   Записывает в ny значение mPoints[0][0] - mPoints[1][0]
142   Если (nx*dx + ny*dy > (Real)0.0)
144     Возвращает false
147   Записывает в nx значение mPoints[2][1] - mPoints[1][1]
148   Записывает в ny значение mPoints[1][0] - mPoints[2][0]
149   Записывает в dx значение p[0] - mPoints[1][0]
150   Записывает в dy значение p[1] - mPoints[1][1]
151   Если (nx*dx + ny*dy > (Real)0)
153     Возвращает false
156 Иначе
159   Записывает в nx значение mPoints[0][1] - mPoints[3][1]
160   Записывает в ny значение mPoints[3][0] - mPoints[0][0]
161   Если (nx*dx + ny*dy > (Real)0)
163     Возвращает false
166   Записывает в nx значение mPoints[3][1] - mPoints[2][1]
167   Записывает в ny значение mPoints[2][0] - mPoints[3][0]
168   Записывает в dx значение p[0] - mPoints[3][0]
169   Записывает в dy значение p[1] - mPoints[3][1]
170   Если (nx*dx + ny*dy > (Real)0)
172     Возвращает false
175 Возвращает true
```

<a id="sym-641711"></a>

## gte::PointInPolygon2::SubContainsPoint

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolygon2.h, строка 179 · function

```
bool gte::PointInPolygon2::SubContainsPoint(Vector2<Real> const & p,int i0,int i1) const
```

AST · строки 179–224

```
182 Объявляет — Real nx, ny, dx, dy;
184 Объявляет — int diff = i1 - i0;
185 Если (diff == 1 || (diff < 0 && diff + mNumPoints == 1))
187   Записывает в nx значение mPoints[i1][1] - mPoints[i0][1]
188   Записывает в ny значение mPoints[i0][0] - mPoints[i1][0]
189   Записывает в dx значение p[0] - mPoints[i0][0]
190   Записывает в dy значение p[1] - mPoints[i0][1]
191   Возвращает nx*dx + ny*dy <= (Real)0
195 Объявляет — int mid;
196 Если (i0 < i1)
198   Записывает в mid значение (i0 + i1) >> 1
200 Иначе
202   Записывает в mid значение ((i0 + i1 + mNumPoints) >> 1)
203   Если (mid >= mNumPoints)
205     Обновляет mid операцией -= с mNumPoints
210 Записывает в nx значение mPoints[mid][1] - mPoints[i0][1]
211 Записывает в ny значение mPoints[i0][0] - mPoints[mid][0]
212 Записывает в dx значение p[0] - mPoints[i0][0]
213 Записывает в dy значение p[1] - mPoints[i0][1]
214 Если (nx*dx + ny*dy > (Real)0)
217   Возвращает SubContainsPoint(p, i0, mid)
219 Иначе
222   Возвращает SubContainsPoint(p, mid, i1)
```

<a id="sym-641712"></a>

## gte::PointInPolyhedron3::PointInPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 55 · prototype

```
gte::PointInPolyhedron3::PointInPolyhedron3(int numPoints,Vector3<Real> const * points,int numFaces,TriangleFace const * faces,int numRays,Vector3<Real> const * directions)
```

[Разбор связанной реализации](symbols-0642.md#sym-641722)

Комментарий исходника

```
The Contains query will use ray-triangle intersection queries.
```

<a id="sym-641713"></a>

## gte::PointInPolyhedron3::PointInPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 84 · prototype

```
gte::PointInPolyhedron3::PointInPolyhedron3(int numPoints,Vector3<Real> const * points,int numFaces,ConvexFace const * faces,int numRays,Vector3<Real> const * directions,unsigned int method)
```

[Разбор связанной реализации](symbols-0642.md#sym-641723)

Комментарий исходника

```
The Contains query will use ray-convexpolygon intersection queries.  A
ray-convexpolygon intersection query can be implemented in many ways.
In this context, uiMethod is one of three value:
0 : Use a triangle fan and perform a ray-triangle intersection query
for each triangle.
1 : Find the point of intersection of ray and plane of polygon.  Test
whether that point is inside the convex polygon using an O(N)
test.
2 : Find the point of intersection of ray and plane of polygon.  Test
whether that point is inside the convex polygon using an O(log N)
test.
```

<a id="sym-641714"></a>

## gte::PointInPolyhedron3::PointInPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 119 · prototype

```
gte::PointInPolyhedron3::PointInPolyhedron3(int numPoints,Vector3<Real> const * points,int numFaces,SimpleFace const * faces,int numRays,Vector3<Real> const * directions,unsigned int method)
```

[Разбор связанной реализации](symbols-0642.md#sym-641724)

Комментарий исходника

```
The Contains query will use ray-simplepolygon intersection queries.  A
ray-simplepolygon intersection query can be implemented in a couple of
ways.  In this context, uiMethod is one of two value:
0 : Iterate over the triangles of each face and perform a
ray-triangle intersection query for each triangle.  This requires
that the SimpleFace::Triangles array be initialized for each
face.
1 : Find the point of intersection of ray and plane of polygon.  Test
whether that point is inside the polygon using an O(N) test.  The
SimpleFace::Triangles array is not used for this method, so it
does not have to be initialized for each face.
```

<a id="sym-641715"></a>

## gte::PointInPolyhedron3::Contains

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 125 · prototype

```
bool gte::PointInPolyhedron3::Contains(Vector3<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641725)

Комментарий исходника

```
This function will select the actual algorithm based on which
constructor you used for this class.
```

<a id="sym-641716"></a>

## gte::PointInPolyhedron3::FastNoIntersect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 132 · prototype

```
bool gte::PointInPolyhedron3::FastNoIntersect(Ray3<Real> const & ray,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0642.md#sym-641726)

Комментарий исходника

```
For all types of faces.  The ray origin is the test point.  The ray
direction is one of those passed to the constructors.  The plane origin
is a point on the plane of the face.  The plane normal is a unit-length
normal to the face and that points outside the polyhedron.
```

<a id="sym-641717"></a>

## gte::PointInPolyhedron3::ContainsT0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 136 · prototype

```
bool gte::PointInPolyhedron3::ContainsT0(Vector3<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641727)

Комментарий исходника

```
For triangle faces.
```

<a id="sym-641718"></a>

## gte::PointInPolyhedron3::ContainsC0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 139 · prototype

```
bool gte::PointInPolyhedron3::ContainsC0(Vector3<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641728)

Комментарий исходника

```
For convex faces.
```

<a id="sym-641719"></a>

## gte::PointInPolyhedron3::ContainsC1C2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 140 · prototype

```
bool gte::PointInPolyhedron3::ContainsC1C2(Vector3<Real> const & p,unsigned int method) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641730)

<a id="sym-641720"></a>

## gte::PointInPolyhedron3::ContainsS0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 143 · prototype

```
bool gte::PointInPolyhedron3::ContainsS0(Vector3<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641729)

Комментарий исходника

```
For simple faces.
```

<a id="sym-641721"></a>

## gte::PointInPolyhedron3::ContainsS1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 144 · prototype

```
bool gte::PointInPolyhedron3::ContainsS1(Vector3<Real> const & p) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641731)

<a id="sym-641722"></a>

## gte::PointInPolyhedron3::PointInPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 166 · function

```
gte::PointInPolyhedron3::PointInPolyhedron3(int numPoints,Vector3<Real> const * points,int numFaces,TriangleFace const * faces,int numRays,Vector3<Real> const * directions)
```

AST · строки 166–180

```
169 Инициализирует — : mNumPoints(numPoints), mPoints(points), mNumFaces(numFaces), mTFaces(faces), mCFaces(nullptr), mSFaces(nullptr), mMethod(0), mNumRays(numRays), mDirections(directions)
179 Пустое тело функции.
```

<a id="sym-641723"></a>

## gte::PointInPolyhedron3::PointInPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 183 · function

```
gte::PointInPolyhedron3::PointInPolyhedron3(int numPoints,Vector3<Real> const * points,int numFaces,ConvexFace const * faces,int numRays,Vector3<Real> const * directions,unsigned int method)
```

AST · строки 183–197

```
186 Инициализирует — : mNumPoints(numPoints), mPoints(points), mNumFaces(numFaces), mTFaces(nullptr), mCFaces(faces), mSFaces(nullptr), mMethod(method), mNumRays(numRays), mDirections(directions)
196 Пустое тело функции.
```

<a id="sym-641724"></a>

## gte::PointInPolyhedron3::PointInPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 200 · function

```
gte::PointInPolyhedron3::PointInPolyhedron3(int numPoints,Vector3<Real> const * points,int numFaces,SimpleFace const * faces,int numRays,Vector3<Real> const * directions,unsigned int method)
```

AST · строки 200–214

```
203 Инициализирует — : mNumPoints(numPoints), mPoints(points), mNumFaces(numFaces), mTFaces(nullptr), mCFaces(nullptr), mSFaces(faces), mMethod(method), mNumRays(numRays), mDirections(directions)
213 Пустое тело функции.
```

<a id="sym-641725"></a>

## gte::PointInPolyhedron3::Contains

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 217 · function

```
bool gte::PointInPolyhedron3::Contains(Vector3<Real> const & p) const
```

AST · строки 217–248

```
219 Если (mTFaces)
221   Возвращает ContainsT0(p)
224 Если (mCFaces)
226   Если (mMethod == 0)
228     Возвращает ContainsC0(p)
231   Возвращает ContainsC1C2(p, mMethod)
234 Если (mSFaces)
236   Если (mMethod == 0)
238     Возвращает ContainsS0(p)
241   Если (mMethod == 1)
243     Возвращает ContainsS1(p)
247 Возвращает false
```

<a id="sym-641726"></a>

## gte::PointInPolyhedron3::FastNoIntersect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 251 · function

```
bool gte::PointInPolyhedron3::FastNoIntersect(Ray3<Real> const & ray,Plane3<Real> const & plane)
```

AST · строки 251–278

```
254 Объявляет — Real planeDistance = Dot(plane.normal, ray.origin) - plane.constant;
255 Объявляет — Real planeAngle = Dot(plane.normal, ray.direction);
257 Если (planeDistance < (Real)0)
260   Если (planeAngle <= (Real)0)
263     Возвращает true
267 Если (planeDistance >(Real)0)
270   Если (planeAngle >= (Real)0)
273     Возвращает true
277 Возвращает false
```

<a id="sym-641727"></a>

## gte::PointInPolyhedron3::ContainsT0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 281 · function

```
bool gte::PointInPolyhedron3::ContainsT0(Vector3<Real> const & p) const
```

AST · строки 281–327

```
283 Объявляет — int insideCount = 0;
285 Объявляет — TIQuery<Real, Ray3<Real>, Triangle3<Real>> rtQuery;
286 Объявляет — Triangle3<Real> triangle;
287 Объявляет — Ray3<Real> ray;
288 Записывает в ray.origin значение p
290 Цикл — for (int j = 0; j < mNumRays; ++j)
292   Записывает в ray.direction значение mDirections[j]
295   Объявляет — bool odd = false;
297   Объявляет — TriangleFace const* face = mTFaces;
298   Цикл — for (int i = 0; i < mNumFaces; ++i, ++face)
301     Если (FastNoIntersect(ray, face->plane))
303       Переходит к следующей итерации — continue;
307     Цикл — for (int k = 0; k < 3; ++k)
309       Записывает в triangle.v[k] значение mPoints[face->indices[k]]
313     Если (rtQuery(ray, triangle).intersect)
316       Записывает в odd значение !odd
320   Если (odd)
322     Операция — insideCount++
326 Возвращает insideCount > mNumRays / 2
```

<a id="sym-641728"></a>

## gte::PointInPolyhedron3::ContainsC0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 330 · function

```
bool gte::PointInPolyhedron3::ContainsC0(Vector3<Real> const & p) const
```

AST · строки 330–378

```
332 Объявляет — int insideCount = 0;
334 Объявляет — TIQuery<Real, Ray3<Real>, Triangle3<Real>> rtQuery;
335 Объявляет — Triangle3<Real> triangle;
336 Объявляет — Ray3<Real> ray;
337 Записывает в ray.origin значение p
339 Цикл — for (int j = 0; j < mNumRays; ++j)
341   Записывает в ray.direction значение mDirections[j]
344   Объявляет — bool odd = false;
346   Объявляет — ConvexFace const* face = mCFaces;
347   Цикл — for (int i = 0; i < mNumFaces; ++i, ++face)
350     Если (FastNoIntersect(ray, face->plane))
352       Переходит к следующей итерации — continue;
356     Объявляет — size_t numVerticesM1 = face->indices.size() - 1;
357     Записывает в triangle.v[0] значение mPoints[face->indices[0]]
358     Цикл — for (size_t k = 1; k < numVerticesM1; ++k)
360       Записывает в triangle.v[1] значение mPoints[face->indices[k]]
361       Записывает в triangle.v[2] значение mPoints[face->indices[k + 1]]
363       Если (rtQuery(ray, triangle).intersect)
366         Записывает в odd значение !odd
371   Если (odd)
373     Операция — insideCount++
377 Возвращает insideCount > mNumRays / 2
```

<a id="sym-641729"></a>

## gte::PointInPolyhedron3::ContainsS0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 381 · function

```
bool gte::PointInPolyhedron3::ContainsS0(Vector3<Real> const & p) const
```

AST · строки 381–436

```
383 Объявляет — int insideCount = 0;
385 Объявляет — TIQuery<Real, Ray3<Real>, Triangle3<Real>> rtQuery;
386 Объявляет — Triangle3<Real> triangle;
387 Объявляет — Ray3<Real> ray;
388 Записывает в ray.origin значение p
390 Цикл — for (int j = 0; j < mNumRays; ++j)
392   Записывает в ray.direction значение mDirections[j]
395   Объявляет — bool odd = false;
397   Объявляет — SimpleFace const* face = mSFaces;
398   Цикл — for (int i = 0; i < mNumFaces; ++i, ++face)
401     Если (FastNoIntersect(ray, face->plane))
403       Переходит к следующей итерации — continue;
407     Объявляет — size_t numTriangles = face->triangles.size() / 3;
408     Вызывает LogAssert(numTriangles > 0, "Triangulation must exist.")
411     Объявляет — int const* currIndex = &face->triangles[0];
412     Цикл — for (size_t t = 0; t < numTriangles; ++t)
415       Цикл — for (int k = 0; k < 3; ++k)
417         Записывает в triangle.v[k] значение mPoints[*currIndex++]
421       Если (rtQuery(ray, triangle).intersect)
424         Записывает в odd значение !odd
429   Если (odd)
431     Операция — insideCount++
435 Возвращает insideCount > mNumRays / 2
```

<a id="sym-641730"></a>

## gte::PointInPolyhedron3::ContainsC1C2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 439 · function

```
bool gte::PointInPolyhedron3::ContainsC1C2(Vector3<Real> const & p,unsigned int method) const
```

AST · строки 439–529

```
442 Объявляет — int insideCount = 0;
444 Объявляет — FIQuery<Real, Ray3<Real>, Plane3<Real>> rpQuery;
445 Объявляет — Ray3<Real> ray;
446 Записывает в ray.origin значение p
448 Цикл — for (int j = 0; j < mNumRays; ++j)
450   Записывает в ray.direction значение mDirections[j]
453   Объявляет — bool odd = false;
455   Объявляет — ConvexFace const* face = mCFaces;
456   Цикл — for (int i = 0; i < mNumFaces; ++i, ++face)
459     Если (FastNoIntersect(ray, face->plane))
461       Переходит к следующей итерации — continue;
465     Объявляет — auto result = rpQuery(ray, face->plane);
470     Вызывает LogAssert(result.intersect, "Unexpected condition.")
474     Объявляет — Vector3<Real> const& V0 = mPoints[face->indices[0]];
475     Объявляет — Vector3<Real> basis[3];
476     Записывает в basis[0] значение face->plane.normal
477     Вызывает ComputeOrthogonalComplement(1, basis)
480     Объявляет — Vector3<Real> diff = result.point - V0;
481     Объявляет — Vector2<Real> projIntersect{ Dot(basis[1], diff), Dot(basis[2], diff) };
485     Если (face->indices.size() > mProjVertices.size())
487       Вызывает mProjVertices.resize(face->indices.size())
491     Объявляет — size_t numIndices = face->indices.size();
492     Записывает в mProjVertices[0] значение Vector2<Real>::Zero()
493     Цикл — for (size_t k = 1; k < numIndices; ++k)
495       Записывает в diff значение mPoints[face->indices[k]] - V0
496       Записывает в mProjVertices[k][0] значение Dot(basis[1], diff)
497       Записывает в mProjVertices[k][1] значение Dot(basis[2], diff)
501     Объявляет — PointInPolygon2<Real> PIP(static_cast<int>(mProjVertices.size()), &mProjVertices[0]);
504     Если (method == 1)
506       Если (PIP.ContainsConvexOrderN(projIntersect))
509         Записывает в odd значение !odd
512     Иначе
514       Если (PIP.ContainsConvexOrderLogN(projIntersect))
517         Записывает в odd значение !odd
522   Если (odd)
524     Операция — insideCount++
528 Возвращает insideCount > mNumRays / 2
```

<a id="sym-641731"></a>

## gte::PointInPolyhedron3::ContainsS1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContPointInPolyhedron3.h, строка 532 · function

```
bool gte::PointInPolyhedron3::ContainsS1(Vector3<Real> const & p) const
```

AST · строки 532–610

```
534 Объявляет — int insideCount = 0;
536 Объявляет — FIQuery<Real, Ray3<Real>, Plane3<Real>> rpQuery;
537 Объявляет — Ray3<Real> ray;
538 Записывает в ray.origin значение p
540 Цикл — for (int j = 0; j < mNumRays; ++j)
542   Записывает в ray.direction значение mDirections[j]
545   Объявляет — bool odd = false;
547   Объявляет — SimpleFace const* face = mSFaces;
548   Цикл — for (int i = 0; i < mNumFaces; ++i, ++face)
551     Если (FastNoIntersect(ray, face->plane))
553       Переходит к следующей итерации — continue;
557     Объявляет — auto result = rpQuery(ray, face->plane);
562     Вызывает LogAssert(result.intersect, "Unexpected condition.")
566     Объявляет — Vector3<Real> const& V0 = mPoints[face->indices[0]];
567     Объявляет — Vector3<Real> basis[3];
568     Записывает в basis[0] значение face->plane.normal
569     Вызывает ComputeOrthogonalComplement(1, basis)
572     Объявляет — Vector3<Real> diff = result.point - V0;
573     Объявляет — Vector2<Real> projIntersect{ Dot(basis[1], diff), Dot(basis[2], diff) };
577     Если (face->indices.size() > mProjVertices.size())
579       Вызывает mProjVertices.resize(face->indices.size())
583     Объявляет — size_t numIndices = face->indices.size();
584     Записывает в mProjVertices[0] значение Vector2<Real>::Zero()
585     Цикл — for (size_t k = 1; k < numIndices; ++k)
587       Записывает в diff значение mPoints[face->indices[k]] - V0
588       Записывает в mProjVertices[k][0] значение Dot(basis[1], diff)
589       Записывает в mProjVertices[k][1] значение Dot(basis[2], diff)
593     Объявляет — PointInPolygon2<Real> PIP(static_cast<int>(mProjVertices.size()), &mProjVertices[0]);
596     Если (PIP.Contains(projIntersect))
599       Записывает в odd значение !odd
603   Если (odd)
605     Операция — insideCount++
609 Возвращает insideCount > mNumRays / 2
```

<a id="sym-641732"></a>

## gte::Circumscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle2.h, строка 21 · prototype

```
bool gte::Circumscribe(Vector2<Real> const & v0,Vector2<Real> const & v1,Vector2<Real> const & v2,Circle2<Real> & circle)
```

[Разбор связанной реализации](symbols-0642.md#sym-641734)

Комментарий исходника

```
Circle circumscribing triangle.
```

<a id="sym-641733"></a>

## gte::Inscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle2.h, строка 26 · prototype

```
bool gte::Inscribe(Vector2<Real> const & v0,Vector2<Real> const & v1,Vector2<Real> const & v2,Circle2<Real> & circle)
```

[Разбор связанной реализации](symbols-0642.md#sym-641735)

Комментарий исходника

```
Circle inscribing triangle.
```

<a id="sym-641734"></a>

## gte::Circumscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle2.h, строка 31 · function

```
bool gte::Circumscribe(Vector2<Real> const & v0,Vector2<Real> const & v1,Vector2<Real> const & v2,Circle2<Real> & circle)
```

AST · строки 31–46

```
34 Объявляет — Vector2<Real> e10 = v1 - v0;
35 Объявляет — Vector2<Real> e20 = v2 - v0;
36 Объявляет — Matrix2x2<Real> A{ e10[0], e10[1], e20[0], e20[1] };
37 Объявляет — Vector2<Real> B{ ((Real)0.5)*Dot(e10, e10), ((Real)0.5)*Dot(e20, e20) };
38 Объявляет — Vector2<Real> solution;
39 Если (LinearSystem<Real>::Solve(A, B, solution))
41   Записывает в circle.center значение v0 + solution
42   Записывает в circle.radius значение Length(solution)
43   Возвращает true
45 Возвращает false
```

<a id="sym-641735"></a>

## gte::Inscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle2.h, строка 49 · function

```
bool gte::Inscribe(Vector2<Real> const & v0,Vector2<Real> const & v1,Vector2<Real> const & v2,Circle2<Real> & circle)
```

AST · строки 49–70

```
52 Объявляет — Vector2<Real> d10 = v1 - v0;
53 Объявляет — Vector2<Real> d20 = v2 - v0;
54 Объявляет — Vector2<Real> d21 = v2 - v1;
55 Объявляет — Real len10 = Length(d10);
56 Объявляет — Real len20 = Length(d20);
57 Объявляет — Real len21 = Length(d21);
58 Объявляет — Real perimeter = len10 + len20 + len21;
59 Если (perimeter > (Real)0)
61   Объявляет — Real inv = ((Real)1) / perimeter;
62   Обновляет len10 операцией *= с inv
63   Обновляет len20 операцией *= с inv
64   Обновляет len21 операцией *= с inv
65   Записывает в circle.center значение len21*v0 + len20*v1 + len10*v2
66   Записывает в circle.radius значение inv*std::abs(DotPerp(d10, d20))
67   Возвращает circle.radius > (Real)0
69 Возвращает false
```

<a id="sym-641736"></a>

## gte::Circumscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 22 · prototype

```
bool gte::Circumscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Circle3<Real> & circle)
```

[Разбор связанной реализации](symbols-0642.md#sym-641740)

Комментарий исходника

```
Circle circumscribing a triangle in 3D.
```

<a id="sym-641737"></a>

## gte::Circumscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 27 · prototype

```
bool gte::Circumscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3,Sphere3<Real> & sphere)
```

[Разбор связанной реализации](symbols-0642.md#sym-641741)

Комментарий исходника

```
Sphere circumscribing a tetrahedron.
```

<a id="sym-641738"></a>

## gte::Inscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 32 · prototype

```
bool gte::Inscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Circle3<Real> & circle)
```

[Разбор связанной реализации](symbols-0642.md#sym-641742)

Комментарий исходника

```
Circle inscribing a triangle in 3D.
```

<a id="sym-641739"></a>

## gte::Inscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 37 · prototype

```
bool gte::Inscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3,Sphere3<Real> & sphere)
```

[Разбор связанной реализации](symbols-0642.md#sym-641743)

Комментарий исходника

```
Sphere inscribing tetrahedron.
```

<a id="sym-641740"></a>

## gte::Circumscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 42 · function

```
bool gte::Circumscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Circle3<Real> & circle)
```

AST · строки 42–63

```
45 Объявляет — Vector3<Real> E02 = v0 - v2;
46 Объявляет — Vector3<Real> E12 = v1 - v2;
47 Объявляет — Real e02e02 = Dot(E02, E02);
48 Объявляет — Real e02e12 = Dot(E02, E12);
49 Объявляет — Real e12e12 = Dot(E12, E12);
50 Объявляет — Real det = e02e02*e12e12 - e02e12*e02e12;
51 Если (det != (Real)0)
53   Объявляет — Real halfInvDet = ((Real)0.5) / det;
54   Объявляет — Real u0 = halfInvDet*e12e12*(e02e02 - e02e12);
55   Объявляет — Real u1 = halfInvDet*e02e02*(e12e12 - e02e12);
56   Объявляет — Vector3<Real> tmp = u0*E02 + u1*E12;
57   Записывает в circle.center значение v2 + tmp
58   Записывает в circle.normal значение UnitCross(E02, E12)
59   Записывает в circle.radius значение Length(tmp)
60   Возвращает true
62 Возвращает false
```

<a id="sym-641741"></a>

## gte::Circumscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 66 · function

```
bool gte::Circumscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3,Sphere3<Real> & sphere)
```

AST · строки 66–91

```
69 Объявляет — Vector3<Real> E10 = v1 - v0;
70 Объявляет — Vector3<Real> E20 = v2 - v0;
71 Объявляет — Vector3<Real> E30 = v3 - v0;
73 Объявляет — Matrix3x3<Real> A;
74 Вызывает A.SetRow(0, E10)
75 Вызывает A.SetRow(1, E20)
76 Вызывает A.SetRow(2, E30)
78 Объявляет — Vector3<Real> B{ ((Real)0.5)*Dot(E10, E10), ((Real)0.5)*Dot(E20, E20), ((Real)0.5)*Dot(E30, E30) };
83 Объявляет — Vector3<Real> solution;
84 Если (LinearSystem<Real>::Solve(A, B, solution))
86   Записывает в sphere.center значение v0 + solution
87   Записывает в sphere.radius значение Length(solution)
88   Возвращает true
90 Возвращает false
```

<a id="sym-641742"></a>

## gte::Inscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 94 · function

```
bool gte::Inscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Circle3<Real> & circle)
```

AST · строки 94–136

```
98 Объявляет — Vector3<Real> E0 = v1 - v0;
99 Объявляет — Vector3<Real> E1 = v2 - v1;
100 Объявляет — Vector3<Real> E2 = v0 - v2;
103 Записывает в circle.normal значение Cross(E1, E0)
106 Объявляет — Vector3<Real> N0 = UnitCross(circle.normal, E0);
107 Объявляет — Vector3<Real> N1 = UnitCross(circle.normal, E1);
108 Объявляет — Vector3<Real> N2 = UnitCross(circle.normal, E2);
110 Объявляет — Real a0 = Dot(N1, E0);
111 Если (a0 == (Real)0)
113   Возвращает false
116 Объявляет — Real a1 = Dot(N2, E1);
117 Если (a1 == (Real)0)
119   Возвращает false
122 Объявляет — Real a2 = Dot(N0, E2);
123 Если (a2 == (Real)0)
125   Возвращает false
128 Объявляет — Real invA0 = ((Real)1) / a0;
129 Объявляет — Real invA1 = ((Real)1) / a1;
130 Объявляет — Real invA2 = ((Real)1) / a2;
132 Записывает в circle.radius значение ((Real)1) / (invA0 + invA1 + invA2)
133 Записывает в circle.center значение circle.radius*(invA0*v0 + invA1*v1 + invA2*v2)
134 Вызывает Normalize(circle.normal)
135 Возвращает true
```

<a id="sym-641743"></a>

## gte::Inscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContScribeCircle3Sphere3.h, строка 139 · function

```
bool gte::Inscribe(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3,Sphere3<Real> & sphere)
```

AST · строки 139–186

```
143 Объявляет — Vector3<Real> E10 = v1 - v0;
144 Объявляет — Vector3<Real> E20 = v2 - v0;
145 Объявляет — Vector3<Real> E30 = v3 - v0;
146 Объявляет — Vector3<Real> E21 = v2 - v1;
147 Объявляет — Vector3<Real> E31 = v3 - v1;
150 Объявляет — Vector3<Real> N0 = Cross(E31, E21);
151 Объявляет — Vector3<Real> N1 = Cross(E20, E30);
152 Объявляет — Vector3<Real> N2 = Cross(E30, E10);
153 Объявляет — Vector3<Real> N3 = Cross(E10, E20);
156 Если (Normalize(N0) == (Real)0)
158   Возвращает false
160 Если (Normalize(N1) == (Real)0)
162   Возвращает false
164 Если (Normalize(N2) == (Real)0)
166   Возвращает false
168 Если (Normalize(N3) == (Real)0)
170   Возвращает false
173 Объявляет — Matrix3x3<Real> A;
174 Вызывает A.SetRow(0, N1 - N0)
175 Вызывает A.SetRow(1, N2 - N0)
176 Вызывает A.SetRow(2, N3 - N0)
177 Объявляет — Vector3<Real> B{ (Real)0, (Real)0, -Dot(N3, E30) };
178 Объявляет — Vector3<Real> solution;
179 Если (LinearSystem<Real>::Solve(A, B, solution))
181   Записывает в sphere.center значение v3 + solution
182   Записывает в sphere.radius значение std::abs(Dot(N0, solution))
183   Возвращает true
185 Возвращает false
```

<a id="sym-641744"></a>

## gte::GetContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContSphere3.h, строка 18 · function

```
bool gte::GetContainer(int numPoints,Vector3<Real> const * points,Sphere3<Real> & sphere)
```

AST · строки 18–40

```
20 Записывает в sphere.center значение points[0]
21 Цикл — for (int i = 1; i < numPoints; ++i)
23   Обновляет sphere.center операцией += с points[i]
25 Обновляет sphere.center операцией /= с (Real)numPoints
27 Записывает в sphere.radius значение (Real)0
28 Цикл — for (int i = 0; i < numPoints; ++i)
30   Объявляет — Vector3<Real> diff = points[i] - sphere.center;
31   Объявляет — Real radiusSqr = Dot(diff, diff);
32   Если (radiusSqr > sphere.radius)
34     Записывает в sphere.radius значение radiusSqr
38 Записывает в sphere.radius значение std::sqrt(sphere.radius)
39 Возвращает true
```

<a id="sym-641745"></a>

## gte::InContainer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContSphere3.h, строка 44 · function

```
bool gte::InContainer(Vector3<Real> const & point,Sphere3<Real> const & sphere)
```

AST · строки 44–48

```
46 Объявляет — Vector3<Real> diff = point - sphere.center;
47 Возвращает Length(diff) <= sphere.radius
```

<a id="sym-641746"></a>

## gte::MergeContainers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteContSphere3.h, строка 52 · function

```
bool gte::MergeContainers(Sphere3<Real> const & sphere0,Sphere3<Real> const & sphere1,Sphere3<Real> & merge)
```

AST · строки 52–80

```
54 Объявляет — Vector3<Real> cenDiff = sphere1.center - sphere0.center;
55 Объявляет — Real lenSqr = Dot(cenDiff, cenDiff);
56 Объявляет — Real rDiff = sphere1.radius - sphere0.radius;
57 Объявляет — Real rDiffSqr = rDiff * rDiff;
59 Если (rDiffSqr >= lenSqr)
61   Записывает в merge значение (rDiff >= (Real)0 ? sphere1 : sphere0)
63 Иначе
65   Объявляет — Real length = std::sqrt(lenSqr);
66   Если (length > (Real)0)
68     Объявляет — Real coeff = (length + rDiff) / (((Real)2)*length);
69     Записывает в merge.center значение sphere0.center + coeff * cenDiff
71   Иначе
73     Записывает в merge.center значение sphere0.center
76   Записывает в merge.radius значение ((Real)0.5)*(length + sphere0.radius + sphere1.radius)
79 Возвращает true
```

<a id="sym-641747"></a>

## gte::ConvertCoordinates::ConvertCoordinates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 158 · function

```
gte::ConvertCoordinates::ConvertCoordinates()
```

AST · строки 158–167

```
159 Инициализирует — : mIsVectorOnRightU(true), mIsVectorOnRightV(true), mIsRightHandedU(true), mIsRightHandedV(true)
165 Вызывает mC.MakeIdentity()
166 Вызывает mInverseC.MakeIdentity()
```

<a id="sym-641748"></a>

## gte::ConvertCoordinates::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 174 · function

```
bool gte::ConvertCoordinates::operator ()(Matrix<N,N,Real> const & U,bool vectorOnRightU,Matrix<N,N,Real> const & V,bool vectorOnRightV)
```

AST · строки 174–211

```
179 Вызывает mC.MakeIdentity()
180 Вызывает mInverseC.MakeIdentity()
181 Записывает в mIsVectorOnRightU значение true
182 Записывает в mIsVectorOnRightV значение true
183 Записывает в mIsRightHandedU значение true
184 Записывает в mIsRightHandedV значение true
186 Объявляет — Matrix<N, N, Real> inverseU;
187 Объявляет — Real determinantU;
188 Объявляет — bool invertibleU = GaussianElimination<Real>()(N, &U[0], &inverseU[0], determinantU, nullptr, nullptr, nullptr, 0, nullptr);
190 Если (!invertibleU)
192   Возвращает false
195 Объявляет — Matrix<N, N, Real> inverseV;
196 Объявляет — Real determinantV;
197 Объявляет — bool invertibleV = GaussianElimination<Real>()(N, &V[0], &inverseV[0], determinantV, nullptr, nullptr, nullptr, 0, nullptr);
199 Если (!invertibleV)
201   Возвращает false
204 Записывает в mC значение inverseU * V
205 Записывает в mInverseC значение inverseV * U
206 Записывает в mIsVectorOnRightU значение vectorOnRightU
207 Записывает в mIsVectorOnRightV значение vectorOnRightV
208 Записывает в mIsRightHandedU значение (determinantU > (Real)0)
209 Записывает в mIsRightHandedV значение (determinantV > (Real)0)
210 Возвращает true
```

<a id="sym-641749"></a>

## gte::ConvertCoordinates::GetC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 214 · function

```
Matrix<N,N,Real> const & gte::ConvertCoordinates::GetC() const
```

Границы Ctags · строки 214–217

```
216 Возвращает mC
```

<a id="sym-641750"></a>

## gte::ConvertCoordinates::GetInverseC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 219 · function

```
Matrix<N,N,Real> const & gte::ConvertCoordinates::GetInverseC() const
```

Границы Ctags · строки 219–222

```
221 Возвращает mInverseC
```

<a id="sym-641751"></a>

## gte::ConvertCoordinates::IsVectorOnRightU

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 224 · function

```
bool gte::ConvertCoordinates::IsVectorOnRightU() const
```

AST · строки 224–227

```
226 Возвращает mIsVectorOnRightU
```

<a id="sym-641752"></a>

## gte::ConvertCoordinates::IsVectorOnRightV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 229 · function

```
bool gte::ConvertCoordinates::IsVectorOnRightV() const
```

AST · строки 229–232

```
231 Возвращает mIsVectorOnRightV
```

<a id="sym-641753"></a>

## gte::ConvertCoordinates::IsRightHandedU

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 234 · function

```
bool gte::ConvertCoordinates::IsRightHandedU() const
```

AST · строки 234–237

```
236 Возвращает mIsRightHandedU
```

<a id="sym-641754"></a>

## gte::ConvertCoordinates::IsRightHandedV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 239 · function

```
bool gte::ConvertCoordinates::IsRightHandedV() const
```

AST · строки 239–242

```
241 Возвращает mIsRightHandedV
```

<a id="sym-641755"></a>

## gte::ConvertCoordinates::UToV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 250 · function

```
Vector<N,Real> gte::ConvertCoordinates::UToV(Vector<N,Real> const & X) const
```

AST · строки 250–253

```
252 Возвращает mInverseC * X
```

<a id="sym-641756"></a>

## gte::ConvertCoordinates::VToU

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 256 · function

```
Vector<N,Real> gte::ConvertCoordinates::VToU(Vector<N,Real> const & Y) const
```

AST · строки 256–259

```
258 Возвращает mC * Y
```

<a id="sym-641757"></a>

## gte::ConvertCoordinates::UToV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 275 · function

```
Matrix<N,N,Real> gte::ConvertCoordinates::UToV(Matrix<N,N,Real> const & A) const
```

AST · строки 275–303

```
277 Объявляет — Matrix<N, N, Real> product;
279 Если (mIsVectorOnRightU)
281   Записывает в product значение mInverseC * A * mC
282   Если (mIsVectorOnRightV)
284     Возвращает product
286   Иначе
288     Возвращает Transpose(product)
291 Иначе
293   Записывает в product значение mInverseC * MultiplyATB(A, mC)
294   Если (mIsVectorOnRightV)
296     Возвращает product
298   Иначе
300     Возвращает Transpose(product)
```

<a id="sym-641758"></a>

## gte::ConvertCoordinates::VToU

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvertCoordinates.h, строка 311 · function

```
Matrix<N,N,Real> gte::ConvertCoordinates::VToU(Matrix<N,N,Real> const & B) const
```

AST · строки 311–345

```
319 Объявляет — Matrix<N, N, Real> product;
321 Если (mIsVectorOnRightV)
323   Записывает в product значение mC * B * mInverseC
324   Если (mIsVectorOnRightU)
326     Возвращает product
328   Иначе
330     Возвращает Transpose(product)
333 Иначе
335   Записывает в product значение mC * MultiplyATB(B, mInverseC)
336   Если (mIsVectorOnRightU)
338     Возвращает product
340   Иначе
342     Возвращает Transpose(product)
```

<a id="sym-641759"></a>

## gte::ConvexHull2::ConvexHull2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 45 · prototype

```
gte::ConvexHull2::ConvexHull2()
```

[Разбор связанной реализации](symbols-0642.md#sym-641772)

Комментарий исходника

```
The class is a functor to support computing the convex hull of multiple
data sets using the same class object.
```

<a id="sym-641760"></a>

## gte::ConvexHull2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 53 · prototype

```
bool gte::ConvexHull2::operator ()(int numPoints,Vector2<InputType> const * points,InputType epsilon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641773)

Комментарий исходника

```
The input is the array of points whose convex hull is required.  The
epsilon value is used to determine the intrinsic dimensionality of the
vertices (d = 0, 1, or 2).  When epsilon is positive, the determination
is fuzzy--points approximately the same point, approximately on a
line, or planar.  The return value is 'true' if and only if the hull
construction is successful.
```

<a id="sym-641761"></a>

## gte::ConvexHull2::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 59 · prototype

```
InputType gte::ConvexHull2::GetEpsilon() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641776)

Комментарий исходника

```
Dimensional information.  If GetDimension() returns 1, the points lie
on a line P+t*D (fuzzy comparison when epsilon > 0).  You can sort
these if you need a polyline output by projecting onto the line each
vertex X = P+t*D, where t = Dot(D,X-P).
```

<a id="sym-641762"></a>

## gte::ConvexHull2::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 60 · prototype

```
int gte::ConvexHull2::GetDimension() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641777)

<a id="sym-641763"></a>

## gte::ConvexHull2::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 61 · prototype

```
Line2<InputType> const & gte::ConvexHull2::GetLine() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641778)

<a id="sym-641764"></a>

## gte::ConvexHull2::GetNumPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 64 · prototype

```
int gte::ConvexHull2::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641779)

Комментарий исходника

```
Member access.
```

<a id="sym-641765"></a>

## gte::ConvexHull2::GetNumUniquePoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 65 · prototype

```
int gte::ConvexHull2::GetNumUniquePoints() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641780)

<a id="sym-641766"></a>

## gte::ConvexHull2::GetPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 66 · prototype

```
Vector2<InputType> const * gte::ConvexHull2::GetPoints() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641781)

<a id="sym-641767"></a>

## gte::ConvexHull2::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 67 · prototype

```
PrimalQuery2<ComputeType> const & gte::ConvexHull2::GetQuery() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641782)

<a id="sym-641768"></a>

## gte::ConvexHull2::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 71 · prototype

```
std::vector<int> const & gte::ConvexHull2::GetHull() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641783)

Комментарий исходника

```
The convex hull is a convex polygon whose vertices are listed in
counterclockwise order.
```

<a id="sym-641769"></a>

## gte::ConvexHull2::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 75 · prototype

```
void gte::ConvexHull2::GetHull(int & i0,int & i1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641784)

Комментарий исходника

```
Support for divide-and-conquer.
```

<a id="sym-641770"></a>

## gte::ConvexHull2::Merge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 76 · prototype

```
void gte::ConvexHull2::Merge(int j0,int j1,int j2,int j3,int & i0,int & i1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641785)

<a id="sym-641771"></a>

## gte::ConvexHull2::GetTangent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 77 · prototype

```
void gte::ConvexHull2::GetTangent(int j0,int j1,int j2,int j3,int & i0,int & i1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641786)

<a id="sym-641772"></a>

## gte::ConvexHull2::ConvexHull2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 104 · function

```
gte::ConvexHull2::ConvexHull2()
```

AST · строки 104–113

```
105 Инициализирует — : mEpsilon((InputType)0), mDimension(0), mLine(Vector2<InputType>::Zero(), Vector2<InputType>::Zero()), mNumPoints(0), mNumUniquePoints(0), mPoints(nullptr)
112 Пустое тело функции.
```

<a id="sym-641773"></a>

## gte::ConvexHull2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 116 · function

```
bool gte::ConvexHull2::operator ()(int numPoints,Vector2<InputType> const * points,InputType epsilon)
```

AST · строки 116–196

```
119 Записывает в mEpsilon значение std::max(epsilon, (InputType)0)
120 Записывает в mDimension значение 0
121 Записывает в mLine.origin значение Vector2<InputType>::Zero()
122 Записывает в mLine.direction значение Vector2<InputType>::Zero()
123 Записывает в mNumPoints значение numPoints
124 Записывает в mNumUniquePoints значение 0
125 Записывает в mPoints значение points
126 Вызывает mMerged.clear()
127 Вызывает mHull.clear()
129 Объявляет — int i, j;
130 Если (mNumPoints < 3)
133   Возвращает false
136 Объявляет — IntrinsicsVector2<InputType> info(mNumPoints, mPoints, mEpsilon);
137 Если (info.dimension == 0)
140   Возвращает false
143 Если (info.dimension == 1)
146   Записывает в mDimension значение 1
147   Записывает в mLine значение Line2<InputType>(info.origin, info.direction[0])
148   Возвращает false
151 Записывает в mDimension значение 2
154 Вызывает mComputePoints.resize(mNumPoints)
155 Вызывает mQuery.Set(mNumPoints, &mComputePoints[0])
156 Цикл — for (i = 0; i < mNumPoints; ++i)
158   Цикл — for (j = 0; j < 2; ++j)
160     Записывает в mComputePoints[i][j] значение points[i][j]
165 Вызывает mHull.resize(mNumPoints)
166 Цикл — for (i = 0; i < mNumPoints; ++i)
168   Записывает в mHull[i] значение i
170 Вызывает std::sort(mHull.begin(), mHull.end(), [points](int i0, int i1) { if (points[i0][0] < points[i1][0]) { return true; } if (points[i0][0] > points[i1][0]) { return false; } return points[i0][1] < points[i1][1]; } )
180 Объявляет — auto newEnd = std::unique(mHull.begin(), mHull.end(), [points](int i0, int i1) { return points[i0] == points[i1]; } );
186 Вызывает mHull.erase(newEnd, mHull.end())
187 Записывает в mNumUniquePoints значение static_cast<int>(mHull.size())
191 Вызывает mMerged.resize(mNumUniquePoints)
192 Объявляет — int i0 = 0, i1 = mNumUniquePoints - 1;
193 Вызывает GetHull(i0, i1)
194 Вызывает mHull.resize(i1 - i0 + 1)
195 Возвращает true
```

<a id="sym-641774"></a>

## gte::ConvexHull2::operator ()::__anon12fc00290102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 172 · function

```
gte::ConvexHull2::operator ()::__anon12fc00290102(int i0, int i1)
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — [points]
173 Если (points[i0][0] < points[i1][0])
173   Возвращает true
174 Если (points[i0][0] > points[i1][0])
174   Возвращает false
175 Возвращает points[i0][1] < points[i1][1]
```

<a id="sym-641775"></a>

## gte::ConvexHull2::operator ()::__anon12fc00290202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 182 · function

```
gte::ConvexHull2::operator ()::__anon12fc00290202(int i0, int i1)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [points]
183 Возвращает points[i0] == points[i1]
```

<a id="sym-641776"></a>

## gte::ConvexHull2::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 199 · function

```
InputType gte::ConvexHull2::GetEpsilon() const
```

AST · строки 199–202

```
201 Возвращает mEpsilon
```

<a id="sym-641777"></a>

## gte::ConvexHull2::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 205 · function

```
int gte::ConvexHull2::GetDimension() const
```

AST · строки 205–208

```
207 Возвращает mDimension
```

<a id="sym-641778"></a>

## gte::ConvexHull2::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 211 · function

```
Line2<InputType> const & gte::ConvexHull2::GetLine() const
```

Границы Ctags · строки 211–214

```
213 Возвращает mLine
```

<a id="sym-641779"></a>

## gte::ConvexHull2::GetNumPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 217 · function

```
int gte::ConvexHull2::GetNumPoints() const
```

AST · строки 217–220

```
219 Возвращает mNumPoints
```

<a id="sym-641780"></a>

## gte::ConvexHull2::GetNumUniquePoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 223 · function

```
int gte::ConvexHull2::GetNumUniquePoints() const
```

AST · строки 223–226

```
225 Возвращает mNumUniquePoints
```

<a id="sym-641781"></a>

## gte::ConvexHull2::GetPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 229 · function

```
Vector2<InputType> const * gte::ConvexHull2::GetPoints() const
```

AST · строки 229–232

```
231 Возвращает mPoints
```

<a id="sym-641782"></a>

## gte::ConvexHull2::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 235 · function

```
PrimalQuery2<ComputeType> const & gte::ConvexHull2::GetQuery() const
```

Границы Ctags · строки 235–238

```
237 Возвращает mQuery
```

<a id="sym-641783"></a>

## gte::ConvexHull2::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 241 · function

```
std::vector<int> const & gte::ConvexHull2::GetHull() const
```

Границы Ctags · строки 241–244

```
243 Возвращает mHull
```

<a id="sym-641784"></a>

## gte::ConvexHull2::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 247 · function

```
void gte::ConvexHull2::GetHull(int & i0,int & i1)
```

AST · строки 247–264

```
249 Объявляет — int numVertices = i1 - i0 + 1;
250 Если (numVertices > 1)
253   Объявляет — int mid = (i0 + i1) / 2;
256   Объявляет — int j0 = i0, j1 = mid, j2 = mid + 1, j3 = i1;
257   Вызывает GetHull(j0, j1)
258   Вызывает GetHull(j2, j3)
261   Вызывает Merge(j0, j1, j2, j3, i0, i1)
```

<a id="sym-641785"></a>

## gte::ConvexHull2::Merge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 267 · function

```
void gte::ConvexHull2::Merge(int j0,int j1,int j2,int j3,int & i0,int & i1)
```

AST · строки 267–350

```
273 Объявляет — int size0 = j1 - j0 + 1;
274 Объявляет — int size1 = j3 - j2 + 1;
276 Объявляет — int i;
277 Объявляет — Vector2<ComputeType> p;
280 Объявляет — Vector2<ComputeType> pmax0 = mComputePoints[mHull[j0]];
281 Объявляет — int imax0 = j0;
282 Цикл — for (i = j0 + 1; i <= j1; ++i)
284   Записывает в p значение mComputePoints[mHull[i]]
285   Если (pmax0 < p)
287     Записывает в pmax0 значение p
288     Записывает в imax0 значение i
293 Объявляет — Vector2<ComputeType> pmin1 = mComputePoints[mHull[j2]];
294 Объявляет — int imin1 = j2;
295 Цикл — for (i = j2 + 1; i <= j3; ++i)
297   Записывает в p значение mComputePoints[mHull[i]]
298   Если (p < pmin1)
300     Записывает в pmin1 значение p
301     Записывает в imin1 значение i
306 Объявляет — int iLL = imax0, iLR = imin1;
307 Вызывает GetTangent(j0, j1, j2, j3, iLL, iLR)
310 Объявляет — int iUL = imax0, iUR = imin1;
311 Вызывает GetTangent(j2, j3, j0, j1, iUR, iUL)
314 Объявляет — int k;
315 Объявляет — int numMerged = 0;
317 Записывает в i значение iUL
318 Цикл — for (k = 0; k < size0; ++k)
320   Записывает в mMerged[numMerged++] значение mHull[i]
321   Если (i == iLL)
323     Выходит из ближайшего цикла или switch — break;
325   Записывает в i значение (i < j1 ? i + 1 : j0)
327 Вызывает LogAssert(k < size0, "Unexpected condition.")
329 Записывает в i значение iLR
330 Цикл — for (k = 0; k < size1; ++k)
332   Записывает в mMerged[numMerged++] значение mHull[i]
333   Если (i == iUR)
335     Выходит из ближайшего цикла или switch — break;
337   Записывает в i значение (i < j3 ? i + 1 : j2)
339 Вызывает LogAssert(k < size1, "Unexpected condition.")
341 Объявляет — int next = j0;
342 Цикл — for (k = 0; k < numMerged; ++k)
344   Записывает в mHull[next] значение mMerged[k]
345   Операция — ++next
348 Записывает в i0 значение j0
349 Записывает в i1 значение next - 1
```

<a id="sym-641786"></a>

## gte::ConvexHull2::GetTangent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull2.h, строка 353 · function

```
void gte::ConvexHull2::GetTangent(int j0,int j1,int j2,int j3,int & i0,int & i1)
```

AST · строки 353–406

```
360 Объявляет — int size0 = j1 - j0 + 1;
361 Объявляет — int size1 = j3 - j2 + 1;
362 Объявляет — int const imax = size0 + size1;
363 Объявляет — int i, iLm1, iRp1;
364 Объявляет — Vector2<ComputeType> L0, L1, R0, R1;
366 Цикл — for (i = 0; i < imax; i++)
369   Записывает в L1 значение mComputePoints[mHull[i0]]
370   Записывает в R0 значение mComputePoints[mHull[i1]]
373   Если (size0 > 1)
375     Записывает в iLm1 значение (i0 > j0 ? i0 - 1 : j1)
376     Записывает в L0 значение mComputePoints[mHull[iLm1]]
377     Объявляет — auto order = mQuery.ToLineExtended(R0, L0, L1);
378     Если (order == PrimalQuery2<ComputeType>::ORDER_NEGATIVE || order == PrimalQuery2<ComputeType>::ORDER_COLLINEAR_RIGHT)
381       Записывает в i0 значение iLm1
382       Переходит к следующей итерации — continue;
387   Если (size1 > 1)
389     Записывает в iRp1 значение (i1 < j3 ? i1 + 1 : j2)
390     Записывает в R1 значение mComputePoints[mHull[iRp1]]
391     Объявляет — auto order = mQuery.ToLineExtended(L1, R0, R1);
392     Если (order == PrimalQuery2<ComputeType>::ORDER_NEGATIVE || order == PrimalQuery2<ComputeType>::ORDER_COLLINEAR_LEFT)
395       Записывает в i1 значение iRp1
396       Переходит к следующей итерации — continue;
401   Выходит из ближайшего цикла или switch — break;
405 Вызывает LogAssert(i < imax, "Unexpected condition.")
```

<a id="sym-641787"></a>

## gte::ConvexHull3::ConvexHull3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 49 · prototype

```
gte::ConvexHull3::ConvexHull3(unsigned int numThreads=1)
```

[Разбор связанной реализации](symbols-0642.md#sym-641800)

Комментарий исходника

```
The class is a functor to support computing the convex hull of multiple
data sets using the same class object.  For multithreading in Update,
choose 'numThreads' subject to the constraints
1 <= numThreads <= std::thread::hardware_concurrency().
```

<a id="sym-641788"></a>

## gte::ConvexHull3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 56 · prototype

```
bool gte::ConvexHull3::operator ()(int numPoints,Vector3<InputType> const * points,InputType epsilon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641801)

Комментарий исходника

```
The input is the array of points whose convex hull is required.  The
epsilon value is used to determine the intrinsic dimensionality of the
vertices (d = 0, 1, 2, or 3).  When epsilon is positive, the
determination is fuzzy--points approximately the same point,
approximately on a line, approximately planar, or volumetric.
```

<a id="sym-641789"></a>

## gte::ConvexHull3::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 67 · prototype

```
InputType gte::ConvexHull3::GetEpsilon() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641802)

Комментарий исходника

```
Dimensional information.  If GetDimension() returns 1, the points lie
on a line P+t*D (fuzzy comparison when epsilon > 0).  You can sort
these if you need a polyline output by projecting onto the line each
vertex X = P+t*D, where t = Dot(D,X-P).  If GetDimension() returns 2,
the points line on a plane P+s*U+t*V (fuzzy comparison when
epsilon > 0).  You can project each point X = P+s*U+t*V, where
s = Dot(U,X-P) and t = Dot(V,X-P), then apply ConvexHull2 to the (s,t)
tuples.
```

<a id="sym-641790"></a>

## gte::ConvexHull3::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 68 · prototype

```
int gte::ConvexHull3::GetDimension() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641803)

<a id="sym-641791"></a>

## gte::ConvexHull3::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 69 · prototype

```
Line3<InputType> const & gte::ConvexHull3::GetLine() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641804)

<a id="sym-641792"></a>

## gte::ConvexHull3::GetPlane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 70 · prototype

```
Plane3<InputType> const & gte::ConvexHull3::GetPlane() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641805)

<a id="sym-641793"></a>

## gte::ConvexHull3::GetNumPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 73 · prototype

```
int gte::ConvexHull3::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641806)

Комментарий исходника

```
Member access.
```

<a id="sym-641794"></a>

## gte::ConvexHull3::GetNumUniquePoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 74 · prototype

```
int gte::ConvexHull3::GetNumUniquePoints() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641807)

<a id="sym-641795"></a>

## gte::ConvexHull3::GetPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 75 · prototype

```
Vector3<InputType> const * gte::ConvexHull3::GetPoints() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641808)

<a id="sym-641796"></a>

## gte::ConvexHull3::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 76 · prototype

```
PrimalQuery3<ComputeType> const & gte::ConvexHull3::GetQuery() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641809)

<a id="sym-641797"></a>

## gte::ConvexHull3::GetHullUnordered

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 79 · prototype

```
std::vector<TriangleKey<true>> const & gte::ConvexHull3::GetHullUnordered() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641810)

Комментарий исходника

```
The convex hull is a convex polyhedron with triangular faces.
```

<a id="sym-641798"></a>

## gte::ConvexHull3::GetHullMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 80 · prototype

```
ETManifoldMesh const & gte::ConvexHull3::GetHullMesh() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641811)

<a id="sym-641799"></a>

## gte::ConvexHull3::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 84 · prototype

```
void gte::ConvexHull3::Update(int i)
```

[Разбор связанной реализации](symbols-0642.md#sym-641812)

Комментарий исходника

```
Support for incremental insertion.
```

<a id="sym-641800"></a>

## gte::ConvexHull3::ConvexHull3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 116 · function

```
gte::ConvexHull3::ConvexHull3(unsigned int numThreads)
```

AST · строки 116–127

```
117 Инициализирует — : mEpsilon((InputType)0), mDimension(0), mLine(Vector3<InputType>::Zero(), Vector3<InputType>::Zero()), mPlane(Vector3<InputType>::Zero(), (InputType)0), mNumPoints(0), mNumUniquePoints(0), mPoints(nullptr), mNumThreads(numThreads)
126 Пустое тело функции.
```

<a id="sym-641801"></a>

## gte::ConvexHull3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 130 · function

```
bool gte::ConvexHull3::operator ()(int numPoints,Vector3<InputType> const * points,InputType epsilon)
```

AST · строки 130–223

```
133 Записывает в mEpsilon значение std::max(epsilon, (InputType)0)
134 Записывает в mDimension значение 0
135 Записывает в mLine.origin значение Vector3<InputType>::Zero()
136 Записывает в mLine.direction значение Vector3<InputType>::Zero()
137 Записывает в mPlane.normal значение Vector3<InputType>::Zero()
138 Записывает в mPlane.constant значение (InputType)0
139 Записывает в mNumPoints значение numPoints
140 Записывает в mNumUniquePoints значение 0
141 Записывает в mPoints значение points
142 Вызывает mHullUnordered.clear()
143 Вызывает mHullMesh.Clear()
145 Объявляет — int i, j;
146 Если (mNumPoints < 4)
149   Возвращает false
152 Объявляет — IntrinsicsVector3<InputType> info(mNumPoints, mPoints, mEpsilon);
153 Если (info.dimension == 0)
156   Возвращает false
159 Если (info.dimension == 1)
162   Записывает в mDimension значение 1
163   Записывает в mLine значение Line3<InputType>(info.origin, info.direction[0])
164   Возвращает false
167 Если (info.dimension == 2)
170   Записывает в mDimension значение 2
171   Записывает в mPlane значение Plane3<InputType>(UnitCross(info.direction[0], info.direction[1]), info.origin)
173   Возвращает false
176 Записывает в mDimension значение 3
179 Вызывает mComputePoints.resize(mNumPoints)
180 Вызывает mQuery.Set(mNumPoints, &mComputePoints[0])
181 Цикл — for (i = 0; i < mNumPoints; ++i)
183   Цикл — for (j = 0; j < 3; ++j)
185     Записывает в mComputePoints[i][j] значение points[i][j]
191 Если (!info.extremeCCW)
193   Вызывает std::swap(info.extreme[2], info.extreme[3])
196 Вызывает mHullUnordered.push_back(TriangleKey<true>(info.extreme[1], info.extreme[2], info.extreme[3]))
198 Вызывает mHullUnordered.push_back(TriangleKey<true>(info.extreme[0], info.extreme[3], info.extreme[2]))
200 Вызывает mHullUnordered.push_back(TriangleKey<true>(info.extreme[0], info.extreme[1], info.extreme[3]))
202 Вызывает mHullUnordered.push_back(TriangleKey<true>(info.extreme[0], info.extreme[2], info.extreme[1]))
208 Объявляет — std::set<Vector3<InputType>> processed;
209 Цикл — for (i = 0; i < 4; ++i)
211   Вызывает processed.insert(points[info.extreme[i]])
213 Цикл — for (i = 0; i < mNumPoints; ++i)
215   Если (processed.find(points[i]) == processed.end())
217     Вызывает Update(i)
218     Вызывает processed.insert(points[i])
221 Записывает в mNumUniquePoints значение static_cast<int>(processed.size())
222 Возвращает true
```

<a id="sym-641802"></a>

## gte::ConvexHull3::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 226 · function

```
InputType gte::ConvexHull3::GetEpsilon() const
```

AST · строки 226–229

```
228 Возвращает mEpsilon
```

<a id="sym-641803"></a>

## gte::ConvexHull3::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 232 · function

```
int gte::ConvexHull3::GetDimension() const
```

AST · строки 232–235

```
234 Возвращает mDimension
```

<a id="sym-641804"></a>

## gte::ConvexHull3::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 238 · function

```
Line3<InputType> const & gte::ConvexHull3::GetLine() const
```

Границы Ctags · строки 238–241

```
240 Возвращает mLine
```

<a id="sym-641805"></a>

## gte::ConvexHull3::GetPlane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 244 · function

```
Plane3<InputType> const & gte::ConvexHull3::GetPlane() const
```

Границы Ctags · строки 244–247

```
246 Возвращает mPlane
```

<a id="sym-641806"></a>

## gte::ConvexHull3::GetNumPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 250 · function

```
int gte::ConvexHull3::GetNumPoints() const
```

AST · строки 250–253

```
252 Возвращает mNumPoints
```

<a id="sym-641807"></a>

## gte::ConvexHull3::GetNumUniquePoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 256 · function

```
int gte::ConvexHull3::GetNumUniquePoints() const
```

AST · строки 256–259

```
258 Возвращает mNumUniquePoints
```

<a id="sym-641808"></a>

## gte::ConvexHull3::GetPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 262 · function

```
Vector3<InputType> const * gte::ConvexHull3::GetPoints() const
```

AST · строки 262–265

```
264 Возвращает mPoints
```

<a id="sym-641809"></a>

## gte::ConvexHull3::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 268 · function

```
PrimalQuery3<ComputeType> const & gte::ConvexHull3::GetQuery() const
```

Границы Ctags · строки 268–271

```
270 Возвращает mQuery
```

<a id="sym-641810"></a>

## gte::ConvexHull3::GetHullUnordered

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 274 · function

```
std::vector<TriangleKey<true>> const & gte::ConvexHull3::GetHullUnordered() const
```

Границы Ctags · строки 274–277

```
276 Возвращает mHullUnordered
```

<a id="sym-641811"></a>

## gte::ConvexHull3::GetHullMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 280 · function

```
ETManifoldMesh const & gte::ConvexHull3::GetHullMesh() const
```

Границы Ctags · строки 280–292

```
283 Если (mHullMesh.GetTriangles().size() == 0)
285   Перебор — for (auto const& tri : mHullUnordered)
287     Вызывает mHullMesh.Insert(tri.V[0], tri.V[1], tri.V[2])
291 Возвращает mHullMesh
```

<a id="sym-641812"></a>

## gte::ConvexHull3::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 295 · function

```
void gte::ConvexHull3::Update(int i)
```

AST · строки 295–427

```
319 Объявляет — unsigned int numFaces = static_cast<unsigned int>(mHullUnordered.size());
320 Объявляет — std::vector<int> queryResult(numFaces);
321 Если (mNumThreads > 1 && numFaces >= mNumThreads)
324   Объявляет — unsigned int numFacesPerThread = numFaces / mNumThreads;
325   Объявляет — std::vector<unsigned int> jmin(mNumThreads), jmax(mNumThreads);
326   Цикл — for (unsigned int t = 0; t < mNumThreads; ++t)
328     Записывает в jmin[t] значение t * numFacesPerThread
329     Записывает в jmax[t] значение jmin[t] + numFacesPerThread - 1
331   Записывает в jmax[mNumThreads - 1] значение numFaces - 1
334   Объявляет — std::vector<std::thread> process(mNumThreads);
335   Цикл — for (unsigned int t = 0; t < mNumThreads; ++t)
337     Записывает в process[t] значение std::thread([this, i, t, &jmin, &jmax, &queryResult]() { for (unsigned int j = jmin[t]; j <= jmax[t]; ++j) { TriangleKey<true> const& tri = mHullUnordered[j]; queryResult[j] = mQuery.ToPlane(i, tri.V[0], tri.V[1], tri.V[2]); } })
349   Цикл — for (unsigned int t = 0; t < mNumThreads; ++t)
351     Вызывает process[t].join()
354 Иначе
356   Объявляет — unsigned int j = 0;
357   Перебор — for (auto const& tri : mHullUnordered)
359     Записывает в queryResult[j++] значение mQuery.ToPlane(i, tri.V[0], tri.V[1], tri.V[2])
363 Объявляет — std::map<EdgeKey<false>, std::pair<int, int>> terminator;
364 Объявляет — std::vector<TriangleKey<true>> backFaces;
365 Объявляет — bool existsFrontFacingTriangle = false;
366 Объявляет — unsigned int j = 0;
367 Перебор — for (auto const& tri : mHullUnordered)
369   Если (queryResult[j++] <= 0)
373     Вызывает backFaces.push_back(tri)
383     Цикл — for (int j0 = 2, j1 = 0; j1 < 3; j0 = j1++)
385       Объявляет — int v0 = tri.V[j0], v1 = tri.V[j1];
386       Объявляет — EdgeKey<false> edge(v0, v1);
387       Объявляет — auto iter = terminator.find(edge);
388       Если (iter == terminator.end())
391         Вызывает terminator.insert(std::make_pair(edge, std::make_pair(v0, v1)))
393       Иначе
396         Вызывает terminator.erase(edge)
400   Иначе
406     Записывает в existsFrontFacingTriangle значение true
410 Если (!existsFrontFacingTriangle)
414   Завершает вызов без значения
419 Записывает в mHullUnordered значение backFaces
423 Перебор — for (auto const& edge : terminator)
425   Вызывает mHullUnordered.push_back(TriangleKey<true>(i, edge.second.second, edge.second.first))
```

<a id="sym-641813"></a>

## gte::ConvexHull3::Update::__anon12fc046a0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexHull3.h, строка 339 · function

```
gte::ConvexHull3::Update::__anon12fc046a0102()
```

Лямбда AST · строки 339–345

```
337 Захват лямбды — [this, i, t, &jmin, &jmax, &queryResult]
340 Цикл — for (unsigned int j = jmin[t]; j <= jmax[t]; ++j)
342   Объявляет — TriangleKey<true> const& tri = mHullUnordered[j];
343   Записывает в queryResult[j] значение mQuery.ToPlane(i, tri.V[0], tri.V[1], tri.V[2])
```

<a id="sym-641814"></a>

## gte::ConvexPolyhedron3::ConvexPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 41 · prototype

```
gte::ConvexPolyhedron3::ConvexPolyhedron3()
```

[Разбор связанной реализации](symbols-0642.md#sym-641818)

Комментарий исходника

```
Construction.  The convex polyhedra represented by this class has
triangle faces that are counterclockwise ordered when viewed from
outside the polyhedron.  No attempt is made to verify that the
polyhedron is convex; the caller is responsible for enforcing this.
The constructors move (not copy!) the input arrays.  The constructor
succeeds when the number of vertices is at least 4 and the number of
indices is at least 12.  If the constructor fails, no move occurs
and the member arrays have no elements.

To support geometric algorithms that are formulated using convex
quadratic programming (such as computing the distance from a point to
a convex polyhedron), it is necessary to know the planes of the faces
and an axis-aligned bounding box.  If you want either the faces or the
box, pass 'true' to the appropriate parameters.  When planes are
generated, the normals are not created to be unit length in order to
support queries using exact rational arithmetic.  If a normal to a
face is N = (n0,n1,n2) and V is a vertex of the face, the plane is
Dot(N,X-V) = 0 and is stored as Dot(n0,n1,n2,-Dot(N,V)).  The normals
are computed to be outer pointing.
```

<a id="sym-641815"></a>

## gte::ConvexPolyhedron3::ConvexPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 42 · prototype

```
gte::ConvexPolyhedron3::ConvexPolyhedron3(std::vector<Vector3<Real>> && inVertices,std::vector<int> && inIndices,bool wantPlanes,bool wantAlignedBox)
```

[Разбор связанной реализации](symbols-0642.md#sym-641819)

<a id="sym-641816"></a>

## gte::ConvexPolyhedron3::GeneratePlanes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 47 · prototype

```
void gte::ConvexPolyhedron3::GeneratePlanes()
```

[Разбор связанной реализации](symbols-0642.md#sym-641820)

Комментарий исходника

```
If you modifty the vertices or indices and you want the new face
planes or aligned box computed, call these functions.
```

<a id="sym-641817"></a>

## gte::ConvexPolyhedron3::GenerateAlignedBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 48 · prototype

```
void gte::ConvexPolyhedron3::GenerateAlignedBox()
```

[Разбор связанной реализации](symbols-0642.md#sym-641821)

<a id="sym-641818"></a>

## gte::ConvexPolyhedron3::ConvexPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 58 · function

```
gte::ConvexPolyhedron3::ConvexPolyhedron3()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-641819"></a>

## gte::ConvexPolyhedron3::ConvexPolyhedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 63 · function

```
gte::ConvexPolyhedron3::ConvexPolyhedron3(std::vector<Vector3<Real>> && inVertices,std::vector<int> && inIndices,bool wantPlanes,bool wantAlignedBox)
```

AST · строки 63–81

```
66 Если (inVertices.size() >= 4 && inIndices.size() >= 12)
68   Записывает в vertices значение std::move(inVertices)
69   Записывает в indices значение std::move(inIndices)
71   Если (wantPlanes)
73     Вызывает GeneratePlanes()
76   Если (wantAlignedBox)
78     Вызывает GenerateAlignedBox()
```

<a id="sym-641820"></a>

## gte::ConvexPolyhedron3::GeneratePlanes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 84 · function

```
void gte::ConvexPolyhedron3::GeneratePlanes()
```

AST · строки 84–101

```
86 Если (vertices.size() > 0 && indices.size() > 0)
88   Объявляет — uint32_t const numTriangles = static_cast<uint32_t>(indices.size()) / 3;
89   Вызывает planes.resize(numTriangles)
90   Цикл — for (uint32_t t = 0, i = 0; t < numTriangles; ++t)
92     Объявляет — Vector3<Real> V0 = vertices[indices[i++]];
93     Объявляет — Vector3<Real> V1 = vertices[indices[i++]];
94     Объявляет — Vector3<Real> V2 = vertices[indices[i++]];
95     Объявляет — Vector3<Real> E1 = V1 - V0;
96     Объявляет — Vector3<Real> E2 = V2 - V0;
97     Объявляет — Vector3<Real> N = Cross(E1, E2);
98     Записывает в planes[t] значение HLift(N, -Dot(N, V0))
```

<a id="sym-641821"></a>

## gte::ConvexPolyhedron3::GenerateAlignedBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteConvexPolyhedron3.h, строка 104 · function

```
void gte::ConvexPolyhedron3::GenerateAlignedBox()
```

AST · строки 104–111

```
106 Если (vertices.size() > 0 && indices.size() > 0)
108   Вызывает ComputeExtremes(static_cast<int>(vertices.size()), vertices.data(), alignedBox.min, alignedBox.max)
```

<a id="sym-641822"></a>

## gte::CosEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 29 · prototype

```
Real gte::CosEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641830)

Комментарий исходника

```
The input constraint is x in [-pi/2,pi/2].  For example,
float x; // in [-pi/2,pi/2]
float result = CosEstimate<float>::Degree<4>(x);
```

<a id="sym-641823"></a>

## gte::CosEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 37 · prototype

```
Real gte::CosEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641831)

Комментарий исходника

```
The input x can be any real number.  Range reduction is used to
generate a value y in [-pi/2,pi/2] and a sign s for which
cos(y) = s*cos(x).  For example,
float x;  // x any real number
float result = CosEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-641824"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 43 · prototype

```
Real gte::CosEstimate::Evaluate(degree<2>,Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641832)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-641825"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 44 · prototype

```
Real gte::CosEstimate::Evaluate(degree<4>,Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641833)

<a id="sym-641826"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 45 · prototype

```
Real gte::CosEstimate::Evaluate(degree<6>,Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641834)

<a id="sym-641827"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 46 · prototype

```
Real gte::CosEstimate::Evaluate(degree<8>,Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641835)

<a id="sym-641828"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 47 · prototype

```
Real gte::CosEstimate::Evaluate(degree<10>,Real x)
```

[Разбор связанной реализации](symbols-0642.md#sym-641836)

<a id="sym-641829"></a>

## gte::CosEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 50 · prototype

```
void gte::CosEstimate::Reduce(Real x,Real & y,Real & sign)
```

[Разбор связанной реализации](symbols-0642.md#sym-641837)

Комментарий исходника

```
Support for range reduction.
```

<a id="sym-641830"></a>

## gte::CosEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 56 · function

```
Real gte::CosEstimate::Degree(Real x)
```

AST · строки 56–59

```
58 Возвращает Evaluate(degree<D>(), x)
```

<a id="sym-641831"></a>

## gte::CosEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 63 · function

```
Real gte::CosEstimate::DegreeRR(Real x)
```

AST · строки 63–69

```
65 Объявляет — Real y, sign;
66 Вызывает Reduce(x, y, sign)
67 Объявляет — Real poly = sign * Degree<D>(y);
68 Возвращает poly
```

<a id="sym-641832"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 72 · function

```
Real gte::CosEstimate::Evaluate(degree<2>,Real x)
```

AST · строки 72–79

```
74 Объявляет — Real xsqr = x * x;
75 Объявляет — Real poly;
76 Записывает в poly значение (Real)GTE_C_COS_DEG2_C1
77 Записывает в poly значение (Real)GTE_C_COS_DEG2_C0 + poly * xsqr
78 Возвращает poly
```

<a id="sym-641833"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 82 · function

```
Real gte::CosEstimate::Evaluate(degree<4>,Real x)
```

AST · строки 82–90

```
84 Объявляет — Real xsqr = x * x;
85 Объявляет — Real poly;
86 Записывает в poly значение (Real)GTE_C_COS_DEG4_C2
87 Записывает в poly значение (Real)GTE_C_COS_DEG4_C1 + poly * xsqr
88 Записывает в poly значение (Real)GTE_C_COS_DEG4_C0 + poly * xsqr
89 Возвращает poly
```

<a id="sym-641834"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 93 · function

```
Real gte::CosEstimate::Evaluate(degree<6>,Real x)
```

AST · строки 93–102

```
95 Объявляет — Real xsqr = x * x;
96 Объявляет — Real poly;
97 Записывает в poly значение (Real)GTE_C_COS_DEG6_C3
98 Записывает в poly значение (Real)GTE_C_COS_DEG6_C2 + poly * xsqr
99 Записывает в poly значение (Real)GTE_C_COS_DEG6_C1 + poly * xsqr
100 Записывает в poly значение (Real)GTE_C_COS_DEG6_C0 + poly * xsqr
101 Возвращает poly
```

<a id="sym-641835"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 105 · function

```
Real gte::CosEstimate::Evaluate(degree<8>,Real x)
```

AST · строки 105–115

```
107 Объявляет — Real xsqr = x * x;
108 Объявляет — Real poly;
109 Записывает в poly значение (Real)GTE_C_COS_DEG8_C4
110 Записывает в poly значение (Real)GTE_C_COS_DEG8_C3 + poly * xsqr
111 Записывает в poly значение (Real)GTE_C_COS_DEG8_C2 + poly * xsqr
112 Записывает в poly значение (Real)GTE_C_COS_DEG8_C1 + poly * xsqr
113 Записывает в poly значение (Real)GTE_C_COS_DEG8_C0 + poly * xsqr
114 Возвращает poly
```

<a id="sym-641836"></a>

## gte::CosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 118 · function

```
Real gte::CosEstimate::Evaluate(degree<10>,Real x)
```

AST · строки 118–129

```
120 Объявляет — Real xsqr = x * x;
121 Объявляет — Real poly;
122 Записывает в poly значение (Real)GTE_C_COS_DEG10_C5
123 Записывает в poly значение (Real)GTE_C_COS_DEG10_C4 + poly * xsqr
124 Записывает в poly значение (Real)GTE_C_COS_DEG10_C3 + poly * xsqr
125 Записывает в poly значение (Real)GTE_C_COS_DEG10_C2 + poly * xsqr
126 Записывает в poly значение (Real)GTE_C_COS_DEG10_C1 + poly * xsqr
127 Записывает в poly значение (Real)GTE_C_COS_DEG10_C0 + poly * xsqr
128 Возвращает poly
```

<a id="sym-641837"></a>

## gte::CosEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCosEstimate.h, строка 132 · function

```
void gte::CosEstimate::Reduce(Real x,Real & y,Real & sign)
```

AST · строки 132–161

```
135 Объявляет — Real quotient = (Real)GTE_C_INV_TWO_PI * x;
136 Если (x >= (Real)0)
138   Записывает в quotient значение (Real)((int)(quotient + (Real)0.5))
140 Иначе
142   Записывает в quotient значение (Real)((int)(quotient - (Real)0.5))
144 Записывает в y значение x - (Real)GTE_C_TWO_PI * quotient
147 Если (y > (Real)GTE_C_HALF_PI)
149   Записывает в y значение (Real)GTE_C_PI - y
150   Записывает в sign значение (Real)-1
152 Иначе
152   Если (y < (Real)-GTE_C_HALF_PI)
154     Записывает в y значение (Real)-GTE_C_PI - y
155     Записывает в sign значение (Real)-1
157   Иначе
159     Записывает в sign значение (Real)1
```

<a id="sym-641838"></a>

## gte::CubicRootsQR::operator () 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 31 · prototype

```
uint32_t gte::CubicRootsQR::operator () (uint32_t maxIterations,Real c0,Real c1,Real c2,uint32_t & numRoots,std::array<Real,3> & roots)
```

[Разбор связанной реализации](symbols-0642.md#sym-641845)

Комментарий исходника

```
Solve p(x) = c0 + c1 * x + c2 * x^2 + x^3 = 0.
```

<a id="sym-641839"></a>

## gte::CubicRootsQR::operator () 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 37 · prototype

```
uint32_t gte::CubicRootsQR::operator () (uint32_t maxIterations,Matrix & A,uint32_t & numRoots,std::array<Real,3> & roots)
```

[Разбор связанной реализации](symbols-0642.md#sym-641846)

Комментарий исходника

```
Compute the real eigenvalues of the upper Hessenberg matrix A.  The
matrix is modified by in-place operations, so if you need to remember
A, you must make your own copy before calling this function.
```

<a id="sym-641840"></a>

## gte::CubicRootsQR::DoIteration

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 41 · prototype

```
void gte::CubicRootsQR::DoIteration(std::array<Real,3> const & V,Matrix & A)
```

[Разбор связанной реализации](symbols-0642.md#sym-641847)

<a id="sym-641841"></a>

## gte::CubicRootsQR::House

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 44 · prototype

```
std::array<Real,N> gte::CubicRootsQR::House(std::array<Real,N> const & X)
```

[Разбор связанной реализации](symbols-0642.md#sym-641848)

<a id="sym-641842"></a>

## gte::CubicRootsQR::RowHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 47 · prototype

```
void gte::CubicRootsQR::RowHouse(int rmin,int rmax,int cmin,int cmax,std::array<Real,N> const & V,std::array<Real,N> const & MV,Matrix & A)
```

[Разбор связанной реализации](symbols-0642.md#sym-641849)

<a id="sym-641843"></a>

## gte::CubicRootsQR::ColHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 51 · prototype

```
void gte::CubicRootsQR::ColHouse(int rmin,int rmax,int cmin,int cmax,std::array<Real,N> const & V,std::array<Real,N> const & MV,Matrix & A)
```

[Разбор связанной реализации](symbols-0642.md#sym-641850)

<a id="sym-641844"></a>

## gte::CubicRootsQR::GetQuadraticRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 54 · prototype

```
void gte::CubicRootsQR::GetQuadraticRoots(int i0,int i1,Matrix const & A,uint32_t & numRoots,std::array<Real,3> & roots)
```

[Разбор связанной реализации](symbols-0642.md#sym-641851)

<a id="sym-641845"></a>

## gte::CubicRootsQR::operator () 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 60 · function

```
uint32_t gte::CubicRootsQR::operator () (uint32_t maxIterations,Real c0,Real c1,Real c2,uint32_t & numRoots,std::array<Real,3> & roots)
```

AST · строки 60–85

```
65 Объявляет — Matrix A;
66 Записывает в A[0][0] значение (Real)0
67 Записывает в A[0][1] значение (Real)0
68 Записывает в A[0][2] значение -c0
69 Записывает в A[1][0] значение (Real)1
70 Записывает в A[1][1] значение (Real)0
71 Записывает в A[1][2] значение -c1
72 Записывает в A[2][0] значение (Real)0
73 Записывает в A[2][1] значение (Real)1
74 Записывает в A[2][2] значение -c2
78 Объявляет — std::array<Real, 3> V{ (Real)1, (Real)0.36602540378443865, (Real)0.36602540378443865 };
82 Вызывает DoIteration(V, A)
84 Возвращает operator()(maxIterations, A, numRoots, roots)
```

<a id="sym-641846"></a>

## gte::CubicRootsQR::operator () 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 88 · function

```
uint32_t gte::CubicRootsQR::operator () (uint32_t maxIterations,Matrix & A,uint32_t & numRoots,std::array<Real,3> & roots)
```

AST · строки 88–126

```
91 Записывает в numRoots значение 0
92 Вызывает std::fill(roots.begin(), roots.end(), (Real)0)
94 Цикл — for (uint32_t numIterations = 0; numIterations < maxIterations; ++numIterations)
97   Объявляет — Real tr = A[1][1] + A[2][2];
98   Объявляет — Real det = A[1][1] * A[2][2] - A[1][2] * A[2][1];
99   Объявляет — std::array<Real, 3> X{ A[0][0] * A[0][0] + A[0][1] * A[1][0] - tr * A[0][0] + det, A[1][0] * (A[0][0] + A[1][1] - tr), A[1][0] * A[2][1] };
103   Объявляет — std::array<Real, 3> V = House<3>(X);
104   Вызывает DoIteration(V, A)
107   Объявляет — Real tr01 = A[0][0] + A[1][1];
108   Если (tr01 + A[1][0] == tr01)
110     Записывает в numRoots значение 1
111     Записывает в roots[0] значение A[0][0]
112     Вызывает GetQuadraticRoots(1, 2, A, numRoots, roots)
113     Возвращает numIterations
116   Объявляет — Real tr12 = A[1][1] + A[2][2];
117   Если (tr12 + A[2][1] == tr12)
119     Записывает в numRoots значение 1
120     Записывает в roots[0] значение A[2][2]
121     Вызывает GetQuadraticRoots(0, 1, A, numRoots, roots)
122     Возвращает numIterations
125 Возвращает maxIterations
```

<a id="sym-641847"></a>

## gte::CubicRootsQR::DoIteration

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 129 · function

```
void gte::CubicRootsQR::DoIteration(std::array<Real,3> const & V,Matrix & A)
```

AST · строки 129–142

```
131 Объявляет — Real multV = ((Real)-2) / (V[0] * V[0] + V[1] * V[1] + V[2] * V[2]);
132 Объявляет — std::array<Real, 3> MV{ multV * V[0], multV * V[1], multV * V[2] };
133 Вызывает RowHouse<3>(0, 2, 0, 2, V, MV, A)
134 Вызывает ColHouse<3>(0, 2, 0, 2, V, MV, A)
136 Объявляет — std::array<Real, 2> Y{ A[1][0], A[2][0] };
137 Объявляет — std::array<Real, 2> W = House<2>(Y);
138 Объявляет — Real multW = ((Real)-2) / (W[0] * W[0] + W[1] * W[1]);
139 Объявляет — std::array<Real, 2> MW{ multW * W[0], multW * W[1] };
140 Вызывает RowHouse<2>(1, 2, 0, 2, W, MW, A)
141 Вызывает ColHouse<2>(0, 2, 1, 2, W, MW, A)
```

<a id="sym-641848"></a>

## gte::CubicRootsQR::House

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 146 · function

```
std::array<Real,N> gte::CubicRootsQR::House(std::array<Real,N> const & X)
```

AST · строки 146–166

```
148 Объявляет — std::array<Real, N> V;
149 Объявляет — Real length = (Real)0;
150 Цикл — for (int i = 0; i < N; ++i)
152   Обновляет length операцией += с X[i] * X[i]
154 Записывает в length значение std::sqrt(length)
155 Если (length != (Real)0)
157   Объявляет — Real sign = (X[0] >= (Real)0 ? (Real)1 : (Real)-1);
158   Объявляет — Real denom = X[0] + sign * length;
159   Цикл — for (int i = 1; i < N; ++i)
161     Записывает в V[i] значение X[i] / denom
164 Записывает в V[0] значение (Real)1
165 Возвращает V
```

<a id="sym-641849"></a>

## gte::CubicRootsQR::RowHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 170 · function

```
void gte::CubicRootsQR::RowHouse(int rmin,int rmax,int cmin,int cmax,std::array<Real,N> const & V,std::array<Real,N> const & MV,Matrix & A)
```

AST · строки 170–191

```
173 Объявляет — std::array<Real, 3> W;
175 Цикл — for (int c = cmin; c <= cmax; ++c)
177   Записывает в W[c] значение (Real)0
178   Цикл — for (int r = rmin, k = 0; r <= rmax; ++r, ++k)
180     Обновляет W[c] операцией += с V[k] * A[r][c]
184 Цикл — for (int r = rmin, k = 0; r <= rmax; ++r, ++k)
186   Цикл — for (int c = cmin; c <= cmax; ++c)
188     Обновляет A[r][c] операцией += с MV[k] * W[c]
```

<a id="sym-641850"></a>

## gte::CubicRootsQR::ColHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 195 · function

```
void gte::CubicRootsQR::ColHouse(int rmin,int rmax,int cmin,int cmax,std::array<Real,N> const & V,std::array<Real,N> const & MV,Matrix & A)
```

AST · строки 195–216

```
198 Объявляет — std::array<Real, 3> W;
200 Цикл — for (int r = rmin; r <= rmax; ++r)
202   Записывает в W[r] значение (Real)0
203   Цикл — for (int c = cmin, k = 0; c <= cmax; ++c, ++k)
205     Обновляет W[r] операцией += с V[k] * A[r][c]
209 Цикл — for (int r = rmin; r <= rmax; ++r)
211   Цикл — for (int c = cmin, k = 0; c <= cmax; ++c, ++k)
213     Обновляет A[r][c] операцией += с W[r] * MV[k]
```

<a id="sym-641851"></a>

## gte::CubicRootsQR::GetQuadraticRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCubicRootsQR.h, строка 219 · function

```
void gte::CubicRootsQR::GetQuadraticRoots(int i0,int i1,Matrix const & A,uint32_t & numRoots,std::array<Real,3> & roots)
```

AST · строки 219–239

```
228 Объявляет — Real trace = A[i0][i0] + A[i1][i1];
229 Объявляет — Real halfTrace = trace * (Real)0.5;
230 Объявляет — Real determinant = A[i0][i0] * A[i1][i1] - A[i0][i1] * A[i1][i0];
231 Объявляет — Real discriminant = halfTrace * halfTrace - determinant;
232 Если (discriminant >= (Real)0)
234   Объявляет — Real sign = (trace >= (Real)0 ? (Real)1 : (Real)-1);
235   Объявляет — Real root = halfTrace + sign * std::sqrt(discriminant);
236   Записывает в roots[numRoots++] значение root
237   Записывает в roots[numRoots++] значение trace - root
```

<a id="sym-641852"></a>

## gte::Cylinder3::Cylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 28 · prototype

```
gte::Cylinder3::Cylinder3()
```

[Разбор связанной реализации](symbols-0642.md#sym-641860)

Комментарий исходника

```
Construction and destruction.  The default constructor sets axis to
(0,0,1), radius to 1, and height to 1.
```

<a id="sym-641853"></a>

## gte::Cylinder3::Cylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 29 · prototype

```
gte::Cylinder3::Cylinder3(Line3<Real> const & inAxis,Real inRadius,Real inHeight)
```

[Разбор связанной реализации](symbols-0642.md#sym-641861)

<a id="sym-641854"></a>

## gte::Cylinder3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 36 · prototype

```
bool gte::Cylinder3::operator ==(Cylinder3 const & cylinder) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641862)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-641855"></a>

## gte::Cylinder3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 37 · prototype

```
bool gte::Cylinder3::operator !=(Cylinder3 const & cylinder) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641863)

<a id="sym-641856"></a>

## gte::Cylinder3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 38 · prototype

```
bool gte::Cylinder3::operator <(Cylinder3 const & cylinder) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641864)

<a id="sym-641857"></a>

## gte::Cylinder3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 39 · prototype

```
bool gte::Cylinder3::operator <=(Cylinder3 const & cylinder) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641865)

<a id="sym-641858"></a>

## gte::Cylinder3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 40 · prototype

```
bool gte::Cylinder3::operator >(Cylinder3 const & cylinder) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641866)

<a id="sym-641859"></a>

## gte::Cylinder3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 41 · prototype

```
bool gte::Cylinder3::operator >=(Cylinder3 const & cylinder) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641867)

<a id="sym-641860"></a>

## gte::Cylinder3::Cylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 46 · function

```
gte::Cylinder3::Cylinder3()
```

AST · строки 46–52

```
47 Инициализирует — : axis(Line3<Real>()), radius((Real)1), height((Real)1)
51 Пустое тело функции.
```

<a id="sym-641861"></a>

## gte::Cylinder3::Cylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 55 · function

```
gte::Cylinder3::Cylinder3(Line3<Real> const & inAxis,Real inRadius,Real inHeight)
```

AST · строки 55–62

```
57 Инициализирует — : axis(inAxis), radius(inRadius), height(inHeight)
61 Пустое тело функции.
```

<a id="sym-641862"></a>

## gte::Cylinder3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 65 · function

```
bool gte::Cylinder3::operator ==(Cylinder3 const & cylinder) const
```

AST · строки 65–70

```
67 Возвращает axis == cylinder.axis && radius == cylinder.radius && height == cylinder.height
```

<a id="sym-641863"></a>

## gte::Cylinder3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 73 · function

```
bool gte::Cylinder3::operator !=(Cylinder3 const & cylinder) const
```

AST · строки 73–76

```
75 Возвращает !operator==(cylinder)
```

<a id="sym-641864"></a>

## gte::Cylinder3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 79 · function

```
bool gte::Cylinder3::operator <(Cylinder3 const & cylinder) const
```

AST · строки 79–102

```
81 Если (axis < cylinder.axis)
83   Возвращает true
86 Если (axis > cylinder.axis)
88   Возвращает false
91 Если (radius < cylinder.radius)
93   Возвращает true
96 Если (radius > cylinder.radius)
98   Возвращает false
101 Возвращает height < cylinder.height
```

<a id="sym-641865"></a>

## gte::Cylinder3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 105 · function

```
bool gte::Cylinder3::operator <=(Cylinder3 const & cylinder) const
```

AST · строки 105–108

```
107 Возвращает operator<(cylinder) || operator==(cylinder)
```

<a id="sym-641866"></a>

## gte::Cylinder3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 111 · function

```
bool gte::Cylinder3::operator >(Cylinder3 const & cylinder) const
```

AST · строки 111–114

```
113 Возвращает !operator<=(cylinder)
```

<a id="sym-641867"></a>

## gte::Cylinder3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteCylinder3.h, строка 117 · function

```
bool gte::Cylinder3::operator >=(Cylinder3 const & cylinder) const
```

AST · строки 117–120

```
119 Возвращает !operator<(cylinder)
```

<a id="sym-641868"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDCPQuery.h, строка 29 · prototype

```
Result gte::DCPQuery::operator ()(Type0 const & primitive0,Type1 const & primitive1)
```

Реализация для этой записи пока не установлена.

<a id="sym-641869"></a>

## gte::DarbouxFrame3::DarbouxFrame3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDarbouxFrame.h, строка 23 · prototype

```
gte::DarbouxFrame3::DarbouxFrame3(std::shared_ptr<ParametricSurface<3,Real>> const & surface)
```

[Разбор связанной реализации](symbols-0642.md#sym-641872)

Комментарий исходника

```
Construction.  The curve must persist as long as the DarbouxFrame3
object does.
```

<a id="sym-641870"></a>

## gte::DarbouxFrame3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDarbouxFrame.h, строка 32 · prototype

```
void gte::DarbouxFrame3::operator ()(Real u,Real v,Vector3<Real> & position,Vector3<Real> & tangent0,Vector3<Real> & tangent1,Vector3<Real> & normal) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641873)

Комментарий исходника

```
Get a coordinate frame, {T0, T1, N}.  At a nondegenerate surface
points, dX/du and dX/dv are linearly independent tangent vectors.
The frame is constructed as
T0 = (dX/du)/|dX/du|
N  = Cross(dX/du,dX/dv)/|Cross(dX/du,dX/dv)|
T1 = Cross(N, T0)
so that {T0, T1, N} is a right-handed orthonormal set.
```

<a id="sym-641871"></a>

## gte::DarbouxFrame3::GetPrincipalInformation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDarbouxFrame.h, строка 36 · prototype

```
void gte::DarbouxFrame3::GetPrincipalInformation(Real u,Real v,Real & curvature0,Real & curvature1,Vector3<Real> & direction0,Vector3<Real> & direction1) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641874)

Комментарий исходника

```
Compute the principal curvatures and principal directions.
```

<a id="sym-641872"></a>

## gte::DarbouxFrame3::DarbouxFrame3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDarbouxFrame.h, строка 45 · function

```
gte::DarbouxFrame3::DarbouxFrame3(std::shared_ptr<ParametricSurface<3,Real>> const & surface)
```

AST · строки 45–50

```
47 Инициализирует — : mSurface(surface)
49 Пустое тело функции.
```

<a id="sym-641873"></a>

## gte::DarbouxFrame3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDarbouxFrame.h, строка 53 · function

```
void gte::DarbouxFrame3::operator ()(Real u,Real v,Vector3<Real> & position,Vector3<Real> & tangent0,Vector3<Real> & tangent1,Vector3<Real> & normal) const
```

AST · строки 53–65

```
56 Объявляет — Vector3<Real> values[6];
57 Вызывает mSurface->Evaluate(u, v, 1, values)
58 Записывает в position значение values[0]
59 Записывает в tangent0 значение values[1]
60 Вызывает Normalize(tangent0)
61 Записывает в tangent1 значение values[2]
62 Вызывает Normalize(tangent1)
63 Записывает в normal значение UnitCross(tangent0, tangent1)
64 Записывает в tangent1 значение Cross(normal, tangent0)
```

<a id="sym-641874"></a>

## gte::DarbouxFrame3::GetPrincipalInformation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDarbouxFrame.h, строка 68 · function

```
void gte::DarbouxFrame3::GetPrincipalInformation(Real u,Real v,Real & curvature0,Real & curvature1,Vector3<Real> & direction0,Vector3<Real> & direction1) const
```

AST · строки 68–158

```
94 Объявляет — Vector3<Real> values[6];
95 Вызывает mSurface->Evaluate(u, v, 2, values)
96 Объявляет — Vector3<Real> derU = values[1];
97 Объявляет — Vector3<Real> derV = values[2];
98 Объявляет — Vector3<Real> derUU = values[3];
99 Объявляет — Vector3<Real> derUV = values[4];
100 Объявляет — Vector3<Real> derVV = values[5];
103 Объявляет — Matrix2x2<Real> metricTensor;
104 Записывает в metricTensor(0, 0) значение Dot(values[1], values[1])
105 Записывает в metricTensor(0, 1) значение Dot(values[1], values[2])
106 Записывает в metricTensor(1, 0) значение metricTensor(0, 1)
107 Записывает в metricTensor(1, 1) значение Dot(values[2], values[2])
110 Объявляет — Vector3<Real> normal = UnitCross(values[1], values[2]);
111 Объявляет — Matrix2x2<Real> curvatureTensor;
112 Записывает в curvatureTensor(0, 0) значение -Dot(normal, derUU)
113 Записывает в curvatureTensor(0, 1) значение -Dot(normal, derUV)
114 Записывает в curvatureTensor(1, 0) значение curvatureTensor(0, 1)
115 Записывает в curvatureTensor(1, 1) значение -Dot(normal, derVV)
118 Объявляет — Real c0 = Determinant(curvatureTensor);
119 Объявляет — Real c1 = ((Real)2) * curvatureTensor(0, 1) * metricTensor(0, 1) - curvatureTensor(0, 0) * metricTensor(1, 1) - curvatureTensor(1, 1) * metricTensor(0, 0);
122 Объявляет — Real c2 = Determinant(metricTensor);
125 Объявляет — Real temp = std::sqrt(std::abs(c1 * c1 - ((Real)4) * c0 * c2));
126 Объявляет — Real mult = ((Real)0.5) / c2;
127 Записывает в curvature0 значение -mult * (c1 + temp)
128 Записывает в curvature1 значение -mult * (c1 - temp)
132 Объявляет — Real a0 = curvatureTensor(0, 1) - curvature0 * metricTensor(0, 1);
133 Объявляет — Real a1 = curvature0 * metricTensor(0, 0) - curvatureTensor(0, 0);
134 Объявляет — Real length = std::sqrt(a0 * a0 + a1 * a1);
135 Если (length > (Real)0)
137   Записывает в direction0 значение a0 * derU + a1 * derV
139 Иначе
141   Записывает в a0 значение curvatureTensor(1, 1) - curvature0 * metricTensor(1, 1)
142   Записывает в a1 значение curvature0 * metricTensor(0, 1) - curvatureTensor(0, 1)
143   Записывает в length значение std::sqrt(a0 * a0 + a1 * a1)
144   Если (length > (Real)0)
146     Записывает в direction0 значение a0*derU + a1*derV
148   Иначе
151     Записывает в direction0 значение derU
154 Вызывает Normalize(direction0)
157 Записывает в direction1 значение Cross(direction0, normal)
```

<a id="sym-641875"></a>

## gte::Delaunay2::~Delaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 69 · prototype

```
gte::Delaunay2::~Delaunay2()
```

[Разбор связанной реализации](symbols-0642.md#sym-641900)

Комментарий исходника

```
The class is a functor to support computing the Delaunay triangulation
of multiple data sets using the same class object.
```

<a id="sym-641876"></a>

## gte::Delaunay2::Delaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 70 · prototype

```
gte::Delaunay2::Delaunay2()
```

[Разбор связанной реализации](symbols-0642.md#sym-641901)

<a id="sym-641877"></a>

## gte::Delaunay2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 78 · prototype

```
bool gte::Delaunay2::operator ()(int numVertices,Vector2<InputType> const * vertices,InputType epsilon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641902)

Комментарий исходника

```
The input is the array of vertices whose Delaunay triangulation is
required.  The epsilon value is used to determine the intrinsic
dimensionality of the vertices (d = 0, 1, or 2).  When epsilon is
positive, the determination is fuzzy--vertices approximately the same
point, approximately on a line, or planar.  The return value is 'true'
if and only if the hull construction is successful.
```

<a id="sym-641878"></a>

## gte::Delaunay2::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 84 · prototype

```
InputType gte::Delaunay2::GetEpsilon() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641903)

Комментарий исходника

```
Dimensional information.  If GetDimension() returns 1, the points lie
on a line P+t*D (fuzzy comparison when epsilon > 0).  You can sort
these if you need a polyline output by projecting onto the line each
vertex X = P+t*D, where t = Dot(D,X-P).
```

<a id="sym-641879"></a>

## gte::Delaunay2::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 85 · prototype

```
int gte::Delaunay2::GetDimension() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641904)

<a id="sym-641880"></a>

## gte::Delaunay2::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 86 · prototype

```
Line2<InputType> const & gte::Delaunay2::GetLine() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641905)

<a id="sym-641881"></a>

## gte::Delaunay2::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 89 · prototype

```
int gte::Delaunay2::GetNumVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641906)

Комментарий исходника

```
Member access.
```

<a id="sym-641882"></a>

## gte::Delaunay2::GetNumUniqueVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 90 · prototype

```
int gte::Delaunay2::GetNumUniqueVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641907)

<a id="sym-641883"></a>

## gte::Delaunay2::GetNumTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 91 · prototype

```
int gte::Delaunay2::GetNumTriangles() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641908)

<a id="sym-641884"></a>

## gte::Delaunay2::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 92 · prototype

```
Vector2<InputType> const * gte::Delaunay2::GetVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641909)

<a id="sym-641885"></a>

## gte::Delaunay2::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 93 · prototype

```
PrimalQuery2<ComputeType> const & gte::Delaunay2::GetQuery() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641910)

<a id="sym-641886"></a>

## gte::Delaunay2::GetGraph

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 94 · prototype

```
ETManifoldMesh const & gte::Delaunay2::GetGraph() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641911)

<a id="sym-641887"></a>

## gte::Delaunay2::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 95 · prototype

```
std::vector<int> const & gte::Delaunay2::GetIndices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641912)

<a id="sym-641888"></a>

## gte::Delaunay2::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 96 · prototype

```
std::vector<int> const & gte::Delaunay2::GetAdjacencies() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641913)

<a id="sym-641889"></a>

## gte::Delaunay2::GetDuplicates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 101 · prototype

```
std::vector<int> const & gte::Delaunay2::GetDuplicates() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641914)

Комментарий исходника

```
If 'vertices' has no duplicates, GetDuplicates()[i] = i for all i.
If vertices[i] is the first occurrence of a vertex and if vertices[j]
is found later, then GetDuplicates()[j] = i.
```

<a id="sym-641890"></a>

## gte::Delaunay2::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 108 · prototype

```
bool gte::Delaunay2::GetHull(std::vector<int> & hull) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641915)

Комментарий исходника

```
Locate those triangle edges that do not share other triangles.  The
returned array has hull.size() = 2*numEdges, each pair representing an
edge.  The edges are not ordered, but the pair of vertices for an edge
is ordered so that they conform to a counterclockwise traversal of the
hull.  The return value is 'true' iff the dimension is 2.
```

<a id="sym-641891"></a>

## gte::Delaunay2::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 114 · prototype

```
bool gte::Delaunay2::GetIndices(int i,std::array<int,3> & indices) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641916)

Комментарий исходника

```
Get the vertex indices for triangle i.  The function returns 'true'
when the dimension is 2 and i is a valid triangle index, in which case
the vertices are valid; otherwise, the function returns 'false' and the
vertices are invalid.
```

<a id="sym-641892"></a>

## gte::Delaunay2::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 120 · prototype

```
bool gte::Delaunay2::GetAdjacencies(int i,std::array<int,3> & adjacencies) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641917)

Комментарий исходника

```
Get the indices for triangles adjacent to triangle i.  The function
returns 'true' when the dimension is 2 and if i is a valid triangle
index, in which case the adjacencies are valid; otherwise, the function
returns 'false' and the adjacencies are invalid.
```

<a id="sym-641893"></a>

## gte::Delaunay2::GetContainingTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 146 · prototype

```
int gte::Delaunay2::GetContainingTriangle(Vector2<InputType> const & p,SearchInfo & info) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641918)

<a id="sym-641894"></a>

## gte::Delaunay2::GetContainingTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 151 · prototype

```
bool gte::Delaunay2::GetContainingTriangle(int i,std::shared_ptr<Triangle> & tri) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641919)

<a id="sym-641895"></a>

## gte::Delaunay2::GetAndRemoveInsertionPolygon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 152 · prototype

```
bool gte::Delaunay2::GetAndRemoveInsertionPolygon(int i,std::set<std::shared_ptr<Triangle>> & candidates,std::set<EdgeKey<true>> & boundary)
```

[Разбор связанной реализации](symbols-0642.md#sym-641920)

<a id="sym-641896"></a>

## gte::Delaunay2::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 154 · prototype

```
bool gte::Delaunay2::Update(int i)
```

[Разбор связанной реализации](symbols-0642.md#sym-641921)

<a id="sym-641897"></a>

## gte::Delaunay2::ProcessedVertex::ProcessedVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 189 · prototype

```
gte::Delaunay2::ProcessedVertex::ProcessedVertex()
```

[Разбор связанной реализации](symbols-0642.md#sym-641922)

<a id="sym-641898"></a>

## gte::Delaunay2::ProcessedVertex::ProcessedVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 190 · prototype

```
gte::Delaunay2::ProcessedVertex::ProcessedVertex(Vector2<InputType> const & inVertex,int inLocation)
```

[Разбор связанной реализации](symbols-0642.md#sym-641923)

<a id="sym-641899"></a>

## gte::Delaunay2::ProcessedVertex::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 191 · prototype

```
bool gte::Delaunay2::ProcessedVertex::operator <(ProcessedVertex const & v) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641924)

<a id="sym-641900"></a>

## gte::Delaunay2::~Delaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 210 · function

```
gte::Delaunay2::~Delaunay2()
```

AST · строки 210–212

```
211 Пустое тело функции.
```

<a id="sym-641901"></a>

## gte::Delaunay2::Delaunay2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 215 · function

```
gte::Delaunay2::Delaunay2()
```

AST · строки 215–229

```
216 Инициализирует — : mEpsilon((InputType)0), mDimension(0), mLine(Vector2<InputType>::Zero(), Vector2<InputType>::Zero()), mNumVertices(0), mNumUniqueVertices(0), mNumTriangles(0), mVertices(nullptr)
228 Записывает в mIndex значение { { { {0, 1} }, { {1, 2} }, { {2, 0} } } }
```

<a id="sym-641902"></a>

## gte::Delaunay2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 232 · function

```
bool gte::Delaunay2::operator ()(int numVertices,Vector2<InputType> const * vertices,InputType epsilon)
```

AST · строки 232–356

```
235 Записывает в mEpsilon значение std::max(epsilon, (InputType)0)
236 Записывает в mDimension значение 0
237 Записывает в mLine.origin значение Vector2<InputType>::Zero()
238 Записывает в mLine.direction значение Vector2<InputType>::Zero()
239 Записывает в mNumVertices значение numVertices
240 Записывает в mNumUniqueVertices значение 0
241 Записывает в mNumTriangles значение 0
242 Записывает в mVertices значение vertices
243 Вызывает mGraph.Clear()
244 Вызывает mIndices.clear()
245 Вызывает mAdjacencies.clear()
246 Вызывает mDuplicates.resize(std::max(numVertices, 3))
248 Объявляет — int i, j;
249 Если (mNumVertices < 3)
252   Возвращает false
255 Объявляет — IntrinsicsVector2<InputType> info(mNumVertices, vertices, mEpsilon);
256 Если (info.dimension == 0)
259   Возвращает false
262 Если (info.dimension == 1)
265   Записывает в mDimension значение 1
266   Записывает в mLine значение Line2<InputType>(info.origin, info.direction[0])
267   Возвращает false
270 Записывает в mDimension значение 2
273 Вызывает mComputeVertices.resize(mNumVertices)
274 Вызывает mQuery.Set(mNumVertices, &mComputeVertices[0])
275 Цикл — for (i = 0; i < mNumVertices; ++i)
277   Цикл — for (j = 0; j < 2; ++j)
279     Записывает в mComputeVertices[i][j] значение vertices[i][j]
286 Если (!info.extremeCCW)
288   Вызывает std::swap(info.extreme[1], info.extreme[2])
290 Если (!mGraph.Insert(info.extreme[0], info.extreme[1], info.extreme[2]))
292   Возвращает false
298 Объявляет — std::set<ProcessedVertex> processed;
299 Цикл — for (i = 0; i < 3; ++i)
301   Записывает в j значение info.extreme[i]
302   Вызывает processed.insert(ProcessedVertex(vertices[j], j))
303   Записывает в mDuplicates[j] значение j
305 Цикл — for (i = 0; i < mNumVertices; ++i)
307   Объявляет — ProcessedVertex v(vertices[i], i);
308   Объявляет — auto iter = processed.find(v);
309   Если (iter == processed.end())
311     Если (!Update(i))
315       Возвращает false
317     Вызывает processed.insert(v)
318     Записывает в mDuplicates[i] значение i
320   Иначе
322     Записывает в mDuplicates[i] значение iter->location
325 Записывает в mNumUniqueVertices значение static_cast<int>(processed.size())
328 Объявляет — std::map<std::shared_ptr<Triangle>, int> permute;
329 Записывает в i значение -1
330 Записывает в permute[nullptr] значение i++
331 Перебор — for (auto const& element : mGraph.GetTriangles())
333   Записывает в permute[element.second] значение i++
337 Записывает в mNumTriangles значение static_cast<int>(mGraph.GetTriangles().size())
338 Объявляет — int numindices = 3 * mNumTriangles;
339 Если (numindices > 0)
341   Вызывает mIndices.resize(numindices)
342   Вызывает mAdjacencies.resize(numindices)
343   Записывает в i значение 0
344   Перебор — for (auto const& element : mGraph.GetTriangles())
346     Объявляет — std::shared_ptr<Triangle> tri = element.second;
347     Цикл — for (j = 0; j < 3; ++j, ++i)
349       Записывает в mIndices[i] значение tri->V[j]
350       Записывает в mAdjacencies[i] значение permute[tri->T[j].lock()]
355 Возвращает true
```

<a id="sym-641903"></a>

## gte::Delaunay2::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 359 · function

```
InputType gte::Delaunay2::GetEpsilon() const
```

AST · строки 359–362

```
361 Возвращает mEpsilon
```

<a id="sym-641904"></a>

## gte::Delaunay2::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 365 · function

```
int gte::Delaunay2::GetDimension() const
```

AST · строки 365–368

```
367 Возвращает mDimension
```

<a id="sym-641905"></a>

## gte::Delaunay2::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 371 · function

```
Line2<InputType> const & gte::Delaunay2::GetLine() const
```

Границы Ctags · строки 371–374

```
373 Возвращает mLine
```

<a id="sym-641906"></a>

## gte::Delaunay2::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 377 · function

```
int gte::Delaunay2::GetNumVertices() const
```

AST · строки 377–380

```
379 Возвращает mNumVertices
```

<a id="sym-641907"></a>

## gte::Delaunay2::GetNumUniqueVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 383 · function

```
int gte::Delaunay2::GetNumUniqueVertices() const
```

AST · строки 383–386

```
385 Возвращает mNumUniqueVertices
```

<a id="sym-641908"></a>

## gte::Delaunay2::GetNumTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 389 · function

```
int gte::Delaunay2::GetNumTriangles() const
```

AST · строки 389–392

```
391 Возвращает mNumTriangles
```

<a id="sym-641909"></a>

## gte::Delaunay2::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 395 · function

```
Vector2<InputType> const * gte::Delaunay2::GetVertices() const
```

AST · строки 395–398

```
397 Возвращает mVertices
```

<a id="sym-641910"></a>

## gte::Delaunay2::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 401 · function

```
PrimalQuery2<ComputeType> const & gte::Delaunay2::GetQuery() const
```

Границы Ctags · строки 401–404

```
403 Возвращает mQuery
```

<a id="sym-641911"></a>

## gte::Delaunay2::GetGraph

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 407 · function

```
ETManifoldMesh const & gte::Delaunay2::GetGraph() const
```

Границы Ctags · строки 407–410

```
409 Возвращает mGraph
```

<a id="sym-641912"></a>

## gte::Delaunay2::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 413 · function

```
std::vector<int> const & gte::Delaunay2::GetIndices() const
```

Границы Ctags · строки 413–416

```
415 Возвращает mIndices
```

<a id="sym-641913"></a>

## gte::Delaunay2::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 419 · function

```
std::vector<int> const & gte::Delaunay2::GetAdjacencies() const
```

Границы Ctags · строки 419–422

```
421 Возвращает mAdjacencies
```

<a id="sym-641914"></a>

## gte::Delaunay2::GetDuplicates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 425 · function

```
std::vector<int> const & gte::Delaunay2::GetDuplicates() const
```

Границы Ctags · строки 425–428

```
427 Возвращает mDuplicates
```

<a id="sym-641915"></a>

## gte::Delaunay2::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 431 · function

```
bool gte::Delaunay2::GetHull(std::vector<int> & hull) const
```

AST · строки 431–472

```
433 Если (mDimension == 2)
436   Объявляет — int numEdges = 0;
437   Перебор — for (auto adj : mAdjacencies)
439     Если (adj == -1)
441       Операция — ++numEdges
445   Если (numEdges > 0)
448     Вызывает hull.resize(2 * numEdges)
449     Объявляет — int current = 0, i = 0;
450     Перебор — for (auto adj : mAdjacencies)
452       Если (adj == -1)
454         Объявляет — int tri = i / 3, j = i % 3;
455         Записывает в hull[current++] значение mIndices[3 * tri + j]
456         Записывает в hull[current++] значение mIndices[3 * tri + ((j + 1) % 3)]
458       Операция — ++i
460     Возвращает true
462   Иначе
464     Вызывает LogError("Unexpected.  There must be at least one triangle.")
467 Иначе
469   Вызывает LogError("The dimension must be 2.")
471 Возвращает false
```

<a id="sym-641916"></a>

## gte::Delaunay2::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 475 · function

```
bool gte::Delaunay2::GetIndices(int i,std::array<int,3> & indices) const
```

AST · строки 475–493

```
477 Если (mDimension == 2)
479   Объявляет — int numTriangles = static_cast<int>(mIndices.size() / 3);
480   Если (0 <= i && i < numTriangles)
482     Записывает в indices[0] значение mIndices[3 * i]
483     Записывает в indices[1] значение mIndices[3 * i + 1]
484     Записывает в indices[2] значение mIndices[3 * i + 2]
485     Возвращает true
488 Иначе
490   Вызывает LogError("The dimension must be 2.")
492 Возвращает false
```

<a id="sym-641917"></a>

## gte::Delaunay2::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 496 · function

```
bool gte::Delaunay2::GetAdjacencies(int i,std::array<int,3> & adjacencies) const
```

AST · строки 496–514

```
498 Если (mDimension == 2)
500   Объявляет — int numTriangles = static_cast<int>(mIndices.size() / 3);
501   Если (0 <= i && i < numTriangles)
503     Записывает в adjacencies[0] значение mAdjacencies[3 * i]
504     Записывает в adjacencies[1] значение mAdjacencies[3 * i + 1]
505     Записывает в adjacencies[2] значение mAdjacencies[3 * i + 2]
506     Возвращает true
509 Иначе
511   Вызывает LogError("The dimension must be 2.")
513 Возвращает false
```

<a id="sym-641918"></a>

## gte::Delaunay2::GetContainingTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 517 · function

```
int gte::Delaunay2::GetContainingTriangle(Vector2<InputType> const & p,SearchInfo & info) const
```

AST · строки 517–597

```
520 Если (mDimension == 2)
522   Объявляет — Vector2<ComputeType> test{ p[0], p[1] };
524   Объявляет — int numTriangles = static_cast<int>(mIndices.size() / 3);
525   Вызывает info.path.resize(numTriangles)
526   Записывает в info.numPath значение 0
527   Объявляет — int triangle;
528   Если (0 <= info.initialTriangle && info.initialTriangle < numTriangles)
530     Записывает в triangle значение info.initialTriangle
532   Иначе
534     Записывает в info.initialTriangle значение 0
535     Записывает в triangle значение 0
539   Цикл — for (int i = 0; i < numTriangles; ++i)
541     Объявляет — int ibase = 3 * triangle;
542     Объявляет — int const* v = &mIndices[ibase];
544     Записывает в info.path[info.numPath++] значение triangle
545     Записывает в info.finalTriangle значение triangle
546     Записывает в info.finalV[0] значение v[0]
547     Записывает в info.finalV[1] значение v[1]
548     Записывает в info.finalV[2] значение v[2]
550     Если (mQuery.ToLine(test, v[0], v[1]) > 0)
552       Записывает в triangle значение mAdjacencies[ibase]
553       Если (triangle == -1)
555         Записывает в info.finalV[0] значение v[0]
556         Записывает в info.finalV[1] значение v[1]
557         Записывает в info.finalV[2] значение v[2]
558         Возвращает -1
560       Переходит к следующей итерации — continue;
563     Если (mQuery.ToLine(test, v[1], v[2]) > 0)
565       Записывает в triangle значение mAdjacencies[ibase + 1]
566       Если (triangle == -1)
568         Записывает в info.finalV[0] значение v[1]
569         Записывает в info.finalV[1] значение v[2]
570         Записывает в info.finalV[2] значение v[0]
571         Возвращает -1
573       Переходит к следующей итерации — continue;
576     Если (mQuery.ToLine(test, v[2], v[0]) > 0)
578       Записывает в triangle значение mAdjacencies[ibase + 2]
579       Если (triangle == -1)
581         Записывает в info.finalV[0] значение v[2]
582         Записывает в info.finalV[1] значение v[0]
583         Записывает в info.finalV[2] значение v[1]
584         Возвращает -1
586       Переходит к следующей итерации — continue;
589     Возвращает triangle
592 Иначе
594   Вызывает LogError("The dimension must be 2.")
596 Возвращает -1
```

<a id="sym-641919"></a>

## gte::Delaunay2::GetContainingTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 600 · function

```
bool gte::Delaunay2::GetContainingTriangle(int i,std::shared_ptr<Triangle> & tri) const
```

AST · строки 600–642

```
602 Объявляет — int numTriangles = static_cast<int>(mGraph.GetTriangles().size());
603 Цикл — for (int t = 0; t < numTriangles; ++t)
605   Объявляет — int j;
606   Цикл — for (j = 0; j < 3; ++j)
608     Объявляет — int v0 = tri->V[mIndex[j][0]];
609     Объявляет — int v1 = tri->V[mIndex[j][1]];
610     Если (mQuery.ToLine(i, v0, v1) > 0)
613       Объявляет — auto adjTri = tri->T[j].lock();
614       Если (adjTri)
617         Записывает в tri значение adjTri
618         Выходит из ближайшего цикла или switch — break;
620       Иначе
626         Возвращает false
632   Если (j == 3)
636     Возвращает true
640 Вызывает LogError("Unexpected termination of GetContainingTriangle.")
641 Возвращает false
```

<a id="sym-641920"></a>

## gte::Delaunay2::GetAndRemoveInsertionPolygon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 645 · function

```
bool gte::Delaunay2::GetAndRemoveInsertionPolygon(int i,std::set<std::shared_ptr<Triangle>> & candidates,std::set<EdgeKey<true>> & boundary)
```

AST · строки 645–694

```
649 Объявляет — ETManifoldMesh polygon;
650 Цикл с условием — while (candidates.size() > 0)
652   Объявляет — std::shared_ptr<Triangle> tri = *candidates.begin();
653   Вызывает candidates.erase(candidates.begin())
655   Цикл — for (int j = 0; j < 3; ++j)
657     Объявляет — auto adj = tri->T[j].lock();
658     Если (adj && candidates.find(adj) == candidates.end())
660       Объявляет — int a0 = adj->V[0];
661       Объявляет — int a1 = adj->V[1];
662       Объявляет — int a2 = adj->V[2];
663       Если (mQuery.ToCircumcircle(i, a0, a1, a2) <= 0)
666         Вызывает candidates.insert(adj)
671   Если (!polygon.Insert(tri->V[0], tri->V[1], tri->V[2]))
673     Возвращает false
675   Если (!mGraph.Remove(tri->V[0], tri->V[1], tri->V[2]))
677     Возвращает false
682 Перебор — for (auto const& element : polygon.GetTriangles())
684   Объявляет — std::shared_ptr<Triangle> tri = element.second;
685   Цикл — for (int j = 0; j < 3; ++j)
687     Если (!tri->T[j].lock())
689       Вызывает boundary.insert(EdgeKey<true>(tri->V[mIndex[j][0]], tri->V[mIndex[j][1]]))
693 Возвращает true
```

<a id="sym-641921"></a>

## gte::Delaunay2::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 697 · function

```
bool gte::Delaunay2::Update(int i)
```

AST · строки 697–838

```
703 Объявляет — auto const& tmap = mGraph.GetTriangles();
704 Объявляет — std::shared_ptr<Triangle> tri = tmap.begin()->second;
705 Если (GetContainingTriangle(i, tri))
713   Объявляет — std::set<std::shared_ptr<Triangle>> candidates;
714   Вызывает candidates.insert(tri)
719   Объявляет — std::set<EdgeKey<true>> boundary;
720   Если (!GetAndRemoveInsertionPolygon(i, candidates, boundary))
722     Возвращает false
727   Перебор — for (auto const& key : boundary)
729     Объявляет — int v0 = key.V[0];
730     Объявляет — int v1 = key.V[1];
731     Если (mQuery.ToLine(i, v0, v1) < 0)
733       Если (!mGraph.Insert(i, v0, v1))
735         Возвращает false
742 Иначе
750   Объявляет — std::set<EdgeKey<true>> hull;
751   Перебор — for (auto const& element : tmap)
753     Объявляет — std::shared_ptr<Triangle> t = element.second;
754     Цикл — for (int j = 0; j < 3; ++j)
756       Если (!t->T[j].lock())
758         Вызывает hull.insert(EdgeKey<true>(t->V[mIndex[j][0]], t->V[mIndex[j][1]]))
766   Объявляет — auto const& emap = mGraph.GetEdges();
767   Объявляет — std::set<std::shared_ptr<Triangle>> candidates;
768   Объявляет — std::set<EdgeKey<true>> visible;
769   Перебор — for (auto const& key : hull)
771     Объявляет — int v0 = key.V[0];
772     Объявляет — int v1 = key.V[1];
773     Если (mQuery.ToLine(i, v0, v1) > 0)
775       Объявляет — auto iter = emap.find(EdgeKey<false>(v0, v1));
776       Если (iter != emap.end() && iter->second->T[1].lock() == nullptr)
778         Объявляет — auto adj = iter->second->T[0].lock();
779         Если (adj && candidates.find(adj) == candidates.end())
781           Объявляет — int a0 = adj->V[0];
782           Объявляет — int a1 = adj->V[1];
783           Объявляет — int a2 = adj->V[2];
784           Если (mQuery.ToCircumcircle(i, a0, a1, a2) <= 0)
787             Вызывает candidates.insert(adj)
789           Иначе
793             Вызывает visible.insert(key)
797       Иначе
799         Вызывает LogError("Unexpected condition (ComputeType not exact?)")
800         Возвращает false
807   Объявляет — std::set<EdgeKey<true>> boundary;
808   Если (!GetAndRemoveInsertionPolygon(i, candidates, boundary))
810     Возвращает false
815   Перебор — for (auto const& key : boundary)
817     Объявляет — int v0 = key.V[0];
818     Объявляет — int v1 = key.V[1];
819     Если (mQuery.ToLine(i, v0, v1) < 0)
822       Если (!mGraph.Insert(i, v0, v1))
824         Возвращает false
828   Перебор — for (auto const& key : visible)
830     Если (!mGraph.Insert(i, key.V[1], key.V[0]))
832       Возвращает false
837 Возвращает true
```

<a id="sym-641922"></a>

## gte::Delaunay2::ProcessedVertex::ProcessedVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 841 · function

```
gte::Delaunay2::ProcessedVertex::ProcessedVertex()
```

Границы Ctags · строки 841–843

```
842 Пустое тело функции.
```

<a id="sym-641923"></a>

## gte::Delaunay2::ProcessedVertex::ProcessedVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 846 · function

```
gte::Delaunay2::ProcessedVertex::ProcessedVertex(Vector2<InputType> const & inVertex,int inLocation)
```

Границы Ctags · строки 846–852

```
851 Пустое тело функции.
```

<a id="sym-641924"></a>

## gte::Delaunay2::ProcessedVertex::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2.h, строка 855 · function

```
bool gte::Delaunay2::ProcessedVertex::operator <(ProcessedVertex const & v) const
```

Результат определяет оператор < для левого операнда vertex и правого операнда v.vertex.

Границы Ctags · строки 855–859

```
858 Возвращает vertex < v.vertex
```

<a id="sym-641925"></a>

## gte::Delaunay2Mesh::Delaunay2Mesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 20 · prototype

```
gte::Delaunay2Mesh::Delaunay2Mesh(Delaunay2<InputType,ComputeType> const & delaunay)
```

[Разбор связанной реализации](symbols-0642.md#sym-641936)

Комментарий исходника

```
Construction.
```

<a id="sym-641926"></a>

## gte::Delaunay2Mesh::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 23 · prototype

```
int gte::Delaunay2Mesh::GetNumVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641937)

Комментарий исходника

```
Mesh information.
```

<a id="sym-641927"></a>

## gte::Delaunay2Mesh::GetNumTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 24 · prototype

```
int gte::Delaunay2Mesh::GetNumTriangles() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641938)

<a id="sym-641928"></a>

## gte::Delaunay2Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 25 · prototype

```
Vector2<InputType> const * gte::Delaunay2Mesh::GetVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641939)

<a id="sym-641929"></a>

## gte::Delaunay2Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 26 · prototype

```
int const * gte::Delaunay2Mesh::GetIndices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641940)

<a id="sym-641930"></a>

## gte::Delaunay2Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 27 · prototype

```
int const * gte::Delaunay2Mesh::GetAdjacencies() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641941)

<a id="sym-641931"></a>

## gte::Delaunay2Mesh::GetContainingTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 30 · prototype

```
int gte::Delaunay2Mesh::GetContainingTriangle(Vector2<InputType> const & P) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641942)

Комментарий исходника

```
Containment queries.
```

<a id="sym-641932"></a>

## gte::Delaunay2Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 31 · prototype

```
bool gte::Delaunay2Mesh::GetVertices(int t,std::array<Vector2<InputType>,3> & vertices) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641943)

<a id="sym-641933"></a>

## gte::Delaunay2Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 33 · prototype

```
bool gte::Delaunay2Mesh::GetIndices(int t,std::array<int,3> & indices) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641944)

<a id="sym-641934"></a>

## gte::Delaunay2Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 34 · prototype

```
bool gte::Delaunay2Mesh::GetAdjacencies(int t,std::array<int,3> & adjacencies) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641945)

<a id="sym-641935"></a>

## gte::Delaunay2Mesh::GetBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 35 · prototype

```
bool gte::Delaunay2Mesh::GetBarycentrics(int t,Vector2<InputType> const & P,std::array<InputType,3> & bary) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641946)

<a id="sym-641936"></a>

## gte::Delaunay2Mesh::Delaunay2Mesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 44 · function

```
gte::Delaunay2Mesh::Delaunay2Mesh(Delaunay2<InputType,ComputeType> const & delaunay)
```

AST · строки 44–49

```
46 Инициализирует — : mDelaunay(&delaunay)
48 Пустое тело функции.
```

<a id="sym-641937"></a>

## gte::Delaunay2Mesh::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 53 · function

```
int gte::Delaunay2Mesh::GetNumVertices() const
```

Возвращает результат mDelaunay->GetNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает mDelaunay->GetNumVertices()
```

<a id="sym-641938"></a>

## gte::Delaunay2Mesh::GetNumTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 60 · function

```
int gte::Delaunay2Mesh::GetNumTriangles() const
```

Возвращает результат mDelaunay->GetNumTriangles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает mDelaunay->GetNumTriangles()
```

<a id="sym-641939"></a>

## gte::Delaunay2Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 68 · function

```
Vector2<InputType> const * gte::Delaunay2Mesh::GetVertices() const
```

Возвращает результат mDelaunay->GetVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает mDelaunay->GetVertices()
```

<a id="sym-641940"></a>

## gte::Delaunay2Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 75 · function

```
int const * gte::Delaunay2Mesh::GetIndices() const
```

AST · строки 75–78

```
77 Возвращает &mDelaunay->GetIndices()[0]
```

<a id="sym-641941"></a>

## gte::Delaunay2Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 82 · function

```
int const * gte::Delaunay2Mesh::GetAdjacencies() const
```

AST · строки 82–85

```
84 Возвращает &mDelaunay->GetAdjacencies()[0]
```

<a id="sym-641942"></a>

## gte::Delaunay2Mesh::GetContainingTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 89 · function

```
int gte::Delaunay2Mesh::GetContainingTriangle(Vector2<InputType> const & P) const
```

AST · строки 89–93

```
91 Объявляет — typename Delaunay2<InputType, ComputeType>::SearchInfo info;
92 Возвращает mDelaunay->GetContainingTriangle(P, info)
```

<a id="sym-641943"></a>

## gte::Delaunay2Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 97 · function

```
bool gte::Delaunay2Mesh::GetVertices(int t,std::array<Vector2<InputType>,3> & vertices) const
```

AST · строки 97–118

```
99 Если (mDelaunay->GetDimension() == 2)
101   Объявляет — std::array<int, 3> indices;
102   Если (mDelaunay->GetIndices(t, indices))
104     Объявляет — PrimalQuery2<ComputeType> const& query = mDelaunay->GetQuery();
105     Объявляет — Vector2<ComputeType> const* ctVertices = query.GetVertices();
106     Цикл — for (int i = 0; i < 3; ++i)
108       Объявляет — Vector2<ComputeType> const& V = ctVertices[indices[i]];
109       Цикл — for (int j = 0; j < 2; ++j)
111         Записывает в vertices[i][j] значение (InputType)V[j]
114     Возвращает true
117 Возвращает false
```

<a id="sym-641944"></a>

## gte::Delaunay2Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 122 · function

```
bool gte::Delaunay2Mesh::GetIndices(int t,std::array<int,3> & indices) const
```

Возвращает результат mDelaunay->GetIndices с аргументами t, indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает mDelaunay->GetIndices(t, indices)
```

<a id="sym-641945"></a>

## gte::Delaunay2Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 129 · function

```
bool gte::Delaunay2Mesh::GetAdjacencies(int t,std::array<int,3> & indices) const
```

Возвращает результат mDelaunay->GetAdjacencies с аргументами t, indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает mDelaunay->GetAdjacencies(t, indices)
```

<a id="sym-641946"></a>

## gte::Delaunay2Mesh::GetBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay2Mesh.h, строка 136 · function

```
bool gte::Delaunay2Mesh::GetBarycentrics(int t,Vector2<InputType> const & P,std::array<InputType,3> & bary) const
```

AST · строки 136–166

```
139 Объявляет — std::array<int, 3> indices;
140 Если (mDelaunay->GetIndices(t, indices))
142   Объявляет — PrimalQuery2<ComputeType> const& query = mDelaunay->GetQuery();
143   Объявляет — Vector2<ComputeType> const* vertices = query.GetVertices();
144   Объявляет — Vector2<RationalType> rtP{ P[0], P[1] };
145   Объявляет — std::array<Vector2<RationalType>, 3> rtV;
146   Цикл — for (int i = 0; i < 3; ++i)
148     Объявляет — Vector2<ComputeType> const& V = vertices[indices[i]];
149     Цикл — for (int j = 0; j < 2; ++j)
151       Записывает в rtV[i][j] значение (RationalType)V[j]
153   Операция — ;
155   Объявляет — RationalType rtBary[3];
156   Если (ComputeBarycentrics(rtP, rtV[0], rtV[1], rtV[2], rtBary))
158     Цикл — for (int i = 0; i < 3; ++i)
160       Записывает в bary[i] значение (InputType)rtBary[i]
162     Возвращает true
165 Возвращает false
```

<a id="sym-641947"></a>

## gte::Delaunay3::Delaunay3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 79 · prototype

```
gte::Delaunay3::Delaunay3()
```

[Разбор связанной реализации](symbols-0642.md#sym-641968)

Комментарий исходника

```
The class is a functor to support computing the Delaunay
tetrahedralization of multiple data sets using the same class object.
```

<a id="sym-641948"></a>

## gte::Delaunay3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 86 · prototype

```
bool gte::Delaunay3::operator ()(int numVertices,Vector3<InputType> const * vertices,InputType epsilon)
```

[Разбор связанной реализации](symbols-0642.md#sym-641969)

Комментарий исходника

```
The input is the array of vertices whose Delaunay tetrahedralization
is required.  The epsilon value is used to determine the intrinsic
dimensionality of the vertices (d = 0, 1, 2, or 3).  When epsilon is
positive, the determination is fuzzy--vertices approximately the same
point, approximately on a line, approximately planar, or volumetric.
```

<a id="sym-641949"></a>

## gte::Delaunay3::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 96 · prototype

```
InputType gte::Delaunay3::GetEpsilon() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641970)

Комментарий исходника

```
Dimensional information.  If GetDimension() returns 1, the points lie
on a line P+t*D (fuzzy comparison when epsilon > 0).  You can sort
these if you need a polyline output by projecting onto the line each
vertex X = P+t*D, where t = Dot(D,X-P).  If GetDimension() returns 2,
the points line on a plane P+s*U+t*V (fuzzy comparison when
epsilon > 0).  You can project each vertex X = P+s*U+t*V, where
s = Dot(U,X-P) and t = Dot(V,X-P), then apply Delaunay2 to the (s,t)
tuples.
```

<a id="sym-641950"></a>

## gte::Delaunay3::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 97 · prototype

```
int gte::Delaunay3::GetDimension() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641971)

<a id="sym-641951"></a>

## gte::Delaunay3::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 98 · prototype

```
Line3<InputType> const & gte::Delaunay3::GetLine() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641972)

<a id="sym-641952"></a>

## gte::Delaunay3::GetPlane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 99 · prototype

```
Plane3<InputType> const & gte::Delaunay3::GetPlane() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641973)

<a id="sym-641953"></a>

## gte::Delaunay3::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 102 · prototype

```
int gte::Delaunay3::GetNumVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641974)

Комментарий исходника

```
Member access.
```

<a id="sym-641954"></a>

## gte::Delaunay3::GetNumUniqueVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 103 · prototype

```
int gte::Delaunay3::GetNumUniqueVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641975)

<a id="sym-641955"></a>

## gte::Delaunay3::GetNumTetrahedra

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 104 · prototype

```
int gte::Delaunay3::GetNumTetrahedra() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641976)

<a id="sym-641956"></a>

## gte::Delaunay3::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 105 · prototype

```
Vector3<InputType> const * gte::Delaunay3::GetVertices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641977)

<a id="sym-641957"></a>

## gte::Delaunay3::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 106 · prototype

```
PrimalQuery3<ComputeType> const & gte::Delaunay3::GetQuery() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641978)

<a id="sym-641958"></a>

## gte::Delaunay3::GetGraph

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 107 · prototype

```
TSManifoldMesh const & gte::Delaunay3::GetGraph() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641979)

<a id="sym-641959"></a>

## gte::Delaunay3::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 108 · prototype

```
std::vector<int> const & gte::Delaunay3::GetIndices() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641980)

<a id="sym-641960"></a>

## gte::Delaunay3::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 109 · prototype

```
std::vector<int> const & gte::Delaunay3::GetAdjacencies() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641981)

<a id="sym-641961"></a>

## gte::Delaunay3::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 116 · prototype

```
bool gte::Delaunay3::GetHull(std::vector<int> & hull) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641982)

Комментарий исходника

```
Locate those tetrahedra faces that do not share other tetrahedra.  The
returned array has hull.size() = 3*numFaces indices, each triple
representing a triangle.  The triangles are counterclockwise ordered
when viewed from outside the hull.  The return value is 'true' iff the
dimension is 3.
```

<a id="sym-641962"></a>

## gte::Delaunay3::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 122 · prototype

```
bool gte::Delaunay3::GetIndices(int i,std::array<int,4> & indices) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641983)

Комментарий исходника

```
Get the vertex indices for tetrahedron i.  The function returns 'true'
when the dimension is 3 and i is a valid tetrahedron index, in which
case the vertices are valid; otherwise, the function returns 'false'
and the vertices are invalid.
```

<a id="sym-641963"></a>

## gte::Delaunay3::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 128 · prototype

```
bool gte::Delaunay3::GetAdjacencies(int i,std::array<int,4> & adjacencies) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641984)

Комментарий исходника

```
Get the indices for tetrahedra adjacent to tetrahedron i.  The function
returns 'true' when the dimension is 3 and i is a valid tetrahedron
index, in which case the adjacencies are valid; otherwise, the function
returns 'false' and the adjacencies are invalid.
```

<a id="sym-641964"></a>

## gte::Delaunay3::GetContainingTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 155 · prototype

```
int gte::Delaunay3::GetContainingTetrahedron(Vector3<InputType> const & p,SearchInfo & info) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641985)

<a id="sym-641965"></a>

## gte::Delaunay3::GetContainingTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 160 · prototype

```
bool gte::Delaunay3::GetContainingTetrahedron(int i,std::shared_ptr<Tetrahedron> & tetra) const
```

[Разбор связанной реализации](symbols-0642.md#sym-641986)

<a id="sym-641966"></a>

## gte::Delaunay3::GetAndRemoveInsertionPolyhedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 161 · prototype

```
bool gte::Delaunay3::GetAndRemoveInsertionPolyhedron(int i,std::set<std::shared_ptr<Tetrahedron>> & candidates,std::set<TriangleKey<true>> & boundary)
```

[Разбор связанной реализации](symbols-0642.md#sym-641987)

<a id="sym-641967"></a>

## gte::Delaunay3::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 163 · prototype

```
bool gte::Delaunay3::Update(int i)
```

[Разбор связанной реализации](symbols-0642.md#sym-641988)

<a id="sym-641968"></a>

## gte::Delaunay3::Delaunay3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 197 · function

```
gte::Delaunay3::Delaunay3()
```

AST · строки 197–208

```
198 Инициализирует — : mEpsilon((InputType)0), mDimension(0), mLine(Vector3<InputType>::Zero(), Vector3<InputType>::Zero()), mPlane(Vector3<InputType>::Zero(), (InputType)0), mNumVertices(0), mNumUniqueVertices(0), mNumTetrahedra(0), mVertices(nullptr)
207 Пустое тело функции.
```

<a id="sym-641969"></a>

## gte::Delaunay3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 211 · function

```
bool gte::Delaunay3::operator ()(int numVertices,Vector3<InputType> const * vertices,InputType epsilon)
```

AST · строки 211–336

```
214 Записывает в mEpsilon значение std::max(epsilon, (InputType)0)
215 Записывает в mDimension значение 0
216 Записывает в mLine.origin значение Vector3<InputType>::Zero()
217 Записывает в mLine.direction значение Vector3<InputType>::Zero()
218 Записывает в mPlane.normal значение Vector3<InputType>::Zero()
219 Записывает в mPlane.constant значение (InputType)0
220 Записывает в mNumVertices значение numVertices
221 Записывает в mNumUniqueVertices значение 0
222 Записывает в mNumTetrahedra значение 0
223 Записывает в mVertices значение vertices
224 Записывает в mGraph значение TSManifoldMesh()
225 Вызывает mIndices.clear()
226 Вызывает mAdjacencies.clear()
228 Объявляет — int i, j;
229 Если (mNumVertices < 4)
232   Возвращает false
235 Объявляет — IntrinsicsVector3<InputType> info(mNumVertices, vertices, mEpsilon);
236 Если (info.dimension == 0)
239   Возвращает false
242 Если (info.dimension == 1)
245   Записывает в mDimension значение 1
246   Записывает в mLine значение Line3<InputType>(info.origin, info.direction[0])
247   Возвращает false
250 Если (info.dimension == 2)
253   Записывает в mDimension значение 2
254   Записывает в mPlane значение Plane3<InputType>(UnitCross(info.direction[0], info.direction[1]), info.origin)
256   Возвращает false
259 Записывает в mDimension значение 3
262 Вызывает mComputeVertices.resize(mNumVertices)
263 Вызывает mQuery.Set(mNumVertices, &mComputeVertices[0])
264 Цикл — for (i = 0; i < mNumVertices; ++i)
266   Цикл — for (j = 0; j < 3; ++j)
268     Записывает в mComputeVertices[i][j] значение vertices[i][j]
275 Если (!info.extremeCCW)
277   Вызывает std::swap(info.extreme[2], info.extreme[3])
279 Если (!mGraph.Insert(info.extreme[0], info.extreme[1], info.extreme[2], info.extreme[3]))
281   Возвращает false
287 Объявляет — std::set<Vector3<InputType>> processed;
288 Цикл — for (i = 0; i < 4; ++i)
290   Вызывает processed.insert(vertices[info.extreme[i]])
292 Цикл — for (i = 0; i < mNumVertices; ++i)
294   Если (processed.find(vertices[i]) == processed.end())
296     Если (!Update(i))
300       Возвращает false
302     Вызывает processed.insert(vertices[i])
305 Записывает в mNumUniqueVertices значение static_cast<int>(processed.size())
308 Объявляет — std::map<std::shared_ptr<Tetrahedron>, int> permute;
309 Записывает в i значение -1
310 Записывает в permute[nullptr] значение i++
311 Перебор — for (auto const& element : mGraph.GetTetrahedra())
313   Записывает в permute[element.second] значение i++
317 Записывает в mNumTetrahedra значение static_cast<int>(mGraph.GetTetrahedra().size())
318 Объявляет — int numIndices = 4 * mNumTetrahedra;
319 Если (mNumTetrahedra > 0)
321   Вызывает mIndices.resize(numIndices)
322   Вызывает mAdjacencies.resize(numIndices)
323   Записывает в i значение 0
324   Перебор — for (auto const& element : mGraph.GetTetrahedra())
326     Объявляет — std::shared_ptr<Tetrahedron> tetra = element.second;
327     Цикл — for (j = 0; j < 4; ++j, ++i)
329       Записывает в mIndices[i] значение tetra->V[j]
330       Записывает в mAdjacencies[i] значение permute[tetra->S[j].lock()]
335 Возвращает true
```

<a id="sym-641970"></a>

## gte::Delaunay3::GetEpsilon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 339 · function

```
InputType gte::Delaunay3::GetEpsilon() const
```

AST · строки 339–342

```
341 Возвращает mEpsilon
```

<a id="sym-641971"></a>

## gte::Delaunay3::GetDimension

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 345 · function

```
int gte::Delaunay3::GetDimension() const
```

AST · строки 345–348

```
347 Возвращает mDimension
```

<a id="sym-641972"></a>

## gte::Delaunay3::GetLine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 351 · function

```
Line3<InputType> const & gte::Delaunay3::GetLine() const
```

Границы Ctags · строки 351–354

```
353 Возвращает mLine
```

<a id="sym-641973"></a>

## gte::Delaunay3::GetPlane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 357 · function

```
Plane3<InputType> const & gte::Delaunay3::GetPlane() const
```

Границы Ctags · строки 357–360

```
359 Возвращает mPlane
```

<a id="sym-641974"></a>

## gte::Delaunay3::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 363 · function

```
int gte::Delaunay3::GetNumVertices() const
```

AST · строки 363–366

```
365 Возвращает mNumVertices
```

<a id="sym-641975"></a>

## gte::Delaunay3::GetNumUniqueVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 369 · function

```
int gte::Delaunay3::GetNumUniqueVertices() const
```

AST · строки 369–372

```
371 Возвращает mNumUniqueVertices
```

<a id="sym-641976"></a>

## gte::Delaunay3::GetNumTetrahedra

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 375 · function

```
int gte::Delaunay3::GetNumTetrahedra() const
```

AST · строки 375–378

```
377 Возвращает mNumTetrahedra
```

<a id="sym-641977"></a>

## gte::Delaunay3::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 381 · function

```
Vector3<InputType> const * gte::Delaunay3::GetVertices() const
```

AST · строки 381–384

```
383 Возвращает mVertices
```

<a id="sym-641978"></a>

## gte::Delaunay3::GetQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 387 · function

```
PrimalQuery3<ComputeType> const & gte::Delaunay3::GetQuery() const
```

Границы Ctags · строки 387–390

```
389 Возвращает mQuery
```

<a id="sym-641979"></a>

## gte::Delaunay3::GetGraph

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 393 · function

```
TSManifoldMesh const & gte::Delaunay3::GetGraph() const
```

Границы Ctags · строки 393–396

```
395 Возвращает mGraph
```

<a id="sym-641980"></a>

## gte::Delaunay3::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 399 · function

```
std::vector<int> const & gte::Delaunay3::GetIndices() const
```

Границы Ctags · строки 399–402

```
401 Возвращает mIndices
```

<a id="sym-641981"></a>

## gte::Delaunay3::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 405 · function

```
std::vector<int> const & gte::Delaunay3::GetAdjacencies() const
```

Границы Ctags · строки 405–408

```
407 Возвращает mAdjacencies
```

<a id="sym-641982"></a>

## gte::Delaunay3::GetHull

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 411 · function

```
bool gte::Delaunay3::GetHull(std::vector<int> & hull) const
```

AST · строки 411–476

```
413 Если (mDimension == 3)
417   Объявляет — int numTriangles = 0;
418   Перебор — for (auto adj : mAdjacencies)
420     Если (adj == -1)
422       Операция — ++numTriangles
426   Если (numTriangles > 0)
443     Вызывает hull.resize(3 * numTriangles)
444     Объявляет — int current = 0, i = 0;
445     Перебор — for (auto adj : mAdjacencies)
447       Если (adj == -1)
449         Объявляет — int tetra = i / 4, face = i % 4;
450         Цикл — for (int j = 0; j < 4; ++j)
452           Если (j != face)
454             Записывает в hull[current++] значение mIndices[4 * tetra + j]
457         Если ((face % 2) != 0)
459           Вызывает std::swap(hull[current - 1], hull[current - 2])
462       Операция — ++i
464     Возвращает true
466   Иначе
468     Вызывает LogError("Unexpected.  There must be at least one tetrahedron.")
471 Иначе
473   Вызывает LogError("The dimension must be 3.")
475 Возвращает false
```

<a id="sym-641983"></a>

## gte::Delaunay3::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 479 · function

```
bool gte::Delaunay3::GetIndices(int i,std::array<int,4> & indices) const
```

AST · строки 479–498

```
481 Если (mDimension == 3)
483   Объявляет — int numTetrahedra = static_cast<int>(mIndices.size() / 4);
484   Если (0 <= i && i < numTetrahedra)
486     Записывает в indices[0] значение mIndices[4 * i]
487     Записывает в indices[1] значение mIndices[4 * i + 1]
488     Записывает в indices[2] значение mIndices[4 * i + 2]
489     Записывает в indices[3] значение mIndices[4 * i + 3]
490     Возвращает true
493 Иначе
495   Вызывает LogError("The dimension must be 3.")
497 Возвращает false
```

<a id="sym-641984"></a>

## gte::Delaunay3::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 501 · function

```
bool gte::Delaunay3::GetAdjacencies(int i,std::array<int,4> & adjacencies) const
```

AST · строки 501–520

```
503 Если (mDimension == 3)
505   Объявляет — int numTetrahedra = static_cast<int>(mIndices.size() / 4);
506   Если (0 <= i && i < numTetrahedra)
508     Записывает в adjacencies[0] значение mAdjacencies[4 * i]
509     Записывает в adjacencies[1] значение mAdjacencies[4 * i + 1]
510     Записывает в adjacencies[2] значение mAdjacencies[4 * i + 2]
511     Записывает в adjacencies[3] значение mAdjacencies[4 * i + 3]
512     Возвращает true
515 Иначе
517   Вызывает LogError("The dimension must be 3.")
519 Возвращает false
```

<a id="sym-641985"></a>

## gte::Delaunay3::GetContainingTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 523 · function

```
int gte::Delaunay3::GetContainingTetrahedron(Vector3<InputType> const & p,SearchInfo & info) const
```

AST · строки 523–625

```
525 Если (mDimension == 3)
527   Объявляет — Vector3<ComputeType> test{ p[0], p[1], p[2] };
529   Объявляет — int numTetrahedra = static_cast<int>(mIndices.size() / 4);
530   Вызывает info.path.resize(numTetrahedra)
531   Записывает в info.numPath значение 0
532   Объявляет — int tetrahedron;
533   Если (0 <= info.initialTetrahedron && info.initialTetrahedron < numTetrahedra)
536     Записывает в tetrahedron значение info.initialTetrahedron
538   Иначе
540     Записывает в info.initialTetrahedron значение 0
541     Записывает в tetrahedron значение 0
545   Цикл — for (int i = 0; i < numTetrahedra; ++i)
547     Объявляет — int ibase = 4 * tetrahedron;
548     Объявляет — int const* v = &mIndices[ibase];
550     Записывает в info.path[info.numPath++] значение tetrahedron
551     Записывает в info.finalTetrahedron значение tetrahedron
552     Записывает в info.finalV[0] значение v[0]
553     Записывает в info.finalV[1] значение v[1]
554     Записывает в info.finalV[2] значение v[2]
555     Записывает в info.finalV[3] значение v[3]
558     Если (mQuery.ToPlane(test, v[1], v[2], v[3]) > 0)
560       Записывает в tetrahedron значение mAdjacencies[ibase]
561       Если (tetrahedron == -1)
563         Записывает в info.finalV[0] значение v[1]
564         Записывает в info.finalV[1] значение v[2]
565         Записывает в info.finalV[2] значение v[3]
566         Записывает в info.finalV[3] значение v[0]
567         Возвращает -1
569       Переходит к следующей итерации — continue;
573     Если (mQuery.ToPlane(test, v[0], v[2], v[3]) < 0)
575       Записывает в tetrahedron значение mAdjacencies[ibase + 1]
576       Если (tetrahedron == -1)
578         Записывает в info.finalV[0] значение v[0]
579         Записывает в info.finalV[1] значение v[2]
580         Записывает в info.finalV[2] значение v[3]
581         Записывает в info.finalV[3] значение v[1]
582         Возвращает -1
584       Переходит к следующей итерации — continue;
588     Если (mQuery.ToPlane(test, v[0], v[1], v[3]) > 0)
590       Записывает в tetrahedron значение mAdjacencies[ibase + 2]
591       Если (tetrahedron == -1)
593         Записывает в info.finalV[0] значение v[0]
594         Записывает в info.finalV[1] значение v[1]
595         Записывает в info.finalV[2] значение v[3]
596         Записывает в info.finalV[3] значение v[2]
597         Возвращает -1
599       Переходит к следующей итерации — continue;
603     Если (mQuery.ToPlane(test, v[0], v[1], v[2]) < 0)
605       Записывает в tetrahedron значение mAdjacencies[ibase + 3]
606       Если (tetrahedron == -1)
608         Записывает в info.finalV[0] значение v[0]
609         Записывает в info.finalV[1] значение v[1]
610         Записывает в info.finalV[2] значение v[2]
611         Записывает в info.finalV[3] значение v[3]
612         Возвращает -1
614       Переходит к следующей итерации — continue;
617     Возвращает tetrahedron
620 Иначе
622   Вызывает LogError("The dimension must be 3.")
624 Возвращает -1
```

<a id="sym-641986"></a>

## gte::Delaunay3::GetContainingTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 628 · function

```
bool gte::Delaunay3::GetContainingTetrahedron(int i,std::shared_ptr<Tetrahedron> & tetra) const
```

AST · строки 628–672

```
630 Объявляет — int numTetrahedra = static_cast<int>(mGraph.GetTetrahedra().size());
631 Цикл — for (int t = 0; t < numTetrahedra; ++t)
633   Объявляет — int j;
634   Цикл — for (j = 0; j < 4; ++j)
636     Объявляет — auto const& opposite = TetrahedronKey<true>::oppositeFace;
637     Объявляет — int v0 = tetra->V[opposite[j][0]];
638     Объявляет — int v1 = tetra->V[opposite[j][1]];
639     Объявляет — int v2 = tetra->V[opposite[j][2]];
640     Если (mQuery.ToPlane(i, v0, v1, v2) > 0)
643       Объявляет — auto adjTetra = tetra->S[j].lock();
644       Если (adjTetra)
647         Записывает в tetra значение adjTetra
648         Выходит из ближайшего цикла или switch — break;
650       Иначе
656         Возвращает false
662   Если (j == 4)
666     Возвращает true
670 Вызывает LogError("Unexpected termination of GetContainingTetrahedron.")
671 Возвращает false
```

<a id="sym-641987"></a>

## gte::Delaunay3::GetAndRemoveInsertionPolyhedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 675 · function

```
bool gte::Delaunay3::GetAndRemoveInsertionPolyhedron(int i,std::set<std::shared_ptr<Tetrahedron>> & candidates,std::set<TriangleKey<true>> & boundary)
```

AST · строки 675–733

```
679 Объявляет — TSManifoldMesh polyhedron;
680 Цикл с условием — while (candidates.size() > 0)
682   Объявляет — std::shared_ptr<Tetrahedron> tetra = *candidates.begin();
683   Вызывает candidates.erase(candidates.begin())
685   Цикл — for (int j = 0; j < 4; ++j)
687     Объявляет — auto adj = tetra->S[j].lock();
688     Если (adj && candidates.find(adj) == candidates.end())
690       Объявляет — int a0 = adj->V[0];
691       Объявляет — int a1 = adj->V[1];
692       Объявляет — int a2 = adj->V[2];
693       Объявляет — int a3 = adj->V[3];
694       Если (mQuery.ToCircumsphere(i, a0, a1, a2, a3) <= 0)
697         Вызывает candidates.insert(adj)
702   Объявляет — int v0 = tetra->V[0];
703   Объявляет — int v1 = tetra->V[1];
704   Объявляет — int v2 = tetra->V[2];
705   Объявляет — int v3 = tetra->V[3];
706   Если (!polyhedron.Insert(v0, v1, v2, v3))
708     Возвращает false
710   Если (!mGraph.Remove(v0, v1, v2, v3))
712     Возвращает false
717 Перебор — for (auto const& element : polyhedron.GetTetrahedra())
719   Объявляет — std::shared_ptr<Tetrahedron> tetra = element.second;
720   Цикл — for (int j = 0; j < 4; ++j)
722     Если (!tetra->S[j].lock())
724       Объявляет — auto const& opposite = TetrahedronKey<true>::oppositeFace;
725       Объявляет — int v0 = tetra->V[opposite[j][0]];
726       Объявляет — int v1 = tetra->V[opposite[j][1]];
727       Объявляет — int v2 = tetra->V[opposite[j][2]];
728       Вызывает boundary.insert(TriangleKey<true>(v0, v1, v2))
732 Возвращает true
```

<a id="sym-641988"></a>

## gte::Delaunay3::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3.h, строка 736 · function

```
bool gte::Delaunay3::Update(int i)
```

AST · строки 736–882

```
738 Объявляет — auto const& smap = mGraph.GetTetrahedra();
739 Объявляет — std::shared_ptr<Tetrahedron> tetra = smap.begin()->second;
740 Если (GetContainingTetrahedron(i, tetra))
748   Объявляет — std::set<std::shared_ptr<Tetrahedron>> candidates;
749   Вызывает candidates.insert(tetra)
754   Объявляет — std::set<TriangleKey<true>> boundary;
755   Если (!GetAndRemoveInsertionPolyhedron(i, candidates, boundary))
757     Возвращает false
762   Перебор — for (auto const& key : boundary)
764     Объявляет — int v0 = key.V[0];
765     Объявляет — int v1 = key.V[1];
766     Объявляет — int v2 = key.V[2];
767     Если (mQuery.ToPlane(i, v0, v1, v2) < 0)
769       Если (!mGraph.Insert(i, v0, v1, v2))
771         Возвращает false
778 Иначе
786   Объявляет — std::set<TriangleKey<true>> hull;
787   Перебор — for (auto const& element : smap)
789     Объявляет — std::shared_ptr<Tetrahedron> t = element.second;
790     Цикл — for (int j = 0; j < 4; ++j)
792       Если (!t->S[j].lock())
794         Объявляет — auto const& opposite = TetrahedronKey<true>::oppositeFace;
795         Объявляет — int v0 = t->V[opposite[j][0]];
796         Объявляет — int v1 = t->V[opposite[j][1]];
797         Объявляет — int v2 = t->V[opposite[j][2]];
798         Вызывает hull.insert(TriangleKey<true>(v0, v1, v2))
806   Объявляет — auto const& tmap = mGraph.GetTriangles();
807   Объявляет — std::set<std::shared_ptr<Tetrahedron>> candidates;
808   Объявляет — std::set<TriangleKey<true>> visible;
809   Перебор — for (auto const& key : hull)
811     Объявляет — int v0 = key.V[0];
812     Объявляет — int v1 = key.V[1];
813     Объявляет — int v2 = key.V[2];
814     Если (mQuery.ToPlane(i, v0, v1, v2) > 0)
816       Объявляет — auto iter = tmap.find(TriangleKey<false>(v0, v1, v2));
817       Если (iter != tmap.end() && iter->second->T[1].lock() == nullptr)
819         Объявляет — auto adj = iter->second->T[0].lock();
820         Если (adj && candidates.find(adj) == candidates.end())
822           Объявляет — int a0 = adj->V[0];
823           Объявляет — int a1 = adj->V[1];
824           Объявляет — int a2 = adj->V[2];
825           Объявляет — int a3 = adj->V[3];
826           Если (mQuery.ToCircumsphere(i, a0, a1, a2, a3) <= 0)
829             Вызывает candidates.insert(adj)
831           Иначе
835             Вызывает visible.insert(key)
839       Иначе
841         Вызывает LogError("Unexpected condition (ComputeType not exact?)")
842         Возвращает false
849   Объявляет — std::set<TriangleKey<true>> boundary;
850   Если (!GetAndRemoveInsertionPolyhedron(i, candidates, boundary))
852     Возвращает false
858   Перебор — for (auto const& key : boundary)
860     Объявляет — int v0 = key.V[0];
861     Объявляет — int v1 = key.V[1];
862     Объявляет — int v2 = key.V[2];
863     Если (mQuery.ToPlane(i, v0, v1, v2) < 0)
866       Если (!mGraph.Insert(i, v0, v1, v2))
868         Возвращает false
872   Перебор — for (auto const& key : visible)
874     Если (!mGraph.Insert(i, key.V[0], key.V[2], key.V[1]))
876       Возвращает false
881 Возвращает true
```

<a id="sym-641989"></a>

## gte::Delaunay3Mesh::Delaunay3Mesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 20 · prototype

```
gte::Delaunay3Mesh::Delaunay3Mesh(Delaunay3<InputType,ComputeType> const & delaunay)
```

[Разбор связанной реализации](symbols-0642.md#sym-642000)

Комментарий исходника

```
Construction.
```

<a id="sym-641990"></a>

## gte::Delaunay3Mesh::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 23 · prototype

```
int gte::Delaunay3Mesh::GetNumVertices() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642001)

Комментарий исходника

```
Mesh information.
```

<a id="sym-641991"></a>

## gte::Delaunay3Mesh::GetNumTetrahedra

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 24 · prototype

```
int gte::Delaunay3Mesh::GetNumTetrahedra() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642002)

<a id="sym-641992"></a>

## gte::Delaunay3Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 25 · prototype

```
Vector3<InputType> const * gte::Delaunay3Mesh::GetVertices() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642003)

<a id="sym-641993"></a>

## gte::Delaunay3Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 26 · prototype

```
int const * gte::Delaunay3Mesh::GetIndices() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642004)

<a id="sym-641994"></a>

## gte::Delaunay3Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 27 · prototype

```
int const * gte::Delaunay3Mesh::GetAdjacencies() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642005)

<a id="sym-641995"></a>

## gte::Delaunay3Mesh::GetContainingTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 30 · prototype

```
int gte::Delaunay3Mesh::GetContainingTetrahedron(Vector3<InputType> const & P) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642006)

Комментарий исходника

```
Containment queries.
```

<a id="sym-641996"></a>

## gte::Delaunay3Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 31 · prototype

```
bool gte::Delaunay3Mesh::GetVertices(int t,std::array<Vector3<InputType>,4> & vertices) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642007)

<a id="sym-641997"></a>

## gte::Delaunay3Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 33 · prototype

```
bool gte::Delaunay3Mesh::GetIndices(int t,std::array<int,4> & indices) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642008)

<a id="sym-641998"></a>

## gte::Delaunay3Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 34 · prototype

```
bool gte::Delaunay3Mesh::GetAdjacencies(int t,std::array<int,4> & adjacencies) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642009)

<a id="sym-641999"></a>

## gte::Delaunay3Mesh::GetBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 35 · prototype

```
bool gte::Delaunay3Mesh::GetBarycentrics(int t,Vector3<InputType> const & P,std::array<InputType,4> & bary) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642010)

<a id="sym-642000"></a>

## gte::Delaunay3Mesh::Delaunay3Mesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 44 · function

```
gte::Delaunay3Mesh::Delaunay3Mesh(Delaunay3<InputType,ComputeType> const & delaunay)
```

AST · строки 44–49

```
46 Инициализирует — : mDelaunay(&delaunay)
48 Пустое тело функции.
```

